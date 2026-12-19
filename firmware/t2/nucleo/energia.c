#include "energia.h"
#include "ajustes.h"
#include "placa.h"

static struct {
    enum { PARADA, BOMBA, ARMADA, MANUAL } fase;
    bate_t bate;
    bool nivel, pedida, armar;
    uint32_t ms, baixo_ms;        /* baixo_ms: há quanto tempo ARMAR está em zero */
} e;

static void sinais(bate_t bate, bool armar)
{
    e.bate = bate;
    if (bate != BATE_OSCILA) { e.nivel = bate == BATE_FIXO; placa_bate(e.nivel); }
    e.armar = armar;
    placa_armar(armar);
    if (armar) e.baixo_ms = 0;
}

void energia_inicia(void)
{
    e.fase = PARADA; e.pedida = false; e.ms = 0; e.baixo_ms = 0;
    sinais(BATE_PARADO, false);
}

void energia_liga(void) { if (e.fase == PARADA) e.pedida = true; }

void energia_desliga(void)
{
    placa_pulso_corta();
    placa_armar(false);
    sinais(BATE_PARADO, false);
    for (uint8_t c = 0; c < CANAIS; c++) placa_pedido(c, 0);
    if (e.fase != PARADA) e.ms = 0;
    e.fase = PARADA; e.pedida = false;
}

void energia_manual(bate_t bate, bool armar) { e.fase = MANUAL; e.pedida = false; e.ms = 0; sinais(bate, armar); }

void energia_bate(void)
{
    if (e.bate == BATE_OSCILA) { e.nivel = !e.nivel; placa_bate(e.nivel); }
}

void energia_1ms(void)
{
    if (e.ms < UINT32_MAX) e.ms++;
    if (!e.armar && e.baixo_ms <= ARMAR_REPOUSO_MS) e.baixo_ms++;
    if (e.fase == PARADA && e.pedida && e.ms > ARMAR_REPOUSO_MS) {
        e.fase = BOMBA; e.ms = 0; e.pedida = false;
        sinais(BATE_OSCILA, false);
    } else if (e.fase == BOMBA && e.ms >= BOMBA_MS && e.baixo_ms > ARMAR_REPOUSO_MS) {
        e.fase = ARMADA; e.ms = 0;
        sinais(BATE_OSCILA, true);
    }
}

bool energia_armada(void) { return e.fase == ARMADA; }
bool energia_ligada(void) { return e.fase != PARADA || e.pedida; }
bool energia_bombando(void) { return e.fase == BOMBA; }
uint32_t energia_ms(void) { return e.ms; }
