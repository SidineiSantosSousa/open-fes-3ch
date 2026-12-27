/* Testes do núcleo no computador, com a placa simulada. Uso: testes [nome de um teste [pc]]. Com "pc", quem comanda é o PC, pelo cabo. */
#include "simulador.h"
#include "cifra.h"
#include "estado.h"
#include "memoria.h"
#include "protocolo.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int falhas, feitos; static const char *atual;
#define OK(c, ...) do { feitos++; if (!(c)) { falhas++; printf("  FALHOU %s:%d [%s] %s  ", __FILE__, __LINE__, atual, #c); printf(__VA_ARGS__); printf("\n"); } } while (0)
#define LIMPO() OK(M.armar_sem_bate <= 1, "ARMAR sem BATE fora do passo 3"); OK(M.infracoes == 0, "%u infrações, primeira: %s", M.infracoes, M.primeira)

/* ---- quem comanda: X[0] é o celular, pelo rádio, e X[1] é o PC, pelo cabo. C é o que está falando agora ---- */
static const char B64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
static struct {
    uint8_t app[8], na[8], chave_ap[16], chave[16], id[8]; uint32_t conta, do_ap; bool aberta, vivo; char linha[300]; unsigned n;
    uint8_t ult_tipo, resp_tipo, resp, recusa; uint32_t resp_conta, extra; uint8_t estado[64]; uint32_t estado_n, estados, respostas, erros; uint16_t crc_prog;
    uint8_t ultimo_q[80]; size_t ultimo_n; uint32_t ms;
    uint8_t aviso[64], n_aviso; uint32_t avisos, soltas; bool segura;      /* segura: não manda o CONFIRMA sozinho */
} X[2];
static int cx;
#define C X[cx]
#define DO_CABO(...) do { int volta = cx; cx = 1; __VA_ARGS__; cx = volta; } while (0)
#define M_PARAR (cx ? M_PEDIDO_PC : M_PEDIDO_APP)
#define M_MUDO (cx ? M_SEM_PC : M_SEM_COMUNICACAO)
static void escreve(const char *t, size_t n) { if (cx) sim_pc_escreve(t, n); else sim_celular_escreve(t, n); }

static void manda_quadro(const uint8_t *q, size_t n)
{
    char t[200]; size_t k = 0; uint32_t a = 0; unsigned b = 0;
    t[k++] = '~';
    for (size_t i = 0; i < n; i++) { a = a << 8 | q[i]; b += 8; while (b >= 6) { b -= 6; t[k++] = B64[a >> b & 63]; } }
    if (b) t[k++] = B64[a << (6 - b) & 63];
    t[k++] = '\n';
    escreve(t, k);
}
static size_t monta(uint8_t *q, const uint8_t *chave, uint8_t sentido, uint8_t tipo, uint32_t conta, const void *d, uint8_t n)
{
    uint8_t t[80], mac[16];
    q[0] = 1; q[1] = tipo; for (int i = 0; i < 4; i++) q[2 + i] = (uint8_t)(conta >> 8 * i);
    q[6] = n; if (n) memcpy(q + 7, d, n);
    t[0] = sentido; memcpy(t + 1, q, 7u + n); cmac(chave, t, 8u + n, mac); memcpy(q + 7 + n, mac, 8);
    uint16_t c = crc16(q, 15u + n); q[15 + n] = (uint8_t)c; q[16 + n] = (uint8_t)(c >> 8);
    return 17u + n;
}
static uint8_t cita(uint8_t *e, uint32_t qual, const void *d, uint8_t n) { for (int i = 0; i < 4; i++) e[i] = (uint8_t)(qual >> 8 * i); if (n) memcpy(e + 4, d, n); return (uint8_t)(n + 4); }
static void manda(uint8_t tipo, const void *d, uint8_t n) { uint8_t e[60]; if (tipo != T_PARAR && tipo != T_CONFIRMA) { n = cita(e, C.do_ap, d, n); d = e; } C.ultimo_n = monta(C.ultimo_q, C.chave, 'A', tipo, ++C.conta, d, n); manda_quadro(C.ultimo_q, C.ultimo_n); }

static void chegou(const uint8_t *q, size_t n)
{
    if (n < 17 || n != 17u + q[6] || crc16(q, n - 2) != (uint16_t)(q[n - 2] | q[n - 1] << 8)) { C.erros++; return; }
    uint8_t v[80]; uint32_t conta = q[2] | q[3] << 8 | (uint32_t)q[4] << 16 | (uint32_t)q[5] << 24;
    const uint8_t *d = q + 7; C.ult_tipo = q[1];
    if (q[1] == T_DESAFIO) {
        monta(v, C.chave_ap, 'D', q[1], conta, d, q[6]);
        if (memcmp(v, q, n) || memcmp(d + 16, C.na, 8)) { C.erros++; return; }
        uint8_t t[25] = { 'S' }; memcpy(t + 1, C.app, 8); memcpy(t + 9, C.na, 8); memcpy(t + 17, d + 8, 8);
        cmac(C.chave_ap, t, 25, C.chave); memcpy(C.id, d, 8); C.conta = 0; C.do_ap = 0;
        if (!C.segura) manda(T_CONFIRMA, 0, 0);
        return;
    }
    if (q[1] == T_RECUSA) { C.recusa = d[0]; return; }
    if (cx && !conta) {                                    /* só pelo cabo, sem assinatura: AVISO e a resposta de PARAR */
        for (int i = 0; i < 8; i++) if (d[q[6] + i]) C.erros++;
        if (q[1] == T_AVISO) { memcpy(C.aviso, d, q[6]); C.n_aviso = q[6]; C.avisos++; } else if (q[1] == T_RESPOSTA) { C.soltas++; C.resp_tipo = d[0]; C.resp = d[1]; C.resp_conta = d[2] | d[3] << 8 | (uint32_t)d[4] << 16 | (uint32_t)d[5] << 24; } else C.erros++;
        return;
    }
    monta(v, C.chave, 'D', q[1], conta, d, q[6]);
    if (memcmp(v, q, n) || conta <= C.do_ap) { C.erros++; return; }
    C.do_ap = conta;
    if (q[1] == T_ESTADO) { memcpy(C.estado, d, q[6]); C.estados++; C.estado_n = conta; }
    if (q[1] == T_RESPOSTA) {
        C.respostas++; C.resp_tipo = d[0]; C.resp = d[1]; C.resp_conta = d[2] | d[3] << 8 | (uint32_t)d[4] << 16 | (uint32_t)d[5] << 24;
        C.extra = d[6] | d[7] << 8;
        if (d[0] == T_CONFIRMA) { C.aberta = C.vivo = true; }
    }
}
static void recebe(char c);
static void recebe_radio(char c) { int volta = cx; cx = 0; recebe(c); cx = volta; }
static void recebe_cabo(char c) { DO_CABO(recebe(c)); }
static void recebe(char c)
{
    if (c != '\n') { if (C.n < 299) C.linha[C.n++] = c; return; }
    C.linha[C.n] = 0; C.n = 0;
    char *t = strrchr(C.linha, '~'); if (!t) return;
    uint8_t q[200]; size_t k = 0; uint32_t a = 0; unsigned b = 0;
    for (t++; *t; t++) { a = a << 6 | (uint32_t)(strchr(B64, *t) - B64); b += 6; if (b >= 8) { b -= 8; q[k++] = (uint8_t)(a >> b); } }
    chegou(q, k);
}
/* o pulso mais forte de cada canal desde forte_zera, medido na carga, em décimos de mA */
static struct { uint32_t base, ma_x10; } F[3];
static void forte_zera(uint8_t c) { F[c].base = M.pulsos[c]; F[c].ma_x10 = M.ma_x10[c] = 0; }
static void forte_mede(void) { for (int c = 0; c < 3; c++) if (M.pulsos[c] != F[c].base && M.ma_x10[c] > F[c].ma_x10) F[c].ma_x10 = M.ma_x10[c]; }
static void anda(uint32_t ms) { while (ms--) { sim_anda(1); forte_mede(); int volta = cx; for (cx = 0; cx < 2; cx++) if (C.vivo && ++C.ms % 400 == 0) manda(T_VIVO, 0, 0); cx = volta; } }
static void ola(void) { uint8_t d[16], q[80]; for (int i = 0; i < 8; i++) C.na[i] = (uint8_t)rand(); memcpy(d, C.app, 8); memcpy(d + 8, C.na, 8); size_t n = monta(q, C.chave_ap, 'A', T_OLA, 0, d, 16); manda_quadro(q, n); }
static void celular_novo(uint8_t quem)
{
    memset(&C, 0, sizeof C); memset(C.app, quem, 8); memcpy(C.chave_ap, M.pagina[PAG_CHAVE] + 12, 16); sim_celular_recebe = recebe_radio; sim_pc_recebe = recebe_cabo;
}
static void conecta(void) { if (cx) { anda(5); return; } for (int i = 0; i < 4000 && !sim_celular_conectado(); i++) { sim_celular_conecta(); sim_anda(1); } anda(5); }
static void parea(void) { conecta(); if (cx) { ola(); anda(20); } M.botao_parear = true; anda(3100); M.botao_parear = false; ola(); anda(20); OK(C.aberta, "pareamento"); }
static uint8_t pede(uint8_t tipo, const void *d, uint8_t n) { uint32_t r = C.respostas; manda(tipo, d, n); anda(3); return C.respostas > r && C.resp_tipo == tipo ? C.resp : 0xEE; }
#define PED(t) pede(t, 0, 0)
static void meia(void) { sim_meio(); forte_mede(); }      /* uma volta do laço: para uma ordem cair em qualquer ponto entre dois pulsos */
static const painel_t *P(void) { return estado_painel(); }

static void poe16(uint8_t *d, unsigned v) { d[0] = (uint8_t)v; d[1] = (uint8_t)(v >> 8); }
static programa_t padrao(void)
{
    programa_t p = { .freq_hz = 35, .intervalo_us = 80, .ciclo_ds = 100, .sessao_s = 60 };
    p.canal[0] = (canal_prog_t){ true, 16, 300, 0, 10, 40, 10 };
    p.canal[1] = (canal_prog_t){ true, 16, 250, 50, 5, 35, 5 };
    p.canal[2] = (canal_prog_t){ false, 0, 0, 0, 0, 0, 0 };
    return p;
}
#define PROG 37u
static void bytes(const programa_t *p, uint8_t d[PROG])
{
    memset(d, 0, PROG); d[0] = p->freq_hz; d[1] = p->intervalo_us; d[2] = p->por_toque; poe16(d + 3, p->ciclo_ds); poe16(d + 5, p->sessao_s);
    for (int i = 0; i < 3; i++) { uint8_t *c = d + 7 + 10 * i; const canal_prog_t *k = &p->canal[i]; c[0] = k->ativo; c[1] = k->area_cm2; poe16(c + 2, k->fase_us); poe16(c + 4, k->inicio_ds); c[6] = (uint8_t)k->subida_ds; poe16(c + 7, k->firme_ds); c[9] = (uint8_t)k->descida_ds; }
}
static uint16_t crc_de(const programa_t *p) { uint8_t d[PROG]; bytes(p, d); return crc16(d, PROG); }
static uint8_t programa(const programa_t *p) { uint8_t d[PROG]; bytes(p, d); uint8_t r = pede(T_PROGRAMA, d, PROG); if (r == R_FEITO) C.crc_prog = (uint16_t)C.extra; return r; }
static uint8_t arma(void) { uint8_t d[2]; poe16(d, C.crc_prog); return pede(T_ARMAR, d, 2); }
static uint8_t corrente(uint8_t c, unsigned dez_ua) { uint8_t d[3] = { c }; poe16(d + 1, dez_ua); return pede(T_CORRENTE, d, 3); }
static uint8_t corrente_cita(uint32_t citado, uint8_t c, unsigned dez_ua) { uint8_t d[3] = { c }, e[8], q[80]; poe16(d + 1, dez_ua); uint8_t n = cita(e, citado, d, 3); manda_quadro(q, monta(q, C.chave, 'A', T_CORRENTE, ++C.conta, e, n)); anda(3); return C.resp; }
static uint8_t testa_pede(void) { uint8_t a = 0xA5; return pede(T_TESTAR, &a, 1); }
static void teste_anda(void)                        /* a pessoa aperta e solta a parada no passo 4 */
{
    bool ja = false;
    for (int i = 0; i < 90000 && P()->estado == ST_TESTE; i++) {
        if (!ja && P()->passo_teste == 4 && P()->leitura.par_mv > 4000) { anda(700); M.parada_apertada = true; anda(500); M.parada_apertada = false; anda(5); ja = true; }
        anda(1);
    }
}
static void pronto(void)                            /* pareado, testado, programado */
{
    sim_zera(); for (int i = 0; i < 3; i++) M.ohms[i] = 0;
    celular_novo(7); parea(); anda(11000); OK(testa_pede() == R_COMECOU, "resp %d", C.resp); teste_anda(); OK(P()->teste_ok, "motivo %d canal %d", P()->motivo, P()->canal); OK(M.armar_sem_bate == 1, "%u", M.armar_sem_bate);
    M.ohms[0] = M.ohms[1] = M.ohms[2] = 500;
    programa_t p = padrao(); OK(programa(&p) == R_FEITO, "resp %d extra %u", C.resp, C.extra);
}
static void ativo(unsigned ma0, unsigned ma1)
{
    pronto(); OK(arma() == R_COMECOU, "resp %d", C.resp); anda(700); OK(P()->estado == ST_ARMADO, "estado %d motivo %d", P()->estado, P()->motivo);
    OK(PED(T_INICIAR) == R_FEITO, "resp %d", C.resp); OK(P()->estado == ST_ATIVO, "estado %d", P()->estado);
    for (unsigned k = 2; k <= ma0; k += 2) OK(corrente(0, k * 100) == R_FEITO, "resp %d", C.resp);
    for (unsigned k = 2; k <= ma1; k += 2) OK(corrente(1, k * 100) == R_FEITO, "resp %d", C.resp);
}
static uint32_t total(void) { return M.pulsos[0] + M.pulsos[1] + M.pulsos[2]; }
static void morto(const char *q)                    /* depois de parar: nada de energia nem pulso, e nada volta sozinho */
{
    uint32_t n = total(), a = M.armadas; anda(60); OK(!M.ilhas, "%s: ilhas com energia", q); anda(15000);
    OK(total() == n && M.armadas == a, "%s: voltou sozinho", q);
}

