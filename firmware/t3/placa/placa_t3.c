/* Placa T3: os mesmos pinos da T2, mais o leitor do sinal do músculo, que chega por PA3, PA4 e PA5. Pinos conferidos com hardware/placa-t3.
   Copiada de t2/placa/placa_t2.c. O que muda: o conversor corre sozinho, com TIM15 e DMA, com vigia própria, e as funções de leitor.h. */
#include "placa.h"
#include "ajustes.h"
#include "estado.h"
#include "fes.h"
#include "leitor.h"
#include "stm32f030_leitor.h"
#include <string.h>

/* porta A: 0-1 ECO_1 e 2, 2 TX para o PC, 3-5 SATUROU, 6 VIN, 7 SAI, 8-10 LIGA (TIM1), 11 POL_3, 12 BT_LIGA, 13-14 gravação, 15 RX do PC
   porta B: 0 PAR, 2 PAREAR, 3 ARMAR, 4-5 CORR_1 e 2 (TIM3), 6-7 rádio, 8 CORR_3 (TIM16), 9 BATE, 10 11 14 SAUDE, 12-13 POL_1 e 2, 15 ECO_3
   porta C: 13 LED do Bluetooth
   porta F: 0 e 1 cristal
   A porta do PC (J5, USART2) fica parada até placa_pc_liga(). O programa de bancada nunca a liga. */
#define LIGA_PINOS (BIT(8) | BIT(9) | BIT(10))
#define ECO_LINHAS (BIT(0) | BIT(1) | BIT(15))      /* linhas do EXTI: PA0, PA1 e PB15 */
#define NUNCA      0xFFFFu
#define AMOSTRA_US 10u                     /* SATUROU é lido 10 us antes do fim da fase */
/* TIM1->BDTR: OSSI, e o freio (BKE), que apaga LIGA pelo próprio chip se o cristal parar. Vai em toda escrita, para nunca desligar o freio.
   BKP em 1 (ativo alto) porque não há pino BKIN: a entrada fica em zero (AN4277 da ST), e com BKP em 0 o freio não soltaria nunca. */
#define LIGA_FREIO (BIT(10) | BIT(12) | BIT(13))

static gpio_t *const POL_PORTA[CANAIS] = { GPIOB, GPIOB, GPIOA };
static const uint16_t POL_PINO[CANAIS] = { BIT(12), BIT(13), BIT(11) };
static const uint16_t SAUDE_PINO[CANAIS] = { BIT(10), BIT(11), BIT(14) };

/* ---- tempo: SysTick a cada meio milissegundo ---- */
static volatile uint32_t meios;
void SysTick_Handler(void) { meios++; }

uint32_t placa_us(void)
{
    uint32_t m, v;
    do {                                   /* repete se o contador virou no meio da leitura */
        m = meios;
        v = SYSTICK->VAL;
        if (SCB_ICSR & BIT(26)) { v = SYSTICK->VAL; m++; }     /* virou com a interrupção ainda esperando */
    } while (m - meios > 1u);
    return m * 500u + (23999u - v) / 48u;
}

/* ---- pulso: TIM1 a 1 MHz em disparo único. O próprio temporizador apaga LIGA no fim da fase. ----
   Os três canais ficam sempre no modo PWM 2, ativos em nível baixo. Canal parado: comparação em NUNCA. */
static struct {
    volatile uint8_t etapa;                /* 0 livre; 1 e 2: fase em curso */
    volatile bool terminou;
    volatile bool pol_feito;
    bool parado;                           /* sem pulso desde a última leitura de 1 ms: já pode soltar POL */
    pulso_t p;
    pulso_fim_t fim;
} g;

/* ---- conversor: TIM15 pede 9.600 voltas por segundo; cada volta converte os sete canais em ordem, e o DMA guarda sozinho ----
   Nada aqui para nem troca de canal depois da partida: vigiar a energia e ler o músculo usam a mesma memória.
   Só recomeça se uma leitura se perder, e já sem energia: ver vigia_conversor(). */
#define VOLTAS 128u                        /* 13,3 ms: o laço pode atrasar 12 ms sem perder leitura */
#define SOMA   8u                          /* voltas somadas em cada leitura do músculo: 1.200 por segundo */
#define VOLTA_FIM 2600u                    /* [C] ciclos do TIM15: a volta acaba em 2.363, e o DMA fica quieto até os 5.000 */
#define REF_MIN 1300u                      /* [C] a referência do chip, de 1,20 a 1,25 V (DS9773, tabela 24), com a alimentação de 3,10 ... */
#define REF_MAX 1650u                      /* ... a 3,78 V. Memória deslocada põe outra coisa ali: 12 V dão 1.942 */
enum { P_VIN = 3, P_SAI, P_PAR, P_REF, POSTOS };      /* 0 a 2: SATUROU_1 a 3 */
static volatile uint16_t bruto[VOLTAS][POSTOS];
static uint32_t volta(void) { return (VOLTAS * POSTOS - DMA_CANAL1->CNDTR) / POSTOS % VOLTAS; }      /* a que está sendo escrita */

