/* Programa de bancada: ensaia o corte do capacitor de bloqueio, um canal por vez, numa carga de 220 ohm.
   SÓ COM RESISTOR NAS SAÍDAS. Manda pulsos de uma polaridade só, o que o programa normal nunca faz.
   Não liga o rádio, não grava memória e não começa sozinho. Depois do ensaio, grave de novo o programa normal.
   Números [S]: simulação elétrica da ilha, resumida no README.md desta pasta. Nada foi medido. */
#include "fes.h"
#include "ajustes.h"
#include "energia.h"
#include "memoria.h"
#include "placa.h"
#include "saida.h"
#include "vigia.h"
#include <string.h>

#define CORRENTE_UA    30000u     /* [S] em 220 ohm sobra tensão: com 40 mA a placa boa já fica no limite */
#define FASE_US        500u
#define NORMAL_PULSOS  20u        /* pulsos de duas fases: com a mesma corrente e o mesmo tempo ligado, nada pode cortar */
#define NORMAL_CADA_US 10000u     /* duas fases de 0,5 ms a cada 10 ms: 10% do tempo */
#define SO_UM_CADA_US  5000u      /* uma fase de 0,5 ms a cada 5 ms: 10% do tempo */
#define CORTE_MIN      4u         /* [S] a placa boa corta do 5º ao 8º */
#define CORTE_MAX      9u
#define PULSOS_MAX     10u        /* chegou aqui sem cortar: para */
#define DESCARGA_MS    15000u     /* [R] 100k com 30 uF: cinco vezes a constante de tempo */
#define SEGURA_MS      3000u
#define CLIQUE_MS      1000u      /* entre o clique e a ordem de 3 s: desistiu, não faz nada */
#define REPIQUE_MS     30u
#define SATUROU_ATE    7u         /* [S] com o corte morto e VBUS baixo, SATUROU acende sozinho do 8º pulso em diante */

/* o número é o de piscadas do LED */
typedef enum { NADA, PAROU = 1, ALIMENTACAO, SAUDE_RUIM, PEDIDO_RUIM, CARGA_RUIM, OUTRO_CORTE, SEM_CORTE_ACESO, SEM_CORTE_APAGADO, SEM_CORTE_NOS_DOIS, CORTE_CEDO, PROGRAMA_RUIM, SEM_CRISTAL, BOM = 100 } fim_t;

static struct {
    enum { ESCOLHA, ENSAIO, DESCARGA, RESULTADO } fase;
    uint8_t canal, pulsos[2];              /* pulsos até cortar: POL aceso, POL apagado */
    fim_t fim;
    uint32_t parada_ms, luz_ms;            /* parada_ms: há quanto tempo a chave está desligada */
    bool armada_antes, espera_soltar, sem_corte[2];
    uint32_t botao_ms, solto_ms;
    leitura_t l;
    int16_t desvio_mv;                     /* correção gravada da diferença PAR menos SAI, a mesma do programa normal */
    uint32_t meios;
    /* ensaio */
    int linha;
    uint32_t inicio_us, ms, conta;
    uint8_t lado;                          /* 0: POL aceso; 1: POL apagado */
    /* rajada */
    bool rajada, duas, saturou, incompleto;
    uint8_t mandar, mandados, feitos;
    uint32_t proximo_us, cada_us;
} b;

static void zera_ms(void) { b.inicio_us = placa_us(); b.ms = 0; }
static void para_rajada(void) { b.rajada = false; placa_pulso_corta(); }

static void vai(int fase) { b.fase = fase; b.luz_ms = 0; }

static void acaba(fim_t f)                 /* primeiro corta; o resultado só aparece depois da descarga */
{
    energia_desliga();
    para_rajada();
    b.fim = f;
    vai(DESCARGA);
}

static void rajada(bool duas, uint8_t quantos, uint32_t cada_us)
{
    b.duas = duas; b.mandar = quantos; b.cada_us = cada_us;
    b.mandados = b.feitos = 0; b.saturou = b.incompleto = false;
    b.proximo_us = placa_us() + 2000u;
    b.rajada = true;
}

