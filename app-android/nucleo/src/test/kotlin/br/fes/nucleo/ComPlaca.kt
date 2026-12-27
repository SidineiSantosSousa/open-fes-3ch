package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse

/** O que os testes com a placa simulada têm em comum. Eles ficam em várias classes para rodar ao mesmo tempo. */
abstract class ComPlaca {
    protected open fun bancada(ida: Int = 15, volta: Int = 15, f: Bancada.() -> Unit) = Bancada(1, ida, volta).use { it.f() }
    /** Com a placa que lê o músculo. A pessoa simulada começa relaxada, com 1 µV de repouso, e só faz força quando o teste manda. */
    protected fun bancadaT3(ida: Int = 15, volta: Int = 15, f: Bancada.() -> Unit) = Bancada(1, ida, volta, t3 = true).use { it.f() }
    protected inline fun <reified E : Evento> Bancada.ultimo() = eventos.filterIsInstance<E>().lastOrNull()
    /** Nada volta sozinho. */
    protected fun Bancada.desligada(ms: Int = 15000) {
        val a = agora.armadas; val p = agora.pulsos
        anda(ms); assertFalse(agora.ilhas); assertEquals(a, agora.armadas); assertEquals(p, agora.pulsos)
    }
    protected fun Bancada.comeca(c: Int) { ate(31000, "acabar a contração") { !vista.estado!!.canais[c].puxa }; ate(31000, "começar outra") { vista.estado!!.canais[c].puxa } }
    protected val umBotaoCada = Bancada.AJUSTES.copy(porToque = true, canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, botao = 1), AjusteCanal()))
    /** Um ponto de disparo inventado: 5 µV, entre 1 µV parado e 25 µV de esforço. */
    protected fun ponto(canal: Int = 0, gatilho: Int = 50) = Ponto(canal, gatilho, 10, 250, 0)
    /** Em sessão, com o modo por esforço escolhido. */
    protected fun Bancada.esforco(a: Ajustes = umBotaoCada) { testado(); ativo(0, a); check(porEsforco(true)) }
    protected fun Bancada.fins() = eventos.filterIsInstance<Evento.Acabou>().map { it.como.fim }
    protected fun Bancada.fase(f: FaseLeitura, limite: Int = 9000) = ate(limite, "$f") { vista.leitura?.fase == f }
    protected fun Bancada.fim(limite: Int = 50_000): Desfecho { val n = fins().size; ate(limite, "acabar a janela") { fins().size > n }; return ultimo<Evento.Acabou>()!!.como }
    protected fun Bancada.anotadas() = eventos.filterIsInstance<Evento.Corrente>()
}
