#include "saida.h"
#include "placa.h"
#include "vigia.h"
#include <string.h>

#define PASSO_MAX_UA   2000u      /* [P] cada ordem sobe no máximo 2 mA */
#define ANTECEDENCIA   150u       /* us mínimos para preparar POL e o temporizador */
#define ADIANTA        3000u      /* us: quanto antes um pulso pode ser programado */

static struct {
    programa_t p;
    bool ativa, terminando, acabou;
    uint32_t sessao_ms, some_ms, some_total;
    uint32_t periodo_us, pulsos, perdidos;
    uint8_t incompletos;
    struct {
        uint32_t ciclo_ms;                       /* relógio do canal, de 0 ao ciclo. Por toque, para no fim e espera */
        uint32_t proximo_us, ultimo_us, alvo, aplicada, agora;
        int32_t  f1, f2;                         /* imita os dois filtros de 10 ms entre o pedido e VSET */
        uint32_t provada;                        /* maior corrente já entregue sem saturar */
        uint32_t sentida, deste;                 /* por toque: o pulso mais forte que já saiu, desde a última vez que a pessoa baixou; e o que está saindo */
        uint16_t envelope, fracao;
        uint8_t  satura, regula;
        bool saturado, sem_contato, ja_pulsou;
    } c[CANAIS];
} s;

uint32_t canal_teto_ua(const canal_prog_t *c)
{
    uint32_t pela_carga = CARGA_MAX_NC * 1000u / c->fase_us;
    return pela_carga < CORRENTE_MAX_UA ? pela_carga : CORRENTE_MAX_UA;
}

uint8_t programa_erro(const programa_t *p, uint8_t *canal)
{
    *canal = 0xFF;
    if (p->freq_hz < 1 || p->freq_hz > FREQ_MAX_HZ) return P_FREQ;
    if (p->intervalo_us < INTERVALO_MIN_US || p->intervalo_us > INTERVALO_MAX_US) return P_INTERVALO;
    if (p->ciclo_ds < 10 || p->ciclo_ds > CICLO_MAX_DS) return P_CICLO;
    if (p->sessao_s < 1 || p->sessao_s > SESSAO_MAX_S) return P_SESSAO;
    bool algum = false;
    for (uint8_t i = 0; i < CANAIS; i++) {
        const canal_prog_t *c = &p->canal[i];
        if (!c->ativo) continue;
        algum = true; *canal = i;
        if (c->fase_us < FASE_MIN_US || c->fase_us > FASE_MAX_US) return P_FASE;
        if (2u * c->fase_us * p->freq_hz > TRABALHO_MAX_PPM) return P_TRABALHO;
        if (c->subida_ds > RAMPA_MAX_DS || c->descida_ds > RAMPA_MAX_DS) return P_TEMPOS;
        uint32_t ligado = (uint32_t)c->subida_ds + c->firme_ds + c->descida_ds;
        if (ligado < 1 || c->inicio_ds + ligado > p->ciclo_ds) return P_TEMPOS;
        /* por toque: 0,5 s antes da descida, para a corrente poder sair do zero; e tempo firme para um pulso no alto em toda contração, senão um toque sai mais fraco que o outro */
        if (p->por_toque && (c->subida_ds + c->firme_ds < 5 || c->firme_ds * 100u < 1000u / p->freq_hz + 100u)) return P_TEMPOS;
        if (c->area_cm2 == 0) return P_AREA;
    }
    *canal = 0xFF;
    return algum ? P_OK : P_NENHUM_CANAL;
}

uint16_t fracao_do_pedido(uint32_t ua)
{
    if (ua == 0) return 0;
    if (ua > CORRENTE_MAX_UA) ua = CORRENTE_MAX_UA;
    return (uint16_t)((ua + PEDIDO_DESVIO_UA) * 1000u / (PEDIDO_ESCALA_UA / 10u));
}

void saida_inicia(void) { memset(&s, 0, sizeof s); }

void saida_comeca(const programa_t *p)
{
    programa_t copia = *p;
    memset(&s, 0, sizeof s);
    s.p = copia;
    s.ativa = true;
    s.periodo_us = 1000000u / s.p.freq_hz;
    uint32_t base = placa_us() + 10000u;
    for (uint8_t i = 0; i < CANAIS; i++) {
        s.c[i].proximo_us = base + i * (s.periodo_us / CANAIS);  /* canais nunca coincidem */
        if (s.p.por_toque) s.c[i].ciclo_ms = s.p.ciclo_ds * 100u;
    }
}

void saida_para(void)
{
    placa_pulso_corta();
    s.ativa = s.terminando = false;
    for (uint8_t i = 0; i < CANAIS; i++) {
        placa_pedido(i, 0);
        s.c[i].alvo = s.c[i].aplicada = s.c[i].agora = 0; s.c[i].fracao = s.c[i].envelope = 0;
    }
}

