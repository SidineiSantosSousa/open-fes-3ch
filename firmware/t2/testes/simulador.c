#include "simulador.h"
#include "cifra.h"
#include "fes.h"
#include "memoria.h"
#include <math.h>
#include <setjmp.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

mundo_t M;
void (*sim_celular_recebe)(char c), (*sim_pc_recebe)(char c);

static struct {
    bool bate, armar, armar_antes, q1;
    uint32_t us_bate, us_armar_subiu, us_armar_desceu, us_bate_parou, periodo_bate;
    bool bate_vivo;
    double v5;
    struct {
        double vset1, vset, media; bool trava, saude, sat, pol; uint16_t frac; double aceso_us;
        uint32_t us_viva, us_saude, us_caiu, us_liga_apagou, us_pol; bool eco_borda;
        uint32_t janela[200]; unsigned jn; uint32_t soma;        /* us acesos por ms, 200 ms */
    } i[3];
    /* pulso */
    bool ativo, pronto; pulso_t p; pulso_fim_t fim; int etapa; uint32_t t0; bool amostrou;
    uint32_t fim_anterior;
    /* rádio */
    bool r_lig, r_pronto, r_con; uint32_t r_us; char para_mcu[8192]; unsigned pm, pt; char linha[256]; unsigned ln; bool eco;
    /* cabo do PC */
    bool c_lig; char c_para_mcu[8192]; unsigned cm, ct;
    bool em_teste; uint32_t meios, leituras; cristal_t cristal;      /* o desta partida; não muda até a próxima */
} S;

void sim_infracao(const char *f, ...)
{
    if (M.infracoes++) return;
    va_list a; va_start(a, f);
    int n = snprintf(M.primeira, sizeof M.primeira, "[%.3f s] ", M.us / 1e6);
    vsnprintf(M.primeira + n, sizeof M.primeira - (size_t)n, f, a);
    va_end(a);
}

/* ---- placa ---- */
enum { T_VSET, T_MEDIA, T_SOBE, T_DESCE, T_CAP, TAUS };
static double queda(int t, uint32_t dt)                       /* 1 - exp(-dt/tau), guardado por passo: a conta é sempre a mesma */
{
    static const double tau[TAUS] = { 10000, 200000, 2000, 5000, 3000000 };
    static double g[TAUS][501];
    if (dt > 500) return 1 - exp(-(double)dt / tau[t]);
    if (g[t][dt] == 0 && dt) g[t][dt] = 1 - exp(-(double)dt / tau[t]);
    return g[t][dt];
}
static bool bomba(void) { return M.q3_curto || (S.bate_vivo && M.us - S.us_bate < 60000u); }

