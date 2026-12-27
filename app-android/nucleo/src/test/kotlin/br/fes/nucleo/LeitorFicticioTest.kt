package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** O app com o aparelho fictício que lê o músculo: é o que a demonstração mostra. Que ele age como a placa, quem confere é LeitorIgualTest. */
class LeitorFicticioTest {
    private val porToque = Bancada.AJUSTES.copy(porToque = true, canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, botao = 1), AjusteCanal()))
    private fun Banco.fins() = eventos.filterIsInstance<Evento.Acabou>().map { it.como }
    private fun Banco.fim(limite: Int = 50_000): Desfecho { val n = fins().size; ate(limite) { fins().size > n }; return fins().last() }
    private fun Banco.fase(f: FaseLeitura) = ate(10_000) { v.leitura?.fase == f }
    private fun Banco.arma(a: Ajustes = porToque) { conecta(); testa(); assertTrue(controle.armar(a)); ate(1_500) { v.podeIniciar } }
    private fun Banco.inicia() { assertTrue(controle.iniciar()); ate(500) { v.fase == Fase.ATIVO && v.livre } }
    private fun Banco.semAvisos() = assertTrue("$eventos", eventos.none { it is Evento.Negada || it is Evento.SemResposta || it is Evento.Caiu })

    @Test fun `demonstração do aprendizado à contração`() {
        val b = Banco(comLeitor = true); b.arma(); assertTrue(b.v.temLeitor); assertFalse(b.v.podeEscolherEsforco)
        assertTrue(b.controle.ensinar(0)); val t0 = b.t; val ordens = linkedSetOf<String>(); var maior = 0f; while (b.fins().isEmpty()) { b.anda(10); b.v.ordemDaVez?.let(ordens::add); maior = maxOf(maior, b.v.barra); assertTrue(b.t - t0 < 40_000) }
        assertEquals(setOf("Espere", "Relaxe", "Faça força, esforço 1 de 3", "Faça força, esforço 2 de 3", "Faça força, esforço 3 de 3"), ordens); assertTrue("${b.t - t0}", b.t - t0 in 31_000..33_000); assertTrue("a barra mostra o esforço, e a escala cresce com ele: $maior", maior in .7f.. .81f)
        val d = b.fins().single(); val p = d.ponto(5)!!; assertTrue(d.recado, Regex("Aprendi\\. O esforço deu [4-7],\\d vezes o repouso\\. Canal lido: 1\\.").matches(d.recado!!)); assertTrue("dá para ajustar para os dois lados", p.maisFacil() != null && p.maisDificil() != null)
        /* sem força, o tempo acaba. Com força, a prova diz que bastou, e nada contrai */
        assertTrue(b.controle.experimentar(0, p, 3)); assertEquals(Fim.TEMPO, b.fim().fim); assertTrue(b.controle.experimentar(0, p)); b.fase(FaseLeitura.ESCUTA); assertTrue("parado: ${b.v.barra}", b.v.barra < .4f); b.aparelho.fazForca(0, true); val prova = b.fim(1_500); assertEquals(Fim.BASTOU, prova.fim); assertFalse(prova.contraiu); assertEquals(Fase.ARMADO, b.v.fase)
        /* a força continua ligada: a janela espera relaxar */
        b.inicia(); assertFalse(b.v.porEsforco); assertTrue(b.controle.porEsforco(true)); assertTrue(b.controle.escutar(0, p)); b.fase(FaseLeitura.RELAXA); b.anda(3000); assertEquals("Relaxe", b.v.ordemDaVez); b.aparelho.fazForca(0, false); b.fase(FaseLeitura.ESCUTA)
        b.aparelho.fazForca(0, true); assertTrue(b.fim(1_500).contraiu); b.ate(300) { b.e.canais[0].noTempoLigado }; assertTrue(b.v.podeSoltar); assertEquals(listOf(1, 0, 0), b.v.contracoes); b.anda(25_000); assertTrue("uma só", b.e.canais.none { it.noTempoLigado }); assertEquals(listOf(1, 0, 0), b.v.contracoes)
        /* a corrente continua sendo só da pessoa */
        assertEquals(listOf(0, 0, 0), b.v.corrente); assertTrue(b.controle.contrai(0)); b.ate(400) { b.v.podeSubir(0) }; while (b.v.podeSubir(0) && b.v.corrente[0] < 500) { b.controle.sobe(0); b.ate(400) { b.v.livre } }; b.aparelho.fazForca(0, false); b.ate(15_000) { b.v.podeEscutar(0) }
        assertTrue(b.controle.escutar(0, p)); b.fase(FaseLeitura.ESCUTA); b.aparelho.fazForca(0, true); assertTrue(b.fim(1_500).contraiu); b.ate(3_000) { b.e.canais[0].agora == 500 }; assertEquals(500, b.v.corrente[0]); b.semAvisos(); assertTrue(b.controle.parar()); b.ate(500) { b.v.fase == Fase.ESPERA }; assertFalse(b.v.porEsforco); b.morto()
    }

    @Test fun `situações para mostrar`() {
        val b = Banco(comLeitor = true); b.arma(porToque.copy(canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16), AjusteCanal(true, 16, botao = 1))))
        b.aparelho.eletrodoSolto(0, true); assertTrue(b.controle.ensinar(0)); val um = b.fim(); assertEquals("o canal 2 basta", 1, um.ponto(0)!!.canal); assertEquals(Qualidade.REDE, um.leitura!!.canais[0].qualidade)
        b.aparelho.leitorMudo(1, true); assertTrue(b.controle.ensinar(0)); val t0 = b.t; val dois = b.fim(); assertEquals(Fim.NAO_APRENDEU, dois.fim); assertTrue("sem sinal, acaba logo", b.t - t0 < 6_000); assertEquals("Não aprendi. Canal 1: interferência demais, ou eletrodo solto. Canal 2: o leitor não respondeu. Pare tudo, confira os três eletrodos do canal e tente de novo.", dois.recado)
        b.aparelho.eletrodoSolto(0, false); b.aparelho.leitorMudo(1, false); for (c in 0..1) b.aparelho.sinal(c, 40, 200, obedece = false); assertTrue(b.controle.ensinar(0)); assertEquals(listOf(Qualidade.FRACO, Qualidade.FRACO, Qualidade.NADA), b.fim().leitura!!.canais.map { it.qualidade })
        b.aparelho.sinal(0, 20, 300); b.aparelho.sinal(1, 20, 100); assertTrue(b.controle.ensinar(0)); assertEquals(0, b.fim().ponto(0)!!.canal); b.semAvisos()
        /* cancelar e parar */
        assertTrue(b.controle.ensinar(0)); b.fase(FaseLeitura.ESFORCO); assertTrue(b.controle.cancelar()); assertEquals(Fim.CANCELADA, b.fim(300).fim); assertTrue(b.controle.ensinar(0)); b.fase(FaseLeitura.DESCANSO); assertTrue(b.controle.parar()); assertNull(b.v.janela); b.ate(500) { b.v.fase == Fase.ESPERA }; b.morto()
    }

    /** Perto do ponto já antes da vez dela: passar só um pouco não vale. O recado diz o que fazer, e não o que não dá para saber. */
    @Test fun `chegar ao ponto pode não bastar`() {
        val b = Banco(comLeitor = true); b.arma(); b.aparelho.sinal(0, 74, 70); assertTrue(b.controle.experimentar(0, Ponto(0, 100, 40, 300, 0))); b.fase(FaseLeitura.ESCUTA); b.aparelho.fazForca(0, true); val d = b.fim(7_000)
        assertEquals(Fim.TEMPO, d.fim); assertTrue("${d.leitura}", d.leitura!!.pico >= 100); assertEquals("O sinal chegou ao ponto, mas não o bastante. Relaxe bem antes e, na hora da força, segure um pouco mais.", d.recado)
    }

    /** Depois de três vezes seguidas. Se em alguma o sinal já foi até o ponto, um ponto mais baixo deixaria o repouso soltar a contração: "Mais fácil" não é conselho. */
    @Test fun `o conselho depois de três vezes`() {
        val facil = " Se preferir, use \"Mais fácil\", ou aprenda de novo."; val so = " Se preferir, aprenda de novo."; val p = Ponto(0, 100, 40, 300, 0)
        val b = Banco(comLeitor = true); b.arma()
        /** Uma janela que acaba pelo tempo, com o sinal indo até o ponto ou não. */
        fun vez(chega: Boolean, q: Ponto = p): Desfecho {
            b.aparelho.sinal(0, if (chega) 78 else 30, if (q.gatilho < 60) 20 else 63); assertTrue(b.controle.experimentar(0, q, 3)); b.fase(FaseLeitura.ESCUTA); b.aparelho.fazForca(0, true); val d = b.fim(4_000); b.aparelho.fazForca(0, false); b.anda(500)
            assertEquals("$chega: ${d.leitura}", Fim.TEMPO, d.fim); assertEquals("${d.leitura}", chega, d.leitura!!.pico >= q.gatilho); return d
        }
        /** Qualquer outro fim zera a conta. */
        fun zera() { assertTrue(b.controle.experimentar(0, p)); b.anda(200); assertTrue(b.controle.cancelar()); assertEquals(0, b.fim(300).semTempo) }
        for ((vezes, conselho) in listOf(listOf(false, false, false) to facil, listOf(true, false, false) to so, listOf(false, true, false) to so, listOf(false, false, true) to so)) {
            val r = vezes.map { vez(it).recado!! }; for (x in r.take(2)) assertFalse(x, "preferir" in x); assertTrue("$vezes: ${r[2]}", r[2].endsWith(conselho)); assertEquals("$vezes", conselho == facil, "Mais fácil" in r[2]); zera()
        }
        /* já no fim do ajuste, o botão está apagado */
        val baixo = Ponto(0, 46, 40, 300, 0); assertNull(baixo.maisFacil()); val r = List(3) { vez(false, baixo).recado!! }; assertTrue(r[2], r[2].endsWith(so)); assertFalse(r[2], "Mais fácil" in r[2])
    }

    /** O ponto de outra pessoa, ou o mesmo depois de um ajuste, começa a conta de novo. */
    @Test fun `a conta das vezes é de um ponto só`() {
        val b = Banco(comLeitor = true); b.arma(); val p = Ponto(0, 100, 40, 300, 0); fun vezes(q: Ponto): Int { assertTrue(b.controle.experimentar(0, q, 3)); return b.fim(9_000).semTempo }
        assertEquals(listOf(1, 2), List(2) { vezes(p) }); assertEquals("de outra pessoa", 1, vezes(p.copy(repouso = 41))); assertEquals("de volta", 1, vezes(p)); assertEquals(2, vezes(p)); assertEquals("mais fácil", 1, vezes(p.maisFacil()!!))
        b.inicia(); assertTrue(b.controle.porEsforco(true)); assertTrue(b.controle.escutar(0, p, 3)); assertEquals("na sessão também", 1, b.fim(9_000).semTempo); assertTrue(b.controle.escutar(0, p.maisDificil()!!, 3)); assertEquals(1, b.fim(9_000).semTempo)
    }

    /** O app pede e desiste no mesmo instante: a placa abre e fecha na mesma volta, e conta esse fim como os outros. */
    @Test fun `aberta e fechada na mesma volta também conta`() {
        val c = FicticioTest.Cru(comLeitor = true); c.abre(); c.anda(10_500); c.testa(); val d = porToque.bytes(); c.programa(d); c.arma(crc16(d)); c.anda(700)
        c.manda(Tipo.ESCUTAR, byteArrayOf(0, 0, 50, 0, 5)); c.manda(Tipo.ENSINAR, byteArrayOf(0)); c.anda(10); val l = c.leitura; assertNotNull("sem a mensagem, ninguém saberia que abriu", l); assertEquals(Triple(FaseLeitura.PARADO, Fim.CANCELADA, 1), Triple(l!!.fase, l.fim, l.numero)); var mais = 0; repeat(3000) { val antes = c.leitura; c.anda(1); if (c.leitura !== antes) mais++ }; assertTrue("e vai de novo por 3 s: $mais", mais in 13..16)
    }

    /** Como na placa: comece a leitura em que instante começar, LEITURA e ESTADO nunca saem a menos de 4 ms uma da outra. */
    @Test fun `a LEITURA sai longe do ESTADO`() {
        val c = FicticioTest.Cru(comLeitor = true); c.abre(); c.anda(10_500); c.testa(); val d = porToque.bytes(); c.programa(d); c.arma(crc16(d)); c.anda(700)
        var e = c.estado; var l = c.leitura; var doEstado = 0L; var daLeitura = 0L; var antes = Long.MAX_VALUE; var depois = Long.MAX_VALUE
        fun anda(ms: Int) = repeat(ms) {
            c.anda(1)
            if (c.estado !== e) { e = c.estado; doEstado = c.t; if (daLeitura > 0) antes = minOf(antes, doEstado - daLeitura) }
            if (c.leitura !== l) { l = c.leitura; daLeitura = c.t; depois = minOf(depois, daLeitura - doEstado) }
        }
        anda(300)
        for (i in 0L..49L) {                                    /* a primeira sai logo depois do ESTADO, e a segunda, 200 ms adiante, pouco antes do outro */
            while (c.t - doEstado != i) anda(1)
            c.manda(Tipo.ENSINAR, byteArrayOf(1)); anda(1000); assertEquals(Resultado.COMECOU, c.resposta); c.manda(Tipo.ENSINAR, byteArrayOf(0)); anda(10); assertEquals(Resultado.FEITO, c.resposta)
        }
        assertEquals("dela até o ESTADO seguinte, e desde o anterior", 4L to 4L, antes to depois)
    }

    /** Alguém no meio do caminho com a chave da sessão, para o que a placa de verdade não diz. Cada função devolve os dados que seguem, ou nulo para a mensagem sumir. */
    private class Meio(b: Banco) {
        private var sorteado = ByteArray(8); private var k = ByteArray(16)
        /** O que o app mandou. */ val ouviu = mutableListOf<Quadro>()
        var appDiz: (Quadro) -> ByteArray? = { it.dados }; var placaDiz: (Quadro) -> ByteArray? = { it.dados }
        init {
            b.doApp = { l -> passa(l, SENTIDO_APP) { q -> if (q.tipo == Tipo.OLA) sorteado = q.dados.copyOfRange(8, 16); ouviu += q; appDiz(q) } }
            b.daPlaca = { l -> passa(l, SENTIDO_APARELHO) { q -> if (q.tipo == Tipo.DESAFIO) k = cmac(b.segredo, byteArrayOf('S'.code.toByte()) + b.celular + sorteado + q.dados.copyOfRange(8, 16)); placaDiz(q) } }
        }
        private fun passa(l: ByteArray, sentido: Char, troca: (Quadro) -> ByteArray?): ByteArray? { var sai: ByteArray? = l; Linha.Leitor { q -> val d = troca(q); if (d !== q.dados) sai = d?.let { Linha.escreve(Quadro.monta(k, sentido, q.tipo, q.conta, it)) } }.recebe(l); return sai }
        /** Ordens de fechar uma janela: "soltar" em sessão, ou o fim do aprendizado. */
        val fechou get() = ouviu.count { (it.tipo == Tipo.DISPARAR || it.tipo == Tipo.ENSINAR) && it.dados.u8(4) == 0 }
    }

    @Test fun `fechar vai uma vez só quando nada se perde`() {
        val b = Banco(comLeitor = true); val m = Meio(b); b.arma(); assertTrue(b.controle.ensinar(0)); b.fase(FaseLeitura.DESCANSO); assertTrue(b.controle.cancelar()); assertEquals(Fim.CANCELADA, b.fim(300).fim); b.anda(2000); assertEquals(1, m.fechou)
        b.inicia(); assertTrue(b.controle.porEsforco(true)); assertTrue(b.controle.escutar(0, Ponto(0, 80, 40, 200, 0))); b.fase(FaseLeitura.ESCUTA); assertTrue(b.controle.cancelar()); assertEquals(Fim.CANCELADA, b.fim(300).fim); b.anda(2000); assertEquals(2, m.fechou); b.semAvisos()
    }

    /** O aparelho diz que lê, e ninguém pediu: nada começa, e o app manda fechar até ele dizer que fechou. */
    @Test fun `leitura que a pessoa não pediu fecha`() {
        for (emSessao in listOf(false, true)) {
            val b = Banco(comLeitor = true); val m = Meio(b); b.arma(); if (emSessao) { b.inicia(); assertTrue(b.controle.porEsforco(true)) }; assertEquals(0, m.fechou); m.placaDiz = { q -> if (q.tipo == Tipo.ESTADO) q.dados.copyOf().also { it[4] = (it[4].toInt() or 0x40).toByte() } else q.dados }
            b.ate(300) { b.v.sobra }; assertTrue(b.e.lendo); assertNull(b.v.janela); assertFalse(b.v.podeIniciar || b.v.podeEnsinar(0) || b.v.podeContrair(0) || b.v.podeEscutar(0)); assertTrue(b.v.podeParar); b.anda(2000); assertTrue("insiste, sem encher o rádio: ${m.fechou}", m.fechou in 5..8)
            m.placaDiz = { it.dados }; b.ate(300) { !b.v.sobra }; assertTrue(if (emSessao) b.v.podeContrair(0) && b.v.podeEscutar(0) else b.v.podeIniciar && b.v.podeEnsinar(0)); assertTrue(b.fins().isEmpty()); b.semAvisos()
        }
    }

    /** A placa recusou a janela, a pessoa já tinha desistido e a ordem de fechar se perdeu. Não há o que fechar: os botões voltam, e nada solta a contração que ela pede em seguida. */
    @Test fun `janela recusada não prende os botões`() {
        val b = Banco(comLeitor = true); val m = Meio(b); b.arma(); b.inicia(); assertTrue(b.controle.porEsforco(true)); var recusa: ByteArray? = null; val passa = b.daPlaca
        b.daPlaca = { l -> val s = passa(l); var guarda = false; if (s != null) Linha.Leitor { q -> guarda = q.tipo == Tipo.RESPOSTA && q.dados.u8(0) == Tipo.ESCUTAR }.recebe(s); if (guarda) { recusa = s; null } else s }
        m.appDiz = { q -> if (q.tipo == Tipo.ESCUTAR) q.dados.copyOf().also { it[6] = 0; it[7] = 0 } else null }      /* ponto zero: ela recusa. E o resto que o app mandar se perde */
        assertTrue(b.controle.escutar(0, Ponto(0, 80, 40, 200, 0))); while (recusa == null) b.aparelho.tique().also { b.t++ }; assertTrue(b.controle.cancelar()); b.controle.recebe(recusa!!); assertEquals(Evento.Negada(Ordem.ESCUTAR, Resultado.FAIXA, 0, null), b.eventos.last()); assertNull(b.v.janela)
        b.ate(1_200) { b.v.podeContrair(0) }; m.appDiz = { it.dados }; val n = m.fechou; assertTrue(b.controle.contrai(0)); b.anda(2500); assertTrue("a contração continua", b.e.canais[0].noTempoLigado); assertEquals(n, m.fechou)
    }

    @Test fun `celular que dormiu com a janela aberta`() {
        val b = Banco(comLeitor = true); b.arma(); b.inicia(); assertTrue(b.controle.porEsforco(true)); assertTrue(b.controle.escutar(0, Ponto(0, 80, 40, 200, 0), 20)); b.fase(FaseLeitura.ESCUTA); b.t += 8 * 3_600_000L
        b.aparelho.tique(); b.controle.tique(); b.reconecta(); assertEquals(Motivo.SEM_COMUNICACAO, b.e.motivo); assertNull(b.v.janela); assertFalse(b.v.porEsforco); assertEquals(listOf(Fim.CANCELADA), b.fins().map { it.fim }); b.morto()
    }

    /** Sem pedir o leitor, a demonstração é a de sempre: nada da leitura existe, nem na conversa. */
    @Test fun `demonstração sem leitor`() {
        val b = Banco(); b.arma(); val p = Ponto(0, 80, 40, 200, 0); fun nada() { b.v.run { assertFalse(temLeitor || podeEnsinar(0) || podeEscolherEsforco || podeEscutar(0) || podeCancelar || porEsforco || sobra || estado!!.lendo); assertNull(janela); assertNull(leitura); assertNull(desfecho); assertNull(ordemDaVez) } }
        nada(); assertFalse(b.controle.ensinar(0) || b.controle.experimentar(0, p) || b.controle.cancelar()); b.aparelho.fazForca(0, true); b.aparelho.leitorMudo(0, true); b.aparelho.sinal(0, 10, 20); b.inicia(); nada(); assertFalse(b.controle.porEsforco(true) || b.controle.escutar(0, p) || b.controle.cancelar()); assertTrue(b.controle.contrai(0)); b.anda(1000); nada(); assertNotNull(b.v.estado); b.semAvisos()
        val c = FicticioTest.Cru(); c.ativa(porToque.bytes()); assertEquals("como a T2: não conhece a ordem", Resultado.FORMATO, c.pede(Tipo.ENSINAR, 1)); assertEquals(Resultado.FORMATO, c.pede(Tipo.ESCUTAR, 1, 0, 50, 0, 5)); c.anda(3000); assertNull(c.leitura); assertFalse(c.estado!!.leitor || c.estado!!.lendo)
    }
}
