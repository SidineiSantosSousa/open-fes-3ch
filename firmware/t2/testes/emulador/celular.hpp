// Celular, ou PC no cabo: cifra, quadros e sessão, escritos de novo a partir de nucleo/protocolo.c. Nada é ligado com o código do aparelho.
#pragma once
#include "processador.hpp"
#include <array>
#include <deque>
#include <string>
#include <vector>

namespace cifra {
inline uint8_t vezes(uint8_t a, uint8_t b) { uint8_t p = 0; while (b) { if (b & 1) p ^= a; a = (uint8_t)(a << 1 ^ (a & 128 ? 0x1B : 0)); b >>= 1; } return p; }
inline const std::array<uint8_t, 256> &caixa()             // tabela S calculada pela definição, não copiada
{
    static const std::array<uint8_t, 256> s = [] {
        std::array<uint8_t, 256> q{};
        for (int i = 0; i < 256; i++) {
            uint8_t inv = 0; for (int j = 1; j < 256 && i; j++) if (vezes((uint8_t)i, (uint8_t)j) == 1) inv = (uint8_t)j;
            uint8_t x = inv; for (int k = 1; k < 5; k++) x ^= (uint8_t)(inv << k | inv >> (8 - k));
            q[(size_t)i] = x ^ 0x63;
        }
        return q;
    }();
    return s;
}
typedef std::array<uint8_t, 16> B16;
inline B16 aes(const B16 &chave, B16 s)
{
    const auto &S = caixa(); uint8_t w[176]; memcpy(w, chave.data(), 16); uint8_t rc = 1;
    for (int i = 16; i < 176; i += 4) {
        uint8_t q[4]; memcpy(q, w + i - 4, 4);
        if (i % 16 == 0) { uint8_t z = q[0]; q[0] = S[q[1]] ^ rc; q[1] = S[q[2]]; q[2] = S[q[3]]; q[3] = S[z]; rc = vezes(rc, 2); }
        for (int k = 0; k < 4; k++) w[i + k] = w[i - 16 + k] ^ q[k];
    }
    for (int i = 0; i < 16; i++) s[(size_t)i] ^= w[i];
    for (int v = 1; v <= 10; v++) {
        B16 q; for (int c = 0; c < 4; c++) for (int l = 0; l < 4; l++) q[(size_t)(4 * c + l)] = S[s[(size_t)(4 * ((c + l) % 4) + l)]];
        if (v < 10) for (int c = 0; c < 4; c++) { uint8_t *p = &q[(size_t)(4 * c)], a[4]; memcpy(a, p, 4); for (int l = 0; l < 4; l++) p[l] = vezes(a[l], 2) ^ vezes(a[(l + 1) % 4], 3) ^ a[(l + 2) % 4] ^ a[(l + 3) % 4]; }
        for (int i = 0; i < 16; i++) s[(size_t)i] = q[(size_t)i] ^ w[16 * v + i];
    }
    return s;
}
inline B16 cmac(const B16 &k, const std::vector<uint8_t> &d)
{
    auto dobra = [](B16 x) { B16 y; for (int i = 0; i < 16; i++) y[(size_t)i] = (uint8_t)(x[(size_t)i] << 1 | (i < 15 ? x[(size_t)i + 1] >> 7 : 0)); if (x[0] & 128) y[15] ^= 0x87; return y; };
    B16 k1 = dobra(aes(k, B16{})), k2 = dobra(k1), x{};
    size_t blocos = d.empty() ? 1 : (d.size() + 15) / 16;
    for (size_t b = 0; b < blocos; b++) {
        B16 q{}; size_t n = std::min<size_t>(16, d.size() - b * 16); if (n) memcpy(q.data(), d.data() + b * 16, n);
        if (b + 1 == blocos) { const B16 &z = n == 16 ? k1 : k2; if (n < 16) q[n] = 0x80; for (size_t i = 0; i < 16; i++) q[i] ^= z[i]; }
        for (size_t i = 0; i < 16; i++) x[i] ^= q[i];
        x = aes(k, x);
    }
    return x;
}
inline uint16_t crc(const uint8_t *d, size_t n) { uint16_t c = 0xFFFF; while (n--) { c ^= (uint16_t)(*d++ << 8); for (int i = 0; i < 8; i++) c = (uint16_t)(c & 0x8000 ? c << 1 ^ 0x1021 : c << 1); } return c; }
}

struct Celular {
    cifra::B16 chave_ap{}, chave{};
    std::array<uint8_t, 8> app{}, sorte{};
    uint32_t conta = 0, do_ap = 0;
    bool aberta = false, vivo = false;
    T prox_vivo = 0;
    std::string linha;
    uint8_t recusa = 0, resp_tipo = 0, resp = 0; uint32_t extra = 0, respostas = 0, erros = 0;
    std::vector<uint8_t> estado; uint32_t estados = 0;
    std::vector<uint8_t> aviso; uint32_t avisos = 0, soltas = 0;           // o que o cabo recebe sem assinatura: AVISO e a resposta de PARAR

