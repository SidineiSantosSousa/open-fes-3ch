/* Ponto de entrada do núcleo. O laço principal chama fes_passo a cada meio milissegundo. */
#ifndef FES_H
#define FES_H
#include <stdint.h>
void fes_inicia(void);
void fes_passo(uint32_t meios_ms);     /* quantos meios milissegundos passaram desde a última chamada */
#endif
