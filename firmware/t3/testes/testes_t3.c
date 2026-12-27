/* Testes do que a T3 tem a mais. Os testes da T2 entram inteiros: rodam também aqui, sobre o núcleo da T3, e emprestam as funções de apoio.
   Uso: testes_t3 [nome [pc]]. Nome que não é daqui vai para os testes da T2. */
#include "simulador_t3.h"
#include "musculo.h"
#include <math.h>
#define main main_da_t2
#include "testes_da_t2.c"                     /* t2/testes/testes.c, com um acerto de tempo feito em CMakeLists.txt */
#undef main

/* ---- mensagens de LEITURA: guardadas aqui, sem passar pelo contador que as ordens citam ---- */
static struct { uint8_t d[64], n; uint32_t conta, quantas, us, maior_espaco, ruins, estado_us, antes, depois; char linha[300]; unsigned k; } V[2];     /* a menor distância de uma LEITURA até o ESTADO seguinte, e desde o anterior */
static void (*antigo[2])(char);
static void separa(int via, char c)
{
    if (c != '\n') { if (V[via].k < 299) V[via].linha[V[via].k++] = c; return; }
    V[via].linha[V[via].k] = 0; V[via].k = 0;
    const char *t = strrchr(V[via].linha, '~');
    if (t) {
        uint8_t q[200], v[100]; size_t k = 0; uint32_t a = 0; unsigned b = 0;
        for (t++; *t; t++) { a = a << 6 | (uint32_t)(strchr(B64, *t) - B64); b += 6; if (b >= 8) { b -= 8; q[k++] = (uint8_t)(a >> b); } }
        if (k > 17 && q[1] == T_LEITURA) {
            uint32_t conta = q[2] | q[3] << 8 | (uint32_t)q[4] << 16 | (uint32_t)q[5] << 24;
            monta(v, X[via].chave, 'D', q[1], conta, q + 7, q[6]);
            if (memcmp(v, q, k) || conta <= V[via].conta || k != 17u + q[6]) V[via].ruins++;
            if (V[via].quantas && M.us - V[via].us > V[via].maior_espaco) V[via].maior_espaco = M.us - V[via].us;
            if (M.us - V[via].estado_us < V[via].depois) V[via].depois = M.us - V[via].estado_us;
            memcpy(V[via].d, q + 7, q[6]); V[via].n = q[6]; V[via].conta = conta; V[via].quantas++; V[via].us = M.us;
            return;
        }
        if (k > 17 && q[1] == T_ESTADO) { V[via].estado_us = M.us; if (V[via].quantas && M.us - V[via].us < V[via].antes) V[via].antes = M.us - V[via].us; }
    }
    for (const char *s = V[via].linha; *s; s++) antigo[via](*s);
    antigo[via]('\n');
}
static void separa0(char c) { separa(0, c); }
static void separa1(char c) { separa(1, c); }
static void separa_liga(void)
{
    if (sim_celular_recebe != separa0) { antigo[0] = sim_celular_recebe; antigo[1] = sim_pc_recebe; sim_celular_recebe = separa0; sim_pc_recebe = separa1; }
    memset(V, 0, sizeof V); V[0].antes = V[0].depois = V[1].antes = V[1].depois = UINT32_MAX;
}
static uint16_t v16(int i) { return (uint16_t)(V[cx].d[i] | V[cx].d[i + 1] << 8); }

/* ---- apoio ---- */
static const le_painel_t *L(void) { return musculo_painel(); }
static uint8_t ensina(uint8_t quais) { return pede(T_ENSINAR, &quais, 1); }
static uint8_t escuta(uint8_t contrai, uint8_t canal, unsigned gatilho, uint8_t janela) { uint8_t d[5] = { contrai, canal, (uint8_t)gatilho, (uint8_t)(gatilho >> 8), janela }; return pede(T_ESCUTAR, d, 5); }
static void armado(const programa_t *p) { pronto(); separa_liga(); OK(programa(p) == R_FEITO, "%d", C.resp); OK(arma() == R_COMECOU, "%d", C.resp); anda(700); OK(P()->estado == ST_ARMADO, "%d", P()->estado); }
static void descansa(void) { for (uint8_t i = 0; i < 3; i++) while (saida_canal(i).falta_s) anda(1); }
static uint32_t ate_fechar(uint32_t max) { uint32_t t = 0; while (musculo_ocupado() && t < max) { anda(1); t++; } return t; }
static void ate_escutar(void) { for (int i = 0; i < 9000 && L()->fase != LE_ESCUTA && musculo_ocupado(); i++) anda(1); OK(L()->fase == LE_ESCUTA, "fase %d fim %d", L()->fase, L()->fim); }
static bool ligado(void) { return saida_canal(0).no_tempo || saida_canal(1).no_tempo || saida_canal(2).no_tempo; }
#define QUIETO() OK(!sim_leitor_aberto() && !musculo_ocupado(), "o leitor ficou aberto")
static void sobe_depois(uint8_t canal, unsigned ma)  /* sobe_no_toque para um canal que pode começar depois do toque */
{
    for (int v = 0; v < 20 && saida_canal(canal).alvo_ua < ma * 1000u; v++) {
        while (saida_canal(canal).falta_s) anda(1);
        OK(toca((uint8_t)(1u << canal)) == R_FEITO, "%d", C.resp); for (int i = 0; i < 60000 && !saida_canal(canal).puxa; i++) anda(1);
        for (unsigned k = saida_canal(canal).alvo_ua / 10u + 100; k <= ma * 100u && corrente(canal, k) == R_FEITO; k += 100) anda(200);
        while (saida_canal(canal).no_tempo) anda(1);
    }
    OK(saida_canal(canal).alvo_ua == ma * 1000u, "canal %d: %u", canal + 1, saida_canal(canal).alvo_ua); descansa();
}
/* Até o leitor fechar e por mais 5 s, confere a última LEITURA a cada milissegundo: ela chega logo em cada mudança, conta certo os décimos que faltam, e o resultado se repete por 3 s. */
#define LOGO_MS (2 * LONGE_MS)
static void acompanha(unsigned janela_s)
{
    const uint8_t *d = V[cx].d; le_fase_t f = L()->fase; uint32_t t = 3, fases = 0, errou = 0; OK(f == LE_PREPARA && d[0] == f, "abriu na fase %d, e a mensagem diz %u", f, d[0]);
    while (musculo_ocupado()) {
        anda(1); t++; if (L()->fase != f) { f = L()->fase; t = 0; fases++; }
        if (t < LOGO_MS) continue;
        uint32_t veio = (M.us - V[cx].us) / 1000u; if (t == LOGO_MS) OK(d[0] == f && d[4] == L()->vez && veio <= LOGO_MS, "a fase %d não foi avisada: fase %u há %u ms", f, d[0], veio);
        uint32_t dura = f == LE_RELAXA ? 8000 : f == LE_ESCUTA ? janela_s * 1000u : f == LE_DESCANSO ? (d[4] ? 5000u : 6000u) : f == LE_ESFORCO ? 5000u : 0;
        int falta = dura + veio > t ? (int)(dura + veio - t + 99) / 100 : 0; if (abs(d[5] - falta) > 1 && !errou++) OK(false, "fase %d, %u ms: faltam %d décimos, e a mensagem diz %u", f, t, falta, d[5]);
    }
    anda(LOGO_MS); OK(fases && d[0] == LE_PARADO && d[1] == L()->fim && d[2] == L()->numero, "%u fases; no fim, fase %u, fim %u e número %u", fases, d[0], d[1], d[2]);
    uint32_t n = V[cx].quantas; anda(3100); n = V[cx].quantas - n; OK(n >= 13 && n <= 15, "%u mensagens depois do fim", n); n = V[cx].quantas; anda(1900); OK(V[cx].quantas == n, "não para de mandar");
}

