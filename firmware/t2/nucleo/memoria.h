#ifndef MEMORIA_H
#define MEMORIA_H
#include <stdbool.h>
#include <stdint.h>
typedef struct { uint8_t id[8], chave[16]; } identidade_t;
typedef struct { int16_t desvio_dif_mv; bool tem_app; uint8_t app[8]; } ajuste_t;
bool memoria_identidade(identidade_t *d);      /* falso: aparelho ainda sem chave */
void memoria_ajuste(ajuste_t *a);              /* sem registro válido: zeros, sem celular pareado */
bool memoria_guarda_ajuste(const ajuste_t *a);
uint32_t memoria_partida(void);                /* número desta partida, nunca repetido; 0: memória com defeito */
#endif
