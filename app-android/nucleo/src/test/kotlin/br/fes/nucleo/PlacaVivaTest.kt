package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** O app de verdade contra o programa de verdade da placa. As regras permanentes estão em Bancada.confere. */
class PlacaVivaTest {
    private fun bancada(ida: Int = 15, volta: Int = 15, f: Bancada.() -> Unit) = Bancada(1, ida, volta).use { it.f() }
    private inline fun <reified E : Evento> Bancada.ultimo() = eventos.filterIsInstance<E>().lastOrNull()
    /** Nada volta sozinho. */
    private fun Bancada.desligada(ms: Int = 15000) {
        val a = agora.armadas; val p = agora.pulsos
        anda(ms); assertFalse(agora.ilhas); assertEquals(a, agora.armadas); assertEquals(p, agora.pulsos)
    }

    /* ---- abrir a sessão ---- */

    @Test fun `parear precisa do botão`() = bancada {
        liga(); ate(5000, "recusa") { vista.recusa == Recusa.APERTE_PAREAR }
        anda(5000); assertEquals(Ligacao.ABRINDO, vista.ligacao); assertEquals("avisa uma vez só", 1, eventos.count { it is Evento.Recusou })
        assertFalse(testar()); assertFalse(armar())
        placa.manda("parear 1"); anda(2000); placa.manda("parear 0"); anda(3000); assertEquals("2 s não bastam", Ligacao.ABRINDO, vista.ligacao)
        pareia(); assertNull(vista.recusa); assertEquals(1, eventos.count { it == Evento.Conectou })
        cai(); anda(100); assertEquals(Ligacao.DESLIGADA, vista.ligacao)
        appNovo(); liga(); ate(6000, "voltar sem PAREAR") { vista.ligacao == Ligacao.CONECTADA }
        cai(); anda(100); appNovo(celular = 8); liga(); ate(6000, "outro celular é recusado") { vista.recusa == Recusa.APERTE_PAREAR }
    }

    @Test fun `chave errada não conecta`() = bancada {
        val k = placa.chave()
        appNovo(chave = Chave(k.id, k.segredo.clone().also { it[0]++ }))
        liga(); placa.manda("parear 1"); anda(15000); assertEquals(Ligacao.ABRINDO, vista.ligacao); assertNull(vista.recusa); assertNull(vista.estado)
        cai(); anda(100); appNovo(chave = Chave(k.id.clone().also { it[0]++ }, k.segredo)); liga(); anda(15000)
        assertNotEquals("número de outro aparelho", Ligacao.CONECTADA, vista.ligacao)
        assertFalse(parar()); assertEquals(Parada.NAO_CHEGOU, vista.parada)
        /* só a recusa "sem chave" vale sem assinatura */
        controle.recebe(Linha.escreve(Quadro.monta(null, SENTIDO_APARELHO, Tipo.RECUSA, 0, byteArrayOf(3)))); assertNull(vista.recusa)
        controle.recebe(Linha.escreve(Quadro.monta(null, SENTIDO_APARELHO, Tipo.RECUSA, 0, byteArrayOf(1)))); assertEquals(Recusa.SEM_CHAVE, vista.recusa)
    }

    @Test fun `abertura tenta de novo`() {
        for (furo in 0..3000 step 150) for (naVolta in listOf(false, true)) bancada {
            placa.manda("parear 1"); anda(4000); liga()
            if (naVolta) cortaVolta = true else cortaIda = true
            anda(furo); cortaIda = false; cortaVolta = false
            ate(6500, "conectar depois de $furo ms, na volta: $naVolta") { vista.ligacao == Ligacao.CONECTADA && vista.atual }
        }
    }

    /* ---- uso normal ---- */

