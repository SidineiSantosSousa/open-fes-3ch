package br.fes.nucleo

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayOutputStream
import java.util.Random

/** O que o app aceita tem de ser o que a placa aceita, com os mesmos números do outro lado. */
class LimitesTest {
    /** Celular mínimo, para mandar também o que o app se nega a mandar. */
    private class Cru(private val placa: PlacaViva) {
        private val chave = placa.chave(); private val eu = ByteArray(8) { 9 }; private val sorteio = ByteArray(8) { 3 }
        private var k = chave.segredo; private var conta = 0L; private var ouvida = 0L
        private var aberta = false; private var resposta: ByteArray? = null
        private val leitor = Linha.Leitor { q ->
            if (!q.confere(k, SENTIDO_APARELHO)) return@Leitor
            if (q.tipo == Tipo.DESAFIO) { k = cmac(chave.segredo, byteArrayOf('S'.code.toByte()) + eu + sorteio + q.dados.copyOfRange(8, 16)); manda(Tipo.CONFIRMA, ByteArray(0)); return@Leitor }
            ouvida = q.conta
            if (q.tipo == Tipo.RESPOSTA) { aberta = true; if (q.dados.u8(0) == Tipo.PROGRAMA) resposta = q.dados }
        }
        init {
            placa.manda("parear 1"); anda(5000); placa.manda("conecta"); anda(5)
            placa.escreve(Linha.escreve(Quadro.monta(k, SENTIDO_APP, Tipo.OLA, 0, eu + sorteio)))
            repeat(10) { anda(5) }; check(aberta) { "a sessão não abriu" }
        }
        private fun anda(ms: Int) { val r = placa.anda(ms); for ((_, b) in r.radio) leitor.recebe(b); check(r.infracoes == 0) { r.primeira } }
        private fun manda(tipo: Int, d: ByteArray) = placa.escreve(Linha.escreve(Quadro.monta(k, SENTIDO_APP, tipo, ++conta, d)))
        fun programa(d: ByteArray): ByteArray { resposta = null; manda(Tipo.PROGRAMA, le32(ouvida) + d); repeat(5) { anda(1); resposta?.let { return it } }; error("a placa não respondeu") }
    }

    /** Escrita separada da do app, campo por campo, como está em protocolo/README.md. */
    private fun escreve(a: Ajustes): ByteArray {
        val b = ByteArrayOutputStream()
        fun um(v: Int) = b.write(v)
        fun dois(v: Int) { um(v and 255); um(v shr 8 and 255) }
        um(a.frequencia!!); um(a.intervalo!!); dois(a.ligado!! + a.repouso!!); dois(a.sessao!! * 60)
        for (c in a.canais) if (!c.ativo) repeat(10) { um(0) } else { um(1); um(c.areaCm2 ?: 0); dois(a.fase!!); dois(c.inicio); um(a.subida!!); dois(a.ligado - a.subida - a.descida!!); um(a.descida) }
        return b.toByteArray()
    }

