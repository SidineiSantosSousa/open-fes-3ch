package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class CifraTest {
    @Test fun crc() = assertEquals(0x29B1, crc16("123456789".toByteArray()))

    @Test fun `assinatura da RFC 4493`() {
        val k = "2b7e151628aed2a6abf7158809cf4f3c".deHex()
        val m = "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710".deHex()
        for ((n, r) in listOf(0 to "bb1d6929e95937287fa37d129b756746", 16 to "070a16b46b4d4144f79bdd9dd04a287c", 40 to "dfa66747de9ae63030ca32611497c827", 64 to "51f0bebf7e3b9d92fc49741779363cfe"))
            assertEquals("$n bytes", r, cmac(k, m.copyOf(n)).hex())
    }

    @Test fun `chave boa vai e volta`() {
        val c = Chave(ByteArray(8) { (it * 7 + 1).toByte() }, ByteArray(16) { (it * 31 + 250).toByte() })
        val lida = Chave.le(" ${c.texto()}\n")
        assertNotNull(lida)
        assertEquals(c.id.hex(), lida!!.id.hex()); assertEquals(c.segredo.hex(), lida.segredo.hex())
        assertEquals("01080f161d242b32", lida.numero)
        assertEquals(37, c.texto().length)
        assertFalse("o segredo não pode aparecer num registro", c.toString().contains(c.segredo.hex()) || c.toString().contains(c.texto()))
    }

    @Test fun `chave ruim é recusada`() {
        val boa = Chave(ByteArray(8), ByteArray(16) { -1 }).texto()
        for (t in listOf("", "FES1:", boa.dropLast(1), boa + "A", boa.replace("FES1", "FES2"), boa.lowercase().replace("fes1", "fes1"), boa.replaceRange(10, 11, "*"), boa.replaceRange(10, 11, "+"),
            boa.replaceRange(10, 11, "/"), boa.replaceRange(36, 37, "="), boa.replaceRange(20, 21, " "), "https://exemplo.com/" + boa)) assertNull("aceitou \"$t\"", Chave.le(t))
        assertTrue(boa.any { it == '_' })                      /* base64 com - e _, não com + e / */
        assertNotNull(Chave.le(boa))
    }
}
