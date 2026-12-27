package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A barra de corrente contra o programa de verdade da placa. */
class BarraTest : ComPlaca() {
    @Test fun `a barra leva a corrente aos poucos até o ponto`() = bancada {
        testado(); assertFalse("parado", pega(0)); ativo(); comeca(0)
        assertFalse("sem pegar, o dedo não muda nada", leva(0, 2000)); assertFalse("canal fora do programa", pega(2))
        arrasta(0, 2000); assertEquals(2000, vista.ponto(0)); assertEquals(0, vista.corrente[0]); assertTrue(vista.subindo(0)); assertTrue("os botões continuam valendo", vista.podeSubir(0) && vista.podeBaixar(0))
        val degraus = linkedSetOf<Int>(); ate(1500, "5 mA") { degraus += agora.alvo[0]; agora.alvo[0] >= 5000 }; assertEquals("nada entre 0 e 1 mA, que não sai", listOf(0) + (1000..5000 step 500), degraus.toList()); val t5 = t; ate(4000, "20 mA") { agora.alvo[0] >= 20000 }; assertTrue("15 mA em ${t - t5} ms", t - t5 in 2900..3400); anda(150); assertEquals("o pedido não corre na frente do que sai", 20000, agora.agora[0])
        anda(200); assertNull(vista.destino[0]); assertEquals(2000, vista.corrente[0]); assertEquals("um arrasto, uma linha", listOf(Evento.Corrente(0, 2000)), anotadas()); anda(11000); assertEquals(20000, agora.alvo[0])
        /* até o fim da barra e um pouco mais */
        comeca(0); check(pega(0)); check(leva(0, 9000)); assertEquals(5000, vista.ponto(0)); assertFalse(vista.podeSubir(0)); assertFalse(sobe(0)); ate(20000, "50 mA") { agora.alvo[0] == 50000 }; anda(300); assertEquals("com o dedo na barra ainda não anota", 1, anotadas().size); larga(0); anda(100); assertEquals(Evento.Corrente(0, 5000), anotadas().last())
        assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
    }

    @Test fun `arrastar para baixo vale na hora`() = bancada {
        testado(); ativo(39); ate(20000, "corrente cheia") { agora.agora[0] > 19000 }; val n = anotadas().size
        check(pega(0)); val l = linhas; val t0 = t; for (v in 1900 downTo 500 step 100) { check(leva(0, v)); anda(10) }; ate(250, "5 mA") { agora.alvo[0] == 5000 }; assertTrue("em ${t - t0} ms", t - t0 < 300); assertTrue("${linhas - l} linhas", linhas - l <= 5); assertEquals(20000, agora.alvo[1])
        larga(0); anda(300); assertEquals(500, vista.corrente[0]); assertNull(vista.destino[0]); assertEquals(listOf(Evento.Corrente(0, 500)), anotadas().drop(n))
        arrasta(0, 40); ate(100, "zero") { agora.alvo[0] == 0 }; anda(200); arrasta(0, 60); ate(12000, "1 mA é o mínimo") { agora.alvo[0] == 1000 }; anda(200)
        /* o dedo treme: para baixo e logo para cima, termina onde parou */
        comeca(1); check(pega(1)); for (v in listOf(1500, 800, 1000, 1200)) { check(leva(1, v)); anda(20) }; larga(1); ate(3000, "12 mA") { !vista.subindo(1) && vista.destino[1] == null }; assertEquals(12000, agora.alvo[1])
        /* descer no descanso também vale */
        ate(11000, "descanso") { !agora.puxa(1) }; anda(1500); arrasta(1, 300); ate(100, "3 mA") { agora.alvo[1] == 3000 }
    }