static void t_ensina(void)
{
    programa_t p = por_toque(); p.canal[2] = p.canal[1]; armado(&p);
    G.obedece_uv[0] = 12; G.obedece_uv[1] = 30; G.obedece_uv[2] = 0; uint32_t n = total();
    OK(ensina(7) == R_COMECOU, "%d", C.resp); OK(PED(T_INICIAR) == R_ESTADO, "iniciou durante o aprendizado: %d", C.resp); OK(ensina(1) == R_ESTADO, "%d", C.resp);
    static const uint8_t ORDEM[] = { LE_PREPARA, LE_DESCANSO, LE_ESFORCO, LE_DESCANSO, LE_ESFORCO, LE_DESCANSO, LE_ESFORCO, LE_PARADO }; unsigned k = 0; uint32_t t = 0, desde = 0;
    for (; t < 60000 && k < 7; t++) { anda(1); if (L()->fase != ORDEM[k]) { k++; OK(L()->fase == ORDEM[k], "fase %d no lugar de %d", L()->fase, ORDEM[k]); uint32_t d = t - desde; desde = t; if (k > 1 && k < 8) OK(d >= (k == 2 ? 5990u : 4990u) && d <= (k == 2 ? 6010u : 5010u), "fase %u durou %u ms", k - 1, d); } }
    OK(t > 31000 && t < 32500, "levou %u ms", t); OK(L()->fim == FIM_APRENDEU && L()->numero == 1, "fim %d", L()->fim); QUIETO();
    const le_canal_t *c = L()->c; OK(c[0].qualidade == Q_BOM && c[1].qualidade == Q_BOM && c[2].qualidade == Q_FRACO, "%u %u %u", c[0].qualidade, c[1].qualidade, c[2].qualidade);
    OK(c[0].repouso > 10 && c[0].repouso < 40 && c[0].esforco > 100 && c[0].esforco < 150, "repouso %u esforço %u", c[0].repouso, c[0].esforco); OK(c[1].esforco > 250 && c[1].esforco < 370, "esforço %u", c[1].esforco);
    for (int i = 0; i < 2; i++) OK(fabs(c[i].gatilho - sqrt(c[i].repouso * (double)c[i].esforco)) <= 1, "gatilho %u de %u e %u", c[i].gatilho, c[i].repouso, c[i].esforco);
    OK(!c[2].gatilho, "%u", c[2].gatilho);
    OK(total() == n, "%u pulsos", total() - n); OK(P()->estado == ST_ARMADO, "%d", P()->estado); LIMPO();
    /* a mensagem: 5 por segundo, 47 bytes, com o mesmo que a placa sabe; e o resultado chega depois do fim */
    anda(300); OK(V[cx].n == 47 && !V[cx].ruins && V[cx].maior_espaco < (LEITURA_MS + LOGO_MS) * 1000u && V[cx].quantas > 150, "%u bytes, %u ruins, espaço %u, %u mensagens", V[cx].n, V[cx].ruins, V[cx].maior_espaco, V[cx].quantas);
    OK(V[cx].d[0] == LE_PARADO && V[cx].d[1] == FIM_APRENDEU && V[cx].d[2] == 1 && v16(11 + 6) == c[0].repouso && v16(11 + 8) == c[0].esforco && v16(11 + 10) == c[0].gatilho && V[cx].d[11 + 5] == Q_BOM && V[cx].d[23 + 5] == Q_BOM && V[cx].d[35 + 5] == Q_FRACO, "mensagem");
    OK(V[cx].d[11 + 4] > 144 && V[cx].d[11 + 4] < 149, "tensão parada %u", V[cx].d[11 + 4]); anda(5000); OK(C.estado[4] >> 5 == 1, "ESTADO: %u", C.estado[4]);
    /* o prazo de armado sem uso recomeça depois do aprendizado, e não durante */
    anda(54000); OK(P()->estado == ST_ARMADO, "motivo %d", P()->motivo); anda(1500); OK(P()->motivo == M_ARMADO_SEM_USO, "%d", P()->motivo);
    /* parar, soltar o eletrodo do canal, cair: fecha na hora e nada volta. Caindo, a sessão também acaba e leva tudo */
    for (int caso = 0; caso < 5; caso++) {
        armado(&p); G.obedece_uv[0] = 12; OK(ensina(1) == R_COMECOU, "%d", C.resp); anda(9000); OK(sim_leitor_aberto(), "caso %d", caso);
        if (caso == 0) (void)PED(T_PARAR); else if (caso == 1) { M.parada_apertada = true; anda(5); M.parada_apertada = false; } else if (caso == 2) M.apaga_saude = 1; else if (caso == 3) C.vivo = false; else OK(ensina(0) == R_FEITO, "%d", C.resp);
        anda(caso == 3 ? 1600 : 5); QUIETO(); OK(L()->fim == (caso == 3 ? FIM_NENHUM : FIM_CANCELADO) && L()->c[0].qualidade == Q_NADA, "caso %d: fim %d", caso, L()->fim); OK(P()->estado == (caso == 4 ? ST_ARMADO : caso == 2 ? ST_FALHA : ST_ESPERA), "caso %d: estado %d", caso, P()->estado); if (caso < 4) morto("aprendizado"); LIMPO();
    }
    /* onde não vale */
    OK(PED(T_PARAR) == R_FEITO && ensina(1) == R_ESTADO, "%d", C.resp); p = padrao(); armado(&p); OK(ensina(1) == R_ESTADO, "sem ser por toque: %d", C.resp);
    p = por_toque(); armado(&p); OK(ensina(4) == R_CANAL && ensina(8) == R_CANAL, "%d", C.resp); uint8_t dois[2] = { 1, 1 }; OK(pede(T_ENSINAR, dois, 2) == R_FORMATO && PED(T_ENSINAR) == R_FORMATO, "%d", C.resp); OK(PED(T_INICIAR) == R_FEITO && ensina(1) == R_ESTADO, "%d", C.resp); LIMPO();
}

/* Comece a leitura em que instante começar, LEITURA e ESTADO nunca saem perto uma da outra: assinar as duas na mesma volta atrasaria uma parada. */
static void t_longe(void)
{
    programa_t p = por_toque(); armado(&p);
    for (unsigned i = 0; i < 50; i++) {              /* uma a cada 200 ms e a outra a cada 250: cinco seguidas passam por todas as distâncias iguais a i, de 50 em 50 */
        while ((M.us - V[cx].estado_us) / 1000u % 50u != i) anda(1);
        OK(ensina(1) == R_COMECOU, "%d", C.resp); anda(1000); OK(ensina(0) == R_FEITO, "%d", C.resp);
    }
    OK(V[cx].antes == LONGE_MS * 1000u && V[cx].depois == LONGE_MS * 1000u, "%u us até o ESTADO seguinte e %u desde o anterior", V[cx].antes, V[cx].depois); LIMPO();
}

