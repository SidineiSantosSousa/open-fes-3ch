#include "protocolo.h"
#include "ajustes.h"
#include "cifra.h"
#include "estado.h"
#include "memoria.h"
#include "musculo.h"
#include "pc.h"
#include "placa.h"
#include "radio.h"
#include <string.h>

static struct {
    identidade_t id;
    ajuste_t aj;
    bool tem_id;
    uint32_t partida, olas;
    /* proposta: só vira sessão quando o aplicativo prova que também sabe a chave */
    bool proposta;
    via_t via_prop;
    uint8_t chave_prop[16], app_prop[8];
    uint32_t prop_ms;
    /* sessão */
    bool aberta;
    via_t via;
    uint8_t chave[16];
    uint32_t recebido, enviado, calado_ms, estado_ms;
    struct { uint32_t conta, ms; } marca[8];                        /* quando saíram as últimas mensagens; cobre 2 s */
    uint8_t marca_n;
    uint32_t contou[CANAIS];                /* contador do primeiro ESTADO que contou que o canal perdeu o contato; 0: ainda nenhum */
    uint32_t limite[CANAIS];                /* o mesmo para o limite de tensão */
    bool ainda[CANAIS];                     /* quem manda baixou, e apagou o aviso do limite, sem saber dele: o próximo ESTADO conta mesmo assim */
    uint32_t botao_ms, janela_ms;
    uint16_t crc_programa, recusadas;
    uint32_t agora_ms, ruido, aviso_ms;
    /* PC autorizado pelo botão PAREAR. Só na RAM: ao desligar a placa ele perde a vez, e o celular pareado continua o mesmo */
    bool tem_pc;
    uint8_t pc[8];
    via_t janela_via;                       /* a janela de PAREAR serve a uma ligação só */
    uint32_t pc_pede_ms;
    uint32_t leitura_ms, leitura_resta;     /* mensagens de LEITURA */
    le_fase_t leitura_fase;
    uint8_t leitura_numero;                 /* a fase e o número da última volta */
} p;

static uint16_t u16(const uint8_t *d) { return (uint16_t)(d[0] | d[1] << 8); }
static uint32_t u32(const uint8_t *d) { return (uint32_t)u16(d) | (uint32_t)u16(d + 2) << 16; }
static uint8_t *poe16(uint8_t *d, uint32_t v) { d[0] = (uint8_t)v; d[1] = (uint8_t)(v >> 8); return d + 2; }
static uint8_t *poe32(uint8_t *d, uint32_t v) { return poe16(poe16(d, v), v >> 16); }

void protocolo_inicia(void)
{
    memset(&p, 0, sizeof p);
    p.tem_id = memoria_identidade(&p.id);
    memoria_ajuste(&p.aj);
    p.partida = memoria_partida();
}

bool protocolo_sessao(void) { return p.aberta; }
bool protocolo_sessao_de(via_t via) { return p.aberta && p.via == via; }
bool protocolo_janela(void) { return p.janela_ms != 0; }

/* A assinatura cobre também o sentido da mensagem: uma resposta do aparelho não serve como ordem. */
static void assina(const uint8_t chave[16], uint8_t sentido, const uint8_t *q, size_t n, uint8_t mac[ASSINATURA])
{
    uint8_t t[1 + CABECA + DADOS_MAX], c[16];
    t[0] = sentido;
    memcpy(t + 1, q, n);
    cmac(chave, t, n + 1, c);
    memcpy(mac, c, ASSINATURA);
}

/* Toda ordem, menos PARAR, cita o contador da última mensagem que quem comanda recebeu do aparelho. A idade dessa mensagem
   é o máximo que a ordem pode ter de idade. Sem isso, um intermediário poderia guardar mensagens boas, segurar o PARAR
   e manter o estímulo, ou entregar um ARMAR muito depois. */
static void marca(void)
{
    p.marca[p.marca_n].conta = p.enviado; p.marca[p.marca_n].ms = p.agora_ms;
    p.marca_n = (uint8_t)((p.marca_n + 1) % 8);
}