    @Test fun `menos, zerar, sair da tela e perder o toque acabam a subida`() = bancada {
        testado(); ativo()
        for (como in 0..4) {
            comeca(0); check(pega(0)); check(leva(0, 3000)); ate(3000, "8 mA") { agora.alvo[0] >= 8000 }
            when (como) { 0 -> check(baixa(0)); 1 -> check(zera(0)); 2 -> saiDaTela(); 3 -> desiste(0); 4 -> larga(0) }
            if (como == 4) { ate(8000, "largar não acaba: 12 mA") { agora.alvo[0] >= 12000 }; check(zera(0)); anda(300); continue }
            assertFalse("a barra saiu da mão", leva(0, 3000)); assertFalse(vista.subindo(0)); val limite = agora.alvo[0] + 500; anda(300); assertNull("a placa já confirmou", vista.destino[0]); val ficou = agora.alvo[0]
            assertTrue("caso $como: $ficou", when (como) { 0 -> ficou in limite - 1500..limite - 500; 1 -> ficou == 0; else -> ficou in limite - 500..limite }); anda(12000); assertEquals("caso $como", ficou, agora.alvo[0]); assertEquals(ficou / 10, vista.corrente[0])
            if (ficou > 0) { check(zera(0)); anda(200) }
        }
        /* a descida que ainda não tinha saído vai junto */
        arrasta(0, 500); ate(20000, "5 mA") { vista.corrente[0] == 500 && vista.destino[0] == null }; check(pega(0)); check(leva(0, 400)); check(leva(0, 200)); desiste(0); ate(100, "2 mA") { agora.alvo[0] == 2000 }; anda(300); assertNull(vista.destino[0]); assertEquals(200, vista.corrente[0])
        /* o dedo já voltava a subir quando a barra saiu da mão: vale a descida que já tinha saído, e nada sobe de volta */
        arrasta(0, 500); ate(20000, "5 mA") { vista.corrente[0] == 500 && vista.destino[0] == null }; comeca(0); check(pega(0)); check(leva(0, 200)); check(leva(0, 400)); desiste(0); ate(100, "2 mA") { agora.alvo[0] == 2000 }; anda(1500); assertEquals(2000, agora.alvo[0]); assertNull(vista.destino[0]); assertEquals(200, vista.corrente[0])
        assertTrue(eventos.none { it is Evento.Negada })
    }

    @Test fun `a subida espera o repouso e continua na contração seguinte`() = bancada {
        testado(); ativo(); comeca(0); arrasta(0, 3000); val t0 = t; var fora = 0
        while (agora.alvo[0] < 30000) { val a = agora.alvo[0]; passo(); fora = if (agora.puxa(0)) 0 else fora + 5; if (agora.alvo[0] > a && fora > 450) falha("subiu $fora ms depois de acabar"); if (t - t0 > 20000) falha("não chegou") }
        assertTrue("em duas contrações: ${t - t0} ms", t - t0 > 6000); anda(300); assertEquals(listOf(Evento.Corrente(0, 3000)), anotadas())
    }

    @Test fun `por toque a subida espera a contração`() = bancada {
        testado(); ativo(0, umBotaoCada); assertFalse("o + só vale contraindo", sobe(0)); arrasta(0, 500); anda(3000); assertEquals(0, agora.alvo[0]); assertEquals("o ponto fica à espera do toque", 500, vista.ponto(0))
        check(contrai(0)); ate(2500, "5 mA") { agora.alvo[0] == 5000 }; anda(200); assertNull(vista.destino[0]); ate(11000, "descansar") { vista.podeContrair(0) }
        /* não cabe em uma contração: para com ela e continua na próxima */
        arrasta(0, 4500); check(contrai(0)); ate(500, "contrair") { agora.puxa(0) }; ate(8000, "acabar") { !agora.puxa(0) }; anda(450); val parou = agora.alvo[0]; assertTrue("$parou", parou in 20000..35000); anda(2000); assertEquals(parou, agora.alvo[0]); assertEquals(4500, vista.ponto(0))
        ate(5000, "descansar") { vista.podeContrair(0) }; check(contrai(0)); ate(3000, "continuar") { agora.alvo[0] > parou + 3000 }
        /* outro movimento só interrompe */
        check(contrai(1)); ate(1500, "soltar o primeiro") { agora.agora[0] == 0 }; val pausa = agora.alvo[0]; anda(3000); assertEquals(pausa, agora.alvo[0]); assertTrue(vista.subindo(0)); ate(5000, "descansar") { vista.podeContrair(0) }; check(contrai(0)); ate(2000, "continuar") { agora.alvo[0] > pausa }
        /* soltar é desistir da subida */
        check(solta()); assertNull(vista.destino[0]); anda(1500); val fim = agora.alvo[0]; ate(5000, "descansar") { vista.podeContrair(0) }; check(contrai(0)); anda(3000); assertEquals(fim, agora.alvo[0])
        /* escolha esquecida por 2 minutos não vale mais */
        ate(9000, "descansar") { vista.podeContrair(0) }; arrasta(0, 4900); anda(119000); assertTrue(vista.subindo(0)); anda(1500); assertFalse(vista.subindo(0)); check(contrai(0)); anda(3000); assertEquals(fim, agora.alvo[0])
        assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
    }