    std::vector<uint8_t> monta(const cifra::B16 &k, uint8_t sentido, uint8_t tipo, uint32_t n, const std::vector<uint8_t> &d) const
    {
        std::vector<uint8_t> q = { 1, tipo, (uint8_t)n, (uint8_t)(n >> 8), (uint8_t)(n >> 16), (uint8_t)(n >> 24), (uint8_t)d.size() };
        q.insert(q.end(), d.begin(), d.end());
        std::vector<uint8_t> a = { sentido }; a.insert(a.end(), q.begin(), q.end());
        auto m = cifra::cmac(k, a); q.insert(q.end(), m.begin(), m.begin() + 8);
        uint16_t c = cifra::crc(q.data(), q.size()); q.push_back((uint8_t)c); q.push_back((uint8_t)(c >> 8));
        return q;
    }
    static std::string texto(const std::vector<uint8_t> &q)
    {
        static const char *A = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        std::string s = "~"; uint32_t a = 0; int b = 0;
        for (uint8_t x : q) { a = a << 8 | x; b += 8; while (b >= 6) { b -= 6; s += A[a >> b & 63]; } }
        if (b) s += A[a << (6 - b) & 63];
        return s + "\n";
    }
    std::string ola()
    {
        for (auto &x : sorte) x = (uint8_t)(x * 31 + 17 + conta);
        std::vector<uint8_t> d(app.begin(), app.end()); d.insert(d.end(), sorte.begin(), sorte.end());
        aberta = false; return texto(monta(chave_ap, 'A', 1, 0, d));
    }
    std::string ordem(uint8_t tipo, const std::vector<uint8_t> &d = {})    // toda ordem, menos CONFIRMA e PARAR, cita a última mensagem ouvida
    {
        std::vector<uint8_t> e;
        if (tipo != 2 && tipo != 9) e = { (uint8_t)do_ap, (uint8_t)(do_ap >> 8), (uint8_t)(do_ap >> 16), (uint8_t)(do_ap >> 24) };
        e.insert(e.end(), d.begin(), d.end()); if (e.size() > 56) e.resize(56);
        return texto(monta(chave, 'A', tipo, ++conta, e));
    }

    static std::string solto(uint8_t tipo)                 // quadro sem assinatura: OLHAR e PARAR pelo cabo
    {
        std::vector<uint8_t> q(15); q[0] = 1; q[1] = tipo; uint16_t c = cifra::crc(q.data(), 15); q.push_back((uint8_t)c); q.push_back((uint8_t)(c >> 8)); return texto(q);
    }

    std::string chega(char c)                              // devolve o que o celular quer mandar de volta
    {
        if (c != '\n') { linha += c; return ""; }
        std::string s; s.swap(linha);
        size_t p = s.rfind('~'); if (p == std::string::npos) return "";
        std::vector<uint8_t> q; uint32_t a = 0; int b = 0;
        for (p++; p < s.size(); p++) {
            char x = s[p]; int v = x >= 'A' && x <= 'Z' ? x - 'A' : x >= 'a' && x <= 'z' ? x - 'a' + 26 : x >= '0' && x <= '9' ? x - '0' + 52 : x == '-' ? 62 : x == '_' ? 63 : -1;
            if (v < 0) { erros++; return ""; }
            a = a << 6 | (uint32_t)v; b += 6; if (b >= 8) { b -= 8; q.push_back((uint8_t)(a >> b)); }
        }
        if (q.size() < 17 || q.size() != 17u + q[6] || cifra::crc(q.data(), q.size() - 2) != (q[q.size() - 2] | q[q.size() - 1] << 8)) { erros++; return ""; }
        uint32_t n = q[2] | q[3] << 8 | q[4] << 16 | (uint32_t)q[5] << 24; std::vector<uint8_t> d(q.begin() + 7, q.begin() + 7 + q[6]);
        if (q[1] == 0x82) { recusa = d[0]; return ""; }
        if (q[1] == 0x92) { aviso = d; avisos++; return ""; }
        if (q[1] == 0x90 && !n) { soltas++; resp_tipo = d[0]; resp = d[1]; return ""; }
        bool des = q[1] == 0x81;
        if (monta(des ? chave_ap : chave, 'D', q[1], n, d) != q) { erros++; return ""; }
        if (des) {
            if (memcmp(d.data() + 16, sorte.data(), 8)) { erros++; return ""; }
            std::vector<uint8_t> z = { 'S' }; z.insert(z.end(), app.begin(), app.end()); z.insert(z.end(), sorte.begin(), sorte.end()); z.insert(z.end(), d.begin() + 8, d.begin() + 16);
            chave = cifra::cmac(chave_ap, z); conta = do_ap = 0;
            return ordem(2);
        }
        if (n <= do_ap) { erros++; return ""; }
        do_ap = n;
        if (q[1] == 0x91) { estado = d; estados++; }
        if (q[1] == 0x90) { respostas++; resp_tipo = d[0]; resp = d[1]; extra = d[6] | d[7] << 8; if (d[0] == 2) aberta = true; }
        return "";
    }
};