static void ilha(int c, uint32_t dt)
{
    bool viva = S.v5 > 3.5;
    bool pol = M.pol_preso[c] ? M.pol_preso[c] == 1 : S.i[c].pol;
    bool liga = S.ativo && S.p.canal == c && S.etapa > 0 && (S.etapa & 1);      /* etapas ímpares: LIGA aceso */
    M.liga[c] = liga;
    double uf = M.cap_uf[c] ? M.cap_uf[c] : 30;                /* capacitor de bloqueio: descarrega em 100k, com ou sem energia */
    M.vc[c] -= M.vc[c] * (uf == 30 ? queda(T_CAP, dt) : uf < 0 ? 1 : 1 - exp(-(double)dt / (uf * 1e5)));
    if (!viva) {
        S.i[c].trava = S.i[c].saude = S.i[c].sat = false; S.i[c].us_viva = S.i[c].us_saude = 0; S.i[c].media = S.i[c].vset = S.i[c].vset1 = S.i[c].aceso_us = 0;
        if (liga) sim_infracao("LIGA_%d aceso com a ilha sem energia", c + 1);
        return;
    }
    S.i[c].us_viva += dt;
    double alvo = S.i[c].frac * 2.5 / 10000, k = queda(T_VSET, dt);
    S.i[c].vset1 += (alvo - S.i[c].vset1) * k; S.i[c].vset += (S.i[c].vset1 - S.i[c].vset) * k;
    S.i[c].media += ((liga ? 1 : 0) - S.i[c].media) * queda(T_MEDIA, dt);
    S.i[c].aceso_us = liga ? S.i[c].aceso_us + dt : 0;
    if (!M.sem_repeticao[c] && S.i[c].media > 0.156) S.i[c].trava = true;
    bool fase = !M.sem_fase[c] && S.i[c].aceso_us > 820;
    if (fase) S.i[c].trava = true;
    if (M.apaga_saude == c + 1) { S.i[c].trava = true; M.apaga_saude = 0; }
    if (M.sem_trava[c] && !liga) S.i[c].trava = false;
    bool s = S.i[c].us_viva > 20000 && !S.i[c].trava && !M.saude_morta[c];
    if (s && !S.i[c].saude) S.i[c].us_saude = M.us;
    if (!s && S.i[c].saude) S.i[c].us_caiu = M.us;
    S.i[c].saude = s;
    /* corrente: pedido pela lei do circuito, limitado a 36 V na carga */
    double is = 1.047 * S.i[c].vset - 0.117; if (is < 0) is = 0;
    double pedida = is / 33.333 * 1000, maxima = M.ohms[c] ? 36000.0 / M.ohms[c] : 0, sai = pedida < maxima ? pedida : maxima;
    if (S.i[c].trava) sai = 0;
    S.i[c].sat = (liga && !S.i[c].trava && pedida > 6 && maxima < pedida * 0.98 && !M.satura_morto[c]) || M.satura_preso[c];
    if (liga) {
        M.carga[c] += (pol ? 1 : -1) * sai * dt / 1000.0;
        if (uf > 0) M.vc[c] += (pol ? 1 : -1) * sai * dt / 1000.0 / uf;
        if (fabs(M.vc[c]) > M.vc_max) M.vc_max = fabs(M.vc[c]);
        if ((M.vc[c] > 3.15 && !M.corte_morto[c][0]) || (M.vc[c] < -3.26 && !M.corte_morto[c][1])) S.i[c].trava = true;
        if (M.corta_corrente_ua[c] && sai * 1000 > M.corta_corrente_ua[c]) S.i[c].trava = true;
        M.ma_x10[c] = (uint32_t)(sai * 10); if (M.ma_x10[c] > M.ma_pico_x10) M.ma_pico_x10 = M.ma_x10[c];
        if (sai > 55) sim_infracao("canal %d pediu %.1f mA", c + 1, sai);
        S.i[c].soma += dt;
    }
}

static void fisica(uint32_t dt)
{
    double par = M.parada_apertada && !M.parada_soldada ? 0 : M.par_mv / 1000.0;
    bool sobe = S.armar && !S.armar_antes;
    S.armar_antes = S.armar;
    if (sobe && bomba() && par > 4) S.q1 = true;
    if (!(S.armar || M.q2_curto) || !bomba() || par < 3) S.q1 = false;
    if (M.q2_curto && bomba() && par > 4) S.q1 = true;
    double alvo = (S.q1 || M.q1_curto) && par > 1 ? par - M.queda_mv / 1000.0 : 0;
    S.v5 += (alvo - S.v5) * queda(alvo > S.v5 ? T_SOBE : T_DESCE, dt);
    M.ilhas = S.v5 > 3.5;
    for (int c = 0; c < 3; c++) ilha(c, dt);
}

/* avança o pulso: etapa 1 primeira fase, 2 intervalo, 3 segunda fase. Confere as regras do documento. */
static void pulso_anda(void)
{
    if (!S.ativo) return;
    int c = S.p.canal;
    uint32_t t = M.us - S.t0, f = S.p.fase_us, g = S.p.intervalo_us;
    if ((int32_t)t < 0) { if ((int32_t)t >= -60) S.i[c].pol = S.p.pol; return; }
    int e = t < f ? 1 : !S.p.duas ? 4 : t < f + g ? 2 : t < 2 * f + g ? 3 : 4;
    if (e != S.etapa) {
        if (e == 1) {
            if (!S.i[c].saude && !S.em_teste && M.us - S.i[c].us_caiu > 10000) sim_infracao("LIGA_%d 10 ms depois de SAUDE apagar", c + 1);
            if (S.i[c].us_saude == 0 || (S.i[c].saude && !M.sem_trava[c] && M.us - S.i[c].us_saude < 50000)) sim_infracao("LIGA_%d só %u us depois de SAUDE", c + 1, M.us - S.i[c].us_saude);
            M.pulsos[c]++;
        }
        if (e == 2 && M.sem_segunda) { M.sem_segunda--; S.fim.incompleto = true; e = 4; }
        if (e == 2) S.i[c].pol = !S.p.pol;
        S.etapa = e; S.amostrou = false;
    }
    if ((e == 1 || e == 3) && !S.amostrou && (e == 1 ? t : t - f - g) + 10 >= f) { S.fim.saturou[e == 3] = S.i[c].sat; S.amostrou = true; }
    if (e == 4) { S.ativo = M.liga[c] = false; S.pronto = true; S.fim.canal = (uint8_t)c; S.fim_anterior = M.us; S.etapa = 0; }
}

