package br.fes.nucleo

import java.util.concurrent.Callable
import java.util.concurrent.Executors
import org.junit.Assert.assertTrue
import org.junit.Test

/** Como AcasoTest, com a placa que lê o músculo: aprender, experimentar e contrair pelo esforço, com rádio ruim, fios soltos e uma pessoa que muda de ideia. Quem julga são as regras de Bancada.confere, em cada passo.
    Nas janelas em que nada atrapalha, confere também que o fim é o que o jeito da pessoa tinha de dar. */
class AcasoLeitorTest {
    private enum class Viu { MINUTOS, SESSOES, PEDIDOS, APRENDEU, NAO_APRENDEU, PROVAS, JANELAS, PELO_ESFORCO, POR_TOQUE, COM_CORRENTE, TEMPO, NAO_RELAXOU, DEFEITOS, CANCELADAS, SEM_SABER, SEM_RESPOSTA, COMO_DEVIA, PARADAS, PARADAS_LENDO, QUEDAS }
    /** O que a pessoa faz na janela que abriu. Os quatro primeiros só fazem força, ou não. */
    private enum class Jeito { SEGUE, QUIETA, TENSA, FRACA, DESISTE, PARA, INQUIETA }
    private val jeitos = listOf(Jeito.SEGUE, Jeito.SEGUE, Jeito.SEGUE, Jeito.SEGUE, Jeito.QUIETA, Jeito.QUIETA, Jeito.TENSA, Jeito.TENSA, Jeito.FRACA, Jeito.DESISTE, Jeito.DESISTE, Jeito.PARA, Jeito.INQUIETA, Jeito.INQUIETA, Jeito.INQUIETA)

