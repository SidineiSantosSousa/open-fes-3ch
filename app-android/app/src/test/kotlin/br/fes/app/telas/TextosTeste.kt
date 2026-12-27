package br.fes.app.telas

import br.fes.app.Modo
import br.fes.app.Pessoa
import br.fes.app.Tela
import br.fes.nucleo.CanalEstado
import br.fes.nucleo.CanalLeitura
import br.fes.nucleo.Estado
import br.fes.nucleo.Fase
import br.fes.nucleo.FaseLeitura
import br.fes.nucleo.Fim
import br.fes.nucleo.Janela
import br.fes.nucleo.Leitura
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Motivo
import br.fes.nucleo.Pedido
import br.fes.nucleo.Ponto
import br.fes.nucleo.Programas
import br.fes.nucleo.Qualidade
import br.fes.nucleo.Vista
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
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

    /** A placa que lê o músculo também para com o motivo 25 quando fica sem ler as tensões. Sem ler nada, ela mostra a parada apertada com o botão solto. */
    @Test fun semLerAsTensoes() {
        val tire = "Se o botão está solto e este aviso não sai, tire os 12 V e não use o aparelho."
        fun com(fase: Fase, leitor: Boolean, motivo: Int = Motivo.ATRASOU) = vista(fase, motivo).let { it.copy(estado = it.estado!!.copy(leitor = leitor)) }
        assertEquals("na falha ela não manda soltar", tire, soltarOBotao(com(Fase.FALHA, true))); assertEquals("Solte o botão da caixa para continuar. $tire", soltarOBotao(com(Fase.ESPERA, true)))
        for (armar in listOf(false, true)) assertEquals("O botão de parada da caixa está apertado. Solte para continuar. $tire", faltaNoAparelho(com(Fase.ESPERA, true), armar))
        /* a placa sem leitor, e os outros motivos, como sempre */
        for (v in listOf(false to Motivo.ATRASOU, true to 24, true to 26)) {
            assertNull("$v", soltarOBotao(com(Fase.FALHA, v.first, v.second))); assertEquals("$v", "Solte o botão da caixa para continuar.", soltarOBotao(com(Fase.ESPERA, v.first, v.second)))
            assertEquals("$v", "O botão de parada da caixa está apertado. Solte para continuar.", faltaNoAparelho(com(Fase.ESPERA, v.first, v.second), false))
        }
    }

    /* ---- leitura do músculo ---- */

    private val quando = 1_797_600_000_000
    private val abrir = "ramirez/1+2" to Ponto(0, 184, 64, 523, quando)
    private val pegar = "ramirez/3" to Ponto(2, 300, 100, 900, quando - 86_400_000)
    /** A placa que lê o músculo, com um programa de dois movimentos: abrir e pegar. */
    private fun comLeitor(fase: Fase, vararg pontos: Pair<String, Ponto>, pessoa: String? = "Pessoa A", muda: Vista.() -> Vista = { this }): Tela {
        val e = Programas.escolhe("ramirez").let { it.copy(ajustes = it.ajustes.copy(fase = 300, ligado = 50, repouso = 100)) }; val v = vista(fase, 0)
        return Tela(modo = Modo.APARELHO, vista = v.copy(estado = v.estado!!.copy(testeFeito = true, paradaApertada = false, porToque = true, leitor = true), emVigor = e.ajustes.takeIf { fase.energizada }).muda(), escolha = e, pessoas = listOf(Pessoa("Pessoa A", pontos.toMap()), Pessoa("Pessoa B")), pessoa = pessoa)
    }
    private fun leitura(fase: FaseLeitura, falta: Int = 0, nivel: Int? = null, vez: Int = 0, gatilho: Int = 184) = Leitura(fase, Fim.NENHUM, 1, 1, vez, falta, gatilho, 0, nivel ?: 0, List(3) { CanalLeitura(nivel, 20, 1450, Qualidade.NADA, 0, 0, 0) })
    private fun Vista.escutando(l: Leitura?, gatilho: Int = 184, pedido: Pedido = Pedido.ESCUTAR) = copy(estado = estado!!.copy(lendo = true), janela = Janela(pedido, 0, listOf(0), gatilho), leitura = l)

    @Test fun oQueAPessoaJaAprendeu() {
        assertEquals("Nenhuma pessoa escolhida. As contrações são só por toque.", quemAprendeu(comLeitor(Fase.ESPERA, abrir, pessoa = null)))
        assertEquals("Pessoa A. Nada aprendido neste programa. As contrações são só por toque.", quemAprendeu(comLeitor(Fase.ESPERA)))
        assertEquals("Pessoa B. Nada aprendido neste programa. As contrações são só por toque.", quemAprendeu(comLeitor(Fase.ESPERA, abrir, pessoa = "Pessoa B")))
        assertEquals("Pessoa A. Aprendido: Abrir. Falta: Pegar.", quemAprendeu(comLeitor(Fase.ESPERA, abrir)))
        assertEquals("Pessoa A. Aprendido: Abrir, Pegar.", quemAprendeu(comLeitor(Fase.ESPERA, abrir, pegar)))
        /* o ponto de outro programa, ou de outros canais, não vale neste */
        assertEquals(quemAprendeu(comLeitor(Fase.ESPERA)), quemAprendeu(comLeitor(Fase.ESPERA, "livre/1+2" to abrir.second, "ramirez/1" to abrir.second)))
        /* só o de outro dia pede para aprender de novo */
        assertNull(aprendaDeNovo(comLeitor(Fase.ESPERA), quando)); assertNull(aprendaDeNovo(comLeitor(Fase.ESPERA, abrir), quando))
        assertEquals("O sinal muda de um dia para o outro: aprenda de novo antes de usar.", aprendaDeNovo(comLeitor(Fase.ESPERA, abrir, pegar), quando))
    }

    @Test fun oSinalEmNumero() {
        assertEquals(listOf("0,1\u00A0µV", "6,4\u00A0µV", "99,9\u00A0µV", "100\u00A0µV", "101\u00A0µV", "2000\u00A0µV"), listOf(1, 64, 999, 1000, 1005, 20_000).map(::microvolts))
        assertEquals("Canal lido: 1. Ponto em 18,4\u00A0µV, entre 6,4\u00A0µV no repouso e 52,3\u00A0µV no esforço.", pontoEmPalavras(abrir.second))
        fun sinal(nivel: Int?, gatilho: Int = 184) = sinalEmNumero(vista(Fase.ATIVO, 0).escutando(leitura(FaseLeitura.ESCUTA, 38, nivel, gatilho = gatilho), gatilho))
        assertEquals(listOf("", "0% do ponto", "70% do ponto", "99% do ponto", "100% do ponto", "999% do ponto", "10 vezes o ponto"), listOf(null, 0, 129, 183, 184, 1839, 1840).map { sinal(it) })
        assertEquals("aprendendo não há ponto", listOf("", "4,8\u00A0µV"), listOf(null, 48).map { sinal(it, 0) })
        assertEquals("sem janela", "", sinalEmNumero(vista(Fase.ATIVO, 0))); assertEquals("sem notícia da leitura", "", sinalEmNumero(vista(Fase.ATIVO, 0).escutando(null)))
    }

    /** Toda ordem cabe na letra grande: uma palavra de ordem curta e o resto embaixo, sem perder nada. */
    @Test fun aOrdemEmDuasPartes() {
        val ordens = FaseLeitura.entries.flatMap { f -> listOf(leitura(f, 30, vez = 2), leitura(f, 0, vez = 2)) }.map { it.ordem }.toSet()
        assertEquals(mapOf("Espere" to ("Espere" to ""), "Relaxe" to ("Relaxe" to ""), "Faça força" to ("Faça força" to ""), "Relaxe até o sinal baixar" to ("Relaxe" to "até o sinal baixar"), "Faça força, esforço 2 de 3" to ("Faça força" to "esforço 2 de 3")), ordens.associateWith(::partes))
        assertTrue(ordens.all { partes(it).first.length <= FORCA.length })
    }

    /** O que falta para aprender, e por que a pessoa não troca. O motivo e o botão têm de dizer a mesma coisa. */
    @Test fun oQueFaltaParaAprender() {
        assertEquals("Escolha a pessoa.", faltaParaAprender(comLeitor(Fase.ESPERA, pessoa = null))!!.first); assertEquals("Escolha a pessoa.", faltaParaAprender(comLeitor(Fase.ARMADO, pessoa = null))!!.first)
        assertNull(faltaParaAprender(comLeitor(Fase.ARMADO)))
        for (f in Fase.entries) {
            val t = comLeitor(f, abrir); val falta = faltaParaAprender(t)
            assertEquals("$f", f == Fase.ARMADO, falta == null); assertEquals("$f", t.vista.podeEnsinar(0), falta == null)
            assertEquals("$f", if (f.emSessao) "Com o estímulo ligado não dá para aprender." else "Arme a sessão para aprender.".takeIf { f != Fase.ARMADO }, falta?.first)
            assertEquals("$f", f.emSessao, porqueNaoTroca(t) != null); assertEquals("$f", t.podeTrocar, porqueNaoTroca(t) == null)
        }
        /* sem o teste, armar é impossível: a folha diz isso também */
        val semTeste = comLeitor(Fase.ESPERA) { copy(estado = estado!!.copy(testeFeito = false)) }; assertTrue(faltaParaAprender(semTeste)!!.second, "teste" in faltaParaAprender(semTeste)!!.second)
        val lendo = comLeitor(Fase.ARMADO) { escutando(leitura(FaseLeitura.DESCANSO, 40), 0, Pedido.APRENDER) }; assertFalse(lendo.podeTrocar); assertEquals(ESPERE_A_LEITURA, porqueNaoTroca(lendo))
    }

    @Test fun oQueFazerEmSessao() {
        val toque = comLeitor(Fase.ATIVO, abrir); assertEquals("Escolha \"Por esforço\" para o botão do movimento esperar a sua força.", dicaDoEsforco(toque))
        fun esforco(vararg p: Pair<String, Ponto>) = dicaDoEsforco(comLeitor(Fase.ATIVO, *p) { copy(porEsforco = true) })
        assertEquals("Toque no movimento, relaxe e espere \"Faça força\".", esforco(abrir, pegar)); assertEquals("Toque no movimento, relaxe e espere \"Faça força\". O botão que diz \"Por toque\" contrai na hora.", esforco(abrir))
        assertEquals("terminando", "", dicaDoEsforco(comLeitor(Fase.TERMINANDO, abrir)))
        /* o título diz o que está acontecendo, e com o leitor livre é o mesmo da placa sem leitor */
        assertEquals(ESPERANDO, titulo(toque)); assertEquals(LENDO, titulo(comLeitor(Fase.ATIVO, abrir) { escutando(leitura(FaseLeitura.RELAXA, 70)) }))
        assertTrue(LENDO.length <= ESPERANDO.length); assertTrue(ESPERANDO.length <= ENCERRANDO.length)
    }

    /** O 55 é da placa que lê o músculo: um defeito do teste de partida, como os vizinhos. */
    @Test fun falhasDoTeste() {
        assertEquals((listOf(Motivo.SEM_PARADA_NO_TESTE) + (41..55)).sorted(), (0..99).filter(::falhouNoTeste))
        for (n in 0..10) if (n == 7) assertEquals("Conferindo a proteção contra pulsos demais. | Conferindo a proteção contra pulsos demais e o leitor do músculo.", "${passoDoTeste(n)} | ${passoDoTeste(n, true)}") else assertEquals(passoDoTeste(n), passoDoTeste(n, true))
    }
}