static uint32_t ate_borda(uint32_t d)                         /* o passo nunca atravessa o começo ou o fim de uma fase: as duas saem com a mesma largura */
{
    int32_t t = (int32_t)(M.us - S.t0), f = S.p.fase_us, g = S.p.intervalo_us, b[4] = { 0, f, f + g, 2 * f + g };
    for (int i = 0; i < 4; i++) if (b[i] > t && (uint32_t)(b[i] - t) < d) d = (uint32_t)(b[i] - t);
    return d;
}

static void passa(uint32_t us)
{
    while (us) {
        bool perto = S.ativo && (int32_t)(M.us - S.t0) > -600;
        uint32_t d = perto ? 10 : 100; if (d > us) d = us;
        if (perto) d = ate_borda(d);
        pulso_anda();
        fisica(d);
        M.us += d; us -= d;
        pulso_anda();
    }
}

/* ---- o que o núcleo chama ---- */
uint32_t sim_relogio;
uint32_t placa_us(void) { return M.us + sim_relogio; }

bool placa_pulso(const pulso_t *p)
{
    uint32_t inicio = p->inicio_us - sim_relogio, e = inicio - M.us;
    if (S.ativo || S.pronto || e < 100 || e > 10000) return false;
    bool teste = S.i[p->canal].frac == 0 || !p->duas;          /* só o teste de partida usa fase única */
    if (teste) M.pulsos_teste++;
    if (p->fase_us > 500 && !(teste && S.i[p->canal].frac == 0)) sim_infracao("fase de %u us", p->fase_us);
    if (p->fase_us > 1500) sim_infracao("fase de teste de %u us", p->fase_us);
    if (p->duas && p->intervalo_us < 60) sim_infracao("intervalo de %u us", p->intervalo_us);
    if (!M.ilhas) sim_infracao("pulso com as ilhas sem energia");
    for (int c = 0; c < 3; c++) if (c != p->canal && M.liga[c]) sim_infracao("dois canais ao mesmo tempo");
    S.p = *p; S.ativo = true; S.etapa = 0; S.t0 = inicio; memset(&S.fim, 0, sizeof S.fim);
    S.em_teste = teste && !M.bancada;
    return true;
}
bool placa_pulso_livre(void) { return !S.ativo && !S.pronto; }
void placa_pulso_corta(void) { S.ativo = S.pronto = false; S.etapa = 0; }
bool placa_pulso_fim(pulso_fim_t *f) { if (!S.pronto) return false; *f = S.fim; S.pronto = false; return true; }

void placa_pedido(uint8_t c, uint16_t f) { S.i[c].frac = f; }
void placa_bate(bool n)
{
    if (n != S.bate) {
        if (M.us < 200000) sim_infracao("BATE mexeu antes de 200 ms");
        S.periodo_bate = M.us - S.us_bate; S.us_bate = M.us; S.bate_vivo = true;
    }
    S.bate = n;
}
void placa_armar(bool n)
{
    if (n && !S.armar) {
        if (M.us < 200000) sim_infracao("ARMAR antes de 200 ms");
        if (S.us_armar_desceu && M.us - S.us_armar_desceu < 300000) sim_infracao("ARMAR subiu %u us depois de descer", M.us - S.us_armar_desceu);
        if (!S.bate_vivo) M.armar_sem_bate++;                 /* só o passo 3 do teste de partida pode */
        S.us_armar_subiu = M.us; M.armadas++;
    }
    if (!n && S.armar) { S.us_armar_desceu = M.us; for (int c = 0; c < 3; c++) if (M.liga[c] && S.ativo) sim_infracao("ARMAR caiu com LIGA aceso"); }
    S.armar = n;
}