/* ---- testes ---- */
static void hex(const char *h, uint8_t *d) { while (*h) { unsigned v; sscanf(h, "%2x", &v); *d++ = (uint8_t)v; h += 2; } }
static void t_cifra(void)
{
    uint8_t k[16], m[64], s[16], e[16];
    hex("000102030405060708090a0b0c0d0e0f", k); hex("00112233445566778899aabbccddeeff", m); hex("69c4e0d86a7b0430d8cdb78070b4c55a", e);
    aes128(k, m, s); OK(!memcmp(s, e, 16), "FIPS-197 C.1");
    hex("2b7e151628aed2a6abf7158809cf4f3c", k);
    hex("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710", m);
    static const struct { int n; const char *r; } v[] = { { 0, "bb1d6929e95937287fa37d129b756746" }, { 16, "070a16b46b4d4144f79bdd9dd04a287c" }, { 40, "dfa66747de9ae63030ca32611497c827" }, { 64, "51f0bebf7e3b9d92fc49741779363cfe" } };
    for (int i = 0; i < 4; i++) { hex(v[i].r, e); cmac(k, m, (size_t)v[i].n, s); OK(!memcmp(s, e, 16), "RFC 4493 n=%d", v[i].n); }
    OK(crc16((const uint8_t *)"123456789", 9) == 0x29B1, "crc");
}
static void t_programa(void)
{
    uint8_t c; programa_t p;
#define RUIM(mexe, erro) do { p = padrao(); mexe; OK(programa_erro(&p, &c) == (erro), "deu %d", programa_erro(&p, &c)); } while (0)
    RUIM(, P_OK); RUIM(p.freq_hz = 0, P_FREQ); RUIM(p.freq_hz = 101, P_FREQ); RUIM(p.intervalo_us = 79, P_INTERVALO); RUIM(p.intervalo_us = 201, P_INTERVALO);
    RUIM(p.ciclo_ds = 9, P_CICLO); RUIM(p.ciclo_ds = 3001, P_CICLO); RUIM(p.sessao_s = 0, P_SESSAO); RUIM(p.sessao_s = 3601, P_SESSAO);
    RUIM(p.canal[0].ativo = p.canal[1].ativo = false, P_NENHUM_CANAL); RUIM(p.canal[0].fase_us = 119, P_FASE); RUIM(p.canal[0].fase_us = 120, P_OK); RUIM(p.canal[0].fase_us = 501, P_FASE);
    RUIM(p.canal[0].area_cm2 = 0, P_AREA); RUIM(p.canal[0].firme_ds = 81, P_TEMPOS); RUIM(p.canal[0].subida_ds = 101, P_TEMPOS);
    RUIM((p.freq_hz = 100, p.canal[0].fase_us = 500), P_OK); RUIM((p.canal[0].subida_ds = p.canal[0].firme_ds = p.canal[0].descida_ds = 0), P_TEMPOS);
    RUIM((p.canal[0].subida_ds = p.canal[0].firme_ds = 0), P_OK); RUIM((p.canal[0].subida_ds = p.canal[0].descida_ds = 0, p.canal[0].firme_ds = 1), P_OK);
    /* por toque: tempo para a corrente sair do zero, e tempo firme para um pulso no alto em toda contração */
    static const struct { uint8_t hz, sobe, firme; bool vale; } T[] = { { 35, 0, 0, false }, { 35, 10, 0, false }, { 35, 10, 1, false }, { 35, 10, 2, true }, { 35, 0, 4, false }, { 35, 0, 5, true }, { 35, 2, 2, false }, { 35, 3, 2, true },
        { 100, 100, 1, false }, { 100, 100, 2, true }, { 10, 10, 1, false }, { 10, 10, 2, true }, { 9, 10, 2, false }, { 9, 10, 3, true }, { 1, 10, 10, false }, { 1, 10, 11, true } };
    for (unsigned i = 0; i < sizeof T / sizeof *T; i++) { p = padrao(); p.por_toque = true; p.ciclo_ds = 300; p.freq_hz = T[i].hz; p.canal[0].subida_ds = T[i].sobe; p.canal[0].firme_ds = T[i].firme; uint8_t e = programa_erro(&p, &c); OK(e == (T[i].vale ? P_OK : P_TEMPOS) && (T[i].vale || c == 0), "%u Hz, sobe %u, firme %u: %u, canal %u", T[i].hz, T[i].sobe, T[i].firme, e, c); }
    canal_prog_t k = { true, 10, 500, 0, 0, 10, 0 }; OK(canal_teto_ua(&k) == 50000, "%u", canal_teto_ua(&k));
    OK(fracao_do_pedido(0) == 0 && fracao_do_pedido(90000) == fracao_do_pedido(50000) && fracao_do_pedido(50000) < 6900, "%u", fracao_do_pedido(50000));
}
static void t_memoria(void)
{
    sim_zera(); uint32_t antes = 0x41;                    /* 0x40 gravado na fábrica; a partida já gastou uma */
    for (int i = 0; i < 700; i++) { uint32_t n = memoria_partida(); OK(n == antes + 1, "%u depois de %u", n, antes); antes = n; }
    uint32_t usados = antes;                              /* falta de energia em qualquer ponto: o número nunca se repete */
    for (int v = 0; v < 900; v++) {
        M.falta_energia = 1 + v % 6; sim_reinicia(); M.falta_energia = -1;
        sim_reinicia(); uint32_t n = memoria_partida(); OK(n > usados, "voltou de %u para %u", usados, n); usados = n;
    }
    memset(M.pagina[PAG_CONTA_A], 0xFF, PAGINA_BYTES); memset(M.pagina[PAG_CONTA_B], 0xFF, PAGINA_BYTES); OK(memoria_partida() == 0, "contagem em branco tem de ser defeito");
    sim_zera(); antes = memoria_partida(); M.pagina[PAG_CONTA_A][16] ^= 1; OK(memoria_partida() > antes, "registro estragado fez a conta voltar");
    sim_zera(); ajuste_t a = { -37, true, { 1, 2, 3, 4, 5, 6, 7, 8 } }, b;
    for (int i = 0; i < 200; i++) { a.desvio_dif_mv = (int16_t)(i - 100); OK(memoria_guarda_ajuste(&a), "gravação %d", i); memoria_ajuste(&b); OK(b.desvio_dif_mv == i - 100 && b.tem_app && !memcmp(a.app, b.app, 8), "%d", b.desvio_dif_mv); }
    for (int i = 0; i < 1500; i++) {                      /* faltar energia ao guardar: fica o valor velho ou o novo, nunca nenhum */
        int16_t velho = (int16_t)(i % 100), novo = (int16_t)(velho + 1); a.desvio_dif_mv = velho; (void)memoria_guarda_ajuste(&a); sim_guarda_com_falta(novo, 1 + i % 11);
        memoria_ajuste(&b); OK(b.tem_app && (b.desvio_dif_mv == velho || b.desvio_dif_mv == novo), "%d: %d", i, b.desvio_dif_mv); sim_reinicia();
    }
}
static void t_autoteste(void) { pronto(); OK(P()->motivo == M_TESTE_OK, "%d", P()->motivo); OK(P()->canal == 0xFF, "%u", P()->canal); OK(M.pulsos_teste > 100, "%u", M.pulsos_teste); LIMPO(); morto("teste"); LIMPO(); }