/* Aprende os três canais com níveis exatos, em décimos de uV: o repouso, e a força de cada vez, do segundo 1 em diante, por "dura" ms. "cedo": 30 uV no começo do primeiro descanso. */
static unsigned cauda[3][3];                        /* a força que fica depois de "dura", até o segundo 4,5 */
static void aprende(const unsigned rep[3], const unsigned esf[3][3], uint32_t dura, uint32_t cedo)
{
    G.exato = true; for (int c = 0; c < 3; c++) { G.repouso_uv[c] = rep[c] / 10.; G.obedece_uv[c] = 0; }
    OK(ensina(7) == R_COMECOU, "%d", C.resp); le_fase_t f = LE_PREPARA; uint32_t t = 0;
    while (musculo_ocupado()) {
        if (L()->fase != f) { f = L()->fase; t = 0; }
        for (int c = 0; c < 3; c++) G.forca_uv[c] = (f == LE_ESFORCO && t >= 1000 && t < 4500 ? (t < 1000 + dura ? esf : (const unsigned (*)[3])cauda)[c][L()->vez - 1] : f == LE_DESCANSO && !L()->vez && t < cedo ? 300u : 0u) / 10.;
        anda(1); t++;
    }
    QUIETO();
}
static void aprendeu(const char *q, int c, int qualidade, unsigned repouso, unsigned esforco)
{
    const le_canal_t *k = &L()->c[c]; unsigned folga = 1 + esforco / 50;
    OK(k->qualidade == qualidade && k->repouso + 2u >= repouso && k->repouso <= repouso + 2u && k->esforco + folga >= esforco && k->esforco <= esforco + folga && (k->gatilho != 0) == (qualidade == Q_BOM), "%s, canal %d: qualidade %u, repouso %u, esforço %u, ponto %u", q, c + 1, k->qualidade, k->repouso, k->esforco, k->gatilho);
}
static void t_ensina_regras(void)                   /* o que conta como repouso, como esforço e como bastante, nos limites */
{
    programa_t p = por_toque(); p.canal[2] = p.canal[1]; armado(&p); static const unsigned R10[3] = { 10, 10, 10 };
    aprende(R10, (const unsigned[3][3]){ { 60, 100, 200 }, { 100, 200, 60 }, { 200, 60, 100 } }, 3500, 0); for (int c = 0; c < 3; c++) aprendeu("vale o do meio", c, Q_BOM, 10, 100);
    aprende(R10, (const unsigned[3][3]){ { 0, 100, 100 }, { 100, 0, 100 }, { 0, 100, 0 } }, 3500, 0); aprendeu("falhou um", 0, Q_BOM, 10, 100); aprendeu("falhou um", 1, Q_BOM, 10, 100); aprendeu("falharam dois", 2, Q_FRACO, 10, 10);
    aprende((const unsigned[3]){ 100, 100, 4 }, (const unsigned[3][3]){ { 145, 145, 145 }, { 155, 155, 155 }, { 14, 14, 14 } }, 3500, 0); aprendeu("1,45 vez", 0, Q_FRACO, 100, 145); aprendeu("1,55 vez", 1, Q_BOM, 100, 155); aprendeu("ponto abaixo de 1 uV", 2, Q_FRACO, 4, 14);
    /* força no começo do primeiro descanso não vira repouso; depois de 2,5 s, vira */
    aprende(R10, (const unsigned[3][3]){ { 100, 100, 100 }, { 100, 100, 100 }, { 100, 100, 100 } }, 3500, 2100); aprendeu("força no começo", 0, Q_BOM, 10, 100);
    aprende(R10, (const unsigned[3][3]){ { 100, 100, 100 }, { 500, 500, 500 }, { 100, 100, 100 } }, 3500, 2900); aprendeu("força até 2,9 s", 0, Q_FRACO, 300, 100); aprendeu("força até 2,9 s", 1, Q_BOM, 300, 500);
    /* um instante não é esforço; meio segundo é */
    aprende(R10, (const unsigned[3][3]){ { 100, 100, 100 }, { 50, 50, 50 }, { 30, 30, 30 } }, 100, 0); for (int c = 0; c < 3; c++) OK(L()->c[c].qualidade == Q_FRACO && !L()->c[c].gatilho, "0,1 s, canal %d: esforço %u", c + 1, L()->c[c].esforco);
    aprende(R10, (const unsigned[3][3]){ { 100, 100, 100 }, { 100, 100, 100 }, { 100, 100, 100 } }, 500, 0); for (int c = 0; c < 3; c++) OK(L()->c[c].qualidade == Q_BOM && L()->c[c].esforco > 80, "0,5 s, canal %d: esforço %u", c + 1, L()->c[c].esforco);
    /* um tranco é forte, mas curto: a força tem de durar em duas das três vezes, sem cair abaixo de 1,2 vez o repouso */
    static const unsigned R100[3] = { 100, 100, 100 }, F400[3][3] = { { 400, 400, 400 }, { 400, 400, 400 }, { 400, 400, 400 } };
    memcpy(cauda, (const unsigned[3][3]){ { 0, 400, 400 }, { 0, 400, 0 }, { 0, 0, 400 } }, sizeof cauda); aprende(R100, F400, 375, 0);
    for (int c = 0; c < 3; c++) OK(L()->c[c].qualidade == (c ? Q_FRACO : Q_BOM) && L()->c[c].esforco > 200, "canal %d, %d trancos: qualidade %u, esforço %u", c + 1, c ? 2 : 1, L()->c[c].qualidade, L()->c[c].esforco);
    memcpy(cauda, (const unsigned[3][3]){ { 115, 115, 115 }, { 125, 125, 125 }, { 115, 125, 125 } }, sizeof cauda); aprende(R100, F400, 250, 0); memset(cauda, 0, sizeof cauda);
    for (int c = 0; c < 3; c++) OK(L()->c[c].qualidade == (c ? Q_BOM : Q_FRACO), "canal %d, fica em %s vez: qualidade %u", c + 1, c ? "1,25" : "1,15", L()->c[c].qualidade);
    /* vale o quinto maior nível: no meio da força, um pico de 0,12 s enche quatro e não conta; um de 0,2 s enche cinco */
    for (int k = 0; k < 2; k++) {
        for (int c = 0; c < 3; c++) for (int j = 0; j < 3; j++) cauda[c][j] = 100;
        aprende(R10, F400, k ? 200 : 120, 0); memset(cauda, 0, sizeof cauda);
        for (int c = 0; c < 3; c++) if (k) OK(L()->c[c].esforco > 150, "pico de 0,2 s, canal %d: esforço %u", c + 1, L()->c[c].esforco); else aprendeu("pico de 0,12 s", c, Q_BOM, 10, 100);
    }
    /* começar de novo apaga o de antes, e cancelar não o traz de volta */
    OK(ensina(1) == R_COMECOU, "%d", C.resp); for (int c = 0; c < 3; c++) { const le_canal_t *k = &L()->c[c]; OK(k->qualidade == Q_NADA && !k->repouso && !k->esforco && !k->gatilho, "canal %d: sobrou %u %u %u %u", c + 1, k->qualidade, k->repouso, k->esforco, k->gatilho); }
    OK(ensina(0) == R_FEITO && L()->c[1].qualidade == Q_NADA, "%d", C.resp); LIMPO();
}

/* O que a placa aprendeu some com a sessão: a próxima pode ser de outra pessoa. E ela não recebe LEITURA nenhuma sem pedir. */
static void t_ensina_esquece(void)
{
    programa_t p = por_toque(); static const le_painel_t NADA;
    for (int caso = 0; caso < 3; caso++) {
        armado(&p); G.obedece_uv[0] = 12; OK(ensina(1) == R_COMECOU, "%d", C.resp); (void)ate_fechar(40000); anda(50); OK(L()->c[0].qualidade == Q_BOM && L()->numero == 1 && v16(11 + 10), "caso %d: qualidade %u, número %u", caso, L()->c[0].qualidade, L()->numero);
        if (caso == 1) { OK(escuta(0, 0, 50, 20) == R_COMECOU, "%d", C.resp); anda(900); }
        if (caso == 2) { OK(PED(T_PARAR) == R_FEITO, "%d", C.resp); OK(protocolo_sessao() && L()->c[0].qualidade == Q_BOM, "parar não fecha a sessão"); }      /* e outra abre por cima dela, sem que ela feche antes */
        else { C.vivo = false; anda(1600); OK(!protocolo_sessao() && !memcmp(L(), &NADA, sizeof NADA), "caso %d: sobrou qualidade %u, repouso %u, esforço %u, ponto %u, fim %d, número %u", caso, L()->c[0].qualidade, L()->c[0].repouso, L()->c[0].esforco, L()->c[0].gatilho, L()->fim, L()->numero); }
        separa_liga(); C.aberta = false; ola(); anda(20); OK(C.aberta && !memcmp(L(), &NADA, sizeof NADA), "caso %d: a sessão nova começa com qualidade %u, fim %d, número %u", caso, L()->c[0].qualidade, L()->fim, L()->numero); QUIETO();
        anda(4000); OK(!V[cx].quantas, "caso %d: %u LEITURAs sem pedir", caso, V[cx].quantas);
        OK(programa(&p) == R_FEITO && arma() == R_COMECOU, "%d", C.resp); anda(1000); OK(escuta(0, 1, 50, 3) == R_COMECOU, "%d", C.resp); anda(5); bool zero = V[cx].quantas && !V[cx].d[1] && !V[cx].d[2]; for (int c = 0; c < 3; c++) for (int k = 5; k < 12; k++) zero = zero && !V[cx].d[11 + 12 * c + k];
        OK(zero, "caso %d: a primeira LEITURA traz o de antes: fim %u, número %u, qualidade %u", caso, V[cx].d[1], V[cx].d[2], V[cx].d[16]); (void)ate_fechar(12000); anda(5); OK(V[cx].d[2] == 1 && !V[cx].ruins, "número %u", V[cx].d[2]); LIMPO();
    }
}

