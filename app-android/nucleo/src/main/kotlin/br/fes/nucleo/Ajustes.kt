package br.fes.nucleo

import kotlinx.serialization.Serializable

/** Um número que a pessoa pode mudar. As faixas são as do aparelho: limites técnicos, não de tratamento.
    Tempos guardados em décimos de segundo; [escala] converte para o que aparece na tela. */
enum class Campo(val nome: String, val unidade: String, val min: Int, val max: Int, val passo: Int, val escala: Int = 1) {
    FREQUENCIA("Frequência", "Hz", 1, 100, 1),
    FASE("Duração de cada fase", "µs", 120, 500, 10),
    INTERVALO("Intervalo entre fases", "µs", 80, 200, 10),
    SUBIDA("Rampa de subida", "s", 0, 100, 5, 10),
    DESCIDA("Rampa de descida", "s", 0, 100, 5, 10),
    LIGADO("Tempo ligado, com as rampas", "s", 10, 600, 10, 10),
    REPOUSO("Repouso", "s", 0, 1200, 10, 10),
    SESSAO("Duração da sessão", "min", 1, 60, 1);

    /** Valor como a pessoa lê, com vírgula. */
    fun mostra(v: Int): String = if (v % escala == 0) "${v / escala}" else "${v / escala},${v % escala}"
    fun comUnidade(v: Int) = "${mostra(v)} $unidade"

    /** Lê o que a pessoa digitou. Nulo se não for número, sair da faixa ou tiver casas demais. */
    fun le(texto: String): Int? {
        val t = texto.trim().replace(',', '.')
        if (t.length > 8) return null
        val v = try { t.toBigDecimalOrNull()?.multiply(escala.toBigDecimal())?.intValueExact() } catch (_: ArithmeticException) { null }
        return v?.takeIf { it in min..max }
    }
    val faixa get() = "de ${mostra(min)} a ${comUnidade(max)}"
}

const val AREA_MAX = 200

@Serializable
data class AjusteCanal(val ativo: Boolean = false, val areaCm2: Int? = null, /** Quando começa dentro do ciclo, em décimos de segundo. */ val inicio: Int = 0)

/** Tudo o que define uma sessão, menos a corrente, que sempre começa em zero. Nulo: ainda não escolhido. */
@Serializable
data class Ajustes(
    val frequencia: Int? = null, val fase: Int? = null, val intervalo: Int? = null,
    val subida: Int? = null, val descida: Int? = null, val ligado: Int? = null, val repouso: Int? = null, val sessao: Int? = null,
    val canais: List<AjusteCanal> = List(CANAIS) { AjusteCanal() },
) {
    operator fun get(c: Campo): Int? = when (c) {
        Campo.FREQUENCIA -> frequencia; Campo.FASE -> fase; Campo.INTERVALO -> intervalo; Campo.SUBIDA -> subida
        Campo.DESCIDA -> descida; Campo.LIGADO -> ligado; Campo.REPOUSO -> repouso; Campo.SESSAO -> sessao
    }
    fun com(c: Campo, v: Int?): Ajustes = when (c) {
        Campo.FREQUENCIA -> copy(frequencia = v); Campo.FASE -> copy(fase = v); Campo.INTERVALO -> copy(intervalo = v); Campo.SUBIDA -> copy(subida = v)
        Campo.DESCIDA -> copy(descida = v); Campo.LIGADO -> copy(ligado = v); Campo.REPOUSO -> copy(repouso = v); Campo.SESSAO -> copy(sessao = v)
    }
    fun comCanal(i: Int, c: AjusteCanal) = copy(canais = canais.mapIndexed { k, x -> if (k == i) c else x })

    val ciclo: Int? get() = if (ligado != null && repouso != null) ligado + repouso else null
    /** Corrente máxima que o aparelho aceita nesta duração de fase, em centésimos de mA: 50 mA ou 30 µC por fase. */
    val tetoCorrente: Int get() = if (fase != null && fase > 0) minOf(CORRENTE_MAX, 3_000_000 / fase) else 0

    /** O que falta ou não cabe, em frases para a pessoa. Vazio: o aparelho deve aceitar. */
    fun problemas(): List<String> {
        val q = mutableListOf<String>()
        val ativos = canais.indices.filter { canais[it].ativo }
        if (canais.size != CANAIS || ativos.isEmpty()) q += "Inclua ao menos um canal."
        val semArea = ativos.filter { (canais[it].areaCm2 ?: 0) !in 1..AREA_MAX }
        if (semArea.isNotEmpty()) q += "Digite a área do eletrodo: " + semArea.joinToString(", ") { "canal ${it + 1}" } + "."
        val faltam = Campo.entries.filter { this[it] == null }
        if (faltam.isNotEmpty()) q += "Falta preencher: " + faltam.joinToString(", ") { it.nome.lowercase() } + "."
        for (c in Campo.entries) { val v = this[c]; if (v != null && v !in c.min..c.max) q += "${c.nome}: o aparelho aceita ${c.faixa}." }
        if (frequencia != null && fase != null && 2L * fase * frequencia > 100_000) q += "Frequência e duração juntas passam do limite do aparelho. Baixe uma das duas."
        if (subida != null && descida != null && ligado != null && subida + descida > ligado) q += "As rampas somam mais que o tempo ligado."
        val c = ciclo
        if (c != null && ligado != null) {
            val fora = ativos.filter { canais[it].inicio < 0 || canais[it].inicio + ligado > c }
            if (fora.isNotEmpty()) q += "Não cabe no ciclo de ${Campo.LIGADO.comUnidade(c)}: " + fora.joinToString(", ") { "canal ${it + 1}" } + ". Adiante o início ou aumente o repouso."
        }
        return q
    }

    /** Dados da mensagem PROGRAMA. Só chamar sem [problemas]. */
    internal fun bytes(): ByteArray {
        check(problemas().isEmpty())
        val firme = ligado!! - subida!! - descida!!
        var b = byteArrayOf(frequencia!!.toByte(), intervalo!!.toByte()) + le16(ciclo!!) + le16(sessao!! * 60)
        for (c in canais) b += if (!c.ativo) ByteArray(10) else
            byteArrayOf(1, c.areaCm2!!.toByte()) + le16(fase!!) + le16(c.inicio) + subida.toByte() + le16(firme) + descida.toByte()
        return b
    }

    /** Uma linha para o registro e para a tela de conferência. */
    fun resumo(): String = Campo.entries.joinToString("; ") { c -> "${c.nome.lowercase()} ${this[c]?.let(c::comUnidade) ?: "vazio"}" } + "; " +
        canais.withIndex().filter { it.value.ativo }.joinToString(", ") { (i, c) ->
            "canal ${i + 1} com ${c.areaCm2 ?: "?"} cm²" + if (c.inicio > 0) ", começa em ${Campo.LIGADO.comUnidade(c.inicio)}" else "" }

    companion object { const val CORRENTE_MAX = 5000 }
}

/** Centésimos de mA como a pessoa lê: "12,5 mA". */
fun mostraCorrente(ca: Int): String = if (ca % 10 == 0) "${ca / 100},${ca / 10 % 10} mA" else "${ca / 100},${"%02d".format(ca % 100)} mA"
