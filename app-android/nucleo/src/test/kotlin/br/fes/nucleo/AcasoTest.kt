package br.fes.nucleo

import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.concurrent.Callable
import java.util.concurrent.Executors

/** Pessoa, rádio e defeitos ao acaso por muito tempo. Quem julga são as regras de Bancada.confere, em cada passo. */
class AcasoTest {
    private enum class Viu { MINUTOS, SESSOES, TOQUES, CONTRACOES, PARADAS, SEM_CONFIRMACAO, QUEDAS, FALHAS, TRECHOS_COM_CORRENTE, ARRASTOS, SUBIDAS_DA_BARRA }

    private fun roda(semente: Long, minutos: Int): IntArray = Bancada(semente).use { b ->
        val s = b.sorte; val viu = IntArray(Viu.entries.size)
        fun conta(v: Viu, n: Int = 1) { viu[v.ordinal] += n }
        fun um(n: Int) = s.nextInt(n) == 0
        fun demora() = s.nextInt(if (um(4)) 1200 else 250)
        var arruma = 0L                                        /* quando o rádio volta a ficar bom */
        var dedo = -1                                          /* canal cuja barra está na mão */
        b.liga(); b.placa.manda("parear 1"); b.anda(5000); b.placa.manda("parear 0")
        try {
            while (b.t < minutos * 60_000L) {
                val c = s.nextInt(CANAIS)
                /* o dedo na barra: anda, treme, larga, perde o toque. A outra mão continua livre para os botões */
                if (dedo < 0) { if (um(12) && b.pega(c)) { dedo = c; conta(Viu.ARRASTOS) } }
                else when (s.nextInt(12)) {
                    in 0..5 -> b.leva(dedo, if (um(4)) s.nextInt(5600) - 200 else b.vista.ponto(dedo) + s.nextInt(700) - 300)
                    6, 7, 8 -> { b.larga(dedo); dedo = -1 }
                    9 -> if (um(3)) { b.desiste(dedo); dedo = -1 }
                }
                if (um(400)) b.saiDaTela()
                /* a pessoa: quase sempre faz o que a tela oferece, às vezes toca no que não devia */
                when (s.nextInt(30)) {
                    0 -> if (um(4)) b.parar()
                    1 -> b.entendi()
                    2, 3 -> if (b.baixa(c)) conta(Viu.TOQUES)
                    4 -> if (um(3)) b.zera(c)
                    5 -> b.controle.calibrar(s.nextInt(41) - 20)
                    6 -> b.iniciar()
                    else -> when {
                        b.vista.podeReconhecer -> b.controle.reconhecer()
                        b.vista.podeIniciar -> b.iniciar()
                        b.vista.podeArmar -> {
                            b.ohms(if (um(10)) 0 else 300 + s.nextInt(2000))
                            b.armar(Bancada.AJUSTES.copy(sessao = 1 + s.nextInt(3), frequencia = 10 + s.nextInt(60), repouso = s.nextInt(5) * 10, porToque = s.nextBoolean(),
                                canais = Bancada.AJUSTES.canais.mapIndexed { i, x -> x.copy(botao = if (i == 0) 0 else s.nextInt(2)) }))
                        }
                        b.vista.podeTestar -> { b.ohms(if (um(15)) 500 else 0); b.apertaNoTeste = !um(15); b.testar() }
                        um(4) -> if (b.contrai(s.nextInt(CANAIS))) conta(Viu.CONTRACOES)
                        um(20) -> b.solta()
                        else -> if (b.sobe(c)) conta(Viu.TOQUES)
                    }
                }
                /* o mundo */
                when (s.nextInt(1500)) {
                    in 0..3 -> { b.perda = s.nextDouble() * 0.3; arruma = b.t + s.nextInt(8000) }
                    4, 5, 6 -> { b.cortaIda = true; arruma = b.t + s.nextInt(4000) }
                    7, 8, 9 -> { b.cortaVolta = true; arruma = b.t + s.nextInt(4000) }
                    in 10..14 -> { b.ida = demora(); b.volta = demora(); arruma = b.t + 5000 }
                    15, 16, 17 -> { conta(Viu.QUEDAS); b.notaQueda = s.nextInt(2500); b.cai() }
                    18, 19, 20 -> { b.placa.manda("parada 1"); b.daqui(30 + s.nextInt(2000)) { b.placa.manda("parada 0") } }
                    21, 22, 23 -> b.placa.manda("ohms ${c + 1} 0")
                    in 24..29 -> b.placa.manda("ohms ${c + 1} ${300 + s.nextInt(4000)}")
                    30, 31 -> b.placa.manda("defeito apaga_saude 1 ${c + 1}")
                    32 -> { b.placa.manda("defeito par_mv 5800"); b.daqui(500) { b.placa.manda("defeito par_mv 5100") } }
                    33 -> { b.placa.manda("defeito queda_mv 1200"); b.daqui(500) { b.placa.manda("defeito queda_mv 450") } }
                    34, 35, 36 -> { b.travado = true; b.daqui(s.nextInt(4000)) { b.travado = false } }
                    37 -> b.religa()
                    38 -> b.placa.manda("atrasa 30")
                }
                if (arruma in 1..b.t) { arruma = 0; b.perda = 0.0; b.cortaIda = false; b.cortaVolta = false; b.ida = 5 + s.nextInt(60); b.volta = 5 + s.nextInt(60) }
                if (b.vista.ligacao == Ligacao.DESLIGADA && um(5)) b.liga()
                val f = b.agora.fase
                b.anda(20 + s.nextInt(if (um(6)) 2500 else 250))
                if (f != Fase.FALHA && b.agora.fase == Fase.FALHA) conta(Viu.FALHAS)
                if (b.agora.entregue.any { it > 0 }) conta(Viu.TRECHOS_COM_CORRENTE)
                if ((0 until CANAIS).any { b.vista.subindo(it) && b.agora.alvo[it] > 0 }) conta(Viu.SUBIDAS_DA_BARRA)
            }
        } catch (e: Throwable) { throw AssertionError("semente $semente, ${e.message}", e) }
        conta(Viu.SESSOES, b.vezesAtivo); conta(Viu.MINUTOS, (b.t / 60000).toInt())
        conta(Viu.PARADAS, b.eventos.count { it is Evento.ParadaMudou && it.parada == Parada.PEDINDO })
        conta(Viu.SEM_CONFIRMACAO, b.eventos.count { it is Evento.ParadaMudou && it.parada == Parada.SEM_CONFIRMACAO })
        viu
    }

