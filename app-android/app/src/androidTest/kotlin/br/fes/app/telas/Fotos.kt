package br.fes.app.telas

import android.graphics.Bitmap
import android.graphics.Color
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import br.fes.app.Modo
import br.fes.app.Tela
import br.fes.nucleo.Programas
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** Fotografa as telas. Só roda quando pedido: am instrument -e fotos sim -e class br.fes.app.telas.Fotos
    Para tirar só algumas: -e so 4,50 (começos dos nomes). */
@RunWith(AndroidJUnit4::class)
class Fotos {
    @get:Rule val regra = createAndroidComposeRule<ComponentActivity>()
    private val instrumentos = InstrumentationRegistry.getInstrumentation()
    private var central by mutableStateOf(FakeCentral())
    private var vez by mutableStateOf(0)
    private var letra by mutableStateOf(1f)
    private var escuro by mutableStateOf(false)
    private var prefixo = ""
    private val so = InstrumentationRegistry.getArguments().getString("so")?.split(",")

    private fun foto(nome: String, t: Tela, vararg toques: String, ate: String? = null, espera: Long = 0) {
        if (so != null && so.none(nome::startsWith)) return
        central = FakeCentral(t); vez++
        regra.waitForIdle()
        for (q in toques) { val n = regra.onNodeWithTag(q); runCatching { n.performScrollTo() }; n.performClick(); regra.waitForIdle() }
        ate?.let { regra.onNodeWithTag(it).performScrollTo() }
        regra.waitForIdle()
        if (espera > 0) { Thread.sleep(espera); regra.waitForIdle() }
        instrumentos.uiAutomation.waitForIdle(150, 3000)
        /* espera o quadro chegar à tela: sem isto a foto às vezes mostra o quadro anterior */
        val pronto = CountDownLatch(1)
        regra.runOnUiThread { regra.activity.window.decorView.run { viewTreeObserver.registerFrameCommitCallback(pronto::countDown); invalidate() } }
        pronto.await(2, TimeUnit.SECONDS)
        val pasta = File(instrumentos.targetContext.filesDir, "fotos").apply { mkdirs() }
        File(pasta, "$prefixo-$nome.png").outputStream().use { instrumentos.uiAutomation.takeScreenshot().compress(Bitmap.CompressFormat.PNG, 100, it) }
    }

    private fun todas() {
        foto("01-primeira-vez", Cena.primeira)
        foto("02-digitar-codigo", Cena.primeira, "digitar-codigo")
        foto("33-camera-sem-permissao", Cena.primeira, "ler-codigo", ate = "digitar-codigo")
        foto("03-aparelho-busca", Cena.busca, "aparelho")
        foto("04-aparelho-recusa", Cena.recusado, "aparelho")
        foto("05-aparelho-sem-permissao", Cena.semPermissao, "aparelho")
        foto("06-aparelho-manutencao", Cena.parado, "aparelho", "manutencao", ate = "man-correcao")
        foto("07-teste-confirmar", Cena.semTeste, "acao", "confirmar-vazio")
        foto("08-teste-passo-3", Cena.teste(3), "acao")
        foto("09-teste-passo-4", Cena.teste(4, Modo.DEMONSTRACAO), "acao")
        foto("10-teste-falhou", Cena.testeFalhou)
        foto("39-teste-parada-nao-vista", Cena.paradaNaoVista, "acao")
        foto("11-sessao-parado", Cena.parado)
        foto("12-conferencia", Cena.parado, "acao")
        foto("13-conferencia-fim", Cena.parado, "acao", ate = "armar")
        foto("14-conferencia-faltando", Cena.incompleto, "acao")
        foto("15-sessao-armado", Cena.armado)
        foto("16-sessao-zero", Cena.zero)
        foto("17-sessao-ativo", Cena.ativo)
        foto("18-sessao-ativo-fim", Cena.ativo, ate = "canal-2-zerar")
        foto("19-sessao-saturado-solto", Cena.saturado)
        foto("1a-sessao-subindo", Cena.subindo)
        foto("1b-sessao-subindo-fim", Cena.subindo, ate = "como-subir")
        foto("20-sessao-mao-direita", Cena.ativo.copy(esquerda = false))
        foto("21-parando", Cena.parando)
        foto("22-demorando", Cena.demorando)
        foto("23-nao-chegou", Cena.naoChegou)
        foto("24-sem-noticia", Cena.semNoticia)
        foto("25-falha", Cena.falha)
        foto("26-aviso", Cena.avisado)
        foto("27-demonstracao", Cena.demonstracao)
        foto("28-ajustar-travado", Cena.parado, "aba-ajustar")
        foto("29-ajustar-fase", Cena.incompleto, "aba-ajustar", ate = "fase-200")
        foto("30-ajustar-canais", Cena.livre, "aba-ajustar", ate = "canal-1-inicio-mais")
        foto("31-ajustar-ciclo", Cena.parado, "aba-ajustar", ate = "ciclo-texto")
        foto("32-ajustar-valores", Cena.livre, "aba-ajustar", ate = "campo-subida-mais")
        foto("34-ajustar-sessao", Cena.ativo, "aba-ajustar")
        foto("35-programas", Cena.semConexao.copy(escolha = null), "aba-programas")
        foto("36-programa-aberto", Cena.parado, "aba-programas", ate = "ver-ajustes")
        for ((i, p) in Programas.todos.withIndex()) if (p.eletrodos != null) foto("4${'a' + i}-eletrodos-${p.codigo}", Cena.semConexao.copy(escolha = null), "aba-programas", "programa-${p.codigo}", ate = "eletrodos-troca")
        foto("50-toque-pronto", Cena.toquePronto)
        foto("51-toque-contraindo", Cena.toqueContraindo)
        foto("54-toque-escolhido", Cena.toqueEscolhido)
        foto("52-toque-descanso", Cena.toqueDescanso)
        foto("53-toque-ajustar", Cena.toqueParado.copy(travado = false), "aba-ajustar", ate = "modo-toque")
        doMusculo()
        foto("37-registro", Cena.registro, "aba-registro")
        foto("38-ajustar-digitar", Cena.livre, "aba-ajustar", "campo-frequencia-valor", espera = 1500)   /* por último: deixa o teclado aberto */
    }

