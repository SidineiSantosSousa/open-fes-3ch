package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Aprender o sinal e experimentar sem choque, antes de iniciar, com o programa de verdade da placa T3 e uma pessoa simulada que segue as ordens. */
class AprenderTest : ComPlaca() {
    private val doisCanais = umBotaoCada.copy(canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16), AjusteCanal(true, 16, botao = 1)))
    private fun Bancada.pronta(a: Ajustes = umBotaoCada) { testado(); armado(a) }
    /** Nenhum choque até aqui, e a placa continua armada, com corrente em zero. */
    private fun Bancada.semChoque() { assertEquals(listOf(0L, 0L, 0L), agora.pulsos.zip(antesDeArmar) { a, b -> a - b }); assertEquals(Fase.ARMADO, agora.fase); assertEquals(listOf(0, 0, 0), agora.alvo) }
    private var antesDeArmar = listOf(0L, 0L, 0L)
    private fun Bancada.marca() { antesDeArmar = agora.pulsos }

    @Test fun `aprende com um canal e o ponto serve`() = bancadaT3 {
        pronta(); marca(); obedece(0, 120); assertTrue(vista.temLeitor); assertTrue(vista.podeEnsinar(0)); assertFalse("a escolha do modo é da sessão", vista.podeEscolherEsforco); assertFalse("não há terceiro botão", vista.podeEnsinar(2))
        assertTrue(ensinar(0)); assertEquals(Janela(Pedido.APRENDER, 0, listOf(0)), vista.janela); assertEquals("Espere", vista.ordemDaVez); assertTrue(vista.podeParar); assertTrue(vista.podeCancelar)
        ate(300, "a placa responder") { agora.musculo!!.ocupado && vista.livre }; assertFalse("aprendendo não inicia", vista.podeIniciar); assertFalse(iniciar()); for (b in 0..1) { assertFalse("um pedido por vez", ensinar(b)); assertFalse(experimentar(b, ponto(b))) }
        /* a pessoa vê as ordens certas, na ordem certa, com os segundos descendo */
        val ordens = mutableListOf<String>(); var segundos = 99; var maior = 0f; val t0 = t; var acabou: Desfecho? = null
        while (acabou == null) {
            passo(); acabou = ultimo<Evento.Acabou>()?.como; val o = vista.ordemDaVez ?: continue; if (t - t0 > 60_000) falha("não acaba")
            if (o != ordens.lastOrNull()) { ordens += o; segundos = 99 }; vista.leitura?.segundos?.let { assertTrue("$o: $it depois de $segundos", it <= segundos && it in 1..6); segundos = it }; maior = maxOf(maior, vista.barra)
        }
        assertEquals(listOf("Espere", "Relaxe", "Faça força, esforço 1 de 3", "Relaxe", "Faça força, esforço 2 de 3", "Relaxe", "Faça força, esforço 3 de 3"), ordens); assertTrue("${t - t0} ms", t - t0 in 31_000..33_000); assertTrue("$maior", maior in .5f..1f)
        assertEquals(Fim.APRENDEU, acabou.fim); assertEquals(acabou, vista.desfecho); assertNull(vista.janela); semChoque(); val p = acabou.ponto(1234)!!
        assertTrue("$p", p.vale && p.canal == 0 && p.quando == 1234L && p.repouso in 9..40 && p.esforco in 95..155 && p.gatilho in 30..80); assertTrue(acabou.recado!!, Regex("Aprendi\\. O esforço deu \\d+,\\d vezes o repouso\\. Canal lido: 1\\.").matches(acabou.recado!!))
        anda(4000); assertEquals("um fim, uma vez", 1, fins().size); assertEquals("o recado fica", acabou, vista.desfecho)
        /* o ponto vale na prova, antes de iniciar, e na sessão */
        assertTrue(experimentar(0, p)); fase(FaseLeitura.ESCUTA); assertEquals("Faça força", vista.ordemDaVez); forca(0, 120); val d = fim(900); assertEquals(Fim.BASTOU, d.fim); assertFalse(d.contraiu); assertEquals("Passou do ponto. Com a sessão ligada, isso começaria a contração.", d.recado); forca(0, 0); anda(1000); semChoque()
        check(iniciar()); ate(600, "ativo") { vista.fase == Fase.ATIVO && vista.livre }; assertNull("o recado de antes sai", vista.desfecho); assertFalse(ensinar(0)); assertFalse(experimentar(0, p)); check(porEsforco(true)); assertTrue(escutar(0, p)); fase(FaseLeitura.ESCUTA); forca(0, 120); assertTrue(fim(900).contraiu)
    }

    @Test fun `com dois canais lê os dois e escolhe o melhor`() {
        for (melhor in 0..1) bancadaT3 {
            pronta(doisCanais); obedece(melhor, 200); obedece(1 - melhor, 60); obedece(2, 900); assertTrue(ensinar(0)); assertEquals(listOf(0, 1), vista.janela!!.canais); fase(FaseLeitura.ESFORCO, 9000); assertEquals("os canais do botão, e só eles", 0b11, vista.leitura!!.quais)
            anda(3000); assertTrue("a barra segue o mais forte: ${vista.nivel}", vista.nivel!! in 150..260); val d = fim(); val l = d.leitura!!; assertEquals(listOf(Qualidade.BOM, Qualidade.BOM, Qualidade.NADA), l.canais.map { it.qualidade }); assertEquals(melhor, d.ponto(0)!!.canal); assertTrue(d.recado!!.endsWith("Canal lido: ${melhor + 1}."))
        }
        /* um dos dois não serve: o outro basta */
        bancadaT3 { pronta(doisCanais); obedece(0, 200); obedece(1, 200); placa.manda("ohms 1 0"); assertTrue(ensinar(0)); val d = fim(); assertEquals(Fim.APRENDEU, d.fim); assertEquals(Qualidade.REDE, d.leitura!!.canais[0].qualidade); assertEquals(1, d.ponto(0)!!.canal) }
    }

    @Test fun `não aprende com sinal fraco fio solto ou leitor mudo`() {
        val casos = listOf<Triple<String, Qualidade, Bancada.() -> Unit>>(Triple("parado", Qualidade.FRACO) {}, Triple("esforço igual ao repouso", Qualidade.FRACO) { repouso(0, 40); obedece(0, 30) },
            Triple("fio solto", Qualidade.REDE) { obedece(0, 200); placa.manda("ohms 1 0") }, Triple("interferência", Qualidade.REDE) { obedece(0, 200); placa.manda("rede 1 260") }, Triple("leitor mudo", Qualidade.MUDO) { obedece(0, 200); placa.manda("leitor 1 0") }, Triple("sinal grande demais", Qualidade.ESCALA) { obedece(0, 12_000) })
        for ((nome, qualidade, faz) in casos) bancadaT3 {
            pronta(); marca(); faz(); assertTrue(ensinar(0)); val t0 = t; val d = fim(); assertEquals(nome, Fim.NAO_APRENDEU, d.fim); assertEquals(nome, qualidade, d.leitura!!.canais[0].qualidade); assertNull(nome, d.ponto(0)); assertTrue(d.recado, d.recado!!.startsWith("Não aprendi. Canal 1: "))
            if (qualidade == Qualidade.REDE || qualidade == Qualidade.MUDO) assertTrue("$nome: sem sinal não adianta continuar, ${t - t0} ms", t - t0 < 6000); semChoque(); anda(4000); assertEquals(1, fins().size); assertTrue("pode tentar de novo", vista.podeEnsinar(0)); assertTrue("ou seguir por toque", vista.podeIniciar)
        }
        /* o canal que serve é dito, e o que não serve também */
        bancadaT3 { pronta(doisCanais); placa.manda("ohms 1 0"); assertTrue(ensinar(0)); val r = fim().recado!!; assertEquals("Não aprendi. Canal 1: interferência demais, ou eletrodo solto. Canal 2: o esforço foi fraco ou curto demais. Pare tudo, confira os três eletrodos do canal e tente de novo.", r) }
    }

    /** O músculo que demora a soltar: o descanso espera, e a tela diz por quê. */
    @Test fun `o descanso espera o músculo soltar`() = bancadaT3 {
        pronta(); assertTrue(ensinar(0)); fase(FaseLeitura.ESFORCO); forca(0, 150); fase(FaseLeitura.DESCANSO); ate(5500, "passar dos 5 s") { vista.leitura!!.faltaDs == 0 }; assertEquals("Relaxe até o sinal baixar", vista.ordemDaVez); assertNull(vista.leitura!!.segundos)
        anda(1500); assertEquals("Relaxe até o sinal baixar", vista.ordemDaVez); forca(0, 0); ate(3500, "seguir quando ele solta") { vista.leitura?.vez == 2 }; assertEquals("Faça força, esforço 2 de 3", vista.ordemDaVez)
    }

    private val momentos = listOf(FaseLeitura.PREPARA to 0, FaseLeitura.DESCANSO to 0, FaseLeitura.ESFORCO to 1, FaseLeitura.DESCANSO to 1, FaseLeitura.ESFORCO to 3)
    private fun Bancada.ateMomento(m: Pair<FaseLeitura, Int>) = ate(32_000, "$m") { vista.leitura?.let { it.fase == m.first && it.vez == m.second } == true }

    @Test fun `cancelar o aprendizado em cada fase`() {
        for (m in momentos) bancadaT3 {
            pronta(); marca(); obedece(0, 120); assertTrue(ensinar(0)); ateMomento(m); assertTrue(cancelar()); assertTrue(vista.janela!!.fechando); ate(80, "a placa fechar") { !agora.musculo!!.ocupado }
            val d = fim(300); assertEquals("$m", Fim.CANCELADA, d.fim); assertNull(d.recado); assertNull(d.ponto(0)); assertNull(vista.janela); anda(4000); assertEquals(listOf(Fim.CANCELADA), fins()); semChoque(); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
            assertTrue("vale tentar de novo", ensinar(1)); ate(300, "começar") { agora.musculo!!.ocupado }; check(cancelar()); fim(300); check(iniciar()); ate(600, "ativo") { vista.fase == Fase.ATIVO }
        }
    }

    @Test fun `parar o aprendizado em cada fase`() {
        for (m in momentos) bancadaT3 {
            pronta(); obedece(0, 120); assertTrue(ensinar(0)); ateMomento(m); assertTrue(vista.podeParar); assertTrue(parar()); assertNull(vista.janela); assertEquals(listOf(Fim.CANCELADA), fins()); ate(80, "cortar") { !agora.ilhas }
            ate(500, "confirmar") { vista.parada == Parada.NENHUMA && vista.fase == Fase.ESPERA }; desligada(8000); assertFalse(agora.musculo!!.ocupado); assertEquals("nada recomeça", 1, fins().size); assertNull(vista.janela)
        }
    }

    @Test fun `queda botão da caixa e falha durante o aprendizado`() {
        for ((nome, faz) in listOf<Pair<String, Bancada.() -> Unit>>("queda" to { cai() }, "parada da caixa" to { placa.manda("parada 1") }, "falha" to { placa.manda("defeito apaga_saude 1 2") }, "rádio mudo" to { cortaIda = true; cortaVolta = true })) bancadaT3 {
            pronta(); obedece(0, 120); assertTrue(ensinar(0)); ateMomento(FaseLeitura.ESFORCO to 1); faz(); ate(2500, "desligar, $nome") { !agora.ilhas }; ate(3000, "a tela saber, $nome") { vista.janela == null }; assertEquals(nome, listOf(Fim.CANCELADA), fins()); assertNull(ultimo<Evento.Acabou>()!!.como.ponto(0))
            cortaIda = false; cortaVolta = false; desligada(5000); assertFalse(agora.musculo!!.ocupado)
        }
        /* só o sinal do músculo chega: sozinho ele não segura a sessão */
        bancadaT3 { pronta(); obedece(0, 120); assertTrue(ensinar(0)); ateMomento(FaseLeitura.DESCANSO to 0); soChega { it.tipo == Tipo.LEITURA }; ate(2000, "a placa parar") { !agora.ilhas }; assertEquals(Motivo.SEM_COMUNICACAO, agora.motivo) }
    }

    /** O prazo de armado sem uso não corre durante o aprendizado, e volta inteiro depois. */
    @Test fun `aprender não gasta o prazo de armado`() = bancadaT3 {
        pronta(); obedece(0, 120); obedece(1, 120); anda(50_000); for (b in 0..1) { assertTrue(ensinar(b)); assertEquals(Fim.APRENDEU, fim().fim); anda(20_000) }; assertEquals(Fase.ARMADO, vista.fase); ate(41_000, "desarmar") { vista.fase == Fase.ESPERA }; assertEquals(Motivo.ARMADO_SEM_USO, vista.estado!!.motivo)
    }

    /* ---- experimentar sem choque ---- */

    @Test fun `experimentar acaba como a janela da sessão e nunca dá choque`() = bancadaT3 {
        pronta(); marca(); val p = ponto(); assertTrue(experimentar(0, p, 3)); assertEquals(Janela(Pedido.EXPERIMENTAR, 0, listOf(0), 50), vista.janela); assertFalse(vista.podeIniciar); val t = fim(); assertEquals(Fim.TEMPO, t.fim); assertEquals(1, t.semTempo); assertTrue(t.recado!!.startsWith("O tempo acabou. O sinal chegou a "))
        forca(0, 120); assertTrue(experimentar(0, p)); assertEquals(Fim.NAO_RELAXOU, fim().fim); forca(0, 0); for (f in listOf(FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA)) { assertTrue(experimentar(0, p)); fase(f); assertTrue(cancelar()); assertEquals("$f", Fim.CANCELADA, fim(300).fim) }
        assertTrue(experimentar(1, ponto(1))); fase(FaseLeitura.ESCUTA); forca(1, 120); val d = fim(900); assertEquals(Fim.BASTOU, d.fim); assertFalse(d.contraiu); anda(3000); semChoque(); assertEquals(0, porEsforco); assertEquals(listOf(0, 0, 0), vista.contracoes); assertFalse(vista.podeSoltar)
        assertFalse(experimentar(0, ponto(1))); assertFalse(experimentar(0, p, 2)); assertFalse(experimentar(0, p.copy(gatilho = 9))); assertNull(vista.janela); assertNotNull("um pedido que não vale não apaga o recado", vista.desfecho); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
    }
}
