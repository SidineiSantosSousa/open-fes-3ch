// O mundo em volta do STM32: placa T2 (regras-do-programa.md e circuito.md), módulo PB-03F e celular, cabo do PC, e o medidor das ondas nos pinos.
// Os números da placa são de cálculo ou simulação do projeto. Nada foi medido.
#pragma once
#include "perifericos.hpp"
#include "celular.hpp"
#include <cmath>
#include <cstdarg>
#include <map>

enum Sinal { LIGA1, LIGA2, LIGA3, POL1, POL2, POL3, CORR1, CORR2, CORR3, ARMAR, BATE, BT_LIGA, BT_TX, LED, PC_TX, SINAIS };
static const char *const NOME[SINAIS] = { "LIGA_1", "LIGA_2", "LIGA_3", "POL_1", "POL_2", "POL_3", "CORR_1", "CORR_2", "CORR_3", "ARMAR", "BATE", "BT_LIGA", "BT_TX", "LED", "PC_TX" };
// porta, pino, função alternativa aceita (DS9773, tabelas 12 e 13), temporizador, canal
struct Fio { int porta, pino, af, tim, canal; };
static const Fio FIO[SINAIS] = { { 0, 8, 2, 1, 0 }, { 0, 9, 2, 1, 1 }, { 0, 10, 2, 1, 2 }, { 1, 12, -1, 0, 0 }, { 1, 13, -1, 0, 0 }, { 0, 11, -1, 0, 0 },
    { 1, 4, 1, 3, 0 }, { 1, 5, 1, 3, 1 }, { 1, 8, 2, 16, 0 }, { 1, 3, -1, 0, 0 }, { 1, 9, -1, 0, 0 }, { 0, 12, -1, 0, 0 }, { 1, 6, 0, 99, 0 }, { 2, 13, -1, 0, 0 }, { 0, 2, 1, 99, 0 } };

struct Faixa {
    double min = 1e18, max = -1e18, soma = 0; uint64_t n = 0;
    void poe(double x) { min = std::min(min, x); max = std::max(max, x); soma += x; n++; }
    void junta(const Faixa &o) { min = std::min(min, o.min); max = std::max(max, o.max); soma += o.soma; n += o.n; }
    std::string txt(const char *u = "us") const { char b[96]; if (!n) return "sem dados"; snprintf(b, sizeof b, "%.3f a %.3f %s, média %.3f (n=%llu)", min, max, u, soma / (double)n, (unsigned long long)n); return b; }
};

struct Medidas {
    Faixa largura, intervalo, pol_antes, pol_depois, carga, periodo, entre_canais, corr_periodo, corr_aceso, bate_meio, passo, passo_n, latencia_par;
    uint64_t pulsos = 0, incompletos = 0, atrasados = 0; T dormindo = 0, inicio = 0;
    void junta(const Medidas &o)
    {
        largura.junta(o.largura); intervalo.junta(o.intervalo); pol_antes.junta(o.pol_antes); pol_depois.junta(o.pol_depois); carga.junta(o.carga); periodo.junta(o.periodo); entre_canais.junta(o.entre_canais);
        corr_periodo.junta(o.corr_periodo); corr_aceso.junta(o.corr_aceso); bate_meio.junta(o.bate_meio); passo.junta(o.passo); passo_n.junta(o.passo_n); pulsos += o.pulsos; incompletos += o.incompletos; atrasados += o.atrasados;
    }
};

struct Ilha { double v1 = 0, vset = 0, media = 0, q = 0; bool trava = false, saude = false, pronta = false, satura = false; T viva_desde = 0, lig_desde = 0; double uc_pos = 0, uc_neg = 0, ma = 0; };
struct Onda { T t; uint8_t s; Nivel n; };