static void defeito(const char *nome, void (*poe)(int), int canal, int espera)
{
    sim_zera(); celular_novo(7); parea(); anda(11000); poe(canal); (void)testa_pede(); teste_anda(); anda(1500);
    /* sem a memória da trava, SAUDE pode voltar entre duas leituras: aí o passo 8 acusa o corte, não a memória */
    OK((P()->motivo == (motivo_t)espera || (espera == M_T8_TRAVA && P()->motivo == M_T8_FASE)) && !P()->teste_ok, "%s canal %d: motivo %d, esperado %d", nome, canal + 1, P()->motivo, espera);
    programa_t p = padrao(); (void)programa(&p); uint8_t r = arma(); OK(r == R_TRAVADO || r == R_FALTA_TESTE, "%s: armar deu %d", nome, r);
    OK(M.infracoes == 0, "%s: %s", nome, M.primeira);
}
#define DEF(n, c) static void n(int i) { (void)i; c; }
DEF(d_q1, M.q1_curto = true) DEF(d_q2, M.q2_curto = true) DEF(d_q3, M.q3_curto = true) DEF(d_parada, M.parada_soldada = true)
DEF(d_saude, M.saude_morta[i] = true) DEF(d_rep, M.sem_repeticao[i] = true) DEF(d_fase, M.sem_fase[i] = true) DEF(d_trava, M.sem_trava[i] = true)
DEF(d_eco, M.eco_morto[i] = true) DEF(d_ecop, M.eco_preso[i] = true) DEF(d_sat, M.satura_morto[i] = true) DEF(d_satp, M.satura_preso[i] = true) DEF(d_carga, M.ohms[i] = 500)
static void t_defeitos(void)
{
    defeito("Q1 em curto", d_q1, 0, M_T1_CHAVE); sim_zera(); M.q1_curto = true; sim_anda(1500); OK(P()->motivo == M_CHAVE_LIGADA && P()->estado == ST_FALHA, "Q1 em curto na espera: %d", P()->motivo); defeito("Q2 em curto", d_q2, 0, M_T2_ARMAR); defeito("Q3 em curto", d_q3, 0, M_T3_BATE);
    defeito("parada soldada", d_parada, 0, M_SEM_PARADA_NO_TESTE);
    for (int c = 0; c < 3; c++) {
        defeito("SAUDE morta", d_saude, c, M_SEM_SAUDE); defeito("sem corte de repetição", d_rep, c, M_T7_REPETICAO); defeito("sem corte de fase", d_fase, c, M_T8_FASE);
        defeito("sem memória da trava", d_trava, c, M_T8_TRAVA); defeito("ECO morto", d_eco, c, M_T6_ECO); defeito("ECO preso", d_ecop, c, M_T5_AVISOS);
        defeito("SATUROU morto", d_sat, c, M_T6_SATUROU); defeito("SATUROU preso", d_satp, c, M_T5_AVISOS); defeito("carga ligada na saída", d_carga, c, M_T6_SATUROU);
    }
}
static void t_sessao(void)
{
    ativo(20, 10); anda(60);
    uint32_t ma = 0, n0 = M.pulsos[0], n1 = M.pulsos[1]; bool junto = false;
    for (int i = 0; i < 20000; i++) { anda(1); if (M.ma_x10[0] > ma) ma = M.ma_x10[0]; canal_estado_t a = saida_canal(0), b = saida_canal(1); (void)a; (void)b; if (M.liga[0] && M.liga[1]) junto = true; }
    OK(ma > 190 && ma < 206, "%u décimos de mA", ma); OK(!junto, "dois canais juntos");
    n0 = M.pulsos[0] - n0; n1 = M.pulsos[1] - n1; OK(n0 > 380 && n0 < 422, "%u pulsos no canal 1", n0); OK(n1 > 290 && n1 < 318, "%u pulsos no canal 2", n1); OK(M.pulsos[2] > 0 && saida_canal(2).agora_ua == 0, "canal 3");
    OK(M.carga[0] < 8 && M.carga[0] > -8, "carga líquida %.2f uC", M.carga[0]);
    anda(45000); OK(P()->estado == ST_ESPERA && P()->motivo == M_FIM_SESSAO, "estado %d motivo %d", P()->estado, P()->motivo); LIMPO(); OK(saida_perdidos() == 0, "%u pulsos perdidos", saida_perdidos());
    OK(C.erros == 0, "%u quadros ruins", C.erros); OK(C.estados > 200, "%u estados", C.estados); morto("fim da sessão");
    OK(arma() == R_COMECOU, "armar de novo por ordem: %d", C.resp); anda(700); OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp); OK(saida_canal(0).alvo_ua == 0 && saida_canal(1).alvo_ua == 0, "corrente não voltou a zero"); LIMPO();
}
static void t_corrente(void)
{
    ativo(10, 0); OK(corrente(0, 1300) == R_PASSO, "%d", C.resp); OK(corrente(2, 100) == R_CANAL, "%d", C.resp); OK(corrente(9, 100) == R_CANAL, "%d", C.resp);
    while (saida_canal(0).agora_ua) anda(1);
    OK(corrente(0, 0) == R_FEITO, "%d", C.resp); while (!saida_canal(0).no_tempo) anda(1);
    anda(1200); for (unsigned k = 200; k <= 1200; k += 200) (void)corrente(0, k);
    anda(200); uint32_t a0 = saida_canal(0).agora_ua; anda(1000); a0 = saida_canal(0).agora_ua - a0; OK(a0 > 4900 && a0 < 5100, "subiu %u uA em 1 s", a0);
    anda(500); OK(corrente(0, 200) == R_FEITO, "%d", C.resp); anda(1); OK(saida_canal(0).agora_ua <= 2000, "descer tem de ser na hora: %u", saida_canal(0).agora_ua);
    for (unsigned k = 400; k <= 5000; k += 200) OK(corrente(0, k) == R_FEITO, "%u: %d", k, C.resp);
    OK(corrente(0, 5100) == R_FAIXA, "%d", C.resp); programa_t p = padrao(); { uint32_t rs = C.respostas; (void)programa(&p); OK(C.respostas == rs && P()->estado == ST_ATIVO, "trocar programa com corrente"); }; LIMPO();
}
static void para_com(const char *nome, int motivo, void (*poe)(int), int i, uint32_t prazo)
{
    ativo(16, 10); anda(3200); poe(i); uint32_t t = 0; while (P()->estado == ST_ATIVO && t < 4000) { anda(1); t++; }
    OK(P()->motivo == (motivo_t)motivo && t <= prazo, "%s: motivo %d em %u ms", nome, P()->motivo, t); morto(nome); OK(M.infracoes == 0, "%s: %s", nome, M.primeira);
    if (E_FALHA(motivo)) { OK(arma() == R_TRAVADO, "%d", C.resp); OK(PED(T_RECONHECER) == R_FEITO, "%d", C.resp); OK(arma() == R_FALTA_TESTE, "%s: %d", nome, C.resp); }
}
DEF(p_parada, M.parada_apertada = true) DEF(p_alta, M.par_mv = 5800) DEF(p_dif, M.queda_mv = 700) DEF(p_sobre, M.queda_mv = 1200) DEF(p_trava, M.apaga_saude = i + 1) DEF(p_mudo, C.vivo = false) DEF(p_cai, sim_celular_solta())
DEF(p_atraso, sim_atrasa(25)) DEF(p_app, manda(T_PARAR, 0, 0))
static void t_paradas(void)
{
    para_com("parada física", M_PARADA_FISICA, p_parada, 0, 3); para_com("5 V alto", M_PAR_ALTA, p_alta, 0, 13); para_com("diferença alta", M_SOBRECARGA_DIF, p_dif, 0, 40); para_com("sobrecarga", M_SOBRECARGA, p_sobre, 0, 25);
    for (int c = 0; c < 3; c++) para_com("trava da ilha", M_TRAVA_CANAL, p_trava, c, 6);
    para_com("sem mensagens", M_MUDO, p_mudo, 0, 1600); if (!cx) para_com("celular caiu", M_SEM_COMUNICACAO, p_cai, 0, 5); para_com("laço atrasado", M_LACO_ATRASADO, p_atraso, 0, 1);
    para_com("ECO morto", M_ECO, d_eco, 0, 4000); para_com("ECO preso", M_ECO, d_ecop, 2, 400); para_com("ordem de parar", M_PARAR, p_app, 0, 3);
}
static void t_trava_espera(void)
{
    ativo(10, 0); anda(3000); M.apaga_saude = 1; anda(10); OK(P()->motivo == M_TRAVA_CANAL && P()->canal == 0, "%d", P()->motivo); OK(PED(T_RECONHECER) == R_FEITO, "%d", C.resp);
    OK(testa_pede() == R_ESPERE, "%d", C.resp); anda(10100); OK(testa_pede() == R_COMECOU, "%d", C.resp);
    sim_zera(); celular_novo(7); parea(); OK(testa_pede() == R_ESPERE, "logo ao ligar: %d", C.resp);
}
static void t_regras(void)                          /* achados da revisão, um a um */
{
    ativo(10, 0); anda(2000); uint32_t arm = M.armadas; (void)PED(T_PARAR); OK(arma() == R_COMECOU, "%d", C.resp); anda(290); OK(M.armadas == arm, "armou antes dos 300 ms"); anda(400); OK(P()->estado == ST_ARMADO, "%d", P()->estado); LIMPO();
    /* programa absurdo entregue direto, sem passar pela conferência: a guarda dos 10% tem de segurar sozinha */
    ativo(0, 0); programa_t x = padrao(); x.freq_hz = 200; x.canal[0].fase_us = 500; x.canal[0].subida_ds = 0; x.canal[1].ativo = false; saida_comeca(&x); (void)corrente(0, 200); anda(500); uint32_t antes = M.pulsos[0]; anda(1000); OK(M.pulsos[0] > antes && M.pulsos[0] - antes <= 101, "%u pulsos em 1 s", M.pulsos[0] - antes);
    /* fim da sessão: a corrente não pode subir na rampa final */
    pronto(); programa_t p = padrao(); p.sessao_s = 23; p.canal[0].descida_ds = 50; OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); (void)PED(T_INICIAR); anda(21800);
    for (unsigned k = 200; k <= 3000; k += 200) (void)corrente(0, k);
    while (P()->estado == ST_ATIVO) anda(1);
    uint32_t a0 = saida_canal(0).agora_ua, m = 0, tf = 0, meio = 0, fim = 0; OK(a0 > 1000, "%u", a0); while (P()->estado == ST_TERMINANDO) { anda(1); if (saida_canal(0).agora_ua > m) m = saida_canal(0).agora_ua; if (++tf == 2500) meio = saida_canal(0).agora_ua; if (tf == 4600) fim = saida_canal(0).agora_ua; }
    OK(m <= a0 + 10, "subiu de %u para %u na rampa final", a0, m); OK(tf > 4990 && tf < 5010 && meio > a0 * 48 / 100 && meio < a0 * 52 / 100 && fim < a0 / 10, "rampa final de %u ms: %u, na metade %u, perto do fim %u", tf, a0, meio, fim); OK(P()->motivo == M_FIM_SESSAO, "%d", P()->motivo);
    /* SAUDE que pisca uma vez só já é trava */
    for (uint32_t t = 1; t <= 3; t++) { ativo(16, 0); anda(3000); M.pisca_ms[1] = t; anda(5); OK(P()->motivo == M_TRAVA_CANAL && P()->canal == 1, "piscou %u ms: %d", t, P()->motivo); LIMPO(); }
    /* toque curto na parada antes de ARMAR subir */
    for (unsigned t = 5; t < 400; t += 45) { pronto(); uint32_t k = M.armadas; OK(arma() == R_COMECOU, "%d", C.resp); anda(t); M.parada_apertada = true; anda(3); M.parada_apertada = false; anda(1500); OK(P()->motivo == M_PARADA_FISICA && M.armadas == k, "toque aos %u ms: motivo %d", t, P()->motivo); }
    /* chave que não desliga, e nova ordem de armar em seguida */
    ativo(10, 0); anda(500); M.q1_curto = true; (void)PED(T_PARAR); OK(arma() == R_COMECOU, "%d", C.resp); anda(900); OK(P()->motivo == M_CHAVE_LIGADA, "%d", P()->motivo);
    ativo(10, 0); anda(500); M.q1_curto = true; (void)PED(T_PARAR); anda(600); OK(arma() == R_COMECOU, "%d", C.resp); anda(300); OK(P()->motivo == M_CHAVE_LIGADA, "armar 600 ms depois: %d", P()->motivo);
    /* na rampa final dá para baixar, nunca subir */
    pronto(); p = padrao(); p.sessao_s = 24; OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); (void)PED(T_INICIAR); anda(1300); for (unsigned k = 200; k <= 1000; k += 200) (void)corrente(0, k);
    while (P()->estado == ST_ATIVO) anda(1);
    OK(saida_canal(0).agora_ua > 5000, "%u", saida_canal(0).agora_ua); OK(corrente(0, 1100) == R_ESTADO, "subiu na rampa final: %d", C.resp); OK(corrente(0, 400) == R_FEITO && saida_canal(0).agora_ua <= 4000, "%d %u", C.resp, saida_canal(0).agora_ua); OK(corrente(0, 0) == R_FEITO && saida_canal(0).agora_ua == 0, "%d", C.resp); LIMPO();
    /* SAUDE que nunca firma não pode deixar o aparelho armando para sempre */
    pronto(); M.saude_tremula = true; (void)arma(); anda(1700); OK(P()->estado == ST_FALHA && !M.ilhas, "estado %d", P()->estado);
    /* repique ao soltar a parada no passo 4 */
    sim_zera(); celular_novo(7); parea(); anda(11000); (void)testa_pede(); while (P()->passo_teste != 4) anda(1);
    M.parada_apertada = true; anda(300); for (int i = 0; i < 5; i++) { M.parada_apertada = false; anda(4); M.parada_apertada = true; anda(3); } M.parada_apertada = false;
    for (int i = 0; i < 9000 && P()->estado == ST_TESTE; i++) anda(1);
    OK(P()->teste_ok, "repique: motivo %d", P()->motivo);
}
static void t_eletrodo(void)
{
    ativo(20, 10); anda(3000); while (saida_canal(0).agora_ua < 19000) anda(1); anda(500); M.ohms[0] = 0; anda(400);
    canal_estado_t e = saida_canal(0); OK(e.sem_contato && e.alvo_ua == 0, "soltou: alvo %u", e.alvo_ua); OK(P()->estado == ST_ATIVO && saida_canal(1).alvo_ua == 10000, "o outro canal segue");
    uint32_t n = M.pulsos[0]; M.ohms[0] = 500; anda(12000); OK(M.pulsos[0] == n, "voltou sozinho ao encostar"); OK(corrente(0, 200) == R_FEITO && !saida_canal(0).sem_contato && C.extra == 2, "%d, estava solto: %u", C.resp, C.extra);
    ativo(0, 0); while (!saida_canal(0).no_tempo) anda(1);
    anda(1200); for (unsigned k = 200; k <= 3000; k += 200) (void)corrente(0, k);
    while (saida_canal(0).agora_ua < 11000) anda(1);
    M.ohms[0] = 0; uint32_t m = 0;
    for (int i = 0; i < 1500; i++) { anda(1); if (saida_canal(0).agora_ua > m) m = saida_canal(0).agora_ua; }
    OK(saida_canal(0).sem_contato && m < 12500, "soltou na subida: pediu até %u, alvo %u", m, saida_canal(0).alvo_ua);
    pronto(); programa_t p = padrao(); p.canal[0].subida_ds = p.canal[0].descida_ds = 0; OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); (void)PED(T_INICIAR); M.ohms[0] = 0; anda(4500);
    for (unsigned k = 200; k <= 2000; k += 200) (void)corrente(0, k);
    anda(7000); OK(saida_canal(0).sem_contato && saida_canal(0).alvo_ua == 0, "sem rampa, solto desde o começo: alvo %u", saida_canal(0).alvo_ua);
    ativo(20, 0); M.ohms[0] = 2400; anda(25000); e = saida_canal(0);             /* 36 V / 2400 = 15 mA: falta tensão */
    OK(e.saturado && !e.sem_contato && e.alvo_ua > 13000 && e.alvo_ua < 15000, "saturado %d solto %d alvo %u", e.saturado, e.sem_contato, e.alvo_ua); OK(corrente(0, 1550) == R_SATURADO, "subir com saturação: %d", C.resp); OK(corrente(1, 0) == R_FEITO && C.extra == 0, "o outro canal: %u", C.extra); OK(corrente(0, 400) == R_FEITO && C.extra == 1, "%d, saturava e a ordem apagou: %u", C.resp, C.extra); OK(corrente(0, 300) == R_FEITO && C.extra == 0, "%u", C.extra);
    OK(!saida_canal(0).saturado, "saturação some ao baixar"); OK(corrente(0, 500) == R_FEITO, "subir de novo: %d", C.resp);
    /* faltou tensão, e quem manda baixou sem saber: a ordem apaga o aviso e a resposta pode se perder. O ESTADO seguinte ainda conta, uma vez. Para quem já sabia, não repete */
    int cegos = 0, sabidos = 0;
    for (unsigned k = 0; k < 24; k++) {                                  /* três vezes por sessão, e num canal de cada vez */
        uint8_t c = k / 3 & 1; const uint8_t *bits = &C.estado[26 + 6 * c];
        if (k % 3 == 0) { p = padrao(); p.sessao_s = 600; pronto(); OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp); M.ohms[c] = 2400; for (uint8_t i = 0; i < 2; i++) for (unsigned q = 200; q <= 1000; q += 200) OK(corrente(i, q) == R_FEITO, "%d", C.resp); }
        anda(3000); while (saida_canal(c).agora_ua < 9900) anda(1); for (unsigned q = 1200; q <= 1800; q += 200) { OK(corrente(c, q) == R_FEITO || C.resp == R_SATURADO || C.resp == R_PASSO, "%d", C.resp); anda(100); }
        uint32_t antes = C.do_ap; for (int i = 0; i < 9000 && !saida_canal(c).saturado; i++) { antes = C.do_ap; anda(1); } OK(saida_canal(c).saturado, "não faltou tensão");
        bool perdido = k % 4 == 3; if (perdido) while (!(*bits & 1)) { antes = C.do_ap; anda(1); } else anda(11 * k);      /* perdido: o ESTADO que contou não chegou a quem manda, e a ordem cita o de antes */
        bool sabe = (*bits & 1) && !perdido; sabe ? sabidos++ : cegos++; if (k % 2) OK(corrente(!c, 900) == R_FEITO && C.extra == 0, "o outro canal: %u", C.extra);
        uint8_t r = perdido ? corrente_cita(antes, c, 800) : corrente(c, 800); OK(r == R_FEITO && C.extra == 1 && !saida_canal(c).saturado, "%d %u", r, C.extra); bool dizia = *bits & 1;
        for (int volta = 0; volta < 3; volta++) { uint32_t n = C.estados; while (C.estados == n) { OK((*bits & 1) == dizia, "mudou sem ESTADO novo"); anda(1); } dizia = *bits & 1; OK(dizia == (!sabe && volta == 0), "sabia %d, ESTADO %d depois da ordem: %d", sabe, volta + 1, dizia); OK(!(C.estado[26 + 6 * !c] & 1), "o aviso é só do canal que chegou ao limite"); }
        OK(corrente(c, 1000) == R_FEITO && C.extra == 0, "subir de novo: %d %u", C.resp, C.extra); LIMPO();
    } OK(cegos >= 9 && sabidos >= 4, "%d e %d", cegos, sabidos);
    /* o aviso que ficou por contar não passa para a sessão seguinte */
    for (int i = 0; i < 3; i++) {
        ativo(10, 0); M.ohms[0] = 2400; while (saida_canal(0).agora_ua < 9900) anda(1); for (unsigned q = 1200; q <= 1800; q += 200) { (void)corrente(0, q); anda(100 + 7 * i); } while (!saida_canal(0).saturado) anda(1); OK(!(C.estado[26] & 1), "o ESTADO chegou antes");
        OK(corrente(0, 800) == R_FEITO && C.extra == 1, "%d %u", C.resp, C.extra); C.aberta = false; protocolo_caiu(cx ? VIA_PC : VIA_RADIO); uint32_t n = C.estados; parea(); while (C.estados == n) anda(1); OK(!(C.estado[26] & 1), "o limite de antes passou para a sessão nova");
    }
    for (unsigned bons = 1; bons <= 5; bons += 2) {                       /* contato intermitente: 1 pulso bom a cada 2, 4 ou 6 (cada pulso conta 2 fases) */
        ativo(20, 0); while (!(saida_canal(0).no_tempo && saida_canal(0).agora_ua > 19900)) anda(1);
        anda(500); for (uint32_t i = 0, base = M.pulsos[0]; i < 2500 && !saida_canal(0).sem_contato; i++) { M.ohms[0] = (M.pulsos[0] - base) / 2 % (bons + 1) == bons ? 500 : 0; anda(1); }
        OK(saida_canal(0).sem_contato && saida_canal(0).alvo_ua == 0, "1 pulso bom em %u: alvo %u", bons + 1, saida_canal(0).alvo_ua);
    }
    for (unsigned passo = 50; passo <= 200; passo += 50) {
        ativo(0, 0); M.ohms[0] = 0; for (unsigned k = passo; k <= 1600 && !saida_canal(0).sem_contato; k += passo) { (void)corrente(0, k); anda(700); }
        anda(12000); e = saida_canal(0); OK(e.alvo_ua == 0 && (e.sem_contato), "solto desde o começo, passo %u: alvo %u", passo * 10, e.alvo_ua);
    }
    /* soltou e quem manda ainda não sabe: um pedido de baixar para 2 mA não pode virar uma subida de zero a 2 mA. Três vezes por sessão: vale também depois de o canal voltar */
    int cegas = 0;
    for (unsigned k = 0; k < 18; k++) {
        uint8_t c = k / 3 & 1, *conta = &C.estado[26 + 6 * c];      /* conta: os avisos deste canal no último ESTADO que chegou */
        if (k % 3 == 0) { p = padrao(); p.sessao_s = 600; pronto(); OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp); }
        M.ohms[c] = 500; for (uint8_t i = 0; i < 2; i++) for (unsigned q = saida_canal(i).alvo_ua / 10u + 200; q <= (i ? 1000u : 2000u); q += 200) OK(corrente(i, q) == R_FEITO, "%d", C.resp);
        anda(3000); while (saida_canal(c).agora_ua < (c ? 8900u : 18000u)) anda(1); anda(500 + 37 * k); M.ohms[c] = 0; while (!saida_canal(c).sem_contato) anda(1);
        OK(corrente(!c, 900) == R_FEITO, "%d", C.resp);          /* esta resposta é mais nova que a perda, mas não conta dela */
        bool ja = *conta & 2; uint8_t r = corrente(c, 200); OK(r == (ja ? R_FEITO : R_ESTADO) && C.extra == 2, "sabia %d: %d, extra %u", ja, r, C.extra); if (ja) continue;
        cegas++; OK(saida_canal(c).sem_contato && saida_canal(c).alvo_ua == 0, "alvo %u", saida_canal(c).alvo_ua); OK(corrente(c, 0) == R_FEITO && saida_canal(c).sem_contato, "zerar vale: %d", C.resp);
        uint32_t antes = C.do_ap; for (int i = 0; i < 400 && !(*conta & 2); i++) { antes = C.do_ap; anda(1); } uint32_t desde = C.do_ap; OK(desde == antes + 1, "%u %u", antes, desde); anda(k % 4 * 150);
        OK(corrente_cita(antes, c, 200) == R_ESTADO && saida_canal(c).alvo_ua == 0, "ordem de antes do ESTADO que contou: %d", C.resp); OK(corrente_cita(desde, c, 200) == R_FEITO && !saida_canal(c).sem_contato, "de quem já sabe: %d", C.resp);
        LIMPO();
    } OK(cegas >= 9, "só %d", cegas);
    /* 100 pulsos por segundo e SATUROU preso: depois de uma subida aceita, o canal zera de novo sem nenhum ESTADO no meio. Quem cita o de antes sabe da outra perda, e não desta */
    int sem_meio = 0; pronto(); p = padrao(); p.freq_hz = 100; p.ciclo_ds = 600; p.sessao_s = 600; for (int i = 0; i < 3; i++) p.canal[i] = (canal_prog_t){ true, 16, 300, 0, 0, 600, 0 };
    OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp);
    for (uint8_t c = 0; c < 3; c++) {                                    /* três canais: três tempos entre o ESTADO e o pulso */
        const uint8_t *conta = &C.estado[26 + 6 * c]; M.satura_preso[c] = true; OK(corrente(c, 100) == R_FEITO, "%d", C.resp); for (int i = 0; i < 900 && !(*conta & 2); i++) anda(1);
        uint32_t n = C.estados; while (C.estados == n) anda(1); uint32_t sabe = C.do_ap;
        OK(corrente_cita(sabe, c, 150) == R_FEITO && !saida_canal(c).sem_contato, "de quem já sabe: %d", C.resp); for (int i = 0; i < 900 && !saida_canal(c).sem_contato; i++) anda(1);
        sem_meio += C.estados == n + 1; OK(corrente_cita(sabe, c, 100) == R_ESTADO && saida_canal(c).alvo_ua == 0, "baixar para 1 mA virou subida: %d, alvo %u", C.resp, saida_canal(c).alvo_ua);
    } OK(sem_meio, "sempre houve um ESTADO no meio"); LIMPO();
}
/* pulso que acaba sem a segunda fase: três seguidos param tudo, dois não. E o canal cuja SAUDE voltou espera antes de pulsar */
static void t_pulso_ruim(void)
{
    ativo(16, 0); anda(3000); while (saida_canal(0).agora_ua < 15900) anda(1);
    for (int i = 0; i < 8; i++) { M.sem_segunda = 1 + i % 2; while (M.sem_segunda) anda(1); uint32_t n = M.pulsos[0]; while (M.pulsos[0] < n + 2) anda(1); OK(P()->estado == ST_ATIVO, "parou com %d seguidos: motivo %d", 1 + i % 2, P()->motivo); }
    while (!(saida_canal(0).no_tempo && saida_canal(0).agora_ua > 15900)) anda(1);
    uint32_t n = M.pulsos[0], t = 0; M.sem_segunda = 1000; while (P()->estado == ST_ATIVO && t < 2000) { anda(1); t++; }
    OK(P()->estado == ST_FALHA && P()->motivo == M_PULSO && M.pulsos[0] - n == 3, "motivo %d depois de %u pulsos em %u ms", P()->motivo, M.pulsos[0] - n, t); morto("sem a segunda fase");
    /* 5 V das ilhas baixos por um instante, com SAUDE apagada: não é trava, mas o pulso só volta 50 ms depois dela */
    pronto(); programa_t p = padrao(); p.freq_hz = 100; OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); (void)PED(T_INICIAR); for (unsigned k = 200; k <= 1000; k += 200) (void)corrente(0, k);
    for (unsigned i = 0; i < 24; i++) {
        while (!(saida_canal(0).no_tempo && saida_canal(0).agora_ua == 10000)) anda(1);
        M.par_mv = 4320; for (t = 0; P()->leitura.sai_mv >= SAI_MIN_MV && t < 20; t++) anda(1); M.pisca_ms[0] = 2; anda(2); M.par_mv = 5100; while (M.pisca_ms[0]) anda(1); anda(1);
        anda(3); n = M.pulsos[0]; t = 3; while (M.pulsos[0] == n && t < 300) { anda(1); t++; }      /* um pulso já marcado, até 3 ms antes, ainda sai */
        OK(P()->estado == ST_ATIVO && t >= 50 && t <= 70, "volta %u: pulsou %u ms depois de SAUDE voltar, motivo %d", i, t, P()->motivo); anda(37 + 3 * i);
    } LIMPO();
}
static void t_sem_tensao(void)                      /* eletrodo bom no limite de tensão: avisa e baixa, sem dizer que soltou */
{
    static const struct { uint32_t ohms; uint8_t hz; unsigned passo, sobe_ds; } Q[] = { {2400, 35, 50, 10}, {1500, 40, 50, 10}, {2000, 50, 50, 5}, {2400, 10, 50, 0}, {1500, 100, 30, 30}, {3000, 35, 100, 10}, {2400, 35, 200, 0}, {3000, 20, 30, 5} };
    for (unsigned q = 0; q < sizeof Q / sizeof *Q; q++) {
        pronto(); programa_t p = padrao(); p.freq_hz = Q[q].hz; p.canal[0].subida_ds = (uint8_t)Q[q].sobe_ds; p.canal[0].descida_ds = (uint8_t)Q[q].sobe_ds; p.sessao_s = 600; OK(programa(&p) == R_FEITO, "%d", C.resp);
        (void)arma(); anda(700); (void)PED(T_INICIAR); M.ohms[0] = Q[q].ohms; unsigned k = 0; uint32_t maior = 0;
        for (int i = 0; i < 400 && !saida_canal(0).saturado && !saida_canal(0).sem_contato; i++) { k += Q[q].passo; if (corrente(0, k) != R_FEITO) break; anda(1500); if (saida_canal(0).alvo_ua > maior) maior = saida_canal(0).alvo_ua; }
        anda(20000); canal_estado_t e = saida_canal(0); uint32_t teto = 36000000u / Q[q].ohms;
        OK(e.saturado && !e.sem_contato && e.alvo_ua < teto && e.alvo_ua > teto * 8 / 10, "%u ohm, %u Hz, passo %u: teto %u alvo %u solto %d saturado %d", Q[q].ohms, Q[q].hz, Q[q].passo, teto, e.alvo_ua, e.sem_contato, e.saturado); LIMPO();
    }
    /* poucos pulsos por ciclo: o eletrodo solto também tem de ser notado */
    pronto(); programa_t p = padrao(); p.freq_hz = 2; p.canal[0].firme_ds = 10; p.sessao_s = 600; OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); (void)PED(T_INICIAR);
    for (unsigned k = 200; k <= 1000; k += 200) (void)corrente(0, k);
    anda(40000); OK(saida_canal(0).alvo_ua == 10000, "%u", saida_canal(0).alvo_ua); M.ohms[0] = 0; anda(60000); OK(saida_canal(0).sem_contato && saida_canal(0).alvo_ua == 0, "2 Hz, solto há 60 s: alvo %u", saida_canal(0).alvo_ua); LIMPO();
}
static void t_simulador(void)                       /* a placa simulada não pode acusar o que não existe: os testes ao acaso acreditam nela */
{
    static const struct { uint8_t hz; uint16_t fase; int canais; } CASO[] = { { 97, 250, 3 }, { 91, 300, 3 }, { 100, 155, 1 }, { 100, 251, 1 }, { 100, 301, 1 } };
    for (unsigned x = 0; x < sizeof CASO / sizeof *CASO; x++) {
        pronto(); programa_t p = padrao(); p.freq_hz = CASO[x].hz; p.ciclo_ds = 600; for (int c = 0; c < 3; c++) p.canal[c] = (canal_prog_t){ c < CASO[x].canais, 16, CASO[x].fase, 0, 0, 599, 0 };
        OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp); for (int c = 0; c < CASO[x].canais; c++) for (unsigned k = 200; k <= 4800; k += 200) OK(corrente((uint8_t)c, k) == R_FEITO, "%u: %d", k, C.resp);
        M.vc_max = 0; anda(20000); OK(P()->estado == ST_ATIVO && saida_canal(0).agora_ua == 48000, "%u Hz, %u us: estado %d motivo %d", CASO[x].hz, CASO[x].fase, P()->estado, P()->motivo); OK(M.vc_max < 0.6, "%u us: %.2f V no capacitor", CASO[x].fase, M.vc_max); LIMPO();
    }
}
static void t_protocolo(void)
{
    sim_zera(); celular_novo(7); conecta(); ola(); anda(20); OK(!C.aberta && C.recusa == RC_APERTE_PAREAR, "sem apertar PAREAR: %d", C.recusa);
    C.chave_ap[3] ^= 1; M.botao_parear = true; anda(11000); M.botao_parear = false; C.recusa = 0; ola(); anda(20); OK(!C.aberta && !C.recusa && !protocolo_sessao(), "chave errada"); C.chave_ap[3] ^= 1; ola(); anda(20); OK(C.aberta, "chave certa");
    OK(testa_pede() == R_COMECOU, "%d", C.resp); uint8_t velho[80]; size_t vn = C.ultimo_n; memcpy(velho, C.ultimo_q, vn); OK(PED(T_PARAR) == R_FEITO && P()->estado == ST_ESPERA, "%d", P()->estado);
    manda_quadro(velho, vn); anda(3); OK(C.resp == R_CONTADOR && P()->estado == ST_ESPERA, "repetição aceita: %d", C.resp);
    sim_reinicia(); celular_novo(7); conecta(); ola(); anda(20); OK(C.aberta == !cx, "mesmo celular volta sem PAREAR, e o PC não"); if (cx) parea(); manda_quadro(velho, vn); anda(3); OK(P()->estado == ST_ESPERA, "ordem de outra sessão");
    anda(300); uint8_t q[80], a = 0xA5, e[8]; uint8_t k = cita(e, C.do_ap, &a, 1); size_t n = monta(q, C.chave, 'D', T_TESTAR, C.conta + 50, e, k); manda_quadro(q, n); anda(3); OK(P()->estado == ST_ESPERA, "sentido trocado");
    for (size_t b = 0; b < 8u * 22; b++) { k = cita(e, C.do_ap, &a, 1); n = monta(q, C.chave, 'A', T_TESTAR, C.conta + 100, e, k); q[b / 8] ^= (uint8_t)(1 << b % 8); if (b < 20 * 8) { uint16_t c = crc16(q, n - 2); q[n - 2] = (uint8_t)c; q[n - 1] = (uint8_t)(c >> 8); } manda_quadro(q, n); anda(1); OK(P()->estado == ST_ESPERA, "bit %u trocado foi aceito", (unsigned)b); }
    ativo(10, 0); anda(2000); n = monta(q, C.chave, 'A', T_PARAR, 1, 0, 0); manda_quadro(q, n); anda(3); OK(P()->motivo == M_PARAR && P()->estado == ST_ESPERA, "parar fora de ordem tem de valer");
    ativo(10, 0); uint8_t ch[16], ap[16]; memcpy(ch, C.chave, 16); memcpy(ap, C.app, 8); (void)ch; C.recusa = 0; ola(); anda(20); OK(C.recusa == RC_OCUPADO && P()->estado == ST_ATIVO, "tomar a sessão: %d", C.recusa); LIMPO();
    uint8_t dd[2] = { 1, 2 }; pronto(); OK(pede(T_ARMAR, dd, 2) == R_FALTA_PROGRAMA, "armar com outro resumo: %d", C.resp);
    sim_zera(); memset(M.pagina[PAG_CHAVE], 0xFF, PAGINA_BYTES); sim_reinicia(); celular_novo(7); conecta(); M.botao_parear = true; anda(3100); ola(); anda(20); OK(C.recusa == RC_SEM_CHAVE && !C.aberta, "sem chave: %d", C.recusa);
}
static void t_ordem_errada(void)
{
    sim_zera(); celular_novo(7); parea(); OK(arma() == R_FALTA_TESTE, "%d", C.resp); OK(PED(T_INICIAR) == R_ESTADO, "%d", C.resp); OK(corrente(0, 100) == R_ESTADO, "%d", C.resp); uint8_t z = 0; OK(pede(T_TESTAR, &z, 1) == R_FORMATO, "%d", C.resp);
    pronto(); M.vin_mv = 10000; anda(5); OK(arma() == R_TENSAO, "%d", C.resp); M.vin_mv = 12000; M.parada_apertada = true; anda(5); OK(arma() == R_PARADA_ABERTA, "%d", C.resp); M.parada_apertada = false; anda(5);
    uint16_t certo = C.crc_prog; OK(arma() == R_COMECOU, "%d", C.resp); anda(700); programa_t outro = padrao(); outro.freq_hz = 20; OK(programa(&outro) == R_ESTADO, "%d", C.resp); C.crc_prog = crc_de(&outro);
    OK(PED(T_PARAR) == R_FEITO, "%d", C.resp); OK(arma() == R_FALTA_PROGRAMA, "armou com o resumo de um programa recusado: %d", C.resp); C.crc_prog = certo; OK(arma() == R_COMECOU, "%d", C.resp); anda(61700); OK(P()->motivo == M_ARMADO_SEM_USO, "%d", P()->motivo); LIMPO();
    pronto(); int16_t d = 30; OK(pede(T_CALIBRAR, &d, 2) == R_FEITO, "%d", C.resp); d = 400; OK(pede(T_CALIBRAR, &d, 2) == R_FAIXA, "%d", C.resp); LIMPO();
}
static void t_intermediario(void)                   /* alguém no meio segura o PARAR e entrega VIVO guardado */
{
    ativo(10, 0); anda(2000); C.vivo = false; uint8_t v[40][80]; size_t n[40]; uint32_t ouvido = C.do_ap;
    for (int i = 0; i < 40; i++) { n[i] = monta(v[i], C.chave, 'A', T_VIVO, ++C.conta, &ouvido, 4); }
    uint32_t t = 0; for (int i = 0; i < 40 && P()->estado == ST_ATIVO; i++) { manda_quadro(v[i], n[i]); anda(400); t += 400; }
    OK(P()->motivo == M_MUDO && t <= 1600, "ficou ativo %u ms com mensagens velhas", t); LIMPO();
    ativo(10, 0); anda(3000); M.pisca_ms[0] = 1; (void)ordem_parar(M_PEDIDO_APP); anda(2); OK(P()->motivo == M_PEDIDO_APP && P()->espera_s >= 9 && arma() == R_ESPERE, "trava escondida pela parada: motivo %d espera %u", P()->motivo, P()->espera_s);
    pronto(); anda(1000); uint32_t velho = C.do_ap; anda(1100); uint8_t e[8], q[80], r[2]; poe16(r, C.crc_prog); uint8_t k = cita(e, velho, r, 2); manda_quadro(q, monta(q, C.chave, 'A', T_ARMAR, ++C.conta, e, k)); anda(3); OK(C.resp == R_COMECOU, "ainda nova: %d", C.resp); (void)PED(T_PARAR);
    velho = C.do_ap; anda(1900); k = cita(e, velho, r, 2); manda_quadro(q, monta(q, C.chave, 'A', T_ARMAR, ++C.conta, e, k)); anda(3); OK(C.resp == R_VELHA && P()->estado == ST_ESPERA, "armou com ordem velha: %d", C.resp);
    k = cita(e, C.do_ap + 5, r, 2); manda_quadro(q, monta(q, C.chave, 'A', T_ARMAR, ++C.conta, e, k)); anda(3); OK(C.resp == R_VELHA, "citou o futuro: %d", C.resp);
    /* ordens velhas também não podem manter a sessão viva */
    C.vivo = false; velho = C.do_ap; t = 0; while (protocolo_sessao() && t < 9000) { k = cita(e, velho, r, 2); manda_quadro(q, monta(q, C.chave, 'A', T_ARMAR, ++C.conta, e, k)); anda(100); t += 100; } OK(t <= 1600, "ordens velhas seguraram a sessão por %u ms", t);
}
static void sem_cristal(const char *q, bool volta)   /* em falha 29, com o celular conectado: nada arma nem testa */
{
    programa_t p = padrao();
    OK(P()->estado == ST_FALHA && P()->motivo == M_CRISTAL && P()->canal == 0xFF && !P()->teste_ok, "%s: estado %d motivo %d", q, P()->estado, P()->motivo);
    if (cx) parea(); else { conecta(); ola(); }
    anda(300); OK(C.aberta && C.estado[0] == ST_FALHA && C.estado[1] == M_CRISTAL, "%s: o celular não soube", q);
    for (int i = 0; i < 2; i++) {
        OK(testa_pede() == R_TRAVADO, "%s: testar deu %d", q, C.resp); OK(programa(&p) == R_TRAVADO, "%s: %d", q, C.resp); OK(arma() == R_TRAVADO, "%s: armar deu %d", q, C.resp); OK(PED(T_INICIAR) == R_TRAVADO, "%s: %d", q, C.resp);
        OK(corrente(0, 100) == R_TRAVADO, "%s: %d", q, C.resp); OK(PED(T_PARAR) == R_FEITO && P()->estado == ST_FALHA, "%s: %d", q, C.resp);
        if (volta) break;
        OK(PED(T_RECONHECER) == R_TRAVADO && P()->estado == ST_FALHA, "%s: reconhecer sem cristal deu %d", q, C.resp); anda(11000);
    }
    OK(!M.armadas && !total() && !M.ilhas, "%s: armou %u vezes", q, M.armadas); LIMPO();
}
static void t_cristal(void)
{
    sim_zera(); M.cristal = CRISTAL_FALTA; sim_reinicia(); celular_novo(7); parea(); sem_cristal("não partiu", false);
    M.cristal = CRISTAL_BOM; sim_reinicia(); celular_novo(7); if (cx) parea(); else { conecta(); ola(); } anda(11000); OK(P()->estado == ST_ESPERA && testa_pede() == R_COMECOU, "desligou e ligou, com cristal bom: %d", C.resp);
    for (int quando = 0; quando < 4; quando++) for (int volta = 0; volta < 2; volta++) {      /* em sessão, armado, no teste e parado */
        if (quando == 0) { ativo(16, 10); anda(3000); } else pronto();
        if (quando == 1) { (void)arma(); anda(700); OK(P()->estado == ST_ARMADO, "%d", P()->estado); } if (quando == 2) { (void)testa_pede(); anda(400); OK(P()->estado == ST_TESTE, "%d", P()->estado); }
        sim_cristal_para(volta ? CRISTAL_PAROU : CRISTAL_FALTA); M.armadas = 0; memset(M.pulsos, 0, sizeof M.pulsos);
        celular_novo(7); sem_cristal(volta ? "parou e voltou" : "parou de vez", volta); morto("cristal parou");
        if (!volta) continue;
        conecta(); if (!protocolo_sessao()) { ola(); anda(20); }
        OK(PED(T_RECONHECER) == R_FEITO && P()->estado == ST_ESPERA, "%d", C.resp); programa_t p = padrao(); OK(programa(&p) == R_FEITO, "%d", C.resp); OK(arma() == R_FALTA_TESTE, "%d", C.resp);
        for (int i = 0; i < 3; i++) M.ohms[i] = 0;
        M.armar_sem_bate = 0; OK(testa_pede() == R_COMECOU, "%d", C.resp); teste_anda(); OK(P()->teste_ok, "%d", P()->motivo); OK(arma() == R_COMECOU, "%d", C.resp); (void)PED(T_PARAR); LIMPO();
    }
    for (int viu = 0; viu < 2; viu++) {                /* outro reinício, com o cristal bom: o aviso só se repete se ninguém reconheceu */
        pronto(); sim_cristal_para(CRISTAL_PAROU); if (viu) OK(ordem_reconhecer() == R_FEITO, "reconhecer"); sim_reinicia(); sim_anda(300);
        OK(P()->estado == (viu ? ST_ESPERA : ST_FALHA) && P()->motivo == (viu ? M_NENHUM : M_CRISTAL), "outro reinício, reconhecido %d: estado %d motivo %d", viu, P()->estado, P()->motivo);
    }
}
static void t_radio(void)
{
    ativo(10, 0); anda(2000); sim_queda_grudada(); sim_anda(2); OK(P()->motivo == M_SEM_COMUNICACAO, "queda grudada num quadro cortado: estado %d", P()->estado); LIMPO();
    sim_zera(); M.radio_mudo = true; celular_novo(7); sim_anda(20000); M.radio_mudo = false; parea(); sim_celular_solta(); C.vivo = C.aberta = false; conecta(); OK(sim_celular_conectado(), "conecta de novo"); ola(); anda(20); OK(C.aberta, "sessão depois de cair");
    for (int i = 0; i < 60 && protocolo_sessao(); i++) { C.vivo = false; sim_anda(100); }
    for (int i = 0; i < 4 && sim_celular_conectado(); i++) { sim_celular_escreve("+EVENT:BLE_CONNECTED\n", 21); sim_anda(16000); }
    OK(!sim_celular_conectado(), "celular fingindo avisos segurou o lugar"); conecta(); sim_celular_escreve("\nready\nOK\n", 10); sim_anda(50); OK(!sim_celular_conectado(), "ready forjado"); conecta();
    C.vivo = false; sim_anda(70000); OK(!sim_celular_conectado(), "celular calado tem de ser solto"); LIMPO();
}
static void t_lixo(void)
{
    ativo(10, 0); anda(1000); uint32_t rs = C.respostas; programa_t lp = padrao(); (void)programa(&lp); OK(C.respostas == rs && P()->estado == ST_ATIVO, "quadro longo com pulsos");
    srand(1); ativo(10, 10); uint32_t arm = M.armadas;
    for (int i = 0; i < 20000; i++) {
        char t[200]; size_t n = (size_t)(rand() % 180);
        for (size_t k = 0; k < n; k++) t[k] = rand() % 4 ? B64[rand() % 64] : (char)(rand() % 255 + 1);
        if (rand() % 2) t[0] = '~';
        for (size_t k = 0; k < n; k++) if (t[k] == '+') t[k] = '-';
        t[n] = '\n'; escreve(t, n + 1); if (i % 3 == 0) { int volta = cx; cx = !cx; escreve(t, n + 1); cx = volta; } anda(1 + (uint32_t)(rand() % 2));
        if (i % 50 == 0) { uint8_t q[80], d[56]; for (int k = 0; k < 56; k++) d[k] = (uint8_t)rand(); if (rand() % 4) (void)cita(d, C.do_ap, d + 4, 40); uint8_t tipo = (uint8_t)(rand() % 14), tam = (uint8_t)(rand() % 57); if (tipo == T_PARAR) tipo = T_ARMAR; size_t z = monta(q, C.chave, 'A', tipo, ++C.conta, d, tam); manda_quadro(q, z); anda(3); }
    }
    OK(P()->estado != ST_INICIO && M.armadas == arm, "armou com lixo"); LIMPO();
}
static void t_giro(void)                            /* o relógio de 32 bits vira a cada 71 minutos: sessões longas não podem quebrar */
{
    for (uint32_t s = 11; s <= 40; s++) {               /* a virada cai no teste de partida, ao armar e durante a sessão */
        sim_relogio = 0u - s * 1000000u - 137u * s; ativo(10, 0); anda(2000); uint32_t n = M.pulsos[0]; anda(10000); n = M.pulsos[0] - n; OK(n > 190 && n < 212, "virada aos %u s: %u", s, n);
        OK(P()->estado == ST_ATIVO, "virada aos %u s: motivo %d", s, P()->motivo); anda(3000); M.parada_apertada = true; anda(3); OK(P()->motivo == M_PARADA_FISICA && !M.ilhas, "virada aos %u s: não parou", s); M.parada_apertada = false; LIMPO();
    }
    /* e bem no meio da espera de SAUDE: a primeira volta descobre a hora, a segunda põe a virada ali */
    sim_relogio = 0; uint32_t quando = 0;
    for (int v = 0; v < 2; v++) { pronto(); (void)arma(); for (int i = 0; i < 2000 && P()->estado == ST_ARMANDO; i++) anda(1); OK(P()->estado == ST_ARMADO, "volta %d: motivo %d", v, P()->motivo); if (!v) { quando = M.us; sim_relogio = 0u - (quando - 25000u); } else OK(M.us - quando + 3000u < 6000u, "%u e %u", M.us, quando); LIMPO(); }
    sim_relogio = 0;
}

