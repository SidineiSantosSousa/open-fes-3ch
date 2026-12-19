package br.fes.app.telas

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.DeviceFontFamilyName
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

/** Cores de docs/proposta-visual.html e o par escuro. Contrastes conferidos em CoresTeste. */
@Immutable
class Cores(
    val fundo: Color, val folha: Color, val tinta: Color, val suave: Color, val linha: Color, val marcado: Color, val sobreTinta: Color,
    val canais: List<Color>,
    val parar: Color, val sobreParar: Color, val pararApagado: Color, val sobrePararApagado: Color,
    val aviso: Color, val avisoBorda: Color, val grave: Color, val graveTexto: Color, val ok: Color,
)

val Claras = Cores(
    fundo = Color(0xFFE9EEF0), folha = Color(0xFFFFFFFF), tinta = Color(0xFF16323D), suave = Color(0xFF4C6570), linha = Color(0xFFB4C3C9), marcado = Color(0xFFD8E4E8), sobreTinta = Color.White,
    canais = listOf(Color(0xFF0A5C9E), Color(0xFFA34A00), Color(0xFF6A3D9A)),
    parar = Color(0xFFC01722), sobreParar = Color.White, pararApagado = Color(0xFFF3DCDD), sobrePararApagado = Color(0xFF7A2A31),
    aviso = Color(0xFFFFF1CC), avisoBorda = Color(0xFF8F6708), grave = Color(0xFFFBE1E2), graveTexto = Color(0xFF8E0F18), ok = Color(0xFF1D6B43),
)

val Escuras = Cores(
    fundo = Color(0xFF0D1A20), folha = Color(0xFF152730), tinta = Color(0xFFE6EEF1), suave = Color(0xFFABBEC6), linha = Color(0xFF3F5761), marcado = Color(0xFF274450), sobreTinta = Color(0xFF10232B),
    canais = listOf(Color(0xFF74B5EE), Color(0xFFF2A065), Color(0xFFC3A0EA)),
    parar = Color(0xFFD42B38), sobreParar = Color.White, pararApagado = Color(0xFF3B2226), sobrePararApagado = Color(0xFFE7B4B8),
    aviso = Color(0xFF3A3014), avisoBorda = Color(0xFFD9A928), grave = Color(0xFF4A1A1F), graveTexto = Color(0xFFFFB3B8), ok = Color(0xFF7FCFA3),
)

val LocalCores = staticCompositionLocalOf { Claras }
/** Mão que toca o celular; decide de que lado ficam os botões de mais e menos. */
val LocalEsquerda = staticCompositionLocalOf { true }

private val condensada = FontFamily(
    Font(DeviceFontFamilyName("sans-serif-condensed"), FontWeight.Normal),
    Font(DeviceFontFamilyName("sans-serif-condensed"), FontWeight.Bold),
)

object Letra {
    val corpo = TextStyle(fontSize = 18.sp, lineHeight = 25.sp)
    val miudo = TextStyle(fontSize = 16.sp, lineHeight = 22.sp)
    val titulo = TextStyle(fontFamily = condensada, fontWeight = FontWeight.Bold, fontSize = 29.sp, lineHeight = 33.sp)
    val secao = TextStyle(fontFamily = condensada, fontWeight = FontWeight.Bold, fontSize = 23.sp, lineHeight = 28.sp)
    val botao = TextStyle(fontFamily = condensada, fontWeight = FontWeight.Bold, fontSize = 21.sp, lineHeight = 25.sp)
    val sinal = TextStyle(fontFamily = condensada, fontWeight = FontWeight.Bold, fontSize = 36.sp, lineHeight = 40.sp)
    val numero = TextStyle(fontFamily = condensada, fontWeight = FontWeight.Bold, fontSize = 24.sp, lineHeight = 29.sp, fontFeatureSettings = "tnum")
    val corrente = TextStyle(fontFamily = condensada, fontWeight = FontWeight.Bold, fontSize = 44.sp, lineHeight = 48.sp, fontFeatureSettings = "tnum")
}

@Composable
fun Tema(esquerda: Boolean, conteudo: @Composable () -> Unit) {
    val c = if (isSystemInDarkTheme()) Escuras else Claras
    val base = if (c === Escuras) darkColorScheme() else lightColorScheme()
    MaterialTheme(base.copy(
        primary = c.tinta, onPrimary = c.sobreTinta, background = c.fundo, onBackground = c.tinta, surface = c.folha, onSurface = c.tinta,
        onSurfaceVariant = c.suave, outline = c.tinta, outlineVariant = c.linha, error = c.graveTexto,
    )) { CompositionLocalProvider(LocalCores provides c, LocalEsquerda provides esquerda, content = conteudo) }
}