static struct {
    uint16_t boa[POSTOS];                  /* a última volta conferida: as tensões saem só dela */
    bool torta;                            /* memória deslocada: não se acerta sozinha */
    uint8_t iguais;
    uint32_t falta, andou_us, boa_us, comecou_us;
} co;

static struct {
    uint8_t quais, grupo;                  /* canais abertos; próxima leitura a entregar, de 0 a 15 */
    uint32_t us;
    volatile uint8_t prova;                /* canal mais um */
    volatile uint16_t provou;
} le;

static void pol(uint8_t canal, bool aceso)
{
    if (aceso) POL_PORTA[canal]->BRR = POL_PINO[canal];
    else POL_PORTA[canal]->BSRR = POL_PINO[canal];
}

static void liga_apaga(void)
{
    TIM1->BDTR = LIGA_FREIO;               /* MOE em zero, OSSI: saída forçada em repouso (nível alto) na hora */
    TIM1->CR1 = BIT(3) | BIT(2);
    TIM1->DIER = 0;
    TIM1->CCR1 = TIM1->CCR2 = TIM1->CCR3 = TIM1->CCR4 = NUNCA;
    TIM1->EGR = BIT(0);
    TIM1->SR = 0;
}

static void dispara(uint32_t espera, uint32_t fase)            /* com o contador parado */
{
    reg_t *ccr[CANAIS] = { &TIM1->CCR1, &TIM1->CCR2, &TIM1->CCR3 };
    g.pol_feito = false;
    for (uint8_t c = 0; c < CANAIS; c++) *ccr[c] = c == g.p.canal ? espera : NUNCA;
    TIM1->ARR = espera + fase - 1u;
    TIM1->CCR4 = POL_ESPERA_US;
    TIM1->EGR = BIT(0);                    /* passa os valores novos e zera o contador; URS evita o aviso */
    TIM1->SR = 0;
    TIM1->DIER = BIT(0) | BIT(4);
    TIM1->BDTR = BIT(15) | LIGA_FREIO;
    TIM1->CR1 = BIT(3) | BIT(2) | BIT(0);
}

static void encerra(bool incompleto)
{
    liga_apaga();                          /* POL fica como está: trocar junto com LIGA quebraria a espera de 20 us */
    g.fim.canal = g.p.canal;
    g.fim.incompleto = incompleto;
    g.etapa = 0;
    g.terminou = true;
}

/* 20 us depois de LIGA apagar: troca POL. Depois, 10 us antes do fim da fase: lê SATUROU. */
void TIM1_CC_Handler(void)
{
    if (!(TIM1->SR & BIT(4)) || !g.etapa) { TIM1->SR = ~BIT(4); return; }
    uint32_t espera = g.etapa == 1 ? *(&TIM1->CCR1 + g.p.canal) : g.p.intervalo_us;
    if (!g.pol_feito) {
        pol(g.p.canal, g.etapa == 1 ? g.p.pol : !g.p.pol);
        g.pol_feito = true;
        if (TIM1->CNT + POL_FIRME_US > espera) { encerra(true); return; }     /* atrasou: sem esta fase */
        TIM1->CCR4 = espera + g.p.fase_us - AMOSTRA_US;
    } else {
        if (le.prova) le.provou = bruto[(volta() - 1u) % VOLTAS][g.p.canal];      /* pino analógico: a última volta completa, 40 a 160 us antes do fim da fase */
        g.fim.saturou[g.etapa - 1] = le.prova ? le.provou < 2048u : !(GPIOA->IDR & BIT(3 + g.p.canal));
        TIM1->DIER = BIT(0);
    }
    TIM1->SR = ~BIT(4);
}

void TIM1_UP_Handler(void)                 /* a fase acabou e o contador parou sozinho */
{
    TIM1->SR = 0;
    if (!g.etapa) return;
    if (!g.pol_feito) encerra(true);
    else if (g.etapa == 1 && g.p.duas) { g.etapa = 2; dispara(g.p.intervalo_us, g.p.fase_us); }
    else encerra(false);
}

