package br.fes.app.telas

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import org.junit.Assert.assertTrue
import org.junit.Test

/** Contraste WCAG: 4,5 para texto, 3 para desenho e contorno de controle. */
class CoresTeste {
    private fun razao(a: Color, b: Color): Float { val x = a.luminance() + .05f; val y = b.luminance() + .05f; return maxOf(x, y) / minOf(x, y) }

    @Test fun contrastes() {
        for ((nome, c) in mapOf("claro" to Claras, "escuro" to Escuras)) {
            fun texto(q: String, a: Color, b: Color) = assertTrue("$nome, $q: ${razao(a, b)}", razao(a, b) >= 4.5f)
            fun desenho(q: String, a: Color, b: Color) = assertTrue("$nome, $q: ${razao(a, b)}", razao(a, b) >= 3f)
            for (f in listOf(c.fundo, c.folha, c.marcado, c.aviso, c.grave)) { texto("tinta", c.tinta, f); texto("suave", c.suave, f) }
            for (f in listOf(c.fundo, c.folha, c.grave)) texto("graveTexto", c.graveTexto, f)
            texto("sobreTinta", c.sobreTinta, c.tinta); texto("sobreParar", c.sobreParar, c.parar); texto("parar apagado", c.sobrePararApagado, c.pararApagado)
            texto("ok", c.ok, c.fundo); texto("ok", c.ok, c.folha)                     /* na folha: a ordem de fazer força */
            desenho("barra do sinal", c.ok, c.fundo); desenho("contorno da barra", c.suave, c.folha); desenho("ponto na barra", c.tinta, c.folha)
            c.canais.forEachIndexed { i, x -> desenho("canal ${i + 1}", x, c.folha); desenho("canal ${i + 1}", x, c.fundo) }
            desenho("parar", c.parar, c.folha); desenho("borda de aviso", c.avisoBorda, c.aviso); desenho("placa", c.parar, if (c === Claras) c.grave else c.fundo)
        }
    }
}