/* ---- programa por toque: cada contração é uma ordem da pessoa ---- */
static uint8_t toca(uint8_t quais) { return pede(T_DISPARAR, &quais, 1); }
static programa_t por_toque(void)                    /* canal 1: 1 s sobe, 4 s firme, 1 s desce; canal 2: 0,5, 3 e 0,5 s; 10 s entre contrações */
{
    programa_t p = padrao(); p.por_toque = true; p.sessao_s = 600; p.canal[1].inicio_ds = 0; p.canal[1].firme_ds = 30; return p;
}
static void espera_toque(const programa_t *p) { pronto(); OK(programa(p) == R_FEITO, "%d", C.resp); OK(arma() == R_COMECOU, "%d", C.resp); anda(700); OK(PED(T_INICIAR) == R_FEITO && P()->estado == ST_ATIVO, "%d", C.resp); }
static void sobe_no_toque(uint8_t canal, unsigned ma)  /* pelas regras: só sobe enquanto contrai, e o que faltar fica para o próximo toque */
{
    for (int v = 0; v < 20 && saida_canal(canal).alvo_ua < ma * 1000u; v++) {
        while (saida_canal(canal).falta_s) anda(1);
        OK(toca((uint8_t)(1u << canal)) == R_FEITO, "%d", C.resp); anda(20);
        for (unsigned k = saida_canal(canal).alvo_ua / 10u + 100; k <= ma * 100u && corrente(canal, k) == R_FEITO; k += 100) anda(200);
        while (saida_canal(canal).no_tempo) anda(1);
    }
    while (saida_canal(canal).falta_s) anda(1);
    OK(saida_canal(canal).alvo_ua == ma * 1000u, "canal %d: %u", canal + 1, saida_canal(canal).alvo_ua);
}
/* O bit que diz ao celular e ao PC quando uma subida é sentida: vale na rampa de subida e no tempo firme, e nunca na descida, no repouso e na rampa final. */
static void confere_puxa(uint8_t canal, uint32_t sobe_e_firme, uint32_t desce)
{
    while (saida_canal(canal).no_tempo) anda(1);
    while (!saida_canal(canal).no_tempo) { anda(1); OK(saida_canal(canal).puxa == saida_canal(canal).no_tempo, "puxa em repouso"); }
    uint32_t t = 1, d = 0; for (; saida_canal(canal).puxa; t++) anda(1);
    for (; saida_canal(canal).no_tempo; d++) { OK(!saida_canal(canal).puxa, "puxa na descida"); if (d > 260) OK(!(C.estado[22 + 6 * canal + 4] >> 4 & 1), "o ESTADO diz que puxa, na descida"); anda(1); }
    OK(t > sobe_e_firme - 5 && t < sobe_e_firme + 5 && d > desce - 5 && d < desce + 5, "puxou por %u ms e desceu em %u ms", t, d);
}
/* a mesma mensagem outra vez, com o canal já descansado e ela ainda nova; e a que ficou guardada no caminho */
static size_t toque_monta(uint8_t *q, uint32_t conta, uint32_t citado, uint8_t quais) { uint8_t e[8], k = cita(e, citado, &quais, 1); return monta(q, C.chave, 'A', T_DISPARAR, conta, e, k); }
static void estado_novo(void) { uint32_t n = C.estados; while (C.estados == n) anda(1); }
static void toque_guardado(void)
{
    programa_t p = por_toque(); p.ciclo_ds = 10; p.canal[0] = p.canal[1] = (canal_prog_t){ true, 16, 300, 0, 0, 5, 0 }; espera_toque(&p); uint8_t q[80], r[80]; size_t n;
    for (int caso = 0; caso < 4; caso++) {                /* quem comanda fica calado: só o contador do próprio toque segura a repetição */
        while (saida_canal(0).falta_s || saida_canal(1).falta_s) anda(1);
        estado_novo(); C.vivo = false; uint32_t citado = C.do_ap, conta = ++C.conta; n = toque_monta(q, conta, citado, 1); manda_quadro(q, n); anda(3); OK(C.resp_conta == conta && C.resp == R_FEITO && saida_canal(0).no_tempo, "%d", C.resp); anda(1040); OK(!saida_canal(0).falta_s, "%u", saida_canal(0).falta_s);
        n = toque_monta(r, caso == 2 ? conta - 1 : conta, citado, caso == 1 ? 2 : caso == 3 ? 3 : 1); uint32_t resp = C.respostas; for (int i = 0; i < 4; i++) manda_quadro(r, n);
        anda(3); OK(C.respostas == resp + 4 && C.resp == R_CONTADOR && !saida_canal(0).no_tempo && !saida_canal(1).no_tempo, "caso %d: repetição valeu: %d", caso, C.resp); C.vivo = true; manda(T_VIVO, 0, 0); anda(3);
    }
    for (uint32_t ms = 1480; ms <= 1520; ms += 40) {      /* vale até 1,5 s depois da mensagem que ela cita */
        estado_novo(); uint32_t citado = C.do_ap; anda(ms); n = toque_monta(q, ++C.conta, citado, 1); manda_quadro(q, n); anda(3); OK(C.resp == (ms < 1500 ? R_FEITO : R_VELHA) && saida_canal(0).no_tempo == (ms < 1500), "toque com %u ms: %d", ms, C.resp); anda(1100);
    }
    for (uint32_t ms = 300; ms <= 1200; ms += 300) {      /* chegou tarde: contrai, mas não segura a sessão além de 1,5 s da mensagem que ela cita */
        espera_toque(&p); estado_novo(); uint32_t citado = C.do_ap, t = ms + 3; C.vivo = false; anda(ms); n = toque_monta(q, ++C.conta, citado, 1); manda_quadro(q, n); anda(3); OK(C.resp == R_FEITO, "%d", C.resp);
        while (P()->estado == ST_ATIVO && t < 4000) { anda(1); t++; } OK(P()->motivo == M_MUDO && t > 1490 && t <= 1503, "toque de %u ms atrás: parou %u ms depois da mensagem citada, motivo %d", ms, t, P()->motivo); LIMPO();
    }
}
static uint32_t mede_ligado(uint8_t canal, uint32_t ate) { uint32_t t = 0; for (uint32_t i = 0; i < ate; i++) { anda(1); t += saida_canal(canal).no_tempo; } return t; }
static void t_toque(void)
{
    programa_t p = por_toque(); espera_toque(&p);
    /* sem toque, nada: nem pulso, nem corrente guardada para depois */
    uint32_t n = total(); OK(corrente(0, 100) == R_SEM_CONTRACAO && saida_canal(0).alvo_ua == 0, "subiu antes do primeiro toque: %d", C.resp); anda(30000);
    OK(total() == n && P()->estado == ST_ATIVO && !saida_canal(0).no_tempo && !saida_canal(0).falta_s, "contraiu sem toque"); OK(C.estado[4] >> 4 & 1, "o ESTADO tem de dizer que é por toque");
    /* um toque, uma contração, do tamanho pedido */
    n = M.pulsos[1]; OK(toca(1) == R_FEITO, "%d", C.resp); uint32_t t = 3 + mede_ligado(0, 9000); OK(t > 5985 && t < 6010, "ligado por %u ms", t); OK(!saida_canal(1).no_tempo && M.pulsos[1] == n, "o canal 2 veio junto");
    anda(1100); OK(!saida_canal(0).falta_s, "%u", saida_canal(0).falta_s);
    sobe_no_toque(0, 16); n = M.pulsos[0]; anda(60000); OK(M.pulsos[0] == n, "%u pulsos sem toque em 1 min", M.pulsos[0] - n);
    n = M.pulsos[0]; OK(toca(1) == R_FEITO, "%d", C.resp); anda(12000); n = M.pulsos[0] - n; OK(n > 190 && n < 212, "%u pulsos num toque", n);
    /* toque repetido na contração e no descanso: recusado, e a contração não muda */
    OK(toca(1) == R_FEITO, "%d", C.resp); anda(3000); for (int i = 0; i < 5; i++) OK(toca(1) == R_DESCANSO, "%d", C.resp);
    OK(saida_canal(0).agora_ua == 16000, "%u", saida_canal(0).agora_ua); t = 0; while (saida_canal(0).no_tempo) { anda(1); t++; } OK(t > 2950 && t < 3000, "o toque repetido mudou o fim: %u", t);
    OK(saida_canal(0).falta_s == 4 && C.estado[27] >= 4 && C.estado[27] <= 5 && !C.estado[33] && !C.estado[39], "falta %u, ESTADO %u", saida_canal(0).falta_s, C.estado[27]); OK(toca(1) == R_DESCANSO, "%d", C.resp); t = 0; while (saida_canal(0).falta_s) { anda(1); t++; } OK(t > 3900 && t <= 4000, "descansou %u ms", t); OK(toca(1) == R_FEITO, "%d", C.resp);
    while (saida_canal(0).falta_s) anda(1);
    toque_guardado(); espera_toque(&p); sobe_no_toque(0, 16);

    /* soltar: desce da altura em que está, nunca sobe, e o descanso vem inteiro */
    for (unsigned quando = 0; quando < 7000; quando += 250) {
        while (saida_canal(0).falta_s) anda(1);
        OK(toca(1) == R_FEITO, "%d", C.resp); anda(quando); uint32_t antes = saida_canal(0).agora_ua; bool ligado = saida_canal(0).no_tempo; OK(saida_canal(0).puxa == (ligado && quando < 4995), "puxa aos %u ms", quando); OK(toca(0) == R_FEITO, "soltar aos %u ms: %d", quando, C.resp); OK(!saida_canal(0).puxa, "solto aos %u ms, ainda puxa", quando);
        uint32_t m = 0; t = 0; while (saida_canal(0).no_tempo) { anda(1); t++; if (saida_canal(0).agora_ua > m) m = saida_canal(0).agora_ua; }
        OK(m <= antes + 60 && t <= 1001, "solto aos %u ms: de %u para %u em %u ms", quando, antes, m, t); if (!ligado) continue;
        if (quando >= 250 && quando < 5000) { uint32_t rampa = quando >= 1000 ? 1000 : quando; OK(t + 8 >= rampa && t <= rampa + 8, "solto aos %u ms: a descida levou %u ms", quando, t); }
        t = 0; while (saida_canal(0).falta_s) { anda(1); t++; } OK(t > 3990 && t <= 4001, "solto aos %u ms: descansou %u ms", quando, t);
    }
    LIMPO();

    /* trocar de canal: o que estava ligado solta; os dois juntos só se a pessoa pedir os dois */
    sobe_no_toque(1, 10); OK(toca(1) == R_FEITO, "%d", C.resp); anda(3000); OK(toca(2) == R_FEITO, "%d", C.resp); anda(1010); OK(!saida_canal(0).no_tempo && saida_canal(1).agora_ua == 10000, "canal 1 %d, canal 2 %u", saida_canal(0).no_tempo, saida_canal(1).agora_ua);
    n = M.pulsos[0]; anda(1000); OK(M.pulsos[0] == n, "o canal 1 continuou"); OK(toca(1) == R_DESCANSO && saida_canal(1).no_tempo, "toque recusado não pode soltar o outro: %d", C.resp); OK(toca(3) == R_DESCANSO, "%d", C.resp);
    while (saida_canal(0).falta_s) anda(1);
    OK(toca(1) == R_FEITO && saida_canal(1).falta_s, "%d", C.resp); anda(500); OK(toca(2) == R_DESCANSO, "%d", C.resp); anda(1500); OK(saida_canal(0).agora_ua == 16000, "toque recusado soltou o canal 1: %u", saida_canal(0).agora_ua);
    while (saida_canal(0).falta_s || saida_canal(1).falta_s) anda(1);
    OK(toca(3) == R_FEITO, "%d", C.resp); anda(2000); OK(saida_canal(0).agora_ua == 16000 && saida_canal(1).agora_ua == 10000, "%u %u", saida_canal(0).agora_ua, saida_canal(1).agora_ua);
    OK(toca(4) == R_CANAL && toca(8) == R_CANAL && toca(0xFF) == R_CANAL && toca(5) == R_CANAL, "%d", C.resp); OK(saida_canal(0).agora_ua == 16000, "ordem errada mexeu no canal"); uint8_t dois[2] = { 1, 1 }; OK(pede(T_DISPARAR, dois, 2) == R_FORMATO && PED(T_DISPARAR) == R_FORMATO, "%d", C.resp); LIMPO();

    /* a corrente que não deu tempo de subir não fica guardada, e na descida não se sobe */
    while (saida_canal(0).falta_s) anda(1);
    OK(toca(1) == R_FEITO, "%d", C.resp); anda(4900); for (unsigned c = 1800; c <= 3000; c += 200) (void)corrente(0, c);
    while (saida_canal(0).no_tempo) { anda(1); if (saida_canal(0).agora_ua < 15000) OK(corrente(0, saida_canal(0).alvo_ua / 10u + 100) == R_SEM_CONTRACAO, "subiu na descida: %d", C.resp); }
    uint32_t ficou = saida_canal(0).alvo_ua; OK(ficou > 16000 && ficou < 17200, "ficou %u para o próximo toque", ficou); OK(corrente(0, 500) == R_FEITO && saida_canal(0).alvo_ua == 5000, "baixar vale sempre: %d", C.resp);
    while (saida_canal(0).falta_s) anda(1);
    OK(toca(1) == R_FEITO, "%d", C.resp); uint32_t maior = 0; for (int i = 0; i < 6000; i++) { anda(1); if (saida_canal(0).agora_ua > maior) maior = saida_canal(0).agora_ua; } OK(maior == 5000, "%u", maior); LIMPO();

    /* parar, calar e cair valem na contração e na espera; e nada volta sozinho */
    for (int caso = 0; caso < 6; caso++) {
        espera_toque(&p); sobe_no_toque(0, 6); if (caso % 2) { OK(toca(1) == R_FEITO, "%d", C.resp); anda(2000); }
        if (caso < 2) { M.parada_apertada = true; anda(3); M.parada_apertada = false; } else if (caso < 4) (void)PED(T_PARAR); else { C.vivo = false; anda(1600); }
        OK(P()->motivo == (motivo_t)(caso < 2 ? M_PARADA_FISICA : caso < 4 ? M_PARAR : M_MUDO) && P()->estado == ST_ESPERA && !M.ilhas, "caso %d: motivo %d", caso, P()->motivo); if (caso < 4) OK(toca(1) == R_ESTADO, "caso %d: tocou parado: %d", caso, C.resp); morto("por toque"); LIMPO();
    }
    /* fim da sessão no meio da contração desce com rampa, e na espera acaba logo */
    for (int meio = 0; meio < 2; meio++) {
        p.sessao_s = 60; espera_toque(&p); sobe_no_toque(0, 6); while (saida_resta_s() > 3) anda(1);
        if (meio) OK(toca(1) == R_FEITO, "%d", C.resp);
        while (P()->estado == ST_ATIVO) anda(1);
        uint32_t a0 = saida_canal(0).agora_ua; OK(meio ? a0 == 6000 : a0 == 0, "%u", a0); OK(P()->estado != ST_TERMINANDO || (saida_dispara(2) == D_ESTADO && toca(2) == R_ESTADO), "tocou na rampa final: %d", C.resp); t = 0; uint32_t metade = 0; while (P()->estado == ST_TERMINANDO) { anda(1); if (++t == 500) metade = saida_canal(0).agora_ua; }
        OK(P()->motivo == M_FIM_SESSAO && t <= (meio ? 1003u : 6u) && (!meio || (metade > 2850 && metade < 3150)), "motivo %d em %u ms, %u na metade", P()->motivo, t, metade); morto("fim por toque"); LIMPO();
    }
    /* um toque para uma sequência: cada canal com o seu começo */
    p = por_toque(); p.ciclo_ds = 200; p.canal[1].inicio_ds = 60; espera_toque(&p); OK(toca(3) == R_FEITO, "%d", C.resp); int32_t liga[2] = { -1, -1 }, apaga[2] = { -1, -1 };
    for (int32_t i = 3; i < 19000; i++) { for (uint8_t c = 0; c < 2; c++) { bool s = saida_canal(c).no_tempo; if (s && liga[c] < 0) liga[c] = i; if (!s && liga[c] >= 0 && apaga[c] < 0) apaga[c] = i; } anda(1); }
    OK(liga[0] < 10 && apaga[0] > 5990 && apaga[0] < 6010 && liga[1] > 5990 && liga[1] < 6010 && apaga[1] > 9990 && apaga[1] < 10010, "canal 1 de %d a %d, canal 2 de %d a %d", liga[0], apaga[0], liga[1], apaga[1]);
    /* soltar antes da vez do canal 2: ele não começa */
    while (saida_canal(0).falta_s || saida_canal(1).falta_s) anda(1);
    OK(toca(3) == R_FEITO, "%d", C.resp); anda(3000); OK(toca(0) == R_FEITO, "%d", C.resp); OK(mede_ligado(1, 12000) == 0, "o canal 2 começou depois de soltar"); LIMPO();

    /* fora do modo por toque a ordem não existe, e o ciclo continua igual */
    ativo(10, 0); OK(toca(1) == R_ESTADO, "%d", C.resp); OK(!(C.estado[4] >> 4 & 1), "ESTADO diz por toque"); while (saida_canal(0).no_tempo) anda(1); OK(saida_canal(0).falta_s == 4, "%u", saida_canal(0).falta_s); t = 0; while (!saida_canal(0).no_tempo) { anda(1); t++; } OK(t > 3990 && t <= 4002 && !saida_canal(0).falta_s, "%u", t);
    confere_puxa(0, 5000, 1000); while (!saida_canal(0).puxa) anda(1);
    anda(600); OK(C.estado[26] >> 4 & 1, "o ESTADO não diz que o canal 1 puxa"); OK(corrente(0, 1100) == R_FEITO, "%d", C.resp); saida_termina(); OK(!saida_canal(0).puxa && saida_canal(0).no_tempo, "puxa na rampa final");
    ativo(10, 0); OK(PED(T_PARAR) == R_FEITO && toca(1) == R_ESTADO, "%d", C.resp); OK(!saida_canal(0).puxa, "puxa parado"); uint8_t d[PROG]; bytes(&p, d); d[2] = 2; OK(pede(T_PROGRAMA, d, PROG) == R_FORMATO, "%d", C.resp); d[2] = 1; OK(pede(T_PROGRAMA, d, PROG - 1) == R_FORMATO, "programa da versão antiga: %d", C.resp); OK(pede(T_PROGRAMA, d, PROG) == R_FEITO, "%d", C.resp); LIMPO();
    /* armado e em falha também não */
    p = por_toque(); pronto(); OK(programa(&p) == R_FEITO && arma() == R_COMECOU, "%d", C.resp); anda(700); OK(P()->estado == ST_ARMADO && toca(1) == R_ESTADO, "armado: %d", C.resp); OK(PED(T_INICIAR) == R_FEITO && toca(1) == R_FEITO, "%d", C.resp); anda(500); M.apaga_saude = 1; anda(10); OK(P()->motivo == M_TRAVA_CANAL && toca(1) == R_TRAVADO, "em falha: %d", C.resp); LIMPO();
}
/* subir e soltar antes do fim da rampa, pelo toque em zero ou no outro canal: o toque seguinte nunca vem mais forte do que um pulso que já saiu */
static void t_toque_solta(void)
{
    static const uint8_t RAMPA[] = { 1, 5, 10, 20, 60, 100 };
    for (unsigned r = 0; r < sizeof RAMPA; r++) {
        programa_t p = por_toque(); p.freq_hz = 50; p.sessao_s = 3600; p.ciclo_ds = RAMPA[r] + 60u; p.canal[0].subida_ds = RAMPA[r]; espera_toque(&p);
        for (unsigned caso = 0; caso < 20; caso++) {
            uint32_t solta = RAMPA[r] * 100u * (1 + caso / 4) / 4, sentiu = 0;      /* de um quarto da rampa até depois dela */
            OK(corrente(0, 0) == R_FEITO, "%d", C.resp); while (saida_canal(0).falta_s || saida_canal(1).falta_s) anda(1);
            if (caso & 1) { sobe_no_toque(0, 15); forte_zera(0); OK(toca(1) == R_FEITO, "%d", C.resp); anda(1000); while (saida_canal(0).falta_s) anda(1); sentiu = F[0].ma_x10; OK(sentiu > 146 && sentiu < 154, "%u", sentiu); }
            forte_zera(0); OK(toca(1) == R_FEITO, "%d", C.resp); for (uint32_t t = 3; t < solta;) { uint32_t a = saida_canal(0).alvo_ua / 10u; bool sobe = t % 200 < 4 && a < 4900; if (sobe) { (void)corrente(0, a + 100); t += 3; } anda(1); t++; }
            uint32_t pedida = saida_canal(0).alvo_ua; OK(toca(caso >> 1 & 1 ? 2 : 0) == R_FEITO, "%d", C.resp); uint32_t ficou = saida_canal(0).alvo_ua, agora = saida_canal(0).agora_ua, t = 0; bool cresceu = false;
            while (saida_canal(0).no_tempo) { anda(1); t++; if (saida_canal(0).agora_ua > agora + 60 || saida_canal(0).alvo_ua > ficou || saida_canal(0).agora_ua > saida_canal(0).alvo_ua) cresceu = true; } OK(!cresceu, "cresceu depois de solto");
            uint32_t rampa = solta < RAMPA[r] * 100u ? 1000u * solta / (RAMPA[r] * 100u) : 1000u; OK(t + 40 > rampa && t < rampa + 40, "solto aos %u de %u ms: desceu em %u ms", solta, RAMPA[r] * 100u, t);      /* a rampa segue da altura em que estava */
            while (saida_canal(0).falta_s || saida_canal(1).falta_s) anda(1);
            sentiu = F[0].ma_x10 > sentiu ? F[0].ma_x10 : sentiu; ficou = saida_canal(0).alvo_ua; forte_zera(0); OK(toca(1) == R_FEITO, "%d", C.resp); anda(RAMPA[r] * 100u + 3000u);
            OK(F[0].ma_x10 <= sentiu + 1, "rampa de %u ms, solto aos %u: pedia %u uA, sentiu %u, e o toque seguinte veio com %u décimos de mA", RAMPA[r] * 100u, solta, pedida, sentiu, F[0].ma_x10);
            OK(ficou / 100u + 25 >= sentiu, "perdeu demais: sentiu %u e ficou com %u uA", sentiu, ficou);
        } LIMPO();
    }
    /* baixar para a metade e pedir tudo de volta logo antes de soltar: o que saiu antes de baixar não conta */
    programa_t p = por_toque(); p.sessao_s = 3600; espera_toque(&p);
    for (uint32_t i = 0; i < 30; i++) {
        OK(corrente(0, 0) == R_FEITO, "%d", C.resp); sobe_no_toque(0, 16); OK(toca(1) == R_FEITO, "%d", C.resp); anda(2000 + i); OK(corrente(0, 800) == R_FEITO, "%d", C.resp); for (unsigned k = 1000; k <= 1600; k += 200) OK(corrente(0, k) == R_FEITO, "%d", C.resp);
        anda(20); OK(toca(0) == R_FEITO, "%d", C.resp); while (saida_canal(0).falta_s) anda(1); OK(saida_canal(0).alvo_ua >= 7900 && saida_canal(0).alvo_ua < 8300, "volta %u: ficou com %u", i, saida_canal(0).alvo_ua);
    }
    /* zerar ou baixar em cada meio ms entre dois pulsos: o pulso marcado naquela mesma volta do laço também não conta. A contagem de ms começa numa volta e na outra */
    for (int caso = 0; caso < 4; caso++) {
        unsigned hz = caso & 1 ? 100 : 35; if (caso == 2) meia();
        p = por_toque(); p.freq_hz = (uint8_t)hz; p.sessao_s = 3600; p.ciclo_ds = 60; p.canal[1].ativo = false; p.canal[0] = (canal_prog_t){ true, 16, 300, 0, 0, 55, 0 }; espera_toque(&p);
        uint32_t voltas = 2000 / hz + 1, sentiu = 0;
        for (uint32_t k = 0; k <= 2 * voltas; k++) {
            unsigned baixo = k & 1 ? 300 : 0;
            forte_zera(0); OK(toca(1) == R_FEITO, "%d", C.resp); anda(150);
            if (k) OK(F[0].ma_x10 <= sentiu + 2, "%u Hz, baixou para %u, %u meios ms depois do pulso: sentiu %u e o toque seguinte veio com %u décimos de mA", hz, k & 1 ? 0 : 300, (k - 1) / 2, sentiu, F[0].ma_x10);
            for (unsigned q = saida_canal(0).alvo_ua / 10u + 200; q <= 1200; q += 200) OK(corrente(0, q) == R_FEITO, "%d", C.resp);
            while (saida_canal(0).agora_ua < saida_canal(0).alvo_ua) anda(1);
            anda(80); OK(saida_canal(0).agora_ua > 9900, "%u", saida_canal(0).agora_ua);
            uint32_t n = M.pulsos[0], r = C.respostas; while (M.pulsos[0] == n) meia();
            for (uint32_t i = 0; i < k / 2; i++) meia();
            uint8_t d[3] = { 0 }; poe16(d + 1, baixo); manda(T_CORRENTE, d, 3); for (int i = 0; i < 6 && C.respostas == r; i++) meia(); OK(C.respostas == r + 1 && C.resp == R_FEITO, "%d", C.resp);
            anda(80); forte_zera(0); for (unsigned q = baixo + 200; q <= 1100; q += 200) OK(corrente(0, q) == R_FEITO, "%d", C.resp); anda(400); OK(toca(0) == R_FEITO, "%d", C.resp); while (saida_canal(0).falta_s) anda(1);
            sentiu = F[0].ma_x10; OK(sentiu > 12 && sentiu < 60, "sentiu %u", sentiu);
        } LIMPO();
    }
    /* "+" bem no fim da contração, com o circuito ainda subindo: ou saiu ao menos 1 mA, e é isso que fica, ou não fica nada */
    unsigned zeros = 0, uns = 0;
    p = por_toque(); p.freq_hz = 35; p.sessao_s = 3600; p.ciclo_ds = 20; p.canal[1].ativo = false; p.canal[0] = (canal_prog_t){ true, 16, 300, 0, 0, 10, 0 }; espera_toque(&p);
    for (unsigned resta = 20; resta <= 400; resta += 4) {
        OK(corrente(0, 0) == R_FEITO, "%d", C.resp); OK(toca(1) == R_FEITO, "%d", C.resp); anda(1000 - resta); OK(corrente(0, 100) == R_FEITO, "%d", C.resp); while (saida_canal(0).falta_s) anda(1);
        uint32_t a = saida_canal(0).alvo_ua; a ? uns++ : zeros++; OK(a == 0 || a == 1000, "+ a %u ms do fim: ficou com %u uA", resta, a);
        uint32_t n = M.pulsos[0]; OK(toca(1) == R_FEITO, "%d", C.resp); while (saida_canal(0).falta_s) anda(1); OK((M.pulsos[0] > n) == (a > 0), "%u uA na tela e %u pulsos", a, M.pulsos[0] - n);
    } OK(zeros > 20 && uns > 20, "%u e %u", zeros, uns); LIMPO();
    p = por_toque(); p.sessao_s = 3600; espera_toque(&p);
    /* o eletrodo soltou e voltou: o que se sentia antes disso não conta */
    OK(corrente(0, 0) == R_FEITO, "%d", C.resp); sobe_no_toque(0, 16); OK(toca(1) == R_FEITO, "%d", C.resp); anda(2000); M.ohms[0] = 0; while (!saida_canal(0).sem_contato) anda(1); M.ohms[0] = 500; while (saida_canal(0).falta_s) anda(1); estado_novo();
    OK(toca(1) == R_FEITO, "%d", C.resp); anda(1100); for (unsigned k = 200; k <= 800; k += 200) OK(corrente(0, k) == R_FEITO, "%d", C.resp); OK(toca(0) == R_FEITO, "%d", C.resp); while (saida_canal(0).falta_s) anda(1); OK(saida_canal(0).alvo_ua == 0, "guardou %u depois de soltar o eletrodo", saida_canal(0).alvo_ua); LIMPO();
}
/* a regra do README: com o tempo firme de 1 segundo dividido pela frequência, mais 0,1 s, todo toque chega à corrente escolhida, em qualquer frequência e a qualquer hora */
static void t_toque_firme(void)
{
    srand(5); int chegou = 0;
    for (int v = 0; v < 100; v++) {
        int hz = 1 + rand() % (v % 3 ? 10 : 100), sobe = rand() % 11, desce = rand() % 11, firme = (1000 / hz + 199) / 100 + rand() % 3; if (sobe + firme < 5) firme = 5 - sobe;
        int um = sobe + firme + desce;
        programa_t p = por_toque(); p.freq_hz = (uint8_t)hz; p.sessao_s = 3600; p.ciclo_ds = (uint16_t)(um < 7 ? 10 : um + 3); p.canal[1].ativo = false; p.canal[0] = (canal_prog_t){ true, 16, 200, 0, (uint16_t)sobe, (uint16_t)firme, (uint16_t)desce }; espera_toque(&p);
        for (int k = 0; k < 300 && saida_canal(0).alvo_ua < 10000; k++) {        /* sobe como uma pessoa: só enquanto contrai */
            while (saida_canal(0).falta_s) anda(1);
            (void)toca(1); while (saida_canal(0).puxa && saida_canal(0).alvo_ua < 10000) { (void)corrente(0, saida_canal(0).alvo_ua / 10u + 100); anda(200); }
        }
        while (saida_canal(0).falta_s) anda(1);          /* só no fim da contração se sabe o que ficou escolhido */
        uint32_t alvo = saida_canal(0).alvo_ua; if (alvo < 9000) continue;       /* contração curta demais para subir até 10 mA */
        chegou++;
        for (int k = 0; k < 12; k++) {
            while (saida_canal(0).falta_s) anda(1);
            anda((uint32_t)(rand() % 1000)); forte_zera(0); OK(toca(1) == R_FEITO, "%d", C.resp); anda((uint32_t)um * 100u + 30u); uint32_t falta = alvo > F[0].ma_x10 * 100u ? alvo - F[0].ma_x10 * 100u : 0;
            OK(falta <= 300, "%d Hz, %d+%d+%d décimos de s: pedia %u uA e o toque %d deu %u", hz, sobe, firme, desce, alvo, k, F[0].ma_x10 * 100u);
        }
        LIMPO();
    }
    OK(chegou > 60, "só %d programas chegaram a 9 mA", chegou);
}
/* ordens ao acaso por muito tempo: a corrente que sai nunca passa da escolhida nem do que já foi sentido, só há contração com toque aceito, e o descanso é sempre inteiro */
static void t_toque_acaso(void)
{
    srand(5);
    for (int volta = 0; volta < 6; volta++) {
        programa_t p = por_toque(); p.sessao_s = 900; p.ciclo_ds = (uint16_t)(60 + rand() % 60);
        for (int c = 0; c < 3; c++) { canal_prog_t *k = &p.canal[c]; *k = (canal_prog_t){ c < 2 || rand() % 2, 16, (uint16_t)(150 + rand() % 300), (uint16_t)(rand() % 10), (uint16_t)(rand() % 15), (uint16_t)(2 + rand() % 24), (uint16_t)(rand() % 10) }; if (k->subida_ds + k->firme_ds < 5) k->firme_ds = 5; }
        espera_toque(&p); uint8_t quer = 0; uint32_t soltou[3], comeco = M.us, vezes = 0; bool antes[3] = { false, false, false }; uint32_t teto[3] = { 0, 0, 0 }, sentiu[3] = { 0, 0, 0 }, pode[3] = { 0, 0, 0 };      /* em décimos de mA: o pulso mais forte desde a última descida, e até onde a contração de agora pode ir */
        for (uint8_t c = 0; c < 3; c++) { soltou[c] = M.us - 100000000u; forte_zera(c); }
        while (M.us - comeco < 400000000u && P()->estado == ST_ATIVO) {
            if (rand() % 400 == 0) { uint8_t m = (uint8_t)(rand() % 9); if (toca(m) == R_FEITO) { quer |= m; for (uint8_t c = 0; c < 3; c++) if (m >> c & 1) { teto[c] = saida_canal(c).alvo_ua; if (F[c].ma_x10 > sentiu[c]) sentiu[c] = F[c].ma_x10; pode[c] = sentiu[c] * 10; forte_zera(c); } } }
            if (rand() % 150 == 0) { uint8_t c = (uint8_t)(rand() % 3); uint32_t a = saida_canal(c).alvo_ua / 10u; bool sobe = rand() % 4 != 0, dentro = saida_canal(c).no_tempo; uint32_t novo = sobe ? a + 20u * (uint32_t)(1 + rand() % 10) : a * (uint32_t)(rand() % 100) / 100u; uint8_t r = corrente(c, novo); if (sobe) OK(r != R_FEITO || dentro || saida_canal(c).no_tempo, "subiu fora da contração"); if (r == R_FEITO && novo * 10u > teto[c]) teto[c] = novo * 10u; if (r == R_FEITO && novo > a) pode[c] += novo - a; else if (r == R_FEITO) { if (F[c].ma_x10 > sentiu[c]) sentiu[c] = F[c].ma_x10; if (novo / 10u < sentiu[c]) sentiu[c] = novo / 10u; } }
            anda(1);
            for (uint8_t c = 0; c < 3; c++) {
                canal_estado_t e = saida_canal(c); const canal_prog_t *k = &p.canal[c];
                if (F[c].ma_x10 * 10 > pode[c] + 15) { OK(false, "canal %d: pulso de %u décimos de mA, podia %u", c + 1, F[c].ma_x10, pode[c] / 10); forte_zera(c); }
                if (e.agora_ua > e.alvo_ua || e.alvo_ua > teto[c]) OK(false, "canal %d: %u de %u, teto %u", c + 1, e.agora_ua, e.alvo_ua, teto[c]);
                if (e.no_tempo && !antes[c]) { uint32_t folga = (uint32_t)(p.ciclo_ds - k->inicio_ds - k->subida_ds - k->firme_ds - k->descida_ds + k->inicio_ds) * 100u; OK(quer >> c & 1, "canal %d contraiu sem toque", c + 1); OK((M.us - soltou[c]) / 1000u + 5 >= folga, "canal %d descansou %u de %u ms", c + 1, (M.us - soltou[c]) / 1000u, folga); quer &= (uint8_t)~(1u << c); vezes++; }
                if (e.no_tempo) soltou[c] = M.us;
                antes[c] = e.no_tempo;
            }
        }
        OK(P()->estado == ST_ATIVO && vezes > 30, "parou aos %u ms, %u contrações: motivo %d", (M.us - comeco) / 1000u, vezes, P()->motivo); OK(saida_perdidos() == 0, "%u perdidos", saida_perdidos()); LIMPO();
    }
}

