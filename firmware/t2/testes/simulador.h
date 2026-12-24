/* Placa T2 de mentira, para o computador. Segue hardware/placa-t2/regras-do-programa.md e circuito.md, não o programa.
   Modelo simples: tempos e limiares dos cortes, sem a forma elétrica dos pulsos. */
#ifndef SIMULADOR_H
#define SIMULADOR_H
#include "placa.h"
#include "ajustes.h"

typedef struct {
    /* defeitos */
    bool q1_curto, q2_curto, q3_curto, parada_soldada;
    bool saude_morta[3], sem_repeticao[3], sem_fase[3], sem_trava[3], eco_morto[3], eco_preso[3], satura_morto[3], satura_preso[3];
    bool corte_morto[3][2];                    /* corte do capacitor que não age: [canal][0 com POL aceso, 1 com POL apagado] */
    double cap_uf[3];                          /* 0: os 30 uF do projeto; negativo: capacitor em curto */
    int pol_preso[3];                          /* 1: POL sempre aceso; 2: sempre apagado */
    uint32_t corta_corrente_ua[3];             /* defeito: o canal trava ao entregar esta corrente; 0 desliga */
    int32_t par_mv, queda_mv, vin_mv;          /* linha de 5 V, queda na chave, entrada */
    uint32_t pisca_ms[3]; bool saude_tremula;   /* SAUDE apaga por um instante e volta */
    int apaga_saude;                           /* 1 a 3: dispara a trava desse canal */
    uint32_t sem_segunda;                      /* quantos dos próximos pulsos acabam sem a segunda fase */
    cristal_t cristal;                         /* como o cristal se saiu na partida; vale a partir de sim_reinicia */
    /* mundo */
    bool parada_apertada, botao_parear;
    uint32_t ohms[3];                          /* 0: eletrodo solto */
    /* memória */
    uint8_t pagina[PAGINAS][PAGINA_BYTES];
    int falta_energia;                         /* -1: nunca; n: acaba na n-ésima operação de memória */
    bool sem_energia;
    /* rádio */
    bool radio_mudo;
    /* medidas e infrações */
    uint32_t us, pulsos[3], ma_x10[3];         /* última corrente entregue, em décimos de mA */
    bool ilhas, liga[3];
    uint32_t infracoes; char primeira[160];
    uint32_t armadas, pulsos_teste, armar_sem_bate;
    bool bancada;                              /* programa de bancada: pulso de uma fase segue as mesmas regras dos outros */
    bool luz;
    uint32_t ma_pico_x10;
    double vc[3], vc_max;                      /* tensão nos capacitores de bloqueio; sobrevive sem energia */
    double carga[3];                           /* soma algébrica, em uC */
} mundo_t;
extern mundo_t M;

extern uint32_t sim_relogio;                   /* quanto o relógio da placa está à frente do da simulação: para testar a virada de 32 bits */
void sim_zera(void);                           /* placa nova, com chave gravada */
void sim_reinicia(void);                       /* tira e põe a energia; a memória fica */
void sim_guarda_com_falta(int16_t desvio, int operacoes);   /* grava ajuste e corta a energia no meio */
void sim_anda(uint32_t ms);                    /* roda o programa e a placa */
void sim_meio(void);                           /* só meio milissegundo: uma volta do laço principal */
void sim_atrasa(uint32_t ms);                  /* o laço principal trava por este tempo */
void sim_cristal_para(cristal_t depois);       /* o cristal para agora: tudo apaga e, 100 ms depois, o cão reinicia o programa */
void sim_infracao(const char *f, ...);

/* outro lado do rádio */
void sim_celular_conecta(void);
void sim_celular_solta(void);
void sim_queda_grudada(void);                  /* cai no meio de um quadro, sem quebra de linha antes do aviso */
bool sim_celular_conectado(void);
void sim_celular_escreve(const char *t, size_t n);
extern void (*sim_celular_recebe)(char c);

/* outro lado do cabo do PC */
void sim_pc_escreve(const char *t, size_t n);
extern void (*sim_pc_recebe)(char c);
#endif
