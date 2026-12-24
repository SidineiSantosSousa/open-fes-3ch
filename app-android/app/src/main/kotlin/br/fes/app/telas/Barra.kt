package br.fes.app.telas

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.testTag
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.nucleo.Vista
import kotlin.math.abs
import kotlin.math.roundToInt

private val ALCA = 36.dp
/** Até onde do meio da alça o dedo ainda a pega. */
private val ALCANCE = 36.dp

/** O que o dedo faz com a alça da barra de um canal. */
internal interface Alca {
    /** Onde a alça está, em centésimos de mA. */ val ponto: Int
    /** O fim da barra, também em centésimos de mA. */ val fim: Int
    var naMao: Boolean
    fun pega(): Boolean
    fun leva(valor: Int): Boolean
    fun larga()
    fun desiste()
}

/** Espera o dedo sair do lugar e devolve quanto ele andou de lado, sem o que não conta como arrasto. Nulo: o dedo saiu da tela, a página ficou com ele ou ele foi mais para cima ou para baixo.
    A primeira saída decide pelo gesto inteiro. Depois disso a página já anda com o dedo, e visto da barra um dedo que rola parece só ir de lado. */
private suspend fun AwaitPointerEventScope.deLado(dedo: PointerInputChange): Float? {
    val limite = viewConfiguration.touchSlop
    while (true) {
        val m = awaitPointerEvent().changes.firstOrNull { it.id == dedo.id }
        if (m == null || m.isConsumed || !m.pressed) return null
        val foi = m.position - dedo.position
        if (maxOf(abs(foi.x), abs(foi.y)) > limite) {
            if (abs(foi.x) <= abs(foi.y)) return null
            m.consume(); return if (foi.x > 0) foi.x - limite else foi.x + limite
        }
        awaitPointerEvent(PointerEventPass.Final)                /* a página olha depois da barra */
        if (m.isConsumed) return null
    }
}

/** Só vale o dedo que pousou na alça, e só quando ele sai de lado: rolar a página, mesmo meio torto, não mexe na corrente. */
internal suspend fun PointerInputScope.arrasta(alca: Alca) {
    fun largou(acabou: Boolean) { if (alca.naMao) { alca.naMao = false; if (acabou) alca.larga() else alca.desiste() } }
    awaitEachGesture {
        val dedo = awaitFirstDown(requireUnconsumed = false)
        val medida = size; val util = medida.width - ALCA.toPx()      /* só depois do dedo: antes dele esta medida ainda é a do toque anterior */
        if (abs(dedo.position.x - ALCA.toPx() / 2 - util * alca.ponto / alca.fim) > ALCANCE.toPx()) return@awaitEachGesture
        var x = 0f                                              /* onde a alça estaria, em centésimos de mA */
        fun anda(dx: Float) { if (alca.naMao) { x = (x + dx * alca.fim / util).coerceIn(0f, alca.fim.toFloat()); if (!alca.leva(x.roundToInt())) alca.naMao = false } }
        val foi = deLado(dedo) ?: return@awaitEachGesture
        x = alca.ponto.toFloat(); alca.naMao = alca.pega(); anda(foi)
        /* daqui em diante todo movimento deste dedo é da barra, também o vertical: a página não pode tomar o toque no meio do arrasto */
        while (true) {
            val m = awaitPointerEvent().changes.firstOrNull { it.id == dedo.id }
            if (m == null || m.isConsumed || size != medida) { largou(false); break }
            val dx = m.positionChange().x; m.consume(); anda(dx)
            if (!m.pressed) { largou(true); break }
        }
    }
}

/** Barra de corrente de um canal, de zero até o que o aparelho aceita. Arrastar a alça escolhe um ponto; quem leva a corrente até ele, aos poucos, é o [br.fes.nucleo.Controle].
    Só vale começando na alça, e o que conta é quanto o dedo anda: um toque na barra, ou o dedo que passa para rolar a tela, não muda nada.
    Os números ficam em cima porque o dedo tapa o que está embaixo. Para o leitor de tela a barra não existe: "−", "+" e "Zerar" fazem o mesmo. */
