// Roda o programa ARM de verdade (fes_t2.elf) num STM32F030 emulado e mede as ondas nos pinos.
// Uso: emulador <fes_t2.elf> <cenário> [opção=valor ...]. Cenários no fim do arquivo.
#include "mundo.hpp"
#include <atomic>
#include <functional>
#include <mutex>
#include <random>
#include <thread>

static std::map<std::string, double> OPC;
static double opc(const char *n, double d) { auto i = OPC.find(n); return i == OPC.end() ? d : i->second; }
static int ruins = 0;
#define CONFERE(c, ...) do { if (!(c)) { ruins++; printf("  FALHOU %s: ", #c); printf(__VA_ARGS__); printf("\n"); } } while (0)

// ---- carga do programa e começo ----
static void carrega(Mundo &w, const char *nome)
{
    FILE *f = fopen(nome, "rb"); if (!f) { printf("não abriu %s\n", nome); exit(2); }
    std::vector<uint8_t> e; int ch; while ((ch = fgetc(f)) != EOF) e.push_back((uint8_t)ch); fclose(f);
    auto u16 = [&](size_t i) { return (uint32_t)(e[i] | e[i + 1] << 8); }; auto u32 = [&](size_t i) { return u16(i) | u16(i + 2) << 16; };
    memset(w.flash, 0xFF, sizeof w.flash);
    for (uint32_t i = 0; i < u16(44); i++) {
        uint32_t p = u32(28) + i * u16(42); if (u32(p) != 1 || !u32(p + 16)) continue;
        uint32_t lma = u32(p + 12) - 0x08000000u; if (lma >= 65536) continue;
        memcpy(w.flash + lma, &e[u32(p + 4)], u32(p + 16));
    }
    for (uint32_t i = 0; i < u16(48); i++) {
        uint32_t s = u32(32) + i * u16(46); if (u32(s + 4) != 2) continue;
        uint32_t nomes = u32(u32(32) + u32(s + 24) * u16(46) + 16);
        for (uint32_t k = 0; k < u32(s + 20); k += 16) { uint32_t q = u32(s + 16) + k; w.sim[(const char *)&e[nomes + u32(q)]] = u32(q + 4) & ~((e[q + 12] & 15) == 2 ? 1u : 0u); }
    }
    w.passo_ini = w.sim["fes_passo"]; w.us_ini = w.sim["placa_us"];
}
static void energia(Mundo &w, bool nova)                   // liga a placa; nova: página da chave gravada na fábrica
{
    std::mt19937 s(7); for (auto &x : w.ram) x = (uint8_t)s();
    for (auto &x : w.nivel) x = SOLTO; memset(w.mudou, 0, sizeof w.mudou);
    w.lsi_hz = opc("lsi", 40000); w.t_grava = (T)(opc("tprog", 53.5) * US); w.t_apaga = (T)(opc("tapaga", 30) * MS); w.lento = (int)opc("lento", 1);
    w.a_adc_calibrado = false; w.f_ar = 0;
    if (nova) {
        uint8_t *p = w.flash + 0xF000; memcpy(p, "FES1", 4); for (int i = 0; i < 24; i++) p[4 + i] = (uint8_t)(i * 11 + 3);
        uint16_t c = cifra::crc(p, 28); p[28] = (uint8_t)c; p[29] = (uint8_t)(c >> 8);
        uint8_t *k = w.flash + 0xF800; const uint8_t um[8] = { 0x40, 0, 0, 0, 0xBF, 0xFF, 0xFF, 0xFF }; memcpy(k, um, 8);      // primeira partida, gravada por gera_chave.py
        memcpy(w.cel.chave_ap.data(), p + 12, 16); w.cel.app.fill(7);
    }
    w.zera_perifericos(); w.liga_cpu(); w.prox_fis = w.t; w.primeiro_ato = 0;
}
static bool espera(Mundo &w, const std::function<bool()> &c, double ms) { for (double i = 0; i < ms; i++) { if (c()) return true; w.anda(1); } return c(); }
static int pede(Mundo &w, uint8_t tipo, const std::vector<uint8_t> &d = {})
{
    uint32_t n = w.cel.respostas; w.manda(w.cel.ordem(tipo, d));
    return espera(w, [&] { return w.cel.respostas > n && w.cel.resp_tipo == tipo; }, 400) ? w.cel.resp : 255;
}
static int est(Mundo &w) { return w.cel.estado.empty() ? -1 : w.cel.estado[0]; }
static int perdidos(Mundo &w) { return w.cel.estado.size() < 20 ? -1 : w.cel.estado[18] | w.cel.estado[19] << 8; }
static void saude_geral(Mundo &w)
{
    printf("  pilha: no máximo %u bytes (reserva de 2048)   bytes perdidos na serial: %u   erros de quadro no celular: %u\n", 0x20002000u - w.sp_min, w.rx_perdidos, w.cel.erros);
    printf("  relógio placa_us: %llu leituras, %llu voltas para trás; erro em medida: %s\n", (unsigned long long)w.us_lidos, (unsigned long long)w.us_volta, w.us_erro.txt().c_str());
    CONFERE(w.us_volta == 0, "relógio andou para trás"); CONFERE(w.falhas_cpu == 0, "%u falhas do processador", w.falhas_cpu);
    for (auto &q : w.queixas) printf("  reclamação (%d vezes): %s\n", q.second, q.first.c_str());
    ruins += (int)w.queixas.size();
}

static bool pareia(Mundo &w)
{
    w.no_cabo = opc("cabo", 0) > 0;                                  // cabo=1: quem comanda é o PC; o celular fica conectado sem sessão
    CONFERE(espera(w, [&] { return w.mod_pronto; }, 3000), "módulo não ligou"); w.anda(50); w.conecta(); w.anda(50);
    if (w.no_cabo) { w.manda(w.cel.ola()); w.anda(50); CONFERE(w.cel.recusa == 2, "PC sem PAREAR: recusa %d", w.cel.recusa); }     // o pedido do PC reserva a janela para ele
    w.botao = true; w.anda(3200); w.botao = false; w.manda(w.cel.ola());
    bool ok = espera(w, [&] { return w.cel.aberta; }, 1000); CONFERE(ok, "pareamento, recusa %d", w.cel.recusa); w.cel.vivo = true; w.cel.prox_vivo = w.t + 100 * MS; w.sujo = true; return ok;
}
static bool testa(Mundo &w)
{
    for (auto &x : w.carga_ohm) x = 0;
    espera(w, [&] { return est(w) == 1 && w.cel.estado[5] == 0; }, 12000);      // espera de 10 s depois de ligar
    int r = pede(w, 4, { 0xA5 }); CONFERE(r == 1, "testar deu %d", r);
    espera(w, [&] { return est(w) == 2 && w.cel.estado[3] == 4; }, 5000); w.anda(700); w.parada = true; w.anda(500); w.parada = false;
    espera(w, [&] { return est(w) != 2; }, 60000); w.anda(300);
    bool ok = est(w) == 1 && w.cel.estado[1] == 6; CONFERE(ok, "teste de partida: estado %d motivo %d canal %d passo %d", est(w), w.cel.estado[1], w.cel.estado[2], w.cel.estado[3]); return ok;
}
struct Prog { int hz = 35, intervalo = 80, fase[3] = { 300, 250, 0 }; double ma[3] = { 10, 8, 0 }; int toque = 0, sobe = 1, firme = 2990, desce = 1, ciclo = 3000; };      // tempos em décimos de segundo
static T ultimo_on(const Mundo &w) { return std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] }); }
static bool ativa(Mundo &w, const Prog &p)
{
    for (auto &x : w.carga_ohm) x = 500;
    std::vector<uint8_t> d = { (uint8_t)p.hz, (uint8_t)p.intervalo, (uint8_t)p.toque, (uint8_t)p.ciclo, (uint8_t)(p.ciclo >> 8), 3600 & 255, 3600 >> 8 }; uint8_t quem = 0;
    for (int c = 0; c < 3; c++) { uint8_t a = p.fase[c] ? 1 : 0; d.insert(d.end(), { a, 16, (uint8_t)p.fase[c], (uint8_t)(p.fase[c] >> 8), 0, 0, (uint8_t)p.sobe, (uint8_t)p.firme, (uint8_t)(p.firme >> 8), (uint8_t)p.desce }); w.fase_us[c] = p.fase[c]; quem |= (uint8_t)(a << c); }
    w.freq = p.hz;
    int r = pede(w, 5, d); CONFERE(r == 0, "programa deu %d", r); uint32_t x = w.cel.extra;
    r = pede(w, 6, { (uint8_t)x, (uint8_t)(x >> 8) }); CONFERE(r == 1, "armar deu %d", r);
    bool ok = espera(w, [&] { return est(w) == 4; }, 3000); CONFERE(ok, "não armou: estado %d motivo %d", est(w), w.cel.estado[1]); if (!ok) return false;
    r = pede(w, 7); CONFERE(r == 0, "iniciar deu %d", r);
    if (p.toque) {                                                   // nada antes do primeiro toque, e a corrente só sobe contraindo
        r = pede(w, 8, { 0, 100, 0 }); CONFERE(r == 18, "subir sem contração deu %d", r); T on = ultimo_on(w); w.anda(1000); CONFERE(ultimo_on(w) == on, "pulso antes do toque");
        r = pede(w, 13, { quem }); CONFERE(r == 0, "tocar deu %d", r);
    }
    for (int c = 0; c < 3; c++) for (double k = 2; k <= p.ma[c]; k += 2) { r = pede(w, 8, { (uint8_t)c, (uint8_t)((int)(k * 100)), (uint8_t)((int)(k * 100) >> 8) }); CONFERE(r == 0, "corrente deu %d", r); }
    w.anda(*std::max_element(p.ma, p.ma + 3) * 200 + 1500); CONFERE(est(w) == 5, "não ficou ativo: estado %d motivo %d", est(w), w.cel.estado[1]);
    return est(w) == 5;
}
static void mostra(const Medidas &m, double s)
{
    printf("  pulsos: %llu, sem a segunda fase: %llu\n", (unsigned long long)m.pulsos, (unsigned long long)m.incompletos);
    printf("  erro da largura da fase:        %s\n  intervalo entre as fases:       %s\n", m.largura.txt().c_str(), m.intervalo.txt().c_str());
    printf("  POL firme antes de LIGA:        %s\n  LIGA apagado antes de POL:      %s\n", m.pol_antes.txt().c_str(), m.pol_depois.txt().c_str());
    printf("  segunda fase menos a primeira:  %s\n  período do canal:               %s\n  folga entre canais:             %s\n", m.carga.txt().c_str(), m.periodo.txt().c_str(), m.entre_canais.txt().c_str());
    printf("  CORR período:                   %s\n  CORR aceso:                     %s\n", m.corr_periodo.txt().c_str(), m.corr_aceso.txt().c_str());
    printf("  BATE, meio período:             %s\n", m.bate_meio.txt().c_str());
    printf("  um passo do laço:               %s\n  meios ms por passo:             %s\n", m.passo.txt().c_str(), m.passo_n.txt("meios").c_str());
    if (s > 0) printf("  processador ocupado: %.1f %%\n", 100 - 100.0 * (double)m.dormindo / (s * 48e6));
}
static Mundo &base(const char *elf, const Prog &p, bool com_teste = true)     // aparelho pareado, testado e em sessão
{
    Mundo &w = *new Mundo; carrega(w, elf); energia(w, true);
    if (!pareia(w) || (com_teste && !testa(w)) || !ativa(w, p)) { printf("  não chegou à sessão\n"); exit(1); }
    return w;
}
// roda f sobre cópias do mesmo instante, em até metade dos núcleos
static void cada(const Mundo &b, int n, const std::function<void(Mundo &, int)> &f)
{
    unsigned q = (unsigned)opc("fios", std::max(1u, std::thread::hardware_concurrency() / 2)); std::atomic<int> i{ 0 }; std::vector<std::thread> v;
    for (unsigned k = 0; k < q; k++) v.emplace_back([&] { for (int j; (j = i++) < n;) { auto w = std::make_unique<Mundo>(b); w->calado = true; f(*w, j); } });
    for (auto &x : v) x.join();
}
static std::mutex trinco;
static void junta_queixas(std::map<std::string, int> &a, const Mundo &w) { for (auto &q : w.queixas) a[q.first] += q.second; }