/* ---- as duas ligações ao mesmo tempo ---- */
static void solto(uint8_t tipo, uint32_t conta)     /* pelo cabo, sem assinatura */
{
    uint8_t q[17] = { 1, tipo }; for (int i = 0; i < 4; i++) q[2 + i] = (uint8_t)(conta >> 8 * i);
    uint16_t c = crc16(q, 15); q[15] = (uint8_t)c; q[16] = (uint8_t)(c >> 8); DO_CABO(manda_quadro(q, 17));
}
static void pc_novo(uint8_t quem) { DO_CABO(celular_novo(quem)); }
static void t_olhar(void)
{
    sim_zera(); cx = 0; celular_novo(7); pc_novo(9); anda(3000); OK(X[1].avisos == 0 && X[1].n == 0, "a placa falou sozinha pelo cabo");
    solto(T_OLHAR, 5); anda(3); OK(X[1].avisos == 1 && X[1].n_aviso == 51 && X[1].aviso[42] == 0 && !memcmp(X[1].aviso + 43, M.pagina[PAG_CHAVE] + 4, 8), "%u avisos de %u bytes", X[1].avisos, X[1].n_aviso);
    ativo(10, 0); pc_novo(9); uint32_t er = X[0].erros; for (int i = 0; i < 5000; i++) { solto(T_OLHAR, (uint32_t)i); anda(1); }
    OK(X[1].avisos >= 49 && X[1].avisos <= 51, "%u avisos em 5 s", X[1].avisos); OK(X[1].aviso[0] == ST_ATIVO && X[1].aviso[42] == 1 && !memcmp(X[1].aviso + 14, "\0\0\0", 4), "quem comanda: %u", X[1].aviso[42]);
    OK(P()->estado == ST_ATIVO && X[0].erros == er && corrente(0, 1100) == R_FEITO, "olhar atrapalhou o celular: motivo %d resp %d", P()->motivo, C.resp); LIMPO();
    sim_zera(); memset(M.pagina[PAG_CHAVE], 0xFF, PAGINA_BYTES); sim_reinicia(); pc_novo(9); anda(200); solto(T_OLHAR, 1); anda(3); OK(X[1].avisos == 1 && !X[1].aviso[43] && !X[1].aviso[50], "olhar sem chave"); solto(T_PARAR, 3); anda(3); OK(X[1].soltas == 1 && X[1].resp_conta == 3, "parar sem chave");
}
static void t_parar_cabo(void)
{
    for (int k = 0; k < 3; k++) {                       /* sem assinatura; com assinatura errada; com o contador lá no alto */
        cx = 0; ativo(16, 10); pc_novo(9); anda(2000); uint32_t antes = C.do_ap;
        if (k == 1) { uint8_t q[80]; memset(X[1].chave, 0x33, 16); DO_CABO(manda_quadro(q, monta(q, C.chave, 'A', T_PARAR, 77, 0, 0))); } else solto(T_PARAR, k ? 0xFFFFFFF0u : 77);
        uint32_t t = 0; while (P()->estado == ST_ATIVO && t < 100) { anda(1); t++; }
        OK(P()->motivo == M_PEDIDO_PC && t <= 2, "caso %d: motivo %d em %u ms", k, P()->motivo, t); OK(X[1].soltas == 1 && X[1].resp == R_FEITO && X[1].resp_conta == (k == 2 ? 0xFFFFFFF0u : 77), "caso %d: resposta", k);
        OK(arma() == R_ESPERE, "caso %d: armou logo depois: %d", k, C.resp); OK(testa_pede() == R_ESPERE, "caso %d: %d", k, C.resp); morto("parar pelo cabo");
        while (P()->espera_s) anda(1);
        OK(protocolo_sessao_de(VIA_RADIO) && C.do_ap > antes, "a sessão do celular caiu");
        OK(arma() == R_COMECOU, "caso %d: o celular não volta a armar por ordem nova: %d", k, C.resp); (void)PED(T_PARAR); LIMPO();
    }
    /* PROGRAMA e ARMAR que já estavam a caminho quando alguém apertou PARAR no PC */
    for (uint32_t atraso = 0; atraso <= 2600; atraso += 200) { cx = 0; pronto(); pc_novo(9); uint32_t arm = M.armadas, ouvido = C.do_ap; solto(T_PARAR, 1); anda(atraso); uint8_t e[8], q[80], r[2]; poe16(r, C.crc_prog); uint8_t n = cita(e, atraso < 1000 ? ouvido : C.do_ap, r, 2); manda_quadro(q, monta(q, C.chave, 'A', T_ARMAR, ++C.conta, e, n)); anda(900); OK(M.armadas == arm && P()->estado == ST_ESPERA, "ordem a caminho armou %u ms depois da parada", atraso); }
    /* não encurta a espera de 10 s, não troca nem apaga motivo de falha, não esconde a chave presa */
    ativo(10, 0); anda(3000); M.apaga_saude = 1; anda(10); OK(P()->motivo == M_TRAVA_CANAL, "%d", P()->motivo); for (int i = 0; i < 20; i++) { solto(T_PARAR, 1); anda(100); } OK(P()->estado == ST_FALHA && P()->motivo == M_TRAVA_CANAL && P()->espera_s >= 7, "motivo %d espera %u", P()->motivo, P()->espera_s);
    pronto(); M.q1_curto = true; for (int i = 0; i < 20 && P()->motivo != M_CHAVE_LIGADA; i++) { solto(T_PARAR, 1); anda(300); } OK(P()->motivo == M_CHAVE_LIGADA, "chave presa escondida: %d", P()->motivo);
    ativo(10, 0); M.parada_apertada = true; anda(5); solto(T_PARAR, 1); anda(5); OK(P()->motivo == M_PARADA_FISICA, "trocou o motivo: %d", P()->motivo); M.parada_apertada = false;
    sim_zera(); celular_novo(7); parea(); anda(11000); OK(testa_pede() == R_COMECOU, "%d", C.resp); anda(300); solto(T_PARAR, 1); anda(3); OK(P()->estado == ST_ESPERA && P()->motivo == M_PEDIDO_PC && !P()->teste_ok, "parar no teste: %d", P()->motivo); LIMPO();
    /* o programa do PC foi reaberto: PARAR sem assinatura vale na sessão antiga dele, que ainda não caiu */
    cx = 1; ativo(10, 0); anda(1000); X[1].vivo = false; solto(T_PARAR, 1); anda(3); OK(P()->estado == ST_ESPERA && P()->motivo == M_PEDIDO_PC, "%d", P()->motivo); cx = 0;
    /* pelo rádio, PARAR sem assinatura não vale */
    ativo(10, 0); uint8_t q[17] = { 1, T_PARAR, 9 }; uint16_t c = crc16(q, 15); q[15] = (uint8_t)c; q[16] = (uint8_t)(c >> 8); manda_quadro(q, 17); q[1] = T_OLHAR; c = crc16(q, 15); q[15] = (uint8_t)c; q[16] = (uint8_t)(c >> 8); uint32_t es = C.erros; manda_quadro(q, 17); anda(20); OK(P()->estado == ST_ATIVO && C.erros == es, "o rádio parou ou olhou sem assinatura"); LIMPO();
}
static void um_ola(int quem) { int volta = cx; cx = quem; C.recusa = 0; ola(); cx = volta; anda(20); }
static void t_um_por_vez(void)
{
    /* celular no comando */
    cx = 0; ativo(10, 0); pc_novo(9); um_ola(1); OK(X[1].recusa == RC_OUTRO && !X[1].aberta && P()->estado == ST_ATIVO, "PC entrou por cima: %d", X[1].recusa);
    M.botao_parear = true; anda(3200); M.botao_parear = false; um_ola(1); OK(X[1].recusa == RC_OUTRO && !protocolo_janela(), "com PAREAR: %d", X[1].recusa);
    /* PC no comando: o celular pareado insiste, cai, volta, e nada acontece com a sessão do cabo */
    cx = 1; ativo(10, 0); cx = 0; celular_novo(7); conecta(); um_ola(0); OK(X[0].recusa == RC_OUTRO && !X[0].aberta, "celular entrou por cima: %d", X[0].recusa);
    sim_celular_solta(); anda(500); OK(P()->estado == ST_ATIVO, "a queda do rádio parou o PC: %d", P()->motivo); conecta(); sim_celular_escreve("+EVENT:BLE_CONNECTED\n", 21); anda(50); sim_celular_escreve("\nready\n", 7); anda(3000); conecta(); sim_queda_grudada(); anda(50);
    OK(P()->estado == ST_ATIVO && protocolo_sessao_de(VIA_PC) && X[1].aberta, "avisos do rádio mexeram na sessão do cabo: %d", P()->motivo); DO_CABO(OK(corrente(0, 1100) == R_FEITO, "%d", C.resp));
    X[1].vivo = false; uint32_t t = 0; while (P()->estado == ST_ATIVO && t < 3000) { anda(1); t++; } OK(P()->motivo == M_SEM_PC && t <= 1600, "cabo puxado: motivo %d em %u ms", P()->motivo, t); morto("cabo puxado"); LIMPO();
    /* sessão do celular não cai porque o cabo se calou, e ordem assinada para uma ligação não vale na outra */
    cx = 0; pronto(); pc_novo(9); uint8_t q[80], e[8], r[2]; poe16(r, C.crc_prog); uint8_t k = cita(e, C.do_ap, r, 2); size_t n = monta(q, C.chave, 'A', T_ARMAR, C.conta + 1, e, k); DO_CABO(manda_quadro(q, n)); anda(50); OK(P()->estado == ST_ESPERA && !X[1].respostas, "ordem do celular entrou pelo cabo");
    k = cita(e, C.do_ap, r, 2); manda_quadro(q, monta(q, C.chave, 'A', T_ARMAR, ++C.conta, e, k)); anda(3); OK(C.resp == R_COMECOU, "a mesma ordem pelo rádio: %d", C.resp); (void)PED(T_PARAR);
    /* PC pega o desafio e trava; o celular entra e arma; o CONFIRMA atrasado não toma a sessão */
    for (int liga = 0; liga < 2; liga++) {
        cx = 1; pronto(); X[1].vivo = false; anda(1700); OK(!protocolo_sessao(), "PC calado"); X[1].aberta = false; X[1].segura = true; ola(); anda(20);
        cx = 0; celular_novo(7); M.botao_parear = true; anda(1); M.botao_parear = false; conecta(); if (liga) { X[1].segura = true; }
        /* o celular ainda não é pareado nesta placa: abre a janela dele, já sem pedido do PC */
        anda(5100); M.botao_parear = true; anda(3100); M.botao_parear = false; um_ola(1); OK(X[1].recusa == RC_OUTRO, "janela do celular: %d", X[1].recusa); um_ola(0); OK(X[0].aberta, "celular entrou: %d", X[0].recusa);
        DO_CABO(manda(T_CONFIRMA, 0, 0)); anda(20); OK(!X[1].aberta && protocolo_sessao_de(VIA_RADIO), "CONFIRMA atrasado tomou a sessão"); LIMPO();
    }
    /* o mesmo, com as duas ligações já conhecidas e sem janela: a proposta do cabo é anterior à sessão do celular */
    cx = 0; pronto(); X[0].vivo = false; anda(1700); pc_novo(9); DO_CABO(parea()); X[1].vivo = X[1].aberta = false; anda(1700); OK(!protocolo_sessao(), "calados"); X[1].segura = true; um_ola(1); OK(!X[1].recusa, "%d", X[1].recusa);
    uint8_t guardado[80]; size_t gn; DO_CABO(gn = monta(guardado, C.chave, 'A', T_CONFIRMA, 1, 0, 0)); manda_quadro(guardado, gn); anda(20); OK(!protocolo_sessao(), "CONFIRMA do cabo valeu pelo rádio"); um_ola(0); OK(X[0].aberta, "%d", X[0].recusa); anda(100); DO_CABO(manda_quadro(guardado, gn)); anda(20); OK(protocolo_sessao_de(VIA_RADIO), "tomou a sessão"); LIMPO();
}
static void t_parear_pc(void)
{
    /* o celular pareado e outro celular com a chave insistem sozinhos: a janela pedida pelo PC é só do PC */
    for (int outro = 0; outro < 2; outro++) {
        sim_zera(); cx = 0; celular_novo(7); parea(); X[0].vivo = false; anda(1700); if (outro) celular_novo(8); X[0].aberta = false; pc_novo(9);
        um_ola(1); OK(X[1].recusa == RC_APERTE_PAREAR, "%d", X[1].recusa); M.botao_parear = true; anda(3100); M.botao_parear = false; OK(protocolo_janela(), "janela");
        um_ola(0); OK(X[0].recusa == RC_OUTRO && !X[0].aberta, "celular gastou a janela do PC: %d", X[0].recusa); um_ola(1); OK(X[1].aberta && !protocolo_janela(), "PC: %d", X[1].recusa); 
        ajuste_t j; memoria_ajuste(&j); OK(j.tem_app && j.app[0] == 7, "o PC tomou o lugar do celular pareado"); X[1].vivo = false; anda(1700); um_ola(0); OK(X[0].aberta == !outro && (!outro || X[0].recusa == RC_APERTE_PAREAR), "celular %d depois do PC: %d", outro, X[0].recusa);
        X[0].vivo = false; X[1].aberta = false; anda(1700); um_ola(1); OK(X[1].aberta, "o mesmo PC volta sem PAREAR até desligar: %d", X[1].recusa); X[1].vivo = false; anda(1700);
        pc_novo(10); um_ola(1); OK(X[1].recusa == RC_APERTE_PAREAR && !X[1].aberta, "programa reaberto, outro número: %d", X[1].recusa);
        sim_reinicia(); pc_novo(9); anda(300); um_ola(1); OK(X[1].recusa == RC_APERTE_PAREAR && !X[1].aberta, "depois de desligar a placa: %d", X[1].recusa); LIMPO();
    }
    /* o PC pede com o celular ainda no comando, sem energia: é recusado, mas a janela que a pessoa abre em seguida é dele */
    for (int certa = 0; certa < 2; certa++) {
        sim_zera(); cx = 0; celular_novo(7); parea(); pc_novo(9); anda(5100); if (!certa) X[1].chave_ap[0] ^= 1;
        um_ola(1); OK(X[1].recusa == RC_OUTRO && X[0].aberta && protocolo_sessao_de(VIA_RADIO), "%d", X[1].recusa); X[0].vivo = false; M.botao_parear = true; anda(3100); M.botao_parear = false; OK(!protocolo_sessao() && protocolo_janela(), "janela");
        if (!certa) X[1].chave_ap[0] ^= 1;
        celular_novo(8); um_ola(certa ? 0 : 1); OK(X[!certa].recusa == RC_OUTRO && !X[!certa].aberta, "chave certa %d, gastou a janela do outro: %d", certa, X[!certa].recusa); um_ola(certa); OK(X[certa].aberta, "chave certa %d: %d", certa, X[certa].recusa); LIMPO();
    }
    /* com energia o pedido do PC nem é conferido, e por isso não reserva a janela que vem depois */
    ativo(10, 0); pc_novo(9); um_ola(1); OK(X[1].recusa == RC_OUTRO, "%d", X[1].recusa); (void)PED(T_PARAR); X[0].vivo = false; M.botao_parear = true; anda(3100); M.botao_parear = false; OK(protocolo_janela(), "janela");
    celular_novo(8); um_ola(1); OK(X[1].recusa == RC_OUTRO, "%d", X[1].recusa); um_ola(0); OK(X[0].aberta, "pedido feito com energia reservou a janela: %d", X[0].recusa); LIMPO();
    /* sem pedido do PC, a janela é do celular */
    sim_zera(); cx = 0; celular_novo(7); pc_novo(9); conecta(); M.botao_parear = true; anda(3100); M.botao_parear = false; um_ola(1); OK(X[1].recusa == RC_OUTRO && protocolo_janela(), "%d", X[1].recusa); um_ola(0); OK(X[0].aberta, "%d", X[0].recusa);
    /* chave errada pelo cabo: nem resposta, nem janela para o PC */
    X[0].vivo = false; anda(5200); X[1].chave_ap[0] ^= 1; um_ola(1); OK(!X[1].recusa, "respondeu a uma chave errada"); M.botao_parear = true; anda(3100); M.botao_parear = false; X[0].aberta = false; um_ola(0); OK(X[0].aberta, "pedido com chave errada reservou a janela: %d", X[0].recusa); LIMPO();
}

