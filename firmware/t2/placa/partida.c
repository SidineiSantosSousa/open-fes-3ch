#include <stdint.h>
extern uint32_t _sidata, _sdata, _edata, _sbss, _ebss, _estack;
int main(void);
void Falha_Handler(void); void NMI_Handler(void); void SysTick_Handler(void); void TIM1_UP_Handler(void); void TIM1_CC_Handler(void); void USART1_Handler(void); void USART2_Handler(void);

void Reset_Handler(void)
{
    const uint32_t *o = &_sidata;
    for (uint32_t *d = &_sdata; d < &_edata; ) *d++ = *o++;
    for (uint32_t *d = &_sbss; d < &_ebss; ) *d++ = 0u;
    (void)main();
    Falha_Handler();
}

#define F (const void *)Falha_Handler
__attribute__((section(".isr_vector"), used))
static const void *const vetores[48] = {
    &_estack, (const void *)Reset_Handler, (const void *)NMI_Handler, F, 0, 0, 0, 0, 0, 0, 0, F, 0, 0, F, (const void *)SysTick_Handler,
    F, F, F, F, F, F, F, F, F, F, F, F, F, (const void *)TIM1_UP_Handler, (const void *)TIM1_CC_Handler, F,
    F, F, F, F, F, F, F, F, F, F, F, (const void *)USART1_Handler, (const void *)USART2_Handler, F, F, F
};