// ---- cenários ----
static void c_cpu(const char *elf)                          // o processador emulado contra contas feitas no computador
{
    Mundo w; carrega(w, elf); energia(w, true); std::mt19937 s(1);
    auto chama = [&](uint32_t f, uint32_t a, uint32_t b, uint32_t c, uint32_t d) {
        w.ram[0x1000] = 0xFE; w.ram[0x1001] = 0xE7; w.r[0] = a; w.r[1] = b; w.r[2] = c; w.r[3] = d; w.r[13] = 0x20002000; w.r[14] = 0x20001001; w.pc = f;
        T t0 = w.t; w.prox = NUNCA_T; w.sujo = false; for (long n = 0; w.pc != 0x20001000 && n < 10000000 && !w.falhou; n++) w.passo(); CONFERE(!w.falhou, "falha em %08x", w.pc); return w.t - t0;
    };
    w.f_acr = 0x11; w.div_cpu = 1; T maior = 0;
    for (int v = 0; v < 300; v++) {
        cifra::B16 k; for (auto &x : k) x = (uint8_t)s(); std::vector<uint8_t> d(s() % 65); for (auto &x : d) x = (uint8_t)s();
        memcpy(w.ram + 0x1100, k.data(), 16); if (!d.empty()) memcpy(w.ram + 0x1200, d.data(), d.size());
        T q = chama(w.sim["cmac"], 0x20001100, 0x20001200, (uint32_t)d.size(), 0x20001300); if (d.size() > 48) maior = std::max(maior, q); auto m = cifra::cmac(k, d);
        CONFERE(!memcmp(m.data(), w.ram + 0x1300, 16), "cmac de %zu bytes", d.size());
        chama(w.sim["crc16"], 0x20001200, (uint32_t)d.size(), 0, 0); CONFERE(w.r[0] == cifra::crc(d.data(), d.size()), "crc");
    }
    cifra::B16 k; const uint8_t kk[16] = { 0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c }; memcpy(k.data(), kk, 16);
    auto vz = cifra::cmac(k, {}); CONFERE(vz[0] == 0xbb && vz[1] == 0x1d && vz[15] == 0x46, "CMAC do celular contra o exemplo 1 da RFC 4493");
    for (int v = 0; v < 20000; v++) {
        uint32_t a = s() >> s() % 32, b = (s() >> s() % 32) | 1;
        chama(w.sim["__aeabi_uidivmod"], a, b, 0, 0); CONFERE(w.r[0] == a / b && w.r[1] == a % b, "%u / %u", a, b);
        int32_t x = (int32_t)(s() ^ a), y = (int32_t)(v & 1 ? b : 0u - b); if (y == -1) y = 3; chama(w.sim["__aeabi_idivmod"], (uint32_t)x, (uint32_t)y, 0, 0); CONFERE((int32_t)w.r[0] == x / y && (int32_t)w.r[1] == x % y, "%d / %d", x, y);
    }
    // contas com avisos: somas e subtrações contra 64 bits, deslocamentos contra a definição
    for (int v = 0; v < 200000; v++) {
        uint32_t a = v % 7 ? s() : 0x80000000u >> s() % 32, b = v % 5 ? s() : (uint32_t)0 - s() % 3, c = s() & 1, op = (uint32_t[]){ 5, 6, 10, 2, 3, 4, 7, 11, 9 }[s() % 9]; if (op == 2 || op == 3 || op == 4 || op == 7) b = s() % 5 ? s() % 40 : s() % 256;
        uint32_t ins = 0x4000 | op << 6 | 1 << 3; w.ram[0x1000] = (uint8_t)ins; w.ram[0x1001] = (uint8_t)(ins >> 8); w.pc = 0x20001000; w.r[0] = a; w.r[1] = b; w.c = c; w.v = 0; w.passo();
        uint32_t x = a; bool C = c, V = false; int64_t i, u;
        auto soma = [&](int64_t p, int64_t q, int64_t r_, uint64_t P, uint64_t Q, uint64_t R) { i = p + q + r_; u = (int64_t)(P + Q + R); x = (uint32_t)i; C = (uint64_t)u >> 32 & 1; V = i != (int32_t)x; };
        if (op == 5) soma((int32_t)a, (int32_t)b, c, a, b, c); if (op == 11) soma((int32_t)a, (int32_t)b, 0, a, b, 0);
        if (op == 6) { soma((int32_t)a, -(int64_t)(int32_t)b, (int64_t)c - 1, a, (uint32_t)~b, c); } if (op == 10) soma((int32_t)a, -(int64_t)(int32_t)b, 0, a, (uint32_t)~b, 1); if (op == 9) soma(0, -(int64_t)(int32_t)b, 0, 0, (uint32_t)~b, 1);
        uint32_t q = b & 255; if (op < 5 || op == 7) V = false;
        for (uint32_t z = 0; z < q && op == 2; z++) { C = x >> 31; x <<= 1; } for (uint32_t z = 0; z < q && op == 3; z++) { C = x & 1; x >>= 1; } for (uint32_t z = 0; z < q && op == 4; z++) { C = x & 1; x = (uint32_t)((int32_t)x >> 1); } for (uint32_t z = 0; z < q && op == 7; z++) { C = x & 1; x = x >> 1 | x << 31; }
        bool so = op == 10 || op == 11; CONFERE((so || w.r[0] == x) && w.n == x >> 31 && w.z == (x == 0) && w.c == C && w.v == V, "operação %u com %08x %08x", op, a, b);
        if (ruins > 10) return;
    }
    printf("  cmac de 49 a 64 bytes: até %.1f us a 48 MHz\n", (double)maior / US);
}
static void c_partida(const char *elf)
{
    Mundo w; carrega(w, elf); energia(w, true); w.gravando = true; w.anda(5);
    printf("  mudanças nos pinos logo depois do reinício:\n"); for (auto &o : w.ondas) if (o.t < 5 * MS) printf("    %9.2f us  %-7s %s\n", (double)o.t / US, NOME[o.s], o.n == ALTO ? "alto" : o.n == BAIXO ? "baixo" : "solto");
    w.anda(1500); printf("  primeiro ato em LIGA, POL, CORR, ARMAR ou BATE em 1,5 s: %s\n", w.primeiro_ato ? "houve" : "nenhum");
    CONFERE(!w.primeiro_ato, "em %.3f ms", (double)w.primeiro_ato / MS);
    for (int s = 0; s < 9; s++) CONFERE(w.nivel[s] == SOLTO && (w.g[FIO[s].porta].moder >> 2 * FIO[s].pino & 3), "%s não foi configurado", NOME[s]);
    const Porta &pa = w.g[0]; bool tx = (pa.moder >> 4 & 3) == 2 && !(pa.otyper >> 2 & 1), rx = (pa.moder >> 30 & 3) == 2 && (pa.pupdr >> 30 & 3) == 1; int baixos = 0; for (auto &o : w.ondas) if (o.s == PC_TX && o.n == BAIXO) baixos++;
    CONFERE(w.prio(16 + 28) == w.prio(16 + 27) && w.prio(16 + 28) > w.prio(16 + 13) && w.prio(16 + 28) > w.prio(16 + 14), "prioridade da USART2: %d", w.prio(16 + 28));
    CONFERE(tx && rx && !baixos && !w.do_pc, "porta do PC: TX %d, RX %d, %d vezes em zero na partida, %u bytes sem ninguém pedir", tx, rx, baixos, w.do_pc);
    w.diz_pc(Celular::solto(12), w.t); w.anda(30); CONFERE(w.olho.avisos == 1 && w.olho.aviso.size() == 51 && w.olho.aviso[42] == 0, "OLHAR sem sessão: %u avisos", w.olho.avisos);
    uint32_t b = w.do_pc; w.anda(500); CONFERE(w.do_pc == b, "a placa falou sozinha pelo cabo");
    printf("  porta do PC: TX em nível alto desde o começo, calada até o OLHAR, que teve um AVISO\n");
    static const Fio ECO[3] = { { 0, 0, -1, 0, 0 }, { 0, 1, -1, 0, 0 }, { 1, 15, -1, 0, 0 } }; for (int c = 0; c < 3; c++) CONFERE(!(w.g[ECO[c].porta].moder >> 2 * ECO[c].pino & 3), "ECO_%d não está como entrada", c + 1);
    CONFERE((w.g[2].pupdr >> 26 & 3) == 1 && (w.g[2].otyper >> 13 & 1), "luz do Bluetooth sem resistor interno ou sem dreno aberto");
    printf("  ADEN recusado pelo calibrador: %u vezes\n", w.adens_cedo); saude_geral(w);
}
static void grava_vcd(const Mundo &w)                       // abre no GTKWave; 1 ns por unidade
{
    FILE *f = fopen("ondas.vcd", "w"); if (!f) return; fprintf(f, "$timescale 1ns $end\n"); for (int s = 0; s < SINAIS; s++) fprintf(f, "$var wire 1 %c %s $end\n", 'a' + s, NOME[s]); fprintf(f, "$enddefinitions $end\n");
    for (auto &o : w.ondas) fprintf(f, "#%llu\n%c%c\n", (unsigned long long)(o.t * 1000 / 48), o.n == ALTO ? '1' : o.n == BAIXO ? '0' : 'z', 'a' + o.s);
    fclose(f);
}
static void c_sessao(const char *elf)
{
    Prog p; p.hz = (int)opc("hz", 35); p.intervalo = (int)opc("intervalo", 80); p.fase[0] = (int)opc("f1", 300); p.fase[1] = (int)opc("f2", 250); p.fase[2] = (int)opc("f3", 0); p.ma[0] = opc("ma1", 10); p.ma[1] = opc("ma2", 8); p.ma[2] = opc("ma3", 0);
    Mundo w; carrega(w, elf); energia(w, true); pareia(w); printf("  pareado em %.2f s\n", (double)w.t / 48e6);
    T a = w.t; testa(w); printf("  teste de partida: %.2f s, %d subidas de ARMAR, menor espera de ARMAR em zero %.1f ms, SAUDE até LIGA no mínimo %.1f ms\n", (double)(w.t - a) / 48e6, w.armadas, w.armar_baixo.min, w.saude_liga.min);
    if (opc("meios", 0)) { uint32_t e = (uint32_t)opc("meios", 0) & 8191, x = 8589934 - 20000; memcpy(w.ram + e, &x, 4); w.us_tem = false; }   // endereço do contador: perto da virada de 32 bits
    if (!ativa(w, p)) { saude_geral(w); return; }
    w.gravando = opc("vcd", 0) > 0; double s = opc("s", 20); for (auto &i : w.ilha) i.uc_pos = i.uc_neg = 0;
    w.comeca_medida(); w.anda(s * 1000); w.medindo = false; mostra(w.med, s); if (w.gravando) grava_vcd(w);
    for (int c = 0; c < 3; c++) if (p.fase[c]) printf("  canal %d: %.2f uC numa polaridade e %.2f na outra; pedido %.2f mA\n", c + 1, w.ilha[c].uc_pos, w.ilha[c].uc_neg, (1.047 * w.ilha[c].vset - 0.117) / 33.333 * 1000);
    printf("  pulsos perdidos contados pelo aparelho: %d\n", perdidos(w)); CONFERE(perdidos(w) == 0, "perdeu pulsos");
    int r = pede(w, 9); CONFERE(r == 0, "parar deu %d", r); w.anda(400); CONFERE(est(w) == 1, "estado %d", est(w)); saude_geral(w);
}
// quadros do celular e SysTick contra as interrupções do pulso, em todas as fases
static void c_varre(const char *elf)
{
    Prog p; p.hz = (int)opc("hz", 100); p.intervalo = (int)opc("intervalo", 80); p.toque = (int)opc("toque", 0); for (int c = 0; c < 3; c++) { p.fase[c] = (int)opc("fase", 500); p.ma[c] = 4; }
    Mundo &b = base(elf, p); int n = (int)opc("n", 2000), tipo = (int)opc("quadro", 1); double ms = opc("ms", 120);
    Medidas tudo; std::map<std::string, int> q; int perde = 0, piores = 0; uint32_t sp = ~0u, rx = 0; uint64_t voltas = 0; Faixa erro; int p0 = perdidos(b);
    cada(b, n, [&](Mundo &w, int k) {
        w.anda(1 + k * 10.0 / n); while (w.t - std::max({ w.ult_off[0], w.ult_off[1], w.ult_off[2] }) < 300 * US || w.aceso(LIGA1) || w.aceso(LIGA2) || w.aceso(LIGA3)) w.roda(w.t + 10 * US);
        if (opc("outro", 0)) w.comeca_a_encher((int)opc("outro", 0));
        w.comeca_medida(); T fim = w.t + (T)(ms * MS);
        // tipo 1: quadro mais longo, assinado, um atrás do outro; 2: assinatura errada; 3: um só; 4: rádio quieto
        while (w.t < fim) {
            if (tipo != 4 && w.fio_livre() < w.t + MS) {
                std::vector<uint8_t> d((size_t)opc("dados", 56), (uint8_t)opc("valor", 0x5A)); Celular copia = w.cel; std::string s = w.cel.ordem((uint8_t)opc("tipo", 0x20), d);
                if (tipo == 2) { w.cel.conta = copia.conta; cifra::B16 z{}; s = Celular::texto(w.cel.monta(z, 'A', 5, 1, d)); }
                w.manda(s, w.t); w.anda(0.05); if (tipo == 3) { w.roda(fim); break; }
            } else w.anda(0.25);
        }
        w.medindo = false; w.enche = 0; w.anda(600); std::lock_guard<std::mutex> l(trinco); tudo.junta(w.med); junta_queixas(q, w); sp = std::min(sp, w.sp_min); rx += w.rx_perdidos; voltas += w.us_volta; erro.junta(w.us_erro);
        int d = perdidos(w) - p0; if (d > 0) { perde++; piores = std::max(piores, d); } if (est(w) != 5) q["saiu do estado ativo: " + std::to_string(w.cel.estado[1])]++;
    });
    printf("  %d começos diferentes, %g ms cada, %d Hz x 3 canais, fase %d us, intervalo %d us, quadro tipo %d\n", n, ms, p.hz, p.fase[0], p.intervalo, tipo); mostra(tudo, 0);
    printf("  rodadas com pulso perdido: %d (até %d pulsos)   pilha: %u   bytes perdidos: %u   relógio: %llu voltas, erro %s\n", perde, piores, 0x20002000u - sp, rx, (unsigned long long)voltas, erro.txt().c_str());
    for (auto &x : q) printf("  reclamação (%d vezes): %s\n", x.second, x.first.c_str()); ruins += (int)q.size();
}
// por toque: um toque, uma contração; soltar; PARAR colado ao toque. O toque cai em qualquer ponto do período dos pulsos
static void c_toque(const char *elf)
{
    Prog p; p.hz = 100; p.toque = 1; p.sobe = 5; p.firme = 20; p.desce = 5; p.ciclo = 40; for (int c = 0; c < 3; c++) { p.fase[c] = 500; p.ma[c] = 4; }
    Mundo &b = base(elf, p); b.anda(2500); int n = (int)opc("n", 200); const double S3 = 3000, RAMPA = 500;      // a contração inteira e a rampa de descida, em ms
    auto fala = [](Mundo &w, int traf, double ms) { T f = w.t + (T)(ms * MS); while (w.t < f) { if (traf && w.fio_livre() < w.t + MS) w.manda(w.cel.ordem(traf == 1 ? 13 : 8, traf == 1 ? std::vector<uint8_t>{ 7 } : std::vector<uint8_t>{ 0, 400 & 255, 400 >> 8 }), w.t); w.anda(0.25); } };
    for (int traf = 0; traf < 3; traf++) {
        Medidas tudo; std::map<std::string, int> q; Faixa pulsos, dura; int p0 = perdidos(b);
        cada(b, n, [&](Mundo &w, int k) {
            std::map<std::string, int> f; T on = ultimo_on(w); w.anda(1 + k * 10.0 / n); if (ultimo_on(w) != on || w.t - on < 500 * MS) f["pulso sem toque"]++;
            w.comeca_medida(); w.do_ar.clear(); w.roda(std::max(w.t, w.fio_livre())); w.manda(w.cel.ordem(13, { 7 }), w.t); w.anda(0.01); T z = w.fio_livre(); fala(w, traf, S3 + 200); w.medindo = false; T fim = ultimo_on(w); w.anda(2500);
            if (ultimo_on(w) != fim) f["pulsou depois da contração"]++; if (est(w) != 5) f["saiu da sessão: motivo " + std::to_string(w.cel.estado[1])]++; if (perdidos(w) != p0) f["pulso perdido"]++; if (w.med.incompletos) f["pulso sem a segunda fase"]++;
            std::lock_guard<std::mutex> l(trinco); pulsos.poe((double)w.med.pulsos); dura.poe((double)(fim - z) / MS); tudo.junta(w.med); junta_queixas(q, w); for (auto &x : f) q[x.first] += x.second;
        });
        printf("  %d toques, %s\n    pulsos por contração, nos três canais: %s\n    do toque ao último pulso: %s\n    erro da largura da fase: %s   intervalo: %s\n", n, traf == 0 ? "sem outras ordens" : traf == 1 ? "com toques sem parar no meio, todos recusados" : "com ordens de corrente sem parar no meio", pulsos.txt("pulsos").c_str(), dura.txt("ms").c_str(), tudo.largura.txt().c_str(), tudo.intervalo.txt().c_str());
        CONFERE(pulsos.min >= 822 && pulsos.max <= 828, "pulsos demais ou de menos"); CONFERE(dura.min > S3 - 180 && dura.max < S3 - 90, "a contração não durou o que foi pedido");      // abaixo de 1 mA não há pulso: com 4 mA e rampa de 0,5 s, os últimos 125 ms ficam em zero
        for (auto &x : q) printf("    reclamação (%d vezes): %s\n", x.second, x.first.c_str()); ruins += (int)q.size();
    }
    const char *N[] = { "soltar no meio", "toque e PARAR colados", "PARAR e toque colados", "PARAR no meio, com outro toque atrás" };
    for (int tipo = 0; tipo < 4; tipo++) {
        std::map<std::string, int> q; Faixa apagou, armar;
        cada(b, n, [&](Mundo &w, int k) {
            std::map<std::string, int> f; w.anda(1 + k * 10.0 / n); T antes = w.armar_caiu, z = 0;
            if (tipo == 0 || tipo == 3) { w.manda(w.cel.ordem(13, { 7 }), w.t); w.anda(150 + k * 2800.0 / n); }
            w.do_ar.clear(); w.roda(std::max(w.t, w.fio_livre()));
            if (tipo == 0) { w.manda(w.cel.ordem(13, { 0 }), w.t); w.anda(0.01); z = w.fio_livre(); }
            else { if (tipo == 1) w.manda(w.cel.ordem(13, { 7 }), w.t); w.manda(w.cel.ordem(9), w.t); w.anda(0.01); z = w.fio_livre(); if (tipo > 1) w.manda(w.cel.ordem(13, { 7 }), w.t); }
            w.anda(tipo ? 60 : RAMPA + 60); T on = ultimo_on(w); w.anda(3500);
            if (ultimo_on(w) != on) f["pulsou depois"]++; if (est(w) != (tipo ? 1 : 5)) f["estado " + std::to_string(est(w)) + ", motivo " + std::to_string(w.cel.estado[1])]++; if (tipo && (w.armar_caiu == antes || w.nivel[ARMAR] != BAIXO)) f["ARMAR não caiu"]++;
            std::lock_guard<std::mutex> l(trinco); apagou.poe(w.ultimo_liga_apagou > z ? (double)(w.ultimo_liga_apagou - z) / MS : 0); if (tipo) armar.poe((double)(w.armar_caiu - z) / MS); junta_queixas(q, w); for (auto &x : f) q[x.first] += x.second;
        });
        printf("  %s, %d vezes\n    último LIGA apagou: %s\n", N[tipo], n, apagou.txt("ms").c_str()); if (tipo) printf("    ARMAR em zero:      %s\n", armar.txt("ms").c_str());
        CONFERE(apagou.max < (tipo ? 1.5 : RAMPA + 20), "demorou a apagar"); if (tipo) CONFERE(armar.max < 1.5, "ARMAR demorou a cair"); for (auto &x : q) printf("    reclamação (%d vezes): %s\n", x.second, x.first.c_str()); ruins += (int)q.size();
    }
}
static void c_paradas(const char *elf)
{
    Prog p; p.hz = 100; for (int c = 0; c < 3; c++) { p.fase[c] = 500; p.ma[c] = 4; } Mundo &b = base(elf, p); int n = (int)opc("n", 400);
    struct { const char *nome; int tipo; double ms; } Q[] = { { "parada física apertada", 0, 60 }, { "ordem PARAR do celular (do fim do quadro no fio)", 1, 60 }, { "rádio caiu (do fim do aviso no fio)", 2, 60 }, { "celular mudo (do último quadro no fio)", 3, 2600 }, { "ilha 1 travou", 4, 60 }, { "PARAR pelo cabo, sem assinatura, com o celular no comando (do fim do quadro no fio)", 5, 60 } };
    for (auto &x : Q) {
        if ((x.tipo == 2 || x.tipo == 5) && opc("cabo", 0)) continue;    // com o PC no comando a queda do rádio não para nada: testes.c confere
        Faixa liga, armar; std::map<std::string, int> q; int vivos = 0, depois = 0;
        cada(b, x.tipo == 3 ? n / 4 : n, [&](Mundo &w, int k) {
            if (opc("outro", 0)) { w.comeca_a_encher((int)opc("outro", 0)); w.anda(20); }
            if (opc("trafego", 0)) for (int i = 0; i < 80; i++) { if (w.fio_livre() < w.t + MS) w.manda(w.cel.ordem(0x20, std::vector<uint8_t>(56, 0x5A)), w.t); w.anda(0.25); }
            w.anda(1 + k * 10.0 / n * (x.tipo == 3 ? 4 : 1)); T z = w.t;
            if (x.tipo == 0) { w.parada = w.ignora_ilha = true; } if (x.tipo == 4) w.ilha[0].trava = true;
            if (x.tipo == 1) { w.cel.vivo = false; w.do_ar.clear(); w.roda(std::max(w.t, w.fio_livre())); w.manda(w.cel.ordem(9), w.t); w.anda(0.01); z = w.fio_livre(); }
            if (x.tipo == 5) { w.diz_pc(Celular::solto(9), w.t); w.enche = 0; z = w.pc_livre; }
            if (x.tipo == 2) { w.solta_ar(); z = w.fio_livre(); }
            if (x.tipo == 3) { w.cel.vivo = false; w.sujo = true; w.anda(30); z = w.fio_livre(); }
            T antes = w.armar_caiu;
            if (opc("trafego", 0) && x.tipo != 1 && x.tipo != 2 && x.tipo != 3) { T f = w.t + (T)(x.ms * MS); while (w.t < f) { if (w.fio_livre() < w.t + MS) w.manda(w.cel.ordem(0x20, std::vector<uint8_t>(56, 0x5A)), w.t); w.anda(0.25); } } else w.anda(x.ms); uint64_t on = std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] }), cai = w.armar_caiu; w.anda(1200);
            std::lock_guard<std::mutex> l(trinco); if (w.armar_caiu == antes || w.nivel[ARMAR] != BAIXO) vivos++; else { armar.poe(((double)cai - (double)z) / MS); liga.poe(w.ultimo_liga_apagou > z ? (double)(w.ultimo_liga_apagou - z) / MS : 0); }
            if (std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] }) > on || w.armar_caiu != cai) depois++; junta_queixas(q, w);
        });
        printf("  %s\n    último LIGA apagou: %s\n    ARMAR em zero:      %s\n", x.nome, liga.txt("ms").c_str(), armar.txt("ms").c_str()); const double LIMITE = x.tipo == 3 ? 1500 : 1.5; CONFERE(liga.max < LIMITE && armar.max < LIMITE, "demorou a parar"); CONFERE(!vivos, "%d não pararam", vivos); CONFERE(!depois, "%d voltaram", depois);
        for (auto &y : q) printf("    reclamação (%d vezes): %s\n", y.second, y.first.c_str()); ruins += (int)q.size();
    }
}
static void c_travas(const char *elf)
{
    Prog p; p.hz = 100; for (int c = 0; c < 3; c++) { p.fase[c] = 500; p.ma[c] = 4; } Mundo &b = base(elf, p); int n = (int)opc("n", 300);
    uint32_t preso = 0; for (uint32_t a = 0xC0; a < 0xE000 && !preso; a += 2) if (b.flash[a] == 0xFE && b.flash[a + 1] == 0xE7) preso = 0x08000000 + a;
    const char *N[] = { "laço preso, interrupções vivas", "processador preso com interrupções fechadas, no meio da fase", "erro do processador (HardFault) no meio da fase" };
    for (double lsi : { 30000.0, 40000.0, 50000.0, 60000.0 }) for (int tipo = 0; tipo < 3; tipo++) {
        Faixa reinicio, liga, ilha5, q3; std::map<std::string, int> q; int naovoltou = 0, religou = 0;
        cada(b, n, [&](Mundo &w, int k) {
            w.lsi_hz = lsi; w.iw_grade = w.t; w.anda(150 + k * 10.0 / n); // a frequência nova vale desde a próxima recarga
            if (tipo) { int lim = 0; while (!(w.aceso(LIGA1) || w.aceso(LIGA2) || w.aceso(LIGA3)) && lim++ < 100000) w.roda(w.t + US); w.roda(w.t + (T)(k * 480.0 / n * US)); }
            while (w.ipsr || w.dorme) w.roda(w.t + 1);
            T z = w.t; uint32_t ri = w.reinicios, ar = (uint32_t)w.armadas;
            if (tipo == 0) w.pc = preso; if (tipo == 1) { w.pc = preso; w.primask = 1; w.sujo = true; } if (tipo == 2) w.pc = 0x30000000;
            T fim = 0, cinco = 0, bomba = 0; for (int i = 0; i < 4000; i++) { w.roda(w.t + MS / 10); if (!fim && w.reinicios > ri) fim = w.t_reset; if (!cinco && w.v5 < 3.9) cinco = w.t; if (!bomba && !w.q2) bomba = w.t; }
            w.anda(1500); std::lock_guard<std::mutex> l(trinco); if (!fim) naovoltou++; else reinicio.poe((double)(fim - z) / MS);
            liga.poe(w.ultimo_liga_apagou > z ? (double)(w.ultimo_liga_apagou - z) / US : 0); if (cinco) ilha5.poe((double)(cinco - z) / MS); if (bomba) q3.poe((double)(bomba - z) / MS); if ((uint32_t)w.armadas != ar || (fim && std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] }) > fim)) religou++; junta_queixas(q, w);
        });
        q.erase("execução em 30000000"); printf("  LSI %.0f kHz, %s\n    reinício: %s\n    último LIGA apagou depois de: %s\n    5 V das ilhas caiu: %s\n", lsi / 1000, N[tipo], reinicio.txt("ms").c_str(), liga.txt("us").c_str(), ilha5.txt("ms").c_str());
        CONFERE(!naovoltou, "%d não reiniciaram", naovoltou); CONFERE(!religou, "%d religaram sozinhos", religou); for (auto &y : q) printf("    reclamação (%d vezes): %s\n", y.second, y.first.c_str()); ruins += (int)q.size();
    }
}
static void c_relogio(const char *elf)                      // placa_us chamada em cada ciclo em volta da virada do SysTick
{
    Mundo w0; carrega(w0, elf); energia(w0, true); w0.anda(50); while (!w0.dorme) w0.roda(w0.t + 1);
    Faixa erro; int ruim = 0; double zero = 0; bool tem = false;
    for (int pm = 0; pm < 2; pm++) for (int k = -300; k < 100; k++) {
        // 800 NOPs na RAM e um salto: o SysTick vira com o processador andando, como no uso real
        auto w = std::make_unique<Mundo>(w0); for (int i = 0; i < 800; i++) { w->ram[0x1000 + 2 * i] = 0x00; w->ram[0x1001 + 2 * i] = 0xBF; }
        w->ram[0x1640] = 0x20; w->ram[0x1641] = 0x47; w->ram[0x1800] = 0xFE; w->ram[0x1801] = 0xE7;      // BX R4; laço fixo
        w->roda(w->st_feito - 600); w->dorme = false; w->primask = (uint32_t)pm; w->sujo = true; w->passo_ret = 0; w->us_ini = 0; w->us_ret = 0;
        w->r[4] = w->sim["placa_us"] | 1; w->r[14] = 0x20001801; w->pc = 0x20001000 + 2 * (uint32_t)(800 - 600 - k);
        for (int i = 0; i < 9000 && w->pc != 0x20001800; i++) w->roda(w->t + 1);
        double e = w->r[0] - (double)w->t / US; if (!tem) { zero = e; tem = true; } erro.poe(e - zero); if (fabs(e - zero) > 4) ruim++;
    }
    printf("  erro em 800 instantes de chamada: %s\n", erro.txt().c_str()); CONFERE(!ruim, "%d leituras erradas", ruim);
}
static void c_memoria(const char *elf)                      // contagem de partidas, virada de página e ajustes
{
    Mundo w; carrega(w, elf); energia(w, true); double maior = 0; uint32_t antes = 0x40; int lidas = (int)opc("n", 300); uint32_t ap = 0;
    for (int i = 0; i < lidas; i++) {
        auto v = std::make_unique<Mundo>(w); v->apagadas = v->gravacoes = 0; v->queixas.clear(); v->cel = w.cel; energia(*v, false); T z = v->t; uint32_t g = 0; double ultimo = 0;
        for (int k = 0; k < 2000; k++) { v->roda(v->t + MS / 20); if (v->gravacoes != g) { g = v->gravacoes; ultimo = (double)(v->f_ocupada - z) / MS; } } maior = std::max(maior, ultimo);
        uint32_t n = 0; for (uint32_t e = 0xF800; e < 0x10000; e += 8) { uint32_t a, b; memcpy(&a, v->flash + e, 4); memcpy(&b, v->flash + e + 4, 4); if (a == ~b) n = std::max(n, a); }
        CONFERE(n == antes + 1 && v->reinicios == 0, "partida %u depois de %u, %u reinícios", n, antes, v->reinicios); antes = n; ap += v->apagadas; if (v->apagadas) CONFERE(v->pagina_apagada >= 62, "apagou a página %u", v->pagina_apagada);
        for (auto &q : v->queixas) { printf("  reclamação: %s\n", q.first.c_str()); ruins++; } memcpy(w.flash, v->flash, sizeof w.flash); if (ruins > 5) break;
    }
    printf("  %d partidas: contagem chegou a %u, %u páginas apagadas, última gravação até %.2f ms depois do reinício\n", lidas, antes, ap, maior);
    Mundo x; carrega(x, elf); energia(x, true); memset(x.flash + 0xF400, 0x00, 1024); pareia(x); CONFERE(x.apagadas == 1 && x.pagina_apagada == 59, "página de ajustes cheia: %u apagadas", x.apagadas);
    printf("  página de ajustes cheia: apagada e gravada de novo com o celular ligado, %u reinícios, %u bytes perdidos na serial\n", x.reinicios, x.rx_perdidos); saude_geral(x);
}