bool placa_pulso(const pulso_t *p)
{
    if (g.etapa || g.terminou || le.quais || p->canal >= CANAIS || p->fase_us < FASE_MIN_US || p->fase_us > TESTE_FASE_MAX_US) return false;
    if (p->duas && (p->fase_us > FASE_MAX_US || p->intervalo_us < INTERVALO_MIN_US || p->intervalo_us > INTERVALO_MAX_US)) return false;
    trava();
    uint32_t espera = p->inicio_us - placa_us();
    bool ok = espera >= 100u && espera <= 10000u;
    if (ok) {
        g.p = *p;
        g.parado = false;
        memset(&g.fim, 0, sizeof g.fim);
        g.etapa = 1;
        dispara(espera, p->fase_us);
    }
    solta();
    return ok;
}

bool placa_pulso_livre(void) { return !g.etapa && !g.terminou; }

/* ---- leitor do músculo ---- */
static void analogico(uint8_t c, bool sim)      /* só fora de interrupção */
{
    uint32_t m = 3u << (2 * (3 + c));
    if (sim) GPIOA->MODER |= m; else GPIOA->MODER &= ~m;
}

static void acaba_prova(void) { if (le.prova) { analogico((uint8_t)(le.prova - 1u), false); le.prova = 0; } }      /* POL apaga na próxima leitura de 1 ms */
void leitor_prova(uint8_t c) { acaba_prova(); le.provou = 0; le.prova = (uint8_t)(c + 1u); analogico(c, true); pol(c, true); }
uint16_t leitor_provou(void) { return le.provou; }

bool leitor_abre(uint8_t quais)
{
    if (!placa_pulso_livre()) return false;
    acaba_prova();
    for (uint8_t c = 0; c < CANAIS; c++) if (quais >> c & 1u) { analogico(c, true); pol(c, true); }
    le.grupo = (uint8_t)(volta() / SOMA);
    le.us = placa_us();
    le.quais = quais;
    return true;
}

void leitor_fecha(void)
{
    if (!le.quais) return;
    le.quais = 0;
    for (uint8_t c = 0; c < CANAIS; c++) { analogico(c, false); pol(c, false); }
}

bool leitor_perdeu(void)
{
    uint32_t agora = placa_us();
    bool perdeu = le.quais && agora - le.us > 12000u;
    if (perdeu) le.grupo = (uint8_t)(volta() / SOMA);
    le.us = agora;
    return perdeu;
}

bool leitor_le(uint16_t v[CANAIS])
{
    if (!le.quais || (volta() - le.grupo * SOMA) % VOLTAS < SOMA) return false;
    for (uint8_t c = 0; c < CANAIS; c++) {
        uint32_t s = 0;
        for (uint32_t j = 0; j < SOMA; j++) s += bruto[le.grupo * SOMA + j][c];
        v[c] = (uint16_t)s;
    }
    le.grupo = (uint8_t)((le.grupo + 1u) % (VOLTAS / SOMA));
    return true;
}

void placa_pulso_corta(void)
{
    trava();
    liga_apaga();
    g.etapa = 0; g.terminou = false; g.parado = false;
    solta();
    acaba_prova();
}

bool placa_pulso_fim(pulso_fim_t *f)
{
    if (!g.terminou) return false;
    *f = g.fim;
    g.terminou = false;
    acaba_prova();
    return true;
}

/* ---- pedido de corrente, BATE, ARMAR, luz ---- */
void placa_pedido(uint8_t c, uint16_t fracao)
{
    uint32_t v = (fracao > 10000u ? 10000u : fracao) * 4u / 5u;
    if (c == 0) TIM3->CCR1 = v; else if (c == 1) TIM3->CCR2 = v; else if (c == 2) TIM16->CCR1 = v;
}

/* O cristal que para deixa uma marca aqui, para o motivo aparecer depois do reinício. Ao ligar, a RAM vem com lixo, que não é marca.
   A marca sai quando a pessoa reconhece a falha. */
#define PAROU_1 0x29C1A5E7u
#define PAROU_2 0x29D25A18u                /* parou de novo sem ninguém ter reconhecido no meio */
static volatile uint32_t parou __attribute__((section(".noinit")));

void placa_bate(bool n)   { if (n) GPIOB->BSRR = BIT(9); else GPIOB->BRR = BIT(9); }
void placa_armar(bool n)  { if (n) GPIOB->BSRR = BIT(3); else GPIOB->BRR = BIT(3); }
void placa_luz_bt(bool a) { if (a) GPIOC->BRR = BIT(13); else GPIOC->BSRR = BIT(13); }

