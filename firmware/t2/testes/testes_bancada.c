/* Testes do programa de bancada, com a placa simulada. O resultado é lido só pelo LED, como a pessoa lê. */
#include "simulador.h"
#include "fes.h"
#include "memoria.h"
#include <stdio.h>
#include <string.h>

static int falhas, feitos; static const char *atual;
#define OK(c, ...) do { feitos++; if (!(c)) { falhas++; printf("  FALHOU %s:%d [%s] %s  ", __FILE__, __LINE__, atual, #c); printf(__VA_ARGS__); printf("\n"); } } while (0)

typedef struct { int codigo, a, b; } lido_t;          /* codigo: 0 passou, -1 ensaio em curso, -2 escolha do canal (a) */

static int conta(uint32_t meio)                       /* piscadas seguidas, a partir de um acender, até uma pausa */
{
    int n = 0;
    for (;;) {
        uint32_t t = 0;
        while (M.luz) { sim_anda(1); if (++t > 5000) return -1; }
        n++;
        for (t = 0; !M.luz; ) { sim_anda(1); if (++t > 2 * meio) return n; }
    }
}
static lido_t le(void)
{
    uint32_t t = 0, escuro = 0;
    while (M.luz) { sim_anda(1); if (++t > 2500) return (lido_t){ -1, 0, 0 }; }          /* aceso direto: em curso */
    for (int voltas = 0; voltas < 40; voltas++) {
        for (escuro = 0; !M.luz; escuro++) sim_anda(1);
        uint32_t aceso = 0;
        while (M.luz) { sim_anda(1); if (++aceso > 2500) return (lido_t){ -1, 0, 0 }; }
        if (aceso >= 1900) { while (!M.luz) sim_anda(1); int a = conta(300); while (!M.luz) sim_anda(1); int c = conta(300); return (lido_t){ 0, a, c }; }
        if (aceso == 50) { conta(50); while (!M.luz) sim_anda(1); return (lido_t){ conta(300), 0, 0 }; }
        if (aceso == 500 && escuro > 1000) { for (t = 0; !M.luz && t < 1000; t++) sim_anda(1); return (lido_t){ -2, M.luz ? 1 + conta(500) : 1, 0 }; }
    }
    return (lido_t){ -3, 0, 0 };
}
static void aperta(uint32_t ms) { M.botao_parear = true; sim_anda(ms); M.botao_parear = false; sim_anda(50); }
static void nova(void) { sim_zera(); M.bancada = true; sim_anda(300); for (int c = 0; c < 3; c++) M.ohms[c] = 0; }
static void limpo(void)
{
    OK(M.infracoes == 0, "%u infrações, primeira: %s", M.infracoes, M.primeira);
    OK(M.armar_sem_bate == 0, "ARMAR sem BATE"); OK(!M.ilhas, "ilhas ligadas no fim");
    for (int c = 0; c < 3; c++) OK(M.vc[c] < 0.05 && M.vc[c] > -0.05, "sobraram %.2f V no canal %d", M.vc[c], c + 1);
}
static void ensaio(int canal)                       /* resistor só neste canal */
{
    nova(); M.ohms[canal] = M.ohms[canal] ? M.ohms[canal] : 220;
    for (int i = 0; i < canal; i++) aperta(100);

}
static lido_t roda(void)                              /* manda começar e espera o resultado */
{
    aperta(3100); sim_anda(60000);
    lido_t r = le(); limpo(); return r;
}

/* leva o ensaio até ms depois da vez-ésima subida de ARMAR: dali até o corte passam uns 0,5 s */
#define FIM_MS 560u
static void ate(uint32_t vez, uint32_t ms) { aperta(3100); for (uint32_t t = 0; M.armadas < vez && t < 60000; t++) sim_anda(1); OK(M.armadas == vez, "não armou"); sim_anda(ms); }

