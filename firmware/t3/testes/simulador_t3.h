/* A placa T3 de mentira: a da T2, sem mudança, mais o leitor do músculo e uma pessoa ligada nele.
   O sinal é ruído com a força pedida, mais a rede elétrica, visto por um opto igual ao do circuito. Não imita a forma de um músculo de verdade. */
#ifndef SIMULADOR_T3_H
#define SIMULADOR_T3_H
#include "simulador.h"
#include "leitor.h"

typedef struct {
    double repouso_uv[3], forca_uv[3];         /* sinal do músculo parado, e a força que a pessoa faz agora; eficazes, na pele */
    double rede_uv[3];                         /* 60 Hz. Com o eletrodo solto (M.ohms em zero) entram 500 uV */
    double rede_hz;
    double luz_v[3];                           /* quanto a luz parada do opto baixa o pino: 0,37 V na peça típica */
    double obedece_uv[3];                      /* a pessoa segue o aprendizado sozinha, com esta força; 0: não segue */
    double demora_ms;                          /* quanto ela demora a começar e a soltar */
    bool morto[3], curto[3];                   /* leitor sem resposta; peça que separa o leitor do aviso, em curto */
    uint32_t aberturas, leituras, perdas;
    uint32_t sorte;                            /* semente do ruído */
    bool exato;                                /* no lugar do ruído, 90 Hz com a força pedida, que muda na hora: a placa tem de achar o mesmo nível */
} pessoa_t;
extern pessoa_t G;
void sim_pessoa(void);                         /* a pessoa padrão: repouso de 1 uV, sem força, 60 uV de rede */
bool sim_leitor_aberto(void);
#endif
