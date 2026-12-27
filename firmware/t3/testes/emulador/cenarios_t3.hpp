// O que só a T3 tem: o conversor que corre sozinho com TIM15 e DMA, e o leitor do músculo. Entra no fim de t2/testes/emulador/principal.cpp.
static int lv(Mundo &w, int i) { return (int)w.cel.leitura.size() <= i ? -1 : w.cel.leitura[(size_t)i]; }
static int lv16(Mundo &w, int i) { return lv(w, i) | lv(w, i + 1) << 8; }
static bool pinos_analogicos(Mundo &w, int quais) { bool ok = true; for (int c = 0; c < 3; c++) ok = ok && ((w.g[0].moder >> 2 * (3 + c) & 3) == 3) == (quais >> c & 1); return ok; }
static bool pol_so(Mundo &w, int quais) { bool ok = true; for (int c = 0; c < 3; c++) ok = ok && w.aceso(POL1 + c) == (quais >> c & 1); return ok; }
static void tempos_do_laco(Mundo &w, const char *q) { printf("  %-34s um passo do laço: %s\n", q, w.med.passo.txt().c_str()); CONFERE(w.med.passo.max < 3000, "passo de %.0f us", w.med.passo.max); }

// nas cópias que correm ao mesmo tempo, o que saiu errado é contado em Erros e aparece no fim
static std::string frase(const char *f, ...) { char b[200]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a); return b; }
static void quer(Erros &e, bool certo, const std::string &s) { if (!certo) e[s]++; }
static void soma(Erros &q, const Erros &e, const Mundo &w) { for (auto &x : e) q[x.first] += x.second; junta_queixas(q, w); }
static void mostra(const Erros &q) { for (auto &x : q) printf("    FALHOU em %d: %s\n", x.second, x.first.c_str()); ruins += (int)q.size(); }
static std::string viu(Mundo &w) { return frase("estado %d, motivo %d", est(w), w.cel.estado.empty() ? -1 : w.cel.estado[1]); }
static bool diz_parada(Mundo &w) { return w.cel.estado[4] >> 2 & 1; }

// programa por toque com 0,5 s de subida e de descida; firme e ciclo em décimos de segundo. Manda e arma; devolve o que deu errado
static std::string programa_toque(Mundo &w, int hz, int canais, int fase, int firme, int ciclo)
{
    for (auto &x : w.carga_ohm) x = 500;
    std::vector<uint8_t> d = { (uint8_t)hz, 80, 1, (uint8_t)ciclo, (uint8_t)(ciclo >> 8), 3600 & 255, 3600 >> 8 };
    for (int c = 0; c < 3; c++) { uint8_t a = c < canais; d.insert(d.end(), { a, 16, (uint8_t)fase, (uint8_t)(fase >> 8), 0, 0, 5, (uint8_t)firme, (uint8_t)(firme >> 8), 5 }); w.fase_us[c] = a ? fase : 0; }
    w.freq = hz; int r = pede(w, 5, d); if (r) return frase("programa deu %d", r); uint32_t x = w.cel.extra; r = pede(w, 6, { (uint8_t)x, (uint8_t)(x >> 8) }); if (r != 1) return frase("armar deu %d", r);
    return espera(w, [&] { return est(w) == 4; }, 3000) ? "" : "não armou: " + viu(w);
}
static void comeca(Mundo &w, int quais, int ma)                             // iniciar, um toque, e a corrente sobe durante a contração
{
    int r = pede(w, 7); CONFERE(r == 0, "iniciar deu %d", r); r = pede(w, 13, { (uint8_t)quais }); CONFERE(r == 0, "tocar deu %d", r);
    for (int k = 200; k <= ma * 100; k += 200) for (int c = 0; c < 3; c++) if (quais >> c & 1) { r = pede(w, 8, { (uint8_t)c, (uint8_t)k, (uint8_t)(k >> 8) }); CONFERE(r == 0, "corrente deu %d", r); }
}
static bool descansou(Mundo &w) { for (int c = 0; c < 3; c++) if (w.cel.estado[26 + 6 * c] >> 2 & 1 || w.cel.estado[27 + 6 * c]) return false; return est(w) == 5; }
static std::string escuta(Mundo &w, int quais, int s)                       // janela de s segundos no canal 1, ponto de 6 uV; volta na vez da pessoa
{
    int r = pede(w, 14, { (uint8_t)quais, 0, 60, 0, (uint8_t)s }); if (r != 1) return frase("escutar deu %d", r);
    return espera(w, [&] { return lv(w, 0) == 3; }, 9000) ? "" : frase("não escutou: fase %d, fim %d", lv(w, 0), lv(w, 1));
}
static bool nasce(Mundo &w, const char *elf) { carrega(w, elf); energia(w, true); return pareia(w) && testa(w); }
static bool contrai_e_descansa(const char *elf, Mundo &con, Mundo &des, int hz, int canais, int fase)      // a mesma sessão em dois momentos: no meio de uma contração de 21 s, e já em repouso, podendo escutar
{
    if (!nasce(con, elf)) return false; std::string s = programa_toque(con, hz, canais, fase, 200, 300); CONFERE(s.empty(), "%s", s.c_str()); comeca(con, (1 << canais) - 1, 4); con.anda(1500);
    des = con; pede(des, 13, { 0 }); bool ok = espera(des, [&] { return descansou(des); }, 40000); CONFERE(ok, "não descansou"); return !ruins;
}
static bool contrai_e_escuta(const char *elf, Mundo &con, Mundo &esc, int canais) { if (!contrai_e_descansa(elf, con, esc, 35, canais, 300)) return false; std::string s = escuta(esc, (1 << canais) - 1, 20); CONFERE(s.empty(), "%s", s.c_str()); esc.anda(300); return !ruins; }

