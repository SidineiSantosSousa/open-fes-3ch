package br.fes.app.telas

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import br.fes.nucleo.Campo

val Canto = RoundedCornerShape(12.dp)
val ALTURA = 64.dp

/** Ponto, duas barras, triângulo: as mesmas marcas gravadas na caixa. */
fun DrawScope.marca(canal: Int, cor: Color) {
    val u = size.minDimension / 24f
    when (canal) {
        0 -> drawCircle(cor, 9 * u)
        1 -> for (x in listOf(3f, 14f)) drawRect(cor, Offset(x * u, 3 * u), Size(7 * u, 18 * u))
        else -> drawPath(Path().apply { moveTo(12 * u, 2 * u); lineTo(22 * u, 21 * u); lineTo(2 * u, 21 * u); close() }, cor)
    }
}

@Composable
fun Marca(canal: Int, tamanho: Dp = 26.dp) { val cor = LocalCores.current.canais[canal]; Canvas(Modifier.size(tamanho)) { marca(canal, cor) } }

/** Octógono com traço: só aparece em coisa grave, sempre ao lado de texto. */
@Composable
fun Placa(tamanho: Dp = 26.dp) {
    val c = LocalCores.current
    Canvas(Modifier.size(tamanho)) {
        val u = size.minDimension / 24f
        drawPath(Path().apply { moveTo(8 * u, 2 * u); lineTo(16 * u, 2 * u); lineTo(22 * u, 8 * u); lineTo(22 * u, 16 * u); lineTo(16 * u, 22 * u); lineTo(8 * u, 22 * u); lineTo(2 * u, 16 * u); lineTo(2 * u, 8 * u); close() }, c.parar)
        drawRoundRect(c.sobreParar, Offset(10.6f * u, 6 * u), Size(2.8f * u, 7.5f * u), CornerRadius(u))
        drawCircle(c.sobreParar, 1.7f * u, Offset(12 * u, 17 * u))
    }
}

@Composable
fun Texto(t: String, modifier: Modifier = Modifier, estilo: TextStyle = Letra.corpo, cor: Color = LocalCores.current.tinta, centro: Boolean = false) =
    Text(t, modifier, color = cor, style = estilo, textAlign = if (centro) TextAlign.Center else null)

@Composable
fun Miudo(t: String, modifier: Modifier = Modifier) = Texto(t, modifier, Letra.miudo, LocalCores.current.suave)

/** Título de parte, com a linha que separa da parte de cima. */
@Composable
fun Secao(t: String, linha: Boolean = true) {
    if (linha) { Spacer(Modifier.height(14.dp)); HorizontalDivider(thickness = 2.dp, color = LocalCores.current.linha); Spacer(Modifier.height(14.dp)) }
    Texto(t, Modifier.semantics { heading() }, Letra.secao)
    Spacer(Modifier.height(6.dp))
}

@Composable
fun Botao(texto: String, modifier: Modifier = Modifier.fillMaxWidth(), habilitado: Boolean = true, principal: Boolean = false, estilo: TextStyle = Letra.botao, fala: String? = null, faz: () -> Unit) {
    val c = LocalCores.current
    Button(
        faz, modifier.heightIn(min = ALTURA), habilitado, Canto,
        ButtonDefaults.buttonColors(if (principal) c.tinta else c.folha, if (principal) c.sobreTinta else c.tinta, c.fundo, c.suave),
        border = BorderStroke(2.dp, if (habilitado) c.tinta else c.linha), contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
    ) { Text(texto, if (fala == null) Modifier else Modifier.clearAndSetSemantics { contentDescription = fala }, style = estilo, textAlign = TextAlign.Center) }
}

/** Opções em que só uma vale. A escolhida tem anel cheio, fundo e borda mais grossa. */
@Composable
fun Opcoes(conteudo: @Composable ColumnScope.() -> Unit) = Column(Modifier.fillMaxWidth().selectableGroup(), Arrangement.spacedBy(8.dp), content = conteudo)

