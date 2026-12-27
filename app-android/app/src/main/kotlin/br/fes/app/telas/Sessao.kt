package br.fes.app.telas

import android.os.SystemClock
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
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
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Tela
import br.fes.nucleo.Ajustes
import br.fes.nucleo.CANAIS
import br.fes.nucleo.Controle
import br.fes.nucleo.Fase
import br.fes.nucleo.Motivo
import br.fes.nucleo.Vista
import br.fes.nucleo.mostraCorrente

/** [painel]: a escolha entre o toque e o esforço vem aqui, porque não cabe acima dos botões de movimento. [altoDoVisor] recebe a altura da ordem do momento. [musculo] abre a folha do músculo. */
@Composable
fun TelaSessao(t: Tela, central: Central, painel: Boolean, altoDoVisor: (Int) -> Unit, musculo: () -> Unit, programas: () -> Unit) {
    val v = t.vista
    val e = t.escolha
    val a = v.emUso ?: e?.ajustes
    val emSessao = v.estado?.fase?.emSessao == true
    Corpo {
        if (painel) { PainelDoEsforco(t, central, visor = true, altura = altoDoVisor); Espaco(16.dp) }
        if (e == null) {
            Texto("Nenhum programa escolhido.", estilo = Letra.secao)
            Espaco(8.dp)
            Botao("Ver programas", Modifier.fillMaxWidth().testTag("ver-programas"), faz = programas)
        } else {
            Texto(nomeDoPrograma(e), Modifier.testTag("programa").semantics { heading() }, Letra.secao)
            if (e.alterada) Miudo("Alterado por você", Modifier.testTag("alterado"))
        }
        if (!t.temPainel) Espaco(8.dp)
        if (!v.atual) Texto(if (v.estado == null) "Sem notícia de nenhum aparelho." else "O app não sabe o estado do aparelho agora, nem a corrente de cada canal. Ele foi feito para parar sozinho quando deixa de ouvir o celular, mas daqui não dá para confirmar.", Modifier.testTag("desconhecido"))
        else when (v.fase) {
            Fase.ESPERA -> if (v.estado!!.motivo != Motivo.NENHUM) Texto("Última parada: ${v.estado!!.porque}", Modifier.testTag("ultima-parada"))
            else -> {}
        }
        if (a?.porToque == true && !t.temPainel) Miudo(porToque(a.botoes.size), Modifier.testTag("por-toque"))
        if (t.temLeitura && !emSessao) { Espaco(8.dp); Aprendizado(t, musculo); Espaco(6.dp) }
        else if (v.temLeitor && a != null && !emSessao) Miudo("Esta placa também lê o músculo, mas só em programa por toque.", Modifier.testTag("leitura-so-por-toque"))
        for (c in 0 until CANAIS) if (a?.canais?.get(c)?.ativo == true) { if (v.atual && v.fase != Fase.FALHA) Canal(v, c, a.tetoCorrente.takeIf { it > 0 } ?: Ajustes.CORRENTE_MAX, central) else CanalFechado(c, if (v.atual) "bloqueado" else if (v.estado == null) "sem aparelho" else "corrente desconhecida") }
        for (c in 0 until CANAIS) if (a?.canais?.get(c)?.ativo == false) CanalFechado(c, "fora da sessão")
        /* em sessão, depois dos canais, que são o que mais se usa, e antes das frases que surgem e somem. Sem notícia os canais se fecham, e isto some com eles: senão subiria para o lugar deles */
        if (t.temPainel) { Espaco(6.dp); Miudo(porToque(a!!.botoes.size), Modifier.testTag("por-toque")) }           /* o painel já diz o que fazer: aqui, os canais sobem */
        if (t.temLeitura && emSessao && v.atual) { if (t.temEsforco) { Espaco(6.dp); AjusteDosPontos(t, central) }; Espaco(12.dp); Aprendizado(t, musculo); Espaco(6.dp) }
        /* embaixo de todos: dentro de um canal, a frase que surge empurraria o "+" do canal seguinte */
        if (v.atual && v.fase != Fase.FALHA) for (c in 0 until CANAIS) if (a?.canais?.get(c)?.ativo == true) {
            if (v.fase?.emSessao == true && v.estado!!.canais[c].solto) { Espaco(6.dp); Miudo("Canal ${c + 1}: pare tudo antes de mexer no cabo ou no eletrodo.") }
            porqueNaoSobe(v, c)?.let { Espaco(6.dp); Miudo("Canal ${c + 1}: ${it.replaceFirstChar(Char::lowercase)}", Modifier.testTag("canal-${c + 1}-porque")) }
        }
        /* embaixo: em cima, sumiria no primeiro toque e o "+" fugiria do dedo */
        if (v.atual && v.fase == Fase.ATIVO && v.corrente.any { it in 1 until Controle.PERCEBE_SOLTO }) { Espaco(6.dp); Miudo(POUCO_PARA_SABER, Modifier.testTag("pouco-para-saber")) }
        if (v.atual && v.fase == Fase.ATIVO) { Espaco(8.dp); Miudo(COMO_SUBIR, Modifier.testTag("como-subir")) }
        if (v.fase == Fase.ATIVO) v.emVigor?.takeIf { it.porToque }?.let { x -> Espaco(8.dp); Texto("Contrações nesta sessão: " + x.botoes.indices.joinToString("; ") { "${e?.registro?.movimento(x, it)?.lowercase()}, ${v.contracoes[it]}" } + ".", Modifier.testTag("contracoes")) }
        /* no ciclo automático, a nota fica no lugar do botão de ação */
        if (v.fase?.emSessao != true || v.fase == Fase.ATIVO && v.emVigor?.porToque == true) { Espaco(8.dp); Miudo(PEDIDO, Modifier.testTag("nota-corrente")) }
    }
}

