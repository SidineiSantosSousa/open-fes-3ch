package br.fes.app.telas

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import br.fes.nucleo.Eletrodo
import br.fes.nucleo.Eletrodos
import br.fes.nucleo.Face
import br.fes.nucleo.Precisao
import br.fes.nucleo.Programas

private const val ESQ = 88f; private const val LARGO = 196f; private const val ALTO = 507f      /* mm: do polegar aos nomes de punho e cotovelo */

private fun caminho(s: String) = PathParser().parsePathString(s).toPath()

/** Onde o estudo colou os eletrodos. É o mesmo desenho de programas/desenhos.py. Quem não vê o desenho tem tudo na lista. */
@Composable
fun DesenhoEletrodos(e: Eletrodos) {
    /* a mão tratada costuma ser a que não toca o celular */
    val inicial = LocalEsquerda.current
    var direita by rememberSaveable { mutableStateOf(inicial) }
    val faces = Face.entries.filter { f -> e.pontos.any { it.face == f } }
    val estreito = faces.size > 1 || LocalDensity.current.fontScale > 1.3f
    Column(Modifier.fillMaxWidth().testTag("eletrodos"), Arrangement.spacedBy(10.dp)) {
        Texto(if (direita) "Eletrodos na mão direita" else "Eletrodos na mão esquerda", Modifier.testTag("eletrodos-mao"), Letra.botao)
        if (estreito) {
            Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally)) { for (f in faces) Vista(e, f, direita, Modifier.weight(1f, false)) }
            Lugares(e)
        } else Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp)) { Vista(e, faces[0], direita, Modifier.weight(1f)); Lugares(e, Modifier.weight(1f)) }
        Botao(if (direita) "Ver na mão esquerda" else "Ver na mão direita", Modifier.fillMaxWidth().testTag("eletrodos-troca")) { direita = !direita }
    }
}

private val MEDIDA = Regex("(?<=[0-9×]) (?=[0-9×]|cm|mm)")               /* "5 × 5 cm" não quebra no meio */

@Composable
private fun Lugares(e: Eletrodos, modifier: Modifier = Modifier.fillMaxWidth()) = Column(modifier, Arrangement.spacedBy(8.dp)) {
    for ((canal, pontos) in e.pontos.groupBy { it.canal }) Column(Modifier.semantics(mergeDescendants = true) {}.testTag("lugares-$canal")) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) { Marca(canal - 1, 22.dp); Texto("Canal $canal", estilo = Letra.botao) }
        for (p in pontos) Texto(p.lugar)
    }
    Miudo(e.tamanho?.let { "Tamanho no estudo: ${it.replace(MEDIDA, "\u00A0")}." } ?: "O estudo não diz o tamanho.")
}

@Composable
private fun Vista(e: Eletrodos, face: Face, direita: Boolean, modifier: Modifier) = Column(modifier, horizontalAlignment = Alignment.CenterHorizontally) {
    val c = LocalCores.current; val b = Programas.braco
    val pele = remember { caminho(b.contorno + "Z") }; val borda = remember { caminho(b.contorno) }
    val tracos = remember(face) { (if (face == Face.DORSO) b.dorso else b.palma).map(::caminho) }
    val letras = rememberTextMeasurer()
    val firme = e.precisao == Precisao.MEDIDA || e.precisao == Precisao.MARCOS
    Miudo(face.nome)
    Canvas(Modifier.widthIn(max = 156.dp).fillMaxWidth().aspectRatio(LARGO / ALTO).semantics { contentDescription = "Desenho dos eletrodos, ${face.nome.lowercase()}. Os lugares estão escritos na lista." }) {
        val k = size.width / LARGO                            /* pontos da tela por mm */
        val s = if ((face == Face.DORSO) == direita) 1f else -1f
        fun escreve(t: String, x: Float, y: Float, mm: Float, cor: Color, meio: Boolean) {
            val m = letras.measure(t, TextStyle(color = cor, fontSize = (mm * k).toSp(), fontWeight = if (meio) FontWeight.Bold else FontWeight.Normal))
            drawText(m, topLeft = Offset(x * k - if (meio) m.size.width / 2f else 0f, y * k - m.size.height / 2f))
        }
        withTransform({ scale(k, k, Offset.Zero); translate(ESQ, 1f); scale(s, 1f, Offset.Zero) }) {
            drawPath(pele, c.fundo)
            for (t in tracos) drawPath(t, c.linha, style = Stroke(1.6f, cap = StrokeCap.Round))
            if (face == Face.DORSO && e.linha.size == 2) linha(b.marcos.getValue(e.linha[0]), b.marcos.getValue(e.linha[1]), c.tinta)
            clipPath(pele) { for (p in e.pontos) if (p.face == face) eletrodo(p, c.canais[p.canal - 1], c.fundo, firme) }
            drawPath(borda, c.suave, style = Stroke(2.4f, join = StrokeJoin.Round))
        }
        for (p in e.pontos) if (p.face == face) escreve("${p.canal}", ESQ + p.x * s, p.y + 1, 26f, c.sobreTinta, true)
        escreve("punho", ESQ + 57, 189f, 14.5f, c.suave, false); escreve("cotovelo", ESQ + 57, 457f, 14.5f, c.suave, false)
    }
}

/** Posição sem lugar descrito no estudo: mais clara e com a borda tracejada. */
private fun DrawScope.eletrodo(p: Eletrodo, cor: Color, pele: Color, firme: Boolean) {
    val r = p.mm / 2; val lado = Size(p.largo ?: p.mm, p.mm); val canto = Offset(p.x - lado.width / 2, p.y - r)
    val estilos = if (firme) listOf(Fill to 1f) else listOf(Fill to .8f, Stroke(3f, pathEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 5f))) to 1f)
    if (!firme) { if (p.redondo) drawCircle(pele, r, Offset(p.x, p.y)) else drawRoundRect(pele, canto, lado, CornerRadius(6f)) }
    for ((estilo, a) in estilos) if (p.redondo) drawCircle(cor, r, Offset(p.x, p.y), a, estilo) else drawRoundRect(cor, canto, lado, CornerRadius(6f), estilo, a)
}

/** Linha que o estudo manda traçar na pele, dividida em três partes. */
private fun DrawScope.linha(a: List<Float>, b: List<Float>, cor: Color) {
    drawLine(cor, Offset(a[0], a[1]), Offset(b[0], b[1]), 2f, pathEffect = PathEffect.dashPathEffect(floatArrayOf(4f, 5f)))
    for (i in 0..3) drawCircle(cor, 3.6f, Offset(a[0] + (b[0] - a[0]) * i / 3, a[1] + (b[1] - a[1]) * i / 3))
}
