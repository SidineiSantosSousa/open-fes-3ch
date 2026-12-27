package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A leitura do músculo com mensagens que se perdem, se repetem ou atrasam no rádio. Um fim conta uma vez, e nenhum pedido vai de novo sozinho. */
class LeituraPerdaTest : ComPlaca() {
    private fun Bancada.escutando(segundos: Int = 5) { esforco(); assertTrue(escutar(0, ponto(), segundos)); fase(FaseLeitura.ESCUTA) }
    /** Um sinal de vida acabou de sair: o furo que vem cabe no 1,5 s da placa. */
    private fun Bancada.folga() { val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(ida + 25) }
    private fun Bancada.semAvisos() = assertTrue("$eventos", eventos.none { it is Evento.SemResposta || it is Evento.Negada })

    /** O resultado vem repetido por 3 s: basta uma mensagem chegar. */
    @Test fun `o resultado que se perde chega na repetição`() {
        for (furo in listOf(400, 1500, 2600)) {
            bancadaT3 { escutando(3); semLeitura(); ate(4000, "a placa acabar") { !agora.musculo!!.ocupado }; anda(furo); assertTrue(fins().isEmpty()); assertNotNull("a tela espera o resultado", vista.janela); assertEquals("Espere", vista.ordemDaVez); desvia = null; assertEquals("$furo ms", Fim.TEMPO, fim(500).fim); anda(4000); assertEquals(1, fins().size); semAvisos() }
            bancadaT3 { testado(); armado(umBotaoCada); obedece(0, 120); assertTrue(ensinar(0)); ate(33_000, "o último esforço") { vista.leitura?.vez == 3 }; semLeitura(); ate(6000, "a placa acabar") { !agora.musculo!!.ocupado }; anda(furo); desvia = null; val d = fim(500); assertEquals("$furo ms", Fim.APRENDEU, d.fim); assertNotNull(d.ponto(0)); anda(4000); assertEquals(1, fins().size) }
        }
        /* a contração o ESTADO também conta, e antes da repetição: vale uma vez */
        for (furo in listOf(60, 260, 800, 2000)) bancadaT3 {
            escutando(); semLeitura(); forca(0, 120); ate(900, "disparar") { agora.puxa(0) }; anda(furo); desvia = null; anda(3500); assertEquals("$furo ms", listOf(Fim.BASTOU), fins()); assertEquals(listOf(1, 0, 0), vista.contracoes); assertEquals(1, porEsforco); semAvisos()
        }
    }

    @Test fun `sem mensagem nenhuma do resultado a tela diz que não soube`() {
        bancadaT3 { escutando(3); semLeitura(); anda(1100); assertNull("mais de 1 s não vale", vista.leitura); assertEquals("Espere", vista.ordemDaVez); assertEquals(0f, vista.barra, 0f); assertNull(vista.nivel); assertTrue(vista.podeCancelar); val d = fim(6500); assertEquals(Fim.DESCONHECIDO, d.fim); assertNull(d.leitura); assertTrue(d.recado!!.contains("não soube o resultado")); desvia = null; anda(4000); assertEquals(1, fins().size); assertTrue("e a pessoa pode pedir outra", escutar(0, ponto())); fase(FaseLeitura.ESCUTA) }
        /* o esforço que solta a contração é o único fim que o ESTADO também conta */
        bancadaT3 { escutando(); semLeitura(); forca(0, 120); val d = fim(1500); assertEquals(Fim.BASTOU, d.fim); assertTrue(d.contraiu); assertNull(d.leitura); assertEquals("Esforço percebido. Pode soltar a força.", d.recado); assertTrue(vista.contraindo(0)); assertTrue(vista.podeSoltar); assertEquals(listOf(1, 0, 0), vista.contracoes); semAvisos() }
        /* e na prova sem choque, ou no aprendizado, nem ele */
        bancadaT3 { testado(); armado(umBotaoCada); assertTrue(experimentar(0, ponto())); fase(FaseLeitura.ESCUTA); semLeitura(); forca(0, 120); assertEquals(Fim.DESCONHECIDO, fim(6000).fim); assertTrue(vista.podeIniciar) }
        bancadaT3 { testado(); armado(umBotaoCada); obedece(0, 120); assertTrue(ensinar(0)); ate(33_000, "o último esforço") { vista.leitura?.vez == 3 }; semLeitura(); val d = fim(12_000); assertEquals(Fim.DESCONHECIDO, d.fim); assertNull("nada para guardar", d.ponto(0)) }
        /* desistir enquanto a tela ainda espera o resultado */
        bancadaT3 { escutando(3); semLeitura(); ate(4000, "a placa acabar") { !agora.musculo!!.ocupado }; anda(500); assertTrue(cancelar()); assertEquals(Fim.CANCELADA, fim(500).fim); assertTrue(vista.podeEscutar(0)); desvia = null; anda(4000); assertEquals(1, fins().size); semAvisos() }
    }

