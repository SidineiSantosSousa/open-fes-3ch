package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

/** A corrente que não chega onde a pessoa pediu: limite de tensão, contração que acaba antes e eletrodo solto. */
class BarraLimiteTest : ComPlaca() {
    /** Depois que faltou tensão, a mesma pegada da barra só baixa: tenha a corrente chegado ao ponto ou não, saiba a tela do limite ou não. Pegar de novo vale. */
    @Test fun `no limite de tensão o mesmo arrasto não sobe de novo`() {
        for (meio in listOf(15, 60)) for (ponto in listOf(1550, 1600, 1650, 4000)) for (k in 0..300 step 50) bancada(meio, meio) {
            testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 20)); comeca(0); check(pega(0)); check(leva(0, ponto)); ate(12000, "faltar tensão") { agora.saturado(0) }; anda(k); val caso = "$meio ms em cada sentido, ponto em $ponto, $k ms depois"
            check(leva(0, 1000)); ate(900, "10 mA, $caso") { agora.alvo[0] == 10000 }; anda(600); check(leva(0, 1400)); anda(1500); assertEquals(caso, 10000, agora.alvo[0]); assertEquals("a pessoa fica sabendo, uma vez: $caso", 1, eventos.count { it is Evento.Saturou })
            larga(0); arrasta(0, 1300); ate(2500, "13 mA, pegando de novo, $caso") { agora.alvo[0] == 13000 }; assertTrue(eventos.none { it is Evento.Negada })
        }
        /* pegou de novo ainda no limite: desce, e volta a subir sem largar */
        bancada {
            testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 20)); comeca(0); arrasta(0, 4000); ate(12000, "faltar tensão") { agora.saturado(0) }; ate(600, "a tela saber") { !vista.podeEscolher(0) }
            check(pega(0)); check(leva(0, 1000)); ate(200, "10 mA") { agora.alvo[0] == 10000 }; anda(600); check(leva(0, 1400)); ate(2000, "14 mA") { agora.alvo[0] == 14000 }
        }
    }

    /** No limite, a pessoa desce a barra antes de a tela saber dele, e o dedo volta um pouco, sem soltar. A resposta que se perdeu, ou que ainda não chegou, não deixa a corrente subir de novo, e a pessoa fica sabendo do limite. */
    @Test fun `no limite de tensão o dedo que volta não sobe`() {
        for (meio in listOf(15, 60)) for (perde in listOf(true, false)) { var viu = 0
            for (k in 0..200 step 20) bancada(meio, meio) {
                testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 20)); comeca(0); check(pega(0)); check(leva(0, 4000)); ate(30000, "faltar tensão") { agora.saturado(0) }; anda(k); if (vista.estado!!.canais[0].saturado) return@bancada
                if (perde) { semResposta(); daqui(2 * meio + 40) { desvia = null } }; check(leva(0, 1000)); if (perde) { ate(200, "descer") { agora.alvo[0] <= 10000 }; anda(2 * meio + 40) } else anda(15); check(leva(0, 1400)); ate(200, "descer") { agora.alvo[0] <= 10000 }
                val baixo = agora.alvo[0]; repeat(300) { passo(); assertTrue("$meio ms em cada sentido, $k ms depois, resposta perdida: $perde", agora.alvo[0] <= baixo) }; assertEquals("$meio $k $perde", 1, eventos.count { it is Evento.Saturou }); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta }); viu++
                larga(0); arrasta(0, 1200); ate(1500, "pegando de novo, sobe") { agora.alvo[0] == 12000 }
            }
            assertTrue("$meio ms, perdida $perde: só $viu", viu >= 5)
        }
    }

    /** Só a resposta da descida conta o limite, porque o ESTADO que o contaria se perdeu. A pessoa fica sabendo assim mesmo. */
    @Test fun `o limite que só a resposta contou também tem aviso`() { var viu = 0
        for (k in 0..200 step 20) bancada {
            testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 20)); comeca(0); check(pega(0)); check(leva(0, 4000)); ate(30000, "faltar tensão") { agora.saturado(0) }; anda(k); if (vista.estado!!.canais[0].saturado) return@bancada
            semEstado(); check(leva(0, 1000)); anda(400); desvia = null; anda(1000); viu++; assertEquals("$k ms depois", 1, eventos.count { it is Evento.Saturou }); assertTrue(eventos.none { it is Evento.Negada || it is Evento.SemResposta })
        }
        assertTrue("só $viu", viu >= 5)
    }

    /** Subindo com "+" até faltar tensão: um limite, um aviso, venha ele do ESTADO, da resposta do "+" ou dos dois. */
    @Test fun `um limite de tensão tem um aviso só`() {
        for (meio in listOf(15, 60)) for (cada in listOf(150, 300)) for (k in 0..240 step 80) bancada(meio, meio) {
            testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 600, repouso = 20, sessao = 20)); ate(9000, "contrair") { vista.podeSubir(0) }; arrasta(0, 1000); ate(5000, "10 mA") { vista.corrente[0] == 1000 && vista.destino[0] == null }; anda(k)
            var desde = -1L; while (desde < 0 || t - desde < 1500) { sobe(0); val t1 = t; while (t - t1 < cada) { passo(); if (desde < 0 && agora.saturado(0)) desde = t }; if (t > 100_000) falha("não faltou tensão") }
            assertEquals("$meio ms em cada sentido, um toque a cada $cada ms, $k ms", listOf<Evento>(Evento.Saturou(0)), eventos.filter { it is Evento.Saturou || it is Evento.Negada }); assertEquals(agora.alvo[0] / 10, vista.corrente[0])
            /* outro limite, outro aviso */
            check(baixa(0)); check(baixa(0)); ate(900, "poder subir") { vista.podeSubir(0) }; var n = 0; while (eventos.count { it is Evento.Saturou } < 2) { sobe(0); anda(cada); if (++n > 60) falha("faltou tensão de novo, sem aviso") }; anda(1500); assertEquals(2, eventos.count { it is Evento.Saturou }); assertTrue(eventos.none { it is Evento.Negada })
        }
    }

    /** No instante em que falta tensão a placa já tem um pouco menos do que a tela mostra: um "−" pode pedir mais do que ela tem. Ela recusa, nada sobe, e a pessoa não errou. */
    @Test fun `menos no instante em que falta tensão não vira aviso de erro`() {
        for (carga in listOf(2400, 1000, 750)) for (k in 0..240 step 40) bancada {
            testado(); placa.manda("ohms 1 $carga"); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 10)); comeca(0); arrasta(0, 5000); ate(45000, "faltar tensão") { agora.saturado(0) }; anda(k); val tem = agora.alvo[0]
            check(baixa(0)); anda(15); check(baixa(0)); anda(1500); assertTrue("$carga ohms, $k ms: ${agora.alvo[0]} de $tem", agora.alvo[0] in tem - 1020..tem); assertEquals(agora.alvo[0] / 10, vista.corrente[0]); assertNull(vista.destino[0]); assertTrue("$eventos", eventos.none { it is Evento.Negada || it is Evento.SemResposta })
        }
    }

    /** A linha do que ficou sai uma vez por contração, com o valor final, e só quando a corrente não chegou: baixar, zerar e respostas perdidas não contam. */
    @Test fun `a linha do que ficou é uma só`() {
        /* com poucos pulsos por segundo a placa acerta aos poucos o que ficou, durante a rampa: só no fim dela o valor é o final */
        for ((f, rampa, desde) in listOf(Triple(10, 20, 0), Triple(35, 20, 0), Triple(2, 100, 600))) for (quando in desde..desde + 500 step 50) bancada {
            testado(); ativo(0, umBotaoCada.copy(frequencia = f, subida = 30, descida = rampa, ligado = 60 + rampa)); check(contrai(0)); ate(900, "poder subir") { vista.podeSubir(0) }; repeat(6) { toca(0) }; anda(quando); check(solta()); ate(20000, "pronto") { vista.podeContrair(0) }
            assertEquals("$f Hz, solto $quando ms depois", if (vista.corrente[0] <= 340) listOf(Evento.Ficou(0, vista.corrente[0])) else emptyList(), eventos.filterIsInstance<Evento.Ficou>())
        }
        for (zerar in listOf(true, false)) for (mudo in listOf(0, 150, 400)) bancada {
            testado(); ativo(0, umBotaoCada.copy(ligado = 100)); check(contrai(0)); ate(900, "poder subir") { vista.podeSubir(0) }; repeat(6) { toca(0) }; anda(1500); cortaVolta = mudo > 0; daqui(mudo) { cortaVolta = false }; check(if (zerar) zera(0) else baixa(0)); ate(20000, "pronto") { vista.podeContrair(0) }
            assertTrue("$eventos", eventos.none { it is Evento.Ficou }); assertEquals(Evento.Corrente(0, if (zerar) 0 else 300), anotadas().last())
        }
    }

    /** No limite de tensão a placa baixa a corrente sozinha. O dedo que já ia para baixo, ou que pega a barra logo depois, continua valendo. */
    @Test fun `no limite de tensão a barra na mão ainda desce`() {
        for ((i, v) in listOf(15 to 15, 15 to 5, 15 to 30, 60 to 5)) for (k in listOf(0, 40, 120, 240, 600)) for (naMao in listOf(true, false)) for (salto in listOf(true, false)) bancada(i, v) {
            testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 100, repouso = 20)); ate(900, "contrair") { vista.estado!!.canais[0].puxa }; check(pega(0)); check(leva(0, 4000)); if (!naMao) larga(0)
            ate(30000, "faltar tensão") { agora.saturado(0) }; anda(k); if (!naMao) check(pega(0)); val de = vista.ponto(0); val caso = "$k ms, ida $i, volta $v, já na mão: $naMao, de uma vez: $salto"
            if (salto) check(leva(0, 500)) else for (x in 1..10) { if (!leva(0, de + (500 - de) * x / 10)) falha("saiu da mão no passo $x, $caso"); anda(15) }
            larga(0); anda(600); assertEquals(caso, 5000, agora.alvo[0]); assertEquals(caso, 500, vista.corrente[0]); assertTrue(eventos.none { it is Evento.Negada })
        }
        /* no limite, com a barra na mão, o dedo que volta para cima não sobe nada, e pegar de novo depois de descer sobe */
        bancada {
            testado(); placa.manda("ohms 1 2400"); ativo(0, Bancada.AJUSTES.copy(ligado = 200, repouso = 20)); comeca(0); check(pega(0)); check(leva(0, 4000)); ate(30000, "faltar tensão") { agora.saturado(0) }; ate(600, "a tela saber") { !vista.podeEscolher(0) }
            val ficou = vista.corrente[0]; check(leva(0, 5000)); assertFalse(vista.subindo(0)); check(leva(0, 800)); ate(200, "8 mA") { agora.alvo[0] == 8000 }; anda(600); assertTrue("já dá para escolher", vista.podeEscolher(0)); check(leva(0, 3000)); anda(1000); assertEquals("este arrasto só desce", 8000, agora.alvo[0]); larga(0)
            assertTrue("$ficou", ficou > 800); arrasta(0, 1000); ate(1500, "10 mA") { agora.alvo[0] == 10000 }
        }
    }

    /** Com o menor tempo firme que o app aceita, um toque em "+" por contração já tira a corrente do zero. */
    @Test fun `por toque a contração mais curta que vale sai do zero`() {
        val a = umBotaoCada.copy(subida = 10, descida = 10, ligado = 22, repouso = 10, canais = listOf(AjusteCanal(true, 16), AjusteCanal(), AjusteCanal()))
        for (f in listOf(35, 5, 2)) {
            val curto = (20..200).map { a.copy(frequencia = f, ligado = it) }.first { it.problemas().isEmpty() }; assertFalse(curto.copy(ligado = curto.ligado!! - 1).problemas().isEmpty()); assertEquals("no ciclo não há esse mínimo", emptyList<String>(), curto.copy(ligado = 21, porToque = false).problemas())
            bancada { testado(); ativo(0, curto); val tela = List(4) { ate(9000, "pronto") { vista.podeContrair(0) }; check(contrai(0)); ate(900, "poder subir") { vista.podeSubir(0) }; check(sobe(0)); anda(3500); vista.corrente[0] }; assertEquals("$f Hz, ${curto.ligado} décimos", listOf(100, 150, 200, 250), tela) }
        }
    }

    /** O registro diz com quanto a corrente ficou quando a contração acaba antes de ela terminar de subir. */
    @Test fun `o registro conta a corrente que ficou`() {
        fun Bancada.linhas() = eventos.mapNotNull { if (it is Evento.Corrente && it.canal == 0) it.valor else if (it is Evento.Ficou && it.canal == 0) it.valor else null }
        /* soltou no meio da subida da barra: o que ela pediu e o que ficou */
        bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 50, ligado = 80)); check(contrai(0)); ate(300, "contrair") { vista.podeSubir(0) }; arrasta(0, 3000); anda(1200); val pediu = agora.alvo[0]; check(solta()); ate(15000, "pronto") { vista.podeContrair(0) }
            assertTrue("pediu $pediu, ficou ${agora.alvo[0]}", agora.alvo[0] in 1..pediu - 500); assertEquals(agora.alvo[0] / 10, vista.corrente[0]); assertEquals(listOf(Evento.Corrente(0, pediu / 10), Evento.Ficou(0, vista.corrente[0])), eventos.filter { it is Evento.Corrente || it is Evento.Ficou })
        }
        /* a contração acaba sozinha com a barra ainda subindo: a linha é uma só, quando a corrente para, e com o valor que a placa tem */
        bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 50, ligado = 62, descida = 10)); check(contrai(0)); ate(300, "contrair") { vista.podeSubir(0) }; arrasta(0, 4500); ate(15000, "pronto") { vista.podeContrair(0) }; assertTrue(vista.subindo(0)); assertEquals(emptyList<Evento>(), anotadas()); val ficou = vista.corrente[0]; assertEquals(agora.alvo[0] / 10, ficou)
            saiDaTela(); assertEquals(listOf(Evento.Corrente(0, ficou)), eventos.filter { it is Evento.Corrente || it is Evento.Ficou })
        }
        /* pelos botões: cada toque já tem a linha dele, e uma última diz o que ficou */
        bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 50, ligado = 80)); check(contrai(0)); ate(300, "contrair") { vista.podeSubir(0) }; repeat(8) { toca(0) }; anda(1500); assertEquals(450, vista.corrente[0]); val pediu = 450; check(solta()); ate(15000, "pronto") { vista.podeContrair(0) }
            assertTrue("pediu $pediu, ficou ${vista.corrente[0]}", vista.corrente[0] in 1..pediu - 50); assertEquals(Evento.Corrente(0, pediu), anotadas().last()); assertEquals(listOf(Evento.Ficou(0, vista.corrente[0])), eventos.filterIsInstance<Evento.Ficou>())
        }
        /* outro botão acaba com a contração, com um passo da barra ainda no caminho, e a pessoa sai da tela: a última linha é o que a placa guardou */
        for (meio in listOf(15, 60)) for (k in 0..260 step 10) bancada(meio, meio) {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 0, ligado = 40, repouso = 10)); check(contrai(0)); ate(300 + 2 * meio, "contrair") { vista.podeSubir(0) }; arrasta(0, 3000); anda(1500 + k); check(contrai(1)); anda(100 + 2 * meio); saiDaTela(); anda(4000)
            val v = linhas(); assertTrue("$meio ms em cada sentido, $k ms: o registro diz $v e a placa tem ${agora.alvo[0]}", abs(v.last() - agora.alvo[0] / 10) < 10 && v.zipWithNext().all { (a, b) -> abs(a - b) >= 10 })
        }
        /* a placa aceitou o passo, mas o app ficou 1 s sem ouvir nada, e a pessoa saiu da tela nesse tempo: a volta das notícias completa o registro */
        var viu = 0
        for (k in 0..120 step 10) bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 0, descida = 0, ligado = 80)); check(contrai(0)); ate(300, "contrair") { vista.podeSubir(0) }; arrasta(0, 3000); anda(1500 + k); cortaVolta = true; anda(200); saiDaTela(); anda(900); cortaVolta = false; anda(1500)
            if (agora.fase == Fase.ATIVO && ultimo<Evento.SemResposta>() != null) { viu++; val v = linhas(); assertTrue("$k ms: o registro diz $v e a placa tem ${agora.alvo[0]}", agora.alvo[0] > 5000 && abs(v.last() - agora.alvo[0] / 10) < 10 && v.zipWithNext().all { (a, b) -> abs(a - b) >= 10 }) }
        }
        assertTrue("$viu", viu >= 3)
        /* a contração que chega ao fim com a corrente toda não tem o que contar, e a queda por falta de tensão já tem o aviso dela */
        bancada { testado(); ativo(0, umBotaoCada); check(contrai(0)); repeat(6) { toca(0) }; ate(15000, "pronto") { vista.podeContrair(0) }; assertEquals(350, vista.corrente[0]); assertTrue(eventos.none { it is Evento.Ficou }) }
        bancada { testado(); placa.manda("ohms 1 2400"); ativo(0, umBotaoCada.copy(ligado = 200, repouso = 10)); check(contrai(0)); ate(500, "contrair") { vista.podeSubir(0) }; while (ultimo<Evento.Saturou>() == null) { if (vista.podeSubir(0)) check(sobe(0)); anda(50); if (t > 200_000) falha("não faltou tensão") }; anda(20000); assertTrue("$eventos", eventos.none { it is Evento.Ficou }) }
    }

    /** Falta tensão bem no fim da contração, às vezes já na rampa: a corrente tinha chegado. O aviso do limite conta a queda, e a linha "só chegou a" seria falsa. */
    @Test fun `falta de tensão no fim da contração não diz que a corrente não chegou`() {
        var viu = 0
        for (falta in 0..240 step 20) bancada {
            testado(); ativo(0, umBotaoCada.copy(subida = 5, descida = 20, ligado = 60, repouso = 10)); check(contrai(0)); arrasta(0, 1200); ate(9000, "12 mA") { vista.corrente[0] == 1200 && vista.destino[0] == null }; ate(15000, "pronto") { vista.podeContrair(0) }
            check(contrai(0)); anda(4000 - falta); placa.manda("ohms 1 3200"); anda(6000); if (eventos.any { it is Evento.Saturou }) viu++; assertTrue("$falta ms antes do fim: $eventos", eventos.none { it is Evento.Ficou })
        }
        assertTrue("faltou tensão em $viu", viu >= 6)
    }

    /** Com o eletrodo solto e pouca corrente a placa não percebe nada: o toque seguinte começa na mesma corrente. A demonstração faz igual, e o registro não diz que a corrente não chegou. */
    @Test fun `eletrodo solto com pouca corrente é igual na demonstração`() {
        val um = umBotaoCada.copy(canais = listOf(AjusteCanal(true, 16), AjusteCanal(), AjusteCanal()))
        fun ficou(e: List<Evento>) = e.filterIsInstance<Evento.Ficou>().map { it.valor }
        for (alto in listOf(300, 500, 650)) {
            var placa = 0; bancada { testado(); ativo(0, um); this.placa.manda("ohms 1 0"); check(contrai(0)); repeat(alto / 50 - 1) { ate(900, "poder subir") { vista.podeSubir(0) }; check(sobe(0)); ate(900, "a resposta") { vista.livre } }; ate(15000, "pronto") { vista.podeContrair(0) }; placa = vista.corrente[0]; assertFalse(vista.estado!!.canais[0].solto); assertEquals(if (alto == 650) listOf(placa) else emptyList(), ficou(eventos)) }
            val b = Banco(); b.ativa(um); b.aparelho.eletrodoSolto(0, true); assertTrue(b.controle.contrai(0)); b.sobeAte(0, alto); b.ate(15_000) { b.v.podeContrair(0) }; assertFalse(b.e.canais[0].solto); assertEquals(if (alto == 650) listOf(b.v.corrente[0]) else emptyList(), ficou(b.eventos))
            assertEquals("$alto", placa.toDouble(), b.v.corrente[0].toDouble(), 20.0); if (alto < 600) assertEquals(alto, placa) else assertTrue("$placa", placa in 580..610)
        }
    }
}
