/* O musculo.c de verdade, com leituras inventadas no lugar da placa. Quem compila e chama é pessoas.py. Só o canal 1 é usado. */
#include "musculo.h"
#ifdef SEM_DURACAO                          /* aceita também a força que não durou, para comparar as duas regras */
#undef DURA_X10
#define DURA_X10 0u
#endif
#include "musculo.c"
#include <math.h>

static const uint16_t *prontas;             /* as leituras de uma pessoa, feitas em Python; nulo: valem as do tranco, feitas aqui */
static uint32_t ms, chegaram, lidas;        /* desde que o leitor abriu */

/* ---- um tranco no fio, sem força nenhuma: repouso de 1 uV, rede de 60 uV e o opto típico, com 0,37 V de luz parada ---- */
static uint32_t sorte;
static double empurra, uv;                  /* a força do tranco agora, e quanto dela já chegou ao sinal */

static double acaso(void)                   /* quase normal, com desvio 1 */
{
    double s = 0;
    for (int i = 0; i < 6; i++) { sorte ^= sorte << 13; sorte ^= sorte >> 17; sorte ^= sorte << 5; s += sorte / 4294967296. - .5; }
    return s * 1.41421356;
}
static uint16_t inventa(void)
{
    uv += (empurra - uv) / 60;              /* sobe e desce em uns 50 ms */
    double x = sqrt(uv * uv + 1) * acaso() + 60 * 1.41421356 * sin(6.283185307 * 60 * (lidas / 1200.));
    x = LEITURA_CHEIA - .37 / 3.3 * LEITURA_CHEIA * (1 + x / (OPTO_UV / 10.)) + 4.2 * acaso();      /* 1,5 passo de ruído em cada uma das 8 conversões */
    for (int i = 0; i < 4; i++) (void)acaso();      /* o ruído dos outros dois canais: sem estes sorteios, os seguintes mudam */
    return (uint16_t)(x + .5);
}

/* ---- o que o musculo.c pede à placa ---- */
bool leitor_abre(uint8_t quais) { (void)quais; ms = chegaram = lidas = 0; return true; }
void leitor_fecha(void) { }
bool leitor_perdeu(void) { return false; }
bool leitor_le(uint16_t v[CANAIS]) { if (lidas >= chegaram) return false; v[0] = prontas ? prontas[lidas] : inventa(); lidas++; return true; }

/* ---- o que pessoas.py pede ---- */
static bool anda(uint32_t n)                /* mais 1 ms; falso: o programa parou de ler, ou as n leituras acabaram */
{
    chegaram = ++ms * 12u / 10u + 1u;
    if (chegaram > n) chegaram = n;
    (void)musculo_1ms(false);
    return musculo_ocupado() && lidas < n;
}

/* Um aprendizado. Devolve o ponto de disparo, ou zero se a placa não aceitou. Em "pedidos", que chega com zeros, os ms em que ela pediu cada esforço. */
int aprende(const uint16_t *leituras, uint32_t n, int pedidos[ESFORCOS])
{
    const le_painel_t *p = musculo_painel(); uint8_t vez = 0;
    prontas = leituras; musculo_inicia(); musculo_ensina(1);
    while (anda(n)) if (p->vez > vez) { vez = p->vez; pedidos[vez - 1] = (int)ms; }
    return p->c[0].gatilho;
}

/* Uma janela de 10 s. Devolve os ms em que ela disparou, ou zero. */
int escuta(const uint16_t *leituras, uint32_t n, int ponto)
{
    prontas = leituras; musculo_inicia();
    for (uint32_t i = 0; i < QUIETO_MS; i++) (void)musculo_1ms(false);       /* sem pulsos há bastante tempo */
    musculo_escuta(1, 0, (uint16_t)ponto, 10);
    while (anda(n)) { }
    return musculo_painel()->fim == FIM_CONTRAIU ? (int)ms : 0;
}

/* Um aprendizado com um tranco na segunda e na terceira vez, "espera" ms depois do pedido e por "dura" ms. Devolve 1 se a placa aceitou. */
int tranco(int forca, int espera, int dura, uint32_t semente)
{
    const le_painel_t *p = musculo_painel(); le_fase_t fase = LE_PREPARA; int t = 0;
    prontas = NULL; sorte = semente; uv = 0; musculo_inicia();
    for (int i = 0; i < 230; i++) (void)musculo_1ms(false);                  /* a placa acabou de armar */
    musculo_ensina(1);
    for (; musculo_ocupado(); t++) {
        if (p->fase != fase) { fase = p->fase; t = 0; }
        empurra = fase == LE_ESFORCO && p->vez > 1 && t >= espera && t < espera + dura ? forca : 0;
        chegaram = (++ms * 12u - 6u) / 10u;                                   /* o leitor abriu no meio de um milissegundo */
        (void)musculo_1ms(false);
    }
    return p->c[0].qualidade == Q_BOM;
}
