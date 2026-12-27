package br.fes.nucleo

import kotlin.math.roundToInt
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/* Lê programas/programas.json e programas/braco.json, os mesmos arquivos do programa do PC e da documentação. */

/** Estudos juntos pelo tempo de AVC de quem participou. */
@Serializable
class Grupo(val codigo: String, val nome: String, /** O que a pesquisa mostra para estas pessoas. */ val resumo: String? = null)

@Serializable
enum class Face(val nome: String) { @SerialName("dorso") DORSO("Costas do antebraço"), @SerialName("palma") PALMA("Lado da palma") }

/** Quanto a fonte diz sobre o lugar dos eletrodos. */
@Serializable
enum class Precisao {
    @SerialName("medida") MEDIDA, @SerialName("marcos") MARCOS, @SerialName("figura") FIGURA, @SerialName("musculo") MUSCULO, @SerialName("outra") OUTRA;
    val texto: String get() = Biblioteca.precisao.getValue(this)
}

/** Um eletrodo no desenho, em mm, nas coordenadas de braco.json: mão direita, dedos para cima, vista pelo dorso. */
@Serializable
data class Eletrodo(val canal: Int, val face: Face, val x: Float, val y: Float, /** Altura ou diâmetro. */ val mm: Float = 50f, /** Largura. Nulo: quadrado. */ val largo: Float? = null, val redondo: Boolean = false, /** Em palavras, para quem não vê o desenho. */ val lugar: String)

@Serializable
class Eletrodos(
    val precisao: Precisao, /** Como a fonte manda achar o lugar. */ val texto: String, /** De onde veio o lugar, quando não é do próprio estudo. */ val fonte: String? = null,
    /** Nulo: o estudo não diz. */ val tamanho: String? = null,
    /** Dois marcos do corpo ligados por uma linha, dividida em três partes iguais. */ val linha: List<String> = emptyList(), val pontos: List<Eletrodo> = emptyList(),
)

/** O antebraço e a mão, em caminhos de SVG. */
@Serializable
class Braco(val caixa: List<Float>, val contorno: String, val dorso: List<String>, val palma: List<String>, val marcos: Map<String, List<Float>>)

@Serializable
private class CanalLido(val canal: Int, val inicio: Double = 0.0, val botao: Int = 0)
@Serializable
private class Valores(
    val toque: Boolean? = null, val hz: Int? = null, val subida: Double? = null, val descida: Double? = null, /** Com as rampas. */ val ligado: Double? = null, val repouso: Double? = null,
    val minutos: Int? = null, val canais: List<CanalLido>? = null,
) {
    fun em(a: Ajustes) = a.copy(
        porToque = toque ?: a.porToque, frequencia = hz ?: a.frequencia, subida = subida?.ds() ?: a.subida, descida = descida?.ds() ?: a.descida, ligado = ligado?.ds() ?: a.ligado,
        repouso = repouso?.ds() ?: a.repouso, sessao = minutos ?: a.sessao,
        canais = canais?.let { l -> List(CANAIS) { i -> l.firstOrNull { it.canal == i + 1 }?.let { AjusteCanal(true, null, it.inicio.ds(), it.botao) } ?: AjusteCanal() } } ?: a.canais,
    )
    private fun Double.ds() = (this * 10).roundToInt()
}
@Serializable
private class EtapaLida(val nome: String, val muda: Valores)
@Serializable
private class Registro(
    val codigo: String, val grupo: String, val nome: String, val fonte: String, val link: String, val para: String, val dose: String, val resultado: String, val observacao: String? = null, val onde: String,
    @SerialName("fase_us") val fase: Int? = null, /** O que a duração do artigo conta: verdadeiro, cada fase; falso, o pulso inteiro. Nulo: ele não diz. */ @SerialName("por_fase") val porFase: Boolean? = null,
    /** O que o artigo dá em dois extremos, com os nomes de [Valores] e fase_us. */ val faixas: Map<String, List<Double>> = emptyMap(),
    /** O que dizer ao lado de um valor que não é bem o do artigo. Os mesmos nomes. */ val notas: Map<String, String> = emptyMap(),
    val movimentos: List<String> = emptyList(), val valores: Valores, val etapas: List<EtapaLida> = emptyList(), val eletrodos: Eletrodos? = null,
)
@Serializable
private class Arquivo(val formato: Int, val grupos: List<Grupo>, val precisao: Map<Precisao, String>, val palavras: String, val programas: List<Registro>)

