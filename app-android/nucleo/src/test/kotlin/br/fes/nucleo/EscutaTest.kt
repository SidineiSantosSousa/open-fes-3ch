package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A janela de escuta, com o programa de verdade da placa T3: um toque, uma janela, no máximo uma contração. As regras permanentes estão em Bancada.confere. */
class EscutaTest : ComPlaca() {
    /** Corrente nos dois canais, com um toque em cada um, e os dois já descansados. */
    private fun Bancada.comCorrente(v: Int = 500) {
        testado(); ativo(0, umBotaoCada)
        for (c in 0..1) { ate(12_000, "poder contrair") { vista.podeContrair(c) && (0 until CANAIS).none(vista::contraindo) }; check(contrai(c)); ate(900, "contrair") { vista.podeSubir(c) }; arrasta(c, v); ate(6000, "$v no canal ${c + 1}") { vista.corrente[c] == v } }
        ate(12_000, "descansar") { vista.podeContrair(0) && vista.podeContrair(1) }
    }

    @Test fun `o esforço solta uma contração e só uma`() = bancadaT3 {
        comCorrente(); assertTrue(vista.temLeitor); assertTrue(vista.podeEscolherEsforco); assertFalse("toda sessão começa por toque", vista.porEsforco); assertFalse(vista.podeEscutar(0)); assertFalse(escutar(0, ponto()))
        check(porEsforco(true)); assertTrue(vista.podeEscutar(0)); assertTrue("o toque continua valendo", vista.podeContrair(0)); val antes = vista.corrente; val alvo = agora.alvo; val feitas = vista.contracoes[0]; val n = eventos.size
        assertTrue(escutar(0, ponto())); assertEquals("a tela responde já no toque", Janela(Pedido.ESCUTAR, 0, listOf(0), 50), vista.janela); assertEquals("Espere", vista.ordemDaVez)
        fase(FaseLeitura.PREPARA, 300); fase(FaseLeitura.RELAXA, 800); assertEquals("Relaxe", vista.ordemDaVez); assertNull(vista.leitura!!.segundos)
        fase(FaseLeitura.ESCUTA, 800); assertEquals("Faça força", vista.ordemDaVez); assertEquals(5, vista.leitura!!.segundos); assertTrue(vista.podeCancelar)
        for (b in 0..1) { assertFalse("uma janela por vez", vista.podeEscutar(b)); assertFalse(vista.podeContrair(b)); assertFalse(escutar(b, ponto(b))); assertFalse(contrai(b)) }; assertFalse(vista.podeSoltar)
        anda(2500); assertEquals("sem esforço, sem choque", feitas, vista.contracoes[0]); assertTrue("a barra parada fica baixa: ${vista.barra}", vista.barra in .1f..0.4f); assertTrue(vista.leitura!!.segundos!! in 2..3)
        forca(0, 120); val d = fim(900); assertEquals(Fim.BASTOU, d.fim); assertTrue(d.contraiu); assertEquals("Esforço percebido. Pode soltar a força.", d.recado); assertTrue("${d.leitura}", d.leitura!!.levouDs in 25..34 && d.leitura.pico >= 50); assertEquals(d, vista.desfecho)
        assertNull(vista.janela); assertTrue("dá para soltar logo", vista.podeSoltar); ate(300, "contrair") { agora.puxa(0) }; assertFalse("só o canal do botão", agora.puxa(1)); assertEquals(feitas + 1, vista.contracoes[0])
        /* a força continua, e nada abre outra janela nem repete a contração */
        anda(25_000); assertEquals(1, porEsforco); assertEquals("uma contração de 6 s", feitas + 1, vista.contracoes[0]); assertEquals(FaseLeitura.PARADO, agora.musculo!!.fase); assertEquals("o esforço não muda a corrente", antes, vista.corrente); assertEquals(alvo, agora.alvo)
        assertEquals("um fim, uma vez", listOf<Evento>(Evento.Acabou(d)), eventos.drop(n)); assertTrue("o modo fica até o fim da sessão", vista.porEsforco)
        /* outro toque, outra janela. Com o músculo ainda tenso ela não solta nada */
        assertTrue(escutar(0, ponto())); assertNull("o recado de antes sai", vista.desfecho); anda(3000); assertEquals("Relaxe", vista.ordemDaVez); forca(0, 0); fase(FaseLeitura.ESCUTA); forca(0, 120); assertTrue(fim(900).contraiu); anda(1000); assertEquals(2, porEsforco)
        assertTrue(solta()); ate(1500, "soltar") { !agora.puxa(0) }; forca(0, 0)
    }