static uint32_t idade(uint32_t citado)
{
    uint32_t melhor = 0, ms = 0;
    if (citado > p.enviado) return UINT32_MAX;
    for (uint8_t i = 0; i < 8; i++)
        if (p.marca[i].conta && p.marca[i].conta <= citado && p.marca[i].conta > melhor) { melhor = p.marca[i].conta; ms = p.marca[i].ms; }
    return melhor ? p.agora_ms - ms : UINT32_MAX;
}

static bool manda(via_t via, const uint8_t *chave, uint8_t tipo, uint32_t conta, const uint8_t *d, uint8_t n)
{
    uint8_t q[QUADRO_MAX] = { VERSAO, tipo };
    poe32(q + 2, conta);
    q[6] = n;
    memcpy(q + CABECA, d, n);
    size_t k = CABECA + n;
    if (chave) assina(chave, 'D', q, k, q + k); else memset(q + k, 0, ASSINATURA);
    k += ASSINATURA;
    poe16(q + k, crc16(q, k));
    return via == VIA_PC ? pc_envia(q, k + 2) : radio_envia(q, k + 2);
}

static void recusa(via_t via, uint8_t porque) { (void)manda(via, p.tem_id ? p.id.chave : 0, T_RECUSA, 0, &porque, 1); }

static void responde(uint8_t tipo, uint32_t conta, resposta_t r, uint32_t extra)
{
    uint8_t d[10] = { tipo, (uint8_t)r };
    poe32(poe32(d + 2, conta), extra);
    (void)manda(p.via, p.chave, T_RESPOSTA, ++p.enviado, d, sizeof d);
}

static void fecha(void)
{
    if (p.aberta && estado_painel()->estado != ST_ESPERA) {
        estado_t e = estado_painel()->estado;
        if (e != ST_FALHA && e != ST_INICIO) estado_para(p.via == VIA_PC ? M_SEM_PC : M_SEM_COMUNICACAO, 0xFF);
    }
    p.aberta = p.proposta = false;
    memset(p.chave, 0, 16); memset(p.ainda, 0, sizeof p.ainda);
    cifra_esquece();
    /* repouso, esforço e ponto são de quem estava ligado: a próxima sessão pode ser de outra pessoa. Vale também ao abrir, que passa por aqui */
    musculo_inicia();
    p.leitura_fase = LE_PARADO; p.leitura_numero = 0; p.leitura_resta = 0;
}

void protocolo_caiu(via_t via)
{
    if (p.via_prop == via) p.proposta = false;
    if (protocolo_sessao_de(via)) fecha();
}

static bool conhecido(via_t via, const uint8_t quem[8])
{
    return via == VIA_PC ? p.tem_pc && iguais(p.pc, quem, 8) : p.aj.tem_app && iguais(p.aj.app, quem, 8);
}

/* OLA: número de quem chama (8), número sorteado por ele (8). Assinada com a chave do aparelho. */
static void ola(via_t via, const uint8_t *d)
{
    if (!p.partida) { recusa(via, RC_MEMORIA); return; }
    if (via == VIA_PC) p.pc_pede_ms = PC_PEDE_MS;
    if (p.janela_ms && p.janela_via != via) { recusa(via, RC_OUTRO); return; }     /* senão um celular que insiste sozinho gastaria a janela aberta para o PC */
    if (!conhecido(via, d) && !p.janela_ms) { recusa(via, RC_APERTE_PAREAR); return; }
    if (estado_com_energia()) { recusa(via, RC_OCUPADO); return; }   /* ninguém assume uma sessão em andamento */
    uint8_t t[25] = { 'N' }, n[16], resp[24];
    poe32(poe32(poe32(t + 1, p.partida), ++p.olas), p.ruido);        /* a partida é gravada e não se repete; o ruído cobre uma memória estragada */
    cmac(p.id.chave, t, 13, n);
    t[0] = 'S'; memcpy(t + 1, d, 16); memcpy(t + 17, n, 8);
    cmac(p.id.chave, t, 25, p.chave_prop);
    memcpy(p.app_prop, d, 8);
    p.proposta = true; p.via_prop = via; p.prop_ms = 0;
    memcpy(resp, p.id.id, 8); memcpy(resp + 8, n, 8); memcpy(resp + 16, d + 8, 8);
    (void)manda(via, p.id.chave, T_DESAFIO, 0, resp, 24);
}

