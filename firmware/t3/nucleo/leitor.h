/* Leitor do sinal do músculo da placa T3: o que o núcleo pede à placa. Implementado em placa/placa_t3.c e em testes/simulador_t3.c.
   O sinal chega pelos pinos de SATUROU, só quando LIGA está apagado, POL está aceso e a ilha não está travada. */
#ifndef LEITOR_H
#define LEITOR_H
#include "ajustes.h"
#include <stdbool.h>
#include <stdint.h>

#define LEITURAS_S     1200u          /* por segundo, em cada canal: uma volta da rede de 60 Hz são 20 leituras certas */
#define LEITURA_CHEIA  32760u         /* cada leitura é a soma de 8 conversões de 12 bits; cheia é a alimentação, sem luz no opto */

bool leitor_abre(uint8_t quais);      /* bit 0: canal 1. Acende POL desses canais e passa os pinos para o conversor. Falso: há pulso em curso.
                                         Aberto, placa_pulso() recusa qualquer pulso */
void leitor_fecha(void);              /* na hora: pinos digitais de novo, POL apagado */
bool leitor_le(uint16_t v[CANAIS]);   /* a próxima leitura guardada; falso: acabaram */
bool leitor_perdeu(void);             /* antes de cada leva de leituras: verdadeiro se o laço atrasou e alguma se perdeu */

/* Teste de partida: acende POL deste canal já, e o próximo pulso dele mede SATUROU como tensão, perto do fim da fase. */
#define PROVA_MS       250u           /* [C] o leitor precisa acordar antes do pulso: com POL aceso só 0,2 ms antes, o defeito não aparece */
#define LEITOR_APAGADO 4013u          /* [C] 98% da alimentação, a confirmar na bancada. Simulado: peça boa 99,6% ou mais; em curto ou com a porta solta, de 82% a 96,6% */
void leitor_prova(uint8_t canal);
uint16_t leitor_provou(void);         /* 0 a 4095, sendo 4095 a alimentação. Zero: não mediu */
#endif