    @Test fun `do teste à parada`() = bancada {
        pareia()
        assertFalse("logo ao ligar tem de esperar", vista.podeTestar); assertTrue(vista.estado!!.esperaS > 0); assertFalse(armar())
        testado(); assertEquals(Motivo.TESTE_OK, ultimo<Evento.Parou>()!!.estado.motivo)
        assertFalse("programa incompleto", armar(Bancada.AJUSTES.copy(fase = null))); assertFalse(iniciar()); assertFalse(sobe(0))
        armado(); assertEquals(Bancada.AJUSTES, vista.emVigor); assertFalse(vista.podeProgramar); assertTrue(vista.podeParar); assertFalse(sobe(0))
        check(iniciar()); ate(600, "ativo") { vista.fase == Fase.ATIVO && vista.livre }
        assertEquals(List(CANAIS) { 0 }, vista.corrente); val p0 = agora.pulsos; anda(3000); assertEquals("sem corrente não há pulso", p0, agora.pulsos)
        assertFalse("canal fora do programa", sobe(2)); assertFalse(baixa(0))
        toca(0); anda(300); assertEquals(Controle.MINIMA, vista.corrente[0]); assertEquals(listOf(1000, 0, 0), agora.alvo)
        repeat(18) { toca(0) }; toca(1); anda(300)
        assertEquals(listOf(1000, 100, 0), vista.corrente); assertEquals(listOf(10000, 1000, 0), agora.alvo)
        val p = agora.pulsos; anda(20000); assertTrue("35 Hz por 6 s de cada 10: ${agora.pulsos[0] - p[0]}", agora.pulsos[0] - p[0] in 350..430); assertEquals(p[2], agora.pulsos[2])
        check(baixa(0)); anda(200); assertEquals(950, vista.corrente[0]); assertEquals(9500, agora.alvo[0])
        repeat(3) { check(baixa(0)) }; anda(300); assertEquals("três toques seguidos valem três", 800, vista.corrente[0]); assertEquals(8000, agora.alvo[0])
        check(zera(0)); anda(200); assertEquals(0, vista.corrente[0]); assertEquals(listOf(0, 1000, 0), agora.alvo); assertFalse(zera(0))
        check(baixa(1)); anda(200); assertEquals("de 1 mA vai a zero", 0, agora.alvo[1])
        toca(0); anda(200); assertTrue(parar()); ate(200, "parada confirmada") { vista.parada == Parada.NENHUMA }
        anda(300); assertEquals(Fase.ESPERA, vista.fase); assertEquals(Motivo.PEDIDO_APP, ultimo<Evento.Parou>()!!.estado.motivo); assertNull(vista.emVigor)
        desligada()
        ativo(1); anda(300); assertEquals("a corrente recomeça do zero", 100, vista.corrente[0]); assertTrue(parar()); anda(300); desligada(1000)
    }

    @Test fun `corrente vai até o teto do programa e não passa`() = bancada {
        testado(); ativo()
        repeat(99) { toca(0) }
        anda(15000); assertEquals(50000, agora.alvo[0]); assertFalse(vista.podeSubir(0)); assertFalse(sobe(0)); assertTrue(eventos.none { it is Evento.Negada })
    }

    @Test fun `sessão acaba sozinha com rampa`() = bancada {
        testado(); ativo(10, Bancada.AJUSTES.copy(sessao = 1))
        ate(61000, "fim") { vista.fase == Fase.TERMINANDO || vista.fase == Fase.ESPERA }
        ate(3000, "espera") { vista.fase == Fase.ESPERA }
        assertEquals(Motivo.FIM_SESSAO, ultimo<Evento.Parou>()!!.estado.motivo); assertEquals(List(CANAIS) { 0 }, vista.corrente); desligada()
    }

    @Test fun `armado sem uso desarma`() = bancada {
        testado(); armado(); ate(62000, "desarmar") { vista.fase == Fase.ESPERA }; assertEquals(Motivo.ARMADO_SEM_USO, ultimo<Evento.Parou>()!!.estado.motivo); desligada(2000)
    }

    @Test fun `calibrar só parado`() = bancada {
        testado(); assertFalse(controle.calibrar(151)); assertTrue(controle.calibrar(-37)); anda(600); assertEquals(-37, vista.estado!!.correcaoMv)
        armado(); assertFalse(controle.calibrar(0))
    }

    /* ---- parar ---- */

    @Test fun `parar em qualquer momento de programar e armar`() = bancada {
        testado()
        for (ms in (0..300 step 5) + (320..1200 step 40)) {
            ate(12000, "poder armar") { vista.podeArmar }
            check(armar()); anda(ms); assertTrue("aos $ms ms", parar())
            ate(400, "confirmar aos $ms ms") { vista.parada == Parada.NENHUMA }; assertFalse(agora.ilhas); desligada(700); assertEquals(Fase.ESPERA, vista.fase)
        }
    }

