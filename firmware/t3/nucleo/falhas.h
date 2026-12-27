/* Motivos de parada. O número vai no protocolo: não mudar os que já existem, só acrescentar. */
#ifndef FALHAS_H
#define FALHAS_H
typedef enum {
    M_NENHUM = 0,
    /* paradas comuns: volta para a espera */
    M_PEDIDO_APP = 1, M_FIM_SESSAO = 2, M_PARADA_FISICA = 3, M_SEM_COMUNICACAO = 4, M_ARMADO_SEM_USO = 5, M_TESTE_OK = 6, M_SEM_PARADA_NO_TESTE = 7,
    M_PEDIDO_PC = 8, M_SEM_PC = 9,          /* o mesmo que 1 e 4, com o PC no lugar do celular */
    /* falhas: travam até a pessoa reconhecer, e o teste de partida tem de ser refeito */
    M_PAR_ALTA = 20, M_SOBRECARGA = 21, M_SOBRECARGA_DIF = 22, M_SEM_SAUDE = 23, M_TRAVA_CANAL = 24, M_LACO_ATRASADO = 25, M_ECO = 26, M_PULSO = 27, M_CHAVE_LIGADA = 28,
    M_CRISTAL = 29,
    /* teste de partida, com o número do passo em regras-do-programa.md */
    M_T1_CHAVE = 41, M_T2_ARMAR = 42, M_T3_BATE = 43, M_T4_PARADA = 44, M_T5_SAUDE = 45, M_T5_AVISOS = 46, M_T6_ECO = 47, M_T6_SATUROU = 48,
    M_T7_AVISOS = 49, M_T7_REPETICAO = 50, M_T8_FASE = 51, M_T8_TRAVA = 52, M_T8_AVISOS = 53, M_T9_SAUDE = 54,
    M_T7_LEITOR = 55                        /* T3: a peça que separa o leitor do músculo do aviso SATUROU não abriu */
} motivo_t;
#define E_FALHA(m) ((m) >= 20)
#endif
