package br.fes.app.telas

import android.content.res.Configuration
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.DeviceConfigurationOverride
import androidx.compose.ui.test.ForcedSize
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import br.fes.app.Aviso
import br.fes.app.Tela
import br.fes.nucleo.Fase
import br.fes.nucleo.Ordem
import br.fes.nucleo.Parada
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Monta o app inteiro com tamanho de letra e tema escolhidos. */
@Composable
fun Montado(central: FakeCentral, letra: Float = 1f, escuro: Boolean = false) {
    val c = Configuration(LocalConfiguration.current).apply { uiMode = if (escuro) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO; fontScale = letra }
    CompositionLocalProvider(LocalConfiguration provides c, LocalDensity provides Density(LocalDensity.current.density, letra)) { Aplicativo(central, central) { central.pedidos += "permissoes" } }
}

@RunWith(AndroidJUnit4::class)
class TelasTeste {
    @get:Rule val regra = createAndroidComposeRule<ComponentActivity>()
    private lateinit var central: FakeCentral

    private fun monta(t: Tela, letra: Float = 1f) { central = FakeCentral(t); regra.setContent { Montado(central, letra) } }
    private fun poe(t: Tela) { central.tela.value = t; regra.waitForIdle() }
    private fun no(tag: String) = regra.onNodeWithTag(tag)
    private fun toca(tag: String) = no(tag).performClick()
    private fun rolaEToca(tag: String) = no(tag).performScrollTo().performClick()
    private fun some(tag: String) = regra.onAllNodesWithTag(tag).assertCountEquals(0)
    private fun volta() { regra.runOnUiThread { regra.activity.onBackPressedDispatcher.onBackPressed() }; regra.waitForIdle() }

    /** Aparece inteiro, com pelo menos 64 dp de altura, e habilitado só quando a regra manda. */
    private fun confereParar(t: Tela, onde: String) {
        val b = no("parar").assertIsDisplayed().getUnclippedBoundsInRoot()
        val n = no("parar").fetchSemanticsNode()                /* em pontos da tela: o que está cortado encolhe */
        assertEquals("$onde: cortado", n.size.height.toFloat(), n.boundsInRoot.height, 1f)
        assertTrue("$onde: $b", b.bottom - b.top >= 64.dp && b.right - b.left >= 280.dp)
        if (t.vista.podeParar) no("parar").assertIsEnabled() else no("parar").assertIsNotEnabled()
    }

    @Test fun pararEmTodasAsTelas() {
        monta(Cena.primeira)
        for ((nome, t) in Cena.todas) {
            poe(t)
            for (a in Aba.entries) { toca("aba-${a.name.lowercase()}"); confereParar(t, "$nome, ${a.nome}") }
            toca("aparelho"); confereParar(t, "$nome, aparelho"); toca("voltar")
        }
    }

    @Test fun pararComLetraDobrada() {
        monta(Cena.primeira, 2f)
        for ((nome, t) in Cena.todas) {
            poe(t)
            for (a in Aba.entries) { toca("aba-${a.name.lowercase()}"); confereParar(t, "letra dobrada, $nome, ${a.nome}") }
        }
    }

    @Test fun pararEmTelaPequenaComLetraDobrada() {
        central = FakeCentral()
        regra.setContent { DeviceConfigurationOverride(DeviceConfigurationOverride.ForcedSize(DpSize(360.dp, 640.dp))) { Montado(central, 2f) } }
        for ((nome, t) in Cena.todas) {
            poe(t)
            confereParar(t, "tela pequena, $nome")
            val sobra = no("conteudo").getUnclippedBoundsInRoot()
            assertTrue("tela pequena, $nome: sobra $sobra", sobra.bottom - sobra.top >= 60.dp)
        }
    }

    @Test fun maisNaoFogeDoDedo() {
        monta(Cena.zero)
        val antes = no("canal-1-mais").getUnclippedBoundsInRoot()
        poe(Cena.ativo)
        assertEquals(antes, no("canal-1-mais").getUnclippedBoundsInRoot())
    }

