#include "musculo.h"
#include <string.h>

/* A conta, a cada 50 ms e em cada canal:
   1. y = 2 x (leitura de uma volta da rede atrás) - (agora) - (duas voltas atrás). O que se repete a cada volta de 60 Hz, o que é constante
      e o que muda em linha reta somem. Uma diferença de 0,1 Hz na rede também.
   2. Potência de y em 60 leituras.
   3. Nível: média das últimas 6 potências sem as 2 maiores, e raiz. Batida do coração e tranco no fio enchem uma ou duas e ficam de fora. */
#define VOLTA   20u
#define BLOCO   60u
#define BLOCOS  6u
#define FORA    2u
#define TOPO    5u          /* a força de um esforço é o quinto maior nível. Cada nível olha 0,3 s: um tranco forte de 0,06 a 0,15 s já enche cinco ... */
#define DURA    11u         /* ... mas não onze, e com o 11º perto do repouso o canal não é aceito. A força não sai dele: 5 pessoas inventadas a mais em cada 100 seriam recusadas [S] */

static const int16_t SENO[VOLTA] = { 0, 316, 602, 828, 974, 1024, 974, 828, 602, 316, 0, -316, -602, -828, -974, -1024, -974, -828, -602, -316 };

typedef struct {
    uint16_t antes[2 * VOLTA];
    uint64_t soma2;
    uint32_t soma, pot[BLOCOS];
    int32_t  sen, cos, rede_s, rede_c;
    uint8_t  cortes;                      /* um bit por bloco: bateu no fim da escala */
    bool     corta, mudo;
    /* aprendizado */
    uint16_t topo[DURA], esforco[ESFORCOS], dura[ESFORCOS], repouso, trecho;      /* trecho: maior nível desde que soltou */
    uint16_t n_rede, n_corte, n_mudo;     /* blocos ruins */
    uint8_t  solto;                       /* níveis seguidos com o músculo solto */
} canal_t;

static struct {
    le_painel_t p;
    canal_t c[CANAIS];
    uint8_t  ponta, volta, n, cheias, blocos, calmo, cortados;
    uint8_t  contrai, canal, solta;
    uint16_t alto;
    bool     ensino, aberto;
    uint16_t quieto, total;
    uint32_t ms, janela_ms;
} m;

bool musculo_ocupado(void) { return m.p.fase != LE_PARADO; }
const le_painel_t *musculo_painel(void) { return &m.p; }

static uint32_t raiz(uint64_t x)
{
    uint64_t r = 0, b = 1ull << 40;                                  /* x abaixo de 2^42 */
    while (b > x) b >>= 2;
    for (; b; b >>= 2) if (x >= r + b) { x -= r + b; r = (r >> 1) + b; } else r >>= 1;
    return (uint32_t)r;
}

static void recomeca(void)                                          /* esquece as leituras: a próxima é a primeira */
{
    m.ponta = m.volta = m.n = m.cheias = m.blocos = m.calmo = 0;
    for (uint8_t i = 0; i < CANAIS; i++) {
        canal_t *k = &m.c[i];
        k->soma2 = 0; k->soma = 0; k->sen = k->cos = k->rede_s = k->rede_c = 0; k->cortes = 0; k->corta = k->mudo = false;
        m.p.c[i].nivel = SEM_NIVEL; m.p.c[i].rede = 0; m.p.c[i].parada = 0;
    }
}

static uint32_t duracao(void)
{
    switch (m.p.fase) {
    case LE_RELAXA:   return RELAXA_MAX_MS;
    case LE_ESCUTA:   return m.janela_ms;
    case LE_DESCANSO: return m.p.vez ? DESCANSO_MS : DESCANSO1_MS;
    case LE_ESFORCO:  return ESFORCO_MS;
    default:          return 0;
    }
}
static void falta(void) { uint32_t d = duracao(); m.p.falta_ds = (uint8_t)(d > m.ms ? (d - m.ms + 99u) / 100u : 0); }
static void vai(le_fase_t f) { m.p.fase = f; m.ms = 0; falta(); }

void musculo_para(le_fim_t porque)
{
    if (!musculo_ocupado()) return;
    leitor_fecha();
    m.aberto = false; m.solta = 0;
    m.p.fim = porque; m.p.numero++; m.p.quais = m.p.vez = 0;
    vai(LE_PARADO);
}
void musculo_inicia(void) { musculo_para(FIM_CANCELADO); memset(&m, 0, sizeof m); }