static void agenda(void)
{
    pulso_fim_t r;
    if (placa_pulso_fim(&r)) {
        b.feitos++;
        if (r.incompleto) b.incompleto = true;
        if ((r.saturou[0] || r.saturou[1]) && (b.duas || b.feitos <= SATUROU_ATE)) b.saturou = true;
    }
    if (!b.rajada || b.mandados >= b.mandar || !placa_pulso_livre()) return;
    uint32_t agora = placa_us();
    if ((int32_t)(b.proximo_us - agora) < 150) b.proximo_us = agora + 150u;      /* atrasou: empurra os seguintes, nunca junta */
    if (b.proximo_us - agora > 1000u) return;                                    /* perto da hora: pulso mandado é pulso contado */
    pulso_t p = { .canal = b.canal, .pol = b.lado == 0, .duas = b.duas, .fase_us = FASE_US, .intervalo_us = INTERVALO_MIN_US, .inicio_us = b.proximo_us };
    if (placa_pulso(&p)) { b.mandados++; b.proximo_us += b.cada_us; }
}

/* Sequência com esperas, sem bloquear o laço, como em nucleo/autoteste.c. */
#define PAUSA do { b.linha = __LINE__; return NADA; case __LINE__:; } while (0)
#define ESPERA(tempo) do { zera_ms(); PAUSA_ATE(b.ms >= (tempo)); } while (0)
#define PAUSA_ATE(cond) do { b.linha = __LINE__; return NADA; case __LINE__: if (!(cond)) return NADA; } while (0)
#define ATE(cond, tempo, erro) do { zera_ms(); b.linha = __LINE__; return NADA; case __LINE__: \
        if (!(cond)) return b.ms >= (tempo) ? (erro) : NADA; } while (0)

static fim_t ensaio_1ms(void)
{
    const leitura_t *l = &b.l;
    uint8_t c = b.canal, meu = (uint8_t)(1u << c);
    b.ms = (placa_us() - b.inicio_us) / 1000u;
    switch (b.linha) {
    case 0:
        for (b.lado = 0; b.lado < 2; b.lado++) {
            b.mandados = b.feitos = 0;                                /* nesta polaridade ainda não houve pulso */
            PAUSA_ATE(b.parada_ms >= DESCARGA_MS);                    /* o capacitor começa vazio */
            if (l->par_mv < PAR_MIN_MV) return PAROU;
            if (l->sai_mv >= SAI_ZERO_MV || l->par_mv > PAR_MAX_MV || l->vin_mv < VIN_MIN_MV || l->vin_mv > VIN_MAX_MV) return ALIMENTACAO;

            energia_liga();
            ATE(energia_armada(), 1000, PROGRAMA_RUIM);
            ATE(vigia_saude_firme(), SAUDE_FALTA_MS + SAUDE_FIRME_MS, SAUDE_RUIM);
            if (l->saturou[c]) return CARGA_RUIM;
            if (l->eco[c]) return PEDIDO_RUIM;

            placa_pedido(c, fracao_do_pedido(CORRENTE_UA));
            ESPERA(50);
            for (b.conta = 0, zera_ms(); b.ms < 100; ) {              /* o pedido chega à ilha certa, e a corrente assenta */
                PAUSA;
                if (l->eco_bordas & meu) b.conta++;
                if (l->eco_bordas & ~meu) return PEDIDO_RUIM;
            }
            if (b.conta < 50) return PEDIDO_RUIM;

            /* Primeiro, pulsos normais. Se algo cortar aqui, é outro corte, e o ensaio não provaria nada.
               (POL preso também corta aqui: os pulsos saem todos para um lado.)
               SATUROU aceso aqui: falta o resistor, o valor é alto demais ou ele está em outro canal. */
            rajada(true, NORMAL_PULSOS, NORMAL_CADA_US);
            ATE(b.feitos >= NORMAL_PULSOS, 400, PROGRAMA_RUIM);
            b.rajada = false;
            if (b.incompleto) return PROGRAMA_RUIM;
            if (b.saturou) return CARGA_RUIM;
            ESPERA(10);

            /* Agora só uma polaridade. Daqui em diante SAUDE pode apagar: é o que se quer ver. */
            vigia_ignora_saude(meu);
            rajada(false, PULSOS_MAX, SO_UM_CADA_US);
            ATE(!l->saude[c] || b.feitos >= PULSOS_MAX, 200, PROGRAMA_RUIM);
            for (zera_ms(); l->saude[c] && b.ms < 5; ) PAUSA;         /* o último pulso também pode cortar, e o aviso demora */
            b.pulsos[b.lado] = b.mandados;
            b.sem_corte[b.lado] = l->saude[c];
            para_rajada();
            if (b.incompleto) return PROGRAMA_RUIM;
            if (b.saturou) return CARGA_RUIM;                         /* o resistor escapou no meio: a contagem não vale */
            if (!b.sem_corte[b.lado]) {
                for (zera_ms(); b.ms < 20; ) {                        /* a trava de verdade fica; e a vigilância tem tempo de ver se foram os 5 V */
                    PAUSA;
                    if (l->saude[c]) return SAUDE_RUIM;
                }
                if (b.pulsos[b.lado] < CORTE_MIN) return CORTE_CEDO;
                if (b.pulsos[b.lado] > CORTE_MAX) b.sem_corte[b.lado] = true;
            }
            energia_desliga();                                        /* só assim a trava solta */
        }
        if (b.sem_corte[0] && b.sem_corte[1]) return SEM_CORTE_NOS_DOIS;
        return b.sem_corte[0] ? SEM_CORTE_ACESO : b.sem_corte[1] ? SEM_CORTE_APAGADO : BOM;
    default:
        return PROGRAMA_RUIM;
    }
}

