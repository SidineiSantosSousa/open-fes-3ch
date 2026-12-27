package br.fes.nucleo

import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneId
import java.time.ZoneOffset
import kotlin.math.sqrt
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A mensagem LEITURA, o ponto de disparo e o que a tela diz. Sem placa nenhuma. */
class LeituraTest {
    private fun canal(nivel: Int, rede: Int = 60, parada: Int = 146, qualidade: Int = 0, repouso: Int = 0, esforco: Int = 0, gatilho: Int = 0) =
        le16(nivel) + le16(rede) + parada.toByte() + qualidade.toByte() + le16(repouso) + le16(esforco) + le16(gatilho)
    private val bytes = byteArrayOf(3, 8, 200.toByte(), 0b101, 2, 47) + le16(300) + 17 + le16(40000) + canal(65535, 1100, 165, 3, 12, 34, 0) + canal(123, 61, 146, 1, 20, 180, 60) + canal(0, 0, 0, 0)

    @Test fun `lê todos os campos`() {
        assertEquals(47, bytes.size)
        assertEquals(Leitura(FaseLeitura.ESCUTA, Fim.APRENDEU, 200, 0b101, 2, 47, 300, 17, 40000,
            listOf(CanalLeitura(null, 1100, 3300, Qualidade.REDE, 12, 34, 0), CanalLeitura(123, 61, 2920, Qualidade.BOM, 20, 180, 60), CanalLeitura(0, 0, 0, Qualidade.NADA, 0, 0, 0))), Leitura.le(bytes))
    }

    @Test fun `tamanho errado e valores novos`() {
        for (n in listOf(0, 11, 42, 46, 48)) assertNull(Leitura.le(bytes.copyOf(n)))
        val novo = Leitura.le(bytes.clone().also { it[0] = 99; it[1] = 77; it[16] = -1 })!!
        assertEquals(FaseLeitura.DESCONHECIDA, novo.fase); assertEquals("Espere", novo.ordem); assertNull(novo.segundos)
        assertEquals(Fim.DESCONHECIDO, novo.fim); assertEquals(Qualidade.DESCONHECIDA, novo.canais[0].qualidade)
        /* os números das listas são os de musculo.h: só se acrescenta no fim, antes do desconhecido */
        assertEquals(listOf(0, 1, 2, 3, 4, 5), listOf(FaseLeitura.PARADO, FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA, FaseLeitura.DESCANSO, FaseLeitura.ESFORCO).map { it.ordinal })
        assertEquals((0..9).toList(), listOf(Fim.NENHUM, Fim.BASTOU, Fim.TEMPO, Fim.NAO_RELAXOU, Fim.REDE, Fim.ESCALA, Fim.MUDO, Fim.CANCELADA, Fim.APRENDEU, Fim.NAO_APRENDEU).map { it.ordinal })
        assertEquals((0..5).toList(), listOf(Qualidade.NADA, Qualidade.BOM, Qualidade.FRACO, Qualidade.REDE, Qualidade.ESCALA, Qualidade.MUDO).map { it.ordinal })
    }

    private fun leitura(fase: FaseLeitura = FaseLeitura.PARADO, fim: Fim = Fim.NENHUM, vez: Int = 0, faltaDs: Int = 0, gatilho: Int = 0, pico: Int = 0, vararg canais: CanalLeitura) =
        Leitura(fase, fim, 1, 1, vez, faltaDs, gatilho, 0, pico, List(CANAIS) { canais.getOrElse(it) { CanalLeitura(null, 0, 0, Qualidade.NADA, 0, 0, 0) } })
    private fun aprendeu(q: Qualidade, repouso: Int = 0, esforco: Int = 0, gatilho: Int = 0) = CanalLeitura(null, 60, 2920, q, repouso, esforco, gatilho)

    @Test fun `a ordem do momento e os segundos`() {
        fun diz(f: FaseLeitura, ds: Int, vez: Int = 0) = leitura(f, vez = vez, faltaDs = ds).let { it.ordem to it.segundos }
        assertEquals("Espere" to null, diz(FaseLeitura.PARADO, 0)); assertEquals("Espere" to null, diz(FaseLeitura.PREPARA, 0))
        assertEquals("Relaxe" to null, diz(FaseLeitura.RELAXA, 80)); assertEquals("Faça força" to 5, diz(FaseLeitura.ESCUTA, 41)); assertEquals("Faça força" to 1, diz(FaseLeitura.ESCUTA, 1))
        assertEquals("Relaxe" to 6, diz(FaseLeitura.DESCANSO, 60)); assertEquals("Relaxe até o sinal baixar" to null, diz(FaseLeitura.DESCANSO, 0, 1))
        assertEquals("Faça força, esforço 2 de 3" to 5, diz(FaseLeitura.ESFORCO, 50, 2))
    }

