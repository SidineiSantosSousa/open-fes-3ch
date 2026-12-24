package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse

/** O que os testes com a placa simulada têm em comum. Eles ficam em várias classes para rodar ao mesmo tempo. */
abstract class ComPlaca {
    protected fun bancada(ida: Int = 15, volta: Int = 15, f: Bancada.() -> Unit) = Bancada(1, ida, volta).use { it.f() }
    protected inline fun <reified E : Evento> Bancada.ultimo() = eventos.filterIsInstance<E>().lastOrNull()
    /** Nada volta sozinho. */
    protected fun Bancada.desligada(ms: Int = 15000) {
        val a = agora.armadas; val p = agora.pulsos
        anda(ms); assertFalse(agora.ilhas); assertEquals(a, agora.armadas); assertEquals(p, agora.pulsos)
    }
    protected fun Bancada.comeca(c: Int) { ate(31000, "acabar a contração") { !vista.estado!!.canais[c].puxa }; ate(31000, "começar outra") { vista.estado!!.canais[c].puxa } }
    protected val umBotaoCada = Bancada.AJUSTES.copy(porToque = true, canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, botao = 1), AjusteCanal()))
    protected fun Bancada.anotadas() = eventos.filterIsInstance<Evento.Corrente>()
}
