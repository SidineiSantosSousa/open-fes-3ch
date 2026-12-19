/* Mensagens entre o aplicativo e o aparelho. Descrição completa em protocolo/README.md. */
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

enum {  /* do aplicativo */
    T_OLA = 1, T_CONFIRMA = 2, T_VIVO = 3, T_TESTAR = 4, T_PROGRAMA = 5, T_ARMAR = 6, T_INICIAR = 7, T_CORRENTE = 8, T_PARAR = 9, T_RECONHECER = 10, T_CALIBRAR = 11,
        /* do aparelho */
    T_DESAFIO = 0x81, T_RECUSA = 0x82, T_RESPOSTA = 0x90, T_ESTADO = 0x91 };
enum { RC_SEM_CHAVE = 1, RC_APERTE_PAREAR = 2, RC_OCUPADO = 3, RC_MEMORIA = 4 };   /* dados de T_RECUSA */

void protocolo_inicia(void);
void protocolo_recebe(const uint8_t *q, size_t n);
void protocolo_caiu(void);                         /* conexão perdida */
void protocolo_1ms(bool botao_parear);
bool protocolo_sessao(void);
bool protocolo_janela(void);                       /* pareamento aberto */
#endif