static void t_ensina_devagar(void)                  /* o músculo demora a soltar: o descanso espera, e a demora não vira repouso */
{
    programa_t p = por_toque();
    static const struct { double demora; uint32_t dura, folga; bool solta; } K[] = { { 500, 5000, 5, true }, { 2000, 5000, 5, true }, { 4000, 6900, 250, true }, { 6000, 8900, 250, true }, { 20000, 12000, 50, false } };
    for (unsigned i = 0; i < sizeof K / sizeof *K; i++) {
        armado(&p); G.obedece_uv[0] = G.obedece_uv[1] = 15; G.demora_ms = K[i].demora; bool preso = !K[i].solta; if (preso) G.demora_ms = 500;
        OK(ensina(3) == R_COMECOU, "%d", C.resp); uint32_t t = 0, desde = 0, vistos = 0; le_fase_t f = LE_PREPARA;
        while (musculo_ocupado() && t < 60000) {
            anda(1); t++;
            if (preso && L()->fase == LE_ESFORCO) { G.obedece_uv[0] = G.obedece_uv[1] = 0; G.forca_uv[0] = 0; G.forca_uv[1] = 15; }      /* o canal 2 faz força uma vez e não solta mais */
            if (L()->fase != f) { if (f == LE_DESCANSO && L()->vez > 1) { uint32_t d = t - desde; vistos++; uint32_t certo = preso && vistos == 2 ? 5000 : K[i].dura; OK(d + K[i].folga >= certo && d <= certo + K[i].folga, "demora %g ms: descanso %u de %u ms", K[i].demora, vistos, d); }      /* quem não solta não espera de novo: aquele já é o repouso dele */ f = L()->fase; desde = t; }
        }
        const le_canal_t *c = L()->c; OK(vistos == 2, "%u", vistos); QUIETO();
        if (!preso && K[i].demora < 4000) OK(c[0].qualidade == Q_BOM && c[1].qualidade == Q_BOM && c[0].repouso < 40 && c[1].repouso < 40, "demora %g ms: qualidades %u e %u, repousos %u e %u", K[i].demora, c[0].qualidade, c[1].qualidade, c[0].repouso, c[1].repouso);
        if (preso) OK(c[1].qualidade == Q_FRACO && !c[1].gatilho && c[1].repouso > 100, "preso: qualidade %u, repouso %u", c[1].qualidade, c[1].repouso);
        LIMPO();
    }
}

static void t_ensina_ruim(void)                     /* sem sinal bom, não inventa ponto nenhum */
{
    programa_t p = por_toque();
    static const struct { const char *nome; double repouso, forca, rede; uint32_t ohms; bool morto; int q; uint32_t ms; } K[] = {
        { "fraco demais", 4, 3, 60, 500, false, Q_FRACO, 0 }, { "não fez força", 1, 0, 60, 500, false, Q_FRACO, 31400 }, { "fio solto", 1, 12, 60, 0, false, Q_REDE, 5000 }, { "muita rede", 1, 12, 260, 500, false, Q_REDE, 5100 },
        { "leitor mudo", 1, 12, 60, 500, true, Q_MUDO, 4900 }, { "sinal grande demais", 1, 1200, 60, 500, false, Q_ESCALA, 11900 }, { "bom com muita rede", 1, 12, 170, 500, false, Q_BOM, 31400 } };
    for (unsigned i = 0; i < sizeof K / sizeof *K; i++) {
        armado(&p); G.repouso_uv[0] = K[i].repouso; G.obedece_uv[0] = K[i].forca; G.rede_uv[0] = K[i].rede; M.ohms[0] = K[i].ohms; G.morto[0] = K[i].morto;
        OK(ensina(1) == R_COMECOU, "%d", C.resp); uint32_t t = ate_fechar(50000); const le_canal_t *c = L()->c;
        OK(!K[i].ms || (t + 700 > K[i].ms && t < K[i].ms + 700), "%s: levou %u ms", K[i].nome, t);      /* sem conserto, avisa logo, em vez de seguir até o fim */
        OK(c[0].qualidade == K[i].q && (c[0].gatilho != 0) == (K[i].q == Q_BOM) && L()->fim == (K[i].q == Q_BOM ? FIM_APRENDEU : FIM_NAO_APRENDEU), "%s: qualidade %u, repouso %u, esforço %u, gatilho %u", K[i].nome, c[0].qualidade, c[0].repouso, c[0].esforco, c[0].gatilho); QUIETO(); LIMPO();
    }
    /* um canal com o fio solto não prende os outros, nem estica os descansos */
    armado(&p); G.obedece_uv[0] = G.obedece_uv[1] = 12; M.ohms[1] = 0; OK(ensina(3) == R_COMECOU, "%d", C.resp); uint32_t t = ate_fechar(50000); OK(t > 31000 && t < 33000 && L()->c[0].qualidade == Q_BOM && L()->c[1].qualidade == Q_REDE && !L()->c[1].gatilho && L()->fim == FIM_APRENDEU, "%u ms, qualidades %u e %u", t, L()->c[0].qualidade, L()->c[1].qualidade); LIMPO();
    /* o opto muda muito de peça para peça: o ponto em microvolts tem de sair o mesmo */
    for (double luz = .25; luz < 2.2; luz *= 1.7) { armado(&p); G.luz_v[0] = luz; G.obedece_uv[0] = 20; OK(ensina(1) == R_COMECOU, "%d", C.resp); (void)ate_fechar(40000); OK(L()->c[0].qualidade == Q_BOM && L()->c[0].esforco > 170 && L()->c[0].esforco < 250, "luz %.2f V: esforço %u, qualidade %u", luz, L()->c[0].esforco, L()->c[0].qualidade); }
}

static void t_escuta(void)
{
    programa_t p = por_toque(); espera_toque(&p); separa_liga(); sobe_no_toque(0, 10); anda(600); uint32_t n = total(), antes = saida_canal(0).alvo_ua;
    /* um toque abre a janela; um esforço, uma contração, com a corrente de antes; quem segura a força não ganha outra */
    OK(escuta(1, 0, 50, 10) == R_COMECOU, "%d", C.resp); OK(L()->fase == LE_PREPARA && sim_leitor_aberto(), "%d", L()->fase); ate_escutar(); anda(1500); OK(!ligado() && total() == n && C.estado[4] >> 5 == 3, "contraiu sem esforço; ESTADO %u", C.estado[4]);
    G.forca_uv[0] = 12; uint32_t t = 0; while (musculo_ocupado() && t < 3000) { anda(1); t++; } OK(t > 100 && t < 900, "atraso de %u ms", t); OK(L()->fim == FIM_CONTRAIU, "%d", L()->fim); QUIETO(); anda(2); OK(saida_canal(0).no_tempo && !saida_canal(1).no_tempo, "não contraiu");
    OK(L()->levou_ds >= 15 && L()->levou_ds <= 25 && L()->pico >= 50, "levou %u, pico %u", L()->levou_ds, L()->pico); forte_zera(0); anda(3000); OK(F[0].ma_x10 >= 98 && F[0].ma_x10 <= 101 && saida_canal(0).alvo_ua == antes, "%u décimos de mA", F[0].ma_x10);
    n = M.pulsos[0]; descansa(); n = M.pulsos[0] - n; uint32_t m = total(); anda(30000); OK(total() == m && !ligado() && L()->numero == 1, "contraiu de novo sem toque"); OK(n < 120, "%u", n);
    /* sinal forte de antes: primeiro relaxa, depois vale */
    OK(escuta(1, 0, 50, 10) == R_COMECOU, "%d", C.resp); t = ate_fechar(12000); OK(L()->fim == FIM_NAO_RELAXOU && t > 8200 && t < 8300 && total() == m, "fim %d em %u ms", L()->fim, t);
    OK(escuta(1, 0, 50, 10) == R_COMECOU, "%d", C.resp); anda(4000); OK(L()->fase == LE_RELAXA, "%d", L()->fase); G.forca_uv[0] = 0; ate_escutar(); anda(500); G.forca_uv[0] = 12; (void)ate_fechar(3000); OK(L()->fim == FIM_CONTRAIU, "%d", L()->fim); G.forca_uv[0] = 0; anda(20); OK(ligado(), "não contraiu"); descansa();
    /* sem esforço: fecha no prazo, sem pulso */
    m = total(); static const uint8_t S[] = { 3, 5, 10, 20 }; for (unsigned i = 0; i < 4; i++) { OK(escuta(1, 0, 50, S[i]) == R_COMECOU, "%d", C.resp); ate_escutar(); t = ate_fechar(30000); OK(L()->fim == FIM_TEMPO && t + 20 > S[i] * 1000u && t < S[i] * 1000u + 20, "janela de %u s: fim %d em %u ms", S[i], L()->fim, t); OK(L()->pico && L()->pico < 50 && !L()->levou_ds, "pico %u", L()->pico); } OK(total() == m, "pulso sem esforço");
    /* o esforço num canal pode soltar outro, ou os dois */
    sobe_no_toque(1, 6); descansa(); anda(600); OK(escuta(2, 0, 50, 10) == R_COMECOU, "%d", C.resp); ate_escutar(); G.forca_uv[0] = 12; (void)ate_fechar(3000); G.forca_uv[0] = 0; anda(20); OK(!saida_canal(0).no_tempo && saida_canal(1).no_tempo, "canal errado"); descansa();
    OK(escuta(3, 1, 50, 10) == R_COMECOU, "%d", C.resp); ate_escutar(); G.forca_uv[0] = 40; anda(2000); OK(musculo_ocupado(), "disparou pelo canal que não escuta"); G.forca_uv[0] = 0; G.forca_uv[1] = 12; (void)ate_fechar(3000); G.forca_uv[1] = 0; anda(20); OK(saida_canal(0).no_tempo && saida_canal(1).no_tempo, "os dois"); descansa(); LIMPO();
    OK(!C.erros && !V[cx].ruins, "%u %u quadros ruins", C.erros, V[cx].ruins);
}