/* ---- leituras ---- */
static bool volta_vale(void)               /* confere a última volta completa e, se dá para confiar, guarda */
{
    uint32_t a = TIM15->CNT, falta = DMA_CANAL1->CNDTR, b = TIM15->CNT, n = volta();
    if (a > VOLTA_FIM && b > a && falta % POSTOS) co.torta = true;       /* com o DMA quieto, tem de faltar um número inteiro de voltas */
    for (uint32_t k = 1; k <= 2 && !co.torta; k++) {
        const volatile uint16_t *v = bruto[(n - k) % VOLTAS];
        if (v[P_REF] < REF_MIN || v[P_REF] > REF_MAX) continue;          /* ruído numa volta só não desliga a placa: vale a anterior, 104 us mais velha */
        for (uint8_t i = 0; i < POSTOS; i++) co.boa[i] = v[i];
        return true;
    }
    return false;
}

void placa_le(leitura_t *l)
{
    static uint32_t vdda = 3300u * 16u;
    (void)volta_vale();                    /* não vale: fica a anterior, e vigia_conversor() resolve no próximo passo. Zero seria mentira: diria parada apertada */
    const uint16_t *v = co.boa;
    uint32_t ref = v[P_REF], cal = VREFINT_CAL;
    if (ref && cal > 1000u && cal < 2000u) {
        uint32_t x = 3300u * 16u * cal / ref;
        vdda += ((int32_t)(x - vdda)) / 16;
    }
    uint32_t vin = v[P_VIN] * vdda / (4095u * 16u), sai = v[P_SAI] * vdda / (4095u * 16u), par = v[P_PAR] * vdda / (4095u * 16u);
    l->vin_mv = (int32_t)(vin * 115u / 15u);           /* 100k e 15k */
    l->sai_mv = (int32_t)(sai * 2u);                   /* 47k e 47k */
    l->par_mv = (int32_t)(par * 2u);
    uint32_t a = GPIOA->IDR, b = GPIOB->IDR, b2 = GPIOB->IDR, b3 = GPIOB->IDR, bordas = EXTI->PR & ECO_LINHAS;
    EXTI->PR = bordas;
    l->eco_bordas = (uint8_t)((bordas & 3u) | (bordas >> 13 & 4u));
    for (uint8_t c = 0; c < CANAIS; c++) {
        l->eco[c] = !(c < 2 ? a & BIT(c) : b & BIT(15));
        l->saturou[c] = !le.quais && !le.prova && !(a & BIT(3 + c));      /* em pino analógico o registro digital lê sempre zero */
        l->saude[c] = !(b & b2 & b3 & SAUDE_PINO[c]);     /* apagada só se as três leituras disserem: contra ruído, sem esperar */
    }
    l->parear = !(b & BIT(2));
    if (!g.etapa && !le.quais && !le.prova) {
        if (g.parado) for (uint8_t c = 0; c < CANAIS; c++) pol(c, false);
        g.parado = true;
    }
}

/* ---- as duas seriais: rádio (USART1) e cabo do PC (USART2), 115200, com a mesma prioridade, abaixo do TIM1 ---- */
typedef struct { volatile uint8_t tx[256], rx[256], tx_p, tx_t, rx_p, rx_t; } fila_t;
static fila_t radio, pc;

static void serial(usart_t *u, fila_t *f)
{
    uint32_t e = u->ISR;
    if (e & BIT(5)) {
        uint8_t d = (uint8_t)u->RDR;
        if (!(e & (BIT(1) | BIT(2))) && (uint8_t)(f->rx_p + 1u) != f->rx_t) { f->rx[f->rx_p] = d; f->rx_p++; }
    }
    u->ICR = BIT(0) | BIT(1) | BIT(2) | BIT(3);
    if ((u->CR1 & BIT(7)) && (e & BIT(7))) {
        if (f->tx_t != f->tx_p) u->TDR = f->tx[f->tx_t++];
        else u->CR1 &= ~BIT(7);
    }
}
void USART1_Handler(void) { serial(USART1, &radio); }
void USART2_Handler(void) { serial(USART2, &pc); }

static bool envia(usart_t *u, fila_t *f, const uint8_t *d, size_t n)
{
    if (n > (uint8_t)(f->tx_t - f->tx_p - 1u)) return false;
    while (n--) { f->tx[f->tx_p] = *d++; f->tx_p++; }  /* primeiro o dado, depois o aviso */
    trava(); u->CR1 |= BIT(7); solta();
    return true;
}

