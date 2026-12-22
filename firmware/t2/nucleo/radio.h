/* Módulo PB-03F com o firmware de comandos da Ai-Thinker. Ao conectar, ele entra sozinho no modo transparente. */
#ifndef RADIO_H
#define RADIO_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
void radio_inicia(void);
bool radio_le(void);                              /* trata no máximo uma linha; verdadeiro: tratou */
void radio_1ms(bool pode_reiniciar);              /* só reinicia o módulo com as ilhas desligadas */
bool radio_envia(const uint8_t *d, size_t n);     /* quadro binário; sai como linha de texto */
bool radio_conectado(void);
#endif