    /** Um aviso no meio da sessão não troca o canal que está embaixo do dedo, e o toque que já vinha não o fecha. */
    @Test fun avisoNaoMexeNosCanais() = avisoSemMexer(411.dp, 914.dp, 1f)
    @Test fun avisoNaoMexeNosCanaisEmTelaPequena() = avisoSemMexer(360.dp, 640.dp, 1f)
    @Test fun avisoNaoMexeNosCanaisComLetraGrande() = avisoSemMexer(411.dp, 914.dp, 1.6f)
    private fun avisoSemMexer(largura: Dp, altura: Dp, letra: Float) {
        central = FakeCentral(Cena.ativo)
        regra.setContent { DeviceConfigurationOverride(DeviceConfigurationOverride.ForcedSize(DpSize(largura, altura))) { Montado(central, letra) } }
        no("canal-2-mais").performScrollTo()
        val onde = { listOf("canal-1-mais", "canal-2-mais", "parar").map { no(it).getUnclippedBoundsInRoot() } }
        val antes = onde()
        for (t in listOf(Cena.avisado, Cena.ativo, Cena.avisado.copy(aviso = Aviso("Canal 2: limite de tensão", "O aparelho não consegue entregar a corrente escolhida e não compensa. ".repeat(3), true)))) { poe(t); assertEquals(antes, onde()) }
        val v = Cena.ativo.vista; val e = v.estado!!
        val comAviso = central.tela.value
        for (c in 0..2) for (k in listOf(e.canais[c].copy(solto = true), e.canais[c].copy(saturado = true), e.canais[c].copy(agora = 0, noTempoLigado = false), e.canais[c].copy(agora = 1000, escolhida = 1000))) {
            poe(comAviso.copy(vista = v.copy(estado = e.copy(canais = e.canais.toMutableList().also { it[c] = k }), corrente = v.corrente.toMutableList().also { it[c] = if (k.solto) 0 else k.escolhida })))
            assertEquals("canal ${c + 1}: $k", antes, onde())
        }
        poe(Cena.ativo); poe(comAviso); rolaEToca("fecha-aviso")
        assertTrue("cedo demais", central.pedidos.isEmpty())
        Thread.sleep(800); rolaEToca("fecha-aviso"); assertEquals(listOf("fechaAviso"), central.pedidos)
        assertEquals(antes, onde())
    }

    /** Visto num Redmi Note 14: o aviso não pode cobrir os botões do canal em uso. */
    @Test fun avisoNaoCobreOsBotoes() {
        central = FakeCentral(Cena.avisado)
        regra.setContent { DeviceConfigurationOverride(DeviceConfigurationOverride.ForcedSize(DpSize(384.dp, 853.dp))) { Montado(central) } }
        for (b in listOf("menos", "mais", "zerar")) { val n = no("canal-1-$b").fetchSemanticsNode(); assertEquals(b, n.size.height.toFloat(), n.boundsInRoot.height, 1f) }
        some("nota-corrente"); poe(Cena.ativo); no("nota-corrente").assertIsDisplayed()
    }

    /** O teclado de verdade, em tela pequena: o campo continua ali e aceita o número. */
    @Test fun tecladoNaoDesfazOCampo() {
        central = FakeCentral(Cena.incompleto)
        regra.setContent { DeviceConfigurationOverride(DeviceConfigurationOverride.ForcedSize(DpSize(360.dp, 640.dp))) { Montado(central) } }
        toca("aba-ajustar"); rolaEToca("canal-1-area-valor")
        regra.waitUntil(8000) { androidx.core.view.ViewCompat.getRootWindowInsets(regra.activity.window.decorView)?.isVisible(androidx.core.view.WindowInsetsCompat.Type.ime()) == true }
        regra.waitForIdle()
        no("canal-1-area-campo").performTextReplacement("25"); rolaEToca("canal-1-area-usar")
        assertEquals(25, central.tela.value.escolha!!.ajustes.canais[0].areaCm2)
    }

    @Test fun semSaberSeParou() {
        monta(Cena.semNoticia)
        no("sem-noticia").assertExists(); no("parar").assertIsEnabled()
        toca("aparelho"); no("duvida").performScrollTo().assertIsDisplayed()
        no("demonstracao").performScrollTo().assertIsNotEnabled(); no("esquecer").performScrollTo().assertIsNotEnabled()
        rolaEToca("ja-apertei"); assertEquals(listOf("jaApertei"), central.pedidos)
        some("sem-noticia"); some("duvida"); no("demonstracao").performScrollTo().assertIsEnabled()
        no("estado").assertTextContains("Sem conexão")
    }

    @Test fun paradaConfirmadaNaoVoltaAEstimulando() {
        monta(Cena.conferindo)
        no("estado").assertTextContains("Parada confirmada"); some("tempo"); no("canal-1-mais").assertIsNotEnabled()
    }

    @Test fun emUsoNaoDizCorrenteEmZero() {
        monta(Cena.ativo); toca("aba-programas"); no("carregado").performScrollTo().assertTextContains("Em uso agora.")
        poe(Cena.parado); no("carregado").assertTextContains("Carregado. A corrente começa em zero.")
    }