    /* ---- o ponto de disparo ---- */

    @Test fun `ajuste anda um oitavo por vez e para nos limites`() {
        val p = Ponto(0, 50, 10, 250, 0)
        assertTrue(p.vale); assertEquals(25.0, p.vezes, 0.0); assertEquals(12, p.minimo); assertEquals(225, p.maximo)
        assertEquals(44, p.maisFacil()!!.gatilho); assertEquals(56, p.maisDificil()!!.gatilho); assertEquals("só o ponto muda", p, p.maisFacil()!!.copy(gatilho = 50))
        fun desce(q: Ponto) = generateSequence(q) { it.maisFacil() }.map { it.gatilho }.toList()
        fun sobe(q: Ponto) = generateSequence(q) { it.maisDificil() }.map { it.gatilho }.toList()
        assertEquals(listOf(50, 44, 39, 34, 30, 26, 23, 20, 18, 16, 14, 12), desce(p)); assertEquals(listOf(50, 56, 63, 71, 80, 90, 101, 114, 128, 144, 162, 182, 205, 225), sobe(p))
        assertNull(p.copy(gatilho = 12).maisFacil()); assertNull(p.copy(gatilho = 225).maisDificil())
        assertEquals("a placa não aceita menos de 1 µV", 10, desce(Ponto(1, 12, 3, 40, 0)).last()); assertEquals("nem mais de 2 mV", 20_000, sobe(Ponto(1, 15_000, 5000, 60_000, 0)).last())
        for (q in listOf(p, Ponto(2, 20, 14, 28, 0))) for (g in desce(q) + sobe(q)) assertTrue("$g", g * 100 >= q.repouso * 115 && g * 10 <= q.esforco * 9)
    }

    @Test fun `ponto fora do lugar não vale`() {
        val p = Ponto(0, 50, 10, 250, 0)
        for (ruim in listOf(p.copy(canal = -1), p.copy(canal = CANAIS), p.copy(gatilho = 9), p.copy(gatilho = 11), p.copy(gatilho = 226), p.copy(repouso = 0), p.copy(esforco = 0), p.copy(repouso = 250), p.copy(esforco = 65535), p.copy(gatilho = 20_001, esforco = 60_000), p.copy(gatilho = Int.MIN_VALUE)))
            { assertFalse("$ruim", ruim.vale); assertNull(ruim.maisFacil()); assertNull(ruim.maisDificil()) }
    }

    /** O que a placa aceita como bom tem 1,5 vez o repouso e ponto de 1 µV ou mais: cabe sempre no ajuste. */
    @Test fun `todo ponto que a placa ensina vale`() {
        var n = 0
        for (r in 1..400) for (e in r..r * 12 step maxOf(1, r / 7)) { val g = sqrt(r.toDouble() * e).toInt(); if (e * 10 < 15 * r || g < 10) continue; n++; assertTrue("$r $e $g", Ponto(0, g, r, e, 0).vale) }
        assertTrue("$n", n > 20_000)
    }

    @Test fun `escolhe o canal de maior esforço em relação ao repouso`() {
        val l = leitura(fim = Fim.APRENDEU, canais = arrayOf(aprendeu(Qualidade.BOM, 20, 100, 44), aprendeu(Qualidade.BOM, 10, 64, 25), aprendeu(Qualidade.FRACO, 5, 60, 20)))
        assertEquals(Ponto(1, 25, 10, 64, 77), l.ponto(listOf(0, 1, 2), 77)); assertEquals("só entre os do movimento", Ponto(0, 44, 20, 100, 77), l.ponto(listOf(0, 2), 77)); assertNull(l.ponto(listOf(2), 77))
    }