// muitos testes de partida, com e sem ordens do celular no meio: esperas do documento medidas nos pinos
static void c_testes(const char *elf)
{
    Mundo b; carrega(b, elf); energia(b, true); pareia(b); b.anda(11000); int n = (int)opc("n", 64), tipo = (int)opc("quadro", 0);
    Faixa saude, baixo, dura; std::map<std::string, int> q; int maus = 0;
    cada(b, n, [&](Mundo &w, int k) {
        w.anda(k * 400.0 / n + k * 0.037); w.manda(w.cel.ordem(4, { 0xA5 })); T z = w.t; w.anda(600); bool fez = false; T solta = 0, prox = 0;
        while (est(w) == 2 && w.t - z < 60000 * (T)MS) {
            if (!fez && w.cel.estado[3] == 4) { w.parada = fez = true; solta = w.t + 400 * MS; } if (w.parada && w.t > solta) w.parada = false;
            if (tipo && w.t >= prox) { w.manda(w.cel.ordem(tipo == 1 ? 8 : 0x20, std::vector<uint8_t>(tipo == 1 ? 3 : 56, 0)), w.t); prox = w.t + (T)(opc("cada_ms", 20) * MS); }
            w.anda(1);
        }
        std::lock_guard<std::mutex> l(trinco); dura.poe((double)(w.t - z) / 48e6); saude.junta(w.saude_liga); baixo.junta(w.armar_baixo); if (est(w) != 1 || w.cel.estado[1] != 6) { maus++; q["teste terminou com motivo " + std::to_string(w.cel.estado[1]) + " passo/canal " + std::to_string(w.cel.estado[2])]++; } junta_queixas(q, w);
    });
    printf("  %d testes de partida, tráfego %d: duração %s\n  SAUDE até o primeiro LIGA: %s\n  ARMAR em zero antes de subir: %s\n", n, tipo, dura.txt("s").c_str(), saude.txt("ms").c_str(), baixo.txt("ms").c_str()); CONFERE(!maus, "%d testes não passaram", maus);
    for (auto &y : q) printf("  reclamação (%d vezes): %s\n", y.second, y.first.c_str()); ruins += (int)q.size();
}
// sinal de volta (ECO) preso num canal: o teste de partida tem de parar com o motivo 46 naquele canal
static void c_eco(const char *elf)
{
    Mundo b; carrega(b, elf); energia(b, true); pareia(b); b.anda(11000);
    cada(b, 3, [&](Mundo &w, int c) {
        w.eco_preso[c] = true; w.manda(w.cel.ordem(4, { 0xA5 })); T z = w.t, solta = 0; bool fez = false; w.anda(600);
        while (est(w) == 2 && w.t - z < 60000 * (T)MS) { if (!fez && w.cel.estado[3] == 4) { w.parada = fez = true; solta = w.t + 400 * MS; } if (w.parada && w.t > solta) w.parada = false; w.anda(1); }
        std::lock_guard<std::mutex> l(trinco); printf("  ECO_%d preso: motivo %d, canal %d\n", c + 1, w.cel.estado[1], w.cel.estado[2] + 1);
        CONFERE(w.cel.estado[1] == 46 && w.cel.estado[2] == c && w.nivel[ARMAR] != ALTO, "ECO_%d preso não foi achado: motivo %d, canal %d", c + 1, w.cel.estado[1], w.cel.estado[2] + 1);
    });
}
// SAUDE some por um instante curto: quantas vezes vira trava do canal
static void c_pisca(const char *elf)
{
    Prog p; Mundo &b = base(elf, p); int n = (int)opc("n", 1000);
    for (double us : { 60.0, 150.0, 300.0, 1000.0, 1900.0 }) for (int traf = 0; traf < 3; traf++) {
        std::atomic<int> caiu{ 0 };
        cada(b, n, [&](Mundo &w, int k) {
            w.anda(1 + k * 0.0113); if (traf) { w.manda(w.cel.ordem(traf == 1 ? 8 : 0x20, std::vector<uint8_t>(traf == 1 ? 3 : 56, 0)), w.t); w.anda(0.01); w.roda(w.fio_livre() + (T)(k % 100 * 50 * US)); }
            w.apaga_saude = w.t + (T)(us * US); w.sujo = true; w.anda(60); if (w.nivel[ARMAR] != ALTO) caiu++;
        });
        printf("  SAUDE_1 apagado por %.0f us, %s: desarmou em %d de %d\n", us, traf == 0 ? "sem ordens" : traf == 1 ? "junto com uma ordem de corrente" : "junto com um quadro de 56 dados", caiu.load(), n);
    }
}