    @Test fun conferenciaMarcaCanalMudado() {
        monta(Cena.livre); toca("acao")
        regra.onNodeWithTag("conferir-canal-2-mudou", useUnmergedTree = true).performScrollTo().assertTextContains("No estudo: 30 s.", substring = true)
    }

    @Test fun pararNoMesmoLugarSempre() {
        monta(Cena.primeira)
        val lugar = no("parar").getUnclippedBoundsInRoot()
        for (t in Cena.todas.values) { poe(t); assertEquals(lugar, no("parar").getUnclippedBoundsInRoot()) }
        poe(Cena.parado); toca("acao"); no("armar").performScrollTo(); assertEquals(lugar, no("parar").getUnclippedBoundsInRoot())
        poe(Cena.semTeste); toca("aba-sessao"); toca("acao"); assertEquals(lugar, no("parar").getUnclippedBoundsInRoot())
    }

    @Test fun umToquePara() {
        monta(Cena.ativo)
        toca("parar")
        assertEquals(listOf("parar"), central.pedidos)
        poe(Cena.parando)
        no("estado").assertTextContains("Parando, aguardando o aparelho")
        some("aperte-agora")
        for (p in listOf(Cena.demorando, Cena.naoChegou, Cena.naoChegou.copy(vista = Cena.naoChegou.vista.copy(parada = Parada.SEM_CONFIRMACAO)))) { poe(p); no("aperte-agora").assertIsDisplayed(); regra.onNodeWithText(APERTE).assertIsDisplayed() }
    }

    @Test fun maisApagadoComMotivo() {
        monta(Cena.armado)
        no("canal-1-mais").performScrollTo().assertIsNotEnabled()
        no("canal-1-porque").assertTextContains("Canal 1: a corrente só muda com o estímulo ligado.")
        poe(Cena.saturado)
        no("canal-1-mais").assertIsNotEnabled(); no("canal-1-menos").assertIsEnabled(); no("canal-1-zerar").assertIsEnabled()
        no("canal-1-porque").assertTextContains("Canal 1: a saída chegou ao limite de tensão. Para tentar subir de novo, baixe um pouco antes.")
        no("canal-2-estado").assertTextContains("Eletrodo solto: canal zerado")
        poe(Cena.terminando)
        no("canal-1-mais").assertIsNotEnabled(); no("canal-1-menos").assertIsEnabled()
        val teto = pronta.ajustes.tetoCorrente
        poe(tela(vista(estado(Fase.ATIVO, resta = 9, canais = listOf(canal(teto, teto), canal(), canal())), pronta.ajustes)))
        no("canal-1-mais").assertIsNotEnabled(); no("canal-1-porque").performScrollTo().assertIsDisplayed()
        poe(Cena.parando)
        no("canal-1-mais").assertIsNotEnabled(); no("canal-1-menos").assertIsNotEnabled()
    }

    @Test fun correnteComOEstimuloLigado() {
        monta(Cena.ativo)
        some("canal-1-porque"); some("canal-3-mais")
        rolaEToca("canal-1-mais"); rolaEToca("canal-2-menos"); rolaEToca("canal-2-zerar")
        assertEquals(listOf("sobe 0", "baixa 1", "zera 1"), central.pedidos)
        /* com uma ordem no caminho o botão não pisca */
        poe(Cena.ativo.copy(vista = Cena.ativo.vista.copy(esperando = Ordem.CORRENTE)))
        no("canal-1-mais").assertIsEnabled(); some("canal-1-porque")
        regra.onAllNodesWithTag("nota-corrente").assertCountEquals(1)
    }

    @Test fun estadoDesconhecidoNaoMostraValores() {
        monta(Cena.semNoticia)
        no("estado").assertTextContains("Estado desconhecido")
        no("tempo").assertTextContains("Tempo restante desconhecido")
        no("desconhecido").performScrollTo().assertIsDisplayed()
        some("canal-1-valor"); some("canal-1-mais")
        regra.onAllNodesWithText("12,5 mA", substring = true, useUnmergedTree = true).assertCountEquals(0)
        toca("acao")
        assertEquals(listOf("reconecta"), central.pedidos)
        /* ainda ligado, mas sem notícia há mais de um segundo */
        poe(Cena.ativo.copy(vista = Cena.ativo.vista.copy(atual = false)))
        no("estado").assertTextContains("Estado desconhecido"); some("canal-1-valor"); no("parar").assertIsEnabled()
    }