    @Test fun `bem diferente é mais de duas vezes para qualquer lado`() {
        val p = Ponto(0, 50, 20, 200, 0)
        for (igual in listOf(p, p.copy(repouso = 40), p.copy(repouso = 10), p.copy(esforco = 400), p.copy(esforco = 100))) { assertFalse("$igual", igual.mudouMuito(p)); assertFalse(p.mudouMuito(igual)) }
        for (outro in listOf(p.copy(repouso = 41), p.copy(repouso = 9), p.copy(esforco = 401), p.copy(esforco = 99))) { assertTrue("$outro", outro.mudouMuito(p)); assertTrue(p.mudouMuito(outro)) }
    }

    @Test fun `de quando é o ponto`() {
        val fuso = ZoneOffset.ofHours(-3); fun em(m: Int, d: Int, h: Int, min: Int, ano: Int = 2026) = LocalDateTime.of(ano, m, d, h, min).toInstant(fuso).toEpochMilli()
        val velho = "O sinal muda de um dia para o outro: aprenda de novo antes de usar."; fun idade(quando: Long, agora: Long) = Ponto(0, 50, 10, 250, quando).idade(agora, fuso)
        assertEquals("Aprendido hoje, 14:32", idade(em(12, 25, 14, 32), em(12, 25, 23, 59))); assertEquals("Aprendido hoje, 08:05", idade(em(12, 25, 8, 5), em(12, 25, 9, 0)))
        assertEquals("a meia-noite é a do lugar, não a de Londres", "Aprendido em 24/12. $velho", idade(em(12, 24, 23, 59), em(12, 25, 0, 1))); assertEquals("Aprendido em 03/02. $velho", idade(em(2, 3, 9, 0), em(12, 25, 9, 0)))
        assertEquals("Aprendido em 25/12/2025. $velho", idade(em(12, 25, 9, 0, 2025), em(12, 25, 9, 0)))
        assertTrue("relógio do celular no fuso dele", Ponto(0, 50, 10, 250, Instant.now().toEpochMilli()).idade(Instant.now().toEpochMilli(), ZoneId.systemDefault()).startsWith("Aprendido"))
    }

    @Test fun `guardado e lido de volta`() {
        val p = Ponto(2, 50, 10, 250, 1_766_000_000_000)
        assertEquals(p, Json.decodeFromString(Ponto.serializer(), Json.encodeToString(Ponto.serializer(), p)))
        assertEquals("P1/1+3", Ponto.chave("P1", listOf(2, 0))); assertTrue("cada programa e cada movimento tem o seu", Ponto.chave("P1", listOf(0)) != Ponto.chave("P2", listOf(0)))
        assertTrue(Ponto.JANELA_PADRAO in Ponto.JANELAS); assertEquals(listOf(3, 5, 10, 20), Ponto.JANELAS)
    }

    /* ---- o que a tela diz ---- */

    private val pediu = Janela(Pedido.ESCUTAR, 0, listOf(0), 50); private val prova = pediu.copy(pedido = Pedido.EXPERIMENTAR); private val licao = Janela(Pedido.APRENDER, 0, listOf(0, 1))