/* Uma janela de 3 s com ponto de 10 uV e níveis exatos, em décimos de uV: "antes" nos primeiros 2 s, depois o repouso, e a força por "dura" ms desde que a placa escuta. */
static int janela(unsigned antes, unsigned repouso, unsigned forca, uint32_t dura)
{
    descansa(); G.exato = true; G.repouso_uv[0] = repouso / 10.; G.forca_uv[0] = antes / 10.; OK(escuta(1, 0, 100, 3) == R_COMECOU, "%d", C.resp); if (antes) anda(2000);
    G.forca_uv[0] = 0; while (musculo_ocupado() && L()->fase != LE_ESCUTA) anda(1);
    G.forca_uv[0] = forca / 10.; for (uint32_t t = 0; musculo_ocupado(); t++) { if (t == dura) G.forca_uv[0] = 0; anda(1); }
    G.forca_uv[0] = 0; anda(2); OK(ligado() == (L()->fim == FIM_CONTRAIU), "fim %d", L()->fim); return L()->fim;
}
static void t_escuta_regras(void)                   /* o que faz e o que não faz uma contração, dos dois lados de cada limite */
{
    programa_t p = por_toque(); espera_toque(&p); separa_liga();
    static const struct { const char *nome; unsigned antes, repouso, forca; uint32_t dura; int fim; } K[] = {
        { "2% acima do ponto", 0, 10, 102, 9000, FIM_CONTRAIU }, { "2% abaixo do ponto", 0, 10, 98, 9000, FIM_TEMPO },
        { "um nível só acima do ponto", 0, 10, 109, 300, FIM_TEMPO }, { "alguns níveis seguidos", 0, 10, 109, 400, FIM_CONTRAIU },
        { "acima do ponto, mas só 1,37 vez o repouso de agora", 0, 75, 103, 9000, FIM_TEMPO }, { "1,44 vez o repouso de agora", 0, 75, 108, 9000, FIM_CONTRAIU },
        { "repouso de 78% do ponto ainda é solto", 0, 78, 115, 9000, FIM_CONTRAIU }, { "repouso de 82% do ponto não é", 0, 82, 300, 9000, FIM_NAO_RELAXOU },
        { "a força de antes de soltar não conta como repouso", 130, 10, 102, 9000, FIM_CONTRAIU } };
    for (unsigned i = 0; i < sizeof K / sizeof *K; i++) { int fim = janela(K[i].antes, K[i].repouso, K[i].forca, K[i].dura); OK(fim == K[i].fim && (i != 2 || L()->pico >= 100), "%s: fim %d, maior nível %u", K[i].nome, fim, L()->pico); }
    /* relaxar são seis níveis baixos seguidos: solto desde o começo, 0,3 s até o primeiro e mais 0,25; quem solta no meio espera uns 0,5 s; um tranco recomeça a conta */
    descansa(); G.repouso_uv[0] = 1; uint32_t t; OK(escuta(1, 0, 100, 3) == R_COMECOU, "%d", C.resp); while (L()->fase == LE_PREPARA) anda(1); for (t = 0; L()->fase == LE_RELAXA; t++) anda(1); OK(t >= 575 && t <= 590, "relaxou em %u ms", t); (void)toca(0);
    G.forca_uv[0] = 20; OK(escuta(1, 0, 100, 3) == R_COMECOU, "%d", C.resp); anda(3000); G.forca_uv[0] = 0; for (t = 0; L()->fase == LE_RELAXA; t++) anda(1); OK(t >= 420 && t <= 560, "passou a escutar %u ms depois de soltar", t); (void)toca(0);
    OK(escuta(1, 0, 100, 3) == R_COMECOU, "%d", C.resp); while (L()->fase == LE_PREPARA) anda(1); anda(400); G.forca_uv[0] = 50; anda(150); G.forca_uv[0] = 0; for (t = 550; L()->fase == LE_RELAXA; t++) anda(1); OK(t >= 950 && t <= 1150, "um tranco no meio: relaxou em %u ms", t); (void)toca(0);
    /* a sobra do choque: nenhuma leitura antes de 0,5 s sem pulsos. Sem choque recente, só o tempo de o leitor acordar */
    G.exato = false; sobe_no_toque(0, 15); OK(toca(1) == R_FEITO, "%d", C.resp); anda(500); uint32_t n = M.pulsos[0], ult = M.us; while (saida_canal(0).no_tempo) { anda(1); if (M.pulsos[0] != n) { n = M.pulsos[0]; ult = M.us; } }
    for (int k = 0; k < 2; k++) { if (k) { (void)toca(0); anda(700); ult = M.us; } OK(escuta(2, 1, 50, 5) == R_COMECOU, "%d", C.resp); while (L()->fase == LE_PREPARA) anda(1); t = (M.us - ult) / 1000; OK(k ? t >= 245 && t <= 255 : t >= 500 && t <= 505, "a leitura começou %u ms depois do %s", t, k ? "pedido" : "último pulso"); }
    (void)toca(0); LIMPO();
}

static void t_mensagem(void)                        /* a LEITURA, do começo ao fim de um aprendizado, de uma prova, de uma janela sem relaxar e de outra sem esforço */
{
    programa_t p = por_toque(); armado(&p); G.obedece_uv[0] = 12; OK(ensina(1) == R_COMECOU, "%d", C.resp); acompanha(0); OK(escuta(0, 0, 50, 3) == R_COMECOU, "%d", C.resp); acompanha(3); OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp);
    G.forca_uv[0] = 12; OK(escuta(1, 0, 50, 3) == R_COMECOU, "%d", C.resp); acompanha(3); OK(L()->fim == FIM_NAO_RELAXOU, "%d", L()->fim); G.forca_uv[0] = 0; OK(escuta(1, 0, 50, 20) == R_COMECOU, "%d", C.resp); acompanha(20); OK(L()->fim == FIM_TEMPO && !V[cx].ruins, "%d", L()->fim); LIMPO();
}

/* Com a LEITURA correndo, a idade de uma ordem continua contada pelo ESTADO. Citar um de 1,48 s atrás vale, e um de 1,52 s não. Citar a LEITURA que veio depois dele não dá mais tempo. */
static void t_idade(void)
{
    programa_t p = por_toque(); espera_toque(&p); separa_liga(); uint8_t q[80];
    for (int k = 0; k < 4; k++) {
        uint32_t ms = k & 1 ? 1520 : 1480; OK(escuta(1, 0, 50, 20) == R_COMECOU, "%d", C.resp); ate_escutar(); anda(2000);
        do { estado_novo(); for (uint32_t i = 0; i < 240 && V[cx].conta < C.do_ap; i++) anda(1); } while (V[cx].conta < C.do_ap);      /* um ESTADO com uma LEITURA logo depois */
        uint32_t cita_ = k < 2 ? C.do_ap : V[cx].conta, desde = V[cx].estado_us; while (M.us - desde < ms * 1000u) anda(1);
        manda_quadro(q, toque_monta(q, ++C.conta, cita_, 0)); anda(3); OK(C.resp == (k & 1 ? R_VELHA : R_FEITO) && musculo_ocupado() == (k & 1), "citou %s de %u ms atrás: resposta %d", k < 2 ? "o ESTADO" : "a LEITURA depois do ESTADO", ms, C.resp);
        (void)toca(0);
    }
    LIMPO();
}

