/* Chave dos 5 V das ilhas: BATE e ARMAR. */
#ifndef ENERGIA_H
#define ENERGIA_H
#include <stdbool.h>
#include <stdint.h>
typedef enum { BATE_PARADO, BATE_OSCILA, BATE_FIXO } bate_t;
void energia_inicia(void);
void energia_liga(void);                        /* pede; espera sozinha os tempos obrigatórios */
void energia_desliga(void);                     /* corta LIGA, baixa ARMAR e para BATE, nesta ordem e na hora */
void energia_manual(bate_t bate, bool armar);   /* só para o teste de partida */
void energia_bate(void);                        /* a cada passo do laço principal, nunca por interrupção */
void energia_1ms(void);
bool energia_armada(void);                      /* ARMAR em um, pelo caminho normal */
bool energia_ligada(void);
bool energia_bombando(void);                /* BATE já oscila, ARMAR ainda em zero há mais de 300 ms */                      /* qualquer coisa diferente de tudo parado */
uint32_t energia_ms(void);                      /* tempo desde a última subida de ARMAR */
#endif
