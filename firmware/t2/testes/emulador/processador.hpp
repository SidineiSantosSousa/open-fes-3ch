// Cortex-M0: todas as instruções Thumb do ARMv6-M, exceções com prioridade e contagem de ciclos.
// Ciclos: tabela do manual do Cortex-M0 (multiplicação em 1 ciclo). A espera da memória flash é aproximada.
#pragma once
#include <cstdint>
#include <cstdio>
#include <cstring>

typedef uint64_t T;                 // tempo em 1/48 de microssegundo: um ciclo a 48 MHz
constexpr T US = 48, MS = 48000;

// M é a máquina em volta: precisa ter le(), poe(), busca(), prio_pendente() e assume().
template <class M> struct Processador {
    uint32_t r[15], pc;
    bool n, z, c, v;
    uint32_t primask, ipsr;         // ipsr: número da exceção em curso, 0 no programa comum
    bool dorme, morto;              // morto: falha dentro da falha (lockup)
    uint32_t sp_min;
    bool encadeia;

    M &m() { return *static_cast<M *>(this); }
    void nz(uint32_t x) { n = x >> 31; z = x == 0; }
    uint32_t soma(uint32_t a, uint32_t b, uint32_t vem, bool flags = true)
    {
        uint64_t s = (uint64_t)a + b + vem; uint32_t x = (uint32_t)s;
        if (flags) { nz(x); c = s >> 32; v = (~(a ^ b) & (a ^ x)) >> 31; }
        return x;
    }
    uint32_t xpsr() const { return (uint32_t)n << 31 | (uint32_t)z << 30 | (uint32_t)c << 29 | (uint32_t)v << 28 | 1u << 24 | ipsr; }
    bool passa(unsigned cond) const
    {
        bool x;
        switch (cond >> 1) {
        case 0: x = z; break;  case 1: x = c; break;  case 2: x = n; break;  case 3: x = v; break;
        case 4: x = c && !z; break;  case 5: x = n == v; break;  default: x = n == v && !z; break;
        }
        return (cond & 1) ? !x : x;
    }

    void entra(uint32_t exc)        // guarda os 8 registradores e salta para o vetor
    {
        uint32_t s = r[13], alinha = s >> 2 & 1u;
        s = (s - 32) & ~7u;
        const uint32_t q[8] = { r[0], r[1], r[2], r[3], r[12], r[14], pc, xpsr() | alinha << 9 };
        for (int i = 0; i < 8; i++) m().poe(s + 4u * i, q[i], 4);
        r[13] = s; if (s < sp_min) sp_min = s;
        r[14] = ipsr ? 0xFFFFFFF1u : 0xFFFFFFF9u;
        m().gasta(encadeia ? 6 : 16); encadeia = false;
        if (m().falhou) { m().falhou = false; morto = true; return; }
        ipsr = exc; dorme = false;
        uint32_t d = m().le(4 * exc, 4);
        pc = d & ~1u; m().gasta(1);
        if (!(d & 1u)) m().falhou = true;
    }
    void volta(uint32_t lr)
    {
        uint32_t s = r[13], q[8];
        for (int i = 0; i < 8; i++) q[i] = m().le(s + 4u * i, 4);
        m().fim_de(ipsr);
        for (int i = 0; i < 4; i++) r[i] = q[i];
        r[12] = q[4]; r[14] = q[5]; pc = q[6] & ~1u;
        n = q[7] >> 31; z = q[7] >> 30 & 1; c = q[7] >> 29 & 1; v = q[7] >> 28 & 1; ipsr = q[7] & 63u;
        r[13] = s + 32 + (q[7] >> 9 & 1u) * 4;
        if ((lr & 15u) == 13 || ((lr & 15u) == 9) != (ipsr == 0)) m().falhou = true;
        if (m().ha_pendente()) encadeia = true; else m().gasta(12);
    }
    void salta(uint32_t d)          // BX, BLX e POP com PC
    {
        if (ipsr && (d >> 28) == 15) { volta(d); return; }
        if (!(d & 1u)) { m().falhou = true; return; }
        pc = d & ~1u; m().desvio(pc);
    }

    void passo()                    // executa uma instrução
    {
        M &k = m();
        uint32_t aqui = pc, op = k.busca(pc);
        if (k.falhou) return;
        pc += 2; k.gasta(1);
        uint32_t d = op & 7, a = op >> 3 & 7, b = op >> 6 & 7, i5 = op >> 6 & 31, i8 = op & 255, x;
        switch (op >> 11) {
        case 0: x = r[a]; if (i5) { c = x >> (32 - i5) & 1; x <<= i5; } r[d] = x; nz(x); return;
        case 1: x = r[a]; if (i5) { c = x >> (i5 - 1) & 1; x >>= i5; } else { c = x >> 31; x = 0; } r[d] = x; nz(x); return;
        case 2: { int32_t s = (int32_t)r[a]; c = i5 ? s >> (i5 - 1) & 1 : s >> 31 & 1; x = (uint32_t)(s >> (i5 ? i5 : 31)); r[d] = x; nz(x); return; }
        case 3: {
            uint32_t y = op & 1u << 10 ? b : r[b];
            r[d] = op & 1u << 9 ? soma(r[a], ~y, 1) : soma(r[a], y, 0); return;
        }
        case 4: r[op >> 8 & 7] = i8; nz(i8); return;
        case 5: (void)soma(r[op >> 8 & 7], ~i8, 1); return;
        case 6: x = op >> 8 & 7; r[x] = soma(r[x], i8, 0); return;
        case 7: x = op >> 8 & 7; r[x] = soma(r[x], ~i8, 1); return;
        case 8: if (!(op & 1u << 10)) conta(op, d, a); else registro_alto(op, aqui); return;
        case 9: r[op >> 8 & 7] = k.le((aqui + 4 & ~3u) + i8 * 4, 4); k.gasta(1); return;
        case 10: case 11: {
            uint32_t e = r[a] + r[b]; k.gasta(1);
            switch (op >> 9 & 7) {
            case 0: k.poe(e, r[d], 4); break;  case 1: k.poe(e, r[d], 2); break;  case 2: k.poe(e, r[d], 1); break;
            case 3: r[d] = (uint32_t)(int8_t)k.le(e, 1); break;  case 4: r[d] = k.le(e, 4); break;  case 5: r[d] = k.le(e, 2); break;
            case 6: r[d] = k.le(e, 1); break;  default: r[d] = (uint32_t)(int16_t)k.le(e, 2); break;
            }
            return;
        }
        case 12: k.gasta(1); k.poe(r[a] + i5 * 4, r[d], 4); return;
        case 13: k.gasta(1); r[d] = k.le(r[a] + i5 * 4, 4); return;
        case 14: k.gasta(1); k.poe(r[a] + i5, r[d], 1); return;
        case 15: k.gasta(1); r[d] = k.le(r[a] + i5, 1); return;
        case 16: k.gasta(1); k.poe(r[a] + i5 * 2, r[d], 2); return;
        case 17: k.gasta(1); r[d] = k.le(r[a] + i5 * 2, 2); return;
        case 18: k.gasta(1); k.poe(r[13] + i8 * 4, r[op >> 8 & 7], 4); return;
        case 19: k.gasta(1); r[op >> 8 & 7] = k.le(r[13] + i8 * 4, 4); return;
        case 20: r[op >> 8 & 7] = (aqui + 4 & ~3u) + i8 * 4; return;
        case 21: r[op >> 8 & 7] = r[13] + i8 * 4; return;
        case 22: case 23: diversas(op, d, a); return;
        case 24: {                                                  // STMIA
            uint32_t base = op >> 8 & 7, e = r[base];
            for (unsigned i = 0; i < 8; i++) if (i8 >> i & 1) { k.poe(e, r[i], 4); e += 4; k.gasta(1); }
            r[base] = e; return;
        }
        case 25: {                                                  // LDMIA
            uint32_t base = op >> 8 & 7, e = r[base];
            for (unsigned i = 0; i < 8; i++) if (i8 >> i & 1) { uint32_t y = k.le(e, 4); e += 4; k.gasta(1); r[i] = y; }
            if (!(i8 >> base & 1)) r[base] = e;
            return;
        }
        case 26: case 27: {
            unsigned cond = op >> 8 & 15;
            if (cond == 15) { k.gasta(0); k.chamada_svc(); return; }
            if (cond == 14) { k.falhou = true; return; }            // UDF
            if (passa(cond)) { pc = aqui + 4 + (uint32_t)((int32_t)(int8_t)i8 * 2); k.gasta(2); k.desvio(pc); }
            return;
        }
        case 28: pc = aqui + 4 + (uint32_t)(((int32_t)(op << 21) >> 21) * 2); k.gasta(2); k.desvio(pc); return;
        case 30: {
            uint32_t o2 = k.busca(pc); pc += 2;
            if ((o2 & 0xD000) == 0xD000) {                          // BL
                uint32_t s = op >> 10 & 1, i1 = !((o2 >> 13 & 1) ^ s), i2 = !((o2 >> 11 & 1) ^ s);
                uint32_t e = s << 24 | i1 << 23 | i2 << 22 | (op & 1023) << 12 | (o2 & 2047) << 1;
                r[14] = pc | 1u; pc = aqui + 4 + (uint32_t)((int32_t)(e << 7) >> 7); k.gasta(3); k.desvio(pc); return;
            }
            if ((op & 0xFFE0) == 0xF380 && (o2 & 0xFF00) == 0x8800) { escreve_especial(o2 & 255, r[op & 15]); k.gasta(3); return; }
            if (op == 0xF3EF && (o2 & 0xF000) == 0x8000) { r[o2 >> 8 & 15] = le_especial(o2 & 255); k.gasta(3); return; }
            if (op == 0xF3BF && (o2 & 0xFF00) == 0x8F00) { k.gasta(3); return; }                  // DSB, DMB, ISB
            k.falhou = true; return;
        }
        default: k.falhou = true; return;
        }
    }

    void conta(uint32_t op, uint32_t d, uint32_t a)
    {
        uint32_t x = r[d], y = r[a], q = y & 255;
        switch (op >> 6 & 15) {
        case 0: x &= y; break;
        case 1: x ^= y; break;
        case 2: if (q) { c = q <= 32 ? x >> (32 - q) & 1 : 0; x = q < 32 ? x << q : 0; } break;
        case 3: if (q) { c = q <= 32 ? x >> (q - 1) & 1 : 0; x = q < 32 ? x >> q : 0; } break;
        case 4: if (q) { int32_t s = (int32_t)x; if (q > 31) { c = x >> 31; x = (uint32_t)(s >> 31); } else { c = x >> (q - 1) & 1; x = (uint32_t)(s >> q); } } break;
        case 5: r[d] = soma(x, y, c); return;
        case 6: r[d] = soma(x, ~y, c); return;
        case 7: if (q) { q &= 31; if (q) x = x >> q | x << (32 - q); c = x >> 31; } break;
        case 8: nz(x & y); return;
        case 9: r[d] = soma(0, ~y, 1); return;
        case 10: (void)soma(x, ~y, 1); return;
        case 11: (void)soma(x, y, 0); return;
        case 12: x |= y; break;
        case 13: x *= y; break;
        case 14: x &= ~y; break;
        default: x = ~y; break;
        }
        r[d] = x; nz(x);
    }
    void registro_alto(uint32_t op, uint32_t aqui)
    {
        uint32_t f = op >> 3 & 15, d = (op & 7) | (op >> 4 & 8);
        uint32_t y = f == 15 ? aqui + 4 : r[f];
        switch (op >> 8 & 3) {
        case 0: { uint32_t x = (d == 15 ? aqui + 4 : r[d]) + y; grava_alto(d, x); return; }
        case 1: (void)soma(d == 15 ? aqui + 4 : r[d], ~y, 1); return;
        case 2: grava_alto(d, y); return;
        default: m().gasta(2); if (op & 128) r[14] = pc | 1u; salta(y); return;
        }
    }
    void grava_alto(uint32_t d, uint32_t x)
    {
        if (d == 15) { pc = x & ~1u; m().gasta(2); m().desvio(pc); }
        else if (d == 13) { r[13] = x & ~3u; if (r[13] < sp_min) sp_min = r[13]; }
        else r[d] = x;
    }
    void diversas(uint32_t op, uint32_t d, uint32_t a)
    {
        M &k = m(); uint32_t x;
        if ((op & 0xFF00) == 0xB000) { r[13] += (op & 128 ? 0u - (op & 127) * 4 : (op & 127) * 4); if (r[13] < sp_min) sp_min = r[13]; return; }
        if ((op & 0xFF00) == 0xB200) {
            x = r[a];
            switch (op >> 6 & 3) { case 0: x = (uint32_t)(int16_t)x; break; case 1: x = (uint32_t)(int8_t)x; break; case 2: x &= 0xFFFF; break; default: x &= 255; }
            r[d] = x; return;
        }
        if ((op & 0xFE00) == 0xB400) {                              // PUSH
            uint32_t l = op & 255, nr = (uint32_t)__builtin_popcount(l) + (op >> 8 & 1), e = r[13] - 4 * nr;
            r[13] = e; if (e < sp_min) sp_min = e;
            for (unsigned i = 0; i < 8; i++) if (l >> i & 1) { k.poe(e, r[i], 4); e += 4; }
            if (op & 256) k.poe(e, r[14], 4);
            k.gasta(nr); return;
        }
        if ((op & 0xFE00) == 0xBC00) {                              // POP
            uint32_t l = op & 255, e = r[13];
            for (unsigned i = 0; i < 8; i++) if (l >> i & 1) { r[i] = k.le(e, 4); e += 4; k.gasta(1); }
            if (op & 256) { x = k.le(e, 4); r[13] = e + 4; k.gasta(3); salta(x); } else r[13] = e;
            return;
        }
        if ((op & 0xFFEF) == 0xB662) { primask = op >> 4 & 1; k.nvic_mudou(); return; }          // CPSIE, CPSID
        if ((op & 0xFF00) == 0xBA00 && (op >> 6 & 3) != 2) {
            x = r[a]; uint32_t t = __builtin_bswap32(x);
            switch (op >> 6 & 3) { case 0: x = t; break; case 1: x = t >> 16 | t << 16; break; default: x = (uint32_t)(int16_t)(t >> 16); }
            r[d] = x; return;
        }
        if ((op & 0xFF0F) == 0xBF00) {                              // NOP, YIELD, WFE, WFI, SEV
            if ((op >> 4 & 15) == 3) { k.gasta(1); dorme = true; k.adormeceu(); }
            return;
        }
        k.falhou = true;                                            // BKPT e o que não existe
    }
    uint32_t le_especial(uint32_t s)
    {
        if (s < 4) return s == 1 || s == 3 ? ipsr : xpsr() & (s == 0 || s == 2 ? 0xF000003Fu : 0);
        if (s == 5) return ipsr; if (s == 8) return r[13]; if (s == 16) return primask; return 0;
    }
    void escreve_especial(uint32_t s, uint32_t x)
    {
        if (s < 4) { n = x >> 31; z = x >> 30 & 1; c = x >> 29 & 1; v = x >> 28 & 1; }
        else if (s == 8) r[13] = x & ~3u;
        else if (s == 16) { primask = x & 1; m().nvic_mudou(); }
        else m().reclama("registrador especial %u não modelado", s);
    }
};