// cristal: não parte, parte tarde, parte e logo para, para em uso. Depois, o celular tem de ver o motivo 29 e nada pode armar nem testar
typedef std::map<std::string, int> Erros;
static bool reconecta(Mundo &w)                             // o celular já pareado volta depois de um reinício
{
    w.cel.vivo = w.cel.aberta = false; w.sujo = true; w.anda(10);
    if (!espera(w, [&] { return w.mod_pronto && !w.mod_con; }, 4000)) return false;
    w.anda(50); w.conecta(); w.anda(50); w.manda(w.cel.ola()); if (!espera(w, [&] { return w.cel.aberta; }, 1000)) return false;
    w.cel.vivo = true; w.cel.prox_vivo = w.t + 100 * MS; w.sujo = true; w.anda(600); return true;
}
static void so_avisa(Mundo &w, bool voltou, Erros &e)       // voltou: o cristal partiu de novo, e a pessoa pode reconhecer
{
    auto quer = [&](bool c, const std::string &s) { if (!c) e[s]++; };
    int ar = w.armadas; T on = std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] });
    quer(w.roda_no_cristal() == voltou && (w.rcc_cr >> 19 & 1) == voltou, "relógio ou CSS errado");
    quer(est(w) == 7 && w.cel.estado[1] == 29, "o celular viu estado " + std::to_string(est(w)) + " motivo " + std::to_string(w.cel.estado.empty() ? -1 : w.cel.estado[1]));
    const std::vector<uint8_t> D[] = { { 0xA5 }, std::vector<uint8_t>(37, 0), { 0, 0 }, {}, { 0, 100, 0 } };
    for (uint8_t t = 4; t <= 8; t++) { int r = pede(w, t, D[t - 4]); quer(r == 4, "ordem " + std::to_string(t) + " deu " + std::to_string(r)); }
    int r = pede(w, 10); quer(r == (voltou ? 0 : 4), "reconhecer deu " + std::to_string(r)); w.anda(300); quer(est(w) == (voltou ? 1 : 7), "estado depois de reconhecer");
    r = pede(w, 6, { 0, 0 }); quer(r == (voltou ? 5 : 4), "armar depois de reconhecer deu " + std::to_string(r));
    w.anda(3000); quer(w.armadas == ar && std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] }) == on, "religou");
}
static void c_cristal(const char *elf)
{
    const T demora = (T)(opc("css", 10) * US);              // quanto o CSS leva para perceber
    struct { const char *nome; bool vivo; double parte, dura; int reinicios; bool bom; } P[] = {
        { "parte em 2 ms", true, 2, 0, 0, true }, { "parte em 95 ms", true, 95, 0, 0, true }, { "parte em 110 ms", true, 110, 0, 0, false }, { "não parte", false, 0, 0, 0, false },
        { "parte e para em 0,05 ms", true, 2, 0.05, 0, false }, { "parte e para em 0,2 ms", true, 2, 0.2, 2, false }, { "parte e para em 1 ms", true, 2, 1, 2, false }, { "parte e para em 100 ms", true, 2, 100, 2, false }, { "parte e para em 8 s", true, 2, 8000, 2, false }, { "parte e para em 20 s", true, 2, 20000, 2, false } };
    const int np = sizeof P / sizeof *P; std::string saida[np]; Mundo z; carrega(z, elf); energia(z, true); pareia(z); z.anda(100);
    cada(z, np, [&](Mundo &w, int k) {
        auto &p = P[k]; w.queixas.clear(); w.cristal_vivo = p.vivo; w.cristal_parte = (T)(p.parte * MS); if (p.dura > 0) w.cristal_dura = (T)(p.dura * MS); w.reinicios = 0;
        w.mod_energia = w.mod_pronto = w.mod_con = false; energia(w, false); T t0 = w.t; w.gravando = true; Erros e;
        if (p.reinicios) while (w.reinicios < (uint32_t)p.reinicios && w.t - t0 < 60000 * (T)MS) w.anda(1);
        w.anda(p.reinicios ? 600 : 200); T sai = 0; for (auto &o : w.ondas) if (!sai && o.s == ARMAR && o.n != SOLTO && o.t >= w.t_reset) sai = o.t;
        if (!reconecta(w)) e["o celular não conectou"]++;
        else if (p.bom) { if (est(w) != 1 || !w.roda_no_cristal() || !(w.rcc_cr >> 19 & 1)) e["não ficou em espera com o cristal e o CSS"]++; } else so_avisa(w, false, e);
        if (p.bom && testa(w)) { Prog q; if (!ativa(w, q)) e["não armou"]++; } if (w.reinicios != (uint32_t)p.reinicios) e["reinícios: " + std::to_string(w.reinicios)]++;
        for (auto &x : w.queixas) e[x.first] += x.second; char t[200];
        snprintf(t, sizeof t, "  %-26s %u reinícios, pinos prontos %.2f ms depois do último; %s\n", p.nome, w.reinicios, (double)(sai - w.t_reset) / MS, p.bom ? "testa, arma e pulsa com o cristal" : "relógio interno, motivo 29 no celular, tudo recusado");
        std::lock_guard<std::mutex> l(trinco); saida[k] = t; for (auto &x : e) { saida[k] += "    FALHOU (" + std::to_string(x.second) + "): " + x.first + "\n"; ruins++; }
    });
    for (auto &x : saida) printf("%s", x.c_str());

    int fim[2][2] = {}; Erros eb; Faixa volta_em;           // para uma vez, a cada 2 us da partida, e volta; ou para em toda partida no mesmo ponto, de 90 a 130 us, em volta da troca de relógio. O motivo tem de aparecer sempre
    cada(z, 660, [&](Mundo &w, int k) {
        bool sempre = k >= 500; w.queixas.clear(); w.cristal_dura = sempre ? 90 * US + (k - 500) * US / 4 : (k * 2 + 1) * US; w.mod_energia = w.mod_pronto = w.mod_con = false; energia(w, false); T t0 = w.t; w.reinicios = 0; Erros f;
        w.anda(3); if (!sempre) w.cristal_dura = NUNCA_T; espera(w, [&] { return w.reinicios > (uint32_t)sempre; }, sempre ? 1200 : 600); T r = w.t_reset - t0; bool caiu = w.reinicios > 0;
        if (!reconecta(w)) f["o celular não conectou"]++;
        else if (est(w) == 7 && w.cel.estado[1] == 29 && w.reinicios <= 1u + sempre && !w.armadas) { std::lock_guard<std::mutex> l(trinco); fim[sempre][caiu]++; }
        else f["ficou em estado " + std::to_string(est(w)) + (sempre ? ", para sempre" : ", para uma vez")]++;
        std::lock_guard<std::mutex> l(trinco); if (caiu && !sempre) volta_em.poe((double)r / MS); for (auto &x : w.queixas) f[x.first] += x.second; for (auto &x : f) eb[x.first] += x.second;
    });
    printf("  para uma vez, no primeiro 1 ms depois de partir (500 instantes): %d seguem no relógio interno e %d reiniciam, com o motivo 29\n    reinício pelo cão, desde a energia: %s\n", fim[0][0], fim[0][1], volta_em.txt("ms").c_str());
    printf("  para em toda partida, de 90 a 130 us depois de partir (160 instantes): %d nem reiniciam e %d reiniciam 2 vezes, com o motivo 29\n", fim[1][0], fim[1][1]);
    for (auto &x : eb) CONFERE(false, "%s (%d vezes)", x.first.c_str(), x.second);

    Prog p; p.hz = 100; for (int c = 0; c < 3; c++) { p.fase[c] = 500; p.ma[c] = 4; }
    Mundo &b = base(elf, p); b.css_demora = demora; Mundo &s = *new Mundo; s.css_demora = demora; carrega(s, elf); energia(s, true); pareia(s); testa(s); int n = (int)opc("n", 200);
    const char *N[] = { "no meio de uma fase", "no intervalo entre as fases", "em repouso, em sessão", "no teste de partida", "parado, sem energia nas ilhas" };
    for (int tipo = 0; tipo < 5; tipo++) {
        Faixa liga, chave, cinco, reinicio; Erros e; int acesos = 0;
        cada(tipo < 3 ? b : s, n, [&](Mundo &w, int k) {
            Erros f; auto acesa = [&] { return w.aceso(LIGA1) || w.aceso(LIGA2) || w.aceso(LIGA3); }; auto ate = [&](bool x) { while (acesa() != x) w.roda(w.t + US / 4); };
            if (tipo < 3) {                                  // k escolhe o canal, a fase e o ponto dentro dela
                w.anda(1 + k % 3 * 3.4); while (w.g[0].odr == 1 || !acesa() || w.nfase[0] + w.nfase[1] + w.nfase[2] < 0) w.roda(w.t + US / 4);
                ate(false); ate(true); ate(false); ate(true); ate(false);      // agora está depois da primeira ou da segunda fase
                T a = w.t; ate(true); bool curto = w.t - a < 200 * US;         // curto: acabou de passar um intervalo, e esta é a segunda fase
                double x = (double)(k % 50) / 50;
                if (tipo == 0) w.roda(w.t + (T)(x * 495 * US));
                else { if (curto) { ate(false); ate(true); } ate(false); if (tipo == 1) w.roda(w.t + (T)(x * 80 * US)); else { ate(true); ate(false); w.roda(w.t + (T)((100 + x * 1500) * US)); } }
            } else if (tipo == 3) {
                if (pede(w, 4, { 0xA5 }) != 1) f["teste não começou"]++;
                espera(w, [&] { return est(w) == 2 && w.cel.estado[3] == 4; }, 5000); w.parada = true; w.anda(500); w.parada = false; w.anda(1000 + k * 9000.37 / n);
            } else w.anda(k * 0.037);
            bool on = acesa(); if (tipo == 0 ? !on : tipo < 3 && on) f["errou o instante"]++;
            T z = w.t; uint32_t ri = w.reinicios; int ar = w.armadas; bool volta = k & 1; w.cristal_vivo = volta; w.cristal_para(z); T fim5 = 0; bool alto = false;
            for (int i = 0; i < 5000 && w.reinicios == ri; i++) { w.roda(w.t + MS / 10); if (!fim5 && w.v5 < 3.9) fim5 = w.t; if (w.reinicios == ri && w.nmi_em > z && w.t > w.nmi_em + 50 * US && (w.nivel[ARMAR] == ALTO || w.nivel[BATE] == ALTO)) alto = true; }
            if (w.reinicios != ri + 1) f["não reiniciou"]++; if (w.nmi_em <= z) f["sem NMI"]++; if (alto) f["o NMI não baixou ARMAR e BATE"]++;
            T r = w.t_reset; for (int i = 0; i < 3000 && !fim5; i++) { w.roda(w.t + MS / 10); if (w.v5 < 3.9) fim5 = w.t; }
            if (on && !(w.ultimo_liga_apagou > z && w.ultimo_liga_apagou <= w.nmi_em)) f["LIGA não apagou por hardware"]++;
            if (tipo < 3 && (w.armar_caiu <= z || w.armar_caiu > w.nmi_em + 50 * US)) f["ARMAR não caiu até 50 us depois do NMI"]++; if (tipo < 3 && fim5 > w.nmi_em + 2 * MS) f["os 5 V das ilhas demoraram mais de 2 ms"]++;
            if (w.nivel[ARMAR] == ALTO || w.nivel[BATE] == ALTO) f["ARMAR ou BATE em 1"]++;
            if (std::max({ w.ult_on[0], w.ult_on[1], w.ult_on[2] }) > z || w.armadas != ar) f["religou"]++;
            if (k % 10 < 2) { if (!reconecta(w)) f["o celular não conectou"]++; else so_avisa(w, volta, f); }
            for (auto &x : w.queixas) f[x.first] += x.second;
            std::lock_guard<std::mutex> l(trinco); if (on) { acesos++; liga.poe((double)(w.ultimo_liga_apagou - z) / US); } if (w.armar_caiu > z) chave.poe((double)(w.armar_caiu - z) / US); if (tipo < 3) cinco.poe((double)(fim5 - z) / MS); reinicio.poe((double)(r - z) / MS); for (auto &x : f) e[x.first] += x.second;
        });
        printf("  o cristal para %s, %d vezes (%d com LIGA aceso)\n", N[tipo], n, acesos);
        if (acesos) printf("    LIGA apagou, pelo freio: %s\n", liga.txt().c_str());
        if (chave.n) printf("    ARMAR em zero:           %s\n", chave.txt().c_str());
        if (cinco.n) printf("    5 V das ilhas caiu:      %s\n", cinco.txt("ms").c_str());
        printf("    reinício pelo cão:       %s\n", reinicio.txt("ms").c_str()); for (auto &x : e) printf("    FALHOU (%d vezes): %s\n", x.second, x.first.c_str()); ruins += (int)e.size();
    }
    auto w = std::make_unique<Mundo>(b); Erros e;           // duas voltas: a marca da primeira parada tem de sumir quando a pessoa reconhece
    for (int i = 0; i < 2; i++) { w->cristal_para(w->t); w->anda(1000); CONFERE(reconecta(*w), "não conectou"); so_avisa(*w, true, e); CONFERE(testa(*w) && ativa(*w, p), "não voltou a funcionar"); }
    for (auto &x : e) CONFERE(false, "%s", x.first.c_str());
    printf("  parou e voltou, duas vezes: reconhecer, teste de partida e armar por ordem da pessoa: %s\n", ruins ? "HÁ PROBLEMAS" : "funciona"); for (auto &x : w->queixas) CONFERE(false, "%s", x.first.c_str());

    const char *R[] = { "outro reinício antes de reconhecer: motivo 29 de novo", "outro reinício depois de reconhecer: sem motivo", "outra parada depois de reconhecer, no teste, antes de ARMAR subir: reconhece de novo" };
    for (int caso = 0; caso < 3; caso++) {                  // parou uma vez e voltou; daqui em diante o cristal está bom, menos no caso 2
        auto v = std::make_unique<Mundo>(s); Erros f; v->cristal_para(v->t); v->anda(1000); CONFERE(reconecta(*v), "não conectou"); int ruim = ruins;
        if (caso) CONFERE(pede(*v, 10) == 0, "reconhecer deu %d", v->cel.resp);
        if (caso < 2) { v->reinicio_do_cao(v->t); v->anda(1000); CONFERE(reconecta(*v), "não conectou"); CONFERE(est(*v) == (caso ? 1 : 7) && v->cel.estado[1] == (caso ? 0 : 29), "estado %d motivo %d", est(*v), v->cel.estado[1]); }
        else {
            espera(*v, [&] { return v->cel.estado[5] == 0; }, 12000); int ar = v->armadas; CONFERE(pede(*v, 4, { 0xA5 }) == 1, "testar deu %d", v->cel.resp); v->anda(400); CONFERE(est(*v) == 2 && v->armadas == ar, "o teste passou do ponto");
            v->cristal_para(v->t); v->anda(1000); CONFERE(reconecta(*v), "não conectou"); so_avisa(*v, true, f);
        }
        for (auto &x : v->queixas) f[x.first] += x.second; for (auto &x : f) CONFERE(false, "%s", x.first.c_str());
        printf("  %s: %s\n", R[caso], ruins == ruim ? "certo" : "ERRADO");
    }
}

