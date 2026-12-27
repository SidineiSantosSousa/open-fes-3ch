package br.fes.app.telas

import androidx.compose.runtime.AbstractApplier
import androidx.compose.runtime.BroadcastFrameClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Composition
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Recomposer
import androidx.compose.runtime.snapshots.Snapshot
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import br.fes.app.Pessoa
import br.fes.app.Tela
import br.fes.nucleo.Ponto
import br.fes.nucleo.Programas
import java.time.LocalDateTime
import java.time.ZoneId
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.CancellableContinuation
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Delay
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.InternalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.Runnable
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Test

/** O que a tela diz de "hoje", com ela parada e sem mais nada mudando. */
class HojeTeste {
    /** As esperas da tela, sem esperar de verdade. */
    @OptIn(InternalCoroutinesApi::class, ExperimentalCoroutinesApi::class)
    private class Tempo : CoroutineDispatcher(), Delay {
        private var t = 0L; private val fila = mutableListOf<Pair<Long, Runnable>>()
        override fun dispatch(context: CoroutineContext, block: Runnable) { fila += t to block }
        override fun scheduleResumeAfterDelay(timeMillis: Long, continuation: CancellableContinuation<Unit>) { fila += t + timeMillis to Runnable { with(continuation) { resumeUndispatched(Unit) } } }
        fun anda(ms: Long) { val fim = t + ms; while (true) { val x = fila.filter { it.first <= fim }.minByOrNull { it.first } ?: break; fila -= x; t = x.first; x.second.run() }; t = fim }
    }

    /** Compõe sem desenhar. */
    private class Quadro(f: @Composable () -> Unit) : AutoCloseable, LifecycleOwner {
        private val vida = LifecycleRegistry.createUnsafe(this); override val lifecycle: Lifecycle get() = vida
        private val tempo = Tempo(); private val relogio = BroadcastFrameClock(); private val escopo = CoroutineScope(tempo + relogio + Job()); private val compoe = Recomposer(escopo.coroutineContext)
        private val nada = object : AbstractApplier<Unit>(Unit) { override fun insertTopDown(index: Int, instance: Unit) {}; override fun insertBottomUp(index: Int, instance: Unit) {}; override fun remove(index: Int, count: Int) {}; override fun move(from: Int, to: Int, count: Int) {}; override fun onClear() {} }
        private val tela = Composition(nada, compoe)
        init { volta(); escopo.launch { compoe.runRecomposeAndApplyChanges() }; tela.setContent { CompositionLocalProvider(LocalLifecycleOwner provides this, content = f) }; anda(0) }
        fun anda(ms: Long) { tempo.anda(ms); repeat(3) { Snapshot.sendApplyNotifications(); tempo.anda(0); relogio.sendFrame(0); tempo.anda(0) } }
        fun sai() { vida.currentState = Lifecycle.State.CREATED }
        fun volta() { vida.currentState = Lifecycle.State.RESUMED }
        override fun close() { tela.dispose(); escopo.cancel() }
    }

    private var hora = 0L
    private fun em(dia: Int, h: Int, min: Int) = LocalDateTime.of(2026, 12, dia, h, min).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli()
    private val p = Ponto(0, 184, 64, 523, em(24, 14, 32))
    /** A idade do ponto e o conselho, a cada vez que a tela se refaz. */ private val diz = mutableListOf<Pair<String?, String?>>()
    /** A tela aberta no dia 24, a esta hora. */
    private fun abre(h: Int, min: Int): Quadro {
        hora = em(24, h, min); val t = Tela(escolha = Programas.escolhe("ramirez"), pessoas = listOf(Pessoa("Pessoa A", mapOf("ramirez/1+2" to p))), pessoa = "Pessoa A")
        return Quadro { CompositionLocalProvider(LocalHora provides { hora }) { diz += idadeNaTela(p) to conselhoNaTela(t) } }
    }
    private val deHoje = "Aprendido hoje, 14:32" to null
    private val conselho = "O sinal muda de um dia para o outro: aprenda de novo antes de usar."; private val deOntem = "Aprendido em 24/12. $conselho" to conselho

    /** A tela aberta e parada: em até 1 min depois da meia-noite, "hoje" vira data e vem o conselho. Fora isso ela nem se refaz. */
    @Test fun aMeiaNoiteHojeViraData() = abre(23, 57).use { q ->
        fun minutos(n: Int): List<Pair<String?, String?>> { val antes = diz.size; repeat(n) { hora += 60_000; q.anda(60_000) }; return diz.drop(antes) }
        assertEquals(listOf(deHoje), diz.distinct()); assertEquals("até 23:59", emptyList<Any>(), minutos(2)); assertEquals("00:00", listOf(deOntem), minutos(1)); assertEquals(emptyList<Any>(), minutos(5))
    }

    /** Dormindo, o celular não conta os minutos da tela: quem volta de manhã já vê a data, sem esperar mais um. */
    @Test fun quemVoltaDeManhaVeAData() = abre(22, 0).use { q ->
        assertEquals(deHoje, diz.last()); q.sai(); hora = em(25, 7, 0); q.volta(); q.anda(0); assertEquals(deOntem, diz.last())
    }
}