/** Guarda o lugar do texto mais longo que pode aparecer aqui: um texto que muda não pode mexer nos botões. [outros]: quando não dá para saber qual ocupa mais linhas. */
@Composable
internal fun LugarFixo(maior: String, estilo: TextStyle, onde: Alignment = Alignment.TopStart, outros: List<String> = emptyList(), texto: @Composable () -> Unit) = Box(contentAlignment = onde) {
    for (x in outros + maior) Texto(x, Modifier.alpha(0f).clearAndSetSemantics {}, estilo, centro = onde == Alignment.Center)
    texto()
}

/** Por toque: um botão por movimento, no lugar do botão de ação. Enquanto o músculo contrai, o mesmo botão solta.
    Por esforço, o toque abre uma janela de escuta e o mesmo botão desiste dela. O movimento sem ponto aprendido continua contraindo na hora, e o botão diz isso. */
@Composable
fun Contracao(t: Tela, central: Central) = BoxWithConstraints(Modifier.fillMaxWidth()) {
    val v = t.vista; val a = v.emVigor!!; val n = a.botoes.size
    /* mais comprida que "Soltar" e que quase todos os nomes: com três botões ou letra grande, quebraria no meio */
    val cancelar = if (t.temEsforco) queCabe("Cancelar", Letra.botao, (maxWidth - 24.dp - 8.dp * (n - 1)) / n - 20.dp) else Letra.botao
    Row(Modifier.fillMaxWidth().padding(12.dp, 8.dp).height(IntrinsicSize.Min), Arrangement.spacedBy(8.dp)) {
        for (b in a.botoes.indices) {
            val nome = t.escolha?.registro?.movimento(a, b) ?: "Contrair"
            val papel = papel(t, b)
            val contraindo = papel == Papel.SOLTA || papel == Papel.SOLTA_JA; val minha = papel == Papel.CANCELA
            val falta = v.faltaBotao(b)
            val escuta = v.porEsforco && t.ponto(b) != null
            /* o leitor atende um de cada vez, e só com os outros canais soltos */
            val espera = !contraindo && !minha && (!t.leitorLivre || escuta && !v.todosSoltos)
            /* ver [tocaNoMovimento] */
            val desde = remember(contraindo, minha) { SystemClock.uptimeMillis() }
            val c = LocalCores.current
            val aceso = contraindo || (if (minha) v.podeCancelar else falta == 0 && !espera)
            val cheio = aceso && !contraindo && !minha
            val estado = if (contraindo) "Contraindo" else if (minha) (v.leitura?.ordem ?: "Espere") + (v.leitura?.segundos?.let { "\u00A0$it\u00A0s" } ?: "")
                else if (falta > 0) "Descanso, $falta\u00A0s" else if (espera) "Espere" else if (v.porEsforco && !escuta) "Por toque" else "Pronto"
            /* os segundos da escuta não são falados aqui: a cada um, a voz cobriria a ordem do momento */
            val falado = if (minha) "Escutando" else if (falta > 0 && !contraindo) "Descanso, $falta ${if (falta == 1) "segundo" else "segundos"}" else estado
            Button(
                { central.tocaNoMovimento(b, papel, SystemClock.uptimeMillis() - desde) },
                Modifier.weight(1f).fillMaxHeight().heightIn(min = 76.dp).testTag("botao-${b + 1}").semantics { stateDescription = falado }, aceso, Canto,
                ButtonDefaults.buttonColors(if (cheio) c.tinta else c.folha, if (cheio) c.sobreTinta else c.tinta, c.fundo, c.suave),
                border = BorderStroke(2.dp, if (aceso) c.tinta else c.linha), contentPadding = PaddingValues(10.dp, 6.dp),
            ) {
                Column(Modifier.clearAndSetSemantics { contentDescription = if (contraindo) "Soltar: $nome" else if (minha) "Cancelar: $nome" else if (escuta) "$nome, pelo esforço" else nome }, horizontalAlignment = Alignment.CenterHorizontally) {
                    LugarFixo(nome, Letra.botao, Alignment.Center) { Text(if (contraindo) "Soltar" else if (minha) "Cancelar" else nome, style = if (minha) cancelar else Letra.botao, textAlign = TextAlign.Center) }
                    LugarFixo("Descanso, 188\u00A0s", Letra.miudo, Alignment.Center) { Text(estado, style = Letra.miudo, textAlign = TextAlign.Center) }
                }
            }
        }
    }
}

