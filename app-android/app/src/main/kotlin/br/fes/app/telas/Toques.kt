package br.fes.app.telas

import br.fes.app.Central
import br.fes.app.Tela
import br.fes.nucleo.Desfecho

/* O que um toque vale, e quando. Só contas, sem desenho: os testes rodam no computador. As horas são em ms, de um relógio que não volta atrás. */

/** Um toque seguido de outro, no mesmo lugar, não faz duas coisas. */
internal const val GUARDA_MS = 700L

/** Deixa passar um toque e segura os que vêm colados nele. */
internal class UmPorVez {
    private var ultimo: Long? = null
    fun vale(agora: Long): Boolean { val u = ultimo; if (u != null && agora - u < GUARDA_MS) return false; ultimo = agora; return true }
}

/** Desde quando o leitor do músculo está livre de novo. Um pedido acaba sozinho, ou se perde sem deixar recado, e acende botões onde a pessoa podia estar tocando. Zero: ele não esteve ocupado desde que a tela abriu. */
internal class LivreDesde {
    private var estava = true; private var quando = 0L
    fun olha(livre: Boolean, agora: Long): Long { if (livre && !estava) quando = agora; estava = livre; return quando }
}

/** O que o botão de um movimento faz agora. */
internal enum class Papel { CONTRAI, ESCUTA, CANCELA, SOLTA, /** O esforço começou a contração, e não um toque. */ SOLTA_JA }

internal fun papel(t: Tela, b: Int): Papel {
    val v = t.vista
    return when {
        v.peloEsforco(b) -> Papel.SOLTA_JA
        v.emVigor!!.botoes[b].any(v::contraindo) -> Papel.SOLTA
        v.escutando && v.janela!!.botao == b -> Papel.CANCELA
        v.porEsforco && t.ponto(b) != null -> Papel.ESCUTA
        else -> Papel.CONTRAI
    }
}

/** Um toque no botão de um movimento. [faz]: há quanto tempo ele virou o que é. O segundo de dois toques seguidos não solta o que o primeiro começou, nem contrai logo depois de "Iniciar".
    A contração que o esforço começou solta na hora: ninguém tocou para ela vir, e quem toca ali nesse instante queria "Cancelar". */
internal fun Central.tocaNoMovimento(b: Int, papel: Papel, faz: Long) {
    when {
        papel == Papel.SOLTA_JA -> solta()
        faz < GUARDA_MS -> {}
        papel == Papel.SOLTA -> solta()
        papel == Papel.CANCELA -> if (!cancela()) solta()      /* o esforço pode ter bastado agora, antes de a tela se refazer */
        papel == Papel.ESCUTA -> escuta(b)
        else -> contrai(b)
    }
}

/** Com um aviso aberto o visor cede o lugar a ele, menos quando tem o que dizer: a ordem do momento, ou um resultado que chegou depois do aviso. [antes]: o que já havia quando o aviso chegou. */
internal fun visorFica(t: Tela, antes: Desfecho?) = t.aviso == null || t.vista.janela != null || t.recado != null && t.vista.desfecho !== antes
