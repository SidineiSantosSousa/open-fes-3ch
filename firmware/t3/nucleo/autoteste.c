#include "autoteste.h"
#include "ajustes.h"
#include "energia.h"
#include "leitor.h"
#include "vigia.h"
#include <string.h>

static struct {
    int linha;
    uint32_t ms, inicio_us, conta;     /* ms vem do relógio, não das voltas do laço */
    uint8_t passo, c;
    bool pol, fim, sat, apagou, rajada;
    uint32_t proximo_us;
} t;

static void zera_ms(void) { t.inicio_us = placa_us(); t.ms = 0; }
void autoteste_comeca(void) { memset(&t, 0, sizeof t); }
uint8_t autoteste_passo(void) { return t.passo; }

/* Sequência com esperas, sem bloquear o laço: cada ESPERA devolve o controle e continua na mesma linha depois. */
#define ESPERA(tempo) do { zera_ms(); t.linha = __LINE__; return M_NENHUM; case __LINE__: if (t.ms < (tempo)) return M_NENHUM; } while (0)
#define ATE(cond, tempo, erro) do { zera_ms(); t.linha = __LINE__; return M_NENHUM; case __LINE__: \
        if (!(cond)) { if (t.ms >= (tempo)) return (erro); return M_NENHUM; } } while (0)
#define PAUSA do { t.linha = __LINE__; return M_NENHUM; case __LINE__:; } while (0)
/* enquanto o tempo corre, a condição tem de valer sempre */
#define MANTEM(cond, tempo, erro) do { zera_ms(); t.linha = __LINE__; return M_NENHUM; case __LINE__: \
        if (!(cond)) return (erro); \
        if (t.ms < (tempo)) return M_NENHUM; } while (0)

static bool pulso(uint16_t us, bool pol)
{
    pulso_t p = { .canal = t.c, .pol = pol, .duas = false, .fase_us = us, .intervalo_us = 0, .inicio_us = placa_us() + 200u };
    t.fim = t.sat = false;
    return placa_pulso(&p);
}

void autoteste_agenda(void)
{
    pulso_fim_t r;
    if (placa_pulso_fim(&r)) { t.fim = true; t.sat = r.saturou[0]; if (t.rajada && r.saturou[0]) t.conta++; }
    if (!t.rajada || !placa_pulso_livre()) return;
    uint32_t agora = placa_us();
    if ((int32_t)(t.proximo_us - agora) < 150) t.proximo_us = agora + 150u;
    pulso_t p = { .canal = t.c, .pol = false, .duas = false, .fase_us = 500, .intervalo_us = 0, .inicio_us = t.proximo_us };
    if (placa_pulso(&p)) t.proximo_us += 1250u;
}

motivo_t autoteste_1ms(const leitura_t *l, uint8_t *canal)
{
    bool desligada = l->sai_mv < SAI_ZERO_MV;
    t.ms = (placa_us() - t.inicio_us) / 1000u;
    *canal = t.passo >= 5 ? t.c : 0xFF;
    switch (t.linha) {
    case 0:
        t.passo = 1;
        energia_desliga();
        ESPERA(ARMAR_REPOUSO_MS);
        MANTEM(desligada, 20, M_T1_CHAVE);

        t.passo = 2;
        energia_manual(BATE_OSCILA, false);
        MANTEM(desligada, 200, M_T2_ARMAR);

        t.passo = 3;
        energia_manual(BATE_FIXO, false);
        ESPERA(300);
        energia_manual(BATE_FIXO, true);
        MANTEM(desligada, 50, M_T3_BATE);
        energia_desliga();

        t.passo = 4;
        ATE(l->par_mv < 500, 60000, M_SEM_PARADA_NO_TESTE);
        for (zera_ms(), t.conta = 0; t.conta < 300; ) {          /* soltou: 300 ms seguidos, sem contar o repique do contato */
            PAUSA;
            if (t.ms >= 60000) return M_SEM_PARADA_NO_TESTE;
            t.conta = l->par_mv > PAR_MIN_MV ? t.conta + 1 : 0;
        }

        for (t.c = 0; t.c < CANAIS; t.c++) {
            t.passo = 5;
            energia_liga();
            ATE(energia_armada(), 1000, M_T5_SAUDE);
            ATE(l->saude[t.c], SAUDE_FALTA_MS, M_T5_SAUDE);
            ATE(vigia_saude_firme(), SAUDE_FALTA_MS + SAUDE_FIRME_MS, M_T5_SAUDE);
            if (l->saturou[t.c] || l->eco[t.c]) return M_T5_AVISOS;

            t.passo = 6;
            placa_pedido(t.c, 4000);
            ESPERA(50);
            for (t.conta = 0, zera_ms(); t.ms < 100; ) {
                PAUSA;
                if (l->eco_bordas & (1u << t.c)) t.conta++;
            }
            if (t.conta < 50) return M_T6_ECO;
            for (t.pol = true; ; t.pol = false) {
                if (!pulso(400, t.pol)) return M_PULSO;
                ESPERA(20);
                if (!t.fim) return M_PULSO;
                if (!t.sat) return M_T6_SATUROU;
                if (!t.pol) break;
            }

            t.passo = 7;
            placa_pedido(t.c, 0);
            ESPERA(150);
            if (l->eco[t.c] || l->saturou[t.c]) return M_T7_AVISOS;
            leitor_prova(t.c);                                   /* com LIGA aceso e sem corrente pedida, a luz do opto tem de apagar: se sobra, a peça que separa o leitor está em curto */
            ESPERA(PROVA_MS);
            if (!pulso(400, true)) return M_PULSO;
            ESPERA(20);
            if (!t.fim) return M_PULSO;
            if (leitor_provou() < LEITOR_APAGADO) return M_T7_LEITOR;
            vigia_ignora_saude((uint8_t)(1u << t.c));
            t.conta = 0; t.proximo_us = placa_us() + 300u; t.rajada = true;
            MANTEM(l->saude[t.c], 60, M_T7_REPETICAO);          /* cedo demais também é defeito */
            ATE(!l->saude[t.c], 110, M_T7_REPETICAO);
            t.rajada = false;
            placa_pulso_corta();
            if (t.conta || l->eco[t.c]) return M_T7_AVISOS;
            energia_desliga();

            t.passo = 8;
            energia_liga();
            ATE(energia_armada(), 1000, M_T5_SAUDE);
            ATE(vigia_saude_firme(), SAUDE_FALTA_MS + SAUDE_FIRME_MS, M_T5_SAUDE);
            vigia_ignora_saude((uint8_t)(1u << t.c));
            if (!pulso(TESTE_FASE_MAX_US, false)) return M_PULSO;
            for (zera_ms(), t.apagou = false; t.ms < 14; ) {     /* 0,2 + 1,5 ms de pulso, mais 10 ms e folga */
                PAUSA;
                if (!l->saude[t.c]) t.apagou = true;
            }
            if (!t.fim) return M_PULSO;
            if (t.sat) return M_T8_AVISOS;
            if (!t.apagou) return M_T8_FASE;
            if (l->saude[t.c]) return M_T8_TRAVA;
            energia_desliga();

            t.passo = 9;
            energia_liga();
            ATE(energia_armada(), 1000, M_T9_SAUDE);
            ATE(vigia_saude_firme(), SAUDE_FALTA_MS + SAUDE_FIRME_MS, M_T9_SAUDE);
            energia_desliga();
        }
        *canal = 0xFF;                                           /* passou: o motivo não é de canal nenhum */
        return M_TESTE_OK;
    default:
        return M_PULSO;
    }
}
