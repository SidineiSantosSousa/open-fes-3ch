package br.fes.nucleo

import java.util.Base64

/** Tipos de mensagem; descrição em protocolo/README.md. */
object Tipo {
    const val OLA = 1; const val CONFIRMA = 2; const val VIVO = 3; const val TESTAR = 4; const val PROGRAMA = 5; const val ARMAR = 6
    const val INICIAR = 7; const val CORRENTE = 8; const val PARAR = 9; const val RECONHECER = 10; const val CALIBRAR = 11; const val DISPARAR = 13
    /** Só a placa que lê o músculo conhece estas duas e manda LEITURA. */ const val ESCUTAR = 14; const val ENSINAR = 15
    const val DESAFIO = 0x81; const val RECUSA = 0x82; const val RESPOSTA = 0x90; const val ESTADO = 0x91; const val LEITURA = 0x93
}

const val SENTIDO_APP = 'A'
const val SENTIDO_APARELHO = 'D'
private const val VERSAO = 1
private const val CABECA = 7
private const val MAC = 8
const val DADOS_MAX = 56

internal fun ByteArray.u8(i: Int) = this[i].toInt() and 0xFF
internal fun ByteArray.u16(i: Int) = u8(i) or (u8(i + 1) shl 8)
internal fun ByteArray.s16(i: Int) = u16(i).toShort().toInt()
internal fun ByteArray.u32(i: Int) = u16(i).toLong() or (u16(i + 2).toLong() shl 16)
internal fun le16(v: Int) = byteArrayOf(v.toByte(), (v shr 8).toByte())
internal fun le32(v: Long) = le16((v and 0xFFFF).toInt()) + le16((v shr 16 and 0xFFFF).toInt())

/** Um quadro já separado em campos. A assinatura só é conferida por [confere]. */
class Quadro(val tipo: Int, val conta: Long, val dados: ByteArray, private val bruto: ByteArray) {
    fun confere(chave: ByteArray, sentido: Char): Boolean {
        val n = CABECA + dados.size
        return iguais(assina(chave, sentido, bruto, n), bruto.copyOfRange(n, n + MAC))
    }

    companion object {
        private fun assina(chave: ByteArray, sentido: Char, q: ByteArray, n: Int) =
            cmac(chave, byteArrayOf(sentido.code.toByte()) + q.copyOf(n)).copyOf(MAC)

        fun monta(chave: ByteArray?, sentido: Char, tipo: Int, conta: Long, dados: ByteArray = ByteArray(0)): ByteArray {
            require(dados.size <= DADOS_MAX)
            val c = byteArrayOf(VERSAO.toByte(), tipo.toByte()) + le32(conta) + dados.size.toByte() + dados
            val s = c + (if (chave == null) ByteArray(MAC) else assina(chave, sentido, c, c.size))
            return s + le16(crc16(s))
        }

        fun le(b: ByteArray): Quadro? {
            if (b.size < CABECA + MAC + 2 || b.u8(0) != VERSAO) return null
            val n = b.u8(6)
            if (n > DADOS_MAX || b.size != CABECA + n + MAC + 2 || crc16(b, b.size - 2) != b.u16(b.size - 2)) return null
            return Quadro(b.u8(1), b.u32(2), b.copyOfRange(CABECA, CABECA + n), b)
        }
    }
}

/** Cada quadro viaja numa linha: `~`, base64 sem `=`, quebra de linha. O resto são avisos do módulo de rádio. */
object Linha {
    fun escreve(quadro: ByteArray): ByteArray = ("~" + Base64.getUrlEncoder().withoutPadding().encodeToString(quadro) + "\n").toByteArray(Charsets.US_ASCII)

    /** Junta os pedaços que chegam e entrega os quadros inteiros. */
    class Leitor(private val entrega: (Quadro) -> Unit) {
        private val linha = StringBuilder()
        private var longa = false
        var ruins = 0; private set

        fun limpa() { linha.setLength(0); longa = false }

        fun recebe(b: ByteArray) {
            for (x in b) {
                val c = (x.toInt() and 0xFF).toChar()
                if (c != '\n' && c != '\r') { if (linha.length < 256) linha.append(c) else longa = true; continue }
                val t = linha.toString()
                val boa = !longa
                limpa()
                val i = t.lastIndexOf('~')
                if (i < 0) continue
                val q = if (boa) decodifica(t.substring(i + 1)) else null
                if (q != null) entrega(q) else ruins++
            }
        }

        /** Só aceita a forma exata: a última letra tem bits sem uso, e o decodificador do Java os ignora. */
        private fun decodifica(t: String): Quadro? =
            try { Base64.getUrlDecoder().decode(t).takeIf { Base64.getUrlEncoder().withoutPadding().encodeToString(it) == t }?.let(Quadro::le) } catch (_: IllegalArgumentException) { null }
    }
}