    @Test fun `como acabou uma janela`() {
        fun diz(fim: Fim, j: Janela = pediu, pico: Int = 0, vezes: Int = 0, facil: Boolean = true) = Desfecho(j, fim, leitura(fim = fim, gatilho = 50, pico = pico), vezes, facil).recado
        assertEquals("Esforço percebido. Pode soltar a força.", diz(Fim.BASTOU)); assertEquals("Passou do ponto. Com a sessão ligada, isso começaria a contração.", diz(Fim.BASTOU, prova))
        assertTrue(Desfecho(pediu, Fim.BASTOU).contraiu); assertFalse("a prova não solta nada", Desfecho(prova, Fim.BASTOU).contraiu); assertEquals("mesmo sem a mensagem", "Esforço percebido. Pode soltar a força.", Desfecho(pediu, Fim.BASTOU).recado)
        for (j in listOf(pediu, prova)) {
            assertEquals("O tempo acabou. O sinal chegou a 70% do ponto. Toque para tentar de novo.", diz(Fim.TEMPO, j, 35, 1)); assertEquals("O tempo acabou. O sinal chegou a 98% do ponto. Toque para tentar de novo.", diz(Fim.TEMPO, j, 49, 2))
            val chegou = "O sinal chegou ao ponto, mas não o bastante. Relaxe bem antes e, na hora da força, segure um pouco mais."; for (v in 1..2) for (p in listOf(50, 90)) assertEquals(chegou, diz(Fim.TEMPO, j, p, v))
            assertEquals("O tempo acabou. O sinal chegou a 0% do ponto. Toque para tentar de novo. Se preferir, use \"Mais fácil\", ou aprenda de novo.", diz(Fim.TEMPO, j, 0, 3))
            /* com o sinal já no ponto, agora ou numa das vezes de antes, ou sem mais passo no ajuste */
            assertEquals("$chegou Se preferir, aprenda de novo.", diz(Fim.TEMPO, j, 90, 4)); assertEquals("O tempo acabou. O sinal chegou a 70% do ponto. Toque para tentar de novo. Se preferir, aprenda de novo.", diz(Fim.TEMPO, j, 35, 3, facil = false))
            assertEquals("A notícia da placa atrasou e a espera fechou. Toque para tentar de novo.", Desfecho(j, Fim.CANCELADA, atrasou = true).recado)
            assertEquals("O músculo não relaxou a tempo. Apoie o braço, espere um pouco e toque de novo.", diz(Fim.NAO_RELAXOU, j))
            assertEquals("Interferência demais, ou eletrodo solto. Pare tudo antes de mexer em eletrodo ou fio.", diz(Fim.REDE, j))
            assertEquals("O sinal passou do que a placa consegue ler. Pode ser fio balançando ou eletrodo mal colado. Pare tudo antes de mexer em eletrodo ou fio.", diz(Fim.ESCALA, j))
            assertEquals("O leitor deste canal não respondeu. Continue por toque. Se repetir, não use a leitura.", diz(Fim.MUDO, j)); assertNull("foi a pessoa ou a parada", diz(Fim.CANCELADA, j))
            assertEquals("Acabou, mas não soube o resultado: a resposta da placa se perdeu. Toque para tentar de novo.", Desfecho(j, Fim.DESCONHECIDO).recado); assertEquals("A placa acabou por um motivo que este app não conhece.", diz(Fim.DESCONHECIDO, j))
        }
    }

