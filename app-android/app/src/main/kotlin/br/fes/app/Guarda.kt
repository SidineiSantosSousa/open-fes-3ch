package br.fes.app

import br.fes.nucleo.CANAIS
import br.fes.nucleo.Chave
import br.fes.nucleo.Escolha
import br.fes.nucleo.Ponto
import br.fes.nucleo.Programas
import java.io.File
import java.io.FileOutputStream
import java.nio.file.Files
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardCopyOption.REPLACE_EXISTING
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.jsonObject

/** Cifra o que é segredo antes de ir para o disco. */
interface Cofre {
    fun fecha(b: ByteArray): ByteArray
    fun abre(b: ByteArray): ByteArray
}

@Serializable
data class Preferencias(
    val endereco: String? = null,
    val esquerda: Boolean = true,
    /** Chave em [escolhas] da última escolha usada. */
    val ultima: String? = null,
    /** Uma por programa e etapa. A corrente nunca entra aqui. */
    val escolhas: Map<String, Escolha> = emptyMap(),
    /** Só interessam com a placa que lê o músculo. */
    val pessoas: List<Pessoa> = emptyList(),
    /** Apelido da escolhida, uma das [pessoas]. */
    val pessoa: String? = null,
)

/** Arquivos do app. Arquivo que falta ou está estragado vale como vazio. */
class Guarda(private val pasta: File, private val cofre: Cofre) {
    @Serializable private class Anotada(val q: Long, val t: String, val g: Boolean = false)

    private val json = Json { ignoreUnknownKeys = true }

    fun chave(): Chave? = le(CHAVE) { Chave.le(cofre.abre(it).decodeToString()) }
    /** Falso: não ficou guardada. */
    fun chave(k: Chave): Boolean = escreve(CHAVE) { cofre.fecha(k.texto().encodeToByteArray()) }
    fun apagaChave(): Boolean = File(pasta, CHAVE).run { !exists() || delete() }

    /** Número deste celular. Sorteado uma vez; se mudar, o aparelho pede para parear de novo. */
    fun celular(sorteia: (Int) -> ByteArray): ByteArray =
        le(CELULAR) { b -> b.takeIf { it.size == 8 } } ?: sorteia(8).also { n -> escreve(CELULAR) { n } }

    /** O arquivo pode ser de outra versão do app, ou estar estragado: o que não abre, ou não vale, some sem levar o resto. */
    fun preferencias(): Preferencias = le(PREFERENCIAS) { b ->
        val o = json.parseToJsonElement(b.decodeToString()).jsonObject
        val gente = Pessoa.conferidas((o["pessoas"] as? JsonArray).orEmpty().mapNotNull(::pessoa))
        Preferencias(um(o["endereco"]), um(o["esquerda"]) ?: true, um(o["ultima"]), varios<Escolha>(o["escolhas"]).filter { (nome, e) -> vale(nome, e) }, gente, um<String>(o["pessoa"])?.takeIf { q -> gente.any { it.nome == q } })
    } ?: Preferencias()
    fun preferencias(p: Preferencias): Boolean = escreve(PREFERENCIAS) { json.encodeToString(p).encodeToByteArray() }

    /** Conforme o estrago, a biblioteca reclama com uma exceção diferente. */
    private inline fun <reified T : Any> um(x: JsonElement?): T? = try { if (x == null || x == JsonNull) null else json.decodeFromJsonElement<T>(x) } catch (_: Exception) { null }
    private inline fun <reified T : Any> varios(x: JsonElement?): Map<String, T> = buildMap { for ((nome, y) in (x as? JsonObject).orEmpty()) um<T>(y)?.let { put(nome, it) } }
    /** Sem o apelido não há a quem dar o resto. Um ponto que não abre não leva os outros. */
    private fun pessoa(x: JsonElement): Pessoa? { val o = x as? JsonObject ?: return null; return Pessoa(um(o["nome"]) ?: return null, varios(o["pontos"]), um(o["janela"]) ?: Ponto.JANELA_PADRAO) }

    /** Do mais antigo para o mais novo. */
    fun registro(): List<Linha> = le(REGISTRO) { json.decodeFromString<List<Anotada>>(it.decodeToString()) }?.map { Linha(it.q, it.t, it.g) } ?: emptyList()
    fun registro(l: List<Linha>): Boolean = escreve(REGISTRO) { json.encodeToString(l.map { Anotada(it.quando, it.texto, it.grave) }).encodeToByteArray() }

    private fun vale(nome: String, e: Escolha) = nome == nome(e) && e.ajustes.canais.size == CANAIS && Programas.escolhe(e.programa, e.etapa).let { it.programa == e.programa && it.etapa == e.etapa }

    private fun <T> le(nome: String, f: (ByteArray) -> T?): T? = try {
        File(pasta, nome).takeIf { it.exists() }?.readBytes()?.let(f)
    } catch (_: Exception) { null }

    /** Escreve ao lado e troca de uma vez: se a energia acabar no meio, fica o arquivo antigo. */
    private fun escreve(nome: String, f: () -> ByteArray): Boolean = try {
        val novo = File(pasta, "$nome.novo")
        FileOutputStream(novo).use { it.write(f()); it.fd.sync() }
        Files.move(novo.toPath(), File(pasta, nome).toPath(), ATOMIC_MOVE, REPLACE_EXISTING)
        true
    } catch (_: Exception) { false }

    companion object {
        private const val CHAVE = "chave"; private const val CELULAR = "celular"; private const val PREFERENCIAS = "preferencias.json"; private const val REGISTRO = "registro.json"
        fun nome(e: Escolha) = "${e.programa}/${e.etapa}"
    }
}