/** Canal sem controles, em uma linha. */
@Composable
private fun CanalFechado(c: Int, texto: String) = Row(
    Modifier.fillMaxWidth().padding(vertical = 6.dp).testTag("canal-${c + 1}").semantics(mergeDescendants = true) {}, Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
) { Marca(c, 24.dp); Texto("Canal ${c + 1}, $texto", cor = LocalCores.current.suave) }

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Canal(v: Vista, c: Int, teto: Int, central: Central) {
    val cores = LocalCores.current
    val nome = "canal ${c + 1}"
    val pedida = v.corrente[c]
    val agora = v.estado!!.canais[c].agora
    val solto = v.estado!!.canais[c].solto && v.fase?.emSessao == true
    Column(
        Modifier.fillMaxWidth().padding(vertical = 6.dp).background(cores.folha).drawBehind { drawRect(cores.canais[c], size = Size(10.dp.toPx(), size.height)) }
            .testTag("canal-${c + 1}").padding(start = 22.dp, end = 12.dp, top = 8.dp, bottom = 10.dp),            /* vãos curtos: num celular comum, o canal inteiro cabe acima de um aviso */
    ) {
        Row(Modifier, Arrangement.spacedBy(10.dp), Alignment.CenterVertically) { Marca(c); Texto("Canal ${c + 1}", Modifier.semantics { heading() }, Letra.secao) }
        Row(Modifier.heightIn(min = 26.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Box(Modifier.width(22.dp)) { if (solto) Placa(22.dp) }
            LugarFixo(ESTADO_MAIS_LONGO, Letra.botao) {
                Texto(estadoDoCanal(v, c), Modifier.testTag("canal-${c + 1}-estado").semantics { if (solto || v.estado!!.canais[c].saturado) liveRegion = LiveRegionMode.Assertive }, Letra.botao, if (solto) cores.graveTexto else cores.suave)
            }
        }
        FlowRow(
            Modifier.fillMaxWidth().testTag("canal-${c + 1}-valor").clearAndSetSemantics { contentDescription = "Corrente pedida do $nome: ${mostraCorrente(pedida)}. Pedida neste instante: ${mostraCorrente(agora)}." + if (v.subindo(c)) " Vai subir até ${mostraCorrente(v.ponto(c))}." else "" },
            Arrangement.SpaceBetween,
        ) {
            Column(Modifier.padding(end = 12.dp)) { Miudo("Corrente pedida"); LugarFixo("88,8 mA", Letra.corrente) { Texto(mostraCorrente(pedida), estilo = Letra.corrente) } }
            Column(Modifier.align(Alignment.Bottom).padding(bottom = 4.dp)) { Miudo("Neste instante"); LugarFixo("88,8 mA", Letra.numero) { Texto(mostraCorrente(agora), estilo = Letra.numero) } }
        }
        BarraDeCorrente(v, c, teto, central)
        Espaco(8.dp)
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