static void c_leitura(const char *elf)
{
    Mundo w{}; if (!nasce(w, elf)) return;
    CONFERE(w.cel.estado[4] >> 5 & 1, "o ESTADO tem de dizer que há leitor"); std::string s = programa_toque(w, 35, 2, 300, 20, 70); CONFERE(s.empty(), "%s", s.c_str()); if (ruins) return;
    // aprender: a pessoa segue as fases que chegam ao celular
    w.comeca_medida(); uint32_t voltas = w.voltas_adc; T t0 = w.t; uint64_t pulsos = w.med.pulsos;
    int r = pede(w, 15, { 3 }); CONFERE(r == 1, "ensinar deu %d", r); bool ok = espera(w, [&] { return lv(w, 0) >= 4; }, 1500); CONFERE(ok, "não começou");
    CONFERE(pinos_analogicos(w, 3) && pol_so(w, 3), "pinos ou POL errados"); int fase = 0; T mudou = w.t; double antes[2] = { 1, 1 };
    for (int i = 0; i < 40000 && lv(w, 0); i++) {
        if (lv(w, 0) != fase) { fase = lv(w, 0); mudou = w.t; }
        bool ja = w.t - mudou > 400 * MS; double f = (fase == 5) == ja ? 20 : 1; antes[0] += (f - antes[0]) / 50; w.musc_uv[0] = antes[0]; w.anda(1);
    }
    double seg = (double)(w.t - t0) / 48e6; w.musc_uv[0] = 1; w.anda(300);
    CONFERE(lv(w, 1) == 8 && lv(w, 11 + 5) == 1 && lv(w, 23 + 5) == 2, "fim %d, qualidades %d e %d", lv(w, 1), lv(w, 11 + 5), lv(w, 23 + 5));
    int rep = lv16(w, 11 + 6), esf = lv16(w, 11 + 8), gat = lv16(w, 11 + 10);
    printf("  aprendeu em %.1f s: repouso %.1f uV, esforço %.1f uV, ponto %.1f uV; rede medida %d uV (posta 60)\n", seg, rep / 10., esf / 10., gat / 10., lv16(w, 11 + 2));
    CONFERE(esf > 140 && esf < 300 && rep > 8 && rep < 40 && gat > rep && gat < esf, "números fora do esperado"); CONFERE(w.med.pulsos == pulsos, "pulso durante o aprendizado"); CONFERE(pinos_analogicos(w, 0) && pol_so(w, 0), "o leitor ficou aberto");
    double v = (double)(w.voltas_adc - voltas) / ((double)(w.t - t0) / 48e6); printf("  conversor: %.2f voltas por segundo, %u pedidos perdidos, %u sobras\n", v, w.pedidos_perdidos, w.sobras_adc); CONFERE(fabs(v - 9600) < 1 && !w.pedidos_perdidos && !w.sobras_adc, "conversor");
    tempos_do_laco(w, "aprendendo, 2 canais:");
    // começar, subir por toque, e então a janela de escuta
    comeca(w, 1, 6); ok = espera(w, [&] { return descansou(w); }, 15000); CONFERE(ok, "não descansou"); Faixa atraso, abre;
    for (int volta = 0; volta < 6; volta++) {
        w.anda(37 * volta); w.comeca_medida(); T p0 = w.t; uint32_t resp = w.cel.respostas; int pulados = perdidos(w); r = pede(w, 14, { 1, 0, (uint8_t)gat, (uint8_t)(gat >> 8), 10 }); CONFERE(r == 1, "escutar deu %d (%u)", r, w.cel.respostas - resp);
        ok = espera(w, [&] { return lv(w, 0) == 3; }, 9000); CONFERE(ok, "não escutou: fase %d fim %d", lv(w, 0), lv(w, 1)); abre.poe((double)(w.t - p0) / 48e3); w.anda(1000); CONFERE(!w.med.pulsos && pinos_analogicos(w, 1) && pol_so(w, 1), "pulso ou pinos errados escutando");
        if (volta == 4) { r = pede(w, 9); CONFERE(r == 0, "parar deu %d", r); w.anda(2); CONFERE(pinos_analogicos(w, 0) && pol_so(w, 0) && w.nivel[ARMAR] != ALTO, "parar não fechou o leitor"); w.musc_uv[0] = 20; w.anda(3000); CONFERE(!w.med.pulsos, "pulso depois de parar"); break; }
        w.musc_uv[0] = 20; T e0 = w.t; ok = espera(w, [&] { return w.med.pulsos > 0; }, 3000); CONFERE(ok, "o esforço não soltou a contração"); atraso.poe((double)(w.ini_fase1[0] - e0) / 48e3); CONFERE(pinos_analogicos(w, 0), "pino analógico durante a contração");
        w.anda(4000); uint64_t n = w.med.pulsos; CONFERE(n >= 98 && n <= 101, "%llu pulsos numa contração", (unsigned long long)n); CONFERE(perdidos(w) == pulados, "a placa pulou %d pulsos", perdidos(w) - pulados);
        w.anda(6000); CONFERE(w.med.pulsos == n, "contraiu outra vez sem toque"); w.musc_uv[0] = 1;
        CONFERE(w.med.largura.max < .5 && w.med.largura.min > -.5 && !w.med.incompletos, "ondas: %s", w.med.largura.txt().c_str());
    }
    printf("  da ordem até a vez da pessoa: %s\n  do esforço até o primeiro pulso: %s\n", abre.txt("ms").c_str(), atraso.txt("ms").c_str()); CONFERE(atraso.max < 700, "demorou");
    tempos_do_laco(w, "escutando e contraindo:"); saude_geral(w);
}

