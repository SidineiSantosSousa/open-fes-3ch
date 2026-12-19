/* Regras que valem enquanto as ilhas têm energia. */
#ifndef VIGIA_H
#define VIGIA_H
#include "falhas.h"
#include "placa.h"
typedef struct { motivo_t motivo; uint8_t canal; } alarme_t;      /* canal 0xFF: não é de um canal */
void vigia_inicia(void);                                          /* a cada nova subida de ARMAR */
void vigia_ignora_saude(uint8_t mascara);                         /* passos 7 e 8 do teste de partida */
alarme_t vigia_1ms(const leitura_t *l, uint32_t ms_armada, int32_t desvio_dif_mv);
bool vigia_apagou(const leitura_t *l);                            /* algum canal já acendeu e agora está apagado, com os 5 V normais */
bool vigia_canal_firme(uint8_t canal);                            /* SAUDE acesa há SAUDE_FIRME_MS: só assim LIGA pode acender */
bool vigia_saude_firme(void);                                     /* as três acesas há SAUDE_FIRME_MS */
/* Confere se o pedido chega à ilha. Só julga pedido zero ou de 20% a 80%. */
alarme_t vigia_eco_1ms(const leitura_t *l, uint8_t canal, uint16_t fracao);
#endif