    @Test fun `mensagens repetidas e fora de ordem não contam outro fim`() = bancadaT3 {
        escutando(); forca(0, 120); assertTrue(fim(900).contraiu); anda(600); val antes = vista; val n = eventos.size
        for (l in ouvidas + ouvidas.reversed()) controle.recebe(l); assertEquals(antes, vista); assertEquals(n, eventos.size); forca(0, 0); ate(14_000, "descansar") { vista.podeEscutar(0) }
        /* o mesmo com outra janela já aberta: o fim da primeira não acaba a segunda */
        assertTrue(escutar(0, ponto())); fase(FaseLeitura.ESCUTA); val aberta = vista; for (l in ouvidas + ouvidas.reversed()) controle.recebe(l); assertEquals(aberta, vista); forca(0, 120); assertTrue(fim(900).contraiu); assertEquals(2, fins().size); assertEquals(2, porEsforco)
    }

    /** Numa janela inteira, nada do que já se ouviu muda a tela: a fase não volta atrás. */
    @Test fun `repetir o que já se ouviu nunca muda a tela`() = bancadaT3 {
        esforco(); assertTrue(escutar(0, ponto(), 3)); var n = 0
        while (fins().isEmpty()) { do anda(20) while (chegando > 0); val antes = vista; val e = eventos.size; for (l in ouvidas.reversed()) controle.recebe(l); assertEquals("aos $t ms", antes, vista); assertEquals(e, eventos.size); assertTrue(n++ < 400) }
        assertEquals(listOf(Fim.TEMPO), fins()); assertTrue(n > 100)
    }

    /** A placa repete o fim da janela anterior por 3 s, também depois de a pessoa já ter pedido outra. */
    @Test fun `o fim repetido de antes não acaba a janela nova`() {
        for (meio in listOf(15, 100, 250)) for (cancela in listOf(false, true)) bancadaT3(meio, meio) {
            esforco(); assertTrue(escutar(0, ponto(), 3)); fase(FaseLeitura.ESCUTA); if (cancela) assertTrue(cancelar()); assertEquals(if (cancela) Fim.CANCELADA else Fim.TEMPO, fim().fim); assertTrue("logo em seguida", escutar(0, ponto(), 3)); val j = vista.janela
            repeat((2 * meio + 60) / 5) { passo(); assertEquals("$meio ms em cada sentido", 1, fins().size); assertEquals(j, vista.janela) }; fase(FaseLeitura.ESCUTA); forca(0, 120); assertTrue(fim(1500).contraiu); assertEquals(2, fins().size); semAvisos()
        }
    }

    /** A resposta se perde e a janela abriu: o sinal do músculo, ou o ESTADO, conta que abriu. */
    @Test fun `a resposta que se perde não perde a janela`() {
        for (soEstado in listOf(false, true)) bancadaT3 {
            esforco(); soChega { it.tipo == Tipo.ESTADO || it.tipo == Tipo.LEITURA && !soEstado }; assertTrue(escutar(0, ponto())); anda(2500); assertNotNull(vista.janela); assertNull(vista.esperando); assertEquals(if (soEstado) "Espere" else "Faça força", vista.ordemDaVez); assertTrue(vista.podeCancelar); forca(0, 120); assertTrue(fim(1500).contraiu); desvia = null; anda(4000); assertEquals(1, fins().size); semAvisos()
        }
        bancadaT3 { testado(); armado(umBotaoCada); obedece(0, 120); semResposta(); assertTrue(ensinar(0)); val d = fim(); assertEquals(Fim.APRENDEU, d.fim); assertNotNull(d.ponto(0)); semAvisos() }
        /* com um fio solto a placa aceita e fecha logo: só o ESTADO conta que ela abriu e que acabou */
        bancadaT3 { esforco(); placa.manda("ohms 1 0"); soChega { it.tipo == Tipo.ESTADO }; assertTrue(escutar(0, ponto())); ate(6000, "acabar") { vista.janela == null }; assertEquals(0, porEsforco); assertEquals(listOf(Fim.DESCONHECIDO), fins()) }
    }

