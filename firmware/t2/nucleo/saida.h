/* Programa de estímulo: rampas, sequência entre canais, agenda dos pulsos e contato do eletrodo. */
#ifndef SAIDA_H
#define SAIDA_H
#include <stdbool.h>
#include <stdint.h>
#include "ajustes.h"

typedef struct {
    bool     ativo;
    uint8_t  area_cm2;                                   /* área de um eletrodo; sem ela não arma */
    uint16_t fase_us;                                    /* cada uma das duas fases */
    uint16_t inicio_ds, subida_ds, firme_ds, descida_ds; /* décimos de segundo, dentro do ciclo */
} canal_prog_t;

typedef struct {
    uint8_t  freq_hz, intervalo_us;
    uint16_t ciclo_ds;                                   /* ligado mais repouso; todos os canais seguem o mesmo ciclo */
    uint16_t sessao_s;
    canal_prog_t canal[CANAIS];
} programa_t;

enum { P_OK, P_FREQ, P_INTERVALO, P_CICLO, P_SESSAO, P_NENHUM_CANAL, P_FASE, P_TRABALHO, P_TEMPOS, P_AREA };
uint8_t programa_erro(const programa_t *p, uint8_t *canal);       /* P_OK ou o que está fora da faixa */
uint32_t canal_teto_ua(const canal_prog_t *c);                    /* corrente máxima aceita, pela carga por fase */

typedef struct { uint32_t alvo_ua, agora_ua; bool saturado, sem_contato, no_tempo; } canal_estado_t;

typedef enum { C_OK, C_CANAL, C_FAIXA, C_PASSO, C_SATURADO, C_TERMINANDO } corrente_resp_t;

void saida_inicia(void);
void saida_comeca(const programa_t *p);                           /* todas as correntes em zero */
void saida_para(void);
void saida_termina(void);                                         /* rampa de descida e fim */
corrente_resp_t saida_corrente(uint8_t canal, uint32_t ua);
bool saida_1ms(void);                                             /* verdadeiro: acabou a sessão, já sem pulsos */
void saida_agenda(void);                                          /* a cada passo do laço */
bool saida_defeito(void);                                         /* pulsos incompletos seguidos */
canal_estado_t saida_canal(uint8_t canal);
uint16_t saida_fracao(uint8_t canal);                             /* pedido enviado agora, 0 a 10000 */
uint16_t saida_resta_s(void);
uint32_t saida_pulsos(void), saida_perdidos(void);
uint16_t fracao_do_pedido(uint32_t ua);
#endif
