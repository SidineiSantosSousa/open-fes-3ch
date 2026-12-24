/* Placa simulada que outro programa comanda por texto: é assim que os testes do aplicativo e do programa do PC falam com o programa real da placa.
   O tempo só passa com "anda", por isso a mesma sequência dá sempre o mesmo resultado.

   Uma ordem por linha, canal de 1 a 3:
     conecta | solta              o celular entra ou sai do alcance; "conecta" só vale com o rádio pronto
     bytes HEX                    o que o celular escreveu
     pc HEX                       o que o PC escreveu no cabo
     anda MS                      responde "radio MS HEX" ou "pc MS HEX" para cada milissegundo em que a placa mandou bytes e termina com "estado ..."
     parada 0|1, parear 0|1       botões da caixa
     ohms CANAL N                 carga na saída; 0 é eletrodo solto
     religa                       tira e põe a energia; a memória fica
     atrasa MS                    o laço principal trava por este tempo
     defeito NOME VALOR [CANAL]   nomes na tabela abaixo
     chave                        responde "chave FES1:...", o texto do QR code desta placa de mentira
     programa                     responde "programa ..." com o que a placa guardou */
#include "simulador.h"
#include "estado.h"
#include "memoria.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint32_t ms, entregue[3];        /* entregue: maior corrente do último "anda", em décimos de mA */
static uint8_t saiu[4096], saiu_pc[4096]; static size_t ns, np;

static void recebe(char c) { if (ns < sizeof saiu) saiu[ns++] = (uint8_t)c; else sim_infracao("placa mandou bytes demais em 1 ms"); }
static void recebe_pc(char c) { if (np < sizeof saiu_pc) saiu_pc[np++] = (uint8_t)c; else sim_infracao("placa mandou bytes demais pelo cabo em 1 ms"); }
static void erro(const char *q) { printf("erro %s\n", q); fflush(stdout); }

static void mostra_estado(void)
{
    const painel_t *p = estado_painel();
    printf("estado ms=%u fase=%d motivo=%d canal=%u passo=%u ilhas=%d conectado=%d armadas=%u infracoes=%u sem_bate=%u", ms, p->estado, p->motivo, p->canal, p->passo_teste,
        M.ilhas, sim_celular_conectado(), M.armadas, M.infracoes, M.armar_sem_bate);
    printf(" pulsos=%u,%u,%u entregue=%u,%u,%u", M.pulsos[0], M.pulsos[1], M.pulsos[2], entregue[0], entregue[1], entregue[2]);
    canal_estado_t c[3]; for (uint8_t i = 0; i < 3; i++) c[i] = saida_canal(i);
    printf(" alvo=%u,%u,%u agora=%u,%u,%u", c[0].alvo_ua, c[1].alvo_ua, c[2].alvo_ua, c[0].agora_ua, c[1].agora_ua, c[2].agora_ua);
    printf(" avisos=%d,%d,%d", c[0].saturado | c[0].sem_contato << 1 | c[0].puxa << 2, c[1].saturado | c[1].sem_contato << 1 | c[1].puxa << 2, c[2].saturado | c[2].sem_contato << 1 | c[2].puxa << 2);
    printf(" primeira=%s\n", M.primeira);
    fflush(stdout);
}

static void anda(uint32_t n)
{
    memset(entregue, 0, sizeof entregue);
    for (uint32_t k = 0; k < n; k++) {
        memset(M.ma_x10, 0, sizeof M.ma_x10);
        sim_anda(1); ms++;
        for (int c = 0; c < 3; c++) if (M.ma_x10[c] > entregue[c]) entregue[c] = M.ma_x10[c];
        if (ns) { printf("radio %u ", ms); for (size_t i = 0; i < ns; i++) printf("%02x", saiu[i]); putchar('\n'); }
        if (np) { printf("pc %u ", ms); for (size_t i = 0; i < np; i++) printf("%02x", saiu_pc[i]); putchar('\n'); }
        ns = np = 0;
    }
    mostra_estado();
}

static void mostra_chave(void)
{
    static const char B64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    const uint8_t *k = M.pagina[PAG_CHAVE] + 4;
    printf("chave FES1:");
    for (int i = 0; i < 24; i += 3) { uint32_t v = (uint32_t)k[i] << 16 | (uint32_t)k[i + 1] << 8 | k[i + 2]; for (int b = 18; b >= 0; b -= 6) putchar(B64[v >> b & 63]); }
    putchar('\n'); fflush(stdout);
}