    /** Com a placa que lê o músculo: a folha em que se aprende (6x) e a sessão pelo esforço (7x). */
    private fun doMusculo() {
        val ver = "acao"; val abre = "aprender-sinal"
        foto("60-sessao-leitura", Cena.musculoParado)
        foto("61-musculo-primeira-pessoa", Cena.musculoSemPessoa.copy(pessoas = emptyList()), abre)
        foto("62-musculo-pessoas", Cena.musculoParado, abre, "trocar-pessoa")
        foto("63-musculo-parado", Cena.musculoParado, abre)
        foto("64-musculo-armado", Cena.musculoArmado, abre)
        foto("65-musculo-movimento-1", Cena.musculoArmado, abre, ate = "mais-facil-1")
        foto("66-musculo-movimento-2", Cena.musculoArmado, abre, ate = "mais-facil-2")
        foto("67-musculo-apagar", Cena.musculoArmado, abre, "apagar-pessoa", ate = "apagar-pessoa-nao")
        foto("68-aprendendo-espere", Cena.aprendendoEspere, ver)
        foto("69-aprendendo-relaxe", Cena.aprendendoRelaxe, ver)
        foto("6a-aprendendo-forca", Cena.aprendendoForca, ver)
        foto("6b-aprendendo-solta", Cena.aprendendoSolta, ver)
        foto("6c-aprendeu", Cena.aprendeu, abre)
        foto("6d-nao-aprendeu", Cena.naoAprendeu, abre)
        foto("6e-experimentando", Cena.experimentando, ver)
        foto("6f-lendo-em-outra-aba", Cena.aprendendoForca, "aba-programas")
        foto("70-esforco-toque", Cena.esforcoToque)
        foto("71-esforco-pronto", Cena.esforcoPronto)
        foto("72-escutando-relaxe", Cena.escutandoRelaxe)
        foto("73-escutando-forca", Cena.escutandoForca)
        foto("74-esforco-contraindo", Cena.esforcoContraindo)
        foto("75-esforco-tempo", Cena.esforcoTempo)
        foto("76-esforco-aviso", Cena.doMusculo.getValue("esforcoAvisado"))
        foto("77-esforco-ajuste", Cena.esforcoPronto, ate = "mais-facil-1")
        foto("78-esforco-fim", Cena.esforcoPronto, ate = "aprender-sinal")
        foto("79-esforco-terminando", Cena.esforcoTerminando)
        foto("7a-esforco-mao-direita", Cena.escutandoForca.copy(esquerda = false))
        foto("7b-programa-sem-toque", Cena.musculoSemToque)
        foto("80-demonstracoes", Cena.primeira, ate = "demonstracao-leitor")
        foto("81-provocar-forca", Cena.esforcoPronto.copy(modo = Modo.DEMONSTRACAO, numero = null, forca = setOf(0)), "aparelho", ate = "demo-forca-3")
    }

    private fun algumas() {
        foto("11-sessao-parado", Cena.parado)
        foto("12-conferencia", Cena.parado, "acao")
        foto("17-sessao-ativo", Cena.ativo)
        foto("1a-sessao-subindo", Cena.subindo)
        foto("20-sessao-mao-direita", Cena.ativo.copy(esquerda = false))
        foto("23-nao-chegou", Cena.naoChegou)
        foto("35-programas", Cena.parado, "aba-programas")
        foto("36-programa-aberto", Cena.parado, "aba-programas", ate = "eletrodos-precisao")
        foto("50-toque-pronto", Cena.toquePronto)
        foto("64-musculo-armado", Cena.musculoArmado, "aprender-sinal")
        foto("6a-aprendendo-forca", Cena.aprendendoForca, "acao")
        foto("71-esforco-pronto", Cena.esforcoPronto)
        foto("73-escutando-forca", Cena.escutandoForca)
        foto("75-esforco-tempo", Cena.esforcoTempo)
        foto("76-esforco-aviso", Cena.doMusculo.getValue("esforcoAvisado"))
        foto("77-esforco-ajuste", Cena.esforcoPronto, ate = "mais-facil-1")
    }

    private fun tira(qual: String, letra: Float, escuro: Boolean, fotos: () -> Unit = ::todas) {
        assumeTrue(InstrumentationRegistry.getArguments().getString("fotos") == "sim")
        prefixo = qual; this.letra = letra; this.escuro = escuro
        val barra = if (escuro) SystemBarStyle.dark(Color.TRANSPARENT) else SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
        regra.runOnUiThread { regra.activity.enableEdgeToEdge(barra, barra) }
        regra.setContent { androidx.compose.runtime.key(vez) { Montado(central, letra, escuro) } }
        fotos()
    }
    @Test fun claro() = tira("claro", 1f, false)
    @Test fun escuro() = tira("escuro", 1f, true)
    @Test fun dobrada() = tira("letra2", 2f, false)
    /** Antes: adb shell wm size 2400x1080. Depois: adb shell wm size reset. */
    @Test fun deitada() = tira("deitado", 1f, false, ::algumas)
    /** 360 x 640 dp. Antes: adb shell wm size 945x1680. Depois: adb shell wm size reset. */
    @Test fun pequena() = tira("pequena", 1f, false, ::algumas)
}