    /** Uma recusa de verdade: alguém aperta a parada da caixa com o pedido ainda no rádio, e a placa já não está em sessão quando ele chega. Ouvida ou perdida, a recusa não prende a tela. Sozinha, sem o ESTADO que conta a parada, ela basta. */
    @Test fun `a recusa não prende a tela`() {
        for (pedido in Pedido.entries) for (como in listOf("ouvida", "perdida", "sozinha")) bancadaT3(150, 150) {
            if (pedido == Pedido.ESCUTAR) esforco() else { testado(); armado(umBotaoCada) }; val tipo = if (pedido == Pedido.APRENDER) Tipo.ENSINAR else Tipo.ESCUTAR; val respostas = mutableListOf<Resultado>(); val caso = "$pedido, recusa $como"
            soChega { q -> val dela = q.tipo == Tipo.RESPOSTA && q.dados.u8(0) == tipo; if (dela) respostas += Resultado.de(q.dados.u8(1)); if (dela) como != "perdida" else como != "sozinha" || q.tipo != Tipo.ESTADO }
            placa.manda("parada 1"); assertTrue(when (pedido) { Pedido.APRENDER -> ensinar(0); Pedido.EXPERIMENTAR -> experimentar(0, ponto()); Pedido.ESCUTAR -> escutar(0, ponto()) })
            ate(700, "a janela sumir, $caso") { vista.janela == null && !vista.sobra && vista.esperando == null }; if (como == "sozinha") { assertEquals(caso, Resultado.ESTADO, ultimo<Evento.Negada>()!!.resultado); desvia = null }
            anda(3000); assertEquals("a placa recusou mesmo", listOf(Resultado.ESTADO), respostas.distinct())
            assertNull(caso, vista.janela); assertFalse(caso, vista.sobra); assertEquals(caso, Fase.ESPERA, vista.fase); assertEquals(0, porEsforco); assertTrue("$caso: $eventos", fins().size + eventos.count { it is Evento.Negada } == 1); assertTrue("$caso: $eventos", eventos.none { it is Evento.SemResposta })
        }
    }

    /** O pedido que se perde vira aviso, e não vai de novo: só outro toque abre outra janela. */
    @Test fun `o pedido que se perde não vai de novo`() {
        for (pedido in Pedido.entries) for (furo in listOf(60, 400)) bancadaT3 {
            if (pedido == Pedido.ESCUTAR) esforco() else { testado(); armado(umBotaoCada) }; folga(); cortaIda = true; daqui(furo) { cortaIda = false }; val ordem = when (pedido) { Pedido.APRENDER -> { assertTrue(ensinar(0)); Ordem.ENSINAR }; Pedido.EXPERIMENTAR -> { assertTrue(experimentar(0, ponto())); Ordem.EXPERIMENTAR }; Pedido.ESCUTAR -> { assertTrue(escutar(0, ponto())); Ordem.ESCUTAR } }
            assertEquals(ordem, vista.esperando); ate(1300, "avisar") { eventos.any { it is Evento.SemResposta } }; assertEquals(listOf<Evento>(Evento.SemResposta(ordem)), eventos.filter { it is Evento.SemResposta }); assertNull(vista.janela); assertTrue("até a placa confirmar que não abriu nada, espera", vista.sobra); assertFalse(vista.podeEnsinar(0) || vista.podeEscutar(0) || vista.podeIniciar)
            ate(500, "confirmar") { !vista.sobra }; forca(0, 120); anda(5000); assertFalse(agora.musculo!!.ocupado); assertEquals(0, porEsforco); assertTrue("nem fim, porque não houve janela", fins().isEmpty()); assertEquals(1, eventos.count { it is Evento.SemResposta }); assertTrue(if (pedido == Pedido.ESCUTAR) vista.podeEscutar(0) else vista.podeEnsinar(0) && vista.podeIniciar)
        }
    }

    /** O pedido atrasa, o app já avisou que ficou sem resposta, e só então a placa abre: a janela que a pessoa não vê fecha logo. */
    @Test fun `o pedido que chega tarde não fica aberto`() {
        for (atraso in listOf(1020, 1200, 1400)) bancadaT3 {
            esforco(); folga(); val saiu = t; ida = atraso; assertTrue(escutar(0, ponto(), 20)); anda(10); ida = 15; ate(1300, "avisar") { eventos.any { it == Evento.SemResposta(Ordem.ESCUTAR) } }; assertNull(vista.janela); assertTrue(vista.sobra)
            forca(0, 120); ate(1500, "a placa abrir ou recusar, e fechar") { !vista.sobra }; assertTrue("antes de o pedido chegar lá, nada vale", t - saiu > atraso); assertFalse(agora.musculo!!.ocupado); anda(4000); assertEquals("$atraso ms", 0, porEsforco); assertFalse(agora.musculo!!.ocupado); assertTrue(fins().isEmpty()); assertTrue(vista.podeEscutar(0)); assertEquals(1, eventos.count { it is Evento.SemResposta })
        }
    }