static void c_leitor_curto(const char *elf)                    // a peça que separa o leitor em curto: o teste de partida tem de achar, e só ela
{
    for (int k = 0; k < 8; k++) {
        Mundo w{}; carrega(w, elf); energia(w, true); double luz = k & 1 ? .25 : 1.6; for (auto &x : w.luz_v) x = luz; int c = k / 2; if (c < 3) w.leitor_curto[c] = true;
        if (!pareia(w)) return; espera(w, [&] { return est(w) == 1 && w.cel.estado[5] == 0; }, 12000); int r = pede(w, 4, { 0xA5 }); CONFERE(r == 1, "testar deu %d", r);
        espera(w, [&] { return est(w) == 2 && w.cel.estado[3] == 4; }, 5000); w.anda(700); w.parada = true; w.anda(500); w.parada = false; espera(w, [&] { return est(w) != 2; }, 60000); w.anda(300);
        printf("  luz de %.2f V, defeito no canal %d: motivo %d, canal %d\n", luz, c < 3 ? c + 1 : 0, w.cel.estado[1], (w.cel.estado[2] + 1) & 255);
        if (c < 3) CONFERE(w.cel.estado[1] == 55 && w.cel.estado[2] == c, "não achou"); else CONFERE(w.cel.estado[1] == 6, "peça boa reprovada"); ruins += (int)w.queixas.size();
    }
}

// Quanto o opto pode demorar sem a prova do leitor reprovar uma peça boa. Parte de 50 ms antes do pulso da prova do canal 1 e muda a luz, o atraso e o ponto da volta do conversor em que o pulso cai
static void c_opto(const char *elf)
{
    Mundo &b = *new Mundo{}; carrega(b, elf); energia(b, true); if (!pareia(b)) return; espera(b, [&] { return est(b) == 1 && b.cel.estado[5] == 0; }, 12000); int r = pede(b, 4, { 0xA5 }); CONFERE(r == 1, "testar deu %d", r);
    espera(b, [&] { return est(b) == 2 && b.cel.estado[3] == 4; }, 5000); b.anda(700); b.parada = true; b.anda(500); b.parada = false; bool ok = espera(b, [&] { return pinos_analogicos(b, 1); }, 10000); CONFERE(ok, "não chegou à prova"); b.anda(200);
    const int N = (int)opc("n", 48);
    for (int curto = 0; curto < 2; curto++) for (double luz : { .125, .37, 1.6, 2.1 }) {
        if (!curto && luz < .3) continue; printf("  repouso em %.2f V, peça %s; reprovadas de %d, por constante de tempo do opto:", b.vdda - luz, curto ? "em curto" : "boa", N);
        for (double tau : curto ? std::vector<double>{ 0, 25 } : std::vector<double>{ 25, 50, 60, 70, 80, 100 }) {
            int mas = 0, nada = 0; Erros q;
            cada(b, N, [&](Mundo &w, int k) {
                for (auto &x : w.luz_v) x = luz; w.tau_opto = tau > 0 ? tau : 1e-3; w.leitor_curto[0] = curto; w.tim15.tb += (T)(k * 5000 / N); w.volta_t = 0; w.sujo = true;
                espera(w, [&] { return est(w) == 7 || w.cel.estado[3] == 8; }, 800); std::lock_guard<std::mutex> l(trinco); if (est(w) == 7 && w.cel.estado[1] == 55) mas++; else if (est(w) == 7 || w.cel.estado[3] != 8) nada++; soma(q, {}, w);
            });
            printf(" %.0f us, %d;", tau, mas); if (curto ? mas < N : tau <= 60 && mas) q[curto ? "o defeito passou" : "peça boa reprovada"]++; if (nada) q["a prova não chegou ao fim"] += nada; if (!q.empty()) printf("\n"); mostra(q);
        }
        printf("\n");
    }
}