static int recebe(fila_t *f)
{
    if (f->rx_t == f->rx_p) return -1;
    uint8_t d = f->rx[f->rx_t];
    f->rx_t++;
    return d;
}

bool placa_radio_envia(const uint8_t *d, size_t n) { return envia(USART1, &radio, d, n); }
int placa_radio_recebe(void) { return recebe(&radio); }
bool placa_pc_envia(const uint8_t *d, size_t n) { return envia(USART2, &pc, d, n); }
int placa_pc_recebe(void) { return recebe(&pc); }

void placa_radio_energia(bool ligada)
{
    if (!ligada) {
        GPIOB->BRR = BIT(6);
        GPIOB->MODER = (GPIOB->MODER & ~(3u << 12)) | 1u << 12;       /* linha de dados em zero antes de cortar a energia */
        GPIOA->BSRR = BIT(12);
        trava(); USART1->CR1 &= ~BIT(7); radio.tx_t = radio.tx_p; radio.rx_t = radio.rx_p; solta();
    } else {
        GPIOA->BRR = BIT(12);
        GPIOB->MODER = (GPIOB->MODER & ~(3u << 12)) | 2u << 12;       /* USART em repouso: nível alto */
    }
}

/* ---- memória: as últimas cinco páginas de 1 KB; a da chave fica em 0x0800F000 ---- */
#define PAGINA0 0x0800EC00u
const uint8_t *placa_pagina(uint8_t p) { return (const uint8_t *)(PAGINA0 + p * PAGINA_BYTES); }

static bool flash_espera(void) { while (FLASH->SR & BIT(0)) { } bool ok = !(FLASH->SR & (BIT(2) | BIT(4))); FLASH->SR = BIT(2) | BIT(4) | BIT(5); return ok; }
static void flash_abre(void) { IWDG->KR = 0xAAAA; if (FLASH->CR & BIT(7)) { FLASH->KEYR = 0x45670123u; FLASH->KEYR = 0xCDEF89ABu; } (void)flash_espera(); }

bool placa_pagina_apaga(uint8_t p)
{
    if (p == PAG_CHAVE || p >= PAGINAS) return false;
    flash_abre();
    FLASH->CR = BIT(1);
    FLASH->AR = PAGINA0 + p * PAGINA_BYTES;
    FLASH->CR = BIT(1) | BIT(6);
    (void)FLASH->CR;
    bool ok = flash_espera();
    FLASH->CR = BIT(7);
    IWDG->KR = 0xAAAA;
    return ok;
}

bool placa_pagina_grava(uint8_t p, uint16_t onde, const void *d, uint16_t n)
{
    const uint8_t *o = d;
    if (p == PAG_CHAVE || p >= PAGINAS || ((onde | n) & 1u) || onde + n > PAGINA_BYTES) return false;
    flash_abre();
    bool ok = true;
    for (uint16_t i = 0; i < n && ok; i += 2) {
        FLASH->CR = BIT(0);
        *(volatile uint16_t *)(PAGINA0 + p * PAGINA_BYTES + onde + i) = (uint16_t)(o[i] | o[i + 1] << 8);
        ok = flash_espera();
    }
    FLASH->CR = BIT(7);
    return ok;
}

/* ---- partida ---- */
static void pino(gpio_t *g_, uint32_t n, uint32_t modo, uint32_t dreno, uint32_t resistor, uint32_t af)
{
    reg_t *afr = n < 8 ? &g_->AFRL : &g_->AFRH;
    g_->OTYPER = (g_->OTYPER & ~BIT(n)) | dreno << n;
    g_->PUPDR = (g_->PUPDR & ~(3u << (2 * n))) | resistor << (2 * n);
    *afr = (*afr & ~(15u << (4 * (n & 7)))) | af << (4 * (n & 7));
    g_->MODER = (g_->MODER & ~(3u << (2 * n))) | modo << (2 * n);
}

void placa_pc_liga(void)
{
    RCC->APB1ENR |= BIT(17);
    (void)RCC->APB1ENR;
    pino(GPIOA, 15, 2, 0, 1, 1);           /* RX: resistor interno para 3,3 V, para não flutuar sem cabo */
    USART2->BRR = 416;                     /* como a do rádio */
    USART2->CR1 = BIT(0) | BIT(2) | BIT(3) | BIT(5);
    pino(GPIOA, 2, 2, 0, 0, 1);            /* TX só depois de a USART segurar o nível alto */
    NVIC_IPR[IRQ_USART2 / 4] = 0x80u << (8 * (IRQ_USART2 % 4));
    NVIC_ISER = BIT(IRQ_USART2);
}

