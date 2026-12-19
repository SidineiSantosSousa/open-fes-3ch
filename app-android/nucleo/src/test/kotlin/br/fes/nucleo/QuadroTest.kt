package br.fes.nucleo

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class QuadroTest {
    private val k = ByteArray(16) { it.toByte() }
    private val chegou = mutableListOf<Quadro>()
    private val leitor = Linha.Leitor { chegou += it }
    private fun linha(conta: Long = 5, n: Int = 10) = Linha.escreve(Quadro.monta(k, SENTIDO_APARELHO, Tipo.ESTADO, conta, ByteArray(n) { it.toByte() }))

    @Test fun `quadro vai e volta`() {
        for (n in 0..DADOS_MAX) {
            val b = Quadro.monta(k, SENTIDO_APP, Tipo.PROGRAMA, 0xFEDCBA98, ByteArray(n) { (it * 3).toByte() })
            val q = Quadro.le(b)!!
            assertEquals(17 + n, b.size); assertEquals(Tipo.PROGRAMA, q.tipo); assertEquals(0xFEDCBA98, q.conta); assertArrayEquals(ByteArray(n) { (it * 3).toByte() }, q.dados)
            assertTrue(q.confere(k, SENTIDO_APP))
            assertFalse("sentido trocado", q.confere(k, SENTIDO_APARELHO)); assertFalse("outra chave", q.confere(ByteArray(16), SENTIDO_APP))
        }
    }

    @Test fun `quadro estragado`() {
        val b = Quadro.monta(k, SENTIDO_APP, Tipo.VIVO, 1, ByteArray(4))
        for (i in 0 until b.size * 8) assertNull("bit $i", Quadro.le(b.clone().also { it[i / 8] = (it[i / 8].toInt() xor (1 shl i % 8)).toByte() }))
        for (n in 0 until b.size) assertNull("$n bytes", Quadro.le(b.copyOf(n)))
        assertNull(Quadro.le(b + 0))
        /* CRC refeito por quem não tem a chave: o quadro abre, a assinatura não confere */
        for (i in 0 until (b.size - 2) * 8) {
            val r = b.copyOf(b.size - 2).also { it[i / 8] = (it[i / 8].toInt() xor (1 shl i % 8)).toByte() }
            Quadro.le(r + le16(crc16(r)))?.let { assertFalse("bit $i", it.confere(k, SENTIDO_APP)) }
        }
    }

    @Test fun `linha só com letras seguras`() = repeat(200) { i ->
        val t = String(linha(i.toLong(), i % 57), Charsets.US_ASCII)
        assertTrue(t, Regex("~[A-Za-z0-9_-]+\n").matches(t))
    }

    @Test fun `pedaços de qualquer tamanho`() {
        val tudo = linha(1) + linha(2, 39) + linha(3, 0)
        for (n in 1..tudo.size) { chegou.clear(); tudo.toList().chunked(n).forEach { leitor.recebe(it.toByteArray()) }; assertEquals("de $n em $n", listOf(1L, 2L, 3L), chegou.map { it.conta }) }
        assertEquals(0, leitor.ruins)
    }

    @Test fun `avisos do módulo e lixo`() {
        leitor.recebe("\r\nOK\r\n+EVENT:BLE_CONNECTED\r\n>".toByteArray() + linha(1))     /* o '>' vem grudado no quadro */
        leitor.recebe("ready\r\n\r\n\n".toByteArray() + linha(2))
        assertEquals(listOf(1L, 2L), chegou.map { it.conta }); assertEquals(0, leitor.ruins)
        leitor.recebe("~\n~***\n~AQ\n~AQMF+EVENT:BLE_DISCONNECT\r\n".toByteArray())
        leitor.recebe(ByteArray(256) { it.toByte() } + '\n'.code.toByte())
        assertTrue(leitor.ruins >= 4); assertEquals(2, chegou.size)
        leitor.recebe("~AQMF".toByteArray() + linha(3))                                    /* quadro cortado com outro inteiro atrás */
        assertEquals(3L, chegou.last().conta)
    }

    @Test fun `linha comprida demais`() {
        leitor.recebe(ByteArray(100_000) { 'A'.code.toByte() }); leitor.recebe(linha(1))
        assertTrue("um quadro no fim de uma linha sem fim não vale", chegou.isEmpty())
        leitor.recebe(linha(2)); assertEquals(listOf(2L), chegou.map { it.conta })
        leitor.recebe("~AAAA".toByteArray()); leitor.limpa(); leitor.recebe(linha(3)); assertEquals(3L, chegou.last().conta)
    }

    /** A última letra tem de 0 a 4 bits sem uso; com todas as assinaturas, nenhuma letra trocada pode passar. */
    @Test fun `uma letra trocada nunca passa`() {
        val k = ByteArray(16) { it.toByte() }
        for (tam in 0..2) for (n in 0 until 64) {
            val boa = Linha.escreve(Quadro.monta(k, SENTIDO_APP, Tipo.VIVO, n.toLong(), ByteArray(tam)))
            var lidos = 0; val l = Linha.Leitor { lidos++ }
            l.recebe(boa); assertEquals(1, lidos)
            for (i in 1 until boa.size - 1) for (x in 33..126) if (x != boa[i].toInt() && x != '~'.code) {
                l.recebe(boa.clone().also { it[i] = x.toByte() }); if (lidos != 1 && i == boa.size - 2) throw AssertionError("$tam $n $x")
                lidos = 1
            }
        }
    }
}