/* ESCUTAR e DISPARAR 0 chegam juntos, depois de um engasgo do rádio. Mesmo que a janela abra e feche na mesma volta do laço, o fim chega e se repete. */
static void t_escuta_junto(void)
{
    programa_t p = por_toque(); espera_toque(&p); separa_liga(); unsigned mesma = 0;
    for (int k = 0; k < 24; k++) {
        for (int h = 0; h < k % 5; h++) meia();
        uint32_t n = V[cx].quantas, r = C.respostas; uint8_t numero = L()->numero, d[5] = { 1, 0, 50, 0, 5 }, z = 0; bool viu = false; manda(T_ESCUTAR, d, 5); manda(T_DISPARAR, &z, 1);
        for (int i = 0; i < 60; i++) { meia(); viu = viu || (V[cx].quantas != n && V[cx].d[0]); }
        mesma += !viu; OK(C.respostas == r + 2 && L()->numero == (uint8_t)(numero + 1) && L()->fim == FIM_CANCELADO, "volta %d: %u respostas, número %u", k, C.respostas - r, L()->numero); QUIETO();
        OK(V[cx].quantas != n && V[cx].d[0] == LE_PARADO && V[cx].d[1] == FIM_CANCELADO && V[cx].d[2] == L()->numero, "volta %d: o fim não chegou", k); n = V[cx].quantas; anda(3100); n = V[cx].quantas - n; OK(n >= 13 && n <= 15, "volta %d: %u repetições", k, n);
    }
    OK(mesma >= 4, "só %u vezes na mesma volta do laço", mesma); LIMPO();
}

static void t_escuta_fecha(void)                    /* tudo o que fecha a janela fecha sem pulso */
{
    programa_t p = por_toque(); static const int FIM[] = { FIM_CANCELADO, FIM_REDE, FIM_REDE, FIM_MUDO, FIM_ESCALA, FIM_CANCELADO, FIM_CANCELADO, FIM_CANCELADO, FIM_NENHUM, FIM_CANCELADO };      /* no caso 8 a sessão caiu, e leva até o fim */
    for (int caso = 0; caso < 10; caso++) for (int quando = 0; quando < 3; quando++) {        /* preparando, relaxando e escutando */
        espera_toque(&p); separa_liga(); OK(escuta(1, 0, 50, 20) == R_COMECOU, "%d", C.resp); if (quando == 0) anda(100); else if (quando == 1) { G.forca_uv[0] = 12; anda(1500); OK(L()->fase == LE_RELAXA, "%d", L()->fase); } else { ate_escutar(); anda(700); }
        uint32_t t = 0;
        switch (caso) {
        case 0: OK(toca(0) == R_FEITO, "%d", C.resp); break;
        case 1: M.ohms[0] = 0; break;
        case 2: G.rede_uv[0] = 260; break;
        case 3: G.morto[0] = true; break;
        case 4: G.forca_uv[0] = 1200; break;
        case 5: (void)PED(T_PARAR); break;
        case 6: M.parada_apertada = true; anda(5); M.parada_apertada = false; break;
        case 7: M.apaga_saude = 2; break;
        case 8: C.vivo = false; break;
        case 9: saida_termina(); break;
        }
        while (musculo_ocupado() && t < 3000) { anda(1); t++; }
        OK(L()->fim == (le_fim_t)FIM[caso], "caso %d quando %d: fim %d em %u ms", caso, quando, L()->fim, t); OK(t < (caso == 8 ? 1600u : caso >= 5 || !caso ? 5u : quando ? 1100u : 1900u), "caso %d quando %d: demorou %u ms", caso, quando, t);
        G.forca_uv[0] = 30; uint32_t m = total(); anda(3000); OK(total() == m && !ligado(), "caso %d quando %d: pulso depois de fechar", caso, quando); QUIETO(); LIMPO();
    }
}

static void t_escuta_recusa(void)
{
    programa_t p = por_toque(); espera_toque(&p); separa_liga();
    OK(escuta(4, 0, 50, 5) == R_CANAL && escuta(8, 0, 50, 5) == R_CANAL && escuta(1, 2, 50, 5) == R_CANAL && escuta(1, 3, 50, 5) == R_CANAL && escuta(5, 0, 50, 5) == R_CANAL, "%d", C.resp);
    OK(escuta(1, 0, 9, 5) == R_FAIXA && escuta(1, 0, 20001, 5) == R_FAIXA && escuta(1, 0, 50, 2) == R_FAIXA && escuta(1, 0, 50, 21) == R_FAIXA, "%d", C.resp); uint8_t d[6] = { 1, 0, 50, 0, 5, 0 }; OK(pede(T_ESCUTAR, d, 6) == R_FORMATO && pede(T_ESCUTAR, d, 4) == R_FORMATO, "%d", C.resp); QUIETO();
    /* contraindo, descansando, e com outro canal contraindo */
    OK(toca(1) == R_FEITO && escuta(1, 0, 50, 5) == R_DESCANSO && escuta(2, 1, 50, 5) == R_DESCANSO, "%d", C.resp); while (saida_canal(0).no_tempo) anda(1); OK(escuta(1, 0, 50, 5) == R_DESCANSO, "%d", C.resp); OK(escuta(2, 1, 50, 5) == R_COMECOU, "o canal 2 estava livre: %d", C.resp);
    /* com a janela aberta: nem outro toque, nem outra janela, nem subir */
    OK(toca(2) == R_ESTADO && toca(1) == R_ESTADO && escuta(2, 1, 50, 5) == R_ESTADO && ensina(1) == R_ESTADO && corrente(0, 100) == R_SEM_CONTRACAO, "%d", C.resp); OK(musculo_ocupado() && !ligado(), "a ordem recusada mexeu na janela"); OK(PED(T_PARAR) == R_FEITO && escuta(1, 0, 50, 5) == R_ESTADO, "%d", C.resp);
    p = padrao(); espera_toque(&p); OK(escuta(1, 0, 50, 5) == R_ESTADO, "sem ser por toque: %d", C.resp); p = por_toque(); armado(&p); OK(escuta(1, 0, 50, 5) == R_ESTADO, "armado: %d", C.resp); M.apaga_saude = 1; anda(5); OK(escuta(1, 0, 50, 5) == R_TRAVADO && ensina(1) == R_TRAVADO, "%d", C.resp); LIMPO();
}