static void confirma(uint32_t conta)
{
    via_t via = p.via_prop;
    if (estado_com_energia() || (p.aberta && p.via != via)) { p.proposta = false; recusa(via, RC_OCUPADO); return; }   /* o OLA valeu, mas alguém entrou ou armou nesse meio tempo */
    if (!conhecido(via, p.app_prop)) {
        if (!p.janela_ms || p.janela_via != via) return;
        if (via == VIA_PC) {
            p.tem_pc = true; memcpy(p.pc, p.app_prop, 8);
        } else {
            ajuste_t j;
            memoria_ajuste(&j);                                      /* não perder uma calibração feita depois da partida */
            j.tem_app = true; memcpy(j.app, p.app_prop, 8);
            if (!memoria_guarda_ajuste(&j)) { p.proposta = false; memoria_ajuste(&p.aj); recusa(via, RC_MEMORIA); return; }
            p.aj = j;
        }
    }
    fecha();
    p.via = via;
    memcpy(p.chave, p.chave_prop, 16);
    p.aberta = true; p.janela_ms = 0;
    p.recebido = conta; p.enviado = 0; p.calado_ms = 0; p.estado_ms = ESTADO_MS;
    memset(p.marca, 0, sizeof p.marca); memset(p.contou, 0, sizeof p.contou); memset(p.limite, 0, sizeof p.limite);
    responde(T_CONFIRMA, conta, R_FEITO, 0);
    marca();
}

static resposta_t programa(const uint8_t *d, uint8_t n, uint32_t *extra)
{
    /* frequência, intervalo, por toque, ciclo(2), sessão(2); por canal: ativo, área, fase(2), início(2), subida, firme(2), descida */
    if (n != 7 + 10 * CANAIS || d[2] > 1) return R_FORMATO;
    programa_t g = { .freq_hz = d[0], .intervalo_us = d[1], .por_toque = d[2] == 1, .ciclo_ds = u16(d + 3), .sessao_s = u16(d + 5) };
    for (uint8_t i = 0; i < CANAIS; i++) {
        const uint8_t *c = d + 7 + 10 * i;
        if (c[0] > 1) return R_FORMATO;
        g.canal[i] = (canal_prog_t){ c[0] == 1, c[1], u16(c + 2), u16(c + 4), c[6], u16(c + 7), c[9] };
    }
    uint8_t campo = 0, canal = 0xFF;
    resposta_t r = ordem_programa(&g, &campo, &canal);
    if (r == R_FEITO) p.crc_programa = crc16(d, n);                 /* programa recusado não muda o resumo do que está valendo */
    *extra = r == R_FEITO ? p.crc_programa : (uint32_t)(campo | canal << 8);
    return r;
}