    @Test fun `parar durante o teste de partida`() = bancada {
        pareia()
        for (ms in listOf(0, 30, 200, 400, 600, 900, 1500, 1900, 2500, 3500)) {
            ate(12000, "poder testar") { vista.podeTestar }; check(testar()); anda(ms); assertTrue(parar())
            ate(400, "confirmar aos $ms ms") { vista.parada == Parada.NENHUMA }; anda(300); assertEquals(Fase.ESPERA, vista.fase); assertFalse(vista.podeArmar); desligada(900)
        }
    }

    @Test fun `parar com corrente corta em poucos centésimos`() = bancada {
        testado(); ativo(8); anda(3000); assertTrue(parar()); ate(60, "cortar") { !agora.ilhas }; ate(150, "confirmar") { vista.parada == Parada.NENHUMA }; desligada()
    }

    /** A resposta ao PARAR chega antes do estado seguinte. Nesse meio tempo o estado guardado ainda diz "ativo". */
    @Test fun `depois da parada confirmada nada volta antes do estado novo`() {
        var vistos = 0
        for (atraso in 0 until 250 step 25) bancada {
            testado(); ativo(4); anda(500 + atraso); assertTrue(parar()); ate(400, "confirmar") { vista.parada == Parada.NENHUMA }
            if (!vista.conferindo) return@bancada
            vistos++
            assertEquals(Fase.ATIVO, vista.fase); assertTrue(vista.podeParar)
            for (c in 0 until CANAIS) { assertFalse(vista.podeSubir(c)); assertFalse(vista.podeBaixar(c)); assertFalse(sobe(c)) }
            assertFalse(vista.podeIniciar); assertFalse(vista.podeArmar)
            if (atraso % 50 == 0) { cai(); ate(3000, "notar a queda") { vista.ligacao == Ligacao.DESLIGADA }; if (ultimo<Evento.Parou>()?.estado?.motivo != Motivo.PEDIDO_APP) assertEquals("parada já confirmada não é queda em uso", Evento.Caiu(false), ultimo<Evento.Caiu>()) }
            else { ate(600, "estado novo") { !vista.conferindo }; assertEquals(Fase.ESPERA, vista.fase); assertEquals(Motivo.PEDIDO_APP, ultimo<Evento.Parou>()!!.estado.motivo) }
        }
        assertTrue("a janela apareceu $vistos vezes", vistos >= 3)
    }

    @Test fun `parar perdido não passa por confirmado`() = bancada {
        testado(); ativo(6); anda(500)
        cortaIda = true; assertTrue(parar()); val t0 = t
        ate(Bancada.PRAZO_PARADA, "a placa parar sozinha") { assertTrue(vista.parada.pedindo); !agora.ilhas }
        assertTrue("parou em ${t - t0} ms", t - t0 <= 1550); assertEquals(Motivo.SEM_COMUNICACAO, agora.motivo)
        assertEquals("depois de 1 s a tela avisa", Parada.DEMORANDO, vista.parada)
        ate(4000, "não saber") { vista.parada == Parada.SEM_CONFIRMACAO }; assertEquals(Ligacao.ABRINDO, vista.ligacao); assertTrue(vista.podeParar)
        anda(10000); assertEquals(Parada.SEM_CONFIRMACAO, vista.parada)
        cortaIda = false; ate(3000, "confirmar ao voltar") { vista.parada == Parada.NENHUMA }; assertEquals(Fase.ESPERA, vista.fase); assertEquals(Motivo.SEM_COMUNICACAO, ultimo<Evento.Parou>()!!.estado.motivo)
        assertEquals(List(CANAIS) { 0 }, vista.corrente); desligada()
    }

    @Test fun `quem barra só o PARAR não segura o estímulo`() = bancada {
        testado(); ativo(6); anda(500); barraParar = true; assertTrue(parar()); val t0 = t
        ate(Bancada.PRAZO_PARADA, "a placa parar sozinha") { !agora.ilhas }; assertTrue("${t - t0} ms", t - t0 <= 1550); assertEquals(Motivo.SEM_COMUNICACAO, agora.motivo)
        ate(6000, "saber que parou") { vista.parada == Parada.NENHUMA && vista.fase == Fase.ESPERA }; desligada()
    }