// programa de bancada (bancada_t2.elf): ensaio do corte do capacitor, com o resultado lido no LED
static int le_luz(Mundo &w, int &a, int &b)                  // 0 passou, 1 a 11 motivo, -1 aceso direto, -2 escolha
{
    auto acesa = [&] { return w.nivel[LED] == BAIXO; };
    auto dura = [&](bool x, int max) { int t = 0; while (acesa() == x && t < max) { w.anda(1); t++; } return t; };
    auto conta = [&] { int n = 0; do { dura(true, 5000); n++; } while (dura(false, 700) < 700); return n; };
    if (dura(true, 3000) >= 3000) return -1;
    for (int v = 0; v < 60; v++) {
        dura(false, 5000); int t = dura(true, 3000); if (t >= 3000) return -1;
        if (t > 1900) { dura(false, 5000); a = conta(); dura(false, 5000); b = conta(); return 0; }
        if (t > 40 && t < 60) { while (dura(false, 700) < 100) dura(true, 100); dura(false, 5000); return conta(); }
        if (t > 450 && t < 550 && v > 4) return -2;
    }
    return -3;
}
static void c_corte(const char *elf)
{
    struct { const char *nome; int canal; bool m0, m1; double ohm; int parada_ms, quer; } Q[] = {
        { "canal 1, placa boa", 0, false, false, 220, 0, 0 }, { "canal 2, placa boa", 1, false, false, 220, 0, 0 }, { "canal 3, placa boa", 2, false, false, 220, 0, 0 },
        { "corte morto com POL aceso", 0, true, false, 220, 0, 7 }, { "corte morto com POL apagado", 1, false, true, 220, 0, 8 }, { "os dois mortos", 2, true, true, 220, 0, 9 },
        { "sem resistor", 0, false, false, 0, 0, 5 }, { "parada apertada nos pulsos normais", 1, false, false, 220, 500, 1 }, { "parada apertada nos pulsos de uma polaridade", 2, false, false, 220, 640, 1 } };
    const int n = sizeof Q / sizeof *Q; std::string saida[n]; Mundo b; carrega(b, elf); energia(b, true); CONFERE(b.sim.count("cmac") == 0, "este não é o programa de bancada"); b.anda(500);
    CONFERE(!(b.apb1enr >> 17 & 1) && (b.g[0].moder >> 4 & 3) == 1 && b.g[0].odr >> 2 & 1 && !(b.g[0].moder >> 30 & 3) && (b.g[0].pupdr >> 30 & 3) == 1, "o programa de bancada mexeu na porta do PC");
    CONFERE(!b.primeiro_ato, "mexeu sozinho");
    cada(b, n, [&](Mundo &w, int k) {
        auto &q = Q[k]; auto aperta = [&](double ms) { w.botao = true; w.anda(ms); w.botao = false; w.anda(60); };
        w.carga_ohm[q.canal] = q.ohm; w.corte_morto[0] = q.m0; w.corte_morto[1] = q.m1; for (auto &x : w.fase_us) x = 500;
        for (int i = 0; i < q.canal; i++) aperta(100);
        aperta(3100); w.comeca_medida(); w.gravando = true;
        if (q.parada_ms) { while (!w.armadas) w.anda(1); w.anda(q.parada_ms); w.parada = w.ignora_ilha = true; w.anda(300); }
        w.anda(q.parada_ms ? 20000 : 50000); w.gravando = false; w.parada = false; uint64_t arm = (uint64_t)w.armadas; w.anda(q.parada_ms ? 20000 : 1);
        // dos pinos: pulsos de uma fase com POL aceso e com POL apagado, e o maior tempo ligado em 100 ms
        int lado[2] = {}, normais = 0, outros = 0; T sobe = 0, ult = 0; bool pol = false; std::vector<std::pair<T, double>> acesos; struct P { T t; bool pol; }; std::vector<P> v;
        for (auto &o : w.ondas) {
            if (o.s == POL1 + q.canal) pol = o.n == BAIXO;
            if (o.s <= LIGA3 && o.s != q.canal && o.n == BAIXO) outros++;
            if (o.s == LIGA1 + q.canal) { if (o.n == BAIXO) { sobe = o.t; v.push_back({ o.t, pol }); } else if (sobe) acesos.push_back({ sobe, (double)(o.t - sobe) / US }); }
        }
        for (size_t i = 0; i < v.size(); i++) { bool par = (i + 1 < v.size() && v[i + 1].t - v[i].t < MS) || (i && v[i].t - v[i - 1].t < MS); if (par) normais++; else lado[v[i].pol ? 0 : 1]++; } (void)ult;
        double pior = 0; for (size_t i = 0; i < acesos.size(); i++) { double s = 0; for (size_t j = i; j < acesos.size() && acesos[j].first < acesos[i].first + 100 * MS; j++) s += acesos[j].second; pior = std::max(pior, s / 1000); }
        int a = 0, c = 0, r = le_luz(w, a, c); char t[400]; std::lock_guard<std::mutex> l(trinco);
        snprintf(t, sizeof t, "  %-46s LED: %s %d (%d e %d)   nos pinos: %d fases normais, %d com POL aceso, %d com POL apagado; até %.1f%% do tempo em 100 ms\n", q.nome, r ? "motivo" : "passou", r, a, c, normais, lado[0], lado[1], pior);
        saida[k] = t; if (k == 0) saida[k] += "    fase a mais que 500 us: " + w.med.largura.txt() + "\n    POL firme antes de LIGA: " + w.med.pol_antes.txt() + "\n    SAUDE até LIGA: " + w.saude_liga.txt("ms") + "\n    BATE, meio período: " + w.med.bate_meio.txt() + "\n";
        CONFERE(r == q.quer, "%s: deu %d", q.nome, r); CONFERE(!outros, "%s: outro canal pulsou", q.nome); CONFERE(pior < 10.6, "%s: %.2f%% do tempo", q.nome, pior); CONFERE((uint64_t)w.armadas == arm && w.nivel[ARMAR] == BAIXO, "%s: religou", q.nome);
        if (!r) CONFERE(a == lado[0] && c == lado[1] && a == 7 && c == 7 && normais == 80, "%s: contagem", q.nome);
        if (q.parada_ms) CONFERE(q.parada_ms == 500 ? normais > 2 && normais < 38 && !lado[0] : normais == 40 && lado[0] > 0 && lado[0] < 7, "%s: a parada não caiu na hora certa", q.nome);
        for (auto &y : w.queixas) { saida[k] += "    reclamação: " + y.first + "\n"; ruins++; } CONFERE(!w.falhas_cpu && !w.reinicios && !w.gravacoes && !w.apagadas && !w.mod_energia, "%s: falha, reinício, gravação ou rádio", q.nome);
    });
    for (auto &x : saida) printf("%s", x.c_str());
}