    @Test fun travaDosAjustes() {
        monta(Cena.parado)
        toca("aba-ajustar")
        some("campo-frequencia-mais"); some("canal-1-incluir")
        rolaEToca("canal-1-area-mais")                          /* a área vale mesmo com a trava */
        assertEquals(26, central.tela.value.escolha!!.ajustes.canais[0].areaCm2)
        rolaEToca("trava")
        rolaEToca("campo-frequencia-mais")
        assertEquals(41, central.tela.value.escolha!!.ajustes.frequencia)
        regra.onNodeWithText("Alterado por você. No estudo: 40 Hz.").assertExists()
        rolaEToca("volta-estudo"); assertEquals("pergunta antes", 41, central.tela.value.escolha!!.ajustes.frequencia); rolaEToca("volta-estudo-sim")
        assertEquals(40, central.tela.value.escolha!!.ajustes.frequencia)
        poe(Cena.ativo.copy(travado = false))
        no("trava").assertIsNotEnabled(); some("campo-frequencia-mais"); some("canal-1-area-mais")
        no("porque-travado").assertTextContains("Durante a sessão só a corrente muda. Pare para mudar o resto.")
        toca("aba-programas")
        rolaEToca("programa-huang"); no("carregar").performScrollTo().assertIsNotEnabled()
    }

    @Test fun digitarSoValeDepoisDeUsar() {
        monta(Cena.livre)
        toca("aba-ajustar")
        rolaEToca("campo-frequencia-valor")
        no("campo-frequencia-campo").performTextReplacement("300")
        rolaEToca("campo-frequencia-usar")
        no("campo-frequencia-erro").assertExists()
        assertEquals(35, central.tela.value.escolha!!.ajustes.frequencia)
        no("campo-frequencia-campo").performTextReplacement("45")
        assertEquals(35, central.tela.value.escolha!!.ajustes.frequencia)
        no("parar").assertIsDisplayed()                         /* teclado aberto */
        rolaEToca("campo-frequencia-usar")
        assertEquals(45, central.tela.value.escolha!!.ajustes.frequencia)
    }

    @Test fun leituraDaFase() {
        monta(Cena.incompleto)
        toca("aba-ajustar")
        no("fase-100").performScrollTo().assertIsNotEnabled()
        rolaEToca("fase-200")
        no("fase-200").assertIsSelected()
        assertEquals(200, central.tela.value.escolha!!.ajustes.fase)
    }

    @Test fun armarPassaPelaConferencia() {
        monta(Cena.parado)
        toca("acao")
        assertTrue(central.pedidos.isEmpty())
        no("acao").assertTextContains("Voltar")
        no("conferir-intervalo").performScrollTo().assertTextContains("Mínimo do aparelho. Não consta no estudo.")
        rolaEToca("armar")
        assertEquals(listOf("armar"), central.pedidos)
        poe(Cena.incompleto); toca("acao")
        no("problemas").performScrollTo().assertIsDisplayed(); no("armar").performScrollTo().assertIsNotEnabled()
        poe(tela(vista(estado(Fase.ESPERA, espera = 7))))
        no("armar").performScrollTo().assertIsNotEnabled(); no("falta").assertTextContains("Espere 7 s. O aparelho está descarregando.")
    }

    @Test fun testePedeConfirmacao() {
        monta(Cena.semTeste)
        toca("acao")
        no("acao").assertIsNotEnabled()
        rolaEToca("confirmar-vazio")
        no("acao").assertIsEnabled(); toca("acao")
        assertEquals(listOf("testar"), central.pedidos)
        no("acao").assertIsNotEnabled()                         /* a confirmação vale para um teste só */
        poe(Cena.teste(4)); no("aperte").assertIsDisplayed(); some("demo-apertar")
        poe(Cena.teste(4, br.fes.app.Modo.DEMONSTRACAO)); rolaEToca("demo-apertar"); rolaEToca("demo-soltar")
        assertEquals(listOf("testar", "botaoParada true", "botaoParada false"), central.pedidos)
        poe(Cena.testeFalhou); no("teste-falhou").assertExists(); no("acao").assertTextContains("Reconhecer falha")
        poe(Cena.paradaNaoVista); no("teste-falhou").assertExists(); regra.onNodeWithText("tire os 12 V e não use o aparelho", substring = true).assertExists()
    }

    @Test fun voltarSoTrocaDeTela() {
        monta(Cena.ativo)
        toca("aba-registro"); toca("aparelho")
        volta()
        no("aba-registro").assertIsSelected()
        volta()
        no("aba-sessao").assertIsSelected()
        assertTrue(central.pedidos.isEmpty())
    }