static cristal_t cristal;
cristal_t placa_cristal(void) { return cristal; }
void placa_cristal_reconhece(void) { parou = 0; }

static bool pronto(uint32_t bit)            /* espera um aviso do RCC; falso: acabou o prazo contado pelo SysTick */
{
    while (!(RCC->CR & bit)) if (SYSTICK->CTRL & BIT(16)) return false;
    return true;
}

static void relogio(void)
{
    FLASH->ACR = 0x11;                      /* um ciclo de espera e busca antecipada, antes de subir a velocidade */
    while ((FLASH->ACR & 7u) != 1u) { }
    SYSTICK->LOAD = CRISTAL_ESPERA_MS * 8000u - 1u; SYSTICK->VAL = 0; SYSTICK->CTRL = 5;      /* prazo do cristal, contado a 8 MHz pelo relógio interno */
    cristal = parou == PAROU_1 ? CRISTAL_PAROU : CRISTAL_BOM;
    bool bom = parou != PAROU_2;            /* parte e para, sempre: nem tenta, senão reiniciaria sem parar e o celular nunca saberia o motivo */
    if (bom) { RCC->CR |= BIT(16); bom = pronto(BIT(17)); }
    if (bom) {
        RCC->CFGR2 = 0;
        RCC->CFGR = 0x00050000u;            /* cristal de 16 MHz / 1 x 3 */
        RCC->CR |= BIT(24);
        bom = pronto(BIT(25));
    }
    if (bom) {                              /* CSS: vigia o cristal já antes da troca, senão uma parada logo depois dela não deixaria o motivo */
        RCC->AHBENR |= BIT(18);             /* o NMI escreve em GPIOB e TIM1 */
        RCC->APB2ENR |= BIT(11);
        (void)RCC->APB2ENR;
        RCC->CR |= BIT(19);
    } else {                                /* só para o celular poder conectar e mostrar o motivo */
        cristal = CRISTAL_FALTA;
        parou = 0;                          /* a próxima partida tenta de novo */
        RCC->CR &= ~(BIT(24) | BIT(16));
        while (RCC->CR & BIT(25)) { }
        RCC->CFGR = 0x00280000u;            /* relógio interno: 8 MHz / 2 x 12 */
        RCC->CR |= BIT(24);
        while (!(RCC->CR & BIT(25))) { }
    }
    SYSTICK->CTRL = 0;
    RCC->CFGR |= 2u;
    while ((RCC->CFGR & 12u) != 8u) { }
}

/* Na partida, e de novo se uma leitura se perder: a primeira conversão cai sempre no começo da memória.
   Não calibra outra vez: a calibração fica, e repetida pode prender o conversor (ES0219, 2.4.1). */
static void conversor_comeca(void)
{
    TIM15->CR1 = 0;
    if (ADC->CR & BIT(2)) ADC->CR |= BIT(4);                 /* larga a volta em curso */
    for (uint32_t n = 0; ADC->CR & BIT(2) && n < 1000u; n++) { }         /* conversor morto não prende a partida nem o laço */
    ADC->CFGR1 = 0;                                          /* primeiro sem pedidos, depois sem DMA (RM0360, 10.4.3) */
    DMA_CANAL1->CCR = 0;
    DMA_IFCR = 15u;
    DMA_CANAL1->CNDTR = VOLTAS * POSTOS;
    DMA_CANAL1->CCR = BIT(5) | BIT(7) | 1u << 8 | 1u << 10 | 2u << 12;       /* circular, 16 bits, prioridade alta */
    DMA_CANAL1->CCR |= BIT(0);
    bruto[VOLTAS - 1u][P_REF] = 0;                           /* nenhuma volta vale antes da primeira nova */
    bruto[VOLTAS - 2u][P_REF] = 0;
    co.torta = false;
    ADC->ISR = BIT(2) | BIT(3) | BIT(4);                     /* uma leitura perdida (OVR) prende o DMA até ser apagada (RM0360, 12.5.5) */
    ADC->CFGR1 = BIT(0) | BIT(1) | 4u << 6 | 1u << 10;       /* DMA circular; uma volta a cada subida de TIM15_TRGO */
    TIM15->EGR = BIT(0);
    ADC->CR |= BIT(2);                                       /* arma; a primeira volta espera o TIM15 */
    TIM15->CR1 = BIT(0);
}

/* A cada passo do laço, antes do núcleo. Sem tensão lida não há vigilância: com energia, desliga na hora. Desarmada, o conversor recomeça,
   e só é falha se não voltar no prazo do laço atrasado. O motivo também é esse, porque foi o que houve: as tensões não foram lidas a tempo. */