    /** Minutos por semente: -Pacaso=15 para uma rodada longa. */
    @Test fun `horas de uso ao acaso`() {
        val minutos = Integer.getInteger("acaso.minutos")
        val fila = Executors.newFixedThreadPool(4)
        try {
            val soma = IntArray(Viu.entries.size)
            for (r in (1L..24L).map { fila.submit(Callable { roda(it, minutos) }) }) try { r.get().forEachIndexed { i, v -> soma[i] += v } } catch (e: java.util.concurrent.ExecutionException) { throw e.cause!! }
            println("acaso: " + Viu.entries.joinToString { "${it.name.lowercase()} ${soma[it.ordinal]}" })
            for ((v, minimo) in listOf(Viu.SESSOES to 100, Viu.TOQUES to 2300, Viu.ARRASTOS to 400, Viu.SUBIDAS_DA_BARRA to 400, Viu.CONTRACOES to 300, Viu.PARADAS to 70, Viu.SEM_CONFIRMACAO to 3, Viu.QUEDAS to 20, Viu.FALHAS to 30, Viu.TRECHOS_COM_CORRENTE to 1500))
                assertTrue("o acaso tem de passar por tudo: $v só ${soma[v.ordinal]}", soma[v.ordinal] >= minimo * minutos / 5)
        } finally { fila.shutdownNow() }
    }
}
