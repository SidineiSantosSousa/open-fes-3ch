#include "radio.h"
#include "linha.h"
#include "placa.h"
#include "protocolo.h"
#include <string.h>

#define DESLIGADO_MS   1000u     /* [P] tempo para o módulo descarregar; A DEFINIR medindo TP5 */
#define PRONTO_MS      5000u     /* [P] espera por "ready" */
#define RESPOSTA_MS    1000u
#define SEM_SESSAO_MS  60000u    /* [P] celular ligado sem abrir sessão: solta, para não ocupar o único lugar */

static struct {
    enum { APAGADO, SOLTO, ACORDANDO, PERGUNTANDO, LIVRE, CONECTADO } fase;
    uint32_t ms;
    linha_t l;
} r;

static void vai(int fase) { r.fase = fase; r.ms = 0; }

void radio_inicia(void) { memset(&r, 0, sizeof r); placa_radio_energia(false); vai(APAGADO); }
bool radio_conectado(void) { return r.fase == CONECTADO; }

static bool tem(const char *s) { return strstr(r.l.t, s) != 0; }

static void trata(void)
{
    /* Primeiro a queda: o aviso pode vir grudado num quadro cortado, e '+' não existe nos quadros.
       O manual não diz se o módulo volta sozinho a anunciar e a aceitar comandos depois de uma queda: reinicia sempre. */
    if (tem("+EVENT:BLE_DISCONNECT")) { protocolo_caiu(VIA_RADIO); if (r.fase != APAGADO) vai(SOLTO); return; }
    if (strchr(r.l.t, '~')) {                               /* o módulo pode deixar um '>' antes do primeiro quadro */
        uint8_t d[QUADRO_MAX];
        size_t n = linha_abre(&r.l, d);
        if (r.fase >= PERGUNTANDO && r.fase != CONECTADO) vai(CONECTADO);      /* aviso de conexão perdido */
        protocolo_recebe(VIA_RADIO, d, n);
        return;
    }
    if (tem("+EVENT:BLE_CONNECTED")) { if (r.fase > SOLTO && r.fase != CONECTADO) { protocolo_caiu(VIA_RADIO); vai(CONECTADO); } return; }
    if (r.fase == CONECTADO && !strcmp(r.l.t, "ready")) { protocolo_caiu(VIA_RADIO); vai(SOLTO); return; }   /* reiniciou sozinho, ou é um celular fingindo */
    if (r.fase > SOLTO && !strcmp(r.l.t, "ready")) {
        placa_radio_envia((const uint8_t *)"ATE0\r\n", 6);  /* sem eco; o OK também prova que o firmware é o de comandos */
        vai(PERGUNTANDO);
        return;
    }
    if (r.fase == PERGUNTANDO && !strcmp(r.l.t, "OK")) vai(LIVRE);
}

bool radio_le(void)
{
    if (!linha_le(&r.l, placa_radio_recebe)) return false;
    trata();
    return true;
}

void radio_1ms(bool pode_reiniciar)
{
    if (r.fase != CONECTADO || (!protocolo_sessao_de(VIA_RADIO) && !protocolo_janela())) r.ms++;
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
    uint8_t t[LINHA_MAX];
    if (r.fase != CONECTADO || n > QUADRO_MAX) return false;   /* sem conexão, o módulo leria isto como comando */
    return placa_radio_envia(t, linha_monta(d, n, t));
}
