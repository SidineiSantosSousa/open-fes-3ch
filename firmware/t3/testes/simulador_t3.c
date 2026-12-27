/* O simulador da T2 entra inteiro, com estes nomes trocados, para o leitor poder ficar no caminho. */
#include "leitor.h"
#include "musculo.h"
#define placa_pulso placa_pulso_t2
#define placa_pulso_fim placa_pulso_fim_t2
#define placa_pulso_corta placa_pulso_corta_t2
#define placa_le placa_le_t2
#define fes_inicia comeca_t3
#define sim_zera sim_zera_t2
#include "simulador.c"
#undef placa_pulso
#undef placa_pulso_fim
#undef placa_pulso_corta
#undef placa_le
#undef fes_inicia
#undef sim_zera
#include "simulador_t3.h"

pessoa_t G;
static struct {
    uint8_t quais, prova; uint16_t provou; uint32_t us_abriu, us_prova, us_visita, n; bool perdeu;
    double agora[3]; uint32_t us_mudou; le_fase_t fase;
} R;

void fes_inicia(void);
void comeca_t3(void) { memset(&R, 0, sizeof R); fes_inicia(); }
void sim_pessoa(void)
{
    memset(&G, 0, sizeof G);
    for (int c = 0; c < 3; c++) { G.repouso_uv[c] = 1; G.rede_uv[c] = 60; G.luz_v[c] = .37; }
    G.rede_hz = 60; G.demora_ms = 500; G.sorte = 2463534242u;
}
void sim_zera(void) { sim_pessoa(); sim_zera_t2(); }
bool sim_leitor_aberto(void) { return R.quais != 0; }

/* ---- pulsos, com o leitor no caminho ---- */
bool placa_pulso(const pulso_t *p)
{
    if (R.quais) { sim_infracao("pulso pedido com o leitor aberto"); return false; }
    if (!placa_pulso_t2(p)) return false;
    if (R.prova == p->canal + 1) {
        if (!p->pol) sim_infracao("prova do leitor com POL apagado");
        if (S.i[p->canal].frac) sim_infracao("prova do leitor com corrente pedida");
        bool acordado = M.us - R.us_prova > 100000;                    /* acordando, o defeito não aparece */
        R.provou = (uint16_t)(4095 * (G.curto[p->canal] && acordado ? 1 - G.luz_v[p->canal] / 3.3 * .8 : 1));
    }
    return true;
}
static void acaba_prova(void) { R.prova = 0; }
void placa_pulso_corta(void) { placa_pulso_corta_t2(); acaba_prova(); }
bool placa_pulso_fim(pulso_fim_t *f) { bool r = placa_pulso_fim_t2(f); if (r) acaba_prova(); return r; }
void placa_le(leitura_t *l) { placa_le_t2(l); if (R.quais || R.prova) for (int c = 0; c < 3; c++) l->saturou[c] = false; }
void leitor_prova(uint8_t c) { R.prova = (uint8_t)(c + 1); R.us_prova = M.us; R.provou = 0; if (R.quais) sim_infracao("prova com o leitor aberto"); }
uint16_t leitor_provou(void) { return R.provou; }

/* ---- leitor ---- */
bool leitor_abre(uint8_t quais)
{
    if (S.ativo || S.pronto) return false;
    if (!quais || quais > 7) sim_infracao("leitor aberto sem canal");
    for (int c = 0; c < 3; c++) if (quais >> c & 1 && !S.i[c].saude) sim_infracao("leitor aberto com SAUDE_%d apagado", c + 1);
    R.quais = quais; R.us_abriu = R.us_visita = M.us; R.n = 0; R.fase = LE_PARADO; memset(R.agora, 0, sizeof R.agora);
    G.aberturas++;
    return true;
}
void leitor_fecha(void) { R.quais = 0; }
bool leitor_perdeu(void)
{
    bool p = R.quais && M.us - R.us_visita > 12000;
    if (p) { R.n = (uint32_t)((M.us - R.us_abriu) * 1.2e-3); G.perdas++; }
    R.us_visita = M.us;
    return p;
}
static double sorte(void)                       /* quase normal, com desvio 1 */
{
    double s = 0;
    for (int i = 0; i < 6; i++) { G.sorte ^= G.sorte << 13; G.sorte ^= G.sorte >> 17; G.sorte ^= G.sorte << 5; s += G.sorte / 4294967296. - .5; }
    return s * 1.41421356;
}
bool leitor_le(uint16_t v[CANAIS])
{
    if (!R.quais || (R.n + 1) * 1e6 / 1200 > M.us - R.us_abriu) return false;
    le_fase_t f = musculo_painel()->fase;
    if (f != R.fase) { R.fase = f; R.us_mudou = M.us; }
    bool ensina = f == LE_ESFORCO || f == LE_DESCANSO, faz = (f == LE_ESFORCO) == (M.us - R.us_mudou > G.demora_ms * 1e3);      /* no esforço, depois da demora; no descanso, só até ela */
    double t = R.n++ / 1200.;
    for (int c = 0; c < 3; c++) {
        double quer = ensina && G.obedece_uv[c] > 0 && musculo_painel()->quais >> c & 1 ? (faz && (f == LE_ESFORCO || musculo_painel()->vez) ? G.obedece_uv[c] : 0) : G.forca_uv[c];
        R.agora[c] += (quer - R.agora[c]) / 60;                        /* a força muda em uns 50 ms */
        /* o pente da conta multiplica 90 Hz por 4 e ruído branco por raiz de 6: amplitude de raiz de 12 sobre 4 vale o mesmo que ruído de 1 */
        double musculo = G.exato ? .8660254 * (quer > G.repouso_uv[c] ? quer : G.repouso_uv[c]) * sin(6.283185307 * 90 * t) : sqrt(R.agora[c] * R.agora[c] + G.repouso_uv[c] * G.repouso_uv[c]) * sorte();
        double rede = M.ohms[c] ? G.rede_uv[c] : G.rede_uv[c] + 500, uv = musculo + rede * 1.41421356 * sin(6.283185307 * G.rede_hz * t + c);
        bool vivo = !G.morto[c] && S.i[c].saude && R.quais >> c & 1;
        double x = 32760 - (vivo ? G.luz_v[c] / 3.3 * 32760 * (1 + uv / (OPTO_UV / 10.)) : 0) + (G.exato ? 0 : 4.2 * sorte());      /* 1,5 passo de ruído em cada uma das 8 conversões, suposto */
        v[c] = (uint16_t)(x < 0 ? 0 : x > 32760 ? 32760 : x + .5);
    }
    G.leituras++;
    return true;
}