    private fun Random.entre(a: Int, b: Int) = a + nextInt(b - a + 1)
    /** Muitas vezes colado no limite e às vezes 1 fora. */
    private fun Random.perto(c: Campo) = when (nextInt(24)) { 0, 1 -> c.min; 2, 3 -> c.max; 4 -> c.min + 1; 5 -> c.max - 1; 6 -> maxOf(0, c.min - 1); 7 -> c.max + 1; else -> entre(c.min, c.max) }
    private fun sorteia(s: Random): Ajustes {
        var fase = s.perto(Campo.FASE); var freq = s.perto(Campo.FREQUENCIA)
        if (s.nextInt(3) == 0) { fase = s.entre(490, 501); freq = 50_000 / fase + s.entre(-1, 1) }      /* em volta dos 10% do tempo */
        var sobe = s.perto(Campo.SUBIDA); var desce = s.perto(Campo.DESCIDA); val ligado = s.perto(Campo.LIGADO); val repouso = s.perto(Campo.REPOUSO)
        if (s.nextInt(3) > 0) { sobe = minOf(101, s.nextInt(ligado + 1)); desce = maxOf(0, minOf(100, ligado - sobe + s.entre(-2, 1))) }
        val canais = List(CANAIS) {
            val inicio = when (s.nextInt(4)) { 0 -> 0; 1, 2 -> s.nextInt(repouso + 1); else -> maxOf(0, repouso + s.entre(-2, 1)) }
            AjusteCanal(s.nextInt(5) < 3, if (s.nextInt(25) == 0) null else s.entre(if (s.nextInt(20) == 0) 0 else 1, AREA_MAX), inicio)
        }
        return Ajustes(freq, fase, s.perto(Campo.INTERVALO), sobe, desce, ligado, repouso, s.perto(Campo.SESSAO), canais)
    }
    /** Nestes dois campos o app é mais apertado que a placa. Fora deles os dois têm de concordar. */
    private fun soDoApp(a: Ajustes) = a.ligado!! !in Campo.LIGADO.min..Campo.LIGADO.max || a.repouso!! > Campo.REPOUSO.max

    @Test fun `app e placa aceitam os mesmos programas`() = PlacaViva().use { placa ->
        val cru = Cru(placa); var sim = 0; var nao = 0; val campos = sortedMapOf<Int, Int>()
        for (semente in 1L..8L) { val s = Random(semente); repeat(1500) {
            val a = sorteia(s); val d = escreve(a); val r = cru.programa(d); val aceito = r.u8(1) == Resultado.FEITO.ordinal; val q = a.problemas()
            if (soDoApp(a)) assertTrue("$a", q.isNotEmpty()) else assertEquals("semente $semente: $a\napp: $q\nplaca: ${r.hex()}", q.isEmpty(), aceito)
            if (!aceito) { nao++; assertEquals(Resultado.FAIXA.ordinal, r.u8(1)); campos.merge(r.u8(6), 1, Int::plus); return@repeat }
            sim++
            assertEquals("resumo", crc16(d).toLong(), r.u32(6))
            if (q.isNotEmpty()) return@repeat
            assertArrayEquals("bytes do app", d, a.bytes())
            val canais = a.canais.withIndex().joinToString("") { (i, c) -> " canal${i + 1}=" + if (!c.ativo) "0,0,0,0,0,0,0" else "1,${c.areaCm2},${a.fase},${c.inicio},${a.subida},${a.ligado!! - a.subida!! - a.descida!!},${a.descida}" }
            assertEquals("vale=1 freq=${a.frequencia} intervalo=${a.intervalo} ciclo=${a.ciclo} sessao=${a.sessao!! * 60}$canais", placa.pergunta("programa"))
        } }
        println("programas: $sim aceitos, $nao recusados, por campo $campos")
        assertTrue("sorteio sem graça: $sim e $nao", sim > 2000 && nao > 2000)
        /* 7, tempo ligado: dentro das faixas não passa de 10%, porque 100 Hz com 500 µs dá exatamente isso. 3, ciclo: raro, só com o ligado fora da faixa */
        assertEquals("todo tipo de recusa tem de aparecer", setOf(1, 2, 4, 5, 6, 8, 9), campos.keys - 3)
    }

    @Test fun `a placa aceita os programas dos estudos`() = PlacaViva().use { placa ->
        val cru = Cru(placa)
        for (p in Programas.todos.filter { !it.livre }) for (e in 0 until maxOf(1, p.etapas.size)) for ((fase, aceita) in p.opcoesFase) {
            val v = p.valores(e); val a = v.copy(fase = fase, frequencia = v.frequencia ?: 20, subida = v.subida ?: 0, descida = v.descida ?: 0, canais = v.canais.map { if (it.ativo) it.copy(areaCm2 = 16) else it })
            assertEquals("${p.codigo}/$e com $fase µs", aceita, cru.programa(escreve(a)).u8(1) == 0); assertEquals(aceita, a.problemas().isEmpty())
        }
    }
}
