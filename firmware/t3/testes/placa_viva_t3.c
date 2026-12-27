/* A placa simulada comandada por texto, com o leitor do músculo. Aceita todas as ordens de t2/testes/placa_viva.c e mais estas, com o canal de 1 a 3:
     forca CANAL N       a pessoa faz esta força agora, em décimos de uV; 0 é relaxada
     repouso CANAL N     sinal com o músculo parado, em décimos de uV
     obedece CANAL N     a pessoa segue sozinha o aprendizado, com esta força; 0: não segue
     rede CANAL N        60 Hz na pele, em uV
     leitor CANAL 0|1    o leitor deste canal responde ou não
     leitura             responde "leitura ..." com o que a placa sabe do músculo */
#include <stdio.h>
#include "simulador_t3.h"
#include "musculo.h"
static char *le_linha(char *l, int n, FILE *f);
#define fgets le_linha
#include "placa_viva.c"
#undef fgets

static void mostra_leitura(void)
{
    const le_painel_t *p = musculo_painel();
    printf("leitura fase=%d fim=%d numero=%u quais=%u vez=%u falta=%u gatilho=%u levou=%u pico=%u aberto=%d", p->fase, p->fim, p->numero, p->quais, p->vez, p->falta_ds, p->gatilho, p->levou_ds, p->pico, sim_leitor_aberto());
    for (int i = 0; i < 3; i++) { const le_canal_t *c = &p->c[i]; printf(" canal%d=%u,%u,%u,%u,%u,%u,%u", i + 1, c->nivel, c->rede, c->parada, c->qualidade, c->repouso, c->esforco, c->gatilho); }
    putchar('\n'); fflush(stdout);
}

static bool minha(const char *l)
{
    static const struct { const char *nome; double *onde, vezes; } O[] = { { "forca", G.forca_uv, .1 }, { "repouso", G.repouso_uv, .1 }, { "obedece", G.obedece_uv, .1 }, { "rede", G.rede_uv, 1 } };
    char o[32]; int c = 0, n = 0, k = sscanf(l, "%31s %d %d", o, &c, &n);
    if (k < 1) return false;
    if (!strcmp(o, "leitura")) { mostra_leitura(); return true; }
    if (k != 3 || c < 1 || c > 3 || n < 0) return false;
    for (size_t i = 0; i < sizeof O / sizeof *O; i++) if (!strcmp(o, O[i].nome)) { O[i].onde[c - 1] = n * O[i].vezes; return true; }
    if (!strcmp(o, "leitor")) { G.morto[c - 1] = n == 0; return true; }
    return false;
}
static char *le_linha(char *l, int n, FILE *f) { while (fgets(l, n, f)) if (!minha(l)) return l; return 0; }