void saida_termina(void)
{
    if (!s.ativa || s.terminando) return;
    s.terminando = true;
    s.some_total = 1;
    for (uint8_t i = 0; i < CANAIS; i++) {
        uint32_t d = s.p.canal[i].ativo && s.c[i].agora ? s.p.canal[i].descida_ds * 100u : 0;
        if (d > s.some_total) s.some_total = d;
    }
    s.some_ms = s.some_total;
}

static void zera_canal(uint8_t i) { s.c[i].alvo = s.c[i].aplicada = s.c[i].agora = s.c[i].provada = s.c[i].sentida = s.c[i].deste = 0; s.c[i].satura = s.c[i].regula = 0; s.c[i].saturado = false; }

/* Da partida do canal até a rampa de descida. */
static bool puxando(uint8_t i)
{
    const canal_prog_t *c = &s.p.canal[i];
    return s.c[i].envelope && s.c[i].ciclo_ms < (uint32_t)(c->inicio_ds + c->subida_ds + c->firme_ds) * 100u;
}

corrente_resp_t saida_corrente(uint8_t i, uint32_t ua)
{
    if (i >= CANAIS || !s.ativa || !s.p.canal[i].ativo) return C_CANAL;
    if (ua <= s.c[i].alvo) {                                     /* baixar vale na hora */
        if (ua < s.c[i].alvo) s.c[i].saturado = false;
        s.c[i].alvo = ua;
        if (s.c[i].aplicada > ua) s.c[i].aplicada = ua;
        if (s.c[i].agora > ua) s.c[i].agora = ua;                /* o próximo pulso pode ser marcado antes do próximo milissegundo, e não pode contar com a força de antes */
        if (s.c[i].sentida > ua) s.c[i].sentida = ua;
        if (s.c[i].deste > ua) s.c[i].deste = ua;
        if (ua == 0) zera_canal(i);
        return C_OK;
    }
    if (s.terminando) return C_TERMINANDO;                       /* na rampa final só se baixa */
    if (s.p.por_toque && !puxando(i)) return C_SEM_CONTRACAO;    /* a pessoa sente cada passo: o próximo toque não traz surpresa */
    if (ua > canal_teto_ua(&s.p.canal[i])) return C_FAIXA;
    if (ua - s.c[i].alvo > PASSO_MAX_UA) return C_PASSO;
    if (s.c[i].saturado) return C_SATURADO;                      /* sem tensão sobrando: avisa, não compensa */
    s.c[i].sem_contato = false;                                  /* nova subida da pessoa, a partir de zero */
    s.c[i].alvo = ua;
    return C_OK;
}

static uint16_t envelope(const canal_prog_t *c, uint32_t t)      /* 0 a 1000 */
{
    uint32_t a = c->inicio_ds * 100u, b = a + c->subida_ds * 100u, d = b + c->firme_ds * 100u, f = d + c->descida_ds * 100u;
    if (t < a || t >= f) return 0;
    if (t < b) return (uint16_t)((t - a) * 1000u / (b - a));
    if (t < d) return 1000;
    return (uint16_t)((f - t) * 1000u / (f - d));
}

/* Vai para a rampa de descida, na altura em que o canal já está. Sem rampa, ou antes de começar, o repouso começa na hora. */
static void solta(uint8_t i)
{
    const canal_prog_t *c = &s.p.canal[i];
    uint32_t desce = (uint32_t)(c->inicio_ds + c->subida_ds + c->firme_ds) * 100u, rampa = c->descida_ds * 100u;
    if (s.c[i].ciclo_ms < desce) s.c[i].ciclo_ms = desce + rampa - rampa * s.c[i].envelope / 1000u;
}

/* Um toque da pessoa. Ou todos os canais pedidos começam, ou nada muda. Quem está ligado e não foi pedido solta. */
dispara_resp_t saida_dispara(uint8_t quais)
{
    if (!s.ativa || s.terminando || !s.p.por_toque) return D_ESTADO;
    if (quais >> CANAIS) return D_CANAL;
    for (uint8_t i = 0; i < CANAIS; i++) if (quais >> i & 1u && !s.p.canal[i].ativo) return D_CANAL;
    for (uint8_t i = 0; i < CANAIS; i++) if (quais >> i & 1u && s.c[i].ciclo_ms < s.p.ciclo_ds * 100u) return D_DESCANSO;
    for (uint8_t i = 0; i < CANAIS; i++) if (quais >> i & 1u) s.c[i].ciclo_ms = 0; else if (s.p.canal[i].ativo) solta(i);
    return D_OK;
}