static void abre(uint8_t quais)
{
    m.p.quais = quais; m.p.vez = m.p.levou_ds = 0; m.p.pico = m.alto = 0; m.solta = 0; m.cortados = 0;
    m.aberto = leitor_abre(quais);
    recomeca();
    vai(LE_PREPARA);
}

void musculo_escuta(uint8_t contrai, uint8_t canal, uint16_t gatilho, uint8_t janela_s)
{
    m.ensino = false; m.contrai = contrai; m.canal = canal; m.janela_ms = janela_s * 1000u;
    m.p.gatilho = gatilho;
    abre((uint8_t)(1u << canal));
}

void musculo_ensina(uint8_t quais)
{
    m.ensino = true; m.total = 0; m.p.gatilho = 0;
    for (uint8_t i = 0; i < CANAIS; i++) {
        canal_t *k = &m.c[i];
        memset(k->topo, 0, sizeof k->topo); memset(k->esforco, 0, sizeof k->esforco);
        k->repouso = k->trecho = k->n_rede = k->n_corte = k->n_mudo = 0;
        m.p.c[i].qualidade = Q_NADA; m.p.c[i].repouso = m.p.c[i].esforco = m.p.c[i].gatilho = 0;
    }
    abre(quais);
}

/* ---- aprendizado ---- */
static void anota(uint8_t i)                                        /* a cada nível novo */
{
    canal_t *k = &m.c[i];
    uint16_t x = m.p.c[i].nivel;
    if (k->mudo) k->n_mudo++; else if (m.p.c[i].rede > REDE_MAX_UV) k->n_rede++; else if (k->corta) k->n_corte++;      /* fio solto também corta a escala: a rede vem antes */
    if (m.p.fase == LE_DESCANSO && m.p.vez) {
        /* depois de um esforço: o repouso é o fim do descanso, com o músculo já solto. Se ele não soltar, o fim do prazo vale do jeito que estiver */
        bool fim = m.ms >= DESCANSO_MAX_MS - CALMO_MS;
        if (x == SEM_NIVEL || (!fim && x * 10u > k->repouso * SOLTO_X10)) { k->solto = 0; k->trecho = 0; return; }
        if (k->solto < 255) k->solto++;
        if (x > k->trecho) k->trecho = x;
        return;
    }
    if (x == SEM_NIVEL) return;
    if (m.p.fase == LE_DESCANSO) {
        if (m.ms >= DEMORA1_MS && x > k->repouso) k->repouso = x;
    } else if (m.ms >= 300u) {
        for (uint8_t j = 0; j < DURA; j++) if (x > k->topo[j]) { uint16_t t = k->topo[j]; k->topo[j] = x; x = t; }       /* em ordem, o maior primeiro */
    }
}

static bool perdido(const canal_t *k) { return (uint32_t)k->n_mudo + k->n_rede + k->n_corte >= PERDIDO; }

static bool soltou(void)                                            /* todos os canais que ainda valem, há tempo bastante */
{
    for (uint8_t i = 0; i < CANAIS; i++) if (m.p.quais >> i & 1u && !perdido(&m.c[i]) && m.c[i].solto * 50u < CALMO_MS) return false;
    return true;
}

static bool nenhum_vale(void)                                       /* fio solto em todos: não adianta a pessoa continuar */
{
    for (uint8_t i = 0; i < CANAIS; i++) if (m.p.quais >> i & 1u && !perdido(&m.c[i])) return false;
    return true;
}

static uint16_t segundo(const uint16_t v[ESFORCOS])                 /* o segundo mais fraco: um esforço que falhou não estraga tudo */
{
    uint16_t a = 0xFFFF, b = 0xFFFF;
    for (uint8_t j = 0; j < ESFORCOS; j++) if (v[j] < a) { b = a; a = v[j]; } else if (v[j] < b) b = v[j];
    return b;
}