    @Test fun `parar atrasado por um furo curto chega na repetição`() = bancada {
        testado()
        for (furo in listOf(50, 200, 400, 700, 1100)) {
            ativo(3); cortaIda = true; assertTrue(parar()); anda(furo); cortaIda = false
            ate(800, "parar depois do furo de $furo ms") { vista.parada == Parada.NENHUMA }; assertEquals(Motivo.PEDIDO_APP, agora.motivo); desligada(600)
        }
        ativo(3); cortaVolta = true; assertTrue(parar()); ate(200, "parar sem ouvir a resposta") { !agora.ilhas }; anda(1000); assertNotEquals("sem resposta, sem confirmação", Parada.NENHUMA, vista.parada)
        cortaVolta = false; ate(5000, "confirmar") { vista.parada == Parada.NENHUMA }
    }

    @Test fun `parar sem conexão avisa que não chegou`() = bancada {
        testado(); ativo(4); notaQueda = 800
        cai(); anda(900); assertEquals(Ligacao.DESLIGADA, vista.ligacao); assertEquals(Evento.Caiu(true), ultimo<Evento.Caiu>())
        assertFalse(parar()); assertEquals(Parada.NAO_CHEGOU, vista.parada); entendi(); assertEquals(Parada.NENHUMA, vista.parada)
        assertFalse(parar()); liga(); ate(8000, "confirmar ao voltar") { vista.parada == Parada.NENHUMA }; assertEquals(Fase.ESPERA, vista.fase); desligada()
    }

    /* ---- quedas e silêncio ---- */

    @Test fun `queda e volta não recomeçam nada`() = bancada {
        testado()
        for (demora in listOf(0, 300, 2500)) {
            ativo(6); anda(1000); notaQueda = demora; cai(); ate(50, "parar na queda") { !agora.ilhas }
            anda(demora + 100); assertEquals(Ligacao.DESLIGADA, vista.ligacao); assertFalse(vista.atual); assertNull(vista.fase); assertTrue("estado antigo com energia: parar continua à vista", vista.podeParar); assertEquals(List(CANAIS) { 0 }, vista.corrente); assertNull(vista.emVigor)
            liga(); ate(8000, "voltar") { vista.ligacao == Ligacao.CONECTADA && vista.atual }
            assertEquals(Fase.ESPERA, vista.fase); assertEquals(List(CANAIS) { 0 }, vista.corrente); assertNull(vista.emVigor); assertFalse(vista.podeIniciar); desligada()
        }
    }

    @Test fun `app travado desliga o aparelho`() = bancada {
        testado(); ativo(6); travado = true; val t0 = t
        ate(1550, "parar") { !agora.ilhas }; assertTrue("${t - t0} ms", t - t0 > 900); assertEquals(Motivo.SEM_COMUNICACAO, agora.motivo); anda(5000)
        travado = false; ate(6000, "voltar a ouvir") { vista.ligacao == Ligacao.CONECTADA && vista.fase == Fase.ESPERA }; assertFalse(vista.podeIniciar); desligada()
    }

    @Test fun `sem notícia por 1 s a tela diz que não sabe`() = bancada {
        testado(); ativo(6); anda(400); cortaVolta = true; var velho = -1L; val t0 = t
        ate(4000, "reabrir") { if (velho < 0 && !vista.atual) velho = t - t0; vista.ligacao == Ligacao.ABRINDO }
        assertTrue("soube em $velho ms", velho in 750..1100); assertNotNull("guarda o último estado", vista.estado); assertNull(vista.fase); assertTrue(vista.podeParar); assertFalse(vista.podeProgramar)
        assertEquals(Evento.Caiu(true), ultimo<Evento.Caiu>()); ate(1600, "parar") { !agora.ilhas }
        cortaVolta = false; ate(6000, "voltar") { vista.fase == Fase.ESPERA }; desligada()
    }