static void perde_leitura(Mundo &w) { while (w.a_no < 0) w.roda(w.t + US); w.a_isr |= 4; }      // o DMA não pegou uma conversão a tempo: a seguinte levanta OVR, e o DMA para
static void erra_dma(Mundo &w) { w.d_ccr &= ~1u; w.d_isr |= 9; }                                 // RM0360, 10.4.5: o canal se desliga e só volta com o aviso apagado
static void desloca(Mundo &w, int n) { while (w.a_no >= 0 || w.d_nd % 7) w.roda(w.t + US); for (int i = 0; i < n; i++) w.d_nd = w.d_nd > 1 ? w.d_nd - 1 : w.d_ini; }
static void tropeco(Mundo &w, int k) { if (k % 8 == 0) perde_leitura(w); else if (k % 8 == 7) erra_dma(w); else desloca(w, k % 8); }      // o que recomeçar conserta

// O conversor falha. Com energia, a placa desarma logo. Sem energia, ele recomeça sozinho. E ela nunca diz que alguém apertou a parada: o motivo é o 25
static void c_conversor(const char *elf)
{
    Mundo &con = *new Mundo{}, &esc = *new Mundo{}; if (!contrai_e_escuta(elf, con, esc, 1)) return;
    const int N = (int)opc("n", 240);                           // com poucas horas, a pior escapa: assinar uma mensagem atrasa o passo que acusaria a falha
    struct { const char *nome; int n; double limite; std::function<void(Mundo &, int)> f; } D[] = {
        { "conversor parado", N, 4, [](Mundo &w, int) { w.adc_para = true; } },
        { "uma leitura perdida pelo DMA", N, 4, [](Mundo &w, int) { perde_leitura(w); } },
        { "erro do DMA", N, 4, [](Mundo &w, int) { erra_dma(w); } },
        { "memória deslocada de 1 a 6 posições, VIN de 9,5 a 13,5 V", 2 * N, 3, [](Mundo &w, int k) {      // metade no pior caso: com 9,5 V e três posições a referência parece certa, e só o alinhamento acusa
            static const double V[] = { 9.5, 10.5, 12, 13.5 }; const bool pior = k & 1; w.vin = pior ? 9.5 : V[k / 12 % 4]; w.anda(1); desloca(w, pior ? 3 : 1 + k / 2 % 6); } },
        { "alimentação do chip em 2,9 ou 3,9 V", 24, 3, [](Mundo &w, int k) { w.vdda = k & 1 ? 2.9 : 3.9; } } };
    for (auto &d : D) {
        Faixa ms[2]; Erros q;
        for (int m = 0; m < 2; m++) cada(m ? esc : con, d.n, [&](Mundo &w, int k) {
            Erros e; w.anda(20 + k * 700.0 / d.n + k * .0137); d.f(w, k); T z = w.t; while (w.nivel[ARMAR] == ALTO && w.t < z + 200 * MS) w.roda(w.t + 10 * US);
            double x = (double)(w.t - z) / MS; quer(e, w.nivel[ARMAR] != ALTO, "não desarmou"); w.anda(400); quer(e, est(w) == 7 && w.cel.estado[1] == 25, "o celular viu " + viu(w)); quer(e, !diz_parada(w), "disse que a parada está apertada");
            quer(e, !w.aceso(LIGA1) && !w.aceso(LIGA2) && !w.aceso(LIGA3) && pinos_analogicos(w, 0) && pol_so(w, 0), "LIGA aceso ou leitor aberto"); std::lock_guard<std::mutex> l(trinco); ms[m].poe(x); soma(q, e, w);
        });
        printf("  %s: desarmou em até %.2f ms contraindo e %.2f ms escutando (n=%d de cada)\n", d.nome, ms[0].max, ms[1].max, d.n); CONFERE(ms[0].max < d.limite && ms[1].max < d.limite, "demorou"); mostra(q);
    }
    Erros q;                                                    // um ruído numa volta só não é defeito
    for (int m = 0; m < 2; m++) cada(m ? esc : con, 12, [&](Mundo &w, int k) {
        Erros e; w.anda(20 + k * 17.3); const int p0 = perdidos(w); const double v = w.vdda;
        for (int i = 0; i < 60; i++) { while (w.a_no != 17) w.roda(w.t + US); w.vdda = i & 1 ? 2.6 : 4.2; while (w.a_no == 17) w.roda(w.t + US); w.vdda = v; w.anda(3 + i * .07); }
        w.anda(400); quer(e, est(w) == 5 && w.nivel[ARMAR] == ALTO, "a placa parou: " + viu(w)); quer(e, perdidos(w) == p0, "pulou pulsos"); std::lock_guard<std::mutex> l(trinco); soma(q, e, w);
    });
    printf("  ruído numa leitura só da referência, 60 vezes seguidas, contraindo e escutando: a placa segue\n"); mostra(q); q.clear();
    // desarmada: recomeça sem ninguém notar, e a placa arma
    Mundo &par = *new Mundo(con); int r = pede(par, 9); CONFERE(r == 0, "parar deu %d", r); par.anda(400);
    cada(par, 24, [&](Mundo &w, int k) {
        Erros e; w.anda(k * 10.37); tropeco(w, k); int i = 0; for (; i < 1500 && est(w) == 1 && w.cel.estado[1] == 1 && !diz_parada(w); i++) w.anda(1);
        quer(e, i == 1500, "desarmada, o celular viu " + viu(w)); std::string s = programa_toque(w, 35, 1, 300, 20, 70); quer(e, s.empty(), "depois do tropeço, " + s); std::lock_guard<std::mutex> l(trinco); soma(q, e, w);
    });
    printf("  desarmada, conversor que tropeça uma vez: recomeçou, sem aviso nenhum, e armou\n"); mostra(q);
    // no passo 4 do teste de partida, um tropeço não pode valer como parada apertada e solta
    Mundo &p4 = *new Mundo(par); r = pede(p4, 4, { 0xA5 }); CONFERE(r == 1, "testar deu %d", r); bool ok = espera(p4, [&] { return p4.cel.estado[3] == 4; }, 5000); CONFERE(ok, "não chegou ao passo 4"); p4.anda(500); q.clear();
    cada(p4, 24, [&](Mundo &w, int k) {
        Erros e; w.anda(k * 10.37); tropeco(w, k); int passo = 0; for (int i = 0; i < 1500; i++) { w.anda(1); passo = std::max(passo, (int)w.cel.estado[3]); }
        quer(e, passo == 4 && est(w) == 7 && w.cel.estado[1] == 25, frase("chegou ao passo %d; ", passo) + viu(w)); std::lock_guard<std::mutex> l(trinco); soma(q, e, w);
    });
    printf("  no passo 4 do teste de partida: parou com o motivo 25, e nenhum tropeço valeu como parada apertada\n"); mostra(q);
    // conversor morto: avisa com a verdade, volta a avisar enquanto dura, e tudo volta a valer quando ele volta, sem tirar os 12 V
    for (int k = 0; k < 3; k++) {                               // 0: morre desarmada; 1: já liga morto; 2: tropeça contraindo
        Mundo &w = *new Mundo(k == 2 ? con : par); if (k == 0) w.adc_para = true; if (k == 1) { w = Mundo{}; carrega(w, elf); energia(w, true); w.adc_para = true; if (!pareia(w)) return; } if (k == 2) perde_leitura(w);
        const bool nunca = k == 1;                              // sem nenhuma leitura desde que ligou, as tensões vão em zero, e a parada parece apertada
        ok = espera(w, [&] { return est(w) == 7; }, 400); CONFERE(ok && w.cel.estado[1] == 25 && diz_parada(w) == nunca, "caso %d: %s, parada %d", k, viu(w).c_str(), diz_parada(w));
        if (k < 2) {
            r = pede(w, 4, { 0xA5 }); CONFERE(r == 4, "testar com o conversor morto deu %d", r); r = pede(w, 10); CONFERE(r == 0, "reconhecer deu %d", r); w.anda(300); CONFERE(est(w) == 7 && w.cel.estado[1] == 25 && diz_parada(w) == nunca, "ainda morto: %s", viu(w).c_str());
            w.adc_para = false; w.anda(100);
        }
        r = pede(w, 10); CONFERE(r == 0, "reconhecer deu %d", r); w.anda(300); CONFERE(est(w) == 1, "%s", viu(w).c_str()); if (!testa(w)) return; std::string s = programa_toque(w, 35, 1, 300, 20, 70); CONFERE(s.empty(), "%s", s.c_str()); ruins += (int)w.queixas.size();
    }
    printf("  conversor morto: motivo 25, desarmada ou ao ligar; quando volta, basta reconhecer e refazer o teste\n");
}