static void vigia_conversor(void)
{
    uint32_t falta = DMA_CANAL1->CNDTR, agora = placa_us();
    if (falta != co.falta) { co.falta = falta; co.andou_us = agora; co.iguais = 0; }
    else if (co.iguais < 2 && agora - co.andou_us > 1000u) co.iguais++;      /* duas vezes: um atraso do laço pode cair no mesmo ponto da memória */
    if (volta_vale() && co.iguais < 2) { co.boa_us = agora; return; }
    if (estado_com_energia() || agora - co.boa_us > ATRASO_MAX_MEIOMS * 500u) estado_para(M_LACO_ATRASADO, 0xFF);
    if (agora - co.comecou_us > 2000u) { co.comecou_us = agora; conversor_comeca(); }
}

static void perifericos(void)
{
    RCC->AHBENR |= BIT(0) | BIT(17) | BIT(18) | BIT(19);
    RCC->APB2ENR |= BIT(0) | BIT(9) | BIT(11) | BIT(14) | BIT(16) | BIT(17);
    RCC->APB1ENR |= BIT(1);
    (void)RCC->APB1ENR;

    /* LIGA: temporizador parado e em repouso antes de o pino passar para ele */
    TIM1->PSC = 47;
    TIM1->ARR = NUNCA - 1u;
    TIM1->CR2 = BIT(8) | BIT(10) | BIT(12);                 /* repouso em nível alto: LED apagado */
    TIM1->CCMR1 = 7u << 4 | BIT(3) | 7u << 12 | BIT(11);
    TIM1->CCMR2 = 7u << 4 | BIT(3);                         /* canal 4: só conta tempo, sem pino */
    TIM1->CCER = BIT(1) | BIT(5) | BIT(9);
    TIM1->CCER = BIT(1) | BIT(5) | BIT(9) | BIT(0) | BIT(4) | BIT(8);
    liga_apaga();

    /* CORR: 1 kHz, aceso em nível baixo, começa em zero */
    TIM3->PSC = 5; TIM3->ARR = 7999;
    TIM3->CCMR1 = 6u << 4 | BIT(3) | 6u << 12 | BIT(11);
    TIM3->CCER = BIT(1) | BIT(5) | BIT(0) | BIT(4);
    TIM3->EGR = BIT(0);
    TIM3->CR1 = BIT(7) | BIT(0);
    TIM16->PSC = 5; TIM16->ARR = 7999;
    TIM16->CCMR1 = 6u << 4 | BIT(3);
    TIM16->CCER = BIT(1) | BIT(0);
    TIM16->BDTR = BIT(15);
    TIM16->EGR = BIT(0);
    TIM16->CR1 = BIT(7) | BIT(0);

    /* primeiro o nível, depois a função do pino */
    GPIOA->BSRR = BIT(2) | BIT(11) | BIT(12) | LIGA_PINOS;  /* TX do PC em repouso, POL_3 apagado, rádio desligado */
    GPIOB->BSRR = BIT(12) | BIT(13) | BIT(4) | BIT(5) | BIT(8);
    GPIOB->BRR = BIT(3) | BIT(6) | BIT(9);                  /* ARMAR, dados do rádio e BATE em zero */
    GPIOC->BSRR = BIT(13);
    for (uint32_t n = 8; n <= 10; n++) pino(GPIOA, n, 2, 1, 0, 2);
    pino(GPIOA, 11, 1, 1, 0, 0);
    pino(GPIOB, 12, 1, 1, 0, 0);
    pino(GPIOB, 13, 1, 1, 0, 0);
    pino(GPIOB, 4, 2, 1, 0, 1);
    pino(GPIOB, 5, 2, 1, 0, 1);
    pino(GPIOB, 8, 2, 1, 0, 2);
    pino(GPIOB, 3, 1, 0, 0, 0);
    pino(GPIOB, 9, 1, 0, 0, 0);
    pino(GPIOB, 6, 1, 0, 0, 0);        /* BT_TX em zero antes de desligar o módulo */
    pino(GPIOA, 12, 1, 0, 0, 0);
    pino(GPIOB, 7, 2, 0, 0, 0);
    pino(GPIOC, 13, 1, 1, 1, 0);       /* resistor interno: o pino J11 vai de 0 a 3,3 V no osciloscópio */
    pino(GPIOA, 2, 1, 0, 0, 0);        /* TX do PC: nível alto, que é a serial parada, até placa_pc_liga() */
    pino(GPIOA, 15, 0, 0, 1, 0);       /* RX do PC: resistor interno para 3,3 V, para não flutuar sem nada ligado */
    pino(GPIOA, 6, 3, 0, 0, 0);
    pino(GPIOA, 7, 3, 0, 0, 0);
    pino(GPIOB, 0, 3, 0, 0, 0);

    SYSCFG_EXTICR4 = 1u << 12;                               /* linha 15 vem da porta B; as linhas 0 e 1 já vêm da porta A */
    EXTI->RTSR |= ECO_LINHAS;                                /* bordas de ECO: só o registro, sem interrupção */
    EXTI->FTSR |= ECO_LINHAS;
    EXTI->IMR |= ECO_LINHAS;

    ADC->CFGR2 = 2u << 30;                                   /* 48 / 4 = 12 MHz */
    ADC->CR = BIT(31);
    while (ADC->CR & BIT(31)) { }
    for (volatile uint32_t n = 0; n < 50; n++) { }
    ADC->ISR = BIT(0);
    do ADC->CR |= BIT(0); while (!(ADC->ISR & BIT(0)));
    ADC->SMPR = 6;                                           /* 71,5 ciclos: 6 us; a volta dos sete canais leva 49 us */
    ADC_CCR = BIT(22);                                       /* referência interna: 10 us para firmar, e só a primeira volta sai errada */
    ADC->CHSELR = BIT(3) | BIT(4) | BIT(5) | BIT(6) | BIT(7) | BIT(8) | BIT(17);
    DMA_CANAL1->CPAR = (uint32_t)&ADC->DR;
    DMA_CANAL1->CMAR = (uint32_t)bruto;
    TIM15->PSC = 0; TIM15->ARR = 4999;                       /* 9.600 por segundo */
    TIM15->CR2 = 2u << 4;                                    /* TRGO a cada volta da contagem */
    conversor_comeca();

    USART1->BRR = 416;                                       /* 115385 baud, 0,16% acima; com fração zero o receptor tolera 3,75%, e não 3,33% (RM0360, tabelas 89 e 90) */
    USART1->CR1 = BIT(0) | BIT(2) | BIT(3) | BIT(5);

    SYSTICK->LOAD = 23999; SYSTICK->VAL = 0; SYSTICK->CTRL = 7;
    NVIC_IPR[IRQ_TIM1_UP / 4] = 0;                           /* TIM1 acima de tudo */
    NVIC_IPR[IRQ_USART1 / 4] = 0x80u << (8 * (IRQ_USART1 % 4));
    SCB_SHPR3 = 0x40000000u;
    NVIC_ISER = BIT(IRQ_TIM1_UP) | BIT(IRQ_TIM1_CC) | BIT(IRQ_USART1);
}