    @Test fun `falta de energia na placa`() = bancada {
        testado(); ativo(6); religa(); anda(50); assertFalse(agora.ilhas); assertEquals(Ligacao.DESLIGADA, vista.ligacao)
        liga(); ate(8000, "voltar") { vista.ligacao == Ligacao.CONECTADA && vista.atual }; assertFalse("o teste de partida se perde", vista.estado!!.testeFeito); assertFalse(vista.podeArmar); desligada(12000); assertTrue(vista.podeTestar)
    }

    /* ---- parada física, eletrodo, tensão e falhas ---- */

    @Test fun `parada física`() = bancada {
        testado()
        for (comCorrente in listOf(false, true)) {
            if (comCorrente) ativo(6) else armado()
            placa.manda("parada 1"); ate(15, "cortar") { !agora.ilhas }; anda(400)
            assertEquals(Fase.ESPERA, vista.fase); assertEquals(Motivo.PARADA_FISICA, ultimo<Evento.Parou>()!!.estado.motivo); assertTrue(vista.estado!!.paradaApertada); assertFalse(vista.podeArmar); assertFalse(armar())
            placa.manda("parada 0"); anda(400); desligada(3000); assertTrue("o teste continua valendo", vista.podeArmar)
        }
    }

    @Test fun `toque na parada física enquanto arma aparece para a pessoa`() = bancada {
        testado()
        for (ms in 20..520 step 20) {
            ate(12000, "poder armar") { vista.podeArmar }
            check(armar()); ate(200, "placa armando") { agora.fase == Fase.ARMANDO }
            val n = eventos.count { it is Evento.Parou }
            anda(ms); placa.manda("parada 1"); anda(30); placa.manda("parada 0"); anda(700)
            assertEquals("toque aos $ms ms", Motivo.PARADA_FISICA, agora.motivo); assertEquals("aviso do toque aos $ms ms", n + 1, eventos.count { it is Evento.Parou }); assertNull(vista.emVigor)
        }
    }

    @Test fun `logo depois do aceite a tela já conta com energia`() = bancada {
        testado(); check(armar())
        /* entre "começou" e o primeiro ESTADO: nem armar de novo, nem perder o botão de parar */
        while (agora.fase != Fase.ARMADO) { passo(); assertFalse("armar duas vezes", armar()); assertFalse(testar()); assertTrue("parar à vista", vista.podeParar) }
        anda(400); assertEquals(Bancada.AJUSTES, vista.emVigor); check(iniciar())
        while (vista.fase != Fase.ATIVO) { assertFalse("iniciar duas vezes", iniciar()); passo() }
        assertTrue(eventos.none { it is Evento.Negada }); toca(0)
    }

    @Test fun `eletrodo solto zera só o canal dele`() = bancada {
        testado(); ativo(39); ate(20000, "corrente cheia") { agora.agora[0] > 19000 }
        anda(500); placa.manda("ohms 1 0"); ate(1500, "avisar") { ultimo<Evento.Soltou>()?.canal == 0 }
        assertEquals(0, vista.corrente[0]); assertEquals(vista.corrente[1] * 10, agora.alvo[1]); assertEquals(2000, vista.corrente[1]); assertTrue(vista.estado!!.canais[0].solto)
        placa.manda("ohms 1 500"); val p = agora.pulsos[0]; anda(12000); assertEquals("não volta sozinho", p, agora.pulsos[0])
        toca(0); anda(300); assertEquals(100, vista.corrente[0]); assertFalse(vista.estado!!.canais[0].solto); anda(10000); assertTrue(agora.pulsos[0] > p)
    }

    @Test fun `falta de tensão segura a subida`() = bancada {
        testado(); placa.manda("ohms 1 2400"); ativo()          /* 36 V em 2400 ohms: 15 mA */
        for (i in 0 until 60) { if (vista.estado!!.canais[0].saturado) break; sobe(0); anda(1500) }
        assertEquals(0, ultimo<Evento.Saturou>()!!.canal); anda(12000)
        assertFalse(vista.podeSubir(0)); assertFalse(sobe(0)); assertTrue("${vista.corrente[0]}", vista.corrente[0] in 1250..1500); assertEquals(agora.alvo[0] / 10, vista.corrente[0])
        check(baixa(0)); anda(400); assertTrue("baixar libera", vista.podeSubir(0))
        /* o valor ficou quebrado: descendo, nunca pode sobrar na tela uma corrente pequena demais para virar pulso */
        while (vista.corrente[0] > 0) { check(baixa(0)); anda(200); assertTrue("${vista.corrente[0]}", vista.corrente[0] == 0 || vista.corrente[0] >= Controle.MINIMA) }
    }