static void ordem(uint8_t tipo, uint32_t conta, uint32_t citado, const uint8_t *d, uint8_t n)
{
    resposta_t r = R_FORMATO;
    uint32_t extra = 0;
    switch (tipo) {
    case T_TESTAR:     if (n == 1 && d[0] == 0xA5) r = ordem_testar(); break;      /* 0xA5: "nada ligado nas saídas" */
    case T_PROGRAMA:   r = programa(d, n, &extra); break;
    case T_ARMAR:      /* repete o resumo do programa: arma só o que a pessoa viu na tela */
        if (n == 2) r = !estado_painel()->programa_ok || u16(d) == p.crc_programa ? ordem_armar() : R_FALTA_PROGRAMA;
        break;
    case T_INICIAR:    if (n == 0) r = ordem_iniciar(); break;
    case T_CORRENTE:                                                 /* unidade: 10 uA */
        if (n != 3) break;
        if (d[0] < CANAIS) {
            canal_estado_t c = saida_canal(d[0]);
            extra = (uint32_t)(c.saturado | c.sem_contato << 1);     /* baixar apaga o aviso: quem manda fica sabendo dele aqui */
            if (c.saturado && (!p.limite[d[0]] || citado < p.limite[d[0]])) p.ainda[d[0]] = true;       /* e no próximo ESTADO, porque esta resposta pode se perder */
            /* o canal soltou e está em zero, mas quem manda ainda não sabe: o que ele pediu para baixar chegaria aqui como subida */
            if (c.sem_contato && u16(d + 1) && (!p.contou[d[0]] || citado < p.contou[d[0]])) { r = R_ESTADO; break; }
        }
        r = ordem_corrente(d[0], u16(d + 1) * 10u);
        if (r == R_FEITO && u16(d + 1)) p.contou[d[0]] = 0;          /* se o canal soltar de novo antes do próximo ESTADO, dessa vez ninguém sabe ainda */
        break;
    case T_DISPARAR:   if (n == 1) r = ordem_disparar(d[0]); break;
    case T_ESCUTAR:    if (n == 5) r = ordem_escutar(d[0], d[1], u16(d + 2), d[4]); break;
    case T_ENSINAR:    if (n == 1) r = ordem_ensinar(d[0]); break;
    case T_RECONHECER: if (n == 0) r = ordem_reconhecer(); break;
    case T_CALIBRAR:   if (n == 2) r = ordem_calibrar((int16_t)u16(d)); break;
    default: break;
    }
    responde(tipo, conta, r, extra);
}

static uint8_t poe_estado(uint8_t *d, uint32_t ultimo);

/* O cabo está na mão de quem está na bancada: olhar e parar valem sem chave e sem sessão, até com o celular no comando.
   Pelo rádio não: qualquer um por perto pararia o aparelho. Nada aqui mexe nos contadores nem no prazo da sessão aberta. */
static void olha(void)
{
    if (p.agora_ms - p.aviso_ms < AVISO_MS) return;
    p.aviso_ms = p.agora_ms;
    uint8_t d[DADOS_MAX], k = poe_estado(d, 0);                      /* sem o último contador: um AVISO nunca prova que um PARAR chegou */
    d[k++] = (uint8_t)(!p.aberta ? 0 : p.via == VIA_PC ? 2 : 1);
    if (p.tem_id) memcpy(d + k, p.id.id, 8); else memset(d + k, 0, 8);
    (void)manda(VIA_PC, 0, T_AVISO, 0, d, (uint8_t)(k + 8));
}

static void para_pelo_cabo(uint32_t conta)
{
    uint8_t d[10] = { T_PARAR, (uint8_t)ordem_parar(M_PEDIDO_PC) };
    estado_segura(SEGURA_MS);                                        /* um ARMAR do celular pode estar a caminho: não vale logo depois desta parada */
    poe32(poe32(d + 2, conta), 0);
    (void)manda(VIA_PC, 0, T_RESPOSTA, 0, d, sizeof d);
}

