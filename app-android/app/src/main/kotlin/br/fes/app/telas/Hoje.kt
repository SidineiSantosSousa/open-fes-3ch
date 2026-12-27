package br.fes.app.telas

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import br.fes.app.Tela
import br.fes.nucleo.Ponto
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import kotlinx.coroutines.delay

/* Os textos que dizem "hoje" deixam de valer à meia-noite, e pode não haver mais nada mudando na tela. Aqui não há desenho: os testes rodam no computador. */

/** A hora do celular, em ms desde 1970. Os testes põem outra. */
internal val LocalHora = staticCompositionLocalOf<() -> Long> { System::currentTimeMillis }

/** O dia do celular. Olha a cada minuto e, porque dormindo ele não conta os minutos, também na volta para a tela. */
@Composable
private fun hoje(): LocalDate {
    val hora = LocalHora.current
    fun dia() = Instant.ofEpochMilli(hora()).atZone(ZoneId.systemDefault()).toLocalDate()
    var hoje by remember { mutableStateOf(dia()) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { hoje = dia() }
    LaunchedEffect(Unit) { while (true) { delay(60_000); hoje = dia() } }
    return hoje
}

/** Quando o ponto foi aprendido. */
@Composable
internal fun idadeNaTela(p: Ponto?): String? { val hora = LocalHora.current; return remember(p, hoje()) { p?.idade(hora()) } }

/** Ver [aprendaDeNovo]. */
@Composable
internal fun conselhoNaTela(t: Tela): String? { val hora = LocalHora.current; return remember(t.quem, t.movimentos, hoje()) { aprendaDeNovo(t, hora()) } }