struct Mundo : Processador<Mundo>, Perifericos<Mundo> {
    T t = 0, t_reset = 0;
    bool falhou = false; int lento = 1;
    T nmi_em = 0;                                                          // último NMI atendido
    uint32_t rx_perdidos = 0, gravacoes = 0, apagadas = 0, pagina_apagada = 0, adens_cedo = 0, reinicios = 0, falhas_cpu = 0;
    uint16_t vref_cal = 1526;
    std::map<std::string, uint32_t> sim;                                   // símbolos do ELF

    // ---- reclamações ----
    std::map<std::string, int> queixas; bool calado = false;           // calado: as cópias só contam, quem chamou mostra o resumo
    void reclama(const char *f, ...)
    {
        char b[200]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a);
        if (!queixas[b]++ && !calado) printf("  ! [%.6f s] %s (pc %08x)\n", (double)t / 48e6, b, pc);
    }

    // ---- processador ----
    void gasta(int ciclos) { t += (T)ciclos * div_cpu; }
    void chamada_svc() { reclama("SVC não usado"); falhou = true; }
    T dorme_desde = 0;
    void adormeceu() { dorme_desde = t; }
    void liga_cpu()
    {
        memset(r, 0xA5, sizeof r); n = z = c = v = false; primask = ipsr = 0; dorme = morto = false; encadeia = false; falhou = false;
        r[13] = flash[0] | flash[1] << 8 | flash[2] << 16 | (uint32_t)flash[3] << 24; r[14] = 0xFFFFFFFF; sp_min = r[13];
        pc = (flash[4] | flash[5] << 8 | flash[6] << 16 | (uint32_t)flash[7] << 24) & ~1u;
        t_reset = t; us_ret = 0; us_tem = false; passo_ret = 0;
    }
    void reinicio_do_cao(T e) { if (e > t) t = e; reinicios++; T q = t; zera_perifericos(); liga_cpu(); pinos(q); ex_imr = 0; }

    // ganchos: duração de fes_passo e relógio placa_us
    uint32_t passo_ini = 0, passo_ret = 0, us_ini = 0, us_ret = 0; T passo_t0 = 0; bool us_tem = false; uint32_t us_ant = 0; double us_dif = 0; Faixa us_erro; uint64_t us_volta = 0, us_lidos = 0; T us_t0 = 0;
    void ganchos()
    {
        if (pc == passo_ini) { passo_ret = r[14] & ~1u; passo_t0 = t; med.passo_n.poe(r[0]); }
        else if (pc == passo_ret) { passo_ret = 0; med.passo.poe((double)(t - passo_t0) / US); }
        if (pc == us_ini) { us_ret = r[14] & ~1u; us_t0 = t; }
        else if (pc == us_ret) {
            us_ret = 0; uint32_t x = r[0]; us_lidos++;
            double real = (double)t / US;                          // a diferença é feita em 32 bits, como no programa: o relógio vira a cada 71 min
            if (us_tem) { if ((int32_t)(x - us_ant) < 0) us_volta++; if (medindo) us_erro.poe(remainder(x - real - us_dif, 4294967296.0)); }
            if (!us_tem || !medindo) us_dif = x - real;
            us_tem = true; us_ant = x;
        }
    }
    void roda(T ate)
    {
        while (t < ate) {
            if (sujo || t >= prox) eventos(t);
            if (!div_cpu) { t = std::max(t, std::min(prox, ate)); if (prox > ate) return; continue; }      // sem relógio nada anda
            if (dorme) {
                if (acorda()) { dorme = false; if (medindo) med.dormindo += t - dorme_desde; }
                else { t = std::max(t, std::min(prox, ate)); if (prox > ate) return; continue; }
            }
            if (morto) { t = std::min(prox, ate); if (prox > ate) return; continue; }
            if (falhou) { falhou = false; falhas_cpu++; if (ipsr == 3) morto = true; else entra(3); continue; }
            if (ha_pendente()) { uint32_t e = exc_espera; assume(e); entra(e); continue; }
            ganchos();
            passo();
        }
    }
    void anda(double ms) { roda(t + (T)(ms * MS)); }

    // ---- pinos ----
    Nivel nivel[SINAIS]; T mudou[SINAIS]; bool gravando = false; std::vector<Onda> ondas;
    Nivel le_pino(const Fio &f, int s)
    {
        const Porta &p = g[f.porta]; uint32_t modo = p.moder >> (2 * f.pino) & 3; Nivel x = SOLTO;
        if (modo == 0 || modo == 3) return SOLTO;
        if (modo == 1) x = p.odr >> f.pino & 1 ? ALTO : BAIXO;
        else {
            int af = (int)(p.afr[f.pino >> 3] >> (4 * (f.pino & 7)) & 15);
            if (af != f.af) { reclama("%s com a função alternativa %d", NOME[s], af); return SOLTO; }
            x = f.tim == 1 ? tim1.saida(f.canal) : f.tim == 3 ? tim3.saida(f.canal) : f.tim == 16 ? tim16.saida(f.canal) : ALTO;
        }
        bool od = p.otyper >> f.pino & 1;
        if (s <= CORR3) { if (!od && x != SOLTO) reclama("%s sem dreno aberto", NOME[s]); if (p.pupdr >> (2 * f.pino) & 3) reclama("%s com resistor interno", NOME[s]); }
        return od && x == ALTO ? SOLTO : x;
    }
    void pinos(T q)
    {
        for (int s = 0; s < SINAIS; s++) {
            Nivel x = le_pino(FIO[s], s); if (x == nivel[s]) continue;
            Nivel antes = nivel[s]; fisica(q); nivel[s] = x; if (gravando) ondas.push_back({ q, (uint8_t)s, x });
            mexeu(s, antes, x, q); mudou[s] = q;
        }
    }
    uint32_t idr(int porta)
    {
        uint32_t x = 0xFFFF;
        if (porta == 0) for (int c = 0; c < 3; c++) { if (eco[c] && c < 2) x &= ~(1u << c); if (sat_vista(c)) x &= ~(8u << c); }
        if (porta == 1) { static const int p[3] = { 10, 11, 14 }; for (int c = 0; c < 3; c++) if (ilha[c].saude && !(c == 0 && t < apaga_saude)) x &= ~(1u << p[c]); if (botao) x &= ~4u; if (eco[2]) x &= ~(1u << 15); }
        for (int s = 0; s < SINAIS; s++) if (FIO[s].porta == porta && nivel[s] == BAIXO) x &= ~(1u << FIO[s].pino);
        return x;
    }

    // ---- placa: chave de 5 V e três ilhas ----
    bool parada = false, botao = false; double par_v = 5.1, queda = 0.45, vin = 12.0, vdda = 3.3; double no_par = 0, no_sai = 0, v5 = 0, bomba = 0; bool q2 = false;
    Ilha ilha[3]; bool eco[3] = {}, eco_preso[3] = {}; double carga_ohm[3] = { 0, 0, 0 }; T t_fis = 0, prox_fis = 0; T sat_desde[3] = {}, sat_ate[3] = {}; uint32_t ruido = 1;
    bool aceso(int s) const { return nivel[s] == BAIXO; }
    bool sat_vista(int c) const { const T atraso = 30 * US; return ilha[c].satura ? t > sat_desde[c] + atraso : t < sat_ate[c] + atraso && sat_ate[c]; }
    bool corte_morto[2] = {};                                              // corte do capacitor que não age: POL aceso, POL apagado
    bool corte_cap(double q) const { return (q > 96 && !corte_morto[0]) || (q < -96 && !corte_morto[1]); }      // 30 uF a 3,2 V
    void fisica(T q)
    {
        if (q <= t_fis) return;
        double dt = (double)(q - t_fis) / US; t_fis = q;                      // microssegundos
        bool par = !parada; double vp = par ? par_v : 0;
        bomba *= exp(-dt / 40000);
        if (q2 && (bomba < 0.3 || nivel[ARMAR] == BAIXO || vp < 3)) q2 = false;
        double alvo = q2 ? vp - queda : 0; v5 += (alvo - v5) * (1 - exp(-dt / (alvo > v5 ? 2000 : 5000)));
        no_par += (vp / 2 - no_par) * (1 - exp(-dt / 235)); no_sai += (v5 / 2 - no_sai) * (1 - exp(-dt / 235));
        for (int c = 0; c < 3; c++) {
            Ilha &i = ilha[c]; bool lig = aceso(LIGA1 + c), pol = aceso(POL1 + c);
            if (v5 < 3.9) { if (lig && !ignora_ilha) reclama("LIGA_%d aceso sem 5 V nas ilhas", c + 1); double q0 = i.q * exp(-dt / 3e6); i = Ilha{}; i.q = q0; /* o capacitor guarda a carga sem energia */ i.viva_desde = t_fis; satura(c, false, q); continue; }
            i.pronta = q - i.viva_desde > 200 * MS;
            double k = 1 - exp(-dt / 10000); i.v1 += ((aceso(CORR1 + c) ? 2.5 : 0) - i.v1) * k; i.vset += (i.v1 - i.vset) * k;
            i.media += ((lig ? 1 : 0) - i.media) * (1 - exp(-dt / 200000));
            if (lig && !i.lig_desde) i.lig_desde = q - (T)(dt * US); if (!lig) i.lig_desde = 0;
            double pede = std::max(0.0, (1.047 * i.vset - 0.117) / 33.333 * 1000), max = carga_ohm[c] ? 36000 / carga_ohm[c] : 0;
            if (i.pronta) {
                if (i.media > 0.156 || (i.lig_desde && q - i.lig_desde > 820 * US) || corte_cap(i.q)) { if (!i.trava) { travas++; motivo_trava = i.media > 0.156 ? 1 : corte_cap(i.q) ? 3 : 2; } i.trava = true; }
            }
            bool passa = lig && i.pronta && !i.trava; i.ma = passa ? std::min(pede, max) : 0;
            double uc = i.ma * dt / 1000; i.q += pol ? uc : -uc; if (pol) i.uc_pos += uc; else i.uc_neg += uc; i.q *= exp(-dt / 3e6);
            satura(c, passa && pede > 4 && max < pede * 0.98, q);
            bool s = i.pronta && !i.trava; if (s != i.saude) { i.saude = s; if (s) saude_em[c] = q; }
        }
        bool sv = v5 > 3.9; for (int c = 0; c < 3; c++) { bool e = eco_preso[c] || sv && aceso(CORR1 + c); if (e != eco[c]) { eco[c] = e; c < 2 ? borda(0, c, !e) : borda(1, 15, !e); } }
    }
    T saude_em[3] = {}, apaga_saude = 0; uint32_t travas = 0; int motivo_trava = 0; bool ignora_ilha = false;
    void satura(int c, bool s, T q) { if (s && !ilha[c].satura) sat_desde[c] = q; if (!s && ilha[c].satura) sat_ate[c] = q; ilha[c].satura = s; }
    uint32_t analogico(int canal)
    {
        fisica(t); ruido = ruido * 1664525 + 1013904223; double v = canal == 17 ? 1.23 : canal == 6 ? vin * 15 / 115 : canal == 7 ? no_sai : canal == 8 ? no_par : 0;
        if (canal != 6 && canal != 7 && canal != 8 && canal != 17) reclama("conversão do canal %d", canal);
        double x = v / vdda * 4095 + (double)(ruido >> 30) - 1.5; return (uint32_t)std::min(4095.0, std::max(0.0, x));
    }

    // ---- medidor das ondas ----
    Medidas med; bool medindo = false, oscilando = false; double fase_us[3] = {}, freq = 0; T ult_on[3] = {}, ult_off[3] = {}, ini_fase1[3] = {}, ult_pulso_fim = 0; double larg1[3] = {}; int nfase[3] = {}; T corr_on[3] = {}; T ult_bate = 0, armar_caiu = 0; int armadas = 0;
    T primeiro_ato = 0, ultimo_liga_apagou = 0, primeira_subida = 0; Faixa armar_baixo, saude_liga;
    void comeca_medida() { med = Medidas{}; med.inicio = t; medindo = true; for (int c = 0; c < 3; c++) ini_fase1[c] = 0, nfase[c] = 0; us_erro = Faixa{}; ult_bate = 0; }
    void mexeu(int s, Nivel antes, Nivel x, T q)
    {
        bool ac = x == BAIXO, era = antes == BAIXO;
        bool ato = (s <= CORR3 && ac) || ((s == ARMAR || s == BATE) && x == ALTO);
        if (ato && !primeiro_ato) primeiro_ato = q;
        if (ato && q - t_reset < 200 * MS) reclama("%s ativo %.3f ms depois do reinício", NOME[s], (double)(q - t_reset) / MS);
        if (s <= LIGA3) liga(s, ac, era, q);
        else if (s <= POL3) {
            int c = s - POL1; if (ac == era) return;
            if (aceso(LIGA1 + c)) reclama("POL_%d trocou com LIGA aceso", c + 1);
            if (medindo && ult_off[c]) { double d = (double)(q - ult_off[c]) / US; med.pol_depois.poe(d); if (d < 20) reclama("POL_%d trocou %.2f us depois de LIGA apagar", c + 1, d); }
        } else if (s <= CORR3) {
            int c = s - CORR1;
            if (medindo && ac && !era) { if (corr_on[c]) med.corr_periodo.poe((double)(q - corr_on[c]) / US); corr_on[c] = q; }
            if (medindo && era && !ac && corr_on[c]) med.corr_aceso.poe((double)(q - corr_on[c]) / US);
        } else if (s == ARMAR) {
            if (x == ALTO) {
                if (armar_caiu || armadas == 0) { double d = (double)(q - (armadas ? armar_caiu : t_reset)) / MS; armar_baixo.poe(d); if (d < 300 && armadas) reclama("ARMAR subiu %.1f ms depois de cair", d); }
                armadas++; if (bomba > 0.5 && !parada) q2 = true;
            } else if (antes == ALTO) { armar_caiu = q; for (int c = 0; c < 3; c++) if (aceso(LIGA1 + c)) reclama("ARMAR caiu com LIGA_%d aceso", c + 1); }
        } else if (s == BATE) {
            if (x == ALTO && antes != ALTO) bomba += (1.9 - bomba) * 0.5;
            if (medindo && ult_bate && antes != SOLTO && x != SOLTO) { double d = (double)(q - ult_bate) / US; if (d < 50000) med.bate_meio.poe(d); }
            ult_bate = q;
        } else if (s == BT_LIGA) {
            if (x == BAIXO && !mod_energia) { mod_energia = true; mod_liga = q; mod_pronto = mod_con = false; mod_eco = true; mod_linha.clear(); sujo = true; }
            if (x == ALTO && mod_energia) { if (nivel[BT_TX] == ALTO) reclama("rádio desligado com BT_TX em nível alto"); if (nivel[BT_TX] == SOLTO) reclama("BT_LIGA foi a 1 antes de BT_TX ir a zero (BT_TX solto)"); mod_energia = mod_pronto = mod_con = false; para_mcu.clear(); do_ar.clear(); sujo = true; }
        }
    }
    void liga(int c, bool ac, bool era, T q)
    {
        if (ac == era) return;
        if (ac) {
            for (int o = 0; o < 3; o++) if (o != c && aceso(LIGA1 + o)) reclama("LIGA_%d e LIGA_%d acesos juntos", c + 1, o + 1);
            if (nivel[ARMAR] != ALTO) reclama("LIGA_%d aceso com ARMAR em zero", c + 1);
            if (ilha[c].saude) { double d = (double)(q - saude_em[c]) / MS; saude_liga.poe(d); if (d < 50) reclama("LIGA_%d %.2f ms depois de SAUDE acender", c + 1, d); }
            double desde_pol = (double)(q - mudou[POL1 + c]) / US; if (desde_pol < 40) reclama("LIGA_%d %.2f us depois de POL", c + 1, desde_pol);
            if (medindo) {
                med.pol_antes.poe(desde_pol);
                bool segunda = nfase[c] == 1 && ult_off[c] && q - ult_off[c] < 1000 * US;
                if (segunda) { double g_ = (double)(q - ult_off[c]) / US; med.intervalo.poe(g_); if (g_ < 60) reclama("intervalo de %.2f us", g_); nfase[c] = 2; }
                else {
                    if (nfase[c] == 1) med.incompletos++;
                    nfase[c] = 1; med.pulsos++;
                    if (ini_fase1[c]) med.periodo.poe((double)(q - ini_fase1[c]) / US);
                    if (ult_pulso_fim) med.entre_canais.poe((double)(q - ult_pulso_fim) / US);
                    ini_fase1[c] = q;
                }
            }
            ult_on[c] = q;
        } else {
            double l = (double)(q - ult_on[c]) / US; ultimo_liga_apagou = q;
            if (medindo) {
                if (fase_us[c] > 0) med.largura.poe(l - fase_us[c]);
                if (l > 500.5) reclama("fase de %.2f us", l);
                if (nfase[c] == 1) larg1[c] = l; else if (nfase[c] == 2) { med.carga.poe(l - larg1[c]); ult_pulso_fim = q; }
            }
            ult_off[c] = q;
        }
    }

    // ---- módulo PB-03F e ligação de rádio ----
    bool mod_energia = false, mod_pronto = false, mod_con = false, mod_eco = true, mod_mudo = false; T mod_caiu = 0, mod_liga = 0, uart_livre = 0; std::string mod_linha, mod_saiu; Celular cel;
    std::deque<std::pair<T, uint8_t>> para_mcu, do_ar;                      // hora do fim de cada byte no fio; hora de chegada pelo ar
    T atraso_ar = 8 * MS;
    void diz(const std::string &s, T q) { for (char x : s) { uart_livre = std::max(uart_livre, q) + 4167; para_mcu.push_back({ uart_livre, (uint8_t)x }); } sujo = true; }
    void conecta() { if (mod_pronto && !mod_con) { mod_con = true; cel.linha.clear(); diz("+EVENT:BLE_CONNECTED\r\n>", t); } }
    void solta_ar() { if (mod_con) { mod_con = false; mod_caiu = t; do_ar.clear(); cel.vivo = cel.aberta = false; diz("\r\n+EVENT:BLE_DISCONNECT\r\n", t); } }
    // cabo do PC: quem comanda (cel) pode estar nele, com os mesmos quadros; olho é um PC que só olha
    bool no_cabo = false; Celular olho; T pc_livre = 0; std::deque<std::pair<T, uint8_t>> para_pc; uint32_t do_pc = 0;
    T &fio_livre() { return no_cabo ? pc_livre : uart_livre; }
    void diz_pc(const std::string &s, T q) { for (char x : s) { pc_livre = std::max(pc_livre, q) + 4167; para_pc.push_back({ pc_livre, (uint8_t)x }); } sujo = true; }
    void byte_pc(uint8_t b, T q) { do_pc++; std::string s = (no_cabo ? cel : olho).chega((char)b); if (!s.empty()) diz_pc(s, q + atraso_ar); }
    // a outra ligação cheia, sem folga entre as linhas: 1 quadros compridos com assinatura errada, 2 OLHAR (só no cabo), 3 lixo sem quebra de linha, 4 PARAR comprido demais, 5 OLA com a chave certa
    int enche = 0; T enche_t = 0; std::string enche_s;
    void comeca_a_encher(int qual)
    {
        enche = qual; enche_t = t; sujo = true; cifra::B16 z{};
        olho.chave_ap = cel.chave_ap;
        enche_s = qual == 5 ? olho.ola() : qual == 2 ? Celular::solto(12) : qual == 3 ? std::string(200, 'A') : Celular::texto(olho.monta(z, 'A', qual == 4 ? 9 : 5, 1, std::vector<uint8_t>(56, 0x5A)));
    }
    void manda(const std::string &s, T quando = 0) { if (no_cabo) { diz_pc(s, quando ? quando : t + atraso_ar); return; } if (!mod_con) return; T q = quando ? quando : t + atraso_ar; for (char x : s) do_ar.push_back({ q, (uint8_t)x }); sujo = true; }
    void byte_saiu(uint8_t b, T q)
    {
        fisica(q);
        if (!mod_energia || !mod_pronto) return;
        if (mod_con && no_cabo) return;
        if (mod_con) { std::string s = cel.chega((char)b); if (!s.empty()) { T z = q + atraso_ar; for (char x : s) do_ar.push_back({ z, (uint8_t)x }); sujo = true; } return; }
        if (mod_eco) diz(std::string(1, (char)b), q);
        if (b != '\n') { mod_linha += (char)b; return; }
        while (!mod_linha.empty() && mod_linha.back() == '\r') mod_linha.pop_back();
        if (mod_linha == "ATE0") { mod_eco = false; diz("\r\nOK\r\n", q); } else { if (!mod_linha.empty() && q > mod_caiu + 20 * MS) reclama("dados mandados ao módulo sem conexão"); diz("ERROR\r\n", q); }
        mod_linha.clear();
    }
    T prox_fora() const
    {
        T p = prox_fis;
        if (!para_mcu.empty()) p = std::min(p, para_mcu.front().first);
        if (!do_ar.empty()) p = std::min(p, do_ar.front().first);
        if (mod_energia && !mod_pronto && !mod_mudo) p = std::min(p, mod_liga + 300 * MS);
        if (cel.vivo && (mod_con || no_cabo)) p = std::min(p, cel.prox_vivo);
        if (!para_pc.empty()) p = std::min(p, para_pc.front().first);
        if (enche) p = std::min(p, enche_t);
        return p;
    }
    void fora(T e)
    {
        if (e == prox_fis) { fisica(e); prox_fis = e + 100 * US; }
        if (!para_mcu.empty() && para_mcu.front().first <= e) { uint8_t b = para_mcu.front().second; para_mcu.pop_front(); byte_chegou(0, b, false); }
        if (!do_ar.empty() && do_ar.front().first <= e) { std::string s; while (!do_ar.empty() && do_ar.front().first <= e) { s += (char)do_ar.front().second; do_ar.pop_front(); } if (mod_con) diz(s, e); }
        if (mod_energia && !mod_pronto && !mod_mudo && e >= mod_liga + 300 * MS) { mod_pronto = true; diz("\r\n################\r\narch:PHY6252,NULL\r\nfirmware_version:release/v1.0\r\nready\r\n################\r\n", e); }
        if (!para_pc.empty() && para_pc.front().first <= e) { uint8_t b = para_pc.front().second; para_pc.pop_front(); byte_chegou(1, b, false); }
        if (enche && enche_t <= e) { if (no_cabo) { if (mod_con) diz(enche_s, e); enche_t = std::max(uart_livre, e + US); } else { diz_pc(enche_s, e); enche_t = pc_livre; } }
        if (cel.vivo && (mod_con || no_cabo) && e >= cel.prox_vivo) { cel.prox_vivo = e + 400 * MS; manda(cel.ordem(3), e + atraso_ar); }
    }
};
