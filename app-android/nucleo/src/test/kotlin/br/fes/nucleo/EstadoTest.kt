package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class EstadoTest {
    private val bytes = byteArrayOf(5, 3, 1, 0, 0b10101, 9) + le16(1234) + le16(12000) + le16(5100) + le16(4650) + le32(0x89ABCDEF) + le16(7) + le16(40000) +
        le16(1550) + le16(1549) + 0b11101 + 0 + le16(0) + le16(0) + 0b0010 + 17 + le16(5000) + le16(100) + 0 + -1 + le16(-37)

    @Test fun `lê todos os campos`() {
        assertEquals(42, bytes.size)
        assertEquals(Estado(Fase.ATIVO, 3, 1, 0, true, false, true, false, 9, 1234, 12000, 5100, 4650, 0x89ABCDEF, 7, 40000,
            listOf(CanalEstado(1550, 1549, true, false, true, true, 0), CanalEstado(0, 0, false, true, false, false, 17), CanalEstado(5000, 100, false, false, false, false, 255)), -37, true), Estado.le(bytes))
        assertFalse(Estado.le(bytes.clone().also { it[4] = 0b0101 })!!.porToque)
        val desce = Estado.le(bytes.clone().also { it[26] = 0b1100 })!!.canais[0]; assertTrue("na rampa de descida ainda é tempo ligado, mas não puxa", desce.noTempoLigado && !desce.puxa)
    }

    @Test fun `leitor de músculo nos bits 5 e 6`() {
        fun com(b: Int) = Estado.le(bytes.clone().also { it[4] = b.toByte() })!!
        for (leitor in listOf(false, true)) for (lendo in listOf(false, true)) {
            val e = com(0b10101 or (if (leitor) 32 else 0) or if (lendo) 64 else 0); assertEquals(leitor, e.leitor); assertEquals(lendo, e.lendo)
            assertEquals("o resto não muda", Estado.le(bytes), e.copy(leitor = false, lendo = false))
        }
    }

    @Test fun `tamanho errado e valores novos`() {
        for (n in listOf(0, 39, 41, 43)) assertNull(Estado.le(bytes.copyOf(n)))
        val novo = Estado.le(bytes.clone().also { it[0] = 99; it[2] = -1 })!!
        assertEquals(Fase.DESCONHECIDA, novo.fase); assertTrue("estado desconhecido conta como energizado", novo.fase.energizada); assertNull(novo.canalMotivo)
    }

    @Test fun `fases com energia`() = assertEquals(setOf(Fase.TESTE, Fase.ARMANDO, Fase.ARMADO, Fase.ATIVO, Fase.TERMINANDO, Fase.DESCONHECIDA), Fase.entries.filter { it.energizada }.toSet())

    @Test fun `resultados seguem o protocolo`() {
        assertEquals(Resultado.FEITO, Resultado.de(0)); assertEquals(Resultado.SATURADO, Resultado.de(10)); assertEquals(Resultado.VELHA, Resultado.de(16)); assertEquals(Resultado.DESCANSO, Resultado.de(17)); assertEquals(Resultado.SEM_CONTRACAO, Resultado.de(18))
        for (n in listOf(19, 20, 200, 255)) assertEquals(Resultado.DESCONHECIDO, Resultado.de(n))
        assertEquals(setOf(Resultado.FEITO, Resultado.COMECOU), Resultado.entries.filter { it.ok }.toSet())
    }

    @Test fun `parada não percebida avisa primeiro do botão com defeito`() {
        val t = Motivo.oQueFazer(Motivo.SEM_PARADA_NO_TESTE)!!
        assertTrue(t, "tire os 12 V e não use o aparelho" in t)
        assertTrue("o caso perigoso vem antes de refazer", t.indexOf("12 V") < t.indexOf("refaça"))
    }

    /** O mesmo que o programa do PC confere em quem_mexe_na_saida_para_antes (app-pc/nucleo/tests/textos.rs). */
    @Test fun `quem mexe nas saídas aperta a parada e espera antes`() {
        var quantos = 0
        for (n in 0..255) {
            val t = Motivo.oQueFazer(n)?.lowercase() ?: continue
            if ("saída" !in t && "cabo" !in t) continue
            val i = listOf("aperte o botão de parada e deixe apertado", "15 s", "saídas", "reconheça a falha", "depois solte o botão", "refaça o teste").map(t::indexOf)
            quantos++; assertTrue("$n: $t", i[0] >= 0 && i == i.sorted())
        }
        assertTrue("$quantos", quantos > 20)
        for (n in 0..255) assertEquals("$n", Motivo.tiraOs12V(n), n >= 20 && Motivo.oQueFazer(n)!!.lowercase().let { "tire os 12 v" in it && "15 s" !in it })
        /* na falha o que fazer vem antes do motivo; fora dela o conselho só faz sentido depois */
        for (n in 0..255) { val r = Motivo.recado(n, 1); assertTrue(r, if (n >= 20) r.startsWith(Motivo.oQueFazer(n)!!) && r.endsWith(Motivo.texto(n, 1)) else r.startsWith(Motivo.texto(n, 1)) && r.endsWith(Motivo.oQueFazer(n) ?: Motivo.texto(n, 1))) }
    }

    /** Na placa que lê o músculo, o 25 também é o de quem ficou sem ler as tensões. Na T2 nada muda. */
    @Test fun `o motivo 25 diz mais na placa que lê o músculo`() {
        assertEquals("O programa do aparelho atrasou.", Motivo.texto(25)); assertEquals("O programa do aparelho atrasou ou ficou sem ler as tensões.", Motivo.texto(25, leitor = true)); assertTrue(Motivo.recado(25, leitor = true).endsWith("sem ler as tensões."))
        for (n in (0..255) - 25) { assertEquals(Motivo.texto(n, 1), Motivo.texto(n, 1, true)); assertEquals(Motivo.recado(n, 1), Motivo.recado(n, 1, true)) }
        for (leitor in listOf(false, true)) for (n in listOf(24, 25)) {
            val e = Estado.le(bytes.clone().also { it[1] = n.toByte(); it[4] = if (leitor) 0b100000 else 0 })!!; assertEquals(Motivo.texto(n, 1, leitor), e.porque); assertEquals(Motivo.recado(n, 1, leitor), e.recado); assertEquals(leitor && n == 25, e.podeEstarSemLer)
        }
    }

    @Test fun `todo motivo tem texto e toda falha tem conduta`() {
        val conhecidos = (0..9) + (20..29) + (41..55)              /* o 55 é só da placa que lê o músculo */
        for (n in 0..255) {
            val t = Motivo.texto(n, 1)
            assertEquals("$n: $t", n !in conhecidos, t.contains("não conhece"))
            if (n >= 20) { assertTrue(Motivo.falha(n)); assertNotNull("$n", Motivo.oQueFazer(n)) } else assertFalse(Motivo.falha(n))
        }
        for (n in listOf(23, 24, 26, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55)) { assertTrue(Motivo.texto(n, 2).contains("canal 3")); assertNotEquals(Motivo.texto(n, 2), Motivo.texto(n)) }
        assertEquals("Teste, passo 7: o leitor do músculo do canal 2 não abriu.", Motivo.texto(55, 1))
        assertEquals("a mesma conduta das outras falhas do teste", Motivo.oQueFazer(49), Motivo.oQueFazer(55))
    }
}