    private fun roda(semente: Long, minutos: Int): IntArray = Bancada(semente, t3 = true).use { b ->
        val s = b.sorte; val viu = IntArray(Viu.entries.size)
        fun conta(v: Viu, n: Int = 1) { viu[v.ordinal] += n }
        fun um(n: Int) = s.nextInt(n) == 0
        fun demora() = s.nextInt(if (um(4)) 1200 else 250)
        val aprendidos = arrayOfNulls<Ponto>(CANAIS)            /* por botão */
        var arruma = 0L                                        /* quando o rádio volta a ficar bom */
        var estrago = 0L                                       /* até quando o último estrago ainda pode atrapalhar */
        var jeito = Jeito.INQUIETA; var calma = false; var gatilho = 100
        var devia: Fim? = null; var faseDe: Fase? = null        /* o fim da janela em que nada atrapalha, e a fase em que ela abriu */
        var vistos = 0; var fins = 0; var contraiu = 0

        /** Cada pedido aceito acaba uma vez só, e o app nunca conta uma contração que a placa não fez. */
        fun acertos() {
            while (vistos < b.eventos.size) when (val e = b.eventos[vistos++]) {
                is Evento.SemResposta -> if (e.ordem.abre) { fins++; if (devia != null) b.falha("sem resposta com o rádio bom") }
                is Evento.Negada -> if (e.ordem.abre) { fins++; devia = null }
                is Evento.Acabou -> {
                    val d = e.como; fins++; if (d.contraiu) contraiu++
                    if ((d.recado == null) != (d.fim == Fim.CANCELADA && !d.atrasou) || d.atrasou && d.fim != Fim.CANCELADA) b.falha("recado errado: $d")
                    d.ponto(b.t)?.let { if (!it.vale || it.canal !in d.janela.canais) b.falha("aprendeu um ponto que não vale: $it"); aprendidos[d.janela.botao] = it }
                    /* a sessão, ou o tempo de armado, pode acabar no meio */
                    devia?.let { if (d.fim == it) conta(Viu.COMO_DEVIA) else if (d.fim != Fim.CANCELADA || b.agora.fase == faseDe) b.falha("a pessoa foi $jeito, com o ponto em $gatilho: devia dar $it e deu $d") }; devia = null
                }
                else -> {}
            }
            val pedidos = viu[Viu.PEDIDOS.ordinal]; if (pedidos != fins + if (b.vista.janela != null) 1 else 0) b.falha("$pedidos pedidos e $fins fins")
            if (contraiu > b.porEsforco) b.falha("o app contou uma contração pelo esforço que não houve")
        }
        /** Um pedido ao leitor, com um jeito novo. */
        fun pede(pedido: Pedido, botao: Int) {
            jeito = jeitos[s.nextInt(jeitos.size)]; calma = jeito <= Jeito.FRACA && !um(3)
            val canais = b.vista.emVigor?.botoes?.getOrNull(botao)?.takeIf { it.isNotEmpty() } ?: listOf(s.nextInt(CANAIS)); val p = aprendidos[botao]?.takeIf { it.canal in canais && it.gatilho >= 45 && !um(3) } ?: Ponto(canais[s.nextInt(canais.size)], 45 + s.nextInt(100), 12, 400, 0); gatilho = p.gatilho
            /* parado, o sinal fica abaixo do ponto. No aprendizado, a pessoa da placa segue as ordens sozinha, com a força que se der a ela aqui */
            for (c in 0 until CANAIS) { b.repouso(c, 8 + s.nextInt(12)); b.forca(c, if (jeito == Jeito.TENSA && pedido != Pedido.APRENDER) 2 * gatilho else 0); b.obedece(c, if (jeito == Jeito.SEGUE || jeito > Jeito.FRACA) 90 + s.nextInt(300) else 0) }
            b.anda(500); acertos(); val limpo = calma && b.t > estrago && arruma == 0L; val f = b.vista.fase
            if (!calma && um(10)) { b.cortaIda = true; arruma = b.t + 900 + s.nextInt(500) }      /* o próprio pedido se perde */
            val sim = when (pedido) { Pedido.APRENDER -> b.ensinar(botao); Pedido.EXPERIMENTAR -> b.experimentar(botao, p, 3 + s.nextInt(4)); Pedido.ESCUTAR -> b.escutar(botao, p, 3 + s.nextInt(4)) }
            if (sim) {
                conta(Viu.PEDIDOS); if (pedido != Pedido.APRENDER) conta(if (pedido == Pedido.ESCUTAR) Viu.JANELAS else Viu.PROVAS); faseDe = f
                if (limpo) devia = when { pedido == Pedido.APRENDER -> if (jeito == Jeito.SEGUE) Fim.APRENDEU else Fim.NAO_APRENDEU; jeito == Jeito.SEGUE -> Fim.BASTOU; jeito == Jeito.TENSA -> Fim.NAO_RELAXOU; else -> Fim.TEMPO }
            }
            acertos()
        }
        fun estraga(ms: Int) { estrago = maxOf(estrago, b.t + ms + 4000) }

        b.liga(); b.placa.manda("parear 1"); b.anda(5000); b.placa.manda("parear 0")
        try {
            while (b.t < minutos * 60_000L) {
                val c = s.nextInt(CANAIS); val botao = s.nextInt(CANAIS); val v = b.vista; val j = v.janela
                if (j != null) {
                    val alvo = j.canais[0]; val aprende = j.pedido == Pedido.APRENDER
                    when (jeito) {
                        Jeito.SEGUE -> if (!aprende) b.forca(alvo, if (v.leitura?.fase == FaseLeitura.ESCUTA) gatilho * (20 + s.nextInt(15)) / 10 else 0)
                        Jeito.FRACA -> if (!aprende) b.forca(alvo, if (v.leitura?.fase == FaseLeitura.ESCUTA) gatilho * 6 / 10 else 0)
                        Jeito.QUIETA, Jeito.TENSA -> {}
                        Jeito.DESISTE -> if (um(if (aprende) 60 else 12)) b.cancelar()
                        Jeito.PARA -> if (um(if (aprende) 80 else 15)) { if (b.agora.musculo!!.ocupado) conta(Viu.PARADAS_LENDO); b.parar() }
                        Jeito.INQUIETA -> when (s.nextInt(if (aprende) 160 else 40)) { 0 -> b.saiDaTela(); 1 -> b.porEsforco(false); 2 -> b.cancelar(); 3 -> b.parar(); 4 -> b.iniciar(); 5, 6 -> if (b.escutar(botao, Ponto(c, 60, 12, 400, 0)) || b.ensinar(botao) || b.contrai(botao)) b.falha("abriu por cima de outra"); 7 -> b.baixa(c); else -> if (!aprende && um(3)) b.forca(alvo, s.nextInt(4 * gatilho)) }
                    }
                } else when {
                    um(150) -> b.parar()
                    um(20) -> b.entendi()
                    um(300) -> b.saiDaTela()
                    v.podeReconhecer -> b.controle.reconhecer()
                    v.fase == Fase.ARMADO -> when (s.nextInt(6)) { 0, 1 -> pede(Pedido.APRENDER, botao); 2, 3 -> pede(Pedido.EXPERIMENTAR, botao); else -> b.iniciar() }
                    v.podeArmar -> {
                        for (i in 1..CANAIS) { b.placa.manda("ohms $i 500"); b.placa.manda("leitor $i 1"); b.placa.manda("rede $i 60") }
                        b.armar(Bancada.AJUSTES.copy(sessao = 1 + s.nextInt(3), repouso = 10 + s.nextInt(3) * 10, ligado = 30, porToque = !um(12), canais = List(CANAIS) { i -> AjusteCanal(true, 16, if (um(3)) s.nextInt(8) else 0, if (i == 0) 0 else s.nextInt(2)) }))
                    }
                    v.podeTestar -> { b.ohms(0); b.testar() }
                    v.podeEscolherEsforco && !v.porEsforco && !um(6) -> b.porEsforco(true)
                    v.podeEscutar(botao) && um(3) -> pede(Pedido.ESCUTAR, botao)
                    um(6) -> if (b.contrai(botao)) conta(Viu.POR_TOQUE)
                    um(12) -> b.solta()
                    um(3) -> b.sobe(c)
                    um(10) -> b.baixa(c)
                    um(10) -> if (b.pega(c)) { b.leva(c, s.nextInt(2000)); b.larga(c) }
                    um(40) -> b.porEsforco(false)
                }
                acertos()
                /* o mundo, que deixa em paz a janela calma */
                if (b.vista.janela == null || !calma) when (s.nextInt(900)) {
                    in 0..5 -> { b.perda = s.nextDouble() * 0.3; arruma = b.t + s.nextInt(8000) }
                    in 6..13 -> { b.cortaIda = true; arruma = b.t + s.nextInt(if (um(3)) 4000 else 1200) }
                    in 14..21 -> { b.cortaVolta = true; arruma = b.t + s.nextInt(if (um(3)) 4000 else 1200) }
                    in 22..27 -> { b.ida = demora(); b.volta = demora(); arruma = b.t + 5000 }
                    28, 29 -> { conta(Viu.QUEDAS); b.notaQueda = s.nextInt(2500); estraga(b.notaQueda); b.cai() }
                    30, 31 -> { estraga(2000); b.placa.manda("parada 1"); b.daqui(30 + s.nextInt(2000)) { b.placa.manda("parada 0") } }
                    in 32..35 -> { estraga(3000); b.placa.manda("ohms ${c + 1} 0"); b.daqui(3000) { b.placa.manda("ohms ${c + 1} 500") } }
                    in 36..41 -> { estraga(3000); b.placa.manda("leitor ${c + 1} 0"); b.daqui(3000) { b.placa.manda("leitor ${c + 1} 1") } }
                    in 42..45 -> { estraga(2000); b.placa.manda("rede ${c + 1} 300"); b.daqui(2000) { b.placa.manda("rede ${c + 1} 60") } }
                    46, 47 -> { estraga(3000); b.forca(c, 12_000); b.daqui(1000) { b.forca(c, 0) } }
                    48 -> { estraga(1000); b.placa.manda("defeito apaga_saude 1 ${c + 1}") }
                    49, 50, 51 -> { val ms = s.nextInt(3000); estraga(ms); b.travado = true; b.daqui(ms) { b.travado = false } }
                    52 -> { estraga(3000); b.religa() }
                    53 -> { estraga(1000); b.placa.manda("atrasa 30") }
                    in 54..67 -> { val ms = 500 + s.nextInt(6000); estraga(ms); b.semLeitura(); b.daqui(ms) { b.desvia = null } }
                    in 68..73 -> { val ms = 500 + s.nextInt(3000); estraga(ms); b.semResposta(); b.daqui(ms) { b.desvia = null } }
                    74, 75, 76 -> { val ms = 500 + s.nextInt(1200); estraga(ms); b.semEstado(); b.daqui(ms) { b.desvia = null } }
                    77, 78, 79 -> for (l in b.ouvidas.shuffled(kotlin.random.Random(s.nextLong()))) b.controle.recebe(l)
                }
                /* some só o sinal do músculo, às vezes com o resultado e todas as repetições dele */
                if (b.vista.janela != null && !calma && b.desvia == null && um(25)) { val ms = 4000 + s.nextInt(12_000); estraga(ms); b.semLeitura(); b.daqui(ms) { b.desvia = null } }
                if (arruma in 1..b.t) { arruma = 0; estraga(0); b.perda = 0.0; b.cortaIda = false; b.cortaVolta = false; b.ida = 5 + s.nextInt(60); b.volta = 5 + s.nextInt(60) }
                if (b.vista.ligacao == Ligacao.DESLIGADA && um(5)) b.liga()
                b.anda(20 + s.nextInt(if (um(8)) 1500 else 200)); acertos(); if (b.agora.entregue.any { it > 0 }) conta(Viu.COM_CORRENTE)
            }
        } catch (e: Throwable) { throw AssertionError("semente $semente, ${e.message}", e) }
        conta(Viu.SESSOES, b.vezesAtivo); conta(Viu.MINUTOS, (b.t / 60000).toInt()); conta(Viu.PELO_ESFORCO, b.porEsforco); conta(Viu.SEM_RESPOSTA, b.eventos.count { it is Evento.SemResposta && it.ordem.abre }); conta(Viu.PARADAS, b.eventos.count { it is Evento.ParadaMudou && it.parada == Parada.PEDINDO })
        for (e in b.eventos) if (e is Evento.Acabou) conta(when (e.como.fim) { Fim.APRENDEU -> Viu.APRENDEU; Fim.NAO_APRENDEU -> Viu.NAO_APRENDEU; Fim.TEMPO -> Viu.TEMPO; Fim.NAO_RELAXOU -> Viu.NAO_RELAXOU; Fim.REDE, Fim.ESCALA, Fim.MUDO -> Viu.DEFEITOS; Fim.CANCELADA -> Viu.CANCELADAS; Fim.DESCONHECIDO -> Viu.SEM_SABER; else -> continue })
        viu
    }