/* Canal que começa 6 s depois do toque: até a contração dele acabar não abre janela nenhuma, nem a prova sem choque. Com o leitor aberto ela correria sem pulso, e voltaria em força inteira. */
static uint32_t ate_abrir(uint8_t contrai, uint8_t canal)      /* pede sem parar; devolve em quantos ms a placa aceitou */
{
    uint32_t t0 = M.us; while (escuta(contrai, canal, 50, 3) == R_DESCANSO && M.us - t0 < 60000000u) { }
    OK(C.resp == R_COMECOU, "%d", C.resp); uint32_t t = (M.us - t0) / 1000; OK(toca(0) == R_FEITO, "%d", C.resp); return t;
}
static void t_escuta_espera(void)
{
    for (int longo = 0; longo < 2; longo++) {        /* com 300 s de ciclo, os segundos que faltam passam de 255 e já não dizem onde o canal está */
        programa_t p = por_toque(); p.sessao_s = 3600; p.ciclo_ds = longo ? 3000 : 200; p.canal[1].inicio_ds = 60; espera_toque(&p); separa_liga(); uint32_t t;
        OK(toca(2) == R_FEITO, "%d", C.resp); t = ate_abrir(1, 0); OK(t > 9980 && t < 10010, "ciclo de %u ds: abriu %u ms depois do toque no canal 2", p.ciclo_ds, t);
        descansa(); OK(toca(3) == R_FEITO, "%d", C.resp); t = ate_abrir(0, 1); OK(t > 9980 && t < 10010, "prova sem choque: abriu em %u ms", t);
        descansa(); OK(escuta(2, 0, 50, 10) == R_COMECOU, "%d", C.resp); ate_escutar(); G.forca_uv[0] = 12; (void)ate_fechar(3000); G.forca_uv[0] = 0; OK(L()->fim == FIM_CONTRAIU, "%d", L()->fim); t = ate_abrir(1, 0); OK(t > 9980 && t < 10010, "pedida pelo esforço: abriu em %u ms", t);
        /* solto antes da vez dele, o canal 2 não contrai mais: só falta o canal 1 descer. Parar também esquece o que faltava */
        descansa(); OK(toca(3) == R_FEITO, "%d", C.resp); anda(2000); OK(toca(0) == R_FEITO, "%d", C.resp); t = ate_abrir(0, 1); OK(t > 980 && t < 1010, "depois de soltar: abriu em %u ms", t);
        descansa(); OK(toca(2) == R_FEITO && PED(T_PARAR) == R_FEITO && arma() == R_COMECOU, "%d", C.resp); for (int i = 0; i < 9000 && P()->estado == ST_ARMANDO; i++) anda(1); OK(escuta(0, 0, 50, 3) == R_COMECOU, "armado de novo: %d", C.resp); LIMPO();
    }
    /* canal que começa 70 s depois do toque: a espera passa de 65,5 s, e a conta não pode dar a volta */
    programa_t p = por_toque(); p.sessao_s = 3600; p.ciclo_ds = 3000; p.canal[1].inicio_ds = 700; espera_toque(&p); separa_liga(); OK(toca(2) == R_FEITO, "%d", C.resp); uint32_t t0 = M.us;
    while (M.us - t0 < 73900000u) { OK(escuta(1, 0, 50, 3) == R_DESCANSO, "abriu %u ms depois do toque no canal 2", (M.us - t0) / 1000); if (musculo_ocupado()) break; anda(97); }
    OK(saida_canal(1).no_tempo, "o canal 2 não contraiu"); while (M.us - t0 < 74010000u) anda(1); OK(escuta(1, 0, 50, 3) == R_COMECOU, "%d", C.resp); LIMPO();
    /* rampa de 10 s: a contração já vale antes de a corrente sair do zero */
    p = por_toque(); p.canal[0].subida_ds = 100; p.ciclo_ds = 200; espera_toque(&p); separa_liga();
    for (int d = 0; d < 25; d++) { descansa(); uint8_t um = 1, l[5] = { 2, 1, 50, 0, 5 }; manda(T_DISPARAR, &um, 1); for (int h = 0; h < d; h++) meia(); OK(pede(T_ESCUTAR, l, 5) == R_DESCANSO, "%d meios ms depois do toque: %d", d, C.resp); (void)toca(0); }
    /* segunda barreira: mesmo que a recusa falhe, o canal que entra no tempo ligado fecha a janela na hora, e a contração sai com a rampa dela */
    p = por_toque(); p.ciclo_ds = 200; p.canal[1] = (canal_prog_t){ true, 16, 250, 60, 10, 30, 10 }; espera_toque(&p); separa_liga(); sobe_depois(1, 15);
    OK(escuta(1, 0, 50, 20) == R_COMECOU, "%d", C.resp); ate_escutar(); anda(1000); OK(saida_dispara(2) == D_OK, "o simulador não deixou"); forte_zera(1); uint32_t n = M.pulsos[1]; anda(5990); OK(musculo_ocupado() && !ligado(), "fechou antes da hora: fim %d", L()->fim);
    while (!saida_canal(1).no_tempo) anda(1);
    OK(L()->fim == FIM_CANCELADO, "o canal 2 entrou no tempo ligado com o leitor aberto"); QUIETO(); for (int i = 0; i < 900 && M.pulsos[1] == n; i++) anda(1);
    OK(M.pulsos[1] != n && F[1].ma_x10 < 30, "o primeiro pulso saiu com %u décimos de mA", F[1].ma_x10); anda(1500); OK(F[1].ma_x10 > 140, "%u décimos de mA", F[1].ma_x10); LIMPO();
}

static void t_prova(void)                           /* prova sem choque: diz se o esforço basta e não contrai nada, armado ou em sessão */
{
    programa_t p = por_toque(); armado(&p); uint32_t n = total(), t;
    OK(escuta(1, 0, 50, 5) == R_ESTADO && escuta(0, 2, 50, 5) == R_CANAL && escuta(0, 3, 50, 5) == R_CANAL && escuta(0, 0, 9, 5) == R_FAIXA && escuta(0, 0, 50, 2) == R_FAIXA, "%d", C.resp); QUIETO();
    OK(escuta(0, 0, 50, 5) == R_COMECOU, "%d", C.resp); OK(ensina(1) == R_ESTADO && escuta(0, 0, 50, 5) == R_ESTADO && PED(T_INICIAR) == R_ESTADO, "%d", C.resp); ate_escutar(); anda(700); G.forca_uv[0] = 12; t = ate_fechar(3000); OK(L()->fim == FIM_CONTRAIU && t > 100 && t < 900 && L()->levou_ds, "fim %d em %u ms", L()->fim, t);
    anda(2000); OK(total() == n && !ligado() && P()->estado == ST_ARMADO, "%u pulsos, estado %d", total() - n, P()->estado); QUIETO(); G.forca_uv[0] = 0;
    OK(escuta(0, 1, 50, 3) == R_COMECOU, "%d", C.resp); ate_escutar(); t = ate_fechar(9000); OK(L()->fim == FIM_TEMPO && t > 2980 && t < 3020, "fim %d em %u ms", L()->fim, t);
    OK(escuta(0, 0, 50, 5) == R_COMECOU, "%d", C.resp); ate_escutar(); OK(ensina(0) == R_FEITO && L()->fim == FIM_CANCELADO, "%d %d", C.resp, L()->fim); QUIETO();
    /* o prazo de armado sem uso espera a prova e depois volta a contar; repetir provas não o apaga para sempre sem um toque para cada uma */
    anda(58000); OK(P()->estado == ST_ARMADO, "motivo %d", P()->motivo); anda(3000); OK(P()->motivo == M_ARMADO_SEM_USO, "%d", P()->motivo);
    espera_toque(&p); separa_liga(); sobe_no_toque(0, 10); descansa(); anda(600); n = total();
    OK(escuta(0, 0, 50, 5) == R_COMECOU, "%d", C.resp); ate_escutar(); G.forca_uv[0] = 12; (void)ate_fechar(3000); OK(L()->fim == FIM_CONTRAIU, "%d", L()->fim); G.forca_uv[0] = 0; anda(3000); OK(total() == n && !ligado() && P()->estado == ST_ATIVO, "a prova deu choque: %u pulsos", total() - n);
    OK(escuta(0, 0, 50, 5) == R_COMECOU && toca(0) == R_FEITO, "%d", C.resp); QUIETO(); OK(toca(1) == R_FEITO && escuta(0, 1, 50, 5) == R_DESCANSO, "prova com um canal contraindo: %d", C.resp); LIMPO();
}

/* Ordens e esforços ao acaso, com canais que começam junto com o toque ou depois: nunca há pulso com o leitor aberto (o simulador acusa), nem contração sem uma ordem ainda não usada, nem corrente acima da
   que a pessoa já subiu; e a janela só é recusada por descanso quando há contração por começar, em curso, ou canal pedido sem descansar. */