static void conclui(void)
{
    bool algum = false;
    uint16_t limite = m.total / 10u;                                /* até um décimo de blocos ruins passa */
    for (uint8_t i = 0; i < CANAIS; i++) {
        if (!(m.p.quais >> i & 1u)) continue;
        canal_t *k = &m.c[i];
        le_canal_t *r = &m.p.c[i];
        uint16_t b = segundo(k->esforco);
        r->repouso = k->repouso; r->esforco = b;
        r->gatilho = (uint16_t)raiz((uint64_t)k->repouso * b);      /* no meio do caminho, em proporção: tantas vezes acima do repouso quantas abaixo do esforço */
        if (k->n_mudo + k->n_rede + k->n_corte > limite || !k->repouso)
            r->qualidade = k->n_mudo >= k->n_rede && k->n_mudo >= k->n_corte ? Q_MUDO : k->n_rede >= k->n_corte ? Q_REDE : Q_ESCALA;
        else if (b * 10u >= SEPARA_X10 * k->repouso && segundo(k->dura) * 10u >= DURA_X10 * k->repouso && r->gatilho >= GATILHO_MIN) r->qualidade = Q_BOM;
        else r->qualidade = Q_FRACO;
        if (r->qualidade != Q_BOM) r->gatilho = 0; else algum = true;
    }
    musculo_para(algum ? FIM_APRENDEU : FIM_NAO_APRENDEU);
}

/* ---- janela de escuta ---- */
static void julga(void)
{
    const canal_t *k = &m.c[m.canal];
    uint16_t x = m.p.c[m.canal].nivel;
    if (k->mudo) { musculo_para(FIM_MUDO); return; }
    if (m.p.c[m.canal].rede > REDE_MAX_UV) { musculo_para(FIM_REDE); return; }
    if (k->cortes & 1u && ++m.cortados >= 10) { musculo_para(FIM_ESCALA); return; }  /* meio segundo cortado, somando tudo */
    if (x == SEM_NIVEL) { m.calmo = 0; return; }                    /* com um pedaço cortado no meio não dá para julgar, nem para soltar */
    if (m.p.fase == LE_RELAXA) {
        if (x * 5u < m.p.gatilho * 4u) { m.calmo++; if (x > m.alto) m.alto = x; } else m.calmo = 0, m.alto = 0;
        if (m.calmo >= RELAXA_NIVEIS) { m.calmo = 0; vai(LE_ESCUTA); }
        return;
    }
    if (x > m.p.pico) m.p.pico = x;
    /* passou do ponto duas vezes seguidas, e bem acima do repouso de agora, que pode não ser o do dia em que aprendeu */
    m.calmo = x >= m.p.gatilho && x * 5u >= m.alto * 7u ? (uint8_t)(m.calmo + 1u) : 0;
    if (m.calmo < 2u) return;
    m.p.levou_ds = (uint8_t)(m.ms / 100u);
    musculo_para(FIM_CONTRAIU);
    m.solta = m.contrai;
}

static void bloco(void)                                             /* 60 leituras prontas em cada canal */
{
    if (m.blocos < 255) m.blocos++;
    m.total++;
    for (uint8_t i = 0; i < CANAIS; i++) {
        if (!(m.p.quais >> i & 1u)) continue;
        canal_t *k = &m.c[i];
        le_canal_t *r = &m.p.c[i];
        uint32_t media = k->soma / BLOCO, luz = LEITURA_CHEIA - (media > LEITURA_CHEIA ? LEITURA_CHEIA : media);
        r->parada = (uint8_t)(media * 165u / LEITURA_CHEIA);
        k->mudo = luz < OPTO_MIN || !k->soma2;                       /* sem luz, ou leitura que não muda nem um passo: ruído sempre há */
        if (luz < OPTO_MIN) luz = OPTO_MIN;
        /* potência: ruído branco de potência 1 sai do pente com 6; guardada em 1/16 */
        for (uint8_t j = BLOCOS - 1u; j; j--) k->pot[j] = k->pot[j - 1];
        k->pot[0] = (uint32_t)(k->soma2 * 2u / 45u);
        k->cortes = (uint8_t)(k->cortes << 1 | k->corta);
        /* a rede, com média de uns 0,2 s */
        k->rede_s += (k->sen - k->rede_s) / 4; k->rede_c += (k->cos - k->rede_c) / 4;
        int64_t s = k->rede_s / 1024, c = k->rede_c / 1024;
        r->rede = (uint16_t)(raiz((uint64_t)(s * s + c * c)) * 35u / luz);       /* 1024 x 2 / 60 / 1024 / raiz de 2 x 14815 / 10 = 34,9 */
        /* o nível */
        if (m.blocos >= BLOCOS && !(k->cortes & ((1u << BLOCOS) - 1u)) && !k->mudo) {
            uint32_t o[BLOCOS]; uint64_t soma = 0;
            memcpy(o, k->pot, sizeof o);
            for (uint8_t v = 0; v < FORA; v++) { uint8_t q = 0; for (uint8_t j = 1; j < BLOCOS; j++) if (o[j] > o[q]) q = j; o[q] = 0; }
            for (uint8_t j = 0; j < BLOCOS; j++) soma += o[j];
            uint32_t x = raiz(soma * 16u / (BLOCOS - FORA)) * (OPTO_UV / 16u) / luz;     /* raiz de 16 x 16 x potência */
            r->nivel = (uint16_t)(x < SEM_NIVEL ? x : SEM_NIVEL - 1u);
        } else r->nivel = SEM_NIVEL;
        if (m.ensino) anota(i);
        k->soma2 = 0; k->soma = 0; k->sen = k->cos = 0; k->corta = false;
    }
    if (!m.ensino) julga(); else if (nenhum_vale()) conclui();
}