bool saida_1ms(void)
{
    if (!s.ativa) return false;
    if (s.terminando) {
        if (s.some_ms) s.some_ms--;
    } else {
        if (++s.sessao_ms >= s.p.sessao_s * 1000u) saida_termina();
    }
    for (uint8_t i = 0; i < CANAIS; i++) {
        if (!s.p.canal[i].ativo) continue;
        if (!s.terminando) {
            uint32_t fim = s.p.ciclo_ds * 100u;
            if (s.c[i].ciclo_ms < fim) s.c[i].ciclo_ms++;
            if (s.c[i].ciclo_ms >= fim && !s.p.por_toque) s.c[i].ciclo_ms = 0;
            s.c[i].envelope = envelope(&s.p.canal[i], s.c[i].ciclo_ms);
            if (s.p.por_toque && !puxando(i)) {                  /* a subida acaba aqui, e o próximo toque não vem mais forte do que um pulso que já saiu */
                uint32_t fica = s.c[i].sentida > s.c[i].agora ? s.c[i].sentida : s.c[i].agora;
                if (fica < CORRENTE_MIN_UA) fica = 0;            /* menos que isto não sai no próximo toque: ficar com 0,3 mA mostraria uma contração sem pulso nenhum */
                if (s.c[i].alvo > fica) s.c[i].alvo = fica;
                if (!s.c[i].envelope && s.c[i].aplicada > s.c[i].alvo) s.c[i].aplicada = s.c[i].alvo;      /* só em repouso: a rampa de descida segue da altura em que estava */
            }
        }
        if (!s.terminando && s.c[i].aplicada < s.c[i].alvo) {
            s.c[i].aplicada += SUBIDA_UA_POR_MS;
            if (s.c[i].aplicada > s.c[i].alvo) s.c[i].aplicada = s.c[i].alvo;
        }
        uint32_t ua = s.c[i].aplicada * s.c[i].envelope / 1000u;
        if (s.terminando) ua = ua * (s.some_ms * 1000u / s.some_total) / 1000u;
        if (ua < CORRENTE_MIN_UA) ua = 0;
        s.c[i].agora = ua;
        uint16_t f = fracao_do_pedido(ua);
        if (f != s.c[i].fracao) { s.c[i].fracao = f; placa_pedido(i, f); }
        s.c[i].f1 += ((int32_t)ua - s.c[i].f1) / 10;
        s.c[i].f2 += (s.c[i].f1 - s.c[i].f2) / 10;
    }
    if (s.terminando && s.some_ms == 0 && placa_pulso_livre()) { saida_para(); return true; }
    return false;
}

/* O que o próximo pulso leva. Enquanto o pedido sobe, o circuito anda atrasado dele. */
static uint32_t forca(uint8_t i)
{
    int32_t ua = (int32_t)s.c[i].agora, circuito = s.c[i].f2;
    return (uint32_t)(circuito + 120 >= ua ? ua : circuito > 0 ? circuito : 0);      /* 120 uA: o atraso a 5 mA por segundo, mais o arredondamento */
}

/* SATUROU acende quando a corrente pedida não é alcançada. O circuito não diz se falta tensão ou se o eletrodo soltou.
   Primeira vez: o canal volta para 95% do maior valor que já foi entregue, avisa e não deixa subir.
   Se continua saturando ali, ou se nunca entregou nada, o contato mudou: zera o canal.
   Nas rampas o circuito anda atrasado do pedido, por isso ali só vale bem abaixo do que já foi entregue.
   Abaixo de SATUROU_MIN_UA não há valor menor para tentar: zera direto. É o que para o canal se Qx16 perde a solda, porque aí o circuito pede o máximo com qualquer pedido. */
static void contato(uint8_t i, bool saturou)
{
    uint32_t ua = s.c[i].agora;
    int32_t firme = s.c[i].f2, dif = (int32_t)ua - firme;
    if (ua < SATUROU_MIN_UA) {                                   /* com pouco pedido, o aviso apagado não prova nada. Aceso, vale: a corrente não é a pedida */
        s.c[i].regula = 0;
        if (!saturou) { if (s.c[i].satura && s.c[i].alvo < SATUROU_MIN_UA) s.c[i].satura--; return; }      /* na rampa de um pedido maior não desconta: com poucos pulsos por ciclo, só assim a conta enche */
        s.c[i].satura += 2;
        if (s.c[i].satura >= 2 * SATUROU_PULSOS) { zera_canal(i); s.c[i].sem_contato = true; }
        return;
    }
    if (!saturou) {                                              /* pulso bom desconta metade: mau contato intermitente também acumula */
        if (s.c[i].satura) s.c[i].satura--;
        if (s.c[i].regula < PROVADO_PULSOS) { s.c[i].regula++; return; }
        if (firme > 0 && (uint32_t)firme > s.c[i].provada && dif < (int32_t)(ua / 10u)) s.c[i].provada = (uint32_t)firme;
        return;
    }
    s.c[i].regula = 0;
    s.c[i].satura += 2;
    if (s.c[i].satura < 2 * SATUROU_PULSOS) return;
    uint32_t nivel = firme > (int32_t)ua ? (uint32_t)firme : ua, provada = s.c[i].provada, seguro = provada - provada / 20u;
    bool estavel = s.c[i].envelope == 1000 && s.c[i].aplicada == s.c[i].alvo;
    if (provada == 0 || nivel < seguro || (estavel && s.c[i].saturado)) {
        zera_canal(i);
        s.c[i].sem_contato = true;
        return;
    }
    s.c[i].saturado = true;
    s.c[i].satura = 0;                                           /* julga de novo no valor mais baixo */
    if (s.c[i].alvo > seguro) s.c[i].alvo = seguro;
    if (s.c[i].aplicada > seguro) s.c[i].aplicada = seguro;
}

