package br.fes.nucleo

import kotlinx.serialization.Serializable

/** Uma etapa do estudo: troca parte dos valores do programa. */
class Etapa(val nome: String, val muda: (Ajustes) -> Ajustes)

/** Registro de um programa usado num estudo. Não é recomendação. Vem de programas/programas.json.
    Campo que o artigo não informou fica nulo. [faseImpressa]: duração escrita num artigo que não diz se ela é de cada fase ou do pulso inteiro.
    [faixas]: o artigo dá os extremos, não um valor; quem escolhe é a pessoa. */
class Programa(
    val codigo: String, val nome: String, val fonte: String, val para: String, val dose: String, val resultado: String, val observacao: String?, val onde: String,
    val faseImpressa: Int?, val base: Ajustes, val etapas: List<Etapa> = emptyList(), val faixas: Map<Campo, IntRange> = emptyMap(),
    /** Por toque: o movimento de cada botão, de [AjusteCanal.botao] 0 em diante. */ val movimentos: List<String> = emptyList(),
    /** Código do [Grupo]. Nulo: sem estudo. */ val grupo: String? = null, val link: String = "",
    val eletrodos: Eletrodos? = null,
    /** O que dizer ao lado de um valor que não é bem o do artigo, porque o aparelho não chega nele ou porque o artigo o conta de outro jeito.
        Uma frase sobre o estudo, que continua certa quando a pessoa muda o valor. */ val notas: Map<Campo, String> = emptyMap(),
    private val pulsos: List<String> = emptyList(),
) {
    /** O que o estudo diz do pulso e dos tempos nesta etapa, e o que ele não diz. Nulo: sem estudo. */
    fun pulsos(etapa: Int): String? = pulsos.getOrNull(etapa)
    /** Nome do botão [b] da tela, na ordem de [Ajustes.botoes]: o movimento do programa ou, sem ele, os canais. */
    fun movimento(a: Ajustes, b: Int): String {
        val c = a.botoes[b]
        return movimentos.getOrNull(a.canais[c[0]].botao) ?: ((if (c.size == 1) "Canal " else "Canais ") + c.dropLast(1).joinToString(", ") { "${it + 1}" } + (if (c.size > 1) " e " else "") + (c.last() + 1))
    }
    val livre get() = grupo == null
    /** Os valores do estudo nesta etapa. Com [faseImpressa], a duração da fase fica para a pessoa escolher. */
    fun valores(etapa: Int): Ajustes = etapas.getOrNull(etapa)?.muda?.invoke(base) ?: base
    /** Leituras possíveis da duração impressa, da menor carga para a maior. O segundo valor diz se o aparelho aceita. */
    val opcoesFase: List<Pair<Int, Boolean>> get() = faseImpressa?.let { f -> listOf(f / 2, f).map { it to (it in Campo.FASE.min..Campo.FASE.max) } } ?: emptyList()
}

/** O que a pessoa escolheu e mudou. É isto que o celular guarda; a corrente nunca é guardada. */
@Serializable
data class Escolha(val programa: String, val etapa: Int = 0, val ajustes: Ajustes, /** Leitura escolhida da duração impressa. */ val faseEscolhida: Int? = null) {
    val registro: Programa get() = Programas.de(programa)
    val origem: Ajustes get() = registro.valores(etapa)
    /** Algum valor difere do estudo. Preencher um campo que o artigo deixou vazio também conta. */
    val alterada: Boolean get() = !registro.livre && (alterados().isNotEmpty() || canaisAlterados() || ajustes.porToque != origem.porToque)

    fun alterados(): List<Campo> = if (registro.livre) emptyList() else Campo.entries.filter { c ->
        if (c == Campo.FASE) ajustes.fase != null && ajustes.fase != (faseEscolhida ?: origem.fase) else ajustes[c] != origem[c]
    }
    private fun canaisAlterados() = ajustes.canais.zip(origem.canais).any { (a, o) -> a.ativo != o.ativo || a.inicio != o.inicio || ajustes.porToque && a.botao != o.botao }

