package br.fes.nucleo

import java.util.concurrent.TimeUnit

/** O que a placa simulada conta de si. É a verdade da placa, não o que ela informa ao celular.
    [entregue]: maior corrente do último trecho, em décimos de mA. [alvo] e [agora]: corrente escolhida e pedida, em µA. */
class Retrato(
    val ms: Long, val fase: Fase, val motivo: Int, val passo: Int, val ilhas: Boolean, val conectado: Boolean, val armadas: Int, val infracoes: Int, val primeira: String,
    val pulsos: List<Long>, val entregue: List<Int>, val alvo: List<Int>, val agora: List<Int>, private val avisos: List<Int>,
    /** Bytes mandados ao celular, com a hora de cada grupo. */ val radio: List<Pair<Long, ByteArray>>,
    /** Só na placa que lê o músculo. */ val musculo: Musculo?,
) {
    fun saturado(c: Int) = avisos[c] and 1 != 0
    fun solto(c: Int) = avisos[c] and 2 != 0
    /** No tempo ligado, antes da rampa de descida. */ fun puxa(c: Int) = avisos[c] and 4 != 0
}

/** O que a placa sabe do músculo, antes de virar mensagem. */
class Musculo(private val linha: String) {
    private val c by lazy { linha.split(' ').drop(1).associate { it.substringBefore('=') to it.substringAfter('=') } }
    fun n(k: String) = c.getValue(k).toInt()
    /* os três que a bancada olha a cada passo, sem abrir a linha toda */
    private fun logo(k: String) = linha.substringAfter(" $k=").substringBefore(' ').toInt()
    val fase = FaseLeitura.entries[logo("fase")]; val fim = Fim.entries[logo("fim")]; val numero = logo("numero")
    val ocupado get() = fase != FaseLeitura.PARADO
    /** O leitor está ligado aos eletrodos. */ val aberto get() = n("aberto") == 1
    /** Nível, rede, tensão parada, qualidade, repouso, esforço e ponto. */ fun canal(i: Int) = c.getValue("canal${i + 1}").split(',').map { it.toInt() }
    override fun toString() = linha
}

/** O programa real da placa, compilado para o computador, com a placa simulada em volta: firmware/t2/testes/placa_viva.c ou, com [t3], a que lê o músculo, firmware/t3/testes/placa_viva_t3.c. */
class PlacaViva(private val t3: Boolean = false) : AutoCloseable {
    private val processo = ProcessBuilder(System.getProperty(if (t3) "placa.viva.t3" else "placa.viva") ?: error("Rode pelo Gradle: ele compila a placa simulada.")).redirectErrorStream(true).start()
    private val entra = processo.outputWriter()
    private val sai = processo.inputReader()
    /** O que a placa mandou ao PC pelo cabo. */ var cabo = ByteArray(0)

    fun manda(ordem: String) { entra.write(ordem); entra.write("\n") }
    fun escreve(b: ByteArray) = manda("bytes " + b.hex())
    fun peloCabo(b: ByteArray) = manda("pc " + b.hex())

    fun anda(ms: Int): Retrato {
        manda("anda $ms"); if (t3) manda("leitura")
        val radio = mutableListOf<Pair<Long, ByteArray>>()
        while (true) {
            val l = linha()
            if (l.startsWith("radio ")) { val (_, t, h) = l.split(' '); radio += t.toLong() to h.deHex() }
            else if (l.startsWith("pc ")) cabo += l.substringAfterLast(' ').deHex()
            else return retrato(l, radio, if (t3) Musculo(linha()) else null)
        }
    }

    fun pergunta(o: String): String { manda(o); return linha().removePrefix("$o ") }
    fun chave(): Chave = Chave.le(pergunta("chave"))!!

    private fun linha(): String {
        entra.flush()
        val l = sai.readLine() ?: error("a placa simulada parou")
        check(!l.startsWith("erro ")) { "a placa simulada não entendeu: $l" }
        return l
    }

    private fun retrato(l: String, radio: List<Pair<Long, ByteArray>>, musculo: Musculo?): Retrato {
        val c = l.substringBefore(" primeira=").split(' ').drop(1).associate { it.substringBefore('=') to it.substringAfter('=') }
        fun n(k: String) = c.getValue(k).toInt()
        fun tres(k: String) = c.getValue(k).split(',').map { it.toInt() }
        return Retrato(c.getValue("ms").toLong(), Fase.entries[n("fase")], n("motivo"), n("passo"), n("ilhas") == 1, n("conectado") == 1, n("armadas"), n("infracoes"),
            l.substringAfter(" primeira="), c.getValue("pulsos").split(',').map { it.toLong() }, tres("entregue"), tres("alvo"), tres("agora"), tres("avisos"), radio, musculo)
    }

    override fun close() {
        entra.close()                                          /* fim da entrada: o programa termina sozinho */
        if (!processo.waitFor(2, TimeUnit.SECONDS)) processo.destroyForcibly()
    }
}

internal fun ByteArray.hex() = joinToString("") { "%02x".format(it) }
internal fun String.deHex() = chunked(2).map { it.toInt(16).toByte() }.toByteArray()