static void vigia(void)
{
    bool armada = energia_armada();
    if (armada && !b.armada_antes) vigia_inicia();
    b.armada_antes = armada;
    if (b.fase == ENSAIO && b.l.par_mv < PAR_MIN_MV) { acaba(PAROU); return; }       /* a parada vale também durante as esperas */
    if (b.fase == DESCARGA && b.parada_ms >= 1000 && b.l.sai_mv >= SAI_ZERO_MV) b.fim = ALIMENTACAO;      /* a chave não desligou */
    if (b.fase == ENSAIO && energia_bombando() && b.l.sai_mv >= SAI_ZERO_MV) { acaba(ALIMENTACAO); return; }         /* as ilhas ligaram antes de ARMAR */
    if (!armada) return;
    alarme_t r = vigia_1ms(&b.l, energia_ms(), b.desvio_mv);
    if (r.motivo == M_NENHUM) return;
    if (r.motivo == M_PARADA_FISICA) acaba(PAROU);
    else if (r.motivo == M_TRAVA_CANAL && r.canal == b.canal && b.mandados) acaba(OUTRO_CORTE);
    else acaba(r.motivo == M_TRAVA_CANAL || r.motivo == M_SEM_SAUDE ? SAUDE_RUIM : ALIMENTACAO);
}

static void comeca(void)
{
    b.linha = 0; b.mandados = b.feitos = 0; b.fim = NADA;
    b.sem_corte[0] = b.sem_corte[1] = false;
    vai(ENSAIO);
}

/* PAREAR. Clique: próximo canal. Segurar 3 s: começa. Durante o ensaio, qualquer toque para. */
static void botao(void)
{
    if (b.l.parear) {
        b.solto_ms = 0;
        if (b.botao_ms < UINT32_MAX) b.botao_ms++;
        if (b.espera_soltar) return;
        if (b.fase == ENSAIO && b.botao_ms >= REPIQUE_MS) { acaba(PAROU); b.espera_soltar = true; }
        else if (b.fase == ESCOLHA && b.botao_ms >= SEGURA_MS) { comeca(); b.espera_soltar = true; }
        return;
    }
    if (b.solto_ms < REPIQUE_MS) { b.solto_ms++; return; }
    uint32_t apertado = b.botao_ms;
    b.botao_ms = 0;
    if (b.espera_soltar) { b.espera_soltar = false; return; }
    if (apertado < REPIQUE_MS || apertado >= CLIQUE_MS) return;
    if (b.fase == ESCOLHA) { b.canal = (uint8_t)((b.canal + 1u) % CANAIS); b.luz_ms = 0; }
    else if (b.fase == RESULTADO && placa_cristal() != CRISTAL_FALTA) { placa_cristal_reconhece(); vai(ESCOLHA); }      /* sem o cristal não há ensaio até desligar */
}

