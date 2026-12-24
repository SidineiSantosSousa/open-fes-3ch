#include "estado.h"
#include "autoteste.h"
#include "energia.h"
#include "memoria.h"
#include "vigia.h"
#include <string.h>

static struct {
    painel_t p;
    programa_t prog;
    uint32_t ms, trava_ms, solta_ms;
    bool armada_antes;
} a;

void estado_inicia(void)
{
    memset(&a, 0, sizeof a);
    a.p.canal = 0xFF;
    a.trava_ms = POS_TRAVA_MS;              /* não se sabe se havia uma trava antes de ligar: espera a descarga */
    energia_inicia();
    saida_inicia();
    vigia_inicia();
    ajuste_t j;
    memoria_ajuste(&j);
    a.p.desvio_mv = j.desvio_dif_mv > CALIBRA_MAX_MV || j.desvio_dif_mv < -CALIBRA_MAX_MV ? 0 : j.desvio_dif_mv;
    if (placa_cristal() != CRISTAL_BOM) estado_para(M_CRISTAL, 0xFF);
}

static void vai(estado_t e) { a.p.estado = e; a.ms = 0; }
const painel_t *estado_painel(void) { return &a.p; }
const programa_t *estado_programa(void) { return &a.prog; }
bool estado_com_energia(void) { return energia_ligada() || a.p.estado == ST_TESTE; }

void estado_para(motivo_t m, uint8_t canal)
{
    bool trava = m == M_TRAVA_CANAL, olha = energia_armada() && a.p.estado != ST_TESTE;
    energia_desliga();                      /* primeiro corta; o resto é registro */
    if (olha) {                             /* uma trava no mesmo instante de outra parada também pede a espera da descarga */
        leitura_t l;
        placa_le(&l);                       /* os 5 V das ilhas ainda não caíram: passaram só microssegundos */
        trava = trava || vigia_apagou(&l);
    }
    uint32_t pulsos = saida_pulsos();
    saida_para();
    if (a.p.estado == ST_FALHA) return;     /* a primeira falha é a que fica registrada */
    if (trava && pulsos) a.trava_ms = POS_TRAVA_MS;
    if (E_FALHA(m)) a.p.teste_ok = false;
    a.p.motivo = m; a.p.canal = canal;
    a.solta_ms = 0;
    vai(E_FALHA(m) ? ST_FALHA : ST_ESPERA);
}

static void vigia_tudo(void)
{
    bool armada = energia_armada();
    if (armada && !a.armada_antes) vigia_inicia();
    a.armada_antes = armada;
    if (!armada) return;
    alarme_t r = vigia_1ms(&a.p.leitura, energia_ms(), a.p.desvio_mv);
    for (uint8_t c = 0; c < CANAIS && r.motivo == M_NENHUM && (a.p.estado == ST_ARMADO || a.p.estado == ST_ATIVO || a.p.estado == ST_TERMINANDO); c++)
        r = vigia_eco_1ms(&a.p.leitura, c, saida_fracao(c));
    if (r.motivo != M_NENHUM) estado_para(r.motivo, r.canal);
}

void estado_1ms(void)
{
    placa_le(&a.p.leitura);
    const leitura_t *l = &a.p.leitura;
    a.p.parada_aberta = l->par_mv < PAR_MIN_MV;
    if (a.ms < UINT32_MAX) a.ms++;
    if (a.trava_ms) a.trava_ms--;
    a.p.espera_s = (uint16_t)((a.trava_ms + 999u) / 1000u);
    energia_1ms();
    vigia_tudo();
    /* desarmada, a vigilância não olha a parada: um toque curto enquanto arma também é ordem de parar */
    if (a.p.parada_aberta && (a.p.estado == ST_ARMANDO || (a.p.estado == ST_TESTE && a.p.passo_teste && a.p.passo_teste != 4))) estado_para(M_PARADA_FISICA, 0xFF);

    switch (a.p.estado) {
    case ST_INICIO:
        if (a.ms >= INICIO_MS) vai(ST_ESPERA);
        break;
    case ST_ESPERA:                          /* com ARMAR em zero, os 5 V das ilhas têm de sumir */
        if (l->sai_mv < SAI_ZERO_MV) a.solta_ms = 0;
        else if (++a.solta_ms >= 1000) estado_para(M_CHAVE_LIGADA, 0xFF);
        break;
    case ST_TESTE: {
        uint8_t canal;
        motivo_t m = autoteste_1ms(l, &canal);
        a.p.passo_teste = autoteste_passo();
        if (m == M_NENHUM) break;
        estado_para(m, canal);
        a.p.teste_ok = m == M_TESTE_OK;
        a.p.passo_teste = 0;
        break;
    }
    case ST_ARMANDO:
        if (energia_armada()) { if (vigia_saude_firme()) { vai(ST_ARMADO); break; } }
        else if (energia_bombando() && l->sai_mv >= SAI_ZERO_MV) { estado_para(M_CHAVE_LIGADA, 0xFF); break; }
        if (a.ms >= ARMANDO_MS) estado_para(M_SEM_SAUDE, 0xFF);
        break;
    case ST_ARMADO:
        if (a.ms >= ARMADO_ESPERA_MS) estado_para(M_ARMADO_SEM_USO, 0xFF);
        break;
    case ST_ATIVO:
    case ST_TERMINANDO:
        if (saida_defeito()) { estado_para(M_PULSO, 0xFF); break; }
        if (saida_1ms()) { estado_para(M_FIM_SESSAO, 0xFF); break; }
        if (saida_resta_s() == 0) a.p.estado = ST_TERMINANDO;
        break;
    case ST_FALHA:
        break;
    }
}