@Composable
fun Opcao(texto: String, escolhida: Boolean, tag: String, habilitada: Boolean = true, nota: String? = null, papel: Role = Role.RadioButton, faz: () -> Unit) {
    val c = LocalCores.current
    val cor = if (habilitada) c.tinta else c.suave
    Surface(
        Modifier.fillMaxWidth().heightIn(min = ALTURA).testTag(tag).selectable(escolhida, enabled = habilitada, role = papel, onClick = faz), Canto,
        if (escolhida) c.marcado else if (habilitada) c.folha else c.fundo, border = BorderStroke(if (escolhida) 3.dp else 1.5.dp, if (habilitada) c.tinta else c.linha),
    ) {
        Row(Modifier.padding(14.dp, 10.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
            Canvas(Modifier.size(26.dp)) {
                val g = 3.dp.toPx()
                if (papel == Role.Checkbox) {
                    drawRoundRect(cor, Offset(g / 2, g / 2), Size(size.width - g, size.height - g), CornerRadius(4.dp.toPx()), Stroke(g))
                    if (escolhida) drawPath(Path().apply { moveTo(size.width * .24f, size.height * .52f); lineTo(size.width * .43f, size.height * .72f); lineTo(size.width * .78f, size.height * .3f) }, cor, style = Stroke(g * 1.2f))
                } else { drawCircle(cor, (size.minDimension - g) / 2, style = Stroke(g)); if (escolhida) drawCircle(cor, size.minDimension / 4) }
            }
            Column(Modifier.weight(1f)) { Texto(texto, estilo = Letra.botao, cor = cor); if (nota != null) Miudo(nota) }
        }
    }
}

/** O mesmo que [Opcao], para as que ficam lado a lado. */
@Composable
fun OpcaoCurta(texto: String, escolhida: Boolean, tag: String, modifier: Modifier, habilitada: Boolean = true, fala: String = texto, faz: () -> Unit) {
    val c = LocalCores.current
    val cor = if (habilitada) c.tinta else c.suave
    Surface(
        modifier.heightIn(min = ALTURA).testTag(tag).selectable(escolhida, enabled = habilitada, role = Role.RadioButton, onClick = faz).semantics { contentDescription = fala }, Canto,
        if (escolhida) c.marcado else if (habilitada) c.folha else c.fundo, border = BorderStroke(if (escolhida) 3.dp else 1.5.dp, if (habilitada) c.tinta else c.linha),
    ) {
        Row(Modifier.padding(6.dp).clearAndSetSemantics {}, Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally), Alignment.CenterVertically) {
            Canvas(Modifier.size(20.dp)) { val g = 2.5.dp.toPx(); drawCircle(cor, (size.minDimension - g) / 2, style = Stroke(g)); if (escolhida) drawCircle(cor, size.minDimension / 4) }
            Texto(texto, estilo = Letra.botao, cor = cor)
        }
    }
}

/** Aviso de largura inteira, lido na hora pelo leitor de tela. */
@Composable
fun Faixa(titulo: String, texto: String? = null, grave: Boolean = false, tag: String = "faixa", titulao: Boolean = false, botoes: (@Composable ColumnScope.() -> Unit)? = null) {
    val c = LocalCores.current
    Row(Modifier.fillMaxWidth().background(if (grave) c.grave else c.aviso).testTag(tag)) {
        Column(Modifier.weight(1f).padding(16.dp, 10.dp)) {
            Row(Modifier.semantics(mergeDescendants = true) { liveRegion = if (grave) LiveRegionMode.Assertive else LiveRegionMode.Polite }, Arrangement.spacedBy(12.dp)) {
                if (grave) Placa(30.dp)
                Column {
                    Texto(titulo, estilo = if (titulao) Letra.titulo else Letra.botao, cor = if (grave) c.graveTexto else c.tinta)
                    if (texto != null) Texto(texto, estilo = Letra.miudo)
                }
            }
            if (botoes != null) { Spacer(Modifier.height(8.dp)); botoes() }
        }
    }
    HorizontalDivider(thickness = 2.dp, color = if (grave) c.parar else c.avisoBorda)
}

/** Nome e valor, com a procedência embaixo. Serve para o que não pode mudar agora e para a conferência. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Valor(nome: String, valor: String, nota: String? = null, tag: String = "", falta: Boolean = false) {
    Column(Modifier.fillMaxWidth().testTag(tag).semantics(mergeDescendants = true) {}.padding(vertical = 9.dp)) {
        FlowRow(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, itemVerticalAlignment = Alignment.CenterVertically) {
            Texto(nome, Modifier.padding(end = 12.dp))
            Texto(valor, estilo = if (falta) Letra.botao else Letra.numero, cor = if (falta) LocalCores.current.suave else LocalCores.current.tinta)
        }
        if (nota != null) Miudo(nota)
    }
    HorizontalDivider(color = LocalCores.current.linha)
}

/** Menos e mais juntos, do lado do polegar. [resto] ocupa o outro lado. */
@Composable
fun MenosMais(nome: String, tag: String, podeMenos: Boolean, podeMais: Boolean, passo: String, menos: () -> Unit, mais: () -> Unit, resto: @Composable RowScope.() -> Unit) {
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        val esquerda = LocalEsquerda.current
        if (!esquerda) resto()
        Botao("−", Modifier.width(76.dp).testTag("$tag-menos"), podeMenos, estilo = Letra.sinal, fala = "Diminuir $nome, $passo", faz = menos)
        Botao("+", Modifier.width(76.dp).testTag("$tag-mais"), podeMais, estilo = Letra.sinal, fala = "Aumentar $nome, $passo", faz = mais)
        if (esquerda) resto()
    }
}

