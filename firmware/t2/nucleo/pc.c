#include "pc.h"
#include "linha.h"
#include "placa.h"
#include "protocolo.h"
#include <string.h>

static linha_t l;

void pc_inicia(void) { memset(&l, 0, sizeof l); placa_pc_liga(); }

bool pc_le(void)
{
    if (!linha_le(&l, placa_pc_recebe)) return false;
    uint8_t d[QUADRO_MAX];
    size_t n = linha_abre(&l, d);
    if (n) protocolo_recebe(VIA_PC, d, n);
    return true;
}

bool pc_envia(const uint8_t *d, size_t n)
{
    uint8_t t[LINHA_MAX];
    return n <= QUADRO_MAX && placa_pc_envia(t, linha_monta(d, n, t));
}