    /** Minutos por semente: -Pacaso=15 para uma rodada longa. */
    @Test fun `horas de uso ao acaso com o leitor`() {
        val minutos = Integer.getInteger("acaso.minutos"); val fila = Executors.newFixedThreadPool(4)
        try {
            val soma = IntArray(Viu.entries.size)
            for (r in (1L..24L).map { fila.submit(Callable { roda(it, minutos) }) }) try { r.get().forEachIndexed { i, v -> soma[i] += v } } catch (e: java.util.concurrent.ExecutionException) { throw e.cause!! }
            println("acaso com leitor: " + Viu.entries.joinToString { "${it.name.lowercase()} ${soma[it.ordinal]}" })
            for ((v, minimo) in listOf(Viu.SESSOES to 80, Viu.APRENDEU to 8, Viu.NAO_APRENDEU to 8, Viu.PROVAS to 40, Viu.JANELAS to 100, Viu.PELO_ESFORCO to 15, Viu.POR_TOQUE to 50, Viu.COM_CORRENTE to 100, Viu.TEMPO to 20, Viu.NAO_RELAXOU to 12, Viu.DEFEITOS to 5, Viu.CANCELADAS to 80, Viu.SEM_SABER to 2, Viu.SEM_RESPOSTA to 5, Viu.COMO_DEVIA to 15, Viu.PARADAS to 60, Viu.PARADAS_LENDO to 4, Viu.QUEDAS to 20))
                assertTrue("o acaso tem de passar por tudo: $v só ${soma[v.ordinal]}", soma[v.ordinal] >= minimo * minutos / 5)
        } finally { fila.shutdownNow() }
    }
}