/* SATUROU aceso com menos de 7 mA pedidos, como quando Qx16 perde a solda: o canal também zera */
static void t_satura_baixo(void)
{
    for (unsigned ma = 2; ma <= 6; ma += 2) {
        ativo(ma, 4); anda(3000); while (saida_canal(0).agora_ua < ma * 1000u) anda(1);
        anda(500); OK(!saida_canal(0).sem_contato, "%u mA: zerou uma placa boa", ma);
        uint32_t n = M.pulsos[0]; M.satura_preso[0] = true; anda(400); canal_estado_t e = saida_canal(0);
        OK(e.sem_contato && e.alvo_ua == 0 && M.pulsos[0] - n == 5, "%u mA, SATUROU aceso: alvo %u depois de %u pulsos", ma, e.alvo_ua, M.pulsos[0] - n);
        OK(P()->estado == ST_ATIVO && saida_canal(1).alvo_ua == 4000, "%u mA: o outro canal tem de seguir", ma);
    }
    /* com 4 pulsos ruins não zera, e os bons descontam: a segunda vez começa do zero */
    ativo(4, 0); anda(3000); while (saida_canal(0).agora_ua < 4000) anda(1);
    for (int k = 0; k < 2; k++) {
        uint32_t m = M.pulsos[0]; M.satura_preso[0] = true; for (int t = 0; t < 300 && M.pulsos[0] - m < 4; t++) anda(1);
        anda(3); M.satura_preso[0] = false; anda(400); OK(!saida_canal(0).sem_contato && saida_canal(0).alvo_ua == 4000 && M.pulsos[0] - m > 12, "zerou com 4 pulsos ruins, vez %d, %u pulsos", k + 1, M.pulsos[0] - m);
    }
    /* poucos pulsos por ciclo: os pulsos fracos das rampas não podem descontar os ruins do patamar */
    pronto(); programa_t p = padrao(); p.freq_hz = 3; p.canal[0].subida_ds = p.canal[0].descida_ds = 20; p.canal[0].firme_ds = 5; p.sessao_s = 600; OK(programa(&p) == R_FEITO, "%d", C.resp); (void)arma(); anda(700); (void)PED(T_INICIAR);
    for (unsigned k = 200; k <= 600; k += 200) (void)corrente(0, k);
    (void)corrente(0, 750); anda(40000); OK(saida_canal(0).alvo_ua == 7500, "%u", saida_canal(0).alvo_ua); M.ohms[0] = 0; anda(60000); OK(saida_canal(0).sem_contato, "3 Hz com rampa, solto há 60 s: alvo %u", saida_canal(0).alvo_ua); LIMPO();
}

