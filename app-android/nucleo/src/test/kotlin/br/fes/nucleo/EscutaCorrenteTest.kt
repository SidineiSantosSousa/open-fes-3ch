package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** O esforço nunca muda a corrente. A contração que ele solta sai com a que a placa já tinha, e só um toque dado durante ela a faz subir. Bancada.confere olha o mesmo em todos os testes. */
class EscutaCorrenteTest : ComPlaca() {
    /** Quando a pessoa escolheu na barra um ponto mais alto. */
    private enum class Escolheu(/** A subida ficou à espera da contração, e acaba no toque que abre a janela. */ val pendente: Boolean) { NUNCA(false), ANTES_DO_TOQUE(true), MUITO_ANTES(true), NA_CONTRACAO_DE_ANTES(true), COM_A_JANELA_ABERTA(false), DEDO_NA_BARRA(false) }

    /** 2 mA no canal 1, e 20 mA escolhidos na barra. Acaba com a contração do esforço começada, e devolve a corrente que a placa tinha quando a janela abriu, em µA. */
    private fun Bancada.contraiPeloEsforco(q: Escolheu): Int {
        testado(); ativo(0, umBotaoCada.copy(ligado = 80, repouso = 40, sessao = 30)); check(contrai(0)); ate(1500, "contrair") { vista.podeSubir(0) }; arrasta(0, 200); ate(6000, "2 mA") { vista.corrente[0] == 200 && vista.destino[0] == null }
        if (q == Escolheu.NA_CONTRACAO_DE_ANTES) { ate(20_000, "faltar pouco para acabar") { vista.faltaBotao(0) == 6 }; arrasta(0, 2000) }
        ate(60_000, "descansar") { vista.podeContrair(0) }; check(porEsforco(true)); if (q == Escolheu.ANTES_DO_TOQUE || q == Escolheu.MUITO_ANTES) arrasta(0, 2000); if (q == Escolheu.MUITO_ANTES) anda(95_000)
        val sobe = vista.subindo(0); assertEquals("$q", q.pendente, sobe); val tinha = agora.alvo[0]; assertTrue("$q: $tinha", if (q == Escolheu.NA_CONTRACAO_DE_ANTES) tinha in 2001..19_999 else tinha == 2000); val n = eventos.size; assertTrue(escutar(0, ponto(), 20))
        assertEquals("$q: uma linha no registro, e só quando havia o que acabar", if (sobe) 1 else 0, eventos.drop(n).count { it == Evento.ParouDeSubir }); assertNull("a barra volta para a corrente que há", vista.destino[0]); fase(FaseLeitura.ESCUTA)
        assertFalse("com a janela aberta ela só baixa", vista.podeEscolher(0)); assertFalse(vista.podeSubir(0)); assertTrue(vista.podeArrastar(0))
        if (q == Escolheu.COM_A_JANELA_ABERTA) arrasta(0, 2000); if (q == Escolheu.DEDO_NA_BARRA) { check(pega(0)); check(leva(0, 2000)) }; assertFalse("$q", vista.subindo(0))
        anda(1500); forca(0, 120); assertTrue(fim(1500).contraiu); ate(400, "contrair") { agora.puxa(0) && vista.contraindo(0) }; if (q == Escolheu.DEDO_NA_BARRA) check(leva(0, 1500)); return tinha
    }

    @Test fun `a contração do esforço sai com a corrente que já estava pedida`() {
        for (q in Escolheu.entries) bancadaT3 {
            val tinha = contraiPeloEsforco(q); var maior = 0; while (agora.puxa(0)) { passo(); maior = maxOf(maior, agora.entregue[0]); assertEquals("$q", tinha, agora.alvo[0]); if (q == Escolheu.DEDO_NA_BARRA && t % 500 == 0L) check(leva(0, 1500)) }
            assertTrue("$q: entregou $maior décimos de mA, de $tinha µA", maior in tinha * 17 / 2000..tinha * 21 / 2000); assertEquals("$q", tinha / 10, vista.corrente[0]); assertEquals(1, porEsforco)
        }
    }

    /** Durante a contração do esforço a corrente sobe como sempre, com um toque novo, na barra ou em "+". */
    @Test fun `um toque novo durante a contração faz subir`() {
        for (q in listOf(Escolheu.ANTES_DO_TOQUE, Escolheu.DEDO_NA_BARRA)) bancadaT3 { contraiPeloEsforco(q); if (q == Escolheu.DEDO_NA_BARRA) larga(0); assertTrue(vista.podeEscolher(0)); arrasta(0, 600); ate(4000, "6 mA") { agora.alvo[0] == 6000 } }
        bancadaT3 { contraiPeloEsforco(Escolheu.ANTES_DO_TOQUE); toca(0); ate(300, "um passo") { agora.alvo[0] == 2500 }; anda(1000); assertEquals("e só um", 2500, agora.alvo[0]) }
    }

    /** A subida acaba nos três canais, e não só nos do movimento: nenhum sobe sem que a pessoa sinta. */
    @Test fun `a subida acaba também nos outros canais`() = bancadaT3 {
        esforco(); for (c in 0..1) arrasta(c, 700); assertTrue(vista.subindo(0) && vista.subindo(1)); assertTrue(escutar(0, ponto())); assertEquals("uma linha só", 1, eventos.count { it == Evento.ParouDeSubir }); assertEquals(listOf(null, null, null), vista.destino)
        check(cancelar()); fim(300); check(porEsforco(false)); check(contrai(1)); anda(3000); assertEquals("e não volta sozinha na contração do toque", listOf(0, 0, 0), agora.alvo)
    }
}