    @Test fun `o mais durante a subida leva o ponto junto`() = bancada {
        testado(); ativo(); comeca(0); arrasta(0, 1000); anda(300); check(sobe(0)); check(sobe(0)); assertEquals(1100, vista.ponto(0)); ate(4000, "11 mA") { agora.alvo[0] == 11000 }; anda(12000); assertEquals(11000, agora.alvo[0])
        comeca(0); check(pega(0)); check(leva(0, 500)); check(sobe(0)); assertEquals("logo depois de descer", 550, vista.ponto(0)); larga(0); ate(1500, "5,5 mA") { agora.alvo[0] == 5500 && vista.destino[0] == null }; anda(3000); assertEquals(5500, agora.alvo[0])
    }

    @Test fun `o mais conta a partir da descida que ainda não teve resposta`() = bancada(200, 200) {
        testado(); ativo(5); comeca(0); assertEquals(300, vista.corrente[0]); check(pega(0)); check(leva(0, 150)); check(leva(0, 300)); desiste(0)
        assertEquals("a tela ainda não sabe", 300, vista.corrente[0]); check(sobe(0)); anda(1000); assertEquals(2000, agora.alvo[0]); assertEquals(200, vista.corrente[0])
    }

    /** "−" e, assim que a tela deixa, "+": a corrente volta ao mesmo lugar, qualquer que seja o instante. */
    @Test fun `menos e logo mais`() {
        for (k in 0..250 step 10) bancada {
            testado(); ativo(39); comeca(0); arrasta(0, 500); ate(4000, "5 mA") { vista.corrente[0] == 500 && vista.destino[0] == null }; anda(k); check(baixa(0)); ate(300, "poder subir") { vista.podeSubir(0) }
            assertEquals(4500, agora.alvo[0]); check(sobe(0)); anda(800); assertEquals("$k ms", 5000, agora.alvo[0]); assertEquals(500, vista.corrente[0]); assertNull(vista.destino[0])
        }
    }

    /** A descida que ainda esperava a vez não se perde quando a pessoa toca em outra coisa logo depois. */
    @Test fun `a última descida da barra vale também para o menos, para soltar e para o mais`() {
        bancada { testado(); ativo(39); comeca(0); check(pega(0)); check(leva(0, 1500)); passo(); check(leva(0, 500)); check(baixa(0)); anda(500); assertEquals(4500, agora.alvo[0]); assertEquals(450, vista.corrente[0]) }
        bancada {
            testado(); ativo(0, umBotaoCada); check(contrai(0)); arrasta(0, 1000); ate(4000, "10 mA") { agora.alvo[0] == 10000 && vista.destino[0] == null }
            check(pega(0)); check(leva(0, 800)); passo(); check(leva(0, 300)); check(solta()); anda(1500); assertEquals(3000, agora.alvo[0]); assertEquals(300, vista.corrente[0]); assertNull(vista.destino[0]); assertFalse(vista.contraindo(0))
        }
        /* de zero, um "+" pede 1 mA: abaixo disso a placa não solta pulso, e a tela mostraria uma corrente que não existe */
        bancada(60, 60) { testado(); ativo(9); comeca(0); arrasta(0, 0); anda(100); check(sobe(0)); assertEquals(100, vista.ponto(0)); anda(1500); assertEquals(1000, agora.alvo[0]); assertEquals(100, vista.corrente[0]) }
    }