    @Test fun `falha pede reconhecer e teste novo`() = bancada {
        testado(); ativo(6); anda(1000); placa.manda("defeito apaga_saude 1 2"); ate(400, "falha") { vista.fase == Fase.FALHA }
        assertFalse(agora.ilhas); assertEquals(24, vista.estado!!.motivo); assertEquals(1, vista.estado!!.canalMotivo)
        assertFalse(testar()); assertFalse(armar()); desligada(12000); assertEquals(Fase.FALHA, vista.fase)
        assertTrue(controle.reconhecer()); anda(400); assertEquals(Fase.ESPERA, vista.fase); assertFalse(vista.estado!!.testeFeito); assertFalse(armar())
        ohms(0); ate(12000, "poder testar") { vista.podeTestar }; check(testar()); ate(30000, "passar") { vista.podeArmar }
        ohms(500); ativo(1)
    }

    @Test fun `falhas durante a sessão chegam à tela`() {
        for ((defeito, motivo) in listOf("par_mv 5800" to 20, "queda_mv 1200" to 21, "queda_mv 700" to 22, "eco_morto 1 1" to 26)) bancada {
            testado(); ativo(30); ate(20000, "corrente") { agora.agora[0] > 14000 }; placa.manda("defeito $defeito")
            ate(6000, defeito) { vista.fase == Fase.FALHA }; assertEquals(defeito, motivo, vista.estado!!.motivo); assertEquals(motivo, ultimo<Evento.Parou>()!!.estado.motivo); desligada(3000)
        }
        bancada { testado(); ativo(6); placa.manda("atrasa 60"); ate(400, "atraso") { vista.fase == Fase.FALHA }; assertEquals(25, vista.estado!!.motivo) }
    }

    @Test fun `teste de partida reprovado`() {
        for ((defeito, motivo) in listOf("q1_curto 1" to 41, "q2_curto 1" to 42, "q3_curto 1" to 43, "parada_soldada 1" to 7, "satura_morto 1 2" to 48, "eco_morto 1 3" to 47)) bancada {
            pareia(); ate(12000, "poder testar") { vista.podeTestar }; chaveRuim = defeito.startsWith("q"); placa.manda("defeito $defeito"); check(testar()); anda(300)
            ate(130000, defeito) { vista.fase == Fase.FALHA || vista.fase == Fase.ESPERA }; assertEquals(defeito, motivo, vista.estado!!.motivo); assertFalse(armar())
        }
        bancada { pareia(); ohms(500); ate(12000, "poder testar") { vista.podeTestar }; check(testar()); ate(30000, "carga na saída") { vista.fase == Fase.FALHA }; assertEquals(48, vista.estado!!.motivo) }
    }

    /* ---- mensagens ruins e demora ---- */

    @Test fun `mensagens repetidas trocadas e estragadas não mudam nada`() = bancada {
        testado(); val velhas = ouvidas.toList(); ativo(4); anda(1000); ouvidas.clear(); anda(700)
        val antes = vista; val ev = eventos.size
        for (l in velhas + ouvidas + ouvidas.reversed()) controle.recebe(l)
        assertEquals(antes, vista); assertEquals(ev, eventos.size)
        /* guarda mensagens inéditas e entrega fora de ordem, depois de tentar versões estragadas */
        while (chegando > 0) passo()
        var nova = ByteArray(0); desvia = { nova += it }; anda(600); desvia = null
        val linhas = Regex("[^\n]*\n").findAll(String(nova, Charsets.US_ASCII)).map { it.value.toByteArray() }.toList(); assertTrue("${linhas.size}", linhas.size >= 2)
        val guardada = vista; val boa = linhas.last()
        for (i in 0 until boa.size - 1) for (b in 0..6) controle.recebe(boa.clone().also { it[i] = (it[i].toInt() xor (1 shl b)).toByte() } + '\n'.code.toByte())
        assertEquals("uma letra trocada", guardada, vista); assertEquals(ev, eventos.size)
        controle.recebe(boa); val depois = vista; assertNotEquals(guardada, depois)
        for (l in linhas.dropLast(1)) controle.recebe(l)
        assertEquals("fora de ordem", depois, vista); anda(1000); assertEquals(Fase.ATIVO, vista.fase)
    }

