/* Um quadro binário viaja como linha de texto: '~', base64 com '-' e '_' no lugar de '+' e '/', fim de linha.
   Igual no Bluetooth e no cabo do PC. Os avisos do módulo ("+EVENT:...") não se confundem com os dados,
   e a sequência "+++", que tiraria o módulo do modo transparente, nunca aparece. */
#ifndef LINHA_H
#define LINHA_H
#include "protocolo.h"
#define LINHA_MAX (2u + (QUADRO_MAX * 4u + 2u) / 3u)
typedef struct { char t[140]; uint8_t n; bool longa; } linha_t;
bool linha_le(linha_t *l, int (*recebe)(void));              /* verdadeiro: há uma linha inteira em t */
size_t linha_abre(const linha_t *l, uint8_t d[QUADRO_MAX]);  /* depois do último '~'; 0: não é um quadro */
size_t linha_monta(const uint8_t *d, size_t n, uint8_t t[LINHA_MAX]);
#endif