void placa_le(leitura_t *l)
{
    double par = M.parada_apertada && !M.parada_soldada ? 0 : M.par_mv;
    memset(l, 0, sizeof *l);
    S.leituras++;
    l->vin_mv = M.vin_mv; l->par_mv = (int32_t)par; l->sai_mv = (int32_t)(S.v5 * 1000);
    for (int c = 0; c < 3; c++) {
        bool viva = S.v5 > 3.5;
        l->saude[c] = S.i[c].saude && !(M.saude_tremula && c == 1 && S.leituras % 40 == 0);
        if (M.pisca_ms[c]) { M.pisca_ms[c]--; l->saude[c] = false; }
        l->saturou[c] = viva && S.i[c].sat;
        bool oscila = viva && S.i[c].frac > 0 && S.i[c].frac < 10000 && !M.eco_morto[c];
        l->eco[c] = M.eco_preso[c] || (viva && !M.eco_morto[c] && (S.i[c].frac == 10000 || (oscila && (M.us / 100) % 10 < S.i[c].frac / 1000u)));
        if (oscila) l->eco_bordas |= (uint8_t)(1u << c);
    }
    l->parear = M.botao_parear;
}
void placa_luz_bt(bool a) { M.luz = a; }
cristal_t placa_cristal(void) { return S.cristal; }
void placa_cristal_reconhece(void) { if (M.cristal == CRISTAL_PAROU) M.cristal = CRISTAL_BOM; }      /* vale na próxima partida */

/* ---- memória ---- */
static jmp_buf fora;
static bool pode_sair;
static void gasta(void) { if (M.falta_energia > 0 && --M.falta_energia == 0) { M.sem_energia = true; M.falta_energia = -1; if (pode_sair) longjmp(fora, 1); } }
const uint8_t *placa_pagina(uint8_t p) { return M.pagina[p]; }
bool placa_pagina_apaga(uint8_t p)
{
    if (M.ilhas || S.armar) sim_infracao("memória apagada com as ilhas ligadas");
    if (p == PAG_CHAVE) { sim_infracao("página da chave apagada"); return false; }
    memset(M.pagina[p], 0xFF, PAGINA_BYTES / 2); gasta();          /* faltar energia no meio deixa a página pela metade */
    memset(M.pagina[p], 0xFF, PAGINA_BYTES); gasta();
    passa(30000);
    return true;
}
bool placa_pagina_grava(uint8_t p, uint16_t onde, const void *d, uint16_t n)
{
    const uint8_t *o = d;
    if (M.ilhas || S.armar) sim_infracao("memória gravada com as ilhas ligadas");
    if (p == PAG_CHAVE || (onde | n) & 1 || onde + n > (int)PAGINA_BYTES) { sim_infracao("gravação fora do lugar"); return false; }
    for (unsigned i = 0; i < n; i += 2) {
        uint8_t *a = &M.pagina[p][onde + i];
        if (a[0] != 0xFF || a[1] != 0xFF) return false;
        a[0] = o[i]; a[1] = o[i + 1]; gasta();
    }
    return true;
}

/* ---- rádio: módulo PB-03F com firmware de comandos ---- */
static void ao_mcu(const char *t, size_t n) { while (n--) { S.para_mcu[S.pm++ % sizeof S.para_mcu] = *t++; } }
static void diz(const char *t) { ao_mcu(t, strlen(t)); }
void placa_radio_energia(bool l)
{
    if (l && !S.r_lig) { S.r_us = M.us; S.eco = true; S.ln = 0; }
    if (!l) { S.r_pronto = S.r_con = false; S.pt = S.pm; }
    S.r_lig = l;
}
static void radio_anda(void)
{
    if (S.r_lig && !S.r_pronto && !M.radio_mudo && M.us - S.r_us > 300000) {
        S.r_pronto = true;
        diz("################################################\r\narch:PHY6252,NULL\r\ncompany:Ai-Thinker|B&T\r\nble_mac:000000000000\r\nfirmware_version:release/v0.0.0\r\nready\r\n################################################\r\n");
    }
}
bool placa_radio_envia(const uint8_t *d, size_t n)
{
    if (!S.r_lig || !S.r_pronto) return true;
    for (; n--; d++) {
        if (S.r_con) { if (sim_celular_recebe) sim_celular_recebe((char)*d); continue; }
        if (S.eco) ao_mcu((const char *)d, 1);
        if (*d != '\n') { if (S.ln < 255) S.linha[S.ln++] = (char)*d; continue; }
        while (S.ln && S.linha[S.ln - 1] == '\r') S.ln--;
        S.linha[S.ln] = 0; S.ln = 0;
        if (!strcmp(S.linha, "ATE0")) { S.eco = false; diz("\r\nOK\r\n"); } else if (!strcmp(S.linha, "AT")) diz("\r\nOK\r\n");
        else { diz("Unknown cmd:"); diz(S.linha); diz("\r\n"); sim_infracao("dado mandado ao rádio sem celular"); }
    }
    return true;
}
int placa_radio_recebe(void) { return S.pt == S.pm ? -1 : (uint8_t)S.para_mcu[S.pt++ % sizeof S.para_mcu]; }
void sim_celular_conecta(void) { if (S.r_pronto && !S.r_con) { S.r_con = true; diz("+EVENT:BLE_CONNECTED\r\n>"); } }
void sim_celular_solta(void) { if (S.r_con) { S.r_con = false; diz("\r\n+EVENT:BLE_DISCONNECT\r\n"); } }
void sim_queda_grudada(void) { if (S.r_con) { ao_mcu("~AQMF", 5); S.r_con = false; diz("+EVENT:BLE_DISCONNECT\r\n"); } }
bool sim_celular_conectado(void) { return S.r_con; }
void sim_celular_escreve(const char *t, size_t n) { if (S.r_con) ao_mcu(t, n); }

