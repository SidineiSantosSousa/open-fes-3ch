package br.fes.app.telas

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Tela
import br.fes.nucleo.Campo

/** Tudo o que vai para o aparelho, antes de armar. O "Armar" fica no fim, depois de todos os valores. */
@Composable
fun TelaConferencia(t: Tela, central: Central, armou: () -> Unit, programas: () -> Unit, ajustar: () -> Unit) = Corpo {
    val e = t.escolha
    Texto("Confira antes de armar", Modifier.semantics { heading() }, Letra.titulo)
    Espaco(8.dp)
    if (e == null) {
        Texto("Escolha um programa primeiro.", Modifier.testTag("problemas"))
        Espaco()
        Botao("Ver programas", Modifier.fillMaxWidth().testTag("ver-programas"), faz = programas)
        return@Corpo
    }
    val a = e.ajustes
    val problemas = a.problemas()
    Texto(nomeDoPrograma(e), estilo = Letra.secao)
    Miudo(if (e.registro.livre) "Sem estudo associado." else if (e.alterada) "Alterado por você. O que mudou está dito em cada valor." else "Registro de estudo, não recomendação.")
    Texto(BANCADA, Modifier.padding(top = 8.dp), Letra.botao)
    if (problemas.isNotEmpty()) { Espaco(); Problemas("Ainda não dá para armar", problemas); Espaco(); Botao("Ir para Ajustar", Modifier.fillMaxWidth().testTag("ir-ajustar"), faz = ajustar) }

    Secao("Canais")
    for ((i, c) in a.canais.withIndex()) {
        Row(Modifier.fillMaxWidth().padding(vertical = 8.dp).semantics(mergeDescendants = true) {}, Arrangement.spacedBy(12.dp), Alignment.Top) {
            Marca(i, 24.dp)
            Column {
                Texto(if (c.ativo) "Canal ${i + 1}" else "Canal ${i + 1}, fora da sessão", estilo = Letra.botao)
                if (c.ativo) { Texto(c.areaCm2?.let { "Eletrodo de $it cm², digitado por você." } ?: "Falta a área do eletrodo."); canalEmPalavras(a, c)?.let { Texto(it) } }
                e.mudouNoCanal(i)?.let { Miudo(it, Modifier.testTag("conferir-canal-${i + 1}-mudou")) }
            }
        }
    }
    cicloEmPalavras(a)?.let { Espaco(6.dp); Texto(it, estilo = Letra.botao) }
    if (a.porToque && a.botoes.isNotEmpty()) { Espaco(6.dp); Texto("Botões na sessão: " + a.botoes.withIndex().joinToString("; ") { (b, c) -> "${e.registro.movimento(a, b)}, ${if (c.size == 1) "canal" else "canais"} ${c.joinToString(" e ") { "${it + 1}" }}" } + ".", Modifier.testTag("conferir-botoes")) }
    e.mudouNoModo()?.let { Miudo(it, Modifier.testTag("conferir-modo-mudou")) }

    Secao("Valores para todos os canais")
    for (c in Campo.entries) Valor(a.nome(c), a[c]?.let(c::comUnidade) ?: "vazio", origemDoValor(e, c), "conferir-" + c.name.lowercase(), a[c] == null)
    Espaco()
    Texto("A corrente começa em zero. Armar ainda não liga o estímulo.")
    Espaco()
    val falta = faltaNoAparelho(t.vista, paraArmar = true)
    if (falta != null) Texto(falta, Modifier.padding(bottom = 8.dp).testTag("falta"), Letra.botao)
    Botao("Armar", Modifier.fillMaxWidth().testTag("armar"), problemas.isEmpty() && t.vista.podeArmar, principal = true) { if (central.armar()) armou() }
}

@Composable
fun Problemas(titulo: String, problemas: List<String>) = Faixa(titulo, problemas.joinToString("\n"), tag = "problemas")
