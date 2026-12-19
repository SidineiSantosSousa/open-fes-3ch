#include "memoria.h"
#include "cifra.h"
#include "placa.h"
#include <string.h>

/* página da chave: "FES1", id de 8, chave de 16, crc16 dos 28 bytes. Gravada por ferramentas/gera_chave.py */
bool memoria_identidade(identidade_t *d)
{
    const uint8_t *p = placa_pagina(PAG_CHAVE);
    uint16_t c = crc16(p, 28);
    if (memcmp(p, "FES1", 4) || p[28] != (uint8_t)c || p[29] != (uint8_t)(c >> 8)) return false;
    memcpy(d->id, p + 4, 8);
    memcpy(d->chave, p + 12, 16);
    return true;
}

/* Ajustes e contagem de partidas usam duas páginas alternadas cada: só se apaga a página que não guarda o registro
   mais novo, então faltar energia em qualquer ponto não perde o que já valia. */
enum { REG = 16, MARCA = 0xA5 };
static bool vazio(const uint8_t *p, unsigned n) { while (n--) if (*p++ != 0xFF) return false; return true; }

/* onde cabe um registro novo: depois do último da página atual, ou no começo da outra */
static const uint8_t *vaga(uint8_t *pag, uint8_t a, uint8_t b, unsigned reg, unsigned *onde)
{
    const uint8_t *p = placa_pagina(*pag);
    for (*onde = PAGINA_BYTES; *onde > 0 && vazio(p + *onde - reg, reg); ) *onde -= reg;
    if (*onde < PAGINA_BYTES) return p;
    *pag = *pag == a ? b : a;
    *onde = 0;
    return placa_pagina_apaga(*pag) ? placa_pagina(*pag) : 0;
}

/* ajuste: marca, tem_app, desvio de 2, celular de 8, número de ordem de 2, crc de 2 */
static bool reg_ok(const uint8_t *r)
{
    uint16_t c = crc16(r, 14);
    return r[0] == MARCA && r[14] == (uint8_t)c && r[15] == (uint8_t)(c >> 8);
}

static const uint8_t *ultimo_ajuste(uint8_t *pag, uint16_t *ordem)
{
    static const uint8_t PAGS[2] = { PAG_AJUSTES_A, PAG_AJUSTES_B };
    const uint8_t *melhor = 0;
    *pag = PAG_AJUSTES_A; *ordem = 0;
    for (unsigned q = 0; q < 2; q++) {
        const uint8_t *p = placa_pagina(PAGS[q]);
        for (unsigned i = 0; i < PAGINA_BYTES; i += REG) {
            uint16_t n = (uint16_t)(p[i + 12] | p[i + 13] << 8);
            if (reg_ok(p + i) && n > *ordem) { melhor = p + i; *ordem = n; *pag = PAGS[q]; }
        }
    }
    return melhor;
}

void memoria_ajuste(ajuste_t *a)
{
    uint8_t pag; uint16_t ordem;
    const uint8_t *r = ultimo_ajuste(&pag, &ordem);
    memset(a, 0, sizeof *a);
    if (!r) return;
    a->tem_app = r[1] == 1;
    a->desvio_dif_mv = (int16_t)(r[2] | r[3] << 8);
    memcpy(a->app, r + 4, 8);
}

bool memoria_guarda_ajuste(const ajuste_t *a)
{
    uint8_t pag; uint16_t ordem; unsigned i;
    (void)ultimo_ajuste(&pag, &ordem);
    if (ordem == 0xFFFF) return false;
    ordem++;
    uint8_t r[REG] = { MARCA, a->tem_app ? 1 : 0, (uint8_t)a->desvio_dif_mv, (uint8_t)((uint16_t)a->desvio_dif_mv >> 8) };
    memcpy(r + 4, a->app, 8);
    r[12] = (uint8_t)ordem; r[13] = (uint8_t)(ordem >> 8);
    uint16_t c = crc16(r, 14);
    r[14] = (uint8_t)c; r[15] = (uint8_t)(c >> 8);
    const uint8_t *p = vaga(&pag, PAG_AJUSTES_A, PAG_AJUSTES_B, REG, &i);
    return p && placa_pagina_grava(pag, (uint16_t)i, r, REG) && !memcmp(p + i, r, REG);
}

/* Partidas: registros de 8 bytes, número e seu complemento. O primeiro vem de gera_chave.py, sorteado.
   Registro estragado conta como usado. Sem nenhum registro, devolve 0: sem número novo não há sessão. */
static uint32_t le32(const uint8_t *p) { return (uint32_t)p[0] | (uint32_t)p[1] << 8 | (uint32_t)p[2] << 16 | (uint32_t)p[3] << 24; }

uint32_t memoria_partida(void)
{
    uint32_t maior = 0, ruins = 0;
    uint8_t pag = PAG_CONTA_A;
    for (uint8_t q = PAG_CONTA_A; q <= PAG_CONTA_B; q++) {
        const uint8_t *p = placa_pagina(q);
        for (unsigned i = 0; i < PAGINA_BYTES; i += 8) {
            uint32_t n = le32(p + i);
            if (n == ~le32(p + i + 4)) { if (n > maior) { maior = n; pag = q; } }
            else if (!vazio(p + i, 8)) ruins++;
        }
    }
    if (!maior || maior > UINT32_MAX - 300u) return 0;
    uint32_t n = maior + ruins + 1;
    unsigned i;
    const uint8_t *p = vaga(&pag, PAG_CONTA_A, PAG_CONTA_B, 8, &i);
    uint8_t r[8];
    for (unsigned k = 0; k < 4; k++) { r[k] = (uint8_t)(n >> (8 * k)); r[k + 4] = (uint8_t)~r[k]; }
    if (!p || !placa_pagina_grava(pag, (uint16_t)i, r, 8) || memcmp(p + i, r, 8)) return 0;
    return n;
}
