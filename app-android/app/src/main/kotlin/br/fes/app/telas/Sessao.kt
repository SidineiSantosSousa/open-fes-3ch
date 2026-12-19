package br.fes.app.telas

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Tela
import br.fes.nucleo.CANAIS
import br.fes.nucleo.Controle
import br.fes.nucleo.Fase
import br.fes.nucleo.Motivo
import br.fes.nucleo.Vista
import br.fes.nucleo.mostraCorrente

@Composable
fun TelaSessao(t: Tela, central: Central, programas: () -> Unit) {
    val v = t.vista
    val e = t.escolha
    val a = v.emUso ?: e?.ajustes
    Corpo {
        if (e == null) {
            Texto("Nenhum programa escolhido.", estilo = Letra.secao)
            Espaco(8.dp)
            Botao("Ver programas", Modifier.fillMaxWidth().testTag("ver-programas"), faz = programas)
        } else {
            Texto(nomeDoPrograma(e), Modifier.testTag("programa").semantics { heading() }, Letra.secao)
            if (e.alterada) Miudo("Alterado por você", Modifier.testTag("alterado"))
        }
        Espaco()
        if (!v.atual) Texto(if (v.estado == null) "Sem notícia de nenhum aparelho." else "O app não sabe o estado do aparelho agora, nem a corrente de cada canal. Ele foi feito para parar sozinho quando deixa de ouvir o celular, mas daqui não dá para confirmar.", Modifier.testTag("desconhecido"))
        else when (v.fase) {
            Fase.ESPERA -> if (v.estado!!.motivo != Motivo.NENHUM) Texto("Última parada: ${Motivo.texto(v.estado!!.motivo, v.estado!!.canalMotivo)}", Modifier.testTag("ultima-parada"))
            else -> {}
        }
        Espaco(4.dp)
        for (c in 0 until CANAIS) if (a?.canais?.get(c)?.ativo == true) { if (v.atual && v.fase != Fase.FALHA) Canal(v, c, central) else CanalFechado(c, if (v.atual) "bloqueado" else if (v.estado == null) "sem aparelho" else "corrente desconhecida") }
        for (c in 0 until CANAIS) if (a?.canais?.get(c)?.ativo == false) CanalFechado(c, "fora da sessão")
        /* embaixo de todos: dentro de um canal, a frase que surge empurraria o "+" do canal seguinte */
        if (v.atual && v.fase != Fase.FALHA) for (c in 0 until CANAIS) if (a?.canais?.get(c)?.ativo == true) {
            if (v.fase?.emSessao == true && v.estado!!.canais[c].solto) { Espaco(6.dp); Miudo("Canal ${c + 1}: pare tudo antes de mexer no cabo ou no eletrodo.") }
            porqueNaoSobe(v, c)?.let { Espaco(6.dp); Miudo("Canal ${c + 1}: ${it.replaceFirstChar(Char::lowercase)}", Modifier.testTag("canal-${c + 1}-porque")) }
        }
        /* embaixo: em cima, sumiria no primeiro toque e o "+" fugiria do dedo */
        if (v.atual && v.fase == Fase.ATIVO) { Espaco(8.dp); Miudo("Suba aos poucos no +: o primeiro toque pede ${mostraCorrente(Controle.MINIMA)}, os outros somam ${mostraCorrente(Controle.PASSO)}.") }
        if (v.fase?.emSessao != true) { Espaco(8.dp); Miudo(PEDIDO, Modifier.testTag("nota-corrente")) }
    }
}

/** Guarda o lugar do texto mais longo que pode aparecer aqui: um texto que muda não pode mexer nos botões. */
@Composable
private fun LugarFixo(maior: String, estilo: TextStyle, texto: @Composable () -> Unit) = Box {
    Texto(maior, Modifier.alpha(0f).clearAndSetSemantics {}, estilo)
    texto()
}