/* LED do Bluetooth. Escolha: tantas piscadas lentas quanto o número do canal. Aceso: ensaio em curso, não mexa.
   Pisca depressa: mandaram parar e já cortou; falta o capacitor descarregar.
   Passou: aceso 2 s, e depois quantos pulsos até cortar, com POL aceso e com POL apagado. Falhou: tremido 2 s e o número do motivo. */
static bool pisca(uint32_t *t, uint32_t vezes, uint32_t meio_ms, uint32_t pausa_ms, bool *luz)      /* verdadeiro: é este trecho */
{
    uint32_t dura = 2u * vezes * meio_ms;
    if (*t < dura) { *luz = *t % (2u * meio_ms) < meio_ms; return true; }
    *t -= dura;
    *luz = false;
    if (*t < pausa_ms) return true;
    *t -= pausa_ms;
    return false;
}

static bool luz(void)
{
    bool x = true;
    uint32_t t = b.luz_ms++;
    if (b.fase == DESCARGA && b.fim == PAROU) return t % 250 < 125;
    if (b.fase == ENSAIO || b.fase == DESCARGA) return true;
    if (b.fase == ESCOLHA) { if (pisca(&t, b.canal + 1u, 500, 1500, &x)) return x; }
    else if (b.fim == BOM) {
        if (t < 2000) return true;
        t -= 2000;
        if (pisca(&t, 0, 300, 1000, &x) || pisca(&t, b.pulsos[0], 300, 1500, &x) || pisca(&t, b.pulsos[1], 300, 2000, &x)) return x;
    } else if (pisca(&t, 20, 50, 1000, &x) || pisca(&t, b.fim, 300, 2000, &x)) return x;
    b.luz_ms = 1;                          /* recomeça; todo trecho começa aceso */
    return true;
}

void fes_inicia(void)
{
    memset(&b, 0, sizeof b);
    b.espera_soltar = true;                /* botão preso ao ligar não começa nada */
    energia_inicia();
    vigia_inicia();
    ajuste_t j;
    memoria_ajuste(&j);                    /* só lê */
    b.desvio_mv = j.desvio_dif_mv > CALIBRA_MAX_MV || j.desvio_dif_mv < -CALIBRA_MAX_MV ? 0 : j.desvio_dif_mv;
    placa_radio_energia(false);
    if (placa_cristal() != CRISTAL_BOM) { b.fim = SEM_CRISTAL; vai(RESULTADO); }
}

void fes_passo(uint32_t n)
{
    if (!n) return;
    if (n > ATRASO_MAX_MEIOMS && energia_ligada()) acaba(PROGRAMA_RUIM);
    energia_bate();
    if (n > 200) n = 200;
    for (b.meios += n; b.meios >= 2; b.meios -= 2) {
        placa_le(&b.l);
        energia_1ms();
        if (energia_ligada()) b.parada_ms = 0; else if (b.parada_ms < DESCARGA_MS) b.parada_ms++;
        vigia();
        botao();
        if (b.fase == ENSAIO) { fim_t f = ensaio_1ms(); if (f != NADA) acaba(f); }
        if (b.fase == DESCARGA && b.parada_ms >= DESCARGA_MS) { vai(RESULTADO); if (b.botao_ms) b.espera_soltar = true; }      /* toque antigo não apaga o resultado */
        placa_luz_bt(luz());
    }
    agenda();
}