@Composable
fun BarraDeCorrente(v: Vista, c: Int, teto: Int, central: Central) {
    val cores = LocalCores.current
    val pode = v.podeArrastar(c)
    val pedida = v.corrente[c]
    val agora = v.estado?.canais?.get(c)?.agora ?: 0
    val ponto = v.ponto(c)
    val vista by rememberUpdatedState(v)
    val ate by rememberUpdatedState(teto)
    val quem by rememberUpdatedState(central)
    val alca = remember(c) {
        object : Alca {
            override val ponto get() = vista.ponto(c)
            override val fim get() = ate
            override var naMao by mutableStateOf(false)
            override fun pega() = quem.pega(c)
            override fun leva(valor: Int) = quem.leva(c, valor)
            override fun larga() = quem.larga(c)
            override fun desiste() = quem.desiste(c)
        }
    }
    val naMao = alca.naMao
    DisposableEffect(c) { onDispose { if (alca.naMao) alca.desiste() } }        /* a barra saiu da tela com o dedo nela */
    Escala(rotuloDaBarra(v, c), fimDaBarra(teto), ponto.toFloat() / teto)
    Canvas(
        Modifier.fillMaxWidth().height(48.dp).systemGestureExclusion().clearAndSetSemantics { testTag = "canal-${c + 1}-barra" }.pointerInput(c) { arrasta(alca) },
    ) {
        val larga = ALCA.toPx(); val meio = size.height / 2; val g = 10.dp.toPx()
        fun x(ua: Int) = larga / 2 + (size.width - larga) * (ua.toFloat() / teto).coerceIn(0f, 1f)
        fun faixa(ate: Float, cor: Color) = drawRoundRect(cor, Offset(larga / 2 - g / 2, meio - g / 2), Size(ate - larga / 2 + g, g), CornerRadius(g / 2))
        faixa(x(teto), cores.linha)
        if (pedida > 0) faixa(x(pedida), cores.canais[c].copy(alpha = .45f))
        if (agora > 0) faixa(x(agora), cores.canais[c])
        val tinta = if (pode) cores.tinta else cores.linha; val h = 40.dp.toPx(); val b = (if (naMao) 4.dp else 2.dp).toPx()
        val canto = Offset(x(ponto) - larga / 2, meio - h / 2)
        drawRoundRect(if (naMao) cores.marcado else cores.folha, canto, Size(larga, h), CornerRadius(8.dp.toPx()))
        drawRoundRect(tinta, canto + Offset(b / 2, b / 2), Size(larga - b, h - b), CornerRadius(8.dp.toPx() - b / 2), Stroke(b))
        for (k in -1..1) { val l = 3.dp.toPx(); drawRect(tinta, Offset(x(ponto) + k * 7.dp.toPx() - l / 2, meio - 9.dp.toPx()), Size(l, 18.dp.toPx())) }
    }
}

/** Zero, o valor da alça em cima dela e o fim da escala. O número da ponta sai quando o da alça chega perto. */
@Composable
private fun Escala(valor: String, fim: String, fracao: Float) = Layout({ Miudo("0 mA"); Texto(valor, estilo = Letra.botao); Miudo(fim) }, Modifier.fillMaxWidth().clearAndSetSemantics {}) { filhos, limites ->
    val (zero, alca, teto) = filhos.map { it.measure(limites.copy(minWidth = 0, minHeight = 0)) }
    val largura = limites.maxWidth; val folga = 8.dp.roundToPx(); val altura = maxOf(zero.height, alca.height)
    val x = (ALCA.toPx() / 2 + (largura - ALCA.toPx()) * fracao.coerceIn(0f, 1f) - alca.width / 2f).roundToInt().coerceIn(0, maxOf(0, largura - alca.width))
    layout(largura, altura) {
        alca.place(x, altura - alca.height)
        if (x >= zero.width + folga) zero.place(0, altura - zero.height)
        if (x + alca.width + folga <= largura - teto.width) teto.place(largura - teto.width, altura - teto.height)
    }
}