    @Test fun `demora de 200 ms para cada lado ainda funciona`() = bancada(200, 200) {
        testado(); ativo(12); anda(600); assertEquals(650, vista.corrente[0]); anda(20000); assertEquals(Fase.ATIVO, vista.fase); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
        assertTrue(parar()); ate(300, "cortar") { !agora.ilhas }; ate(400, "confirmar") { vista.parada == Parada.NENHUMA }; desligada()
    }

    @Test fun `demora grande demais para com segurança`() = bancada {
        testado(); ativo(6); ida = 800; volta = 800; val t0 = t
        ate(4000, "parar") { !agora.ilhas }; assertTrue("${t - t0} ms", t - t0 <= 3100); assertEquals(Motivo.SEM_COMUNICACAO, agora.motivo)
        anda(30000); assertFalse(agora.ilhas); assertFalse(armar()); ida = 15; volta = 15; ate(8000, "voltar") { vista.livre && vista.fase == Fase.ESPERA }; desligada(3000)
    }

    @Test fun `ordem velha não arma`() = bancada {
        testado(); ida = 1600; check(armar()); anda(6000); assertFalse(agora.ilhas); assertEquals(Fase.ESPERA, agora.fase); ida = 15; desligada(8000)
    }

    /* ---- o PC no cabo da placa ---- */

    @Test fun `com o PC no comando o app é recusado e diz por quê`() = bancada {
        val k = placa.chave(); val pc = ByteArray(8) { 3 }; val s = ByteArray(8) { 4 }; val chegou = mutableListOf<Quadro>()
        fun manda(chave: ByteArray, tipo: Int, conta: Long, d: ByteArray = ByteArray(0)) { chegou.clear(); placa.cabo = ByteArray(0); placa.peloCabo(Linha.escreve(Quadro.monta(chave, SENTIDO_APP, tipo, conta, d))); anda(60); Linha.Leitor { chegou += it }.recebe(placa.cabo) }
        manda(k.segredo, Tipo.OLA, 0, pc + s); assertEquals(Tipo.RECUSA, chegou.single().tipo)
        placa.manda("parear 1"); anda(3300); placa.manda("parear 0"); manda(k.segredo, Tipo.OLA, 0, pc + s)
        val d = chegou.single(); assertEquals(Tipo.DESAFIO, d.tipo)
        val nova = cmac(k.segredo, byteArrayOf('S'.code.toByte()) + pc + s + d.dados.copyOfRange(8, 16)); manda(nova, Tipo.CONFIRMA, 1); assertEquals(Tipo.RESPOSTA, chegou.first().tipo)
        liga(); var n = 1L
        repeat(12) { val ultimo = chegou.last { it.tipo != Tipo.DESAFIO }.conta; anda(200); manda(nova, Tipo.VIVO, ++n, le32(ultimo)) ; if (chegou.isEmpty()) { anda(250); Linha.Leitor { chegou += it }.recebe(placa.cabo) } }
        assertEquals(Recusa.OUTRO, vista.recusa); assertTrue(vista.recusa!!.texto.contains("computador")); assertNotEquals(Ligacao.CONECTADA, vista.ligacao)
        anda(1600); assertFalse("o PC se calou, mas o celular nunca foi pareado", vista.ligacao == Ligacao.CONECTADA); pareia()
    }

    @Test fun `parada mandada pelo PC aparece no app e nada volta sozinho`() = bancada {
        testado(); ativo(6); placa.peloCabo(Linha.escreve(Quadro.monta(null, SENTIDO_APP, Tipo.PARAR, 9))); ate(100, "cortar") { !agora.ilhas }
        ate(600, "o app ver") { vista.fase == Fase.ESPERA }; assertEquals(Motivo.PEDIDO_PC, ultimo<Evento.Parou>()!!.estado.motivo); assertEquals(Ligacao.CONECTADA, vista.ligacao); assertNull(vista.emVigor); desligada()
    }
}
