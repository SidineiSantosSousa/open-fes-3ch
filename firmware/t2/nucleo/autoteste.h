/* Teste de partida: passos 1 a 9 de regras-do-programa.md. Sem nada ligado nas saídas. */
#ifndef AUTOTESTE_H
#define AUTOTESTE_H
#include "falhas.h"
#include "placa.h"
void autoteste_comeca(void);
motivo_t autoteste_1ms(const leitura_t *l, uint8_t *canal);   /* M_NENHUM: em curso; M_TESTE_OK; outro: falhou */
void autoteste_agenda(void);                                  /* a cada passo do laço */
uint8_t autoteste_passo(void);                                /* 1 a 9; no 4 o app pede para apertar e soltar a parada */
#endif
