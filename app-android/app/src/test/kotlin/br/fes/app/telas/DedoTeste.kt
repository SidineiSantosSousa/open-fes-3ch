package br.fes.app.telas

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerId
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.platform.ViewConfiguration
import androidx.compose.ui.unit.IntSize
import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.intrinsics.startCoroutineUninterceptedOrReturn
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** O dedo na barra de corrente: os gestos são os de Barra.kt, com a biblioteca de verdade; os toques e a página que rola são de mentira. */
class DedoTeste {
    /** Em dp, a partir do canto da barra. */
    private data class Dedo(val id: Long, val x: Float, val y: Float, val embaixo: Boolean = true)

    private class Barra(override var ponto: Int) : Alca {
        override val fim = 5000; override var naMao = false; val feito = mutableListOf<String>(); var aceita = Int.MAX_VALUE; var levou = 0
        override fun pega(): Boolean { feito += "pega"; return true }
        override fun leva(valor: Int): Boolean { if (++levou > aceita) return false; ponto = valor; return true }
        override fun larga() { feito += "larga" }
        override fun desiste() { feito += "desiste" }
    }

    private object Medidas : ViewConfiguration {
        override val longPressTimeoutMillis = 400L; override val doubleTapTimeoutMillis = 300L; override val doubleTapMinTimeMillis = 40L
        override val touchSlop = 8 * DENSO
    }

    /** Rolagem vertical: vê cada movimento depois da barra, e só o toma se ela não tomou. A barra anda junto com a página.
        [jaRola]: a página ainda corria quando o dedo pousou, e por isso fica com ele desde o primeiro movimento. */
    private class Pagina(private val jaRola: Boolean) {
        var rolou = 0f; private var tomou = false; private var perdeu = false; private var desde = 0f
        fun ve(e: PointerEvent) {
            val m = e.changes.first(); val y = m.position.y + rolou          /* na tela, e não na barra */
            if (!m.previousPressed) { desde = y; perdeu = false; tomou = jaRola; return }
            if (m.isConsumed) { perdeu = true; tomou = false }
            if (tomou) { rolou += m.positionChange().y; m.consume() }
            else if (!perdeu && m.pressed && abs(y - desde) > Medidas.touchSlop) { tomou = true; rolou += y - desde; m.consume() }
        }
    }

    private class Acabou : RuntimeException()

    /** Entrega um quadro do roteiro por vez: primeiro à barra, depois à página, e então à barra de novo. */
    private class Toques(private val roteiro: List<List<Dedo>>, private val pagina: Pagina, private val encolheEm: Int, private val tomaEm: Int, private val cresceEm: Int) : AwaitPointerEventScope, PointerInputScope {
        private var i = -1; private var atual: PointerEvent? = null; private var paginaViu = true; private var fimVisto = false
        override val currentEvent get() = atual!!
        override val size get() = IntSize(((if (i < encolheEm && i >= cresceEm) LARGURA else LARGURA / 2) * DENSO).roundToInt(), (48 * DENSO).roundToInt())
        override val viewConfiguration: ViewConfiguration = Medidas
        override val extendedTouchPadding = Size.Zero
        override var interceptOutOfBoundsChildEvents = false
        override val density = DENSO; override val fontScale = 1f
        private fun fecha() { if (!paginaViu) { pagina.ve(atual!!); paginaViu = true } }
        override suspend fun awaitPointerEvent(pass: PointerEventPass): PointerEvent {
            if (pass != PointerEventPass.Final || fimVisto) { fecha(); proximo() }
            if (pass == PointerEventPass.Final) { fecha(); fimVisto = true }
            return atual!!
        }
        private fun proximo() {
            if (++i >= roteiro.size) throw Acabou()
            val antes = roteiro.getOrNull(i - 1).orEmpty().associateBy { it.id }
            atual = PointerEvent(roteiro[i].map { d ->
                val a = antes[d.id] ?: d.copy(embaixo = false)
                val topo = Offset(0f, pagina.rolou); PointerInputChange(PointerId(d.id), i * 16L, Offset(d.x, d.y) * DENSO - topo, d.embaixo && i != tomaEm, 1f, (i - 1) * 16L, Offset(a.x, a.y) * DENSO - topo, a.embaixo, i == tomaEm)
            })
            paginaViu = false; fimVisto = false
        }
        override suspend fun <R> awaitPointerEventScope(block: suspend AwaitPointerEventScope.() -> R): R {
            @Suppress("UNCHECKED_CAST") return block.startCoroutineUninterceptedOrReturn(this, Continuation(EmptyCoroutineContext) { it.getOrThrow() }) as R
        }
    }

