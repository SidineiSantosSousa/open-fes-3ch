// Periféricos do STM32F030C8, escritos a partir do RM0360, do DS9773 e das máscaras do cabeçalho CMSIS da ST.
// Nada aqui foi copiado de placa/stm32f030.h. Todo acesso fora do modelado vira reclamação.
#pragma once
#include "processador.hpp"
#include <algorithm>

constexpr T NUNCA_T = ~(T)0;
enum Nivel : uint8_t { BAIXO, ALTO, SOLTO };

// ---- temporizador: prescaler e ARR com cópia ativa, CCR com ou sem preload, disparo único, modos PWM 1 e 2 ----
struct Tempo {
    uint32_t cr1, cr2, dier, sr, ccmr1, ccmr2, ccer, bdtr, psc_p, psc, arr_p, arr, ccr_p[4], ccr[4], cnt;
    T tb;                                              // instante em que cnt assumiu o valor atual
    uint32_t div;                                      // relógio: 1 a 48 MHz, 6 a 8 MHz, 0 parado
    bool tem_moe;
    void zera(bool moe) { memset(this, 0, sizeof *this); arr_p = arr = 0xFFFF; tem_moe = moe; div = 6; }
    bool anda() const { return cr1 & 1; }
    uint32_t modo(int i) const { return (i < 2 ? ccmr1 : ccmr2) >> (i & 1 ? 12 : 4) & 7; }
    bool preload(int i) const { return (i < 2 ? ccmr1 : ccmr2) >> (i & 1 ? 11 : 3) & 1; }
    uint32_t alvo() const
    {
        uint32_t a = arr + 1;
        for (int i = 0; i < 4; i++) if (ccr[i] > cnt && ccr[i] <= arr && ccr[i] < a) a = ccr[i];
        return a;
    }
    T tique() const { return (T)(psc + 1) * div; }
    T prox() const { return anda() && div ? tb + (alvo() - cnt) * tique() : NUNCA_T; }
    uint32_t conta(T t) const { return anda() && div && t > tb ? cnt + (uint32_t)((t - tb) / tique()) : cnt; }
    void muda(T t, uint32_t d) { cnt = conta(t); tb = t; div = d; }
    void carrega() { psc = psc_p; arr = arr_p; for (int i = 0; i < 4; i++) ccr[i] = ccr_p[i]; }
    void casa() { for (int i = 0; i < 4; i++) if (ccr[i] == cnt) sr |= 2u << i; }
    void evento()                                      // executa o evento marcado em prox()
    {
        T te = prox(); uint32_t a = alvo();
        tb = te;
        if (a <= arr) { cnt = a; casa(); return; }
        for (int i = 0; i < 4; i++) if (ccr[i] > arr) sr |= 2u << i;       // CCR maior que ARR: aviso no estouro
        cnt = 0;
        if (!(cr1 & 2)) { carrega(); sr |= 1; }
        if (cr1 & 8) cr1 &= ~1u;
        casa();
    }
    void ug(T t) { cnt = 0; tb = t + div; carrega(); if (!(cr1 & 2) && !(cr1 & 4)) sr |= 1; casa(); }
    Nivel saida(int i) const                           // tabela 57 do RM0360, sem canais complementares
    {
        bool e = ccer >> (4 * i) & 1, p = ccer >> (4 * i + 1) & 1;
        if (!e) return SOLTO;
        if (tem_moe && !(bdtr & 1u << 15)) return bdtr & 1u << 10 ? (cr2 >> (8 + 2 * i) & 1 ? ALTO : BAIXO) : SOLTO;
        bool ref; uint32_t m = modo(i);
        if (m == 6) ref = cnt < ccr[i]; else if (m == 7) ref = cnt >= ccr[i]; else if (m == 5) ref = true; else ref = false;
        return ref != p ? ALTO : BAIXO;
    }
};

struct Porta { uint32_t moder, otyper, ospeedr, pupdr, odr, afr[2]; };
struct Serial { uint32_t cr1, cr2, cr3, brr, isr, rdr, tdr, desl; bool enviando; T tx_fim; };       // [0] USART1, rádio; [1] USART2, cabo do PC

