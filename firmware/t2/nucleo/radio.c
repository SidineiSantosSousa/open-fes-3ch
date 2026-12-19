#include "radio.h"
#include "placa.h"
#include "protocolo.h"
#include <string.h>

/* Cada quadro vira uma linha: '~', base64 sem '+' nem '/', fim de linha. Assim os avisos do módulo ("+EVENT:...")
   não se confundem com os dados, e a sequência "+++", que tiraria o módulo do modo transparente, nunca aparece. */
#define DESLIGADO_MS   1000u     /* [P] tempo para o módulo descarregar; A DEFINIR medindo TP5 */
#define PRONTO_MS      5000u     /* [P] espera por "ready" */
#define RESPOSTA_MS    1000u
#define SEM_SESSAO_MS  60000u    /* [P] celular ligado sem abrir sessão: solta, para não ocupar o único lugar */

static const char B64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
static struct {
    enum { APAGADO, SOLTO, ACORDANDO, PERGUNTANDO, LIVRE, CONECTADO } fase;
    uint32_t ms;
    char linha[140];
    uint8_t n;
    bool longa;
} r;

static void vai(int fase) { r.fase = fase; r.ms = 0; }

void radio_inicia(void) { memset(&r, 0, sizeof r); placa_radio_energia(false); vai(APAGADO); }
bool radio_conectado(void) { return r.fase == CONECTADO; }

static int valor(char c)
{
    const char *p = c ? strchr(B64, c) : 0;
    return p ? (int)(p - B64) : -1;
}

static size_t decodifica(const char *t, size_t n, uint8_t *d, size_t max)
{
    uint32_t acc = 0; unsigned bits = 0; size_t k = 0;
    for (size_t i = 0; i < n; i++) {
        int v = valor(t[i]);
        if (v < 0) return 0;
        acc = acc << 6 | (uint32_t)v; bits += 6;
        if (bits >= 8) { bits -= 8; if (k == max) return 0; d[k++] = (uint8_t)(acc >> bits); }
    }
    return k;
}

static bool tem(const char *s) { return strstr(r.linha, s) != 0; }

static void trata(void)
{
    /* Primeiro a queda: o aviso pode vir grudado num quadro cortado, e '+' não existe nos quadros.
       O manual não diz se o módulo volta sozinho a anunciar e a aceitar comandos depois de uma queda: reinicia sempre. */
    if (tem("+EVENT:BLE_DISCONNECT")) { protocolo_caiu(); if (r.fase != APAGADO) vai(SOLTO); return; }
    const char *q = strrchr(r.linha, '~');                  /* o módulo pode deixar um '>' antes do primeiro quadro */
    if (q) {
        uint8_t d[QUADRO_MAX];
        size_t n = decodifica(q + 1, strlen(q + 1), d, sizeof d);
        if (r.fase >= PERGUNTANDO && r.fase != CONECTADO) vai(CONECTADO);      /* aviso de conexão perdido */
        protocolo_recebe(d, n);
        return;
    }
    if (tem("+EVENT:BLE_CONNECTED")) { if (r.fase > SOLTO && r.fase != CONECTADO) { protocolo_caiu(); vai(CONECTADO); } return; }
    if (r.fase == CONECTADO && !strcmp(r.linha, "ready")) { protocolo_caiu(); vai(SOLTO); return; }   /* reiniciou sozinho, ou é um celular fingindo */
    if (r.fase > SOLTO && !strcmp(r.linha, "ready")) {
        placa_radio_envia((const uint8_t *)"ATE0\r\n", 6);  /* sem eco; o OK também prova que o firmware é o de comandos */
        vai(PERGUNTANDO);
        return;
    }
    if (r.fase == PERGUNTANDO && !strcmp(r.linha, "OK")) vai(LIVRE);
}

void radio_le(void)
{
    int c;
    while ((c = placa_radio_recebe()) >= 0) {
        if (c == '\r' || c == '\n') {
            bool boa = r.n && !r.longa;
            r.linha[r.n] = 0;
            r.n = 0; r.longa = false;
            if (boa) { trata(); return; }
        } else if (r.n < sizeof r.linha - 1) r.linha[r.n++] = c ? (char)c : '?';
        else r.longa = true;
    }
}

void radio_1ms(bool pode_reiniciar)
{
    if (r.fase != CONECTADO || (!protocolo_sessao() && !protocolo_janela())) r.ms++;
    else r.ms = 0;
    switch (r.fase) {
    case APAGADO:
        if (r.ms >= DESLIGADO_MS) { placa_radio_energia(true); vai(ACORDANDO); }
        break;
    case CONECTADO:
        if (r.ms >= SEM_SESSAO_MS) vai(SOLTO);
        break;
    case SOLTO:
        if (pode_reiniciar) { placa_radio_energia(false); vai(APAGADO); }
        break;
    case ACORDANDO:
    case PERGUNTANDO:
        if (r.ms >= (r.fase == ACORDANDO ? PRONTO_MS : RESPOSTA_MS) && pode_reiniciar) { placa_radio_energia(false); vai(APAGADO); }
        break;
    default:
        break;
    }
}

bool radio_envia(const uint8_t *d, size_t n)
{
    uint8_t t[2 + (QUADRO_MAX * 4 + 2) / 3 + 1];
    size_t k = 0;
    uint32_t acc = 0; unsigned bits = 0;
    if (r.fase != CONECTADO || n > QUADRO_MAX) return false;   /* sem conexão, o módulo leria isto como comando */
    t[k++] = '~';
    for (size_t i = 0; i < n; i++) {
        acc = acc << 8 | d[i]; bits += 8;
        while (bits >= 6) { bits -= 6; t[k++] = (uint8_t)B64[acc >> bits & 63u]; }
    }
    if (bits) t[k++] = (uint8_t)B64[acc << (6 - bits) & 63u];
    t[k++] = '\n';
    return placa_radio_envia(t, k);
}