static uint32_t direito[3];                         /* contrações pedidas que ainda não começaram */
static bool espera(uint8_t contrai) { for (uint8_t c = 0; c < 3; c++) if (direito[c] || saida_canal(c).no_tempo || (contrai >> c & 1 && saida_canal(c).falta_s)) return true; return false; }
static void t_escuta_acaso(void)
{
    srand(9); uint32_t todas = 0, esforcos = 0, por_comecar = 0;
    for (int volta = 0; volta < 6; volta++) {
        programa_t p = por_toque(); p.sessao_s = 1500; uint16_t maior = 0;
        for (int c = 0; c < 3; c++) { p.canal[c] = (canal_prog_t){ true, 16, 300, (uint16_t)(volta && rand() % 3 ? rand() % 45 : 0), (uint16_t)(rand() % 15), (uint16_t)(10 + rand() % 20), (uint16_t)(rand() % 15) }; uint16_t f = (uint16_t)(p.canal[c].inicio_ds + p.canal[c].subida_ds + p.canal[c].firme_ds + p.canal[c].descida_ds); if (f > maior) maior = f; }
        p.ciclo_ds = (uint16_t)(maior + rand() % 40); espera_toque(&p); separa_liga(); for (uint8_t c = 0; c < 3; c++) sobe_depois(c, 4 + 2u * c);
        uint32_t janelas = 0, soltas = 0, quis = 0; uint8_t numero = L()->numero, pedido = 0; bool antes[3] = { false, false, false }; memset(direito, 0, sizeof direito); G.forca_uv[0] = G.forca_uv[1] = G.forca_uv[2] = 0;
        for (uint8_t c = 0; c < 3; c++) forte_zera(c);
        uint32_t fim = M.us + 900000000u;
        while (M.us < fim && P()->estado == ST_ATIVO) {
            int r = rand() % 3000;
            if (r < 5) { uint8_t m = (uint8_t)(rand() % 8), c = (uint8_t)(rand() % 3); bool livre = !musculo_ocupado(), deve = espera(m); por_comecar += livre && !ligado() && (direito[0] || direito[1] || direito[2]);
                if (escuta(m, c, 40 + (unsigned)rand() % 40, 5) == R_COMECOU) { pedido = m; janelas++; } if (livre && deve == espera(m)) OK(C.resp == (deve ? R_DESCANSO : R_COMECOU), "canais %u: resposta %d, e %sfalta descanso", m, C.resp, deve ? "" : "não "); }
            else if (r < 7) { uint8_t m = (uint8_t)(rand() % 8); if (toca(m) == R_FEITO) for (uint8_t c = 0; c < 3; c++) { if (m >> c & 1) direito[c]++; else if (!saida_canal(c).no_tempo) direito[c] = 0; } }      /* não pedido antes de começar: perde a vez */
            else if (r < 13) { int c = rand() % 3; G.forca_uv[c] = rand() % 2 ? 0 : 5 + rand() % 40; quis++; }
            else if (r < 14) sim_atrasa(13 + (uint32_t)(rand() % 5));
            else if (r < 16 && musculo_ocupado()) { uint8_t c = (uint8_t)(rand() % 3); (void)corrente(c, saida_canal(c).alvo_ua / 10u + 100); OK(C.resp == R_SEM_CONTRACAO || !musculo_ocupado(), "a corrente subiu com a janela aberta: %d", C.resp); }
            anda(1);
            if (L()->numero != numero) { numero = L()->numero; if (L()->fim == FIM_CONTRAIU) { soltas++; for (int c = 0; c < 3; c++) if (pedido >> c & 1) direito[c]++; } pedido = 0; }
            for (uint8_t c = 0; c < 3; c++) { bool e = saida_canal(c).no_tempo; if (e && !antes[c]) { OK(direito[c] == 1, "canal %d contraiu com %u ordens", c + 1, direito[c]); direito[c] = 0; } antes[c] = e; }
            if (ligado() && musculo_ocupado()) { OK(false, "canal no tempo ligado com o leitor aberto"); break; }
        }
        OK(P()->estado == ST_ATIVO && janelas > 60 && soltas > 30, "motivo %d, %u janelas, %u por esforço, %u mudanças de força", P()->motivo, janelas, soltas, quis); todas += janelas; esforcos += soltas;
        for (uint8_t c = 0; c < 3; c++) OK(F[c].ma_x10 <= 41u + 20u * c, "canal %d entregou %u décimos de mA", c + 1, F[c].ma_x10);
        LIMPO();
    }
    printf("  ao acaso: %u janelas, %u por esforço; %u pedidos com um canal à espera do seu começo\n", todas, esforcos, por_comecar); OK(por_comecar > 20, "%u", por_comecar);
}

static void t_escuta_atraso(void)                   /* o laço atrasa e perde leituras: a conta recomeça e não inventa esforço */
{
    programa_t p = por_toque(); espera_toque(&p); separa_liga(); uint32_t n = total(), perdas = G.perdas;
    for (int i = 0; i < 20; i++) { OK(escuta(1, 0, 40, 5) == R_COMECOU, "%d", C.resp); ate_escutar(); G.rede_uv[0] = 190; for (int k = 0; k < 8; k++) { anda(211); sim_atrasa(13 + (uint32_t)k % 6); } OK(musculo_ocupado(), "volta %d: fechou com %d", i, L()->fim); OK(toca(0) == R_FEITO, "%d", C.resp); }
    OK(total() == n && P()->estado == ST_ATIVO && G.perdas > perdas + 100, "motivo %d, %u perdas", P()->motivo, G.perdas - perdas); LIMPO();
}

DEF(d_leitor, G.curto[i] = true) DEF(d_forte, (G.curto[i] = true, G.luz_v[i] = 2.1)) DEF(d_fraco, (G.curto[i] = true, G.luz_v[i] = .13))
static void t_leitor_curto(void)
{
    for (int c = 0; c < 3; c++) { defeito("leitor em curto", d_leitor, c, M_T7_LEITOR); defeito("leitor em curto, opto forte", d_forte, c, M_T7_LEITOR); defeito("leitor em curto, opto fraco", d_fraco, c, M_T7_LEITOR); }
    for (double luz = .13; luz < 2.2; luz *= 2) { sim_zera(); for (int i = 0; i < 3; i++) G.luz_v[i] = luz; celular_novo(7); parea(); anda(11000); (void)testa_pede(); teste_anda(); OK(P()->teste_ok, "peça boa, luz %.2f V: motivo %d", luz, P()->motivo); LIMPO(); }
    pronto(); G.morto[0] = true; OK(P()->teste_ok, "%d", P()->motivo);
}

/* muitas pessoas: quase todo esforço é achado, quase nenhuma janela vazia dispara, e quem não separa é recusado */
static void t_pessoas(void)
{
    unsigned aceitas = 0, recusadas = 0, achou = 0, tentou = 0, falso = 0, vazias = 0; uint32_t atraso = 0; programa_t p = por_toque(); p.sessao_s = 3000; p.ciclo_ds = 65;
    static const double FORCA[] = { 5, 8, 12, 20, 40 }, REP[] = { .3, 1, 2 }, LUZ[] = { .25, .37, 1.2 };
    for (unsigned i = 0; i < 45; i++) {
        armado(&p); G.sorte += i * 7919; G.repouso_uv[0] = REP[i / 5 % 3]; G.luz_v[0] = LUZ[i / 15]; G.obedece_uv[0] = FORCA[i % 5]; G.rede_uv[0] = 20 + 3 * i; G.rede_hz = 60 + ((int)(i % 5) - 2) * .05;
        OK(ensina(1) == R_COMECOU, "%d", C.resp); (void)ate_fechar(40000); uint16_t gat = L()->c[0].gatilho; if (!gat) { recusadas++; OK(FORCA[i % 5] < 9, "recusou %g uV com repouso %g e luz %g: %u %u", FORCA[i % 5], REP[i / 5 % 3], LUZ[i / 15], L()->c[0].repouso, L()->c[0].esforco); continue; }
        aceitas++; G.obedece_uv[0] = 0; OK(PED(T_INICIAR) == R_FEITO, "%d", C.resp);
        for (int k = 0; k < 6; k++) { descansa(); bool faz = k % 2; OK(escuta(1, 0, gat, 10) == R_COMECOU, "%d", C.resp); ate_escutar(); anda(800); uint32_t t = 0; if (musculo_ocupado() && faz) { G.forca_uv[0] = FORCA[i % 5] * .9; while (musculo_ocupado() && t < 2500) { anda(1); t++; } }
            if (faz) { tentou++; if (L()->fim == FIM_CONTRAIU && t) { achou++; atraso += t; } } else { (void)ate_fechar(11000); vazias++; if (L()->fim == FIM_CONTRAIU) falso++; }
            G.forca_uv[0] = 0; if (musculo_ocupado()) (void)toca(0); anda(400); }
    }
    printf("  pessoas: %u aceitas, %u recusadas; %u de %u esforços achados, atraso médio %u ms; %u de %u janelas vazias dispararam\n", aceitas, recusadas, achou, tentou, achou ? atraso / achou : 0, falso, vazias);
    OK(aceitas >= 34 && achou * 100 >= tentou * 97 && falso * 100 <= vazias * 2 && achou && atraso / achou < 600, "ver a linha acima");
}

int main(int argc, char **argv)
{
    cx = argc > 2 && !strcmp(argv[2], "pc");
    static const struct { const char *n; void (*f)(void); } T[] = {      /* o mesmo nome mais de uma vez: rodam todos */
        { "ensina", t_ensina }, { "ensina", t_ensina_esquece }, { "ensina", t_longe }, { "ensina_devagar", t_ensina_devagar }, { "ensina_ruim", t_ensina_ruim }, { "ensina_ruim", t_ensina_regras }, { "escuta", t_escuta }, { "escuta", t_mensagem }, { "escuta", t_idade }, { "prova", t_prova }, { "prova", t_escuta_regras },
        { "escuta_fecha", t_escuta_fecha }, { "escuta_fecha", t_escuta_junto }, { "escuta_recusa", t_escuta_recusa }, { "escuta_recusa", t_escuta_espera }, { "escuta_acaso", t_escuta_acaso }, { "escuta_atraso", t_escuta_atraso }, { "leitor_curto", t_leitor_curto }, { "pessoas", t_pessoas } };
    if (argc < 2) return 2;
    for (size_t i = 0; i < sizeof T / sizeof *T; i++) if (!strcmp(T[i].n, argv[1])) { atual = T[i].n; T[i].f(); }
    if (!atual) return main_da_t2(argc, argv);
    printf("%-14s %s (%d conferências)\n", atual, falhas ? "FALHOU" : "passou", feitos); return falhas != 0;
}