    @Test fun primeiraVez() {
        monta(Cena.primeira)
        no("bancada").assertTextContains(BANCADA)
        rolaEToca("digitar-codigo")
        no("codigo").performTextReplacement("nada"); rolaEToca("guardar")
        no("codigo-erro").assertExists()
        no("codigo").performTextReplacement("FES1:aaaa"); rolaEToca("guardar")
        no("numero").assertTextContains("Número 4f2a 91c0 7be3 d508")
        rolaEToca("demonstracao")
        assertEquals("demonstracao", central.pedidos.last())
    }

    @Test fun aparelhoResolveCadaProblema() {
        monta(Cena.semPermissao)
        toca("acao"); rolaEToca("permitir")
        poe(Cena.busca); rolaEToca("achado-A"); rolaEToca("procurar")
        poe(Cena.recusado); no("recusa").performScrollTo().assertIsDisplayed(); rolaEToca("desligar")
        poe(Cena.semConexao); rolaEToca("esquecer"); rolaEToca("esquecer-nao"); rolaEToca("esquecer"); rolaEToca("esquecer-sim")
        assertEquals(listOf("permissoes", "liga A", "paraDeProcurar", "desliga", "esqueceAparelho"), central.pedidos)
    }

    /** Visto num Redmi Note 14: a busca listava aparelhos de vizinhos como se um deles fosse a caixa, e não dizia que não achou. */
    @Test fun buscaDizQueNaoAchou() {
        monta(Cena.busca); toca("acao"); no("achado-A").assertExists(); some("achado-B"); some("nao-achei")
        poe(Cena.naoAchou); no("nao-achei").performScrollTo().assertIsDisplayed(); some("achado-B")
        rolaEToca("outros"); rolaEToca("achado-B")
        assertEquals("liga B", central.pedidos.last())
    }

    @Test fun calibrarSoParado() {
        monta(Cena.parado)
        toca("aparelho"); rolaEToca("manutencao")
        no("calibrar-gravar").performScrollTo().assertIsNotEnabled()
        rolaEToca("calibrar-mais"); rolaEToca("calibrar-gravar")
        assertEquals(listOf("calibra -11"), central.pedidos)
        poe(Cena.ativo); some("calibrar-gravar"); no("calibrar-porque").assertExists()
    }

    @Test fun trocaDeMaoEspelhaOsBotoes() {
        monta(Cena.ativo)
        fun x(tag: String) = no(tag).getUnclippedBoundsInRoot().left
        assertTrue(x("canal-1-menos") < x("canal-1-mais") && x("canal-1-mais") < x("canal-1-zerar"))
        poe(Cena.ativo.copy(esquerda = false))
        assertTrue(x("canal-1-zerar") < x("canal-1-menos") && x("canal-1-menos") < x("canal-1-mais"))
    }

    @Test fun registroMarcaGraveEPergunta() {
        monta(Cena.registro)
        toca("aba-registro")
        regra.onAllNodesWithTag("linha-grave").assertCountEquals(1)
        regra.onAllNodesWithText("grave", substring = true, useUnmergedTree = true).assertCountEquals(1)
        rolaEToca("apagar-registro"); assertTrue(central.pedidos.isEmpty()); rolaEToca("apagar-registro-sim")
        no("registro-vazio").assertIsDisplayed()
    }

    /** Todo alvo de toque tem 48 dp ou mais, e os do rodapé e dos canais têm 64. Todo botão tem nome falado. */
    @Test fun alvosENomes() = alvos(1f)
    @Test fun alvosENomesComLetraDobrada() = alvos(2f)
    private fun alvos(letra: Float) {
        monta(Cena.primeira, letra)
        for ((nome, t) in Cena.todas) {
            poe(t)
            for (a in Aba.entries) {
                toca("aba-${a.name.lowercase()}")
                val nos = regra.onAllNodes(hasClickAction())
                for (n in nos.fetchSemanticsNodes()) {
                    val tag = n.config.getOrNull(SemanticsProperties.TestTag)
                    val min = with(regra.density) { (if (tag == "aparelho") 48.dp else 64.dp).toPx() } - 1
                    assertTrue("$nome, ${a.nome}, $tag: ${n.size}", n.size.height >= min && n.size.width >= min)
                    val falado = n.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() + n.config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text }
                    assertTrue("$nome, ${a.nome}, $tag sem nome", falado.any { it.isNotBlank() } && n.config.getOrNull(SemanticsActions.OnClick) != null)
                }
            }
        }
    }
}