    @Test fun `por esforço contrai os canais do botão e lê um só`() = bancadaT3 {
        val juntos = umBotaoCada.copy(canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, inicio = 10), AjusteCanal(true, 16, botao = 1)), ligado = 40)
        esforco(juntos); assertTrue(escutar(0, ponto(1))); fase(FaseLeitura.ESCUTA); forca(0, 300); anda(1000); assertEquals("o canal 1 não é o lido", FaseLeitura.ESCUTA, vista.leitura!!.fase)
        forca(1, 120); assertTrue(fim(900).contraiu); ate(200, "o canal 1") { agora.puxa(0) }; assertFalse("o canal 2 começa 1 s depois", agora.puxa(1)); ate(1200, "o canal 2") { agora.puxa(1) }; assertFalse(agora.puxa(2))
        assertEquals(listOf(1, 0, 0), vista.contracoes); assertTrue(parar()); ate(500, "parar") { vista.fase == Fase.ESPERA }; assertEquals("contam na mesma linha que as do toque", listOf(1, 0, 0), ultimo<Evento.Contracoes>()!!.vezes)
    }

    @Test fun `o tempo acaba sem esforço e nada mais acontece`() = bancadaT3 {
        esforco()
        for ((k, s) in listOf(3, 5, 3).withIndex()) {
            assertTrue(escutar(0, ponto(), s)); fase(FaseLeitura.ESCUTA); val t0 = t; forca(0, 30); val d = fim(); assertEquals(Fim.TEMPO, d.fim); assertTrue("${t - t0} ms", t - t0 in s * 1000 - 100..s * 1000 + 300)
            assertEquals(k + 1, d.semTempo); val r = d.recado!!; assertTrue(r, Regex("O tempo acabou\\. O sinal chegou a [4-9][0-9]% do ponto\\. Toque para tentar de novo\\..*").matches(r)); assertEquals("na terceira vez seguida sugere mudar", k == 2, "Mais fácil" in r)
            forca(0, 0); anda(6000); assertEquals("nada abre outra janela", k + 1, fins().size); assertEquals(FaseLeitura.PARADO, agora.musculo!!.fase)
        }
        assertEquals(0, porEsforco); assertEquals(listOf(0, 0, 0), vista.contracoes)
        /* a conta é por movimento, e qualquer outro fim a zera */
        assertTrue(escutar(1, ponto(1), 3)); assertEquals("outro botão", 1, fim().semTempo); assertTrue(escutar(0, ponto(), 3)); anda(500); check(cancelar()); assertEquals(0, fim().semTempo); assertTrue(escutar(0, ponto(), 3)); assertEquals(1, fim().semTempo)
    }

    @Test fun `quem não relaxa não dispara`() = bancadaT3 {
        esforco(); forca(0, 120); assertTrue(escutar(0, ponto())); val t0 = t; val d = fim(); assertEquals(Fim.NAO_RELAXOU, d.fim); assertTrue("${t - t0}", t - t0 in 8000..9000); assertEquals("O músculo não relaxou a tempo. Apoie o braço, espere um pouco e toque de novo.", d.recado)
        assertEquals(0, porEsforco); forca(0, 0); assertTrue(escutar(0, ponto())); fase(FaseLeitura.ESCUTA, 1600); forca(0, 120); assertTrue(fim(900).contraiu)
    }

    /** Cancelar vale em toda fase, fecha a janela na placa em poucos centésimos e não solta nada. */
    @Test fun `cancelar em cada fase`() {
        for (f in listOf(FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA)) for (toque in listOf(false, true)) bancadaT3 {
            esforco(); if (f == FaseLeitura.RELAXA) forca(0, 120); assertTrue(escutar(0, ponto())); fase(f); assertTrue(vista.podeCancelar)
            if (toque) assertTrue("voltar para por toque também fecha", porEsforco(false)) else assertTrue(cancelar()); assertTrue(vista.janela!!.fechando); assertEquals("Espere", vista.ordemDaVez); assertFalse("uma vez basta", vista.podeCancelar); assertFalse(cancelar())
            ate(80, "a placa fechar") { !agora.musculo!!.ocupado }; val d = fim(300); assertEquals("$f", Fim.CANCELADA, d.fim); assertNull(d.recado); assertNull(vista.janela)
            forca(0, 120); anda(5000); assertEquals(0, porEsforco); assertEquals(listOf(Fim.CANCELADA), fins()); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
            assertEquals(!toque, vista.porEsforco); assertTrue("o toque vale em seguida", contrai(0)); ate(300, "contrair") { agora.puxa(0) }
        }
    }

    /** "Parar todos" vale em toda fase. Depois dele o modo volta a ser por toque, e nada recomeça. */
    @Test fun `parar em cada fase`() {
        for (f in listOf(null, FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA)) bancadaT3 {
            esforco(); if (f == FaseLeitura.RELAXA) forca(0, 120); assertTrue(escutar(0, ponto())); if (f != null) fase(f); assertTrue(vista.podeParar)
            assertTrue(parar()); assertNull(vista.janela); assertFalse(vista.porEsforco); assertFalse(vista.podeEscutar(0)); assertEquals(listOf(Fim.CANCELADA), fins()); ate(80, "cortar") { !agora.ilhas }
            ate(500, "confirmar") { vista.parada == Parada.NENHUMA && vista.fase == Fase.ESPERA }; forca(0, 300); desligada(8000); assertEquals(FaseLeitura.PARADO, agora.musculo!!.fase); forca(0, 0)
            ativo(0, umBotaoCada); assertFalse("a sessão nova começa por toque", vista.porEsforco); forca(0, 300); anda(5000); assertEquals(0, porEsforco); assertEquals(1, fins().size)
        }
    }

    /** O que acaba a sessão fecha a janela e desfaz o modo: queda, botão da caixa, falha, fim do tempo. */
    @Test fun `queda parada falha e fim da sessão com a janela aberta`() {
        val jeitos = listOf<Pair<String, Bancada.() -> Unit>>("queda" to { cai() }, "parada da caixa" to { placa.manda("parada 1") }, "falha" to { placa.manda("defeito apaga_saude 1 2") }, "rádio mudo" to { cortaIda = true; cortaVolta = true }, "falta de energia" to { religa() })
        for ((nome, faz) in jeitos) for (f in listOf(FaseLeitura.PREPARA, FaseLeitura.ESCUTA)) bancadaT3 {
            esforco(); assertTrue(escutar(0, ponto())); fase(f); faz(); ate(2500, "desligar, $nome") { !agora.ilhas }; ate(3000, "a tela saber, $nome") { !vista.porEsforco && vista.janela == null }; assertEquals(nome, listOf(Fim.CANCELADA), fins())
            forca(0, 300); cortaIda = false; cortaVolta = false; desligada(6000); assertEquals(0, porEsforco); assertFalse(agora.musculo!!.ocupado); liga(); ate(9000, "voltar") { vista.atual }; assertFalse(vista.porEsforco); assertNull(vista.janela); assertEquals(1, fins().size)
        }
        /* a sessão de 1 min acaba com a janela aberta */
        bancadaT3 {
            esforco(umBotaoCada.copy(sessao = 1)); ate(61_000, "faltar pouco") { vista.estado!!.restaS == 4 }; assertTrue(escutar(0, ponto(), 20)); fase(FaseLeitura.ESCUTA); forca(0, 40); ate(5000, "acabar") { vista.fase != Fase.ATIVO }
            assertEquals(Fim.CANCELADA, fins().single()); assertFalse(vista.porEsforco); forca(0, 300); desligada(3000); assertEquals(0, porEsforco)
        }
    }

    @Test fun `fio solto leitor mudo e sinal grande demais fecham a janela`() {
        for ((ordem, fim, comeco) in listOf(Triple("ohms 1 0", Fim.REDE, "Interferência demais, ou eletrodo solto."), Triple("leitor 1 0", Fim.MUDO, "O leitor deste canal não respondeu."), Triple("forca 1 12000", Fim.ESCALA, "O sinal passou do que a placa consegue ler."))) for (f in listOf(FaseLeitura.RELAXA, FaseLeitura.ESCUTA)) bancadaT3 {
            esforco(); if (f == FaseLeitura.RELAXA) forca(0, 48); assertTrue(escutar(0, ponto(), 20)); fase(f); placa.manda(ordem); val d = fim(2500); assertEquals("$ordem em $f", fim, d.fim); assertTrue(d.recado, d.recado!!.startsWith(comeco)); assertEquals(fim != Fim.MUDO, "Pare tudo antes de mexer" in d.recado!!)
            assertEquals(0, porEsforco); assertEquals("a sessão continua", Fase.ATIVO, vista.fase); assertTrue("por toque", contrai(1)); ate(300, "contrair") { agora.puxa(1) }
        }
    }

    /** O toque espera a placa confirmar que a corrente baixou, como no "Contrair" de sempre: o esforço nunca solta uma contração mais forte do que a tela mostrava. */
    @Test fun `corrente a caminho antes de escutar`() {
        for (furo in listOf(0, 300, 600)) bancadaT3 {
            comCorrente(2000); check(porEsforco(true)); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40)
            cortaIda = furo > 0; if (furo > 0) daqui(furo) { cortaIda = false }; arrasta(0, 700); assertTrue(escutar(0, ponto())); assertEquals(Ordem.ESCUTAR, vista.esperando); assertNotNull("a tela já mostra o pedido", vista.janela)
            fase(FaseLeitura.ESCUTA); assertEquals("furo de $furo ms", 7000, agora.alvo[0]); forca(0, 120); assertTrue(fim(900).contraiu); anda(3000); assertEquals(700, vista.corrente[0]); var maior = 0; repeat(20) { passo(); maior = maxOf(maior, agora.entregue[0]) }; assertTrue("$maior", maior in 60..73); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
        }
        /* a descida não se confirma em 1 s: a janela não abre, e a tela avisa */
        bancadaT3 {
            comCorrente(2000); check(porEsforco(true)); soChega { it.tipo == Tipo.LEITURA || it.tipo == Tipo.RESPOSTA && it.dados.u8(0) == Tipo.VIVO }; anda(200); val n = eventos.size; arrasta(0, 700); assertTrue(escutar(0, ponto())); ate(1200, "desistir") { eventos.drop(n).any { it is Evento.SemResposta } }
            assertEquals(listOf<Evento>(Evento.SemResposta(Ordem.ESCUTAR)), eventos.drop(n).filter { it is Evento.SemResposta }); assertNull(vista.janela); desvia = null; forca(0, 120); anda(4000); assertEquals(0, porEsforco); assertEquals("nem um pedido saiu", FaseLeitura.PARADO, agora.musculo!!.fase); assertTrue(fins().isEmpty()); assertTrue(vista.podeEscutar(0))
        }
        /* cancelar, sair da tela ou parar com o toque ainda à espera: a ordem nunca sai */
        for (como in 0..2) bancadaT3 {
            comCorrente(2000); check(porEsforco(true)); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); cortaIda = true; daqui(500) { cortaIda = false }; arrasta(0, 700); assertTrue(escutar(0, ponto())); anda(100)
            when (como) { 0 -> check(cancelar()); 1 -> saiDaTela(); else -> parar() }; assertEquals(listOf(Fim.CANCELADA), fins()); assertNull(vista.janela); forca(0, 120); anda(5000); assertEquals(0, porEsforco); assertEquals(1, fins().size); assertEquals(FaseLeitura.PARADO, agora.musculo!!.fase)
        }
    }

    /** A placa só abre a janela com todos os canais soltos e os do botão descansados. O app já apaga o botão, e a recusa nem acontece. */
    @Test fun `espera os outros canais acabarem`() = bancadaT3 {
        esforco(); check(contrai(0)); ate(400, "contrair") { vista.contraindo(0) }; assertFalse(vista.podeEscutar(1)); assertTrue("por toque o outro pode", vista.podeContrair(1)); assertFalse(escutar(1, ponto(1)))
        ate(8000, "o canal 1 acabar") { !vista.contraindo(0) }; assertTrue("o outro movimento já pode", vista.podeEscutar(1)); assertFalse("este ainda descansa", vista.podeEscutar(0)); assertTrue(escutar(1, ponto(1))); fase(FaseLeitura.ESCUTA); forca(1, 120); assertTrue(fim(900).contraiu)
        assertTrue(eventos.none { it is Evento.Negada })
    }

    /** Quem não vê a tela não pode levar choque pelo esforço. */
    @Test fun `sair da tela ou ficar sem notícia fecha a janela`() {
        bancadaT3 { esforco(); assertTrue(escutar(0, ponto(), 20)); fase(FaseLeitura.ESCUTA); saiDaTela(); ate(80, "fechar") { !agora.musculo!!.ocupado }; val d = fim(300); assertEquals(Fim.CANCELADA, d.fim); assertNull("foi ela que saiu", d.recado); forca(0, 120); anda(4000); assertEquals(0, porEsforco); assertTrue("a sessão e o modo continuam", vista.porEsforco) }
        /* só o ESTADO se perde: o sinal do músculo continua chegando, e não faz as vezes dele */
        bancadaT3 {
            esforco(); assertTrue(escutar(0, ponto(), 20)); fase(FaseLeitura.ESCUTA); semEstado(); anda(800); assertTrue(vista.atual); assertNotNull(vista.leitura); ate(400, "a tela dizer que não sabe") { !vista.atual }; ate(80, "fechar") { !agora.musculo!!.ocupado }
            forca(0, 120); desvia = null; ate(400, "a notícia voltar") { vista.atual }; assertEquals("a tempo", Fase.ATIVO, vista.fase); assertNull(vista.janela); assertEquals(listOf(Fim.CANCELADA), fins()); assertTrue(vista.podeEscutar(0)); anda(3000); assertEquals(0, porEsforco)
            assertEquals("ninguém cancelou: a tela diz por que a espera sumiu", "A notícia da placa atrasou e a espera fechou. Toque para tentar de novo.", vista.desfecho!!.recado)
            forca(0, 0); assertTrue(escutar(0, ponto())); fase(FaseLeitura.ESCUTA); check(cancelar()); assertNull("e a seguinte, que a pessoa cancelou, não", fim(300).recado)
        }
        /* a notícia falta e a pessoa para tudo, ou a conexão cai: já há outro aviso */
        for (como in 0..1) bancadaT3 { esforco(); assertTrue(escutar(0, ponto(), 20)); fase(FaseLeitura.ESCUTA); soChega { false }; ate(1300, "a tela dizer que não sabe") { !vista.atual }; if (como == 0) check(parar()) else cai(); ate(3000, "acabar") { fins().isNotEmpty() }; assertEquals(listOf(Fim.CANCELADA), fins()); assertNull(ultimo<Evento.Acabou>()!!.como.recado) }
        /* e sozinho ele não segura a sessão: a placa para, porque nada prova que o app a ouviu */
        bancadaT3 { esforco(); assertTrue(escutar(0, ponto(), 20)); fase(FaseLeitura.ESCUTA); soChega { it.tipo == Tipo.LEITURA }; ate(2000, "a placa parar") { !agora.ilhas }; assertEquals(Motivo.SEM_COMUNICACAO, agora.motivo); forca(0, 300); desligada(3000) }
    }

    /** O cancelar e o esforço no mesmo instante: ou a janela fecha sem choque, ou a contração que já tinha começado solta. */
    @Test fun `cancelar no instante do esforço`() {
        var ganhou = 0; var perdeu = 0
        for (quando in 0..500 step 20) for (meio in listOf(15, 80)) bancadaT3(meio, meio) {
            esforco(); assertTrue(escutar(0, ponto())); fase(FaseLeitura.ESCUTA); anda(300); forca(0, 120); anda(quando); if (vista.podeCancelar) check(cancelar()) else check(solta()); anda(2 * meio + 1600)
            val caso = "aos $quando ms, $meio ms em cada sentido: ${fins()}"; assertEquals(caso, 1, fins().size); assertNull(caso, vista.janela); assertFalse(caso, agora.puxa(0)); assertFalse(caso, vista.contraindo(0))
            if (porEsforco == 1) { ganhou++; assertEquals(caso, Fim.BASTOU, fins().single()); assertEquals(caso, 1, vista.contracoes[0]) } else { perdeu++; assertEquals(caso, Fim.CANCELADA, fins().single()); assertEquals(caso, 0, vista.contracoes[0]) }
            assertTrue(caso, eventos.none { it is Evento.SemResposta || it is Evento.Negada })
        }
        assertTrue("$ganhou e $perdeu", ganhou >= 5 && perdeu >= 5)
    }

    @Test fun `pedidos que não valem nem saem`() = bancadaT3 {
        val p = ponto(); assertFalse(ensinar(0)); assertFalse(experimentar(0, p)); assertFalse(porEsforco(true)); testado(); assertFalse("ainda sem energia", vista.podeEnsinar(0)); assertFalse(ensinar(0))
        /* fora do modo por toque não há janela nenhuma */
        ativo(); assertFalse(vista.podeEscolherEsforco); assertFalse(porEsforco(true)); assertFalse(escutar(0, p)); check(parar()); ate(500, "parar") { vista.podeArmar }; armado(); assertFalse(vista.podeEnsinar(0)); assertFalse(ensinar(0)); assertFalse(experimentar(0, p)); check(parar()); ate(500, "parar") { vista.podeArmar }
        ativo(0, umBotaoCada); assertFalse("primeiro escolhe o modo", escutar(0, p)); check(porEsforco(true)); val l = linhas; val n = eventos.size
        for (s in listOf(-1, 0, 2, 21, 300)) assertFalse("$s s", escutar(0, p, s))
        for (ruim in listOf(p.copy(canal = 1), p.copy(canal = 2), p.copy(canal = -1), p.copy(gatilho = 9), p.copy(gatilho = 0), p.copy(gatilho = 20_001), p.copy(gatilho = 240), p.copy(gatilho = 11))) assertFalse("$ruim", escutar(0, ruim))
        assertFalse("não há terceiro botão", escutar(2, p)); assertFalse(escutar(-1, p)); assertFalse(cancelar()); assertFalse("aprender é antes de iniciar", ensinar(0)); assertEquals("nada saiu", l, linhas); assertEquals(n, eventos.size); assertNull(vista.janela)
        for (s in listOf(3, 20)) { assertTrue(escutar(0, p, s)); fase(FaseLeitura.ESCUTA); assertEquals(s, vista.leitura!!.segundos); check(cancelar()); fim(300) }
    }

    /** A pessoa pode baixar a corrente com a janela aberta. A contração que o esforço soltar já vem mais fraca. */
    @Test fun `baixar com a janela aberta`() = bancadaT3 {
        comCorrente(1000); check(porEsforco(true)); assertTrue(escutar(0, ponto(), 10)); fase(FaseLeitura.ESCUTA); assertFalse("subir só durante a contração", vista.podeSubir(0)); assertTrue(baixa(0)); ate(200, "baixar") { agora.alvo[0] == 9500 }; arrasta(0, 400); ate(400, "4 mA") { agora.alvo[0] == 4000 }; assertEquals(FaseLeitura.ESCUTA, vista.leitura!!.fase)
        forca(0, 120); assertTrue(fim(900).contraiu); anda(4000); assertEquals(400, vista.corrente[0]); assertEquals(4000, agora.agora[0])
    }
}