static void prende(Mundo &w, double ms)                        // só o laço para, com as interrupções vivas, e volta de onde estava
{
    uint32_t preso = 0; for (uint32_t a = 0xC0; a < 0xE000 && !preso; a += 2) if (w.flash[a] == 0xFE && w.flash[a + 1] == 0xE7) preso = 0x08000000 + a;
    while (w.dorme || w.ipsr || w.primask) w.roda(w.t + 1);
    uint32_t r[15], pc = w.pc; bool n = w.n, z = w.z, c = w.c, v = w.v; memcpy(r, w.r, sizeof r); w.pc = preso; w.roda(w.t + (T)(ms * MS)); while (w.ipsr) w.roda(w.t + 1);
    memcpy(w.r, r, sizeof r); w.pc = pc; w.n = n; w.z = z; w.c = c; w.v = v;
}
static void c_preso(const char *elf)                           // o laço atrasa durante a escuta. Acima de 12 ms há leitura perdida: o nível some, volta, e nada contrai sem esforço
{
    Mundo &con = *new Mundo{}, &esc = *new Mundo{}; if (!contrai_e_escuta(elf, con, esc, 1)) return; int N = (int)opc("n", 24);
    for (double ms : { 5., 10., 12.5, 12.83, 15., 18. }) {      // 12,83 ms e o passo de 0,5 dão uma volta inteira da memória: numa olhada só, o conversor parece parado
        Faixa some; Erros q;
        cada(esc, N, [&](Mundo &w, int k) {
            Erros e; w.anda(k * 200.0 / N + k * .37); T on = ultimo_on(w); prende(w, ms); int sem = 0; for (int i = 0; i < 800; i++) { w.anda(1); sem += lv16(w, 11) == 65535; }
            quer(e, ms < 12 ? !sem : sem > 150, frase("o nível sumiu por %d ms", sem / 100 * 100)); quer(e, lv16(w, 11) != 65535, "o nível não voltou"); quer(e, est(w) == 5 && lv(w, 0) == 3 && ultimo_on(w) == on, frase("contraiu ou parou sem esforço: fase %d, ", lv(w, 0)) + viu(w));
            w.musc_uv[0] = 20; quer(e, espera(w, [&] { return ultimo_on(w) != on; }, 2000), "o esforço depois não foi percebido"); std::lock_guard<std::mutex> l(trinco); some.poe(sem); soma(q, e, w);
        });
        printf("  laço preso por %5.2f ms: nível fora por %.0f a %.0f ms; nenhuma contração sem esforço, e o esforço depois valeu (n=%d)\n", ms, some.min, some.max, N); mostra(q);
    }
}