static void c_cristal_bancada(const char *elf)              // 12 piscadas, e nada começa sem o cristal; se ele voltou, um clique reconhece
{
    for (int k = 0; k < 4; k++) {
        const char *N[] = { "não parte", "para no ensaio e não volta", "para no ensaio e volta", "parte e logo para, sempre" }; bool volta = k == 2;
        Mundo w; carrega(w, elf); energia(w, true); CONFERE(w.sim.count("cmac") == 0, "este não é o programa de bancada"); if (k == 0) w.cristal_vivo = false; if (k == 3) w.cristal_dura = MS;
        auto aperta = [&](double ms) { w.botao = true; w.anda(ms); w.botao = false; w.anda(60); }; int a, c;
        w.carga_ohm[0] = 220; w.anda(k == 3 ? 2000 : 500);
        if (k == 1 || k == 2) { aperta(3100); espera(w, [&] { return w.armadas > 0; }, 30000); w.anda(520); while (!w.aceso(LIGA1) || w.nivel[BATE] != ALTO) w.roda(w.t + US); w.cristal_vivo = volta; w.cristal_para(w.t); w.anda(0.1); CONFERE(w.nmi_em && !w.reinicios && w.nivel[ARMAR] == BAIXO && w.nivel[BATE] == BAIXO, "o NMI não baixou ARMAR e BATE"); w.anda(1000); CONFERE(w.ultimo_liga_apagou <= w.nmi_em, "LIGA não apagou por hardware"); }
        int ar = w.armadas; T on = w.ult_on[0]; int r = le_luz(w, a, c); CONFERE(r == 12, "%s: LED %d", N[k], r);
        aperta(3100); w.anda(20000); aperta(100); int d = le_luz(w, a, c); CONFERE(d == (volta ? -2 : 12), "%s: depois do clique, LED %d", N[k], d);
        if (!volta) { aperta(3100); w.anda(20000); } CONFERE(w.armadas == ar && w.ult_on[0] == on, "%s: ligou", N[k]); CONFERE(w.roda_no_cristal() == volta, "%s: relógio errado", N[k]);
        printf("  o cristal %-28s %u reinícios, LED com 12 piscadas; depois do clique: %s\n", N[k], w.reinicios, d == -2 ? "escolha do canal" : "12 piscadas");
        if (volta) { w.reinicio_do_cao(w.t); w.anda(500); CONFERE(le_luz(w, a, c) == -2, "outro reinício repetiu o aviso já reconhecido"); }
        for (auto &x : w.queixas) CONFERE(false, "%s", x.first.c_str());
    }
}