    @Test fun `como acabou um aprendizado`() {
        fun diz(fim: Fim, vararg c: CanalLeitura, canais: List<Int> = listOf(0, 1)) = Desfecho(licao.copy(canais = canais), fim, leitura(fim = fim, canais = c))
        val bom = diz(Fim.APRENDEU, aprendeu(Qualidade.REDE), aprendeu(Qualidade.BOM, 10, 64, 25)); assertEquals("Aprendi. O esforço deu 6,4 vezes o repouso. Canal lido: 2.", bom.recado); assertEquals(Ponto(1, 25, 10, 64, 9), bom.ponto(9))
        val fraco = diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.FRACO, 40, 50), aprendeu(Qualidade.FRACO, 40, 50)); assertNull("o ponto antigo continua", fraco.ponto(9))
        assertEquals("Não aprendi. Canais 1 e 2: o esforço foi fraco ou curto demais. Apoie o braço e tente de novo. Se continuar assim, siga por toque: nem todo músculo dá sinal bastante.", fraco.recado)
        assertEquals("Não aprendi. Canal 1: o esforço foi fraco ou curto demais. Canal 2: interferência demais, ou eletrodo solto. Pare tudo, confira os três eletrodos do canal e tente de novo.", diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.FRACO), aprendeu(Qualidade.REDE)).recado)
        assertEquals("Não aprendi. Canal 1: o sinal passou do que a placa consegue ler. Pare tudo, confira os três eletrodos do canal e tente de novo.", diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.ESCALA), canais = listOf(0)).recado)
        assertEquals("um leitor que não responde não melhora com outra tentativa", "Não aprendi. Canal 1: o leitor não respondeu. Siga por toque. Se repetir, não use a leitura.", diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.MUDO), canais = listOf(0)).recado)
        assertEquals("Não aprendi. Canais 1 e 3: o sinal passou do que a placa consegue ler. Canal 2: o leitor não respondeu. Pare tudo, confira os três eletrodos do canal e tente de novo.", diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.ESCALA), aprendeu(Qualidade.MUDO), aprendeu(Qualidade.ESCALA), canais = listOf(0, 1, 2)).recado)
        assertTrue(diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.REDE), aprendeu(Qualidade.REDE), aprendeu(Qualidade.REDE), canais = listOf(0, 1, 2)).recado!!.startsWith("Não aprendi. Canais 1, 2 e 3: interferência demais, ou eletrodo solto. Pare"))
        assertEquals("Não aprendi. Canal 1: sem resultado. Siga por toque. Se repetir, não use a leitura.", diz(Fim.NAO_APRENDEU, aprendeu(Qualidade.NADA), canais = listOf(0)).recado)
        val fora = diz(Fim.APRENDEU, aprendeu(Qualidade.BOM, 10, 64, 9), canais = listOf(0)); assertNull("um ponto que a placa não aceitaria não se guarda", fora.ponto(9)); assertTrue(fora.recado, fora.recado!!.startsWith("Não aprendi. Canal 1: o ponto ficou fora do que a placa aceita."))
        for (f in listOf(Fim.APRENDEU, Fim.NAO_APRENDEU)) { val d = Desfecho(licao, f); assertNull(d.ponto(9)); assertTrue(d.recado!!.contains("não soube o resultado")) }
    }

    /** Os segundos vêm arredondados para cima e param em 255. A janela só abre com a certeza de que nenhum canal contrai nem vai contrair, e a dúvida custa menos de 1 s. */
    @Test fun `a janela espera a certeza de que todos acabaram`() {
        val parado = CanalEstado(0, 0, false, false, false, true)
        for (ligado in listOf(10, 35, 60)) for (repouso in listOf(20, 45, 1200, 2900)) for (inicio in listOf(0, 15)) {
            val ciclo = ligado + repouso; val a = Ajustes(35, 300, 80, 2, 2, ligado, repouso, 10, listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, inicio, 1), AjusteCanal()), true)
            for (ds in 1..ciclo) {                              /* desde o toque que contraiu o canal 2, em décimos de segundo */
                val falta = ciclo - ds; val e = Estado(Fase.ATIVO, 0, null, 0, true, true, false, false, 0, 600, 12_000, 5100, 4650, 0, 0, 0, listOf(parado, parado.copy(noTempoLigado = ds > inicio && ds < inicio + ligado, faltaS = minOf(255, (falta + 9) / 10)), parado), 0, true, true)
                val pode = Vista(Ligacao.CONECTADA, estado = e, atual = true, emVigor = a, porEsforco = true).podeEscutar(0); val caso = "ligado $ligado, repouso $repouso, início $inicio, aos $ds décimos"
                if (ds < inicio + ligado) assertFalse("ainda contrai, ou vai contrair: $caso", pode); if (ds >= inicio + ligado + 10 && falta <= 2540) assertTrue("já acabou: $caso", pode)
            }
        }
    }

    /** A barra é linear. Escutando, o ponto está sempre no meio. Aprendendo, ela cresce com o maior sinal, a partir de 20 µV. */
    @Test fun `barra do sinal`() {
        fun nivel(vararg n: Int?) = leitura(FaseLeitura.ESCUTA, canais = Array(n.size) { CanalLeitura(n[it], 60, 2920, Qualidade.NADA, 0, 0, 0) })
        fun barra(j: Janela?, vararg n: Int?) = Vista(janela = j, leitura = if (n.isEmpty()) null else nivel(*n)).barra
        assertEquals(0f, barra(pediu, 0), 0f); assertEquals(.5f, barra(pediu, 50), 1e-6f); assertEquals(.25f, barra(pediu, 25), 1e-6f); assertEquals("não passa do fim", 1f, barra(pediu, 900), 0f)
        assertEquals("sem nível", 0f, barra(pediu, null), 0f); assertEquals("sem notícia", 0f, barra(pediu), 0f); assertEquals("sem janela", 0f, barra(null, 50), 0f)
        assertEquals(.5f, barra(licao, 100, 40), 1e-6f); assertEquals("o maior dos canais lidos", .5f, barra(licao, 40, 100), 1e-6f); assertEquals("o canal 3 não é deste movimento", .2f, barra(licao, 40, null, 190), 1e-6f)
        assertEquals("160 é o maior nível em que ela ainda vai até 20 µV", .8f, barra(licao.copy(maior = 160), 160), 1e-6f); assertEquals(.8f, barra(licao.copy(maior = 1000), 1000), 1e-6f); assertEquals(.4f, barra(licao.copy(maior = 1000), 500), 1e-6f)
        assertEquals("Espere", Vista(janela = pediu).ordemDaVez); assertEquals("Faça força", Vista(janela = pediu, leitura = nivel(1)).ordemDaVez); assertNull(Vista().ordemDaVez)
    }
}
