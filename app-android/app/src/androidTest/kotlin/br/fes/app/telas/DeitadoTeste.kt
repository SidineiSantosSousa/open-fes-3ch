package br.fes.app.telas

import android.content.res.Configuration
import android.os.ParcelFileDescriptor
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.ExternalResource
import org.junit.runner.RunWith

/** Com o celular deitado o rodapé vai para o lado do polegar, inteiro. */
@RunWith(AndroidJUnit4::class)
class DeitadoTeste {
    private val automacao = InstrumentationRegistry.getInstrumentation().uiAutomation
    @get:Rule(order = 0) val gira = object : ExternalResource() {
        /* o emulador não obedece ao pedido de girar; trocar o tamanho da tela dá no mesmo */
        override fun before() { manda("wm size 2400x1080") }
        override fun after() { manda("wm size reset") }
        private fun manda(c: String) = ParcelFileDescriptor.AutoCloseInputStream(automacao.executeShellCommand(c)).use { it.readBytes() }
    }
    @get:Rule(order = 1) val regra = createAndroidComposeRule<ComponentActivity>()

    @Test fun pararEAbasInteiros() {
        regra.waitUntil(5000) { regra.activity.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE }
        val central = FakeCentral()
        regra.setContent { Montado(central) }
        for ((nome, t) in Cena.todas) {
            central.tela.value = t
            regra.waitForIdle()
            for (tag in listOf("parar", "aba-sessao", "aba-registro")) {
                val n = regra.onNodeWithTag(tag).assertIsDisplayed().fetchSemanticsNode()
                assertEquals("$nome, $tag", n.size.height.toFloat(), n.boundsInRoot.height, 1f)
            }
            val c = regra.onNodeWithTag("conteudo").getUnclippedBoundsInRoot()
            assertTrue("$nome: $c", c.right - c.left > 300.dp && c.bottom - c.top >= 60.dp)
        }
        val lado = { regra.onNodeWithTag("parar").getUnclippedBoundsInRoot().left }
        val esquerda = lado()
        central.maoEsquerda(false); regra.waitForIdle()
        assertTrue(lado() > esquerda)
    }
}