void protocolo_recebe(via_t via, const uint8_t *q, size_t n)
{
    uint8_t mac[ASSINATURA];
    if (n < CABECA + ASSINATURA + 2 || q[0] != VERSAO || q[6] > DADOS_MAX || n != CABECA + q[6] + ASSINATURA + 2u || crc16(q, n - 2) != u16(q + n - 2)) {
        p.recusadas++;
        return;
    }
    uint8_t tipo = q[1], tam = q[6];
    /* conferir a assinatura de um quadro longo atrasa o laço: com pulsos, só os curtos, que são todos os que valem nessa hora */
    estado_t e = estado_painel()->estado;
    if (tam > CURTO && (e == ST_ATIVO || e == ST_TERMINANDO || e == ST_TESTE)) { p.recusadas++; return; }
    uint32_t conta = u32(q + 2);
    const uint8_t *d = q + CABECA, *m = d + tam;
    if (via == VIA_PC && tipo == T_OLHAR) { olha(); return; }
    if (via == VIA_PC && tipo == T_PARAR && !protocolo_sessao_de(VIA_PC)) { para_pelo_cabo(conta); return; }
    if (!p.tem_id) { if (tipo == T_OLA) recusa(via, RC_SEM_CHAVE); return; }
    if (tipo == T_OLA) {
        /* um por vez: a outra ligação espera a sessão acabar. Antes de conferir a assinatura, porque o aplicativo insiste a cada 2 s e isso atrasaria os pulsos */
        if (p.aberta && p.via != via) {
            if (via == VIA_PC && tam == 16 && !estado_com_energia()) {      /* sem pulsos para atrasar: o pedido do PC já reserva a próxima janela de PAREAR */
                assina(p.id.chave, 'A', q, CABECA + tam, mac);
                if (iguais(mac, m, ASSINATURA)) p.pc_pede_ms = PC_PEDE_MS;
            }
            recusa(via, RC_OUTRO); return;
        }
        assina(p.id.chave, 'A', q, CABECA + tam, mac);
        if (tam == 16 && iguais(mac, m, ASSINATURA)) ola(via, d); else p.recusadas++;
        return;
    }
    if (tipo == T_CONFIRMA && p.proposta && p.via_prop == via) {
        assina(p.chave_prop, 'A', q, CABECA + tam, mac);
        if (tam == 0 && conta && iguais(mac, m, ASSINATURA)) { confirma(conta); return; }
    }
    if (!protocolo_sessao_de(via)) { p.recusadas++; return; }
    assina(p.chave, 'A', q, CABECA + tam, mac);
    if (!iguais(mac, m, ASSINATURA)) {
        if (via == VIA_PC && tipo == T_PARAR) para_pelo_cabo(conta); else p.recusadas++;       /* o programa do PC pode ter sido reaberto */
        return;
    }
    if (tipo == T_PARAR) {                                           /* parar vale sempre, mesmo fora de ordem */
        resposta_t r = ordem_parar(via == VIA_PC ? M_PEDIDO_PC : M_PEDIDO_APP);
        if (conta > p.recebido) p.recebido = conta;
        responde(tipo, conta, r, 0);
        return;
    }
    if (conta <= p.recebido) { responde(tipo, conta, R_CONTADOR, p.recebido); return; }
    p.recebido = conta;
    if (tam < 4) { responde(tipo, conta, R_FORMATO, 0); return; }
    uint32_t ms = idade(u32(d));
    if (ms >= VIVO_MS) { responde(tipo, conta, R_VELHA, 0); return; }
    if (ms < p.calado_ms) p.calado_ms = ms;                          /* só isto mantém a sessão; conta da idade, não da chegada */
    if (tipo != T_VIVO) ordem(tipo, conta, u32(d), d + 4, (uint8_t)(tam - 4));
}

static uint8_t poe_estado(uint8_t *d, uint32_t ultimo)
{
    const painel_t *e = estado_painel();
    uint8_t *q = d;
    *q++ = (uint8_t)e->estado; *q++ = (uint8_t)e->motivo; *q++ = e->canal; *q++ = e->passo_teste;
    *q++ = (uint8_t)(e->teste_ok | e->programa_ok << 1 | e->parada_aberta << 2 | (p.janela_ms != 0) << 3 | (e->programa_ok && estado_programa()->por_toque) << 4 |
        1u << 5 | musculo_ocupado() << 6);      /* esta placa lê o músculo; lendo agora */
    *q++ = (uint8_t)e->espera_s;
    q = poe16(q, saida_resta_s());
    q = poe16(q, (uint32_t)e->leitura.vin_mv); q = poe16(q, (uint32_t)e->leitura.par_mv); q = poe16(q, (uint32_t)e->leitura.sai_mv);
    q = poe32(q, ultimo);
    q = poe16(q, saida_perdidos()); q = poe16(q, p.recusadas);
    for (uint8_t i = 0; i < CANAIS; i++) {
        canal_estado_t c = saida_canal(i);
        q = poe16(q, c.alvo_ua / 10u); q = poe16(q, c.agora_ua / 10u);
        *q++ = (uint8_t)((c.saturado || p.ainda[i]) | c.sem_contato << 1 | c.no_tempo << 2 | e->leitura.saude[i] << 3 | c.puxa << 4);
        *q++ = c.falta_s;
    }
    q = poe16(q, (uint16_t)e->desvio_mv);
    return (uint8_t)(q - d);
}

