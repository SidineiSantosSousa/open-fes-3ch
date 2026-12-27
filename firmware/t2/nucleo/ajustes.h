/* Todos os números do programa da placa T2, num lugar só.
   [R] vem de hardware/placa-t2/regras-do-programa.md. [P] é proposta do projeto, a confirmar na bancada.
   Nada aqui é valor de tratamento. Os tetos de 100 mA e 40 V cabem ao circuito,
   não a este programa, e ainda não estão provados. */
#ifndef AJUSTES_H
#define AJUSTES_H

#define CANAIS 3u

/* relógio */
#define CRISTAL_ESPERA_MS  100u      /* [P] decisão de projeto: 50 vezes os 2 ms típicos da folha do STM32 (DS9773, tabela 33), que não dá máximo */

/* pulso */
#define FASE_MIN_US        120u      /* [P] simulado: abaixo disto o opto não mostra SATUROU a tempo */
#define FASE_MAX_US        500u      /* [R] o circuito corta entre 0,68 e 0,97 ms */
#define INTERVALO_MIN_US   80u       /* [R] 20 us, troca POL, 40 us; mínimo de 60 */
#define INTERVALO_MAX_US   200u
#define POL_ESPERA_US      20u       /* [R] LIGA apagado antes de trocar POL */
#define POL_FIRME_US       40u       /* [R] POL parado antes de acender LIGA */
#define TRABALHO_MAX_PPM   100000u   /* [R] soma das fases em até 10% do tempo */
#define CARGA_MAX_NC       30000u    /* [P] por fase; 30 uF de bloqueio */
#define FREQ_MAX_HZ        100u
#define TESTE_FASE_MAX_US  1500u     /* [R] só no teste de partida e com pedido zero */

/* corrente pedida: IS = 1,047 x VSET - 0,117 V sobre 33,3 ohm; VSET = fração acesa x 2,5 V (calculado, não medido) */
#define PEDIDO_ESCALA_UA   78525u
#define PEDIDO_DESVIO_UA   3510u
#define CORRENTE_MAX_UA    50000u    /* [P] até aqui o corte de corrente do circuito ainda acompanha o pedido */
#define CORRENTE_MIN_UA    1000u     /* abaixo disto não sai pulso */
#define SUBIDA_UA_POR_MS   5u        /* [P] pedido novo sobe no máximo 5 mA por segundo; descer é na hora */

/* contato do eletrodo, pelo aviso SATUROU [P] */
#define SATUROU_MIN_UA     7000u     /* [R] apagado, só prova contato de 7 a 55 mA; na simulação, com a saída aberta, nunca acende até 3,5 mA e sempre acende de 5 mA em diante. Aceso, vale com qualquer pedido */
#define SATUROU_PULSOS     5u
#define PROVADO_PULSOS     1u        /* [P] pulsos bons seguidos antes de a corrente contar como entregue; com 1 a 3 Hz não dá para esperar mais */

/* programa */
#define CICLO_MAX_DS       3000u     /* 300 s */
#define RAMPA_MAX_DS       100u
#define SESSAO_MAX_S       3600u

/* armar */
#define INICIO_MS          200u      /* [R] tudo parado depois de um reinício */
#define ARMAR_REPOUSO_MS   300u      /* [R] ARMAR em zero antes de nova subida */
#define BOMBA_MS           100u      /* [P] BATE oscilando antes de ARMAR subir */
#define SAUDE_FIRME_MS     55u       /* [R] 50 ms entre SAUDE acender e o primeiro LIGA; 55 cobre o erro do relógio interno */
#define ARMADO_ESPERA_MS   60000u    /* [P] armado sem iniciar: desarma */
#define ARMANDO_MS         1500u     /* [P] não ficou pronto neste tempo: desarma */
#define POS_TRAVA_MS       10000u    /* [R] o capacitor de bloqueio descarrega */

/* vigiar, em mV na linha de 5 V */
#define PAR_MIN_MV         4300      /* [R] 1 leitura */
#define PAR_MAX_MV         5700      /* [R] 10 ms */
#define PAR_MAX_MS         10u
#define SAI_MIN_MV         4100      /* [R] 10 ms, depois de 100 ms */
#define SAI_MIN_MS         10u
#define DIF_MAX_MV         600       /* [R] 20 ms; valor final A DEFINIR em cada placa */
#define DIF_MS             20u
#define CARENCIA_MS        100u
#define SAUDE_FALTA_MS     500u      /* [R] */
#define ATRASO_MAX_MEIOMS  40u       /* [R] 20 ms */
#define SAI_ZERO_MV        300       /* [P] chave desligada */
#define VIN_MIN_MV         10500     /* [P] para poder armar */
#define VIN_MAX_MV         13500     /* [P] */
#define CALIBRA_MAX_MV     150
#define ECO_FIRME_MS       60u       /* [P] espera depois de mudar o pedido */
#define ECO_JANELA_MS      200u      /* [P] */

/* comunicação */
#define VIVO_MS            1500u     /* [P] sem mensagem válida por este tempo: para */
#define ESTADO_MS          250u
#define AVISO_MS           100u      /* [P] no máximo um AVISO pelo cabo neste tempo */
#define PC_PEDE_MS         5000u     /* [P] PC pediu para entrar há menos que isto: PAREAR abre a janela para ele, não para o celular */
#define SEGURA_MS          3000u     /* [P] depois de um PARAR do cabo, tempo sem armar nem testar: cobre 1 s de espera do aplicativo e 1,5 s de idade de uma ordem */
#define PAREAR_SEGURA_MS   3000u     /* [P] apertar PAREAR por 3 s */
#define PAREAR_JANELA_MS   60000u    /* [P] */

#endif
