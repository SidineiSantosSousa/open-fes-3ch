/* Mensagens entre quem comanda (celular pelo Bluetooth ou PC pelo cabo) e o aparelho. Descrição completa em protocolo/README.md. */
#ifndef PROTOCOLO_H
#define PROTOCOLO_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define VERSAO        1u
#define CABECA        7u          /* versão, tipo, contador de 4, tamanho */
#define ASSINATURA    8u
#define DADOS_MAX     56u
#define CURTO         16u         /* maior quadro aceito durante pulsos (o de OLA) */
#define QUADRO_MAX    (CABECA + DADOS_MAX + ASSINATURA + 2u)

typedef enum { VIA_RADIO, VIA_PC } via_t;       /* por onde a mensagem anda */
enum {  /* do aplicativo */
    T_OLA = 1, T_CONFIRMA = 2, T_VIVO = 3, T_TESTAR = 4, T_PROGRAMA = 5, T_ARMAR = 6, T_INICIAR = 7, T_CORRENTE = 8, T_PARAR = 9, T_RECONHECER = 10, T_CALIBRAR = 11,
    T_OLHAR = 12,         /* só pelo cabo, sem assinatura: pede um AVISO */
    T_DISPARAR = 13,      /* programa por toque: começa ou solta uma contração */
    T_ESCUTAR = 14,       /* T3: abre a janela em que o esforço da pessoa começa uma contração */
    T_ENSINAR = 15,       /* T3: descanso e esforço guiados, para achar o ponto de disparo desta pessoa */
        /* do aparelho */
    T_DESAFIO = 0x81, T_RECUSA = 0x82, T_RESPOSTA = 0x90, T_ESTADO = 0x91, T_AVISO = 0x92, T_LEITURA = 0x93 };
enum { RC_SEM_CHAVE = 1, RC_APERTE_PAREAR = 2, RC_OCUPADO = 3, RC_MEMORIA = 4, RC_OUTRO = 5 };   /* dados de T_RECUSA */

void protocolo_inicia(void);
void protocolo_recebe(via_t via, const uint8_t *q, size_t n);
void protocolo_caiu(via_t via);                    /* conexão perdida: não mexe em quem está na outra ligação */
void protocolo_1ms(bool botao_parear);
bool protocolo_sessao(void);                       /* alguém está no comando */
bool protocolo_sessao_de(via_t via);
bool protocolo_janela(void);                       /* pareamento aberto */
#endif