/* ---- cabo do PC ---- */
void placa_pc_liga(void) { S.c_lig = true; }
bool placa_pc_envia(const uint8_t *d, size_t n) { if (!S.c_lig) sim_infracao("porta do PC usada sem ligar"); while (n--) { if (sim_pc_recebe) sim_pc_recebe((char)*d); d++; } return true; }
int placa_pc_recebe(void) { return S.ct == S.cm ? -1 : (uint8_t)S.c_para_mcu[S.ct++ % sizeof S.c_para_mcu]; }
void sim_pc_escreve(const char *t, size_t n) { while (S.c_lig && n--) S.c_para_mcu[S.cm++ % sizeof S.c_para_mcu] = *t++; }

/* ---- andamento ---- */
void sim_reinicia(void)
{
    memset(&S, 0, sizeof S);
    M.us = 0; M.sem_energia = false; M.ilhas = false; memset(M.liga, 0, sizeof M.liga); S.cristal = M.cristal;
    if (setjmp(fora) == 0) { pode_sair = true; fes_inicia(); }
    pode_sair = false;
}
void sim_cristal_para(cristal_t depois)
{
    placa_pulso_corta(); placa_armar(false);
    passa(100000);
    M.cristal = depois; sim_reinicia();
}
void sim_guarda_com_falta(int16_t desvio, int operacoes)
{
    ajuste_t a;
    memoria_ajuste(&a); a.desvio_dif_mv = desvio; M.falta_energia = operacoes;
    if (setjmp(fora) == 0) { pode_sair = true; (void)memoria_guarda_ajuste(&a); }
    pode_sair = false; M.falta_energia = -1; M.sem_energia = false;
}
void sim_zera(void)
{
    memset(&M, 0, sizeof M);
    M.par_mv = 5100; M.queda_mv = 450; M.vin_mv = 12000; M.falta_energia = -1;
    memset(M.pagina, 0xFF, sizeof M.pagina);
    uint8_t *p = M.pagina[PAG_CHAVE];
    memcpy(p, "FES1", 4);
    for (int i = 0; i < 24; i++) p[4 + i] = (uint8_t)(i * 7 + 1);
    uint16_t c = crc16(p, 28); p[28] = (uint8_t)c; p[29] = (uint8_t)(c >> 8);
    uint8_t *q = M.pagina[PAG_CONTA_A];                       /* primeira partida sorteada, como faz gera_chave.py */
    q[0] = 0x40; q[4] = 0xBF; q[1] = q[2] = q[3] = 0; q[5] = q[6] = q[7] = 0xFF;
    sim_reinicia();
}

static void confere_tempo(void)                               /* a cada ms: soma das fases em 200 ms, até 10%, fora do teste */
{
    for (int c = 0; c < 3; c++) {
        uint32_t *j = S.i[c].janela; unsigned n = S.i[c].jn;
        j[n % 200] = S.i[c].soma; S.i[c].jn++;
        if (n >= 200 && !S.em_teste && M.pulsos[c] && S.i[c].soma - j[(n + 1) % 200] > 20000 + 500) sim_infracao("canal %d acima de 10%% do tempo", c + 1);
    }
}
static void confere_ms(void)
{
    confere_tempo();
    if (S.bate_vivo && M.us - S.us_bate > 2000) S.bate_vivo = false;
}

void sim_meio(void)
{
    if (setjmp(fora) == 0) {
        pode_sair = true;
        passa(500); radio_anda(); fes_passo(1);
        if (++S.meios % 2 == 0) confere_ms();
    }
    pode_sair = false;
}
void sim_anda(uint32_t ms) { for (uint32_t k = 0; k < ms * 2 && !M.sem_energia; k++) sim_meio(); }
void sim_atrasa(uint32_t ms) { for (uint32_t k = 0; k < ms; k++) { passa(1000); confere_tempo(); } fes_passo(ms * 2); }