    private class Saida(val barra: Barra, val rolou: Float)
    /** Quadros em que a barra encolhe, em que o sistema toma o toque e em que ela chega à largura inteira; [aceita]: quantas vezes o controle deixa o dedo mudar o ponto. */
    private fun roda(ponto: Int, roteiro: List<List<Dedo>>, encolheEm: Int = Int.MAX_VALUE, jaRola: Boolean = false, tomaEm: Int = Int.MAX_VALUE, cresceEm: Int = -1, aceita: Int = Int.MAX_VALUE): Saida {
        val b = Barra(ponto).also { it.aceita = aceita }; val p = Pagina(jaRola); val t = Toques(roteiro, p, encolheEm, tomaEm, cresceEm)
        try { runBlocking { (t as PointerInputScope).arrasta(b) } } catch (_: Acabou) {}
        return Saida(b, p.rolou / DENSO)
    }
    /** Centro da alça, em dp. */
    private fun alca(ponto: Int) = 18 + (LARGURA - 36) * ponto / 5000f
    /** Um dedo que pousa em [x] e anda [dx], [dy] por quadro. */
    private fun reta(x: Float, dx: Float, dy: Float, n: Int) = (0..n).map { listOf(Dedo(1, x + dx * it, 24 + dy * it, it < n)) }

    @Test(timeout = 20000) fun arrastarDeLadoMudaOPonto() {
        for (sinal in listOf(1, -1)) {
            val s = roda(2500, reta(alca(2500), 10f * sinal, 0f, 7)); assertEquals(listOf("pega", "larga"), s.barra.feito)
            assertEquals("70 dp, menos os 8 que contam como arrasto", 2500f + sinal * 62 * 5000 / (LARGURA - 36), s.barra.ponto.toFloat(), 2f); assertEquals(0f, s.rolou)
        }
        /* depois de pegar, subir e descer com o dedo não solta a barra nem rola a página */
        val torto = reta(alca(1000), 10f, 0f, 3).dropLast(1) + (1..20).map { listOf(Dedo(1, alca(1000) + 20 + it, 24f - 9 * it, it < 20)) }
        val s = roda(1000, torto); assertEquals(listOf("pega", "larga"), s.barra.feito); assertEquals(0f, s.rolou); assertTrue("${s.barra.ponto}", s.barra.ponto in 1450..1600)
    }

    @Test(timeout = 20000) fun soComecandoNaAlca() {
        for ((nome, r) in listOf("toque" to reta(alca(1000), 0f, 0f, 1), "toque que treme" to reta(alca(1000), 2f, 1f, 3), "longe da alça" to reta(alca(1000) + 90, 10f, 0f, 7), "antes da alça" to reta(alca(3000) - 60, -10f, 0f, 7))) {
            val s = roda(if (nome == "antes da alça") 3000 else 1000, r); assertEquals(nome, emptyList<String>(), s.barra.feito)
        }
    }

    /** O dedo pousa na alça já em movimento, meio torto: quem anda é a página, em qualquer velocidade. */
    @Test(timeout = 60000) fun rolarAPaginaNaoMexeNaCorrente() {
        for (jaRola in listOf(false, true)) for (quadro in listOf(8, 16)) for (v in listOf(200, 500, 1000, 1500, 2000, 3000)) for (graus in -44..44 step 4) for (sobe in listOf(-1, 1)) {
            val passo = v * quadro / 1000f; val n = maxOf(3, (200 / passo).toInt()); val a = Math.toRadians(graus.toDouble())
            val s = roda(2500, reta(alca(2500), (passo * sin(a)).toFloat(), sobe * (passo * cos(a)).toFloat(), n), jaRola = jaRola); val caso = "$graus graus, $v dp/s, quadro de $quadro ms, já rolava: $jaRola"
            assertEquals(caso, emptyList<String>(), s.barra.feito); assertTrue("$caso: rolou ${s.rolou}", s.rolou * sobe > 120)
        }
        /* começa rolando e termina de lado: o gesto continua sendo da página */
        val s = roda(2500, reta(alca(2500), 1f, -9f, 6).dropLast(1) + (1..10).map { listOf(Dedo(1, alca(2500) + 5 + 12 * it, -21f, it < 10)) }); assertEquals(emptyList<String>(), s.barra.feito)
    }