template <class M> struct Perifericos {
    uint8_t flash[65536], ram[8192];
    Porta g[3];
    uint32_t rcc_cr, rcc_cfgr, rcc_cfgr2, ahbenr, apb2enr, apb1enr, div_cpu, div_antes;  T pll_pronto, pll_cai, parou_em;     // div_cpu: 1 a 48 MHz, 6 a 8 MHz, 0 parado
    // cristal de 16 MHz. Partida: 2 ms típicos (DS9773, tabela 33) mais 512 períodos. A demora do CSS não está nas folhas: 10 us é suposição.
    // parado: parou depois de partir. Sem o CSS, HSERDY e PLLRDY continuam em 1, que é o pior caso; a folha não diz o que acontece.
    bool cristal_vivo = true, parado, cssf; T cristal_parte = 2 * MS, cristal_dura = NUNCA_T, css_demora = 10 * US, hse_pronto, hse_fim, css_em;
    uint32_t f_acr, f_cr, f_sr; int f_chave; bool f_presa; T f_ocupada; T t_apaga, t_grava;
    uint32_t ex_imr, ex_emr, ex_rtsr, ex_ftsr, ex_pr, ex_porta[4];                 // ex_porta: SYSCFG_EXTICR1 a 4
    bool iw_ligado, iw_aberto; uint32_t iw_pr, iw_rlr; double lsi_hz; T iw_grade, iw_fim, iw_pvu, iw_rvu; int iw_div; uint32_t iw_rl;
    uint32_t a_isr, a_cr, a_cfgr1, a_cfgr2, a_smpr, a_chselr, a_ccr, a_dr; T a_cal_fim, a_livre, a_pronto, a_conv;
    Serial u[2];
    uint32_t st_ctrl, st_load; T st_ref; bool st_pend;
    uint32_t nv_hab, nv_pend, nv_ativo, nv_linha, shpr2, shpr3; uint8_t nv_pri[32];
    Tempo tim1, tim3, tim16;
    T prox; bool sujo; uint32_t exc_espera;

    M &m() { return *static_cast<M *>(this); }

    void zera_perifericos()
    {
        memset(g, 0, sizeof g); g[0].moder = 0x28000000; g[0].ospeedr = 0x0C000000; g[0].pupdr = 0x24000000;
        rcc_cr = 0x83; rcc_cfgr = rcc_cfgr2 = 0; ahbenr = 0x14; apb2enr = apb1enr = 0; div_cpu = div_antes = 6; pll_pronto = NUNCA_T; pll_cai = parou_em = 0;
        cssf = parado = false; hse_pronto = hse_fim = css_em = NUNCA_T;
        f_acr = 0x30; f_cr = 0x80; f_sr = 0; f_chave = 0; f_presa = false; f_ocupada = 0;
        ex_imr = 0x0F940000; ex_emr = ex_rtsr = ex_ftsr = ex_pr = 0; memset(ex_porta, 0, sizeof ex_porta);
        iw_ligado = iw_aberto = false; iw_pr = 0; iw_div = 4; iw_rlr = iw_rl = 0xFFF; iw_fim = NUNCA_T; iw_pvu = iw_rvu = 0;
        a_isr = a_cr = a_cfgr1 = a_cfgr2 = a_smpr = a_chselr = a_ccr = a_dr = 0; a_cal_fim = a_livre = 0; a_pronto = a_conv = NUNCA_T;
        for (auto &x : u) { x = Serial{}; x.isr = 0xC0; x.tx_fim = NUNCA_T; }
        st_ctrl = 0; st_pend = false;
        nv_hab = nv_pend = nv_ativo = nv_linha = shpr2 = shpr3 = 0; memset(nv_pri, 0, sizeof nv_pri);
        tim1.zera(true); tim3.zera(false); tim16.zera(true);
        sujo = true;
    }

    // ---- relógio: cristal, PLL, CSS e o freio do TIM1 ----
    bool hse_no_pll() const { return rcc_cfgr >> 16 & 1; }
    bool roda_no_cristal() const { return (rcc_cfgr & 12) == 8 && hse_no_pll(); }
    void muda_relogio(T t, uint32_t d)                 // tudo o que conta pelo relógio do processador muda de passo
    {
        tim1.muda(t, d); tim3.muda(t, d); tim16.muda(t, d); sujo = true;
        if (!d) { parou_em = t; div_antes = div_cpu; div_cpu = 0; return; }
        T de = div_cpu ? t : parou_em; uint32_t era = div_cpu ? div_cpu : div_antes;
        auto estica = [&](T &x) { if (x != NUNCA_T && x > de) x = t + (x - de) * d / era; };
        estica(u[0].tx_fim); estica(u[1].tx_fim); estica(a_pronto); estica(a_conv); estica(a_livre); estica(a_cal_fim);
        if (st_ctrl & 1) { div_cpu = era; uint32_t v = st_val(de); st_feito = t + (T)(v ? v : st_load + 1) * d; st_ref = st_feito - (T)st_load * d; }
        div_cpu = d;
    }
    void cristal_para(T t)                             // sem CSS o processador e os temporizadores param; só o cão, que tem relógio próprio, anda
    {
        hse_fim = NUNCA_T; if (!(rcc_cr & 1u << 16)) return;
        if (t < hse_pronto) { hse_pronto = NUNCA_T; return; }
        if (hse_no_pll() && t < pll_pronto) pll_pronto = NUNCA_T;
        if (rcc_cr & 1u << 19) css_em = t + css_demora;
        parado = true; if (roda_no_cristal()) muda_relogio(t, 0);
        sujo = true;
    }
    void css_age(T t)                                  // RM0360, 7.2.7
    {
        css_em = hse_pronto = NUNCA_T; cssf = true; parado = false; bool usava = roda_no_cristal();
        if (hse_no_pll()) { rcc_cr &= ~(1u << 24); pll_pronto = NUNCA_T; }
        rcc_cr = (rcc_cr & ~(1u << 16)) | 1; if (usava) { rcc_cfgr &= ~15u; muda_relogio(t, 6); }
        freia(); sujo = true;
    }
    void freia()                                       // o CSS entra depois da escolha de polaridade; o pino BKIN, sem uso, vale zero (AN4277)
    {
        if (tim1.bdtr & 1u << 12 && (cssf || !(tim1.bdtr & 1u << 13))) { tim1.bdtr &= ~(1u << 15); tim1.sr |= 0x80; }
    }
    bool serial_boa(int k) const { double e = (double)u[k].brr * div_cpu / (48e6 / 115200) - 1; return (e < 0 ? -e : e) < (u[k].brr & 15 ? 0.0333 : 0.0375); }     // RM0360, tabelas 89 e 90

    // ---- exceções ----
    int prio(uint32_t e) const
    {
        if (e == 0) return 256; if (e == 3) return -1; if (e == 2) return -2;
        if (e == 11) return shpr2 >> 24 & 0xC0; if (e == 14) return shpr3 >> 16 & 0xC0; if (e == 15) return shpr3 >> 24 & 0xC0;
        return nv_pri[e - 16] & 0xC0;
    }
    void linhas()                                      // nível de cada pedido de interrupção
    {
        uint32_t l = 0;
        if (tim1.sr & tim1.dier & 1) l |= 1u << 13;
        if (tim1.sr & tim1.dier & 0x1E) l |= 1u << 14;
        if (tim3.sr & tim3.dier & 0x1F) l |= 1u << 16;
        if (tim16.sr & tim16.dier & 0x3) l |= 1u << 21;
        for (int k = 0; k < 2; k++) {
            uint32_t c = u[k].cr1, i = u[k].isr;
            if ((c & 1u << 5 && i & (1u << 5 | 1u << 3)) || (c & 1u << 7 && i & 1u << 7) || (c & 1u << 6 && i & 1u << 6) || (c & 1u << 4 && i & 1u << 4)) l |= 1u << (27 + k);
        }
        if (ex_pr & ex_imr & 3) l |= 1u << 5;
        if (ex_pr & ex_imr & 12) l |= 1u << 6;
        if (ex_pr & ex_imr & 0xFFF0) l |= 1u << 7;
        if (f_sr & 0x20 && f_cr & 1u << 12) l |= 1u << 3;
        nv_pend |= l & ~nv_linha; nv_linha = l;
        prox = std::min({ iw_fim, hse_fim, css_em, m().prox_fora() });
        if (div_cpu) prox = std::min({ prox, tim1.prox(), tim3.prox(), tim16.prox(), u[0].tx_fim, u[1].tx_fim, a_pronto, a_conv, a_cal_fim ? a_cal_fim : NUNCA_T, st_prox() });
        // exceção mais urgente
        exc_espera = 0; int melhor = 1000;
        if (st_pend) { exc_espera = 15; melhor = prio(15); }
        uint32_t q = nv_pend & nv_hab;
        for (; q; q &= q - 1) { uint32_t e = 16 + (uint32_t)__builtin_ctz(q); int p = prio(e); if (p < melhor) { melhor = p; exc_espera = e; } }
        if (cssf) exc_espera = 2;                      // NMI: repete enquanto CSSF não for apagado
        sujo = false;
    }
    bool ha_pendente() { if (sujo) linhas(); if (!exc_espera) return false; int at = prio(m().ipsr); if (m().primask && at > 0) at = 0; return prio(exc_espera) < at; }
    bool acorda() { if (sujo) linhas(); return exc_espera && prio(exc_espera) < prio(m().ipsr); }       // WFI acorda mesmo com PRIMASK
    void assume(uint32_t e) { if (e == 2) m().nmi_em = m().t; if (e == 15) st_pend = false; else if (e >= 16) { nv_pend &= ~(1u << (e - 16)); nv_ativo |= 1u << (e - 16); } sujo = true; }
    void fim_de(uint32_t e) { if (e >= 16) { nv_ativo &= ~(1u << (e - 16)); if (nv_linha >> (e - 16) & 1) nv_pend |= 1u << (e - 16); } sujo = true; }
    void nvic_mudou() { sujo = true; }

    // ---- SysTick ----
    T st_prox() const                                  // próximo instante em que o contador chega a zero
    {
        if (!(st_ctrl & 1) || !st_load) return NUNCA_T;
        return st_feito;
    }
    T st_feito;
    uint32_t st_val(T t) const { if (!(st_ctrl & 1) || t < st_ref) return 0; return st_load - (uint32_t)((t - st_ref) / div_cpu % (st_load + 1)); }

    // ---- eventos com hora marcada ----
    void eventos(T t)
    {
        if (sujo) linhas();
        while (prox <= t) {
            T e = prox;
            if (iw_fim == e) { m().reinicio_do_cao(e); return; }
            if (css_em == e) { css_age(e); m().pinos(e); }
            else if (hse_fim == e) cristal_para(e);
            else if (!div_cpu) m().fora(e);
            else if (tim1.prox() == e) { tim1.evento(); m().pinos(e); }
            else if (tim3.prox() == e) { tim3.evento(); m().pinos(e); }
            else if (tim16.prox() == e) { tim16.evento(); m().pinos(e); }
            else if (st_prox() == e) { st_feito += (T)(st_load + 1) * div_cpu; st_ctrl |= 1u << 16; if (st_ctrl & 2) st_pend = true; }
            else if (u[0].tx_fim == e || u[1].tx_fim == e) {
                int k = u[0].tx_fim == e ? 0 : 1; Serial &s = u[k];
                if (serial_boa(k)) { if (k) m().byte_pc((uint8_t)s.desl, e); else m().byte_saiu((uint8_t)s.desl, e); }
                if (!(s.isr & 1u << 7)) { s.desl = s.tdr; s.isr |= 1u << 7; s.tx_fim = e + 10 * s.brr * div_cpu; } else { s.enviando = false; s.tx_fim = NUNCA_T; s.isr |= 1u << 6; }
            }
            else if (a_cal_fim && a_cal_fim == e) { a_cr &= ~(1u << 31); a_livre = e + 16 * div_cpu; a_cal_fim = 0; a_dr = 0x40; }
            else if (a_pronto == e) { a_isr |= 1; a_pronto = NUNCA_T; }
            else if (a_conv == e) {
                int canal = __builtin_ctz(a_chselr); uint32_t resto = a_chselr & ~(1u << canal);
                if (resto) m().reclama("sequência de conversões não modelada");
                if (a_isr & 4) { a_isr |= 16; if (a_cfgr1 & 1u << 12) a_dr = m().analogico(canal); } else a_dr = m().analogico(canal);
                a_isr |= 2 | 4 | 8; a_cr &= ~4u; a_conv = NUNCA_T;
            }
            else m().fora(e);
            linhas();
        }
    }
    void byte_chegou(int k, uint8_t b, bool erro)      // um quadro inteiro chegou no pino RX: PB7 com AF0 no rádio, PA15 com AF1 no cabo
    {
        Serial &s = u[k]; bool pino = k ? (g[0].moder >> 30 & 3) == 2 && g[0].afr[1] >> 28 == 1 : (g[1].moder >> 14 & 3) == 2 && g[1].afr[0] >> 28 == 0;
        if (!div_cpu || (s.cr1 & 5) != 5 || !pino) return;
        if (s.isr & 1u << 5) { s.isr |= 1u << 3; m().rx_perdidos++; } else { s.rdr = b; s.isr |= 1u << 5; if (erro || !serial_boa(k)) s.isr |= 2; }
        sujo = true;
    }
    void borda(int porta, int linha, bool sobe) { if ((int)(ex_porta[linha >> 2] >> (4 * (linha & 3)) & 7) == porta && (sobe ? ex_rtsr : ex_ftsr) >> linha & ex_imr >> linha & 1) { ex_pr |= 1u << linha; sujo = true; } }

    // ---- cão de guarda: contador desce na grade do LSI dividido; reinicia ao chegar a zero ----
    double iw_passo() const { return iw_div * 48e6 / lsi_hz; }
    void iw_recarrega(T t)
    {
        if (!iw_ligado) return;
        double p = iw_passo(); T k = t <= iw_grade ? 0 : (T)((double)(t - iw_grade) / p);
        iw_fim = iw_grade + (T)((double)(k + iw_rl) * p); sujo = true;
    }

    // ---- acesso à memória ----
    void espera_flash() { if (m().t < f_ocupada) m().t = f_ocupada; }
    uint32_t busca(uint32_t a)
    {
        if (a < 65536) a += 0x08000000;
        if (a - 0x08000000u < 65536) { if (f_ocupada) { espera_flash(); } return flash[a & 65535] | flash[(a & 65535) + 1] << 8; }
        if (a - 0x20000000u < 8192) return ram[a & 8191] | ram[(a & 8191) + 1] << 8;
        m().reclama("execução em %08x", a); m().falhou = true; return 0;
    }
    void desvio(uint32_t a) { if (f_acr & 1) m().gasta((a & 2 ? 2 : 1) * m().lento); }
    uint32_t le(uint32_t a, int tam)
    {
        if (a & (uint32_t)(tam - 1)) { m().reclama("leitura desalinhada em %08x", a); m().falhou = true; return 0; }
        const uint8_t *p = nullptr;
        if (a - 0x20000000u < 8192) p = ram + (a & 8191);
        else if (a - 0x08000000u < 65536 || a < 65536) { p = flash + (a & 65535); espera_flash(); if (f_acr & 1) m().gasta(m().lento); }
        else if (a == 0x1FFFF7BA && tam == 2) return m().vref_cal;
        if (p) { uint32_t x = 0; for (int i = 0; i < tam; i++) x |= (uint32_t)p[i] << 8 * i; return x; }
        if (tam != 4) m().reclama("leitura de %d bytes em %08x", tam, a);
        m().eventos(m().t);
        if (a >> 28 == 4 && a < 0x48000000u) m().gasta(m().lento);
        return le_reg(a);
    }
    void poe(uint32_t a, uint32_t x, int tam)
    {
        if (a & (uint32_t)(tam - 1)) { m().reclama("escrita desalinhada em %08x", a); m().falhou = true; return; }
        if (a - 0x20000000u < 8192) { for (int i = 0; i < tam; i++) ram[(a & 8191) + (uint32_t)i] = (uint8_t)(x >> 8 * i); return; }
        m().eventos(m().t);
        if (a - 0x08000000u < 65536) { grava_flash(a & 65535, x, tam); return; }
        if (tam != 4) m().reclama("escrita de %d bytes em %08x", tam, a);
        if (a >> 28 == 4 && a < 0x48000000u) m().gasta(m().lento);
        poe_reg(a, x);
        sujo = true;
    }

    // ---- memória flash ----
    void grava_flash(uint32_t e, uint32_t x, int tam)
    {
        espera_flash();
        if (tam != 2) { m().reclama("gravação da flash com %d bytes", tam); m().falhou = true; return; }
        if (!(f_cr & 1) || f_cr & 0x80) { m().reclama("escrita na flash sem PG"); m().falhou = true; return; }
        m().gravacoes++;
        uint32_t v = flash[e] | flash[e + 1] << 8;
        if (v != 0xFFFF && (x & 0xFFFF)) { f_sr |= 4; m().reclama("gravação em endereço já usado %04x", e); return; }
        flash[e] = (uint8_t)x; flash[e + 1] = (uint8_t)(x >> 8);
        f_ocupada = m().t + t_grava; f_sr |= 0x20;
    }

    bool pede_relogio(uint32_t a) const
    {
        if (a >= 0xE0000000u) return true;                // registradores do próprio processador
        if (a >= 0x48000000u) return ahbenr >> (17 + (a >> 10 & 7)) & 1;
        switch (a & ~1023u) {
        case 0x40010000: return apb2enr & 1;
        case 0x40000400: return apb1enr & 2;        case 0x40004400: return apb1enr & 1u << 17;
            case 0x40012400: return apb2enr & 1u << 9;
        case 0x40012C00: return apb2enr & 1u << 11; case 0x40013800: return apb2enr & 1u << 14; case 0x40014400: return apb2enr & 1u << 17;
        default: return true;
        }
    }
    static int qual_serial(uint32_t a) { uint32_t b = a & ~1023u; return b == 0x40013800 ? 0 : b == 0x40004400 ? 1 : -1; }
    static uint32_t troca(uint32_t velho, uint32_t x, uint32_t podem) { return (velho & ~podem) | (x & podem); }
    void confere(const char *q, uint32_t x, uint32_t podem) { if (x & ~podem) m().reclama("bits reservados em %s: %08x", q, x & ~podem); }

    Tempo *qual_tim(uint32_t a) { uint32_t b = a & ~1023u; return b == 0x40012C00 ? &tim1 : b == 0x40000400 ? &tim3 : b == 0x40014400 ? &tim16 : nullptr; }

    uint32_t le_reg(uint32_t a)
    {
        uint32_t d = a & 1023; T t = m().t;
        if (!pede_relogio(a)) { m().reclama("leitura sem relógio em %08x", a); return 0; }
        if (a >= 0x48000000u && a < 0x48000C00u) {
            Porta &p = g[a >> 10 & 3];
            switch (d) { case 0: return p.moder; case 4: return p.otyper; case 8: return p.ospeedr; case 12: return p.pupdr; case 16: return m().idr((int)(a >> 10 & 3)); case 20: return p.odr; case 24: case 40: return 0; case 32: return p.afr[0]; case 36: return p.afr[1]; }
        } else if (Tempo *q = qual_tim(a)) {
            switch (d) { case 0: return q->cr1; case 4: return q->cr2; case 12: return q->dier; case 16: return q->sr; case 20: return 0; case 24: return q->ccmr1; case 28: return q->ccmr2; case 32: return q->ccer; case 36: return q->conta(t); case 40: return q->psc_p; case 44: return q->arr_p; case 48: return 0; case 52: case 56: case 60: case 64: return q->ccr_p[(d - 52) / 4]; case 68: return q->bdtr; }
        } else if (int k = qual_serial(a); k >= 0) {
            Serial &s = u[k];
            switch (d) { case 0: return s.cr1; case 4: return s.cr2; case 8: return s.cr3; case 12: return s.brr; case 28: return s.isr; case 36: s.isr &= ~(1u << 5); sujo = true; return s.rdr; case 40: return s.tdr; }
        } else switch (a) {
        case 0x40021000: return rcc_cr | (t >= pll_pronto || t < pll_cai ? 1u << 25 : 0) | (t >= hse_pronto ? 1u << 17 : 0);
        case 0x40021008: return (uint32_t)cssf << 7;  case 0x4002102C: return rcc_cfgr2;
        case 0x40021004: return rcc_cfgr;  case 0x40021014: return ahbenr;  case 0x40021018: return apb2enr;  case 0x4002101C: return apb1enr;
        case 0x40022000: return f_acr;  case 0x4002200C: return f_sr | (t < f_ocupada ? 1 : 0);
        case 0x40022010: if (t >= f_ocupada) f_cr &= ~0x40u; return f_cr;
        case 0x40010008: case 0x4001000C: case 0x40010010: case 0x40010014: return ex_porta[(a - 0x40010008) / 4];
        case 0x40010400: return ex_imr;  case 0x40010404: return ex_emr;  case 0x40010408: return ex_rtsr;  case 0x4001040C: return ex_ftsr;  case 0x40010414: return ex_pr;
        case 0x4000300C: return (t < iw_pvu ? 1 : 0) | (t < iw_rvu ? 2 : 0);  case 0x40003004: return iw_pr;  case 0x40003008: return iw_rlr;
        case 0x40012400: return a_isr;  case 0x40012408: return a_cr;  case 0x4001240C: return a_cfgr1;  case 0x40012410: return a_cfgr2;  case 0x40012414: return a_smpr;  case 0x40012428: return a_chselr;
        case 0x40012440: a_isr &= ~4u; sujo = true; return a_dr;  case 0x40012708: return a_ccr;
        case 0xE000E010: { uint32_t x = st_ctrl; st_ctrl &= ~(1u << 16); return x; }  case 0xE000E014: return st_load;  case 0xE000E018: return st_val(t);
        case 0xE000E100: return nv_hab;  case 0xE000E200: return nv_pend;
        case 0xE000ED04: if (sujo) linhas(); return (uint32_t)st_pend << 26 | (uint32_t)(nv_pend != 0) << 22 | exc_espera << 12 | m().ipsr;
        case 0xE000ED1C: return shpr2;  case 0xE000ED20: return shpr3;
        default: if (a >= 0xE000E400 && a < 0xE000E420) { uint32_t x = 0; for (int i = 0; i < 4; i++) x |= (uint32_t)nv_pri[(a & 31) + (uint32_t)i] << 8 * i; return x; }
        }
        m().reclama("leitura em endereço não modelado %08x", a); m().falhou = a >= 0x50000000u && a < 0xE0000000u; return 0;
    }

    void poe_reg(uint32_t a, uint32_t x)
    {
        uint32_t d = a & 1023; T t = m().t;
        if (!pede_relogio(a)) { m().reclama("escrita sem relógio em %08x", a); return; }
        if (a >= 0x48000000u && a < 0x48000C00u) {
            Porta &p = g[a >> 10 & 3];
            switch (d) {
            case 0: p.moder = x; break;  case 4: confere("OTYPER", x, 0xFFFF); p.otyper = x; break;  case 8: p.ospeedr = x; break;  case 12: p.pupdr = x; break;
            case 20: p.odr = x & 0xFFFF; break;  case 24: p.odr = (p.odr & ~(x >> 16)) | (x & 0xFFFF); break;  case 40: confere("BRR", x, 0xFFFF); p.odr &= ~x; break;
            case 32: p.afr[0] = x; break;  case 36: p.afr[1] = x; break;  default: goto nada;
            }
            m().pinos(t); return;
        }
        if (Tempo *q = qual_tim(a)) {
            bool um = q == &tim1; uint32_t antes = q->cr1 & 1;
            switch (d) {
            case 0:
                confere("TIM CR1", x, um ? 0x3FF : q == &tim3 ? 0x3FF : 0x38F);
                if (x & 0x70) m().reclama("modo de contagem não modelado");
                q->cnt = q->conta(t); if (antes && t > q->tb) q->tb += (t - q->tb) / q->tique() * q->tique();
                q->cr1 = x; if ((x & 1) && !antes) q->tb = t + q->div;
                break;
            case 4: confere("TIM CR2", x, 0x7FFD); q->cr2 = x; break;
            case 12: confere("TIM DIER", x, 0x7FFF); if (x & 0x80) m().reclama("interrupção do freio não modelada"); q->dier = x; break;
            case 16: q->sr &= x; if (um) freia(); break;                                    // bits reservados em 1 no SR: prática normal, sem efeito
            case 20: confere("TIM EGR", x, 0xFF); if (x & ~1u) m().reclama("EGR não modelado"); if (x & 1) q->ug(t); break;
            case 24: if (x & 0x0303) m().reclama("canal de entrada não modelado"); q->ccmr1 = x; break;
            case 28: if (x & 0x0303) m().reclama("canal de entrada não modelado"); q->ccmr2 = x; break;
            case 32: confere("TIM CCER", x, 0x3FFF); if (x & 0x0CCC) m().reclama("saída complementar não modelada"); q->ccer = x; break;
            case 36: q->cnt = x & 0xFFFF; q->tb = t; break;
            case 40: confere("TIM PSC", x, 0xFFFF); q->psc_p = x; break;
            case 44: confere("TIM ARR", x, 0xFFFF); q->arr_p = x; if (!(q->cr1 & 0x80)) { q->cnt = q->conta(t); if (q->cnt > x) m().reclama("ARR abaixo do contador"); q->arr = x; } break;
            case 52: case 56: case 60: case 64: {
                int i = (int)(d - 52) / 4; confere("TIM CCR", x, 0xFFFF); if (q == &tim16 && i) goto nada;
                q->ccr_p[i] = x;
                if (!q->preload(i)) { uint32_t n = q->conta(t); if (antes) { q->tb += (n - q->cnt) * q->tique(); q->cnt = n; } q->ccr[i] = x; if (x == n) q->sr |= 2u << i; }
                break;
            }
            case 68: if (!q->tem_moe) goto nada; if (x & (um ? 0x4300 : 0x7300)) m().reclama("BDTR: trava, volta automática ou freio não modelados"); q->bdtr = x; if (um) freia(); break;
            default: goto nada;
            }
            m().pinos(t); return;
        }
        if (int k = qual_serial(a); k >= 0) {
            Serial &s = u[k];
            switch (d) {
            case 0: confere("USART CR1", x, 0x0FFFFFFD); if (x & 0x1000D702 & ~0x1u) m().reclama("modo da USART não modelado"); s.cr1 = x; return;
            case 12: if (s.cr1 & 1) m().reclama("BRR com a USART ligada"); s.brr = x; return;
            case 32: confere("USART ICR", x, 0x20A5F); s.isr &= ~(x & 0x5F); return;
            case 40:
                if ((s.cr1 & 9) != 9) m().reclama("TDR sem transmissor"); if (!(s.isr & 1u << 7)) m().reclama("TDR escrito cheio");
                s.isr &= ~(1u << 6);
                if (!s.enviando) { s.enviando = true; s.desl = x & 255; s.tx_fim = t + 10 * s.brr * div_cpu; } else { s.tdr = x & 255; s.isr &= ~(1u << 7); }
                return;
            default: goto nada;
            }
        }
        switch (a) {
        case 0x40021000: {
            confere("RCC CR", x, 0x030FFFFB); if (x & 1u << 18) m().reclama("HSEBYP não modelado");
            uint32_t liga = x & ~rcc_cr, tira = rcc_cr & ~x;
            if (tira & 1u << 24 && (rcc_cfgr & 12) == 8) { m().reclama("PLL desligado em uso"); x |= 1u << 24; tira &= ~(1u << 24); }
            if (tira & 1u << 16 && roda_no_cristal()) { m().reclama("HSE desligado em uso"); x |= 1u << 16; tira &= ~(1u << 16); }
            if (liga & 1u << 16 && cristal_vivo) { hse_pronto = t + cristal_parte + 32 * US; if (cristal_dura != NUNCA_T) hse_fim = hse_pronto + cristal_dura; }
            if (tira & 1u << 16) { hse_pronto = hse_fim = css_em = NUNCA_T; parado = false; }
            if (liga & 1u << 19) { if (t < hse_pronto) m().reclama("CSS ligado sem o cristal pronto"); if (parado) css_em = t + css_demora; }
            if (liga & 1u << 24) {
                if (t < pll_cai) m().reclama("PLL ligado de novo antes de parar");
                bool ha = !hse_no_pll() || t >= hse_pronto; if (!ha) m().reclama("PLL ligado sem o cristal pronto"); pll_pronto = ha && !(parado && hse_no_pll()) ? t + 100 * US : NUNCA_T;
            }
            if (tira & 1u << 24) { if (t >= pll_pronto) pll_cai = t + 2 * US; pll_pronto = NUNCA_T; }      // 2 us: suposição
            rcc_cr = x & ~(1u << 25 | 1u << 17); return;
        }
        case 0x40021008: if (x & ~(1u << 23)) m().reclama("RCC CIR: só o CSS é modelado"); if (x & 1u << 23) cssf = false; return;
        case 0x4002102C: confere("RCC CFGR2", x, 15); if (rcc_cr & 1u << 24) m().reclama("PREDIV mudado com o PLL ligado"); rcc_cfgr2 = x; return;
        case 0x40021004: {
            confere("RCC CFGR", x, 0x7F3D7F7Fu & ~0x100000u | 0x3C0000u);
            if ((rcc_cr & 1u << 24 || t < pll_cai) && (x ^ rcc_cfgr) & 0x3F0000) m().reclama("PLL mudado em funcionamento");
            if (x & 1) m().reclama("HSE direto não modelado");
            x = (x & ~12u) | (rcc_cfgr & 12);
            if ((x & 3) == 2 && (rcc_cfgr & 12) != 8) {
                if (t < pll_pronto) m().reclama("troca para o PLL antes de ele travar");
                if (!(f_acr & 1)) m().reclama("48 MHz sem espera na flash");
                uint32_t mul = (x >> 18 & 15) + 2; if (mul > 16) mul = 16;
                if ((x >> 16 & 1 ? 16 * mul : 4 * mul * (rcc_cfgr2 + 1)) != 48 * (rcc_cfgr2 + 1)) m().reclama("PLL fora de 48 MHz: x%u", mul);
                if (x & 0x7F0) m().reclama("divisores de barramento não modelados");
                muda_relogio(t, 1); if (parado && x >> 16 & 1) muda_relogio(t, 0); x |= 8;
            }
            rcc_cfgr = x; return;
        }
        case 0x40021014: confere("AHBENR", x, 0x005E0055); ahbenr = x; return;
        case 0x40021018: confere("APB2ENR", x, 0x00475A01); apb2enr = x; return;
        case 0x4002101C: confere("APB1ENR", x, 0x10624912); apb1enr = x; return;
        case 0x40022000: confere("FLASH ACR", x, 0x31); f_acr = x & 0x11 | (x & 0x10 ? 0x20 : 0); return;
        case 0x40022004:
            if (f_presa || x != (f_chave ? 0xCDEF89ABu : 0x45670123u)) { f_presa = true; m().reclama("chave errada da flash"); m().falhou = true; return; }
            if (f_chave++) { f_cr &= ~0x80u; f_chave = 0; } return;
        case 0x4002200C: confere("FLASH SR", x, 0x35); if (t < f_ocupada) m().reclama("FLASH SR escrito com BSY"); f_sr &= ~(x & 0x34); return;
        case 0x40022010:
            confere("FLASH CR", x, 0x36F7); if (t < f_ocupada) { m().reclama("FLASH CR escrito com BSY"); return; }
            if (f_cr & 0x80) { m().reclama("FLASH CR escrito com a trava fechada"); return; }
            f_cr = x;
            if (x & 0x40) {
                if ((x & 0x37) != 2) { m().reclama("operação de apagar não modelada"); return; }
                uint32_t p = f_ar - 0x08000000u; if (p >= 65536) { m().reclama("apagar fora da flash"); return; }
                memset(flash + (p & ~1023u), 0xFF, 1024); m().apagadas++; f_ocupada = t + t_apaga; f_sr |= 0x20; m().pagina_apagada = p >> 10;
            }
            return;
        case 0x40022014: if (t < f_ocupada) m().reclama("FLASH AR escrito com BSY"); f_ar = x; return;
        case 0x40010008: case 0x4001000C: case 0x40010010: case 0x40010014: confere("EXTICR", x, 0xFFFF); ex_porta[(a - 0x40010008) / 4] = x; return;
        case 0x40010400: ex_imr = x; return;  case 0x40010404: ex_emr = x; return;
        case 0x40010408: confere("RTSR", x, 0xBFFFF); ex_rtsr = x; return;  case 0x4001040C: confere("FTSR", x, 0xBFFFF); ex_ftsr = x; return;
        case 0x40010414: confere("EXTI PR", x, 0xBFFFF); ex_pr &= ~x; return;
        case 0x40003000:
            iw_aberto = x == 0x5555;
            if (x == 0xCCCC) { if (!iw_ligado) { iw_ligado = true; iw_grade = t + 85 * US; iw_recarrega(t); } }
            else if (x == 0xAAAA) iw_recarrega(t); else if (x != 0x5555) m().reclama("chave do cão desconhecida");
            return;
        case 0x40003004: case 0x40003008: {
            bool pr = a == 0x40003004; T &q = pr ? iw_pvu : iw_rvu;
            if (!iw_aberto) { m().reclama("cão escrito sem 0x5555"); return; } if (t < q) { m().reclama("cão escrito durante a atualização"); return; }
            confere("IWDG", x, pr ? 7 : 0xFFF); q = std::max(t, iw_grade) + (T)(5 * 48e6 / lsi_hz);
            if (pr) { iw_pr = x; iw_div = 4 << std::min(x, 6u); } else iw_rlr = iw_rl = x;
            return;                                                        // vale na próxima recarga
        }
        case 0x40012400: confere("ADC ISR", x, 0x9F); a_isr &= ~x; return;
        case 0x40012408:
            confere("ADC CR", x, 0x80000017);
            if (x & 1u << 31 && !(a_cr & 1u << 31)) { if (a_cr & 1) m().reclama("calibração com o ADC ligado"); if (!(a_cfgr2 >> 30)) m().reclama("ADC com relógio próprio não modelado"); a_cr |= 1u << 31; a_cal_fim = t + 83 * 4 * div_cpu; a_adc_calibrado = true; return; }
            if (x & 1 && !(a_cr & 1)) { if (a_cr & 1u << 31 || t < a_livre) { m().adens_cedo++; return; } a_cr |= 1; a_pronto = t + 14 * 4 * div_cpu; }
            if (x & 4 && !(a_cr & 4)) {
                if (!(a_isr & 1)) m().reclama("ADSTART sem ADRDY"); if (!a_adc_calibrado) m().reclama("ADC sem calibração"); if (!a_chselr) m().reclama("ADC sem canal");
                static const double s[8] = { 1.5, 7.5, 13.5, 28.5, 41.5, 55.5, 71.5, 239.5 };
                a_cr |= 4; a_conv = t + (T)((2.625 + s[a_smpr] + 12.5) * 4 * div_cpu);
                if (a_chselr & 1u << 17) { if (!(a_ccr & 1u << 22)) m().reclama("VREFINT sem VREFEN"); if (s[a_smpr] / 12 < 4) m().reclama("amostra curta de VREFINT"); }
            }
            if (x & 0x12) m().reclama("ADC: parar e desligar não modelados");
            return;
        case 0x4001240C: confere("ADC CFGR1", x, 0x7CC1FDFF); if (a_cr & 4) m().reclama("CFGR1 com conversão"); if (x & ~(1u << 12)) m().reclama("CFGR1 não modelado"); a_cfgr1 = x; return;
        case 0x40012410: if (a_cr) m().reclama("CKMODE com o ADC ligado"); if (x != 0x80000000u) m().reclama("CKMODE não modelado"); a_cfgr2 = x; return;
        case 0x40012414: confere("SMPR", x, 7); if (a_cr & 4) m().reclama("SMPR com conversão"); a_smpr = x; return;
        case 0x40012428: confere("CHSELR", x, 0x7FFFF); if (a_cr & 4) m().reclama("CHSELR com conversão"); a_chselr = x; return;
        case 0x40012708: confere("ADC CCR", x, 0xC00000); if (a_cr & 4) m().reclama("ADC CCR com conversão"); a_ccr = x; return;
        case 0xE000E010: confere("SysTick CTRL", x, 7); if ((x & 5) == 1) m().reclama("SysTick com relógio externo"); if (x & 1 && !(st_ctrl & 1)) { st_ref = t + div_cpu; st_feito = st_ref + (T)st_load * div_cpu; } st_ctrl = x; return;
        case 0xE000E014: confere("SysTick LOAD", x, 0xFFFFFF); st_load = x; return;
        case 0xE000E018: if (st_ctrl & 1) { st_ref = t + div_cpu; st_feito = st_ref + (T)st_load * div_cpu; } st_ctrl &= ~(1u << 16); return;
        case 0xE000E100: nv_hab |= x; return;  case 0xE000E180: nv_hab &= ~x; return;  case 0xE000E200: nv_pend |= x; return;  case 0xE000E280: nv_pend &= ~x; return;
        case 0xE000ED1C: shpr2 = x; return;  case 0xE000ED20: shpr3 = x; return;
        default: if (a >= 0xE000E400 && a < 0xE000E420) { for (int i = 0; i < 4; i++) nv_pri[(a & 31) + (uint32_t)i] = (uint8_t)(x >> 8 * i & 0xC0); return; }
        }
    nada:
        m().reclama("escrita em endereço não modelado %08x", a); m().falhou = a >= 0x50000000u && a < 0xE0000000u;
    }
    uint32_t f_ar; bool a_adc_calibrado;
};
