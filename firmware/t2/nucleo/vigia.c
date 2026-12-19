#include "vigia.h"
#include "ajustes.h"
#include <string.h>

/* Tudo é contado pelo relógio, não por voltas: quando o laço atrasa, várias voltas de 1 ms correm juntas. */
typedef struct { uint32_t us; bool vale; } desde_t;
static struct {
    desde_t par_alta, sai_baixa, dif, falta[CANAIS], acesa[CANAIS], eco[CANAIS], eco_ruim[CANAIS];
    uint16_t classe[CANAIS];
    bool ja_acendeu[CANAIS], firme[CANAIS], eco_pronto[CANAIS];
    uint8_t ignora;
} v;

void vigia_inicia(void) { memset(&v, 0, sizeof v); }
void vigia_ignora_saude(uint8_t m) { v.ignora = m; }

static uint32_t ha_us(desde_t *t)
{
    uint32_t agora = placa_us();
    if (!t->vale) { t->vale = true; t->us = agora; }
    return agora - t->us;
}

static bool dura(desde_t *t, bool ruim, uint32_t ms)      /* ruim em todas as leituras, por este tempo */
{
    if (!ruim) { t->vale = false; return false; }
    return ha_us(t) + 500u >= ms * 1000u;                 /* meio passo de folga: não espera 1 ms a mais */
}

alarme_t vigia_1ms(const leitura_t *l, uint32_t ms, int32_t desvio)
{
    if (l->par_mv < PAR_MIN_MV) return (alarme_t){M_PARADA_FISICA, 0xFF};
    if (dura(&v.par_alta, l->par_mv > PAR_MAX_MV, PAR_MAX_MS)) return (alarme_t){M_PAR_ALTA, 0xFF};
    bool carencia = ms <= CARENCIA_MS;
    if (dura(&v.sai_baixa, !carencia && l->sai_mv < SAI_MIN_MV, SAI_MIN_MS)) return (alarme_t){M_SOBRECARGA, 0xFF};
    if (dura(&v.dif, !carencia && l->par_mv - l->sai_mv - desvio > DIF_MAX_MV, DIF_MS)) return (alarme_t){M_SOBRECARGA_DIF, 0xFF};
    for (uint8_t c = 0; c < CANAIS; c++) {
        if (l->saude[c]) {
            v.falta[c].vale = false; v.ja_acendeu[c] = true;
            if (ha_us(&v.acesa[c]) >= SAUDE_FIRME_MS * 1000u) v.firme[c] = true;
            continue;
        }
        v.acesa[c].vale = v.firme[c] = false;
        if (v.ignora & (1u << c)) { v.falta[c].vale = false; continue; }
        /* apagou com as tensões normais: foi a trava da ilha. Com os 5 V baixos, a regra de sobrecarga responde. */
        if (v.ja_acendeu[c] && l->sai_mv >= SAI_MIN_MV) return (alarme_t){M_TRAVA_CANAL, c};      /* na primeira leitura, mesmo que volte a acender */
        if (dura(&v.falta[c], true, SAUDE_FALTA_MS)) return (alarme_t){M_SEM_SAUDE, c};
    }
    return (alarme_t){M_NENHUM, 0xFF};
}

bool vigia_apagou(const leitura_t *l)
{
    for (uint8_t c = 0; c < CANAIS; c++)
        if (v.ja_acendeu[c] && !l->saude[c] && l->par_mv >= PAR_MIN_MV && l->sai_mv >= SAI_MIN_MV) return true;
    return false;
}

bool vigia_canal_firme(uint8_t c) { return v.firme[c]; }
bool vigia_saude_firme(void)
{
    for (uint8_t c = 0; c < CANAIS; c++) if (!vigia_canal_firme(c)) return false;
    return true;
}

alarme_t vigia_eco_1ms(const leitura_t *l, uint8_t c, uint16_t fracao)
{
    bool zero = fracao == 0, medio = fracao >= 2000 && fracao <= 8000;
    uint16_t classe = zero ? 1 : medio ? 2 : 3;
    if (v.classe[c] != classe) { v.classe[c] = classe; v.eco[c].vale = v.eco_pronto[c] = v.eco_ruim[c].vale = false; }
    if (!v.eco_pronto[c]) { v.eco_pronto[c] = ha_us(&v.eco[c]) >= ECO_FIRME_MS * 1000u; return (alarme_t){M_NENHUM, 0xFF}; }
    bool borda = l->eco_bordas & (1u << c), ruim = zero ? (borda || l->eco[c]) : medio ? !borda : false;
    /* com pedido médio há bordas a cada 1 ms, mas a leitura pode cair entre elas: só conta falta seguida */
    if (dura(&v.eco_ruim[c], ruim, ECO_JANELA_MS)) return (alarme_t){M_ECO, c};
    return (alarme_t){M_NENHUM, 0xFF};
}