    /** Uma parada, uma falha e o fim da sessão o ESTADO conta sozinho: a janela acaba na hora, e não vira "não soube". */
    @Test fun `parada sem o sinal do músculo acaba a janela na hora`() {
        for ((oque, motivo) in listOf("parada 1" to Motivo.PARADA_FISICA, "defeito apaga_saude 1 1" to null)) {
            bancadaT3 { escutando(20); semLeitura(); placa.manda(oque); val d = fim(700); assertEquals(oque, Fim.CANCELADA, d.fim); assertNull(d.recado); assertFalse(vista.fase == Fase.ATIVO); if (motivo != null) assertEquals(motivo, vista.estado!!.motivo); assertFalse(vista.porEsforco); anda(4000); assertEquals(1, fins().size) }
            bancadaT3 { testado(); armado(umBotaoCada); assertTrue(ensinar(0)); fase(FaseLeitura.DESCANSO); semLeitura(); placa.manda(oque); assertEquals(oque, Fim.CANCELADA, fim(700).fim); anda(4000); assertEquals(1, fins().size) }
        }
        bancadaT3 { esforco(umBotaoCada.copy(sessao = 1)); ate(62_000, "perto do fim") { vista.estado!!.restaS <= 3 }; semLeitura(); assertTrue(escutar(0, ponto(), 20)); assertEquals(Fim.CANCELADA, fim(5000).fim); ate(1500, "acabar") { vista.fase == Fase.ESPERA }; assertEquals(Motivo.FIM_SESSAO, vista.estado!!.motivo) }
    }

    /** Cancelar que se perde vai de novo até a placa confirmar. Se o esforço chegou antes, a contração solta. */
    @Test fun `cancelar que se perde vai de novo`() {
        /* mais de 1 s só na ida: na volta, a placa ficaria sem prova de que o app a ouve, e pararia */
        for ((furo, avisos) in listOf(60 to 0, 250 to 0, 700 to 0, 1060 to 1)) for (volta in listOf(false, true).take(if (furo > 1000) 1 else 2)) bancadaT3 {
            escutando(20); folga(); if (volta) cortaVolta = true else cortaIda = true; assertTrue(cancelar()); repeat(furo / 5) { passo(); assertNull("cancelada, não volta a mostrar a fase", vista.leitura); assertEquals("Espere", vista.ordemDaVez) }; assertEquals("$furo ms", !volta, agora.musculo!!.ocupado); assertTrue(vista.janela!!.fechando); cortaIda = false; cortaVolta = false; ate(400, "fechar, $furo ms") { !agora.musculo!!.ocupado }
            assertEquals(Fim.CANCELADA, fim(600).fim); assertTrue("$furo ms, ${eventos.filter { it is Evento.SemResposta }}", eventos.count { it is Evento.SemResposta } <= avisos); forca(0, 120); anda(4000); assertEquals(0, porEsforco); assertEquals(1, fins().size); assertTrue("o toque vale", contrai(0)); anda(2000); assertTrue("e a ordem de cancelar não volta para soltá-lo", agora.puxa(0))
        }
        for (furo in listOf(300, 700)) bancadaT3 {
            escutando(20); folga(); cortaIda = true; assertTrue(cancelar()); forca(0, 200); ate(furo, "o esforço passar") { agora.puxa(0) }; anda(furo / 2); cortaIda = false; assertTrue("contou como contração", ultimo<Evento.Acabou>()!!.como.contraiu); ate(1800, "soltar") { !agora.puxa(0) }; assertEquals(listOf(1, 0, 0), vista.contracoes); anda(8000); assertEquals(1, porEsforco); assertEquals(1, fins().size)
        }
    }

    /** Mudo dos dois lados por quase 1 s, em qualquer ponto da janela: o que a placa fez nesse tempo aparece na volta, uma vez. */
    @Test fun `furo dos dois lados no meio da janela`() {
        for (esforco in listOf(false, true)) for (furo in listOf(300, 650)) for (quando in listOf(0, 700, 1500)) bancadaT3 {
            esforco(); folga(); assertTrue(escutar(0, ponto(), 3)); anda(60 + quando); cortaIda = true; cortaVolta = true; if (esforco && quando == 1500) forca(0, 120); anda(furo); cortaIda = false; cortaVolta = false; if (esforco) { ate(3000, "a vez dela") { agora.musculo!!.fase == FaseLeitura.ESCUTA || porEsforco > 0 }; forca(0, 120) }
            ate(9000, "acabar") { fins().isNotEmpty() }; anda(3500); assertEquals("esforço $esforco, furo de $furo ms aos $quando", listOf(if (esforco) Fim.BASTOU else Fim.TEMPO), fins()); assertEquals(if (esforco) 1 else 0, porEsforco); assertEquals(Fase.ATIVO, vista.fase)
        }
    }
}
