/* Registradores do STM32F030C8 usados aqui, escritos para este projeto a partir do RM0360, do DS9773 e dos nomes da ST.
   Só entra o que o programa usa. Conferência: ver README.md desta pasta de firmware. */
#ifndef STM32F030_H
#define STM32F030_H
#include <stdint.h>
typedef volatile uint32_t reg_t;

typedef struct { reg_t CR, CFGR, CIR, APB2RSTR, APB1RSTR, AHBENR, APB2ENR, APB1ENR, BDCR, CSR, AHBRSTR, CFGR2, CFGR3, CR2; } rcc_t;
typedef struct { reg_t ACR, KEYR, OPTKEYR, SR, CR, AR, r18, OBR, WRPR; } flash_t;
typedef struct { reg_t MODER, OTYPER, OSPEEDR, PUPDR, IDR, ODR, BSRR, LCKR, AFRL, AFRH, BRR; } gpio_t;
typedef struct { reg_t IMR, EMR, RTSR, FTSR, SWIER, PR; } exti_t;
typedef struct { reg_t KR, PR, RLR, SR, WINR; } iwdg_t;
typedef struct { reg_t CR1, CR2, SMCR, DIER, SR, EGR, CCMR1, CCMR2, CCER, CNT, PSC, ARR, RCR, CCR1, CCR2, CCR3, CCR4, BDTR; } tim_t;
typedef struct { reg_t ISR, IER, CR, CFGR1, CFGR2, SMPR, r18, r1c, TR, r24, CHSELR, r2c[5], DR; } adc_t;
typedef struct { reg_t CR1, CR2, CR3, BRR, r10, RTOR, RQR, ISR, ICR, RDR, TDR; } usart_t;
typedef struct { reg_t CTRL, LOAD, VAL, CALIB; } systick_t;

_Static_assert(sizeof(rcc_t) == 0x38 && sizeof(flash_t) == 0x24 && sizeof(gpio_t) == 0x2C, "mapa");
_Static_assert(sizeof(tim_t) == 0x48 && sizeof(adc_t) == 0x44 && sizeof(usart_t) == 0x2C, "mapa");

#define TIM3    ((tim_t *)0x40000400u)
#define IWDG    ((iwdg_t *)0x40003000u)
#define USART2  ((usart_t *)0x40004400u)
#define SYSCFG_EXTICR4 (*(reg_t *)0x40010014u)     /* de que porta vêm as linhas 12 a 15 do EXTI */
#define EXTI    ((exti_t *)0x40010400u)
#define ADC     ((adc_t *)0x40012400u)
#define ADC_CCR (*(reg_t *)0x40012708u)
#define TIM1    ((tim_t *)0x40012C00u)
#define USART1  ((usart_t *)0x40013800u)
#define TIM16   ((tim_t *)0x40014400u)
#define RCC     ((rcc_t *)0x40021000u)
#define FLASH   ((flash_t *)0x40022000u)
#define GPIOA   ((gpio_t *)0x48000000u)
#define GPIOB   ((gpio_t *)0x48000400u)
#define GPIOC   ((gpio_t *)0x48000800u)
#define SYSTICK ((systick_t *)0xE000E010u)
#define NVIC_ISER (*(reg_t *)0xE000E100u)
#define NVIC_IPR  ((reg_t *)0xE000E400u)
#define SCB_ICSR  (*(reg_t *)0xE000ED04u)
#define SCB_SHPR3 (*(reg_t *)0xE000ED20u)
#define VREFINT_CAL (*(const volatile uint16_t *)0x1FFFF7BAu)

enum { IRQ_TIM1_UP = 13, IRQ_TIM1_CC = 14, IRQ_USART1 = 27, IRQ_USART2 = 28 };
#define BIT(n) (1u << (n))
static inline void trava(void)  { __asm volatile("cpsid i" ::: "memory"); }
static inline void solta(void)  { __asm volatile("cpsie i" ::: "memory"); }
#endif