static void manda_estado(void)
{
    uint8_t d[DADOS_MAX], k = poe_estado(d, p.recebido);
    p.enviado++;
    for (uint8_t i = 0; i < CANAIS; i++) {
        canal_estado_t c = saida_canal(i);
        p.contou[i] = !c.sem_contato ? 0 : p.contou[i] ? p.contou[i] : p.enviado;
        p.limite[i] = !c.saturado ? 0 : p.limite[i] ? p.limite[i] : p.enviado;
        p.ainda[i] = false;
    }
    marca();
    (void)manda(p.via, p.chave, T_ESTADO, p.enviado, d, k);
}

/* O sinal do músculo, enquanto lê e por mais um tempo, para o resultado chegar. Quem manda não cita o contador desta mensagem: ela não prova que um ESTADO chegou. */
static void manda_leitura(void)
{
    const le_painel_t *l = musculo_painel();
    uint8_t d[DADOS_MAX], *q = d;
    *q++ = (uint8_t)l->fase; *q++ = (uint8_t)l->fim; *q++ = l->numero; *q++ = l->quais; *q++ = l->vez; *q++ = l->falta_ds;
    q = poe16(q, l->gatilho);
    *q++ = l->levou_ds;
    q = poe16(q, l->pico);
    for (uint8_t i = 0; i < CANAIS; i++) {
        const le_canal_t *c = &l->c[i];
        q = poe16(poe16(q, c->nivel), c->rede);
        *q++ = c->parada; *q++ = c->qualidade;
        q = poe16(poe16(poe16(q, c->repouso), c->esforco), c->gatilho);
    }
    (void)manda(p.via, p.chave, T_LEITURA, ++p.enviado, d, (uint8_t)(q - d));
}

static void leitura_1ms(void)
{
    const le_painel_t *l = musculo_painel();
    bool acabou = l->numero != p.leitura_numero, mudou = acabou || l->fase != p.leitura_fase;       /* aberta e cancelada na mesma volta, a janela só muda o número */
    p.leitura_fase = l->fase; p.leitura_numero = l->numero;
    if (acabou || l->fase != LE_PARADO) p.leitura_resta = LEITURA_RESTO_MS; else if (p.leitura_resta) p.leitura_resta--;
    if (mudou) p.leitura_ms = LEITURA_MS; else if (p.leitura_ms < LEITURA_MS) p.leitura_ms++;
    /* longe do ESTADO: assinar as duas na mesma volta, que às vezes cobre 2 ou 3 ms, atrasaria uma parada */
    bool longe = p.estado_ms >= LONGE_MS && p.estado_ms <= ESTADO_MS - LONGE_MS;
    if (longe && p.leitura_resta && p.leitura_ms >= LEITURA_MS) { p.leitura_ms = 0; manda_leitura(); }
}

void protocolo_1ms(bool botao)
{
    const leitura_t *l = &estado_painel()->leitura;
    p.agora_ms++;
    p.ruido = (p.ruido ^ placa_us() ^ (uint32_t)(l->vin_mv << 20) ^ (uint32_t)(l->par_mv << 10) ^ (uint32_t)l->sai_mv) * 16777619u;
    if (p.janela_ms) p.janela_ms--;
    if (p.pc_pede_ms) p.pc_pede_ms--;
    if (!botao) p.botao_ms = 0;
    else if (p.botao_ms < PAREAR_SEGURA_MS && ++p.botao_ms == PAREAR_SEGURA_MS && !estado_com_energia()) {
        p.janela_ms = PAREAR_JANELA_MS;
        p.janela_via = p.pc_pede_ms ? VIA_PC : VIA_RADIO;
    }
    if (p.proposta && ++p.prop_ms > 5000) p.proposta = false;
    if (!p.aberta) return;
    if (++p.calado_ms >= VIVO_MS) { fecha(); return; }
    if (++p.estado_ms >= ESTADO_MS) { p.estado_ms = 0; manda_estado(); }
    leitura_1ms();
}