static void cachorro(void)                                   /* reinicia o chip se o laço parar: de 67 a 133 ms */
{
    IWDG->KR = 0x5555;
    IWDG->PR = 1;
    IWDG->RLR = 499;
    while (IWDG->SR) { }
    IWDG->KR = 0xAAAA;
}

static void apaga_tudo(void) { TIM1->BDTR = LIGA_FREIO; GPIOB->BRR = BIT(3) | BIT(9); }      /* LIGA, ARMAR e BATE */

void Falha_Handler(void)                                     /* erro do processador: apaga tudo e deixa o cão reiniciar */
{
    trava();
    apaga_tudo();
    for (;;) { }
}

/* CSS: o cristal parou. O freio já apagou LIGA, sem esperar o programa, e o chip já passou para o relógio interno, a 8 MHz.
   Na partida, antes de perifericos(), LIGA ainda não passou para o TIM1: não há o que apagar. */
void NMI_Handler(void)
{
    apaga_tudo();
    parou = parou == PAROU_1 ? PAROU_2 : PAROU_1;
    RCC->CIR = BIT(23);                                      /* CSSC: apaga o aviso; enquanto ele está de pé o NMI se repete */
    for (;;) { }                                             /* o cão reinicia: está ligado desde o começo de main */
}

int main(void)
{
    IWDG->KR = 0xCCCC;                                       /* o cão vale desde já, com o prazo de fábrica (328 ms ou mais): nenhuma espera da partida fica sem fim */
    relogio();
    perifericos();
    cachorro();
    solta();
    fes_inicia();
    for (uint32_t antes = meios;;) {
        uint32_t n = meios - antes;
        if (!n) { __asm volatile("wfi"); continue; }
        antes += n;
        vigia_conversor();
        fes_passo(n);
        IWDG->KR = 0xAAAA;
    }
}