void saida_agenda(void)
{
    pulso_fim_t r;
    if (placa_pulso_fim(&r) && r.canal < CANAIS && s.ativa) {
        s.pulsos++;
        if (r.incompleto) { if (s.incompletos < 255) s.incompletos++; }
        else {
            bool saturou = r.saturou[0] || r.saturou[1];
            s.incompletos = 0;
            if (!saturou && s.c[r.canal].deste > s.c[r.canal].sentida) s.c[r.canal].sentida = s.c[r.canal].deste;
            contato(r.canal, saturou);
        }
    }
    if (!s.ativa) return;
    uint32_t agora = placa_us();
    uint8_t qual = 0;
    for (uint8_t i = 0; i < CANAIS; i++) {
        while ((int32_t)(s.c[i].proximo_us - agora) < (int32_t)ANTECEDENCIA) {     /* passou da hora: pula, nunca acumula */
            if (s.c[i].agora) s.perdidos++;
            s.c[i].proximo_us += s.periodo_us;
        }
        if ((int32_t)(s.c[i].proximo_us - s.c[qual].proximo_us) < 0) qual = i;
    }
    if (s.c[qual].proximo_us - agora > ADIANTA || !placa_pulso_livre()) return;
    const canal_prog_t *c = &s.p.canal[qual];
    uint32_t quando = s.c[qual].proximo_us;
    if (c->ativo && s.c[qual].agora && vigia_canal_firme(qual)) {
        /* guarda independente da conta do programa: as duas fases somam no máximo 10% do tempo desde o pulso anterior */
        bool folgado = !s.c[qual].ja_pulsou || quando - s.c[qual].ultimo_us + 20u >= 20u * c->fase_us;
        pulso_t p = { .canal = qual, .pol = true, .duas = true, .fase_us = c->fase_us, .intervalo_us = s.p.intervalo_us, .inicio_us = quando };
        if (c->fase_us <= FASE_MAX_US && folgado && placa_pulso(&p)) { s.c[qual].ultimo_us = quando; s.c[qual].ja_pulsou = true; s.c[qual].deste = forca(qual); }
        else s.perdidos++;
    }
    s.c[qual].proximo_us += s.periodo_us;
}

bool saida_defeito(void) { return s.incompletos >= 3; }
uint16_t saida_fracao(uint8_t i) { return s.c[i].fracao; }
uint32_t saida_pulsos(void) { return s.pulsos; }
uint32_t saida_perdidos(void) { return s.perdidos; }
uint16_t saida_resta_s(void) { return s.ativa && !s.terminando ? (uint16_t)(s.p.sessao_s - s.sessao_ms / 1000u) : 0; }

/* Segundos até a próxima contração, em ciclo, ou até poder tocar de novo, por toque. Zero: ligado agora, no caso do ciclo; pronto para o toque, no outro. */
static uint8_t falta_s(uint8_t i)
{
    const canal_prog_t *c = &s.p.canal[i];
    uint32_t t = s.c[i].ciclo_ms, fim = s.p.ciclo_ds * 100u, a = c->inicio_ds * 100u, ms;
    if (!s.ativa || s.terminando || !c->ativo) return 0;
    if (s.p.por_toque) ms = fim - t;
    else if (t < a) ms = a - t;
    else if (t < a + (uint32_t)(c->subida_ds + c->firme_ds + c->descida_ds) * 100u) ms = 0;
    else ms = fim - t + a;
    ms = (ms + 999u) / 1000u;
    return ms > 255u ? 255u : (uint8_t)ms;
}

canal_estado_t saida_canal(uint8_t i)
{
    return (canal_estado_t){ s.c[i].alvo, s.c[i].agora, s.c[i].saturado, s.c[i].sem_contato, s.c[i].envelope > 0, s.ativa && !s.terminando && puxando(i), falta_s(i) };
}
