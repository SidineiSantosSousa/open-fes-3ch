package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A barra e os botões da corrente com mensagens que se perdem no rádio, na ida ou na volta. */
class BarraPerdaTest : ComPlaca() {
    /** "−", "Zerar", a barra largada, o toque que o sistema tomou e a saída da tela: a descida que se perde no rádio vai de novo sozinha, sem aviso e com uma linha só no registro. */
    @Test fun `toda descida que se perde no rádio vai de novo`() {
        val jeitos = listOf<Triple<String, Int, Bancada.() -> Unit>>(
            Triple("zerar", 0) { check(zera(0)) }, Triple("menos", 1950) { check(baixa(0)) }, Triple("largar a barra", 700) { arrasta(0, 700) }, Triple("perder o toque", 700) { check(pega(0)); check(leva(0, 700)); desiste(0) },
            Triple("sair da tela", 700) { check(pega(0)); check(leva(0, 700)); saiDaTela() }, Triple("menos com a barra na mão", 650) { check(pega(0)); check(leva(0, 700)); check(baixa(0)) })
        /* meio: quanto o rádio leva em cada sentido. Num rádio lento a segunda ordem espera mais, até saber que a primeira se perdeu */
        for ((meio, furo, prazo) in listOf(Triple(15, 60, 400), Triple(15, 250, 400), Triple(15, 700, 400), Triple(50, 60, 500), Triple(100, 60, 900), Triple(200, 60, 1400))) for ((nome, fim, faz) in jeitos) for (naVolta in listOf(false, true)) bancada(meio, meio) {
            testado(); ativo(39); comeca(0); val l = linhas; ate(500, "um sinal de vida, para o furo caber no 1,5 s da placa") { linhas > l }; anda(meio + 25)
            val caso = "$nome, $meio ms em cada sentido, furo de $furo ms, na volta: $naVolta"; val n = eventos.size; if (naVolta) cortaVolta = true else cortaIda = true
            faz(); anda(furo); cortaIda = false; cortaVolta = false; if (!naVolta) assertEquals("se perdeu: $caso", 20000, agora.alvo[0])
            ate(prazo, caso) { agora.alvo[0] == fim * 10 }; anda(2000); assertEquals(caso, fim, vista.corrente[0]); assertNull(caso, vista.destino[0]); assertEquals(caso, fim * 10, agora.alvo[0]); assertEquals(caso, listOf(Evento.Corrente(0, fim)), eventos.drop(n))
        }
        /* mudo dos dois lados por quase 1 s, no limite de a placa parar sozinha */
        for (furo in listOf(850, 900, 950, 1000)) bancada {
            testado(); ativo(39); comeca(0); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); check(pega(0)); cortaIda = true; cortaVolta = true; check(leva(0, 500)); larga(0); anda(furo); cortaIda = false; cortaVolta = false
            ate(700, "5 mA depois de $furo ms mudo dos dois lados") { agora.alvo[0] == 5000 }; anda(1500); assertEquals(Fase.ATIVO, agora.fase); assertEquals(500, vista.corrente[0]); assertNull(vista.destino[0])
        }
    }

    /** "Soltar" que se perde também vai de novo, e nunca solta a contração seguinte. */
    @Test fun `soltar que se perde no rádio vai de novo`() {
        val longa = umBotaoCada.copy(frequencia = 25, fase = 200, subida = 10, descida = 10, ligado = 600, repouso = 20, sessao = 20)
        for ((meio, furo, prazo) in listOf(Triple(15, 60, 400), Triple(15, 250, 400), Triple(15, 700, 400), Triple(100, 60, 900), Triple(200, 60, 1400))) for (naVolta in listOf(false, true)) for (outro in listOf(false, true)) bancada(meio, meio) {
            testado(); ativo(0, longa); check(contrai(0)); ate(900 + 2 * meio, "contrair") { vista.podeSubir(0) }; arrasta(0, 500); ate(9000, "5 mA") { agora.alvo[0] == 5000 && vista.destino[0] == null }; val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(meio + 25)
            val caso = "$meio ms em cada sentido, furo de $furo ms, na volta: $naVolta"; val n = eventos.size; if (naVolta) cortaVolta = true else cortaIda = true
            check(solta()); anda(furo); cortaIda = false; cortaVolta = false; if (!naVolta) assertTrue("se perdeu: $caso", agora.puxa(0)); ate(prazo, "soltar, $caso") { !agora.puxa(0) }
            /* um botão de outro movimento vale assim que a placa confirma, e o mesmo botão depois do descanso */
            val b = if (outro) 1 else 0; ate(4000 + 2 * meio, "contrair o botão ${b + 1}, $caso") { contrai(b) }; ate(1500 + 2 * meio, "começar") { agora.puxa(b) }; val l2 = linhas; anda(5000); assertTrue("a contração nova foi solta, $caso", agora.puxa(b)); assertTrue("só sinais de vida: ${linhas - l2} linhas", linhas - l2 <= 14)
            assertTrue("$caso: ${eventos.drop(n)}", eventos.drop(n).none { it is Evento.SemResposta || it is Evento.Negada })
        }
        /* a placa não ouviu nada por 1 s, e a pessoa pede o outro movimento assim que a tela deixa: o "Soltar" de antes não volta para soltar a contração nova */
        bancada {
            testado(); ativo(0, longa); check(contrai(0)); ate(900, "contrair") { vista.podeSubir(0) }; val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40)
            cortaIda = true; check(solta()); ate(1100, "desistir da resposta") { vista.podeContrair(1) }; cortaIda = false; assertTrue(agora.puxa(0)); check(contrai(1))
            ate(300, "trocar de movimento") { agora.puxa(1) && !agora.puxa(0) }; anda(5000); assertTrue("o Soltar de antes soltou a contração nova", agora.puxa(1))
        }
        /* logo depois de "Contrair", antes de a tela ver a contração */
        for (k in 60..300 step 40) bancada {
            testado(); ativo(0, longa); check(contrai(0)); anda(k); cortaIda = true; check(solta()); anda(60); cortaIda = false; anda(700); assertFalse("solto aos $k ms", agora.puxa(0)); anda(1500); assertFalse(agora.puxa(0)); assertTrue(eventos.none { it is Evento.SemResposta || it is Evento.Negada })
        }
    }

    /** Só as respostas se perdem. O ESTADO conta o que a placa já ouviu: a barra continua na mão, nada avisa à toa, e o registro tem a linha. */
    @Test fun `resposta perdida não tira a barra da mão`() {
        bancada {
            testado(); ativo(39, Bancada.AJUSTES.copy(ligado = 200, repouso = 10)); comeca(0); semResposta(); val n = eventos.size; check(pega(0)); check(leva(0, 1500)); anda(1200); assertEquals(15000, agora.alvo[0]); check(leva(0, 1000)); ate(100, "10 mA") { agora.alvo[0] == 10000 }; anda(1200)
            check(leva(0, 1200)); ate(3000, "subir devagar também vale") { agora.alvo[0] == 12000 }; larga(0); anda(400); assertEquals(listOf(Evento.Corrente(0, 1200)), eventos.drop(n)); assertNull(vista.destino[0])
            assertTrue(sobe(0)); ate(100, "+") { agora.alvo[0] == 12500 }; anda(1200); assertEquals(1250, vista.corrente[0]); check(baixa(0)); anda(1200); assertEquals(listOf(1200, 1250, 1200).map { Evento.Corrente(0, it) }, eventos.drop(n))
        }
    }

    /** O eletrodo soltou, e o ESTADO que conta isso se perdeu. A resposta que chega depois não vale como notícia: a placa só religa o canal por ordem de quem já sabe. */
    @Test fun `eletrodo solto com a notícia perdida não religa o canal`() {
        for (como in 0..4) bancada {
            testado(); ativo(); comeca(0); arrasta(0, 1200); ate(9000, "12 mA") { agora.alvo[0] == 12000 && vista.destino[0] == null }; anda(600); val n = eventos.size
            placa.manda("ohms 1 0"); ate(2000, "soltar") { agora.solto(0) }; semEstado(); anda(260); assertFalse("a tela não pode saber", vista.estado!!.canais[0].solto); check(baixa(0)); anda(40); assertEquals("a resposta já conta", 0, vista.corrente[0])
            when (como) { 0 -> baixa(0); 1 -> arrasta(0, 200); 2 -> arrasta(0, 100); 3 -> zera(0); 4 -> sobe(0) }
            anda(60); assertEquals("caso $como", 0, agora.alvo[0]); desvia = null; anda(1500); assertEquals("caso $como", 0, agora.alvo[0]); assertTrue(agora.solto(0)); assertEquals("caso $como", listOf<Evento>(Evento.Soltou(0)), eventos.drop(n).filter { it !is Evento.Saturou })
        }
    }

    /** Placa com defeito, que zera o canal de novo poucos pulsos depois de cada subida. O ESTADO do meio, com o aviso apagado, se perde, sozinho ou com a resposta da ordem: o canal zerado ainda é notícia nova, e a barra não o religa sozinha. */
    @Test fun `eletrodo solto outra vez com a notícia do meio perdida`() {
        for (hz in listOf(20, 35, 50, 100)) for (k in 0 until 250 step 50) for (asDuas in listOf(false, true)) bancada {
            val caso = "$hz Hz, $k ms, perde também a resposta: $asDuas"; testado(); ativo(0, Bancada.AJUSTES.copy(frequencia = hz, subida = 0, descida = 0, ligado = 600, repouso = 10))
            placa.manda("defeito satura_preso 1 1"); toca(0); ate(4000, "zerar") { vista.estado!!.canais[0].solto }; anda(700 + k); val n = eventos.size; var estados = 0; var respostas = 0
            soChega { q ->
                if (q.tipo == Tipo.ESTADO && estados == 0 && !Estado.le(q.dados)!!.canais[0].solto) { estados++; false }
                else if (asDuas && q.tipo == Tipo.RESPOSTA && q.dados.u8(0) == Tipo.CORRENTE && respostas == 0) { respostas++; false }
                else true
            }
            var subidas = 0; var antes = 0; arrasta(0, 500); repeat(600) { passo(); val a = agora.alvo[0]; if (a > 0 && antes == 0) subidas++; antes = a }
            assertEquals(caso, listOf(1, if (asDuas) 1 else 0), listOf(estados, respostas)); assertEquals(caso, listOf(1, 0), listOf(subidas, antes)); assertNull(caso, vista.destino[0])
            assertEquals("$caso: ${eventos.drop(n)}", listOf<Evento>(Evento.Soltou(0)), eventos.drop(n).filter { it is Evento.Soltou })
        }
    }

    /** O canal estava marcado como solto, e o eletrodo voltou ao lugar. A primeira ordem de subir se perde na ida: a placa nem soube dela, e não zerou nada. Nenhum aviso, e o ponto da barra continua valendo. */
    @Test fun `subida que se perde na ida não vira eletrodo solto`() {
        for (barra in listOf(true, false)) for (k in 0 until 250 step 50) bancada {
            val caso = "barra: $barra, $k ms"; testado(); ativo(0, Bancada.AJUSTES.copy(subida = 0, descida = 0, ligado = 600, repouso = 10)); arrasta(0, 900); placa.manda("ohms 1 0"); ate(6000, "soltar") { vista.estado!!.canais[0].solto }
            placa.manda("ohms 1 500"); anda(700 + k); val n = eventos.size; cortaIda = true; if (barra) arrasta(0, 500) else check(sobe(0)); anda(15); cortaIda = false; anda(5000)
            assertEquals(caso, emptyList<Evento>(), eventos.drop(n).filter { it is Evento.Soltou }); assertEquals(caso, if (barra) 5000 else 0, agora.alvo[0])
        }
    }

    /** A ordem cruza no rádio com o ESTADO que conta a perda, a placa a recusa, e só a recusa se perde: uma perda de contato, um aviso. */
    @Test fun `recusa perdida não repete o aviso`() { var cruzou = 0
        for (j in 0..4) for (k in listOf(0, 50)) bancada(15 + 5 * j, 15) {
            testado(); ida = 15; ativo(0, Bancada.AJUSTES.copy(subida = 0, descida = 0, ligado = 600, repouso = 10)); placa.manda("ohms 1 0"); anda(k); val n = eventos.size
            soChega { q -> if (q.tipo == Tipo.RESPOSTA && q.dados.u8(0) == Tipo.CORRENTE && q.dados.u8(1) == Resultado.ESTADO.ordinal && vista.estado!!.canais[0].solto) { cruzou++; false } else true }
            arrasta(0, 1500); anda(3500); assertEquals("$j, $k", listOf<Evento>(Evento.Soltou(0)), eventos.drop(n).filter { it is Evento.Soltou })
        }
        assertTrue("sem cruzamento o teste não prova nada: $cruzou", cruzou >= 2)
    }

    /** Por toque, com o canal marcado como solto: o "+" chega quando a contração já acabou, a placa recusa, e só a recusa se perde. Se o ESTADO seguinte vem antes de a corrente poder chegar a 1 mA, o aviso é o de antes. Mais tarde não há como saber, e aí o app avisa. */
    @Test fun `mais recusado no fim da contração não vira eletrodo solto`() { var cedo = 0
        for (j in 0 until 20) bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 0, ligado = 50, repouso = 10)); check(contrai(0)); ate(3000, "contrair") { vista.estado!!.canais[0].puxa }; arrasta(0, 900); placa.manda("ohms 1 0"); ate(6000, "soltar") { vista.estado!!.canais[0].solto }
            placa.manda("ohms 1 500"); ate(20000, "poder contrair") { vista.podeContrair(0) }; check(contrai(0)); ate(3000, "contrair de novo") { vista.estado!!.canais[0].puxa }; val comecou = t; while (t - comecou < 4700 + 15 * j && vista.podeSubir(0)) passo(); if (!vista.podeSubir(0)) return@bancada
            val n = eventos.size; val foi = t; var recusas = 0; var contou = 0L
            soChega { q -> if (q.tipo == Tipo.RESPOSTA && q.dados.u8(0) == Tipo.CORRENTE && q.dados.u8(1) == Resultado.SEM_CONTRACAO.ordinal && recusas == 0) { recusas++; false } else { if (q.tipo == Tipo.ESTADO && recusas == 1 && contou == 0L) contou = t; true } }
            check(sobe(0)); anda(2000); if (recusas == 0 || contou - foi >= 200) return@bancada
            cedo++; assertEquals("$j: ESTADO ${contou - foi} ms depois do toque", emptyList<Evento>(), eventos.drop(n).filter { it is Evento.Soltou }); assertEquals(0, agora.alvo[0])
        }
        assertTrue("poucos casos: $cedo", cedo >= 5)
    }

    /** Baixar é sempre seguro: a descida da barra que se perdeu no caminho vai de novo. Só um silêncio de mais de 1 s vira aviso. */
    @Test fun `a descida da barra que se perde no rádio vai de novo`() {
        for ((furo, prazo, avisos) in listOf(Triple(50, 400, 0), Triple(250, 400, 0), Triple(700, 400, 0), Triple(1060, 400, 1))) bancada {
            testado(); ativo(39); comeca(0); val l = linhas; ate(500, "um sinal de vida, para o furo caber no 1,5 s da placa") { linhas > l }; anda(40)
            val n = eventos.size; check(pega(0)); cortaIda = true; check(leva(0, 700)); anda(furo); cortaIda = false; larga(0); assertEquals("se perdeu", 20000, agora.alvo[0])
            ate(prazo, "7 mA depois de um furo de $furo ms") { agora.alvo[0] == 7000 }; anda(1500); assertEquals(700, vista.corrente[0]); assertNull(vista.destino[0]); assertEquals("$furo ms", avisos, eventos.drop(n).count { it is Evento.SemResposta }); assertEquals(Fase.ATIVO, vista.fase)
        }
        /* um rádio rápido que de repente leva um quarto de segundo não perdeu nada: a descida vai uma vez só */
        bancada {
            testado(); ativo(39); comeca(0); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(20); ida = 115; volta = 115; val n = linhas; check(pega(0)); check(leva(0, 1000)); larga(0)
            anda(290); assertEquals(1000, vista.corrente[0]); assertEquals("uma ordem", 1, linhas - n)
        }
        /* três barras num furo de mais de 1 s: um aviso só, e as três chegam */
        bancada {
            testado(); ativo(29, Bancada.AJUSTES.copy(ligado = 200, canais = List(CANAIS) { AjusteCanal(true, 16) })); comeca(0); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); val n = eventos.size; for (c in 0 until 3) check(pega(c))
            cortaIda = true; daqui(1060) { cortaIda = false }; for (k in 1..40) { for (c in 0 until 3) if (!leva(c, 1500 - 25 * k)) falha("a barra $c saiu da mão no passo $k"); anda(30) }; for (c in 0 until 3) larga(c)
            ate(400, "5 mA nas três") { agora.alvo.all { it == 5000 } }; anda(1500); assertEquals(List(3) { 500 }, vista.corrente); assertEquals(1, eventos.drop(n).count { it is Evento.SemResposta }); assertEquals(Fase.ATIVO, vista.fase)
        }
        /* o rádio fica mudo no meio de um arrasto para baixo, por mais ou menos tempo e em qualquer altura dele */
        for (furo in 60..400 step 85) for (quando in 0..110 step 55) bancada {
            testado(); ativo(39); comeca(0); val n = eventos.size; check(pega(0))
            daqui(quando) { cortaIda = true }; daqui(quando + furo) { cortaIda = false }
            for (k in 1..60) { if (!leva(0, 2000 - 25 * k)) falha("saiu da mão no passo $k"); anda(10) }; larga(0)
            ate(500, "5 mA, mudo por $furo ms aos $quando") { agora.alvo[0] == 5000 }; anda(1500); assertEquals(500, vista.corrente[0]); assertEquals(Fase.ATIVO, vista.fase); assertTrue(eventos.drop(n).none { it is Evento.SemResposta || it is Evento.Negada })
        }
    }

    /** Sem resposta, sem notícia ou com a pessoa em outra coisa: a descida que ainda esperava a vez sai do mesmo jeito. */
    @Test fun `a descida que espera a vez nunca fica para trás`() {
        /* as duas primeiras se perderam e a terceira esperava */
        bancada { testado(); ativo(39); comeca(0); check(pega(0)); cortaIda = true; for (v in listOf(1600, 1200, 800)) { check(leva(0, v)); anda(110) }; cortaIda = false; larga(0); assertEquals(20000, agora.alvo[0]); ate(500, "8 mA") { agora.alvo[0] == 8000 }; anda(1500); assertEquals(8000, agora.alvo[0]) }
        /* a volta ficou muda: o app não sabe se a placa ouviu */
        bancada {
            testado(); ativo(39); comeca(0); cortaVolta = true; anda(400); check(pega(0)); for (v in listOf(1600, 1200, 800)) { check(leva(0, v)); anda(110) }; larga(0)
            ate(700, "ficar sem notícia") { !vista.atual }; anda(60); assertEquals(8000, agora.alvo[0]); cortaVolta = false; ate(400, "a notícia voltar") { vista.atual }; anda(60); assertNull(vista.destino[0]); assertEquals(800, vista.corrente[0])
        }
        /* a mesma volta muda, com três descidas sem resposta e mais uma à espera quando a notícia fica velha: depois disso o app não manda mais nada */
        bancada {
            testado(); ativo(39); comeca(0); val e = vista.estado; ate(400, "um ESTADO") { vista.estado !== e }; cortaVolta = true; anda(400); check(pega(0)); for (v in listOf(1600, 1200, 800)) { check(leva(0, v)); anda(110) }
            anda(170); check(leva(0, 500)); anda(20); assertEquals("ainda espera", 8000, agora.alvo[0]); assertTrue(vista.atual)
            ate(200, "ficar sem notícia") { !vista.atual }; anda(60); assertEquals(5000, agora.alvo[0]); cortaVolta = false; ate(400, "a notícia voltar") { vista.atual }; anda(60); assertNull(vista.destino[0]); assertEquals(500, vista.corrente[0])
        }
        /* duas a caminho num rádio lento, e então o sistema toma o toque, a pessoa sai da tela, solta ou toca em "−" */
        for (como in 0..3) bancada {
            testado(); ativo(0, umBotaoCada.copy(ligado = 200, repouso = 10)); check(contrai(0)); ate(900, "contrair") { vista.podeSubir(0) }; arrasta(0, 2000); ate(15000, "20 mA") { agora.alvo[0] == 20000 && vista.destino[0] == null }; anda(500); assertTrue(vista.contraindo(0)); ida = 200; volta = 200; anda(1000)
            check(pega(0)); for (v in listOf(1600, 1200)) { check(leva(0, v)); anda(110) }; check(leva(0, 800))
            when (como) { 0 -> desiste(0); 1 -> saiDaTela(); 2 -> check(solta()); 3 -> check(baixa(0)) }
            anda(1500); assertEquals("caso $como", if (como == 3) 7500 else 8000, agora.alvo[0]); assertEquals(agora.alvo[0] / 10, vista.corrente[0]); assertNull(vista.destino[0])
        }
        /* desceu, voltou um pouco com a ordem ainda no caminho, e o toque se perdeu: fica a descida, e nada sobe */
        for (como in 0..1) bancada {
            testado(); ativo(39, Bancada.AJUSTES.copy(ligado = 200, repouso = 20)); comeca(0); ida = 200; volta = 200; anda(1000); check(pega(0)); check(leva(0, 800)); check(leva(0, 1000))
            if (como == 0) desiste(0) else saiDaTela(); anda(1500); assertEquals(8000, agora.alvo[0]); assertEquals(800, vista.corrente[0]); assertNull(vista.destino[0])
        }
        /* a barra foi e voltou ao começo com um passo de subida no caminho: vale onde o dedo parou */
        for (de in listOf(0, 1000)) for (como in 0..2) for (depois in listOf(5, 10, 20, 40, 60)) bancada {
            testado(); ativo(if (de == 0) 0 else 19); comeca(0); anda(300); assertEquals(de * 10, agora.alvo[0]); check(pega(0)); check(leva(0, 2000)); anda(depois); check(leva(0, de))
            when (como) { 0 -> larga(0); 1 -> saiDaTela(); 2 -> desiste(0) }
            anda(1000); assertEquals("caso $como, $depois ms", de * 10, agora.alvo[0]); assertEquals(de, vista.corrente[0]); assertNull(vista.destino[0])
        }
    }

    /** O toque que espera uma descida não sobrevive a nada que mude a vontade da pessoa, e sem confirmação a contração não vem. */
    @Test fun `contrair que espera a descida`() {
        fun Bancada.espera(menos: Boolean) {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 10, ligado = 80, repouso = 10)); check(contrai(0)); arrasta(0, 1500); ate(7000, "15 mA") { agora.alvo[0] == 15000 && vista.destino[0] == null }; ate(12000, "descansar") { vista.podeContrair(0) }
            val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); cortaIda = true; if (menos) check(baixa(0)) else arrasta(0, 500); check(contrai(0)); assertEquals(Ordem.CONTRAIR, vista.esperando); assertFalse("um toque só", contrai(1)); anda(60)
        }
        for (menos in listOf(false, true)) {
            /* um toque em "−" e logo outro em "Contrair", com o rádio bom ou não */
            bancada { espera(menos); cortaIda = false; ate(700, "contrair") { agora.puxa(0) }; assertEquals(if (menos) 14500 else 5000, agora.alvo[0]); anda(500); assertEquals(listOf(2, 0, 0), vista.contracoes); assertTrue(eventos.none { it is Evento.SemResposta || it is Evento.Negada }) }
            /* soltar, sair da tela e parar acabam a espera; a descida vai do mesmo jeito */
            for (como in 0..2) bancada {
                espera(menos); when (como) { 0 -> check(solta()); 1 -> saiDaTela(); 2 -> check(parar()) }; assertNotEquals(Ordem.CONTRAIR, vista.esperando); cortaIda = false; anda(3000); assertFalse("caso $como", agora.puxa(0)); assertEquals(listOf(1, 0, 0), eventos.filterIsInstance<Evento.Contracoes>().lastOrNull()?.vezes ?: vista.contracoes)
                if (como < 2) { assertEquals(if (menos) 14500 else 5000, agora.alvo[0]); check(contrai(0)); ate(300, "contrair depois") { agora.puxa(0) } }
            }
            /* a placa não ouviu nada por mais de 1 s: avisa, e a contração não vem depois */
            bancada { espera(menos); anda(1000); assertEquals(1, eventos.count { it == Evento.SemResposta(Ordem.CONTRAIR) }); cortaIda = false; anda(3000); assertFalse(agora.puxa(0)); assertEquals(Fase.ATIVO, vista.fase); assertEquals(if (menos) 14500 else 5000, agora.alvo[0]) }
        }
        /* o tempo da sessão acaba com o toque esperando: ele some, sem aviso */
        bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 10, ligado = 80, repouso = 10, sessao = 1)); val t0 = t; check(contrai(0)); arrasta(0, 1500); ate(7000, "15 mA") { agora.alvo[0] == 15000 && vista.destino[0] == null }; while (t < t0 + 59600) passo()
            cortaIda = true; check(baixa(0)); check(contrai(0)); anda(850); assertNotEquals("a sessão acabou", Fase.ATIVO, vista.fase); assertNotEquals(Ordem.CONTRAIR, vista.esperando); cortaIda = false; anda(5000); assertEquals(Motivo.FIM_SESSAO, ultimo<Evento.Parou>()!!.estado.motivo); assertTrue("$eventos", eventos.none { it == Evento.SemResposta(Ordem.CONTRAIR) })
        }
    }

    private val longa = umBotaoCada.copy(frequencia = 25, fase = 200, subida = 10, descida = 10, ligado = 600, repouso = 20, sessao = 20)
    /** Uma contração do botão [b], com o canal dele em [v], e o descanso inteiro. */
    private fun Bancada.repousa(b: Int, v: Int) { check(contrai(b)); ate(2900, "contrair") { vista.podeSubir(b) }; arrasta(b, v); ate(20000, "$v") { agora.alvo[b] == v * 10 && vista.destino[b] == null }; check(solta()); ate(9000, "descansar") { vista.podeContrair(b) }; anda(500) }

    /** O rádio fica mudo pouco mais de 1 s: "Soltar" se perde, e o "Contrair" de outro canal, que também soltaria este, se perde atrás dele. O canal não pode ficar contraindo. */
    @Test fun `soltar se perde e o contrair seguinte também`() {
        for (outro in listOf(false, true)) for (furo in listOf(1050, 1100, 1150)) bancada {
            testado(); ativo(0, longa); check(contrai(0)); ate(900, "contrair") { vista.podeSubir(0) }; arrasta(0, 500); ate(9000, "5 mA") { agora.alvo[0] == 5000 && vista.destino[0] == null }
            anda(500); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(40); cortaIda = true; daqui(furo) { cortaIda = false }; check(solta()); if (outro) { ate(1100, "poder tocar no outro") { vista.podeContrair(1) }; check(contrai(1)) }
            ate(2500, "soltar, mudo por $furo ms") { !agora.puxa(0) }; anda(2000); assertFalse(agora.puxa(0)); assertFalse("a contração que se perdeu não vem depois", agora.puxa(1)); assertEquals(Fase.ATIVO, agora.fase); if (outro) assertTrue(eventos.any { it == Evento.SemResposta(Ordem.CONTRAIR) })
        }
        /* o rádio volta a tempo de a contração do outro canal chegar: ela já solta este, e o "Soltar" de antes não a solta */
        for (meio in listOf(15, 60)) for (mais in 0..200 step 50) bancada(meio, meio) {
            testado(); ativo(0, longa); check(contrai(0)); ate(900, "contrair") { vista.podeSubir(0) }; anda(500); val l = linhas; ate(500, "um sinal de vida") { linhas > l }; anda(10); cortaIda = true; check(solta()); ate(1100, "poder tocar no outro") { vista.podeContrair(1) }; anda(mais); assertTrue(agora.puxa(0)); cortaIda = false; check(contrai(1))
            ate(400, "contrair o outro") { agora.puxa(1) }; assertFalse(agora.puxa(0)); anda(5000); assertTrue("ninguém pediu para soltar este", agora.puxa(1)); assertEquals(listOf(1, 1, 0), vista.contracoes); assertEquals(listOf<Evento>(Evento.SemResposta(Ordem.SOLTAR)), eventos.filter { it is Evento.SemResposta || it is Evento.Negada })
        }
    }

    /** "Soltar" logo depois de "Contrair", antes de a resposta chegar, e só o "Soltar" se perde. A resposta da contração não o dá por cumprido: ele vai de novo. */
    @Test fun `a contração de antes não apaga o soltar perdido`() {
        for (meio in listOf(40, 60, 100)) for (semVolta in listOf(false, true)) bancada(meio, meio) {
            testado(); ativo(0, longa); if (semVolta) semResposta(); check(contrai(0)); anda(45); cortaIda = true; check(solta()); anda(60); cortaIda = false; ate(meio + 60, "contrair") { agora.puxa(0) }
            ate(8 * meio + 900, "soltar, com $meio ms em cada sentido, sem as respostas: $semVolta") { !agora.puxa(0) }; anda(1500); assertFalse(agora.puxa(0)); assertTrue("$eventos", eventos.none { it is Evento.Negada || it is Evento.SemResposta }); desvia = null
        }
    }

    /** Com a volta muda por quase 1 s, "−" e "Contrair" foram aceitos e a contração não veio: a pessoa fica sabendo. */
    @Test fun `o toque que esperava e ficou sem notícia avisa`() { var mudos = 0
        for (osDois in listOf(false, true)) for (furo in listOf(800, 950)) for (x in listOf(20, 250, 600)) for (j in 0..3) bancada {
            testado(); ativo(0, longa); repousa(0, 400); anda(j * 65); val e = vista.estado; ate(400, "um ESTADO") { vista.estado !== e }; val n = eventos.size; val p = agora.pulsos[0]
            anda(150); cortaVolta = true; cortaIda = osDois; daqui(furo) { cortaVolta = false; cortaIda = false }; anda(x); if (!baixa(0) || !contrai(0)) return@bancada; anda(3000); val avisos = eventos.drop(n)
            if (agora.pulsos[0] == p) { mudos++; assertTrue("mudo por $furo ms, os dois lados: $osDois, $x, $j: $avisos", avisos.any { it == Evento.SemResposta(Ordem.CONTRAIR) || it is Evento.Caiu }) } else assertTrue("$avisos", avisos.none { it == Evento.SemResposta(Ordem.CONTRAIR) })
        }
        assertTrue("só $mudos", mudos >= 8)
    }

    /** Só a resposta do "Contrair" se perde: a placa contrai e o ESTADO mostra. A contração conta, o ponto escolhido continua valendo, e ninguém lê que o aparelho não respondeu. */
    @Test fun `a contração vale sem a resposta dela`() {
        for (inicio in listOf(0, 15)) for (meio in listOf(15, 60)) bancada(meio, meio) {
            testado(); ativo(0, longa.copy(repouso = 30, canais = listOf(AjusteCanal(true, 16, inicio = inicio), AjusteCanal(true, 16, botao = 1), AjusteCanal()))); repousa(0, 300); val n = eventos.size; semResposta(); daqui(2 * meio + 60) { desvia = null }
            arrasta(0, 700); check(contrai(0)); ate(3000, "7 mA") { agora.alvo[0] == 7000 }; anda(1500); assertEquals(listOf(2, 0, 0), vista.contracoes); assertEquals(listOf<Evento>(Evento.Corrente(0, 700)), eventos.drop(n)); check(solta()); ate(500, "soltar") { !agora.puxa(0) }
        }
    }

    /** Mais de 1 s sem resposta no meio da subida: a barra continua na mão, mas só baixa, até a pessoa pegar de novo. */
    @Test fun `depois de uma ordem sem resposta o mesmo arrasto só baixa`() = bancada {
        testado(); ativo(); comeca(0); val l = linhas; ate(500, "um sinal de vida, a cada 400 ms") { linhas > l }; val t0 = t; check(pega(0)); check(leva(0, 4500)); while (t < t0 + 1240) passo(); cortaIda = true
        ate(1300, "desistir da resposta") { eventos.any { it == Evento.SemResposta(Ordem.CORRENTE) } }; cortaIda = false; assertNull(vista.destino[0]); val tem = agora.alvo[0]; assertTrue("$tem", tem in 5000..12000)
        check(leva(0, 3000)); anda(1000); assertEquals("não sobe mais", tem, agora.alvo[0]); check(leva(0, 400)); ate(200, "4 mA") { agora.alvo[0] == 4000 }; check(leva(0, 3000)); anda(1000); assertEquals(4000, agora.alvo[0]); larga(0); arrasta(0, 600); ate(9000, "pegar de novo sobe") { agora.alvo[0] == 6000 }
    }

    /** O rádio fica lento de repente, e a descida vai de novo antes de a primeira resposta chegar. A placa ouve as duas, e o registro tem uma linha só. */
    @Test fun `a descida repetida conta uma vez`() {
        for (depois in listOf(120, 160, 200, 240)) for (zerar in listOf(false, true)) bancada {
            testado(); ativo(39); comeca(0); arrasta(0, 500); ate(4000, "5 mA") { vista.corrente[0] == 500 && vista.destino[0] == null }; anda(300); ida = depois; volta = depois; val n = eventos.size
            if (zerar) check(zera(0)) else arrasta(0, 300); anda(2500); assertEquals("$depois ms", listOf(Evento.Corrente(0, if (zerar) 0 else 300)), eventos.drop(n)); assertEquals(if (zerar) 0 else 3000, agora.alvo[0])
        }
    }

    /** A descida chegou e só a resposta se perdeu, com o dedo já voltando a subir: o que vai de novo não sobe a corrente de uma vez. */
    @Test fun `a descida repetida não sobe a corrente de volta`() = bancada {
        testado(); ativo(39); comeca(0); arrasta(0, 500); ate(4000, "5 mA") { vista.corrente[0] == 500 && vista.destino[0] == null }
        val l = linhas; ate(500, "um sinal de vida, para o furo caber no 1,5 s da placa") { linhas > l }; anda(40)
        check(pega(0)); cortaVolta = true; check(leva(0, 200)); anda(50); assertEquals(2000, agora.alvo[0]); check(leva(0, 400)); daqui(700) { cortaVolta = false }
        var antes = agora.alvo[0]; repeat(800) { passo(); val a = agora.alvo[0]; assertTrue("de $antes para $a de uma vez", a - antes <= 500); antes = a }
        assertEquals("depois sobe aos poucos até o dedo", 4000, antes); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
    }

    /** Perto de 1 s sem ouvir nada, ou mais, logo depois do toque: não se sabe se ele valeu, e quem diz é a volta das notícias. Se valeu, entra na conta e não há aviso. Se a ordem se perdeu, o aviso vem. */
    @Test fun `contrair e o app fica sem ouvir a placa`() { var viu = 0
        for ((meio, furo) in listOf(15 to 1120, 15 to 940, 100 to 800, 100 to 860)) for (perdido in listOf(false, true)) for (k in 0..240 step 20) bancada(meio, meio) {
            testado(); ativo(0, umBotaoCada.copy(ligado = 40, repouso = 10)); anda(300 + k); cortaVolta = true; cortaIda = perdido; check(contrai(0)); anda(60); cortaIda = false; anda(furo - 60); if (furo > 1100) assertFalse(vista.atual); cortaVolta = false; anda(900)
            if (agora.fase == Fase.ATIVO) { viu++; assertEquals(if (perdido) 0 else 1, vista.contracoes[0]); assertEquals("$meio, $furo, $k: $eventos", perdido, eventos.any { it is Evento.SemResposta }); assertEquals(!perdido, vista.contraindo(0)) }
        }
        assertTrue("$viu", viu >= 40)      /* nas outras a placa já tinha parado sozinha */
    }
}