// a carga mais pesada, 3 canais a 100 Hz com fase de 500 us, com a outra ligação quieta (outro=0) ou cheia: a contração sai inteira, por toque e pelo esforço
static void c_carga(const char *elf)
{
    Mundo &b = *new Mundo{}; if (!nasce(b, elf)) return; std::string s = programa_toque(b, 100, 3, 500, 20, 40); CONFERE(s.empty(), "%s", s.c_str()); comeca(b, 7, 4); bool ok = espera(b, [&] { return descansou(b); }, 20000); CONFERE(ok, "não descansou"); if (ruins) return;
    const int outro = (int)opc("outro", 0); const bool abuso = outro == 5;                     // OLÁ válido sem parar, de quem tem a chave: um pulso ou outro é deixado de lado, nunca acumulado
    for (int pelo_esforco = 0; pelo_esforco < 2; pelo_esforco++) {
        Faixa pulsos, passo; Erros q; int com = 0, total = 0, pior = 0; const int N = (int)opc("n", 50) / (pelo_esforco ? 1 : 2);
        cada(b, N, [&](Mundo &w, int k) {
            Erros e; w.anda(1 + k * 50. / N + k % 5 * 50); int p0 = perdidos(w); if (outro) w.comeca_a_encher(outro);      // com n=50, passa por todas as horas de abrir, contadas do ESTADO
            if (pelo_esforco) { std::string x = escuta(w, 7, 10); quer(e, x.empty(), x); w.anda(100); w.comeca_medida(); w.musc_uv[0] = 20; quer(e, espera(w, [&] { return w.med.pulsos > 0; }, 3000), "o esforço não soltou a contração"); w.musc_uv[0] = 1; }
            else { w.comeca_medida(); w.manda(w.cel.ordem(13, { 7 })); }
            w.anda(3600); w.medindo = false; w.anda(400); int d = perdidos(w) - p0; quer(e, est(w) == 5, "saiu da sessão: " + viu(w)); quer(e, !w.med.incompletos, "pulso sem a segunda fase"); quer(e, d <= (abuso ? 5 : 0), frase("a placa pulou %d pulsos", d));
            std::lock_guard<std::mutex> l(trinco); pulsos.poe((double)w.med.pulsos + d); passo.junta(w.med.passo); com += d > 0; total += d; pior = std::max(pior, d); soma(q, e, w);
        });
        printf("  %d contrações %s: %.0f a %.0f pulsos nos três canais, pulados %d em %d contrações (até %d); um passo do laço: %s\n", N, pelo_esforco ? "pelo esforço" : "por toque", pulsos.min, pulsos.max, total, com, pior, passo.txt().c_str());
        CONFERE(pulsos.min >= 822 && pulsos.max <= 828, "pulsos demais ou de menos"); CONFERE(total <= N, "pulou pulsos demais"); CONFERE(passo.max < (abuso ? 4000 : 3000), "passo de %.0f us", passo.max); mostra(q);
    }
}