static void mostra_programa(void)
{
    const programa_t *p = estado_programa();
    printf("programa vale=%d freq=%u intervalo=%u toque=%d ciclo=%u sessao=%u", estado_painel()->programa_ok, p->freq_hz, p->intervalo_us, p->por_toque, p->ciclo_ds, p->sessao_s);
    for (int i = 0; i < 3; i++) { const canal_prog_t *c = &p->canal[i]; printf(" canal%d=%d,%u,%u,%u,%u,%u,%u", i + 1, c->ativo, c->area_cm2, c->fase_us, c->inicio_ds, c->subida_ds, c->firme_ds, c->descida_ds); }
    putchar('\n'); fflush(stdout);
}

static bool defeito(const char *n, int v, int canal)
{
    static const struct { const char *nome; bool *onde; bool por_canal; } LIGA[] = {
        { "q1_curto", &M.q1_curto, false }, { "q2_curto", &M.q2_curto, false }, { "q3_curto", &M.q3_curto, false }, { "parada_soldada", &M.parada_soldada, false },
        { "radio_mudo", &M.radio_mudo, false }, { "saude_morta", M.saude_morta, true }, { "sem_repeticao", M.sem_repeticao, true }, { "sem_fase", M.sem_fase, true },
        { "eco_morto", M.eco_morto, true }, { "eco_preso", M.eco_preso, true }, { "satura_morto", M.satura_morto, true }, { "satura_preso", M.satura_preso, true } };
    if (canal < 1 || canal > 3) return false;
    for (size_t i = 0; i < sizeof LIGA / sizeof *LIGA; i++) if (!strcmp(n, LIGA[i].nome)) { LIGA[i].onde[LIGA[i].por_canal ? canal - 1 : 0] = v != 0; return true; }
    if (!strcmp(n, "apaga_saude")) M.apaga_saude = v ? canal : 0;
    else if (!strcmp(n, "par_mv")) M.par_mv = v;
    else if (!strcmp(n, "queda_mv")) M.queda_mv = v;
    else if (!strcmp(n, "vin_mv")) M.vin_mv = v;
    else return false;
    return true;
}

static int hexa(char c) { return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1; }
static bool bytes(const char *h, void (*escreve)(const char *, size_t))
{
    for (; h[0]; h += 2) {
        int a = hexa(h[0]), b = a < 0 ? -1 : hexa(h[1]);
        if (b < 0) return false;
        char c = (char)(a << 4 | b);
        escreve(&c, 1);
    }
    return true;
}

int main(void)
{
    static char l[8192], a[8192];
    sim_celular_recebe = recebe; sim_pc_recebe = recebe_pc;
    sim_zera();
    while (fgets(l, sizeof l, stdin)) {
        char o[32] = ""; int v = 0, w = 1; bool ok = true;
        a[0] = 0;
        int n = sscanf(l, "%31s %8191s %d %d", o, a, &v, &w);
        int x = atoi(a);
        if (n < 1) continue;
        if (!strcmp(o, "anda") && x > 0) anda((uint32_t)x);
        else if (!strcmp(o, "bytes") && n == 2) ok = bytes(a, sim_celular_escreve);
        else if (!strcmp(o, "pc") && n == 2) ok = bytes(a, sim_pc_escreve);
        else if (!strcmp(o, "conecta")) sim_celular_conecta();
        else if (!strcmp(o, "solta")) sim_celular_solta();
        else if (!strcmp(o, "parada") && n == 2) M.parada_apertada = x != 0;
        else if (!strcmp(o, "parear") && n == 2) M.botao_parear = x != 0;
        else if (!strcmp(o, "ohms") && n == 3 && x >= 1 && x <= 3 && v >= 0) M.ohms[x - 1] = (uint32_t)v;
        else if (!strcmp(o, "religa")) sim_reinicia();
        else if (!strcmp(o, "atrasa") && x > 0) { sim_atrasa((uint32_t)x); ms += (uint32_t)x; }
        else if (!strcmp(o, "defeito") && n >= 3) ok = defeito(a, v, w);
        else if (!strcmp(o, "chave")) mostra_chave();
        else if (!strcmp(o, "programa")) mostra_programa();
        else ok = false;
        if (!ok) erro(o);
    }
    return 0;
}
