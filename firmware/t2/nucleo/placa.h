/* O que o núcleo pede à placa. Implementado em placa/ (STM32) e em testes/simulador.c (computador). */
#ifndef PLACA_H
#define PLACA_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/* Um pulso: uma ou duas fases. O circuito de tempo do STM32 apaga LIGA sozinho no fim de cada fase. */
typedef struct {
    uint8_t  canal;
    bool     pol;             /* estado de POL na primeira fase */
    bool     duas;            /* segunda fase, com POL trocado */
    uint16_t fase_us;
    uint16_t intervalo_us;
    uint32_t inicio_us;       /* instante em que LIGA acende, na escala de placa_us() */
} pulso_t;

typedef struct { uint8_t canal; bool saturou[2]; bool incompleto; } pulso_fim_t;

uint32_t placa_us(void);

/* Cristal do relógio. O valor não muda depois da partida: se o cristal parar, a placa apaga tudo e reinicia o programa. */
typedef enum {
    CRISTAL_BOM,
    CRISTAL_PAROU,            /* parou, o programa reiniciou e ele voltou: é falha a reconhecer */
    CRISTAL_FALTA             /* esta partida segue com o relógio interno, só para avisar: não pode armar nem testar */
} cristal_t;
cristal_t placa_cristal(void);
void placa_cristal_reconhece(void);           /* a pessoa reconheceu a parada: outro reinício não repete o aviso */

bool placa_pulso(const pulso_t *p);           /* falso: ocupado ou tarde demais */
bool placa_pulso_livre(void);
void placa_pulso_corta(void);                 /* apaga LIGA na hora, mesmo no meio da fase */
bool placa_pulso_fim(pulso_fim_t *f);         /* verdadeiro uma vez por pulso terminado */

void placa_pedido(uint8_t canal, uint16_t fracao);   /* 0 a 10000: fração do tempo com CORR aceso */
void placa_bate(bool nivel);
void placa_armar(bool nivel);

typedef struct { int32_t vin_mv, par_mv, sai_mv; bool saude[3], saturou[3], eco[3]; uint8_t eco_bordas; bool parear; } leitura_t;
void placa_le(leitura_t *l);                  /* eco_bordas: um bit por canal, zerado a cada leitura */

void placa_luz_bt(bool acesa);
void placa_radio_energia(bool ligada);        /* desligar também baixa a linha de dados */
bool placa_radio_envia(const uint8_t *d, size_t n);   /* falso: não coube */
int  placa_radio_recebe(void);                /* -1: nada */

void placa_pc_liga(void);                     /* cabo do PC, J5; sem esta chamada a porta fica parada */
bool placa_pc_envia(const uint8_t *d, size_t n);      /* falso: não coube */
int  placa_pc_recebe(void);                   /* -1: nada */

/* memória que sobrevive sem energia. Só usar com tudo desligado: apagar uma página para o programa por cerca de 30 ms. */
#define PAGINA_BYTES 1024u
enum { PAG_AJUSTES_B, PAG_CHAVE, PAG_AJUSTES_A, PAG_CONTA_A, PAG_CONTA_B, PAGINAS };
const uint8_t *placa_pagina(uint8_t pagina);
bool placa_pagina_apaga(uint8_t pagina);
bool placa_pagina_grava(uint8_t pagina, uint16_t onde, const void *d, uint16_t n);   /* onde e n pares */
#endif
