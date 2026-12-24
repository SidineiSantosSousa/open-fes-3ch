package br.fes.app.telas

import br.fes.nucleo.CanalEstado
import br.fes.nucleo.Estado
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Motivo
import br.fes.nucleo.Vista
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** As frases que não podem se contradizer na mesma tela. */
class TextosTeste {
    private fun vista(fase: Fase, motivo: Int) = Vista(
        Ligacao.CONECTADA, estado = Estado(fase, motivo, null, 0, false, false, true, false, 0, 0, 12_000, 5_100, 20, 0, 0, 0, List(3) { CanalEstado(0, 0, false, false, false, true, 0) }, 0), atual = true)

    /** Uma linha manda apertar e deixar apertado; a de baixo não pode mandar soltar. */
    @Test fun naFalhaNadaPedeParaSoltarOBotao() {
        fun frases(v: Vista) = listOf(soltarOBotao(v), faltaNoAparelho(v, true), faltaNoAparelho(v, false), porqueNaoSobe(v, 0), porqueNaoMexe(v)).mapNotNull { it }
        fun manda(t: String) = "Solte" in t
        for (n in 20..60) {
            val conselho = Motivo.oQueFazer(n)!!; assertTrue("$n: $conselho", "Aperte o botão" in conselho || "Tire os 12 V" in conselho)
            assertTrue("na falha $n", frases(vista(Fase.FALHA, n)).none(::manda))
            /* reconhecida com o botão apertado: o teste espera por ele solto, a não ser que os 12 V tenham de sair antes */
            val t = frases(vista(Fase.ESPERA, n)); assertEquals("$n: $t", if (Motivo.tiraOs12V(n)) 0 else 3, t.count(::manda)); if (Motivo.tiraOs12V(n)) assertEquals(3, t.count { "Tire os 12 V antes" in it })
        }
        for (n in listOf(0, 1, 3, 6, 7)) assertEquals(3, frases(vista(Fase.ESPERA, n)).count(::manda))
    }
}
