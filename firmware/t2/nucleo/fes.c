#include "fes.h"
#include "ajustes.h"
#include "energia.h"
#include "estado.h"
#include "pc.h"
#include "protocolo.h"
#include "radio.h"

static uint32_t meios, relogio;

void fes_inicia(void)
{
    meios = relogio = 0;
    estado_inicia();        /* primeiro tudo apagado */
    radio_inicia();
    pc_inicia();
    protocolo_inicia();
}

/* LED do Bluetooth: pisca devagar à espera; rápido com o pareamento aberto; aceso em sessão do celular; em sessão do PC, aceso com uma falha curta por segundo.
   Em falha, dois toques por segundo, com ou sem sessão. */
static bool luz(uint32_t ms)
{
    if (estado_painel()->estado == ST_FALHA) return ms % 1000 < 100 || (ms % 1000 >= 200 && ms % 1000 < 300);
    if (protocolo_janela()) return ms % 200 < 100;
    if (protocolo_sessao_de(VIA_PC)) return ms % 1000 >= 100;
    if (protocolo_sessao()) return true;
    return ms % 2000 < 100;
}

void fes_passo(uint32_t n)
{
    if (!n) return;
    if (n > ATRASO_MAX_MEIOMS && estado_com_energia()) estado_para(M_LACO_ATRASADO, 0xFF);
    energia_bate();
    /* uma linha por passo, somando as duas ligações: conferir a assinatura atrasa o laço. A vez alterna, para uma cheia de lixo não calar a outra */
    static bool vez;
    vez = !vez;
    if (vez) { if (!radio_le()) (void)pc_le(); } else if (!pc_le()) (void)radio_le();
    if (n > 200) n = 200;
    for (meios += n; meios >= 2; meios -= 2) {
        relogio++;
        estado_1ms();
        protocolo_1ms(estado_painel()->leitura.parear);
        radio_1ms(!estado_com_energia());
        placa_luz_bt(luz(relogio));
    }
    estado_agenda();
}
