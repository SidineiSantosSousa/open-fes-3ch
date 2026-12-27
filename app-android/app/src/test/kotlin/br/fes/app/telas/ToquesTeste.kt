package br.fes.app.telas

import br.fes.app.Aviso
import br.fes.app.Pessoa
import br.fes.app.Tela
import br.fes.nucleo.CanalEstado
import br.fes.nucleo.Desfecho
import br.fes.nucleo.Estado
import br.fes.nucleo.Fase
import br.fes.nucleo.Fim
import br.fes.nucleo.Janela
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Ordem
import br.fes.nucleo.Pedido
import br.fes.nucleo.Ponto
import br.fes.nucleo.Programas
import br.fes.nucleo.Vista
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** O que um toque vale, e quando. As horas são de mentira. O caminho inteiro, com a caixa fictícia, está em CentralTeste. */
class ToquesTeste {
    /** Dois toques seguidos no mesmo botão andam um passo só. O que foi segurado não estica a espera. */
    @Test fun umToquePorVez() {
        val u = UmPorVez(); assertTrue("o primeiro vale", u.vale(5000)); for (t in listOf(5000L, 5001, 5350, 5699)) assertFalse("$t", u.vale(t))
        assertTrue(u.vale(5700)); assertFalse(u.vale(6399)); assertTrue(u.vale(6400)); assertTrue("cada botão tem a sua conta", UmPorVez().vale(6401))
    }

    /** A conta começa quando o leitor volta a ficar livre, e não anda enquanto ele continua assim. */
    @Test fun desdeQuandoOLeitorEstaLivre() {
        val l = LivreDesde(); assertEquals("não esteve ocupado", listOf(0L, 0L), listOf(100L, 900L).map { l.olha(true, it) }); l.olha(false, 1000); l.olha(false, 4000)
        assertEquals(listOf(5000L, 5000L, 5000L), listOf(5000L, 5050L, 9000L).map { l.olha(true, it) }); l.olha(false, 10_000); assertEquals(10_050L, l.olha(true, 10_050))
    }

    private val escolha = Programas.escolhe("ramirez").let { it.copy(ajustes = it.ajustes.copy(fase = 300, ligado = 50, repouso = 100)) }
    private val aberta = Janela(Pedido.ESCUTAR, 0, listOf(0), 184)
    /** Sessão por esforço, com ponto só no primeiro movimento, o dos canais 1 e 2. [contraem]: os canais com o tempo ligado. */
    private fun tela(vararg contraem: Int, muda: Vista.() -> Vista = { this }): Tela {
        val canais = List(3) { CanalEstado(0, 0, false, false, it in contraem, true, if (it in contraem) 15 else 0) }
        val estado = Estado(Fase.ATIVO, 0, null, 0, true, false, false, false, 0, 900, 12_000, 5_100, 12_000, 0, 0, 0, canais, 0, porToque = true, leitor = true)
        return Tela(vista = Vista(Ligacao.CONECTADA, estado = estado, atual = true, emVigor = escolha.ajustes, porEsforco = true).muda(), escolha = escolha, pessoas = listOf(Pessoa("Pessoa A", mapOf("ramirez/1+2" to Ponto(0, 184, 64, 523, 1_797_600_000_000)))), pessoa = "Pessoa A")
    }

    @Test fun oQueOBotaoFaz() {
        assertEquals(Papel.ESCUTA, papel(tela(), 0)); assertEquals("sem ponto", Papel.CONTRAI, papel(tela(), 1)); assertEquals("por toque", Papel.CONTRAI, papel(tela { copy(porEsforco = false) }, 0))
        assertEquals(Papel.CANCELA, papel(tela { copy(janela = aberta) }, 0)); assertEquals("a janela é do outro", Papel.CONTRAI, papel(tela { copy(janela = aberta) }, 1)); assertEquals(Papel.SOLTA, papel(tela(0, 1), 0)); assertEquals(Papel.SOLTA, papel(tela(2), 1))
        val bastou = Desfecho(aberta, Fim.BASTOU); assertEquals(Papel.SOLTA_JA, papel(tela(0, 1) { copy(desfecho = bastou) }, 0)); assertEquals("o outro foi um toque", Papel.SOLTA, papel(tela(2) { copy(desfecho = bastou) }, 1))
        assertEquals("a contração ainda não veio num ESTADO", Papel.SOLTA_JA, papel(tela { copy(desfecho = bastou, esperando = Ordem.CONTRAIR) }, 0)); assertEquals("ela acabou", Papel.ESCUTA, papel(tela { copy(desfecho = bastou) }, 0))
        for (f in Fim.entries - Fim.BASTOU) assertEquals("$f não contraiu nada", Papel.SOLTA, papel(tela(0, 1) { copy(desfecho = Desfecho(aberta, f)) }, 0))
        assertEquals("a prova sem choque também não", Papel.SOLTA, papel(tela(0, 1) { copy(desfecho = Desfecho(aberta.copy(pedido = Pedido.EXPERIMENTAR), Fim.BASTOU)) }, 0))
    }

    /** Com um aviso aberto, o visor da sessão só aparece quando tem o que dizer. */
    @Test fun oVisorEOAviso() {
        val aviso = Aviso("Canal 2: eletrodo solto", "", false); val antes = Desfecho(aberta, Fim.TEMPO); val novo = Desfecho(aberta, Fim.TEMPO)
        fun fica(t: Tela, havia: Desfecho?) = visorFica(t.copy(aviso = aviso), havia)
        assertTrue("sem aviso ele fica sempre", visorFica(tela(), null)); assertFalse("a dica cede o lugar", fica(tela(), null))
        assertTrue("a ordem do momento não some", fica(tela { copy(janela = aberta) }, null)); assertTrue(fica(tela { copy(janela = aberta) }, antes))
        assertFalse("o recado que já estava lá cede", fica(tela { copy(desfecho = antes) }.copy(recado = "x"), antes)); assertTrue("o que chegou depois, não", fica(tela { copy(desfecho = novo) }.copy(recado = "x"), antes)); assertTrue(fica(tela { copy(desfecho = novo) }.copy(recado = "x"), null))
        assertFalse("sem recado não há o que ler", fica(tela { copy(desfecho = novo) }, antes))
    }
}