    /** De onde veio o valor, para ficar sempre escrito ao lado dele. Nulo: é o valor do estudo, ou o campo está vazio. */
    fun procedencia(c: Campo): String? {
        val p = registro
        val v = ajustes[c]
        val o = origem[c]
        val f = p.faixas[c]
        val nota = p.notas[c]
        return when {
            p.livre -> null
            f != null -> {
                val duvida = c == Campo.FASE
                (if (v == null) "Falta digitar." else "Escolhido por você.") + " O estudo usou de ${c.mostra(f.first)} a ${c.comUnidade(f.last)}${if (duvida) ", sem dizer se é por fase" else ""}." + (nota?.let { " $it" } ?: "") +
                    if (v != null && v !in (if (duvida) f.first / 2 else f.first)..f.last) " Este valor está fora." else ""
            }
            c == Campo.FASE && p.faseImpressa != null -> when (v) {
                null -> "O estudo informa ${p.faseImpressa} µs. Falta escolher, em Ajustar, como usar esse valor."
                faseEscolhida -> "Escolhido por você. O estudo informa ${p.faseImpressa} µs, sem dizer se é por fase."
                else -> "Alterado por você. O estudo informa ${p.faseImpressa} µs."
            }
            v == null -> null
            c == Campo.INTERVALO && v == o -> "Mínimo do aparelho. Não consta no estudo."
            c == Campo.INTERVALO || o == null -> "Escolhido por você. Não consta no estudo."
            v != o -> "Alterado por você. " + (nota ?: "No estudo: ${c.comUnidade(o)}.")
            else -> nota
        }
    }

    /** O que a pessoa mudou no modo. Nulo: nada. */
    fun mudouNoModo(): String? = if (registro.livre || ajustes.porToque == origem.porToque) null else "Alterado por você. No estudo: " + if (origem.porToque) "cada contração começava por um pedido da pessoa." else "o ciclo se repetia sozinho."

    /** O que a pessoa mudou neste canal em relação ao estudo. Nulo: nada. */
    fun mudouNoCanal(c: Int): String? {
        if (registro.livre) return null
        val a = ajustes.canais[c]; val o = origem.canais[c]
        if (a.ativo != o.ativo) return if (a.ativo) "Incluído por você. No estudo, este canal fica fora." else "Tirado por você. No estudo, este canal faz parte."
        if (!a.ativo) return null
        return listOfNotNull(
            "Botão trocado por você. No estudo: ${registro.movimentos.getOrNull(o.botao) ?: "botão ${o.botao + 1}"}.".takeIf { ajustes.porToque && origem.porToque && a.botao != o.botao },
            "Começo alterado por você. No estudo: ${Campo.LIGADO.comUnidade(o.inicio)}.".takeIf { a.inicio != o.inicio },
        ).joinToString(" ").ifEmpty { null }
    }

    /** Volta aos valores do estudo, mantendo as áreas, que são dos eletrodos da pessoa. */
    fun volta(): Escolha = Programas.escolhe(programa, etapa, this)
}

object Programas {
    val LIVRE = Programa("livre", "Personalizado", "Sem estudo associado.", "Começa vazio. Todos os valores são digitados por você.", "", "", null, "Você escolhe os canais", null, Ajustes())

    /** Os do arquivo, na ordem dele, e por fim o personalizado. */
    val todos: List<Programa> by lazy { Biblioteca.programas() + LIVRE }
    val grupos: List<Grupo> get() = Biblioteca.grupos
    val braco: Braco get() = Biblioteca.braco
    /** O que querem dizer as palavras que se repetem nos textos dos programas. */
    val palavras: String get() = Biblioteca.palavras

    fun de(codigo: String): Programa = todos.firstOrNull { it.codigo == codigo } ?: LIVRE

    /** Começa um programa com os valores do estudo. As áreas já digitadas continuam. */
    fun escolhe(codigo: String, etapa: Int = 0, antes: Escolha? = null): Escolha {
        val p = de(codigo)
        val e = etapa.coerceIn(0, maxOf(0, p.etapas.size - 1))
        val v = p.valores(e)
        return Escolha(p.codigo, e, v.copy(canais = v.canais.mapIndexed { i, c -> c.copy(areaCm2 = antes?.ajustes?.canais?.getOrNull(i)?.areaCm2) }))
    }
}