// parar com o leitor em uso, nas piores horas. A placa só olha a parada uma vez por passo do laço, e as contas de assinatura alongam o passo: conferir e responder a mensagem que chega, e assinar o ESTADO (a cada 250 ms)
// ou a LEITURA (a cada 200 ms). Estas duas nunca caem juntas (LONGE_MS): se voltarem a cair, os limites daqui acusam. O cenário acha a pior hora de começar, depois os 12 piores lugares, varre em volta deles, e mais 4 quaisquer.
// cheio=1: as duas ligações sem folga
static void c_paradas_leitor(const char *elf)
{
    const bool cheio = opc("cheio", 0) > 0; Mundo &con = *new Mundo{}, &esc = *new Mundo{}; if (!contrai_e_descansa(elf, con, esc, 100, 3, 500)) return;
    auto fala = [&](Mundo &w) { if (w.enche && w.fio_livre() < w.t + MS) w.manda(w.cel.ordem(0x20, std::vector<uint8_t>(56, 0x5A)), w.t); };
    auto vai = [&](Mundo &w, T ate) { while (w.t < ate) { fala(w); if (lv(w, 0) > 3) for (auto &y : w.musc_uv) y = lv(w, 0) == 5 ? 20 : 1; w.roda(std::min(ate, w.t + MS / 10)); } };      // aprendendo, a pessoa segue as fases
    auto comeca_em = [&](Mundo &m, const std::function<bool(Mundo &)> &f) {
        double hora = 0, pior = 0; auto procura = [&](int n, double passo, const std::function<void(Mundo &)> &g) { hora = pior = 0; cada(m, n, [&](Mundo &w, int k) { vai(w, w.t + (T)(k * passo * MS)); g(w); w.comeca_medida(); vai(w, w.t + 1010 * MS); std::lock_guard<std::mutex> l(trinco); if (w.med.passo.max > pior) { pior = w.med.passo.max; hora = k * passo; } }); vai(m, m.t + (T)(hora * MS)); };
        procura(50, 1, [&](Mundo &w) { f(w); }); bool ok = f(m); if (cheio) { procura(50, .11, [](Mundo &w) { w.comeca_a_encher(1); }); m.comeca_a_encher(1); } vai(m, m.t + 20 * MS); return ok;
    };
    Mundo &ens = *new Mundo(con); pede(ens, 9); ens.anda(400); std::string s = programa_toque(ens, 100, 3, 500, 20, 40); CONFERE(s.empty(), "%s", s.c_str()); ens.anda(1000); Mundo &dep = *new Mundo(esc); if (ruins) return;
    bool ok = comeca_em(ens, [](Mundo &w) { return pede(w, 15, { 7 }) == 1 && espera(w, [&] { return lv(w, 0) >= 4; }, 1500); }); CONFERE(ok, "não começou a aprender");
    ok = comeca_em(esc, [](Mundo &w) { return escuta(w, 7, 20).empty(); }); CONFERE(ok, "não escutou");
    ok = comeca_em(dep, [](Mundo &w) { bool ok = escuta(w, 7, 20).empty(); w.musc_uv[0] = 20; ok = ok && espera(w, [&] { return lv(w, 0) == 0; }, 3000) && lv(w, 1) == 1; w.musc_uv[0] = 1; w.anda(500); return ok; }); CONFERE(ok, "o esforço não soltou"); if (ruins) return;
    struct { const char *nome; Mundo &m; double ms, limite; } S[] = { { "contraindo depois do esforço", dep, 1200, cheio ? 2.6 : 2.3 }, { "escutando", esc, 1200, cheio ? 2.6 : 2.3 }, { "aprendendo com 3 canais, sem pulso nenhum", ens, 46000, cheio ? 4 : 2.3 } };
    const char *Q[] = { "parada física", "PARAR do celular", "PARAR pelo cabo, sem assinatura" };
    struct Passo { double dura, espera; T quando; };
    for (auto &x : S) {
        const T zero = x.m.t; std::vector<Passo> p; std::vector<std::unique_ptr<Mundo>> foto;
        { auto w = std::make_unique<Mundo>(x.m); w->calado = true; T vez = 0; while (w->t < zero + (T)(x.ms * MS)) { vai(*w, w->t + MS / 10); if (!w->passo_ret || w->passo_t0 < zero + 20 * MS) continue; if (vez != w->passo_t0) p.push_back({ 0, 0, vez = w->passo_t0 }); p.back().dura = (double)(w->t - vez) / MS; } }
        double maior = 0; for (size_t i = 0; i + 1 < p.size(); i++) { maior = std::max(maior, p[i].dura); double folga = ((double)p[i + 1].quando - (double)p[i].quando) / MS - p[i].dura; p[i].espera = p[i].dura + (folga < .6 ? p[i + 1].dura : 0); }
        std::sort(p.begin(), p.end(), [](const Passo &a, const Passo &b) { return a.dura > b.dura; }); std::sort(p.begin() + 6, p.end(), [](const Passo &a, const Passo &b) { return a.espera > b.espera; }); p.resize(12);
        for (int i = 0; i < 4; i++) p.push_back({ 10, 0, zero + (T)((30 + i * (x.ms - 60) / 4) * MS) }); std::sort(p.begin(), p.end(), [](const Passo &a, const Passo &b) { return a.quando < b.quando; });
        { auto w = std::make_unique<Mundo>(x.m); w->calado = true; for (auto &y : p) { vai(*w, y.quando - 16 * MS); foto.push_back(std::make_unique<Mundo>(*w)); } }
        for (int q = 0; q < 3; q++) {
            Faixa liga, armar; Erros err; const int VEZES = 24, N = (int)p.size() * VEZES;
            cada(x.m, N, [&](Mundo &w, int k) {
                const Passo &y = p[(size_t)(k / VEZES)]; w = *foto[(size_t)(k / VEZES)]; Celular copia = w.cel; Erros e;
                T z = y.quando + (T)(((k % VEZES) * (1.2 + y.dura) / VEZES - 1.2) * MS); if (q) z -= (T)(q == 1 ? copia.ordem(9) : Celular::solto(9)).size() * 4167; vai(w, z); z = w.t; const T antes = w.armar_caiu;
                if (q == 0) w.parada = w.ignora_ilha = true;
                if (q == 1) { w.cel.vivo = false; w.do_ar.clear(); w.roda(std::max(w.t, w.fio_livre())); w.manda(w.cel.ordem(9), w.t); w.anda(.01); z = w.fio_livre(); }
                if (q == 2) { w.enche = 0; w.roda(std::max(w.t, w.pc_livre)); w.diz_pc(Celular::solto(9), w.t); z = w.pc_livre; }
                if (q == 1) w.anda(40); else vai(w, w.t + 40 * MS);
                T on = ultimo_on(w), cai = w.armar_caiu; quer(e, cai != antes && w.nivel[ARMAR] == BAIXO, "não parou"); quer(e, pinos_analogicos(w, 0) && pol_so(w, 0), "o leitor ficou aberto");
                if (k % 8 == 0) { w.musc_uv[0] = 20; w.anda(700); quer(e, ultimo_on(w) == on && w.armar_caiu == cai && w.nivel[ARMAR] == BAIXO, "voltou"); }      // ARMAR só sobe de novo depois de 0,4 s
                std::lock_guard<std::mutex> l(trinco); armar.poe((double)cai / MS - (double)z / MS); liga.poe(w.ultimo_liga_apagou > z ? (double)(w.ultimo_liga_apagou - z) / MS : 0); soma(err, e, w);
            });
            printf("  %s, %s: último LIGA até %.2f ms, ARMAR em zero até %.2f ms (n=%d; passo do laço de até %.2f ms)\n", x.nome, Q[q], liga.max, armar.max, N, maior); CONFERE(liga.max < 2 && armar.max < x.limite, "demorou a parar"); mostra(err);
        }
    }
}
