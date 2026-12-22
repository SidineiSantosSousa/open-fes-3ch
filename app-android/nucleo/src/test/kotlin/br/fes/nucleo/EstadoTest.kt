package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class EstadoTest {
    private val bytes = byteArrayOf(5, 3, 1, 0, 0b0101, 9) + le16(1234) + le16(12000) + le16(5100) + le16(4650) + le32(0x89ABCDEF) + le16(7) + le16(40000) +
        le16(1550) + le16(1549) + 0b1101 + le16(0) + le16(0) + 0b0010 + le16(5000) + le16(100) + 0 + le16(-37)

    @Test fun `lê todos os campos`() {
        assertEquals(39, bytes.size)
        assertEquals(Estado(Fase.ATIVO, 3, 1, 0, true, false, true, false, 9, 1234, 12000, 5100, 4650, 0x89ABCDEF, 7, 40000,
            listOf(CanalEstado(1550, 1549, true, false, true, true), CanalEstado(0, 0, false, true, false, false), CanalEstado(5000, 100, false, false, false, false)), -37), Estado.le(bytes))
    }

    @Test fun `tamanho errado e valores novos`() {
        for (n in listOf(0, 38, 40)) assertNull(Estado.le(bytes.copyOf(n)))
        val novo = Estado.le(bytes.clone().also { it[0] = 99; it[2] = -1 })!!
        assertEquals(Fase.DESCONHECIDA, novo.fase); assertTrue("estado desconhecido conta como energizado", novo.fase.energizada); assertNull(novo.canalMotivo)
    }

    @Test fun `fases com energia`() = assertEquals(setOf(Fase.TESTE, Fase.ARMANDO, Fase.ARMADO, Fase.ATIVO, Fase.TERMINANDO, Fase.DESCONHECIDA), Fase.entries.filter { it.energizada }.toSet())

    @Test fun `resultados seguem o protocolo`() {
        assertEquals(Resultado.FEITO, Resultado.de(0)); assertEquals(Resultado.SATURADO, Resultado.de(10)); assertEquals(Resultado.VELHA, Resultado.de(16))
        for (n in listOf(17, 18, 200, 255)) assertEquals(Resultado.DESCONHECIDO, Resultado.de(n))
        assertEquals(setOf(Resultado.FEITO, Resultado.COMECOU), Resultado.entries.filter { it.ok }.toSet())
    }

    @Test fun `parada não percebida avisa primeiro do botão com defeito`() {
        val t = Motivo.oQueFazer(Motivo.SEM_PARADA_NO_TESTE)!!
        assertTrue(t, "tire os 12 V e não use o aparelho" in t)
        assertTrue("o caso perigoso vem antes de refazer", t.indexOf("12 V") < t.indexOf("refaça"))
    }

    @Test fun `todo motivo tem texto e toda falha tem conduta`() {
        val conhecidos = (0..7) + (20..29) + (41..54)
        for (n in 0..255) {
            val t = Motivo.texto(n, 1)
            assertEquals("$n: $t", n !in conhecidos, t.contains("não conhece"))
            if (n >= 20) { assertTrue(Motivo.falha(n)); assertNotNull("$n", Motivo.oQueFazer(n)) } else assertFalse(Motivo.falha(n))
        }
        for (n in listOf(23, 24, 26, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54)) { assertTrue(Motivo.texto(n, 2).contains("canal 3")); assertNotEquals(Motivo.texto(n, 2), Motivo.texto(n)) }
    }
}