void estado_agenda(void)
{
    if (a.p.estado == ST_TESTE) autoteste_agenda();
    else saida_agenda();
}

resposta_t ordem_testar(void)
{
    if (a.p.estado == ST_FALHA) return R_TRAVADO;
    if (a.p.estado != ST_ESPERA) return R_ESTADO;
    if (a.trava_ms) return R_ESPERE;
    if (a.p.parada_aberta) return R_PARADA_ABERTA;
    a.p.teste_ok = false;
    autoteste_comeca();
    vai(ST_TESTE);
    return R_COMECOU;
}

resposta_t ordem_programa(const programa_t *p, uint8_t *campo, uint8_t *canal)
{
    if (a.p.estado != ST_ESPERA) return a.p.estado == ST_FALHA ? R_TRAVADO : R_ESTADO;
    a.p.programa_ok = false;
    *campo = programa_erro(p, canal);
    if (*campo != P_OK) return R_FAIXA;
    a.prog = *p;
    a.p.programa_ok = true;
    return R_FEITO;
}

resposta_t ordem_armar(void)
{
    if (a.p.estado == ST_FALHA) return R_TRAVADO;
    if (a.p.estado != ST_ESPERA) return R_ESTADO;
    if (!a.p.teste_ok) return R_FALTA_TESTE;
    if (!a.p.programa_ok) return R_FALTA_PROGRAMA;
    if (a.trava_ms) return R_ESPERE;
    if (a.p.parada_aberta) return R_PARADA_ABERTA;
    if (a.p.leitura.vin_mv < VIN_MIN_MV || a.p.leitura.vin_mv > VIN_MAX_MV) return R_TENSAO;
    energia_liga();
    vai(ST_ARMANDO);
    return R_COMECOU;
}

resposta_t ordem_iniciar(void)
{
    if (a.p.estado != ST_ARMADO) return a.p.estado == ST_FALHA ? R_TRAVADO : R_ESTADO;
    saida_comeca(&a.prog);
    vai(ST_ATIVO);
    return R_FEITO;
}

resposta_t ordem_corrente(uint8_t canal, uint32_t ua)
{
    if (a.p.estado != ST_ATIVO && a.p.estado != ST_TERMINANDO) return a.p.estado == ST_FALHA ? R_TRAVADO : R_ESTADO;
    switch (saida_corrente(canal, ua)) {
    case C_OK: return R_FEITO;
    case C_CANAL: return R_CANAL;
    case C_PASSO: return R_PASSO;
    case C_SATURADO: return R_SATURADO;
    case C_TERMINANDO: return R_ESTADO;
    case C_SEM_CONTRACAO: return R_SEM_CONTRACAO;
    default: return R_FAIXA;
    }
}

resposta_t ordem_disparar(uint8_t quais)
{
    if (a.p.estado != ST_ATIVO) return a.p.estado == ST_FALHA ? R_TRAVADO : R_ESTADO;
    switch (saida_dispara(quais)) {
    case D_OK: return R_FEITO;
    case D_CANAL: return R_CANAL;
    case D_DESCANSO: return R_DESCANSO;
    default: return R_ESTADO;
    }
}

resposta_t ordem_parar(motivo_t quem)
{
    if (a.p.estado != ST_FALHA && a.p.estado != ST_INICIO && a.p.estado != ST_ESPERA) estado_para(quem, 0xFF);
    else { energia_desliga(); saida_para(); }
    return R_FEITO;                          /* parar nunca é recusado */
}

void estado_segura(uint32_t ms) { if (a.trava_ms < ms) a.trava_ms = ms; }

resposta_t ordem_reconhecer(void)
{
    if (a.p.estado != ST_FALHA) return R_ESTADO;
    if (placa_cristal() == CRISTAL_FALTA) return R_TRAVADO;      /* em falha até desligar: é o que impede armar e testar sem o cristal */
    placa_cristal_reconhece();
    a.solta_ms = 0;
    vai(ST_ESPERA);
    return R_FEITO;
}

resposta_t ordem_calibrar(int16_t mv)
{
    if (a.p.estado != ST_ESPERA) return R_ESTADO;
    if (mv > CALIBRA_MAX_MV || mv < -CALIBRA_MAX_MV) return R_FAIXA;
    ajuste_t j;
    memoria_ajuste(&j);
    j.desvio_dif_mv = mv;
    if (!memoria_guarda_ajuste(&j)) return R_MEMORIA;
    a.p.desvio_mv = mv;
    return R_FEITO;
}
