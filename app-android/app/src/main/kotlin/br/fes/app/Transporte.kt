package br.fes.app

import br.fes.nucleo.AparelhoFicticio
import br.fes.nucleo.Chave

/** Um caminho até um aparelho, usado uma vez só: depois de cair ou de [fecha], cria-se outro. Tudo na linha principal. */
interface Transporte {
    fun abre()
    /** [urgente]: jogar fora as linhas que ainda não começaram a sair. */
    fun escreve(linha: ByteArray, urgente: Boolean)
    fun fecha()
}

/** Nenhum destes é chamado de dentro de abre, escreve ou fecha: sempre depois. */
interface Ouvinte {
    fun abriu()
    fun recebeu(b: ByteArray)
    /** No máximo uma vez. O caminho já está fechado. */
    fun caiu(porque: String)
}

/** Caixa fictícia dentro do próprio app, com uma pequena demora para imitar o rádio. */
internal class TransporteDemo(chave: Chave, private val sistema: Sistema, comLeitor: Boolean, private val ouvinte: Ouvinte) : Transporte {
    private var fechado = false
    val aparelho = AparelhoFicticio(chave, sistema::sorteia, sistema::agora, comLeitor) { b -> sistema.depois(DEMORA_MS) { if (!fechado) ouvinte.recebeu(b) } }

    override fun abre() = sistema.depois(ABRE_MS) {
        if (!fechado) { aparelho.conectou(); ouvinte.abriu(); bate() }
    }
    override fun escreve(linha: ByteArray, urgente: Boolean) = sistema.depois(DEMORA_MS) { if (!fechado) aparelho.recebe(linha) }
    override fun fecha() { if (!fechado) { fechado = true; aparelho.caiu() } }

    private fun bate() { if (!fechado) { aparelho.tique(); sistema.depois(TIQUE_MS, ::bate) } }

    private companion object { const val ABRE_MS = 500L; const val DEMORA_MS = 30L; const val TIQUE_MS = 20L }
}