/** O que o estudo diz do pulso e dos tempos, em palavras, e o que ele não diz. Igual a "pulsos", em app-pc/nucleo/src/programas.rs. */
private fun Registro.pulsos(etapa: Int): String {
    val m = etapas.getOrNull(etapa)?.muda; val v = valores
    val valor = mapOf("hz" to (m?.hz ?: v.hz)?.toDouble(), "fase_us" to fase?.toDouble(), "subida" to (m?.subida ?: v.subida), "descida" to (m?.descida ?: v.descida), "ligado" to (m?.ligado ?: v.ligado),
        "repouso" to (m?.repouso ?: v.repouso), "minutos" to (m?.minutos ?: v.minutos)?.toDouble())
    fun virg(x: Double) = (if (x % 1.0 == 0.0) "${x.toInt()}" else "$x").replace('.', ',')
    fun n(k: String) = valor[k]?.let(::virg) ?: faixas[k]?.let { "de ${virg(it[0])} a ${virg(it[1])}" }
    val dito = mutableListOf<String>(); val falta = mutableListOf<String>()
    fun diz(k: String, nome: String, depois: String) { val x = n(k); if (x == null) falta += nome else dito += x + depois + (notas[k]?.let { " (${it.replaceFirstChar(Char::lowercase).removeSuffix(".")})" } ?: "") }
    val s = valor["subida"]; val d = valor["descida"]; val rampas = s != null && d != null
    diz("hz", "a frequência", " Hz")
    diz("fase_us", "a duração do pulso", " µs" + when (porFase) { null -> ", sem dizer se é por fase"; true -> " por fase"; false -> "" })
    diz("ligado", "o tempo de cada contração", " s em cada contração" + if (rampas) ", contando ${virg(s)} s de subida e ${virg(d)} s de descida" else "")
    for ((k, nome) in listOf("subida" to "a subida", "descida" to "a descida")) if (n(k) == null) falta += nome else if (!rampas || n("ligado") == null) dito += "${n(k)} s de $k"
    diz("repouso", "o descanso", " s de descanso")
    diz("minutos", "o tempo de sessão", " min por sessão")
    val frases = mutableListOf(dito.joinToString("; ") + ".")
    (m?.canais ?: v.canais).orEmpty().filter { it.inicio > 0 }.forEach { frases += "O canal ${it.canal} começa ${virg(it.inicio)} s depois." }
    if ((m?.toque ?: v.toque) == true) frases += "Cada contração espera um toque."
    if (falta.isNotEmpty()) frases += "O estudo não diz " + falta.dropLast(1).joinToString(", ") + (if (falta.size > 1) " e " else "") + falta.last() + "."
    return frases.joinToString(" ")
}

internal object Biblioteca {
    private val json = Json { ignoreUnknownKeys = true }
    private fun texto(nome: String) = checkNotNull(Biblioteca::class.java.getResourceAsStream("/$nome")) { "falta $nome" }.use { it.readBytes().decodeToString() }

    private val campos = mapOf("hz" to Campo.FREQUENCIA, "fase_us" to Campo.FASE, "subida" to Campo.SUBIDA, "descida" to Campo.DESCIDA, "ligado" to Campo.LIGADO, "repouso" to Campo.REPOUSO, "minutos" to Campo.SESSAO)
    private fun faixas(m: Map<String, List<Double>>) = m.entries.associate { (k, v) -> val c = campos.getValue(k); c to (v[0] * c.escala).roundToInt()..(v[1] * c.escala).roundToInt() }

    val braco: Braco by lazy { json.decodeFromString(Braco.serializer(), texto("braco.json")) }
    private val arquivo by lazy { json.decodeFromString(Arquivo.serializer(), texto("programas.json")).also { check(it.formato == 1) } }
    val grupos: List<Grupo> get() = arquivo.grupos
    val precisao: Map<Precisao, String> get() = arquivo.precisao
    val palavras: String get() = arquivo.palavras
    fun programas(): List<Programa> = arquivo.programas.map { r ->
        val certa = r.porFase?.let { if (it) r.fase!! else r.fase!! / 2 }
        Programa(
            r.codigo, r.nome, r.fonte, r.para, r.dose, r.resultado, r.observacao, r.onde, r.fase.takeIf { certa == null }, r.valores.em(Ajustes(fase = certa, intervalo = Campo.INTERVALO.min)),
            r.etapas.map { e -> Etapa(e.nome) { a -> e.muda.em(a) } }, faixas(r.faixas), r.movimentos, r.grupo, r.link, r.eletrodos, r.notas.mapKeys { campos.getValue(it.key) }, List(maxOf(1, r.etapas.size)) { r.pulsos(it) },
        )
    }
}