int main(int argc, char **argv)
{
    static const struct { const char *n; void (*f)(const char *); } C[] = { { "cpu", c_cpu }, { "partida", c_partida }, { "sessao", c_sessao }, { "varre", c_varre }, { "toque", c_toque }, { "paradas", c_paradas }, { "travas", c_travas }, { "relogio", c_relogio }, { "testes", c_testes }, { "eco", c_eco }, { "pisca", c_pisca }, { "memoria", c_memoria }, { "corte", c_corte }, { "cristal", c_cristal }, { "cristal_bancada", c_cristal_bancada } };
    if (argc < 3) { printf("uso: emulador <fes_t2.elf> <cpu|partida|sessao|varre|toque|paradas|travas|relogio|memoria|testes|eco|pisca|corte|cristal|cristal_bancada> [opção=valor]\n"); return 2; }
    for (int i = 3; i < argc; i++) { std::string s = argv[i]; size_t k = s.find('='); if (k != std::string::npos) OPC[s.substr(0, k)] = atof(s.c_str() + k + 1); }
    for (auto &c : C) if (!strcmp(c.n, argv[2])) { printf("== %s", c.n); for (int i = 3; i < argc; i++) printf(" %s", argv[i]); printf("\n"); c.f(argv[1]); printf("%s: %s\n", c.n, ruins ? "HÁ PROBLEMAS" : "passou"); return ruins != 0; }
    printf("cenário desconhecido\n"); return 2;
}