static void t_boa(void)
{
    for (int c = 0; c < 3; c++) {
        ensaio(c); lido_t r = le(); OK(r.codigo == -2 && r.a == c + 1, "escolha mostrou %d, %d", r.codigo, r.a);
        uint32_t x = M.armadas; OK(x == 0 && !M.pulsos[c], "mexeu antes da ordem");
        r = roda(); OK(r.codigo == 0 && r.a == 7 && r.b == 7, "canal %d: código %d, %d e %d pulsos", c + 1, r.codigo, r.a, r.b);
        OK(M.armadas == 2, "armou %u vezes", M.armadas);
        for (int k = 0; k < 3; k++) OK(M.pulsos[k] == (k == c ? 54u : 0u), "canal %d deu %u pulsos", k + 1, M.pulsos[k]);
        OK(M.ma_pico_x10 > 290 && M.ma_pico_x10 < 305, "corrente %u", M.ma_pico_x10);
        uint32_t p = M.pulsos[c]; sim_anda(120000); OK(M.pulsos[c] == p && M.armadas == 2, "recomeçou sozinho");
        aperta(100); r = le(); OK(r.codigo == -2 && r.a == c + 1, "não voltou à escolha"); r = roda(); OK(r.codigo == 0 && r.a == 7 && r.b == 7, "segunda vez: %d", r.codigo);
    }
}
static void t_tolerancia(void)
{
    for (double uf = 24; uf <= 36; uf += 3) { ensaio(1); M.cap_uf[1] = uf; lido_t r = roda(); OK(r.codigo == 0 && r.a >= 5 && r.a <= 8 && r.b >= 5 && r.b <= 8, "%.0f uF: %d, %d e %d", uf, r.codigo, r.a, r.b); }
    for (int v = 11000; v <= 13000; v += 1000) for (int p = 4800; p <= 5400; p += 300) { ensaio(0); M.vin_mv = v; M.par_mv = p; lido_t r = roda(); OK(r.codigo == 0, "VIN %d PAR %d: %d", v, p, r.codigo); }
}
static void t_corte_morto(void)
{
    for (int c = 0; c < 3; c++) for (int m = 1; m < 4; m++) {
        ensaio(c); M.corte_morto[c][0] = m & 1; M.corte_morto[c][1] = m & 2; lido_t r = roda();
        int quer = m == 1 ? 7 : m == 2 ? 8 : 9; OK(r.codigo == quer, "canal %d defeito %d deu %d", c + 1, m, r.codigo);
        OK(M.vc_max < 5.2, "capacitor chegou a %.1f V", M.vc_max); OK(M.pulsos[c] <= 60, "%u pulsos", M.pulsos[c]);
    }
    for (int c = 0; c < 3; c++) { ensaio(c); for (int k = 0; k < 3; k++) if (k != c) M.corte_morto[k][0] = M.corte_morto[k][1] = true; OK(roda().codigo == 0, "defeito em outro canal"); }
}
static void t_capacitor(void)
{
    ensaio(0); M.cap_uf[0] = -1; lido_t r = roda(); OK(r.codigo == 9, "em curto: %d", r.codigo);
    ensaio(0); M.cap_uf[0] = 10; r = roda(); OK(r.codigo == 10, "só um dos três: %d", r.codigo);
    ensaio(0); M.cap_uf[0] = 50; r = roda(); OK(r.codigo == 9, "50 uF: %d", r.codigo);
}
static void t_carga(void)
{
    ensaio(0); M.ohms[0] = 0; lido_t r = roda(); OK(r.codigo == 5, "sem carga: %d", r.codigo);
    ensaio(0); M.ohms[0] = 0; M.ohms[1] = 220; r = roda(); OK(r.codigo == 5, "carga no canal errado: %d", r.codigo);
    ensaio(0); M.ohms[0] = 2200; r = roda(); OK(r.codigo == 5, "2k2: %d", r.codigo);
    ensaio(0); M.corta_corrente_ua[0] = 25000; r = roda(); OK(r.codigo == 6, "corte de corrente adiantado: %d", r.codigo);
    ensaio(0); M.satura_preso[0] = true; r = roda(); OK(r.codigo == 5, "SATUROU preso: %d", r.codigo);
    for (int m = 1; m < 3; m++) { ensaio(0); M.pol_preso[0] = m; r = roda(); OK(r.codigo == 6, "POL preso %d: %d", m, r.codigo); }
    /* o resistor escapa no meio dos pulsos de uma polaridade: a contagem não vale */
    for (uint32_t lado = 0; lado < 2; lado++) for (uint32_t n = 1; n < 6; n++) for (uint32_t d = 1; d < 4; d++) {
        ensaio(0); uint32_t de = lado * 27 + 20 + n; aperta(3100);
        for (uint32_t t = 0; M.pulsos[0] < de && t < 60000; t++) sim_anda(1);
        M.ohms[0] = 0; for (uint32_t t = 0; M.pulsos[0] < de + d && t < 100; t++) sim_anda(1);
        M.ohms[0] = 220; sim_anda(60000); r = le(); limpo(); OK(r.codigo == 5, "resistor solto no pulso %u por %u, lado %u: %d, %d e %d", n, d, lado, r.codigo, r.a, r.b);
    }
}
static void t_alimentacao(void)
{
    ensaio(0); M.vin_mv = 9000; lido_t r = roda(); OK(r.codigo == 2 && !M.armadas, "VIN 9 V: %d", r.codigo);
    ensaio(0); M.vin_mv = 14500; r = roda(); OK(r.codigo == 2, "VIN 14,5 V: %d", r.codigo);
    ensaio(0); M.par_mv = 5900; r = roda(); OK(r.codigo == 2, "PAR 5,9 V: %d", r.codigo);
    ensaio(0); M.queda_mv = 900; r = roda(); OK(r.codigo == 2 && !M.pulsos[0], "queda 0,9 V: %d", r.codigo);
    ensaio(0); M.q1_curto = true; aperta(3100); sim_anda(60000); r = le(); OK(r.codigo == 2 && !M.pulsos[0] && !M.armadas, "chave em curto: %d", r.codigo);
    ensaio(0); M.q2_curto = true; r = roda(); OK(r.codigo == 2 && !M.pulsos[0] && !M.armadas, "segunda chave em curto: %d, armou %u", r.codigo, M.armadas);
    /* a correção PAR menos SAI gravada na placa vale aqui como no programa normal */
    static const struct { int16_t desvio; int queda, quer; } D[] = { { 0, 620, 2 }, { 100, 620, 0 }, { -100, 570, 2 }, { 0, 570, 0 }, { 100, 720, 2 }, { 200, 570, 0 }, { 200, 620, 2 } };
    for (unsigned i = 0; i < sizeof D / sizeof *D; i++) {
        sim_zera(); ajuste_t a = { .desvio_dif_mv = D[i].desvio }, z; OK(memoria_guarda_ajuste(&a), "não gravou"); sim_reinicia();
        M.bancada = true; sim_anda(300); for (int c = 0; c < 3; c++) M.ohms[c] = c ? 0 : 220;
        M.queda_mv = D[i].queda; r = roda(); OK(r.codigo == D[i].quer, "correção %d, queda %d: %d", D[i].desvio, D[i].queda, r.codigo);
        memoria_ajuste(&z); OK(z.desvio_dif_mv == D[i].desvio, "mexeu na memória");
    }
}
static void parada(uint32_t vez)
{
    /* a parada física e o botão, em qualquer instante do ensaio: cada ms com a placa armada, e durante as esperas */
    uint32_t em_pulsos = 0;
    for (int quem = 0; quem < 2; quem++) for (uint32_t ms = 0; ms < (vez ? 500u : 11000u); ms += vez ? 3 : 997) {
        ensaio(2);
        if (vez) ate(vez, ms); else { aperta(3100); sim_anda(ms); }
        if (M.pulsos[2]) em_pulsos++;
        uint32_t p = M.pulsos[2], a = M.armadas;
        if (quem) { M.botao_parear = true; sim_anda(60); M.botao_parear = false; } else { M.parada_apertada = true; sim_anda(60); }
        OK(M.pulsos[2] <= p + (quem ? 7 : 1), "parada %d em %u: mais %u pulsos", quem, ms, M.pulsos[2] - p);
        p = M.pulsos[2]; sim_anda(40000); M.parada_apertada = false; sim_anda(20000);
        bool acabou = vez == 2 && ms >= 450;                  /* o último corte já tinha acontecido */
        OK(M.pulsos[2] == p && M.armadas == a, "seguiu depois da parada em %u ms", ms);
        lido_t r = le(); OK(r.codigo == 1 || (acabou && r.codigo == 0), "parada %d, vez %u, em %u ms: %d", quem, vez, ms, r.codigo); limpo(); if (falhas > 5) return;
    }
    OK(!vez || em_pulsos > 150, "só %u paradas com pulsos", em_pulsos);
}
static void t_luz_parada(void)                        /* mandaram parar: a luz muda na hora, e um toque antigo não apaga o resultado */
{
    for (int quem = 0; quem < 2; quem++) for (int fim = 0; fim < 2; fim++) {
        ensaio(0); ate(1, 300); if (quem) M.botao_parear = true; else M.parada_apertada = true; sim_anda(100); M.botao_parear = M.parada_apertada = false;
        uint32_t trocas = 0, aceso = 0; bool antes = M.luz;
        for (int t = 0; t < 14000; t++) { sim_anda(1); trocas += M.luz != antes; antes = M.luz; aceso += M.luz; }
        OK(trocas > 100 && trocas < 120 && aceso > 6500 && aceso < 7500, "parada %d: %u trocas, %u ms acesa", quem, trocas, aceso);
        if (fim) { sim_anda(700); M.botao_parear = true; sim_anda(400); M.botao_parear = false; sim_anda(100); } else sim_anda(2000);
        OK(le().codigo == 1, "parada %d: o resultado sumiu", quem);
    }
}
static void t_parada0(void) { parada(0); }
static void t_parada1(void) { parada(1); }
static void t_parada2(void) { parada(2); }
static void t_botao(void)
{
    sim_zera(); M.bancada = true; M.ohms[0] = 220; M.botao_parear = true; sim_reinicia(); M.bancada = true; sim_anda(60000);
    OK(!M.armadas, "botão preso ao ligar começou o ensaio"); M.botao_parear = false; sim_anda(100);
    for (uint32_t ms = 1100; ms < 2950; ms += 300) { aperta(ms); OK(le().a == 1 && !M.armadas, "apertar %u ms fez algo", ms); }
    for (int i = 0; i < 20; i++) { aperta(10); } OK(le().a == 1, "repique contou");
    aperta(100); OK(le().a == 2, "canal 2"); aperta(100); OK(le().a == 3, "canal 3"); aperta(100); OK(le().a == 1, "volta ao 1");
    M.botao_parear = true; sim_anda(70000); lido_t r = le(); OK(r.codigo == 0, "segurar sem soltar: %d", r.codigo); sim_anda(60000); OK(M.armadas == 2, "repetiu sozinho"); M.botao_parear = false; sim_anda(100);
    OK(le().codigo == 0, "soltar apagou o resultado"); limpo();
}
static void t_avisos(void)
{
    ensaio(0); M.saude_morta[0] = true; lido_t r = roda(); OK(r.codigo == 3 && !M.pulsos[0], "SAUDE morta: %d", r.codigo);
    ensaio(0); M.saude_morta[2] = true; r = roda(); OK(r.codigo == 3, "SAUDE de outro canal: %d", r.codigo);
    ensaio(0); M.eco_morto[0] = true; r = roda(); OK(r.codigo == 4 && !M.pulsos[0], "ECO morto: %d", r.codigo);
    ensaio(0); M.eco_preso[0] = true; r = roda(); OK(r.codigo == 4, "ECO preso: %d", r.codigo);
    ensaio(0); M.sem_trava[0] = true; r = roda(); OK(r.codigo == 3 || r.codigo == 9, "trava que solta sozinha: %d", r.codigo);
    uint32_t viu[12] = { 0 };
    for (uint32_t vez = 1; vez < 3; vez++) for (uint32_t ms = 0; ms < FIM_MS; ms += 3) {      /* outro canal trava, ou SAUDE pisca, em cada instante */
        ensaio(0); ate(vez, ms); bool armada = M.ilhas; M.apaga_saude = 2; sim_anda(60000); r = le(); limpo();
        OK(r.codigo == 3 || (r.codigo == 0 && !armada) || (r.codigo == 0 && ms > 480), "trava alheia, vez %u, em %u: %d", vez, ms, r.codigo);
        ensaio(0); ate(vez, ms); uint32_t p = M.pulsos[0] % 27; M.pisca_ms[0] = 3; sim_anda(60000); r = le(); limpo();
        OK(r.codigo == 3 || r.codigo == 6 || (r.codigo == 0 && (ms < 60 || p == 0 || p >= 25)), "SAUDE piscou, vez %u, em %u (pulso %u): %d", vez, ms, p, r.codigo);
        if (r.codigo >= 0 && r.codigo < 12) viu[r.codigo]++;
    }
    for (uint32_t vez = 1; vez < 3; vez++) {                  /* o próprio canal trava: antes do primeiro pulso da polaridade é 3, nunca 6 */
        uint32_t sem = 0;
        for (uint32_t ms = 30; ms < 230; ms += 5) {
            ensaio(0); ate(vez, ms); uint32_t p = M.pulsos[0]; M.apaga_saude = 1; sim_anda(60000); r = le(); limpo(); bool nenhum = M.pulsos[0] == (vez - 1) * 27 && p == M.pulsos[0]; sem += nenhum;
            OK(nenhum ? r.codigo == 3 : r.codigo == 3 || r.codigo == 6, "trava própria, vez %u, em %u ms: %d", vez, ms, r.codigo);
        }
        OK(sem > 25, "só %u travas antes do primeiro pulso", sem);
    }
    OK(viu[6] > 50 && viu[3] > 10, "a varredura não passou pelos pulsos: %u e %u", viu[6], viu[3]);
}
static void atraso(uint32_t vez)
{
    uint32_t viu = 0;
    for (uint32_t ms = 1; ms < FIM_MS; ms += 7) for (uint32_t d = 3; d < 40; d += 6) {
        ensaio(0); ate(vez, ms); sim_atrasa(d); sim_anda(60000); lido_t r = le(); limpo(); if (r.codigo == 11) viu++;
        OK(r.codigo == 11 || (r.codigo == 0 && r.a >= 7 && r.a <= 8 && r.b >= 7 && r.b <= 8), "laço atrasou %u ms, vez %u, em %u: %d, %d e %d", d, vez, ms, r.codigo, r.a, r.b);
    }
    OK(viu > 50, "só %u paradas por atraso", viu);
}
static void t_atraso1(void) { atraso(1); }
static void t_atraso2(void) { atraso(2); }
static void t_virada(void)
{
    for (uint32_t s_ = 15000; s_ < 15700; s_ += 20) { sim_relogio = 0u - s_ * 1000u; ensaio(0); lido_t r = roda(); OK(r.codigo == 0 && r.a == 7 && r.b == 7, "virada do relógio em %u ms: %d", s_, r.codigo); }
    sim_relogio = 0;
}
static void t_partida(void)                           /* capacitor carregado de antes, e falta de energia no meio */
{
    ensaio(0); M.vc[0] = 3.0; lido_t r = roda(); OK(r.codigo == 0 && r.a == 7, "começou carregado: %d, %d", r.codigo, r.a);
    ensaio(0); M.vc[0] = -3.0; r = roda(); OK(r.codigo == 0 && r.a == 7, "começou carregado ao contrário: %d, %d", r.codigo, r.a);
    ensaio(0); ate(1, 450); sim_reinicia(); sim_anda(60000); OK(le().codigo == -2 && !M.ilhas, "voltou sozinho"); r = roda(); OK(r.codigo == 0 && r.a == 7 && r.b == 7, "depois da queda: %d", r.codigo);
}
static void t_cristal(void)                           /* sem o cristal, 12 piscadas e nada começa; se ele voltou, um clique reconhece */
{
    for (int quando = 0; quando < 3; quando++) for (int volta = 0; volta < 2; volta++) {
        ensaio(0); if (quando) ate((uint32_t)quando, 300); sim_cristal_para(volta ? CRISTAL_PAROU : CRISTAL_FALTA);
        uint32_t a = M.armadas, p = M.pulsos[0]; lido_t r = le(); OK(r.codigo == 12, "não avisou: %d", r.codigo);
        aperta(3100); sim_anda(60000); r = le(); OK(r.codigo == 12, "segurar 3 s: %d", r.codigo);
        aperta(100); r = le(); OK(volta ? r.codigo == -2 : r.codigo == 12, "clique: %d", r.codigo);
        if (!volta) { aperta(3100); sim_anda(60000); r = le(); OK(r.codigo == 12, "segurar depois do clique: %d", r.codigo); }
        OK(M.armadas == a && M.pulsos[0] == p, "começou sem o cristal"); limpo();
        if (volta) { r = roda(); OK(r.codigo == 0 && r.a == 7 && r.b == 7, "depois de reconhecer: %d", r.codigo); sim_reinicia(); r = le(); OK(r.codigo == -2, "outro reinício repetiu o aviso: %d", r.codigo); }
    }
}

int main(int argc, char **argv)
{
    static const struct { const char *n; void (*f)(void); } T[] = { { "boa", t_boa }, { "tolerancia", t_tolerancia }, { "corte_morto", t_corte_morto }, { "capacitor", t_capacitor }, { "carga", t_carga },
        { "alimentacao", t_alimentacao }, { "luz_parada", t_luz_parada }, { "parada0", t_parada0 }, { "parada1", t_parada1 }, { "parada2", t_parada2 }, { "botao", t_botao }, { "avisos", t_avisos }, { "atraso1", t_atraso1 }, { "atraso2", t_atraso2 }, { "virada", t_virada }, { "partida", t_partida }, { "cristal", t_cristal } };
    bool achou = false;
    for (unsigned i = 0; i < sizeof T / sizeof *T; i++) if (argc < 2 || !strcmp(argv[1], T[i].n)) { atual = T[i].n; T[i].f(); achou = true; }
    printf("%d conferências, %d falhas\n", feitos, falhas);
    return falhas || !achou;
}