/** Canal sem controles, em uma linha. */
@Composable
private fun CanalFechado(c: Int, texto: String) = Row(
    Modifier.fillMaxWidth().padding(vertical = 6.dp).testTag("canal-${c + 1}").semantics(mergeDescendants = true) {}, Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
) { Marca(c, 24.dp); Texto("Canal ${c + 1}, $texto", cor = LocalCores.current.suave) }

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Canal(v: Vista, c: Int, central: Central) {
    val cores = LocalCores.current
    val nome = "canal ${c + 1}"
    val pedida = v.corrente[c]
    val agora = v.estado!!.canais[c].agora
    val solto = v.estado!!.canais[c].solto && v.fase?.emSessao == true
    Column(
        Modifier.fillMaxWidth().padding(vertical = 6.dp).background(cores.folha).drawBehind { drawRect(cores.canais[c], size = Size(10.dp.toPx(), size.height)) }
            .testTag("canal-${c + 1}").padding(start = 22.dp, end = 12.dp, top = 10.dp, bottom = 10.dp),
    ) {
        Row(Modifier, Arrangement.spacedBy(10.dp), Alignment.CenterVertically) { Marca(c); Texto("Canal ${c + 1}", Modifier.semantics { heading() }, Letra.secao) }
        Row(Modifier.heightIn(min = 28.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Box(Modifier.width(22.dp)) { if (solto) Placa(22.dp) }
            LugarFixo(ESTADO_MAIS_LONGO, Letra.botao) {
                Texto(estadoDoCanal(v, c), Modifier.testTag("canal-${c + 1}-estado").semantics { if (solto || v.estado!!.canais[c].saturado) liveRegion = LiveRegionMode.Assertive }, Letra.botao, if (solto) cores.graveTexto else cores.suave)
            }
        }
        FlowRow(
            Modifier.fillMaxWidth().padding(top = 4.dp).testTag("canal-${c + 1}-valor").clearAndSetSemantics { contentDescription = "Corrente pedida do $nome: ${mostraCorrente(pedida)}. Pedida agora: ${mostraCorrente(agora)}." },
            Arrangement.SpaceBetween,
        ) {
            Column(Modifier.padding(end = 12.dp)) { Miudo("Corrente pedida"); LugarFixo("88,8 mA", Letra.corrente) { Texto(mostraCorrente(pedida), estilo = Letra.corrente) } }
            Column(Modifier.align(Alignment.Bottom).padding(bottom = 4.dp)) { Miudo("Pedida agora"); LugarFixo("88,8 mA", Letra.numero) { Texto(mostraCorrente(agora), estilo = Letra.numero) } }
        }
        Canvas(Modifier.fillMaxWidth().height(8.dp)) {
            drawRect(cores.linha)
            if (pedida > 0) drawRect(cores.canais[c], size = Size(size.width * (agora.toFloat() / pedida).coerceIn(0f, 1f), size.height))
        }
        Espaco(10.dp)
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
            val esquerda = LocalEsquerda.current
            val lado = Modifier.weight(1f).fillMaxWidth()
            if (!esquerda) Zerar(c, v, central)
            Botao("−", lado.testTag("canal-${c + 1}-menos"), baixaAceso(v, c), estilo = Letra.sinal, fala = "Diminuir corrente do $nome, agora ${mostraCorrente(pedida)}") { central.baixa(c) }
            Botao("+", lado.testTag("canal-${c + 1}-mais"), sobeAceso(v, c), estilo = Letra.sinal, fala = "Aumentar corrente do $nome, agora ${mostraCorrente(pedida)}") { central.sobe(c) }
            if (esquerda) Zerar(c, v, central)
        }
    }
}

@Composable
private fun RowScope.Zerar(c: Int, v: Vista, central: Central) =
    Botao("Zerar", Modifier.weight(1f).testTag("canal-${c + 1}-zerar"), baixaAceso(v, c), fala = "Zerar corrente do canal ${c + 1}") { central.zera(c) }