/** Um número que a pessoa muda por toque ou digitando. O digitado só vale depois de "Usar". */
@Composable
fun Numero(nome: String, unidade: String, valor: Int?, min: Int, max: Int, passo: Int, faixa: String, tag: String, mostra: (Int) -> String, le: (String) -> Int?, nota: String? = null, inteiro: Boolean = false, sinal: Boolean = false, muda: (Int) -> Unit) {
    var digitando by rememberSaveable(tag) { mutableStateOf(false) }
    Column(Modifier.fillMaxWidth().padding(vertical = 10.dp)) {
        Texto(nome)
        Spacer(Modifier.height(6.dp))
        if (digitando) Digita(nome, valor?.let(mostra) ?: "", faixa, tag, if (sinal) KeyboardType.Ascii else if (inteiro) KeyboardType.Number else KeyboardType.Decimal, le, { digitando = false }) { digitando = false; muda(it) }
        else MenosMais(nome.lowercase(), tag, valor != null && valor > min, valor != null && valor < max, "de ${mostra(passo)} em ${mostra(passo)} $unidade",
            { muda((valor!! - passo).coerceIn(min, max)) }, { muda((valor!! + passo).coerceIn(min, max)) }) {
            val escrito = if (valor == null) "Digitar" else "${mostra(valor)} $unidade"
            Botao(escrito, Modifier.weight(1f).testTag("$tag-valor"), estilo = Letra.numero, fala = if (valor == null) "$nome, vazio. Digitar" else "$nome, $escrito. Digitar outro valor") { digitando = true }
        }
        if (nota != null) { Spacer(Modifier.height(4.dp)); Miudo(nota) }
    }
    HorizontalDivider(color = LocalCores.current.linha)
}

@Composable
private fun Digita(nome: String, antes: String, faixa: String, tag: String, teclado: KeyboardType, le: (String) -> Int?, desiste: () -> Unit, usa: (Int) -> Unit) {
    /* já marcado: o que for digitado toma o lugar do valor de antes */
    var texto by rememberSaveable(tag, stateSaver = TextFieldValue.Saver) { mutableStateOf(TextFieldValue(antes, TextRange(0, antes.length))) }
    var errou by rememberSaveable(tag) { mutableStateOf(false) }
    val foco = remember { FocusRequester() }
    LaunchedEffect(Unit) { foco.requestFocus() }
    val confere = { val v = le(texto.text); if (v == null) errou = true else usa(v) }
    Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            OutlinedTextField(
                texto, { if (it.text.length <= 8) { texto = it; errou = false } }, Modifier.weight(1f).focusRequester(foco).testTag("$tag-campo").semantics { contentDescription = "$nome, $faixa" },
                textStyle = Letra.numero, singleLine = true, isError = errou, shape = Canto,
                keyboardOptions = KeyboardOptions(keyboardType = teclado, imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { confere() }),
            )
            Botao("Usar", Modifier.testTag("$tag-usar"), principal = true, faz = confere)
        }
        if (errou) Texto("Não serve. O aparelho aceita $faixa.", Modifier.testTag("$tag-erro").semantics { liveRegion = LiveRegionMode.Polite }, Letra.botao, LocalCores.current.graveTexto) else Miudo("O aparelho aceita $faixa.")
        Botao("Deixar como estava", Modifier.fillMaxWidth().testTag("$tag-desiste"), faz = desiste)
    }
}

@Composable
fun NumeroDe(c: Campo, valor: Int?, nota: String?, nome: String = c.nome, muda: (Int) -> Unit) =
    Numero(nome, c.unidade, valor, c.min, c.max, c.passo, c.faixa, tagDe(c), c::mostra, c::le, nota, c.escala == 1, muda = muda)
fun tagDe(c: Campo) = "campo-" + c.name.lowercase()

/** Pergunta antes de apagar algo, no próprio lugar: nenhuma janela cobre o "Parar todos". */
@Composable
fun ComPergunta(texto: String, pergunta: String, sim: String, tag: String, habilitado: Boolean = true, faz: () -> Unit) {
    var perguntando by rememberSaveable(tag) { mutableStateOf(false) }
    if (!perguntando) Botao(texto, Modifier.fillMaxWidth().testTag(tag), habilitado) { perguntando = true }
    else Column(Modifier.fillMaxWidth().background(LocalCores.current.aviso).padding(12.dp), Arrangement.spacedBy(8.dp)) {
        Texto(pergunta, Modifier.semantics { liveRegion = LiveRegionMode.Polite })
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
            Botao("Não", Modifier.weight(1f).testTag("$tag-nao")) { perguntando = false }
            Botao(sim, Modifier.weight(1f).testTag("$tag-sim"), habilitado, principal = true) { perguntando = false; faz() }
        }
    }
}

@Composable
fun Espaco(h: Dp = 12.dp) = Spacer(Modifier.height(h))

@Composable
fun Corpo(conteudo: @Composable ColumnScope.() -> Unit) = Box(Modifier.fillMaxWidth(), Alignment.TopCenter) { Column(Modifier.widthIn(max = 640.dp).fillMaxWidth().padding(16.dp), content = conteudo) }
