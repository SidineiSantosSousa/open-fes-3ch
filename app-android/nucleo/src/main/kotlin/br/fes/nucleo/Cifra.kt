package br.fes.nucleo

import java.security.MessageDigest
import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.spec.SecretKeySpec

internal fun crc16(d: ByteArray, fim: Int = d.size): Int {
    var c = 0xFFFF
    for (i in 0 until fim) {
        c = c xor ((d[i].toInt() and 0xFF) shl 8)
        repeat(8) { c = ((c shl 1) xor (if (c and 0x8000 != 0) 0x1021 else 0)) and 0xFFFF }
    }
    return c
}

/** AES-CMAC de 128 bits (RFC 4493). */
internal fun cmac(chave: ByteArray, m: ByteArray): ByteArray {
    val aes = Cipher.getInstance("AES/ECB/NoPadding").apply { init(Cipher.ENCRYPT_MODE, SecretKeySpec(chave, "AES")) }
    fun dobra(b: ByteArray): ByteArray {
        val r = ByteArray(16) { i -> ((b[i].toInt() shl 1) or (if (i < 15) (b[i + 1].toInt() and 0xFF) ushr 7 else 0)).toByte() }
        if (b[0] < 0) r[15] = (r[15].toInt() xor 0x87).toByte()
        return r
    }
    val k1 = dobra(aes.doFinal(ByteArray(16)))
    val inteiro = m.isNotEmpty() && m.size % 16 == 0
    val k = if (inteiro) k1 else dobra(k1)
    val blocos = maxOf(1, (m.size + 15) / 16)
    var x = ByteArray(16)
    for (b in 0 until blocos) {
        val ultimo = b == blocos - 1
        for (i in 0 until 16) {
            val j = b * 16 + i
            var v = if (j < m.size) m[j].toInt() else if (j == m.size) 0x80 else 0
            if (ultimo) v = v xor k[i].toInt()
            x[i] = (x[i].toInt() xor v).toByte()
        }
        x = aes.doFinal(x)
    }
    return x
}

internal fun iguais(a: ByteArray, b: ByteArray) = MessageDigest.isEqual(a, b)

/** Número e chave de um aparelho, como vêm no QR code: `FES1:` e o base64 (com - e _) de 8 + 16 bytes. */
class Chave(val id: ByteArray, val segredo: ByteArray) {
    init { require(id.size == 8 && segredo.size == 16) }
    /** Número do aparelho, para a pessoa conferir. */
    val numero: String get() = id.joinToString("") { "%02x".format(it) }
    fun texto(): String = PREFIXO + Base64.getUrlEncoder().withoutPadding().encodeToString(id + segredo)
    /** Nunca mostrar o segredo num registro. */
    override fun toString() = "Chave($numero)"

    companion object {
        const val PREFIXO = "FES1:"
        /** Nulo se o texto não for uma chave inteira e bem escrita. */
        fun le(texto: String): Chave? {
            val t = texto.trim()
            if (!t.startsWith(PREFIXO) || t.length != PREFIXO.length + 32) return null
            val b = try { Base64.getUrlDecoder().decode(t.substring(PREFIXO.length)) } catch (_: IllegalArgumentException) { return null }
            return if (b.size == 24) Chave(b.copyOfRange(0, 8), b.copyOfRange(8, 24)) else null
        }
    }
}
