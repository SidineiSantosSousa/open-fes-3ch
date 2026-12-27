/* Estados do aparelho. Nada volta a estimular sozinho: todo começo vem de uma ordem da pessoa. */
#ifndef ESTADO_H
#define ESTADO_H
#include "falhas.h"
#include "placa.h"
#include "saida.h"

typedef enum { ST_INICIO, ST_ESPERA, ST_TESTE, ST_ARMANDO, ST_ARMADO, ST_ATIVO, ST_TERMINANDO, ST_FALHA } estado_t;

/* Respostas às ordens. Os números vão no protocolo. */
typedef enum {
    R_FEITO = 0, R_COMECOU = 1, R_ESTADO = 2, R_FAIXA = 3, R_TRAVADO = 4, R_FALTA_TESTE = 5, R_FALTA_PROGRAMA = 6, R_PARADA_ABERTA = 7,
    R_TENSAO = 8, R_ESPERE = 9, R_SATURADO = 10, R_CANAL = 11, R_MEMORIA = 12, R_CONTADOR = 13, R_FORMATO = 14, R_PASSO = 15, R_VELHA = 16, R_DESCANSO = 17,
    R_SEM_CONTRACAO = 18
} resposta_t;

typedef struct {
    estado_t estado;
    motivo_t motivo;            /* da última parada */
    uint8_t canal, passo_teste;
    bool teste_ok, programa_ok, parada_aberta;
    uint16_t espera_s;          /* tempo até poder armar de novo, depois de uma trava */
    int16_t desvio_mv;          /* correção em uso da diferença PAR menos SAI */
    leitura_t leitura;
} painel_t;

void estado_inicia(void);
void estado_1ms(void);
void estado_agenda(void);
void estado_para(motivo_t m, uint8_t canal);
const painel_t *estado_painel(void);
bool estado_com_energia(void);

resposta_t ordem_testar(void);                              /* a pessoa confirmou: nada ligado nas saídas */
resposta_t ordem_programa(const programa_t *p, uint8_t *campo, uint8_t *canal);
resposta_t ordem_armar(void);
resposta_t ordem_iniciar(void);
resposta_t ordem_corrente(uint8_t canal, uint32_t ua);
resposta_t ordem_disparar(uint8_t quais);                   /* um toque, uma contração */
/* T3: o sinal do músculo. Ver musculo.h */
resposta_t ordem_ensinar(uint8_t quais);                    /* só armado, antes de iniciar: não há pulso. Zero cancela */
resposta_t ordem_escutar(uint8_t contrai, uint8_t canal, uint16_t gatilho, uint8_t janela_s);    /* um toque abre a janela; um esforço solta no máximo uma contração */
resposta_t ordem_parar(motivo_t quem);                      /* M_PEDIDO_APP ou M_PEDIDO_PC */
void estado_segura(uint32_t ms);                             /* sem armar nem testar por este tempo; nunca encurta uma espera maior */
resposta_t ordem_reconhecer(void);
resposta_t ordem_calibrar(int16_t desvio_dif_mv);
const programa_t *estado_programa(void);
#endif