    /** O dedo 1 pousa na alça, o 2 longe dela. O 1 sai sem andar, e o 2 anda: não começou na alça, então não vale. */
    @Test(timeout = 20000) fun outroDedoNaoAssume() {
        val a = alca(500); val b = 200f
        val r = listOf(listOf(Dedo(1, a, 24f)), listOf(Dedo(1, a, 24f), Dedo(2, b, 24f)), listOf(Dedo(1, a, 24f, false), Dedo(2, b, 24f))) + (1..10).map { listOf(Dedo(2, b + 10 * it, 24f, it < 10)) }
        val s = roda(500, r); assertEquals(500, s.barra.ponto); assertEquals(emptyList<String>(), s.barra.feito)
    }

    /** Outro dedo pousa na barra no meio do arrasto e anda para o lado contrário: só conta o que pegou a alça. */
    @Test(timeout = 20000) fun outroDedoNoMeioDoArrasto() {
        val so = reta(alca(1000), 10f, 0f, 9); val dois = so.mapIndexed { i, d -> if (i < 4) d else listOf(Dedo(2, 330f - 12 * i, 24f)) + d }
        val s = roda(1000, dois); assertEquals(roda(1000, so).barra.ponto, s.barra.ponto); assertEquals(listOf("pega", "larga"), s.barra.feito)
    }

    /** A barra mudou de largura com o dedo nela: o mesmo lugar da tela já é outra corrente, então ela sai da mão. */
    @Test(timeout = 20000) fun barraQueMudaDeLargura() {
        val s = roda(1000, reta(alca(1000), 10f, 0f, 9), encolheEm = 5); assertEquals(listOf("pega", "desiste"), s.barra.feito); assertTrue("${s.barra.ponto}", s.barra.ponto in 1300..1550)
    }

    /** A tela girou ou ganhou espaço antes do toque: o primeiro arrasto já vale, na largura nova. */
    @Test(timeout = 20000) fun barraQueMudouAntesDoDedo() {
        val s = roda(1000, reta(alca(1000), 10f, 0f, 9), cresceEm = 0); assertEquals(listOf("pega", "larga"), s.barra.feito); assertEquals(roda(1000, reta(alca(1000), 10f, 0f, 9)).barra.ponto, s.barra.ponto)
    }

    /** O sistema tomou o toque no meio do arrasto: chega um último evento, já gasto por outro. Nada mais sobe. */
    @Test(timeout = 20000) fun sistemaTomaOToque() { assertEquals(listOf("pega", "desiste"), roda(1000, reta(alca(1000), 10f, 0f, 9), tomaEm = 5).barra.feito) }

    /** O controle tirou a barra da mão, por exemplo porque o eletrodo soltou: o resto do arrasto não faz nada. */
    @Test(timeout = 20000) fun controleTiraDaMao() { val s = roda(1000, reta(alca(1000), 10f, 0f, 9), aceita = 2); assertEquals(listOf("pega"), s.barra.feito); assertEquals(3, s.barra.levou) }

    /** Passou do fim da barra e voltou 50 dp: a alça volta junto com o dedo, sem esperar o que passou. */
    @Test(timeout = 20000) fun passaDoFimEVolta() {
        val r = (0..40).map { 10f * it } + (1..5).map { 400f - 10 * it }
        for (sinal in listOf(1, -1)) { val s = roda(2500, r.mapIndexed { i, x -> listOf(Dedo(1, alca(2500) + sinal * x, 24f, i < r.size - 1)) }); assertEquals("sentido $sinal", 2500f + sinal * (2500 - 50f * 5000 / (LARGURA - 36)), s.barra.ponto.toFloat(), 2f) }
    }

    /** Perto dos 45 graus, quem decide é o lado para onde o dedo mais andou. */
    @Test(timeout = 20000) fun naDiagonal() {
        for (graus in listOf(38, 42, 48, 52)) for (sinal in listOf(1, -1)) { val a = Math.toRadians(graus.toDouble()); val s = roda(2500, reta(alca(2500), sinal * (9 * sin(a)).toFloat(), (9 * cos(a)).toFloat(), 14)); assertEquals("$graus graus", if (graus > 45) listOf("pega", "larga") else emptyList(), s.barra.feito) }
    }

    private companion object { const val DENSO = 2.625f; const val LARGURA = 346 }
}
