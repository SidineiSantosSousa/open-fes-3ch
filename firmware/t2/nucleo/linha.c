#include "linha.h"
#include <string.h>

static const char B64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

bool linha_le(linha_t *l, int (*recebe)(void))
{
    int c;
    while ((c = recebe()) >= 0) {
        if (c == '\r' || c == '\n') {
            bool boa = l->n && !l->longa;
            l->t[l->n] = 0;
            l->n = 0; l->longa = false;
            if (boa) return true;
        } else if (l->n < sizeof l->t - 1) l->t[l->n++] = c ? (char)c : '?';
        else l->longa = true;
    }
    return false;
}

static int valor(char c)        /* conta direta: procurar na tabela atrasava o laço e perdia pulsos */
{
    if (c >= 'a' && c <= 'z') return c - 'a' + 26;
    if (c >= 'A' && c <= 'Z') return c - 'A';
    if (c >= '0' && c <= '9') return c - '0' + 52;
    return c == '-' ? 62 : c == '_' ? 63 : -1;
}

size_t linha_abre(const linha_t *l, uint8_t d[QUADRO_MAX])
{
    const char *t = strrchr(l->t, '~');
    uint32_t acc = 0; unsigned bits = 0; size_t k = 0;
    if (!t) return 0;
    while (*++t) {
        int v = valor(*t);
        if (v < 0) return 0;
        acc = acc << 6 | (uint32_t)v; bits += 6;
        if (bits >= 8) { bits -= 8; if (k == QUADRO_MAX) return 0; d[k++] = (uint8_t)(acc >> bits); }
    }
    return k;
}

size_t linha_monta(const uint8_t *d, size_t n, uint8_t t[LINHA_MAX])
{
    size_t k = 0;
    uint32_t acc = 0; unsigned bits = 0;
    t[k++] = '~';
    for (size_t i = 0; i < n; i++) {
        acc = acc << 8 | d[i]; bits += 8;
        while (bits >= 6) { bits -= 6; t[k++] = (uint8_t)B64[acc >> bits & 63u]; }
    }
    if (bits) t[k++] = (uint8_t)B64[acc << (6 - bits) & 63u];
    t[k++] = '\n';
    return k;
}