static void leitura(const uint16_t v[CANAIS])
{
    uint8_t velha = m.ponta, meio = (uint8_t)(velha < VOLTA ? velha + VOLTA : velha - VOLTA), quarto = (uint8_t)(m.volta < 15u ? m.volta + 5u : m.volta - 15u);
    bool cheia = m.cheias >= 2u * VOLTA;
    for (uint8_t i = 0; i < CANAIS; i++) {
        if (!(m.p.quais >> i & 1u)) continue;
        canal_t *k = &m.c[i];
        int32_t x = k->antes[meio], y = 2 * x - v[i] - k->antes[velha];
        if (v[i] > ESCALA_ALTA || v[i] < ESCALA_BAIXA) k->corta = true;
        k->antes[velha] = v[i];
        if (!cheia) continue;
        if (y > 32767) y = 32767; else if (y < -32767) y = -32767;
        k->soma2 += (uint32_t)(y * y);
        k->soma += (uint32_t)x;
        k->sen += (x - 16384) * SENO[m.volta]; k->cos += (x - 16384) * SENO[quarto];
    }
    m.ponta = (uint8_t)(velha + 1u < 2u * VOLTA ? velha + 1u : 0);
    if (!cheia) { m.cheias++; return; }
    m.volta = (uint8_t)(m.volta + 1u < VOLTA ? m.volta + 1u : 0);
    if (++m.n >= BLOCO) { m.n = 0; bloco(); }
}

uint8_t musculo_1ms(bool pulsando)
{
    if (pulsando) m.quieto = 0; else if (m.quieto < QUIETO_MS) m.quieto++;
    if (!musculo_ocupado()) return 0;
    if (!m.aberto) {                                                /* o último pulso ainda não tinha acabado */
        m.aberto = leitor_abre(m.p.quais);
        if (!m.aberto) { if (++m.ms >= 100u) musculo_para(FIM_CANCELADO); return 0; }
        m.ms = 0;
    }
    if (leitor_perdeu()) recomeca();
    uint16_t v[CANAIS];
    while (musculo_ocupado() && leitor_le(v)) if (m.p.fase != LE_PREPARA) leitura(v);
    uint8_t quais = m.solta;
    m.solta = 0;
    if (!musculo_ocupado()) return quais;
    m.ms++;
    switch (m.p.fase) {
    case LE_PREPARA:
        if (m.quieto >= QUIETO_MS && m.ms >= POL_ASSENTA_MS) { recomeca(); vai(m.ensino ? LE_DESCANSO : LE_RELAXA); }
        break;
    case LE_RELAXA: if (m.ms >= duracao()) musculo_para(FIM_NAO_RELAXOU); break;
    case LE_ESCUTA: if (m.ms >= duracao()) musculo_para(FIM_TEMPO); break;
    case LE_DESCANSO:
        if (m.ms < duracao() || (m.p.vez && m.ms < DESCANSO_MAX_MS && !soltou())) break;
        for (uint8_t i = 0; i < CANAIS; i++) { canal_t *k = &m.c[i]; if (k->trecho > k->repouso) k->repouso = k->trecho; memset(k->topo, 0, sizeof k->topo); }
        m.p.vez++;
        vai(LE_ESFORCO);
        break;
    case LE_ESFORCO:
        if (m.ms < duracao()) break;
        for (uint8_t i = 0; i < CANAIS; i++) { canal_t *k = &m.c[i]; k->esforco[m.p.vez - 1u] = k->topo[TOPO - 1u]; k->dura[m.p.vez - 1u] = k->topo[DURA - 1u]; }
        if (m.p.vez >= ESFORCOS) { conclui(); break; }
        for (uint8_t i = 0; i < CANAIS; i++) m.c[i].solto = 0, m.c[i].trecho = 0;
        vai(LE_DESCANSO);
        break;
    default: break;
    }
    if (musculo_ocupado()) falta();
    return 0;
}