    /** A contração já começa na corrente para onde a pessoa baixou: o toque em "Contrair" espera a placa confirmar, também quando a descida se perdeu e foi de novo. */
    @Test fun `contrair não passa na frente da descida`() {
        for (bloco in listOf(5, 30)) for (furo in listOf(0, 60, 250, 700)) bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 10, ligado = 80, repouso = 10)); check(contrai(0)); arrasta(0, 2500); ate(7000, "25 mA") { agora.alvo[0] == 25000 && vista.destino[0] == null }; ate(12000, "descansar") { vista.podeContrair(0) }
            val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); cortaIda = furo > 0; daqui(furo) { cortaIda = false }
            blocoMs = bloco; check(pega(0)); for (v in listOf(2000, 1500, 1000, 500, 300)) { check(leva(0, v)); anda(15) }; larga(0); val n = eventos.size; check(contrai(0)); val p = agora.pulsos[0]; var maior = 0; repeat(furo / 5 + 300) { passo(); maior = maxOf(maior, agora.entregue[0]) }; assertTrue(eventos.drop(n).none { it is Evento.SemResposta || it is Evento.Negada })
            assertTrue("saíram pulsos", agora.pulsos[0] > p + 10); assertTrue("pulso de $maior décimos de mA, com 3,0 mA na tela e blocos de $bloco ms", maior <= 33); assertEquals(3000, agora.alvo[0])
        }
    }

    /** Com três dedos descendo juntos, nenhuma barra fica esperando as outras duas. */
    @Test fun `três barras descendo dividem a vez`() {
        for ((barras, folga) in listOf(1 to 270, 2 to 380, 3 to 550)) bancada(60, 60) {      /* com uma ordem só no caminho, em vez de duas, passaria */
            testado(); ativo(59, Bancada.AJUSTES.copy(canais = List(CANAIS) { AjusteCanal(true, 16) })); comeca(0); anda(400); for (c in 0 until barras) check(pega(c)); val acima = IntArray(barras)
            for (k in 1..130) { for (c in 0 until barras) check(leva(c, 3000 - 20 * k)); repeat(3) { passo(); for (c in 0 until barras) acima[c] = maxOf(acima[c], agora.alvo[c] / 10 - (3000 - 20 * k)) } }
            assertTrue("$barras barras, acima do dedo em centésimos de mA: ${acima.toList()}", acima.all { it <= folga }); for (c in 0 until barras) larga(c); anda(500); for (c in 0 until barras) assertEquals(4000, agora.alvo[c])
        }
    }

    /** Num rádio lento as descidas não fazem fila: nem a última nem os sinais de vida atrasam. */
    @Test fun `arrastar para baixo com rádio lento`() {
        for ((bloco, barras, prazo) in listOf(Triple(5, 1, 250), Triple(50, 1, 400), Triple(60, 3, 1000), Triple(100, 2, 1500))) bancada {
            testado(); ativo(59, Bancada.AJUSTES.copy(canais = List(CANAIS) { AjusteCanal(true, 16) })); comeca(0); anda(500); blocoMs = bloco; val n = eventos.size
            for (c in 0 until barras) check(pega(c))
            for (k in 1..150) { for (c in 0 until barras) if (!leva(c, 3000 - 18 * k)) falha("a barra $c saiu da mão no passo $k, com blocos de $bloco ms: ${eventos.drop(n)}"); anda(20) }
            for (c in 0 until barras) larga(c)
            ate(prazo, "3 mA com blocos de $bloco ms") { (0 until barras).all { agora.alvo[it] == 3000 } }; anda(2500)
            assertEquals(Fase.ATIVO, vista.fase); val depois = eventos.drop(n); assertTrue("$depois", depois.none { it is Evento.SemResposta || it is Evento.Negada || it is Evento.Caiu })
        }
    }

    /** Só a linha comprida se perde: as respostas chegam, e a tela não sabe mais se o músculo contrai. */
    @Test fun `sem ESTADO nada mais sobe, mesmo com as respostas chegando`() {
        bancada {
            testado(); ativo(9); comeca(0); anda(3500); arrasta(0, 4000); anda(500); semEstado(); val t0 = t; var ultima = t; var fora = 0
            repeat(2400) { val a = agora.alvo[0]; passo(); if (agora.alvo[0] > a) { ultima = t; if (!agora.puxa(0)) fora += agora.alvo[0] - a } }
            assertTrue("subiu até ${ultima - t0} ms depois", ultima - t0 <= 700); assertEquals("no repouso", 0, fora); assertNull(vista.destino[0]); assertFalse(vista.atual)
        }
        /* uma falha curta só faz esperar */
        bancada { testado(); ativo(); comeca(0); arrasta(0, 3000); anda(500); semEstado(); anda(700); val a = agora.alvo[0]; anda(100); assertEquals(a, agora.alvo[0]); desvia = null; ate(20000, "continuar") { agora.alvo[0] == 30000 }; assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta || it is Evento.Caiu }) }
    }

    @Test fun `dois canais sobem juntos, e com 200 ms de demora também`() {
        bancada { testado(); ativo(0, Bancada.AJUSTES.copy(ligado = 100)); comeca(0); arrasta(0, 1500); arrasta(1, 1000); ate(1500, "um passo de cada") { agora.alvo[0] >= 3000 }; assertTrue("${agora.alvo}", kotlin.math.abs(agora.alvo[0] - agora.alvo[1]) <= 1000); ate(5500, "os dois") { agora.alvo[0] == 15000 && agora.alvo[1] == 10000 }; anda(300); assertEquals(setOf(Evento.Corrente(0, 1500), Evento.Corrente(1, 1000)), anotadas().toSet()) }
        bancada(200, 200) { testado(); ativo(); comeca(0); arrasta(0, 1000); ate(25000, "10 mA") { agora.alvo[0] == 10000 }; anda(11000); assertEquals(10000, agora.alvo[0]); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta }) }
        /* um passo de cada, também quando a resposta demora */
        bancada(200, 200) { testado(); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 10)); arrasta(0, 1500); arrasta(1, 1500); var pior = 0; ate(30000, "os dois") { pior = maxOf(pior, kotlin.math.abs(agora.alvo[0] - agora.alvo[1])); agora.alvo[0] == 15000 && agora.alvo[1] == 15000 }; assertTrue("um ficou $pior µA atrás", pior <= 2000) }
    }

    @Test fun `sair da tela para a subida dos três canais`() = bancada {
        testado(); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 10, canais = List(CANAIS) { AjusteCanal(true, 16) })); for (c in 0 until CANAIS) arrasta(c, 3000)
        ate(8000, "4 mA nos três") { agora.alvo.all { it >= 4000 } }; saiDaTela(); anda(300); val v = agora.alvo; anda(5000); assertEquals(v, agora.alvo); assertEquals(List(CANAIS) { null }, vista.destino)
    }

    @Test fun `eletrodo solto ou falta de tensão acabam a subida`() = bancada {
        testado(); ativo(); comeca(0); arrasta(0, 3000); ate(3500, "12 mA") { agora.alvo[0] >= 12000 }; val n = eventos.size
        placa.manda("ohms 1 0"); ate(1500, "avisar") { ultimo<Evento.Soltou>()?.canal == 0 }; assertNull(vista.destino[0]); assertEquals(0, vista.corrente[0]); val depois = eventos.drop(n); assertTrue("$depois", depois.first() is Evento.Corrente && depois.last() == Evento.Soltou(0) && depois.count { it is Evento.Corrente } == 1)
        placa.manda("ohms 1 500"); anda(15000); assertEquals("não volta a subir sozinho", 0, agora.alvo[0]); comeca(0); arrasta(0, 500); ate(3000, "por ordem nova sobe") { agora.alvo[0] == 5000 }; anda(300); assertFalse(vista.estado!!.canais[0].solto)
        /* solto desde o começo: descoberto logo depois dos 6 mA, em qualquer instante entre duas ordens da barra */
        placa.manda("ohms 1 0"); repeat(6) { k -> comeca(0); anda(40 * k); arrasta(0, 3000); ate(500, "ordem aceita apaga o aviso") { !agora.solto(0) }; ate(4000, "descobrir") { agora.solto(0) }; anda(600); assertNull("$k", vista.destino[0]); anda(2000); assertEquals("$k", 0, agora.alvo[0]); assertTrue(vista.estado!!.canais[0].solto) }
        placa.manda("ohms 1 500"); placa.manda("ohms 2 2400"); comeca(1); arrasta(1, 4000); ate(30000, "faltar tensão") { ultimo<Evento.Saturou>()?.canal == 1 }; assertNull(vista.destino[1]); ate(400, "o ESTADO contar também") { !vista.podeEscolher(1) }; val ficou = agora.alvo[1]; anda(15000); assertEquals(ficou, agora.alvo[1]); assertTrue("$ficou", ficou in 12000..15500)
        /* no limite a barra só desce; depois de descer, vale escolher de novo */
        check(pega(1)); check(leva(1, 4000)); assertFalse(vista.subindo(1)); check(leva(1, 1000)); larga(1); ate(200, "10 mA") { agora.alvo[1] == 10000 }; ate(600, "liberar") { vista.podeEscolher(1) }
        assertTrue(eventos.none { it is Evento.Negada })
    }

    @Test fun `baixar quando o eletrodo acaba de soltar não religa o canal`() = bancada {
        testado(); ativo(); var cegas = 0
        repeat(6) { k ->
            placa.manda("ohms 1 500"); anda(300); comeca(0); arrasta(0, 1200); ate(9000, "12 mA") { agora.alvo[0] == 12000 && vista.destino[0] == null }; anda(600 + 45 * k)
            placa.manda("ohms 1 0"); val n = eventos.size; ate(2000, "soltar") { agora.solto(0) }; val sabia = vista.estado!!.canais[0].solto
            if (!sabia) { cegas++; if (k % 2 == 0) arrasta(0, 150) else check(baixa(0)) }; anda(1500); assertEquals("$k", 0, agora.alvo[0]); assertTrue("$k", agora.solto(0)); assertEquals("$k", 1, eventos.drop(n).count { it == Evento.Soltou(0) }); assertEquals(0, vista.corrente[0])
        }
        assertTrue("só $cegas", cegas >= 3); assertTrue(eventos.none { it is Evento.Negada })
    }

    /** A contração foi solta no meio da subida, e a pessoa baixou a barra antes de a tela saber que a placa tinha guardado menos ainda. Quem baixou não quer subir: nem agora, nem no próximo toque, nem com o dedo ainda descendo. */
    @Test fun `um ponto escolhido para baixar nunca vira subida`() {
        for (naMao in listOf(false, true)) { var viu = 0
            for (meio in listOf(15, 60)) for (k in 0..300 step 30) bancada(meio, meio) {
                testado(); ativo(0, umBotaoCada.copy(subida = 30, ligado = 80)); check(contrai(0)); ate(300 + 2 * meio, "contrair") { vista.podeSubir(0) }; arrasta(0, 3000); anda(1800 + k); val pediu = vista.corrente[0]; check(solta()); anda(60); if (vista.corrente[0] != pediu) return@bancada
                val ponto = (pediu - 200) / 50 * 50; check(pega(0)); check(leva(0, ponto)); if (!naMao) larga(0); anda(1500); if (agora.alvo[0] >= ponto * 10) return@bancada; viu++; val ficou = agora.alvo[0]; if (naMao) { check(leva(0, ponto - 50)); larga(0); anda(200) }
                val caso = "a tela mostrava $pediu, a barra desceu para $ponto e a placa tinha guardado $ficou µA, na mão: $naMao"; assertEquals(caso, if (naMao) minOf(ficou / 10, ponto - 50) else ficou / 10, vista.ponto(0)); ate(15000, "descansar") { vista.podeContrair(0) }; check(contrai(0)); repeat(600) { passo(); assertTrue(caso, agora.alvo[0] <= ficou) }
                arrasta(0, ponto); ate(2500, "pegando de novo, sobe") { agora.alvo[0] == ponto * 10 }; assertTrue(eventos.none { it is Evento.Negada })
            }
            assertTrue("só $viu", viu >= 4)
        }
    }

    /** Duas descidas seguidas, e a segunda ainda espera a vez quando a contração acaba. A 2 pulsos por segundo o último pulso foi mais fraco, e a placa guarda menos que o ponto. Ele não vira subida na contração seguinte. */
    @Test fun `a descida que esperava a vez não vira subida`() { var viu = 0
        for (k in 0..90 step 15) for (j in 0..5) bancada {
            testado(); ativo(0, umBotaoCada.copy(frequencia = 2, subida = 0, descida = 0, ligado = 20, repouso = 10)); anda(40 * j); check(contrai(0)); ate(300, "contrair") { agora.puxa(0) }; val t0 = t; ate(300, "a tela saber") { vista.podeSubir(0) }; arrasta(0, 3000)
            anda((1895 + k - (t - t0)).toInt()); val v = vista.corrente[0]; check(pega(0)); check(leva(0, v - 50)); anda(10); check(leva(0, v - 100)); larga(0); ate(600, "acabar") { !agora.puxa(0) }; anda(600); val ficou = agora.alvo[0]; if (ficou >= (v - 100) * 10) return@bancada; viu++
            assertEquals("$k $j", null, vista.destino[0]); ate(9000, "descansar") { vista.podeContrair(0) }; check(contrai(0)); repeat(1500) { passo(); assertTrue("$k $j: ficou $ficou e subiu", agora.alvo[0] <= ficou) }
        }
        assertTrue("só $viu", viu >= 30)
    }

    /** Um "−" em outro canal com "Contrair" ainda sem resposta: o botão não vale de novo, "Soltar" continua valendo, e um toque que se perdeu no rádio não entra na conta das contrações. */
    @Test fun `menos logo depois de contrair não libera outro toque`() {
        for ((perdido, meio, demora) in (40..240 step 50).map { Triple(false, 15, it) } + listOf(Triple(false, 200, 60), Triple(true, 15, 60), Triple(true, 200, 60))) bancada(meio, meio) {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 0, ligado = 40, repouso = 10)); check(contrai(0)); repeat(4) { ate(900, "poder subir") { vista.podeSubir(0) }; check(sobe(0)) }; ate(12000, "pronto") { vista.podeContrair(0) && vista.podeContrair(1) }
            val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); cortaIda = perdido; check(contrai(1)); anda(demora); cortaIda = false; check(baixa(0)); assertTrue(vista.podeSoltar); assertFalse(contrai(1)); if (perdido) assertFalse(contrai(0))
            if (perdido) { ate(1100, "aviso") { ultimo<Evento.SemResposta>()?.ordem == Ordem.CONTRAIR }; assertEquals(listOf(1, 0, 0), vista.contracoes); check(contrai(1)) }
            ate(700, "contrair") { vista.estado!!.canais[1].puxa }; anda(2 * meio); assertEquals(listOf(1, 1, 0), vista.contracoes); assertEquals(2000, agora.alvo[0]); check(solta()); anda(600); assertFalse(agora.puxa(1))
        }
    }

    /** Uma mão baixa a barra devagar e a outra toca em "Contrair". A contração vem assim que a placa confirma o que a tela mostrava na hora do toque, e não espera o dedo parar. */
    @Test fun `contrair com a barra ainda descendo`() {
        for (meio in listOf(15, 60)) for (dura in listOf(300, 1000, 1500)) bancada(meio, meio) {
            testado(); ativo(0, umBotaoCada.copy(frequencia = 25, fase = 200, subida = 0, descida = 10, ligado = 100, repouso = 10)); check(contrai(0)); arrasta(0, 2500); ate(9000, "25 mA") { agora.alvo[0] == 25000 && vista.destino[0] == null }; ate(15000, "descansar") { vista.podeContrair(0) }; anda(300)
            val n = eventos.size; check(pega(0)); check(leva(0, 2300)); val teto = vista.ponto(0); check(contrai(0)); var v = 2300; val t0 = t; var em = -1L
            while (t - t0 < dura) { v -= 20; if (!leva(0, v)) falha("saiu da mão"); repeat(3) { passo(); if (em < 0 && agora.puxa(0)) { em = t - t0; assertTrue("começou com ${agora.alvo[0]}, acima dos $teto da tela", agora.alvo[0] <= teto * 10) } } }; larga(0)
            assertTrue("$meio ms em cada sentido: contraiu depois de $em ms", em in 1..4L * meio + 150); anda(1000); assertEquals(v / 50 * 50 * 10, agora.alvo[0] / 500 * 500); assertTrue("${eventos.drop(n)}", eventos.drop(n).none { it is Evento.SemResposta || it is Evento.Negada })
        }
    }

    @Test fun `parar, cair, calar e acabar a sessão não deixam subida para depois`() {
        fun Bancada.subindo() { comeca(0); check(pega(0)); check(leva(0, 4000)); ate(3000, "8 mA") { agora.alvo[0] >= 8000 } }
        fun Bancada.nada() { assertNull(vista.destino[0]); assertFalse(leva(0, 4000)); assertFalse(pega(0)) }
        bancada { testado(); ativo(); subindo(); check(parar()); nada(); ate(200, "parada confirmada") { vista.parada == Parada.NENHUMA }; desligada(); nada(); ativo(); anda(12000); assertEquals(0, agora.alvo[0]); assertNull(vista.destino[0]); assertFalse("o dedo de antes não vale", leva(0, 4000)) }
        bancada { testado(); ativo(); subindo(); cai(); anda(300); nada(); pareia(); ativo(); anda(12000); assertEquals(0, agora.alvo[0]) }
        bancada { testado(); ativo(); subindo(); cortaVolta = true; val l = linhas; anda(900); assertTrue("uma ordem da barra por vez, e os sinais de vida: ${linhas - l} linhas", linhas - l <= 4); anda(300); assertNull(vista.destino[0]); val a = agora.alvo[0]; assertFalse(vista.atual); nada(); cortaVolta = false; anda(5000); assertTrue(agora.alvo[0] <= a) }
        /* um passo se perdeu no caminho e a conversa seguiu: o ESTADO conta que a placa não ouviu, e a subida continua dali */
        bancada { testado(); ativo(); subindo(); arrasta(1, 3000); cortaIda = true; anda(150); cortaIda = false; ate(40000, "os dois pontos") { agora.alvo[0] == 40000 && agora.alvo[1] == 30000 }; assertTrue("$eventos", eventos.none { it is Evento.SemResposta || it is Evento.Negada }) }
        /* mais de 1 s sem a placa ouvir nada: não se sabe o que ela ouviu, então nada mais sobe */
        bancada { testado(); ativo(); subindo(); arrasta(1, 3000); val l = linhas; ate(500, "um sinal de vida") { linhas > l + 3 }; anda(20); cortaIda = true; anda(1120); cortaIda = false; anda(200); assertTrue("$eventos", eventos.any { it is Evento.SemResposta }); assertNull(vista.destino[0]); assertNull(vista.destino[1]); val a = agora.alvo; anda(12000); assertEquals(a, agora.alvo); assertEquals(Fase.ATIVO, vista.fase) }
        /* calou no repouso, sem ordem no caminho, e voltou antes de a conversa cair */
        bancada { testado(); ativo(); comeca(0); ate(11000, "descanso") { !agora.puxa(0) }; anda(500); arrasta(0, 3000); anda(300); assertEquals(3000, vista.ponto(0)); cortaVolta = true; ate(1300, "ficar sem notícia") { !vista.atual }; cortaVolta = false; ate(750, "voltar") { vista.atual }; assertTrue("a conversa é a mesma", eventos.none { it is Evento.Caiu }); assertNull(vista.destino[0]); anda(12000); assertEquals(0, agora.alvo[0]) }
        bancada { testado(); ativo(); subindo(); placa.manda("parada 1"); ate(400, "parar") { vista.fase == Fase.ESPERA }; nada(); placa.manda("parada 0") }
        bancada { testado(); ativo(0, Bancada.AJUSTES.copy(sessao = 1, descida = 50, ligado = 100)); ate(61000, "perto do fim") { vista.estado!!.restaS == 3 }; assertTrue(vista.estado!!.canais[0].puxa); check(pega(0)); check(leva(0, 5000)); ate(5000, "fim") { agora.fase == Fase.TERMINANDO }; anda(300); val a = agora.alvo[0]; assertTrue("$a", a > 0); assertNull(vista.destino[0]); leva(0, 5000); assertFalse("nada mais sobe", vista.subindo(0))
            if (vista.fase == Fase.TERMINANDO) { check(pega(0)); check(leva(0, 5000)); assertEquals("na rampa final, só para baixo", vista.corrente[0], vista.ponto(0)); check(leva(0, 200)); ate(150, "descer") { agora.alvo[0] <= 2000 } }; ate(6000, "acabar") { vista.fase == Fase.ESPERA }; nada(); assertTrue(eventos.none { it is Evento.Negada }) }
    }
}
