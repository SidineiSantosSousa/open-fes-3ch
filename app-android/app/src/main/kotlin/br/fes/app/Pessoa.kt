package br.fes.app

import br.fes.nucleo.Ponto
import kotlinx.serialization.Serializable

/** Quem usa a placa que lê o músculo: um apelido e o que foi aprendido do sinal. Fica só neste celular, e nada daqui vai para o registro nem para um aviso. */
@Serializable
data class Pessoa(
    val nome: String,
    /** Um por movimento: ver [Ponto.chave]. */
    val pontos: Map<String, Ponto> = emptyMap(),
    /** Tempo para o esforço, em segundos: um de [Ponto.JANELAS]. */
    val janela: Int = Ponto.JANELA_PADRAO,
) {
    companion object {
        const val MAXIMO = 8
        const val LETRAS = 24
        private val ESPACOS = Regex("\\s+")

        /** Como o apelido fica guardado: sem espaço sobrando. */
        fun limpa(nome: String) = nome.trim().replace(ESPACOS, " ")
        /** Um símbolo que ocupa dois lugares na memória conta como uma letra. */
        fun letras(nome: String) = nome.codePointCount(0, nome.length)

        /** Por que este apelido não serve para mais uma pessoa além das [outras]. Nulo: serve. */
        fun problema(nome: String, outras: List<Pessoa>): String? {
            val n = limpa(nome)
            return when {
                outras.size >= MAXIMO -> "Já há $MAXIMO pessoas. Apague uma para criar outra."
                n.isEmpty() -> "Escreva um apelido."
                letras(n) > LETRAS || n.any(Char::isISOControl) -> "O apelido vai até $LETRAS letras."
                outras.any { it.nome.equals(n, ignoreCase = true) } -> "Já há uma pessoa com esse apelido."
                else -> null
            }
        }

        /** As que servem, com os pontos que servem. O arquivo pode ser de outra versão do app, ou estar estragado: o que não vale some, sem levar o resto. */
        internal fun conferidas(lista: List<Pessoa>): List<Pessoa> = lista.fold(emptyList()) { boas, p ->
            if (problema(p.nome, boas) != null) boas
            else boas + Pessoa(limpa(p.nome), p.pontos.filter { (qual, x) -> x.vale && "${x.canal + 1}" in qual.substringAfterLast('/').split('+') }, p.janela.takeIf { it in Ponto.JANELAS } ?: Ponto.JANELA_PADRAO)
        }
    }
}
