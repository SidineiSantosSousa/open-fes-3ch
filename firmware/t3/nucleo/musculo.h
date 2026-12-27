/* Sinal do músculo: a força dele em cada canal, o aprendizado de cada pessoa e a janela de escuta que solta a contração.
   A placa não guarda nada da pessoa: o ponto de disparo aprendido fica no celular ou no PC e volta em cada ordem de escutar, e os números do último
   aprendizado somem quando a sessão fecha.
   O esforço só começa uma contração do programa que a pessoa já iniciou. Nunca mexe na corrente. */
#ifndef MUSCULO_H
#define MUSCULO_H
#include "leitor.h"

/* [C] do circuito da T3 (hardware/placa-t3/circuito.md). [S] escolhido em simulação, ver README.md. [P] proposta do projeto. Nenhum foi medido */
#define QUIETO_MS        500u      /* [C] sem pulsos antes de ler: a sobra do choque já passou, no pior caso simulado */
#define POL_ASSENTA_MS   250u      /* [C] 0,2 s depois de acender POL, mais folga */
#define OPTO_UV          14815u    /* [C] 0,1 uV na entrada quando o sinal vale toda a luz parada do opto. É 1/675 V; de 1/612 a 1/746 conforme a peça */
#define OPTO_MIN         1000u     /* [C] luz parada abaixo disto (0,1 V dos 3,3 V): o leitor não responde. Peça boa dá 0,25 V ou mais */
#define ESCALA_ALTA      32600u    /* [P] leitura no fim da escala: o opto apagou ... */
#define ESCALA_BAIXA     2600u     /* ... ou acendeu tudo (0,26 V) */
#define REDE_MAX_UV      200u      /* [P] A DEFINIR na bancada. 60 Hz na entrada: um fio solto dá de 220 a 1.110 uV, simulado */
#define RELAXA_MAX_MS    8000u     /* [P] tempo para o músculo relaxar depois do toque */
#define RELAXA_NIVEIS    6u        /* [P] níveis baixos seguidos para valer como relaxado: cerca de 0,5 s */
#define GATILHO_MIN      10u       /* 1 uV */
#define GATILHO_MAX      20000u    /* 2 mV: o maior sinal sem cortar */
#define JANELA_MIN_S     3u        /* [P] */
#define JANELA_MAX_S     20u       /* [P] */

#define LEITURA_MS       200u      /* mensagem com o sinal, enquanto lê ... */
#define LEITURA_RESTO_MS 3000u     /* ... e por mais este tempo, para o resultado não se perder */
#define LONGE_MS         4u        /* menor distância entre LEITURA e ESTADO */

/* aprendizado: descanso e esforço, três vezes, de 31 a 45 s ao todo. Depois de um AVC o músculo pode levar uns 5 s para soltar,
   e uns 2 s para começar (fontes no README): por isso o descanso espera, e o esforço dura 5 s */
#define ESFORCOS         3u        /* [P] como em aparelhos à venda; o ponto sai do segundo mais fraco */
#define DESCANSO1_MS     6000u     /* [P] primeiro descanso */
#define DESCANSO_MS      5000u     /* [P] entre os esforços, no mínimo ... */
#define DESCANSO_MAX_MS  12000u    /* [P] ... e até aqui, se o músculo não solta */
#define DEMORA1_MS       2500u     /* [P] o começo do primeiro descanso não conta */
#define CALMO_MS         2500u     /* [P] tempo solto que cada descanso precisa ter no fim; é ele que conta como repouso */
#define SOLTO_X10        15u       /* [P] solto: até 1,5 vez o maior repouso visto antes */
#define ESFORCO_MS       5000u     /* [P] */
#define PERDIDO          90u       /* blocos ruins de 50 ms: já passa de um décimo do aprendizado mais longo, este canal não tem mais como valer */
#define SEPARA_X10       15u       /* [S] o esforço tem de dar pelo menos 1,5 vez o maior repouso ... */
#define DURA_X10         12u       /* [S] ... e ficar em 1,2 vez ou mais por quase meio segundo: um tranco no fio é forte, mas curto */

typedef enum { LE_PARADO, LE_PREPARA, LE_RELAXA, LE_ESCUTA, LE_DESCANSO, LE_ESFORCO } le_fase_t;       /* os números destas três listas vão no protocolo: só acrescentar */
typedef enum { FIM_NENHUM, FIM_CONTRAIU, FIM_TEMPO, FIM_NAO_RELAXOU, FIM_REDE, FIM_ESCALA, FIM_MUDO, FIM_CANCELADO, FIM_APRENDEU, FIM_NAO_APRENDEU } le_fim_t;
typedef enum { Q_NADA, Q_BOM, Q_FRACO, Q_REDE, Q_ESCALA, Q_MUDO } qualidade_t;

#define SEM_NIVEL 0xFFFFu
typedef struct {
    uint16_t nivel;                            /* força do sinal, em 0,1 uV; SEM_NIVEL: ainda não dá para dizer */
    uint16_t rede;                             /* 60 Hz, em uV */
    uint8_t  parada;                           /* tensão parada no pino do leitor, em passos de 20 mV: mostra se o opto é fraco ou forte */
    uint8_t  qualidade;                        /* do último aprendizado, com os três números dele, em 0,1 uV */
    uint16_t repouso, esforco, gatilho;
} le_canal_t;
typedef struct {
    le_fase_t fase;
    le_fim_t fim;                              /* como acabou a última janela ou o último aprendizado */
    uint8_t numero;                            /* quantos fins nesta sessão, para quem lê saber que é outro; depois de 255 volta a 0 */
    uint8_t quais, vez;                        /* canais lidos; esforço atual, de 1 a ESFORCOS */
    uint8_t falta_ds;                          /* décimos de segundo até o fim desta fase; zero no descanso: espera o músculo soltar */
    uint16_t gatilho;                          /* o que vale nesta janela */
    uint8_t levou_ds;                          /* da vez da pessoa até o esforço bastar, em décimos de segundo */
    uint16_t pico;                             /* maior nível desta janela, em 0,1 uV */
    le_canal_t c[CANAIS];
} le_painel_t;

void musculo_inicia(void);                                                              /* ao ligar, e em cada sessão que abre ou fecha: fecha o leitor e esquece tudo */
void musculo_ensina(uint8_t quais);                                                     /* descanso e esforço guiados; acaba sozinho */
void musculo_escuta(uint8_t contrai, uint8_t canal, uint16_t gatilho, uint8_t janela_s);      /* contrai 0: prova sem choque, só diz se o esforço basta */
void musculo_para(le_fim_t porque);                                                     /* fecha na hora; sem nada aberto, não faz nada */
uint8_t musculo_1ms(bool pulsando);                                                     /* canais a contrair agora: no máximo uma vez por janela */
bool musculo_ocupado(void);
const le_painel_t *musculo_painel(void);
#endif
