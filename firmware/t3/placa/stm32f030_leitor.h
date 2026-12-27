/* Registradores a mais que a T3 usa: DMA e TIM15. Tabelas 26 e 35 e capítulos 10, 12 e 17 do RM0360; TIM15 no DS9773, tabela 2. */
#ifndef STM32F030_LEITOR_H
#define STM32F030_LEITOR_H
#include "stm32f030.h"

typedef struct { reg_t CCR, CNDTR, CPAR, CMAR; } dma_canal_t;
_Static_assert(sizeof(dma_canal_t) == 0x10, "mapa");

#define TIM15       ((tim_t *)0x40014000u)
#define DMA_CANAL1  ((dma_canal_t *)0x40020008u)      /* é o do ADC, com SYSCFG_CFGR1 como sai da partida */
#define DMA_IFCR    (*(reg_t *)0x40020004u)
#endif