int main(int argc, char **argv)
{
    cx = argc > 2 && !strcmp(argv[2], "pc");
    static const struct { const char *n; void (*f)(void); } T[] = { { "cifra", t_cifra }, { "programa", t_programa }, { "memoria", t_memoria }, { "autoteste", t_autoteste }, { "defeitos", t_defeitos }, { "sessao", t_sessao }, { "corrente", t_corrente }, { "paradas", t_paradas }, { "trava_espera", t_trava_espera }, { "regras", t_regras },
        { "eletrodo", t_eletrodo }, { "satura_baixo", t_satura_baixo }, { "sem_tensao", t_sem_tensao }, { "pulso_ruim", t_pulso_ruim }, { "simulador", t_simulador }, { "protocolo", t_protocolo }, { "ordem_errada", t_ordem_errada }, { "radio", t_radio }, { "intermediario", t_intermediario }, { "lixo", t_lixo }, { "giro", t_giro }, { "cristal", t_cristal }, { "toque", t_toque }, { "toque_solta", t_toque_solta }, { "toque_acaso", t_toque_acaso }, { "toque_firme", t_toque_firme },
        { "olhar", t_olhar }, { "parar_cabo", t_parar_cabo }, { "um_por_vez", t_um_por_vez }, { "parear_pc", t_parear_pc } };
    int rodou = 0;
    for (size_t i = 0; i < sizeof T / sizeof *T; i++) {
        if (argc > 1 && strcmp(T[i].n, argv[1])) continue;
        rodou++; atual = T[i].n; int a = falhas, b = feitos; T[i].f(); printf("%-14s %s (%d conferências)\n", atual, falhas == a ? "passou" : "FALHOU", feitos - b); fflush(stdout);
    }
    printf("%d conferências, %d falhas\n", feitos, falhas); if (!rodou) printf("teste desconhecido\n");
    return falhas != 0 || !rodou;
}
