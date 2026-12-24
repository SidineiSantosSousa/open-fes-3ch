package br.fes.app.telas

import android.content.res.Configuration
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.TouchInjectionScope
import androidx.compose.ui.test.click
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionContains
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
import br.fes.nucleo.Programas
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
        for (t in listOf(Cena.ativo, Cena.subindo, Cena.saturado, Cena.zero)) { poe(t); assertEquals(antes, no("canal-1-mais").getUnclippedBoundsInRoot()) }
    }

    /* ---- a barra de corrente ---- */

    private fun dp(x: Float) = with(regra.density) { x.dp.toPx() }
    /** Centro da alça, em pontos da barra. */
    private fun TouchInjectionScope.alca(corrente: Int, teto: Int = 5000) = Offset(dp(18f) + (width - dp(36f)) * corrente / teto, height / 2f)
    /** Quanto o dedo anda para mudar tanto de corrente. */
    private fun TouchInjectionScope.anda(corrente: Int) = Offset((width - dp(36f)) * corrente / 5000f, 0f)
    private fun levados(c: Int) = central.pedidos.filter { it.startsWith("leva $c ") }.map { it.substringAfterLast(' ').toInt() }

    @Test fun arrastarAAlcaEscolheACorrente() {
        monta(Cena.ativo)
        no("canal-1-barra").performScrollTo().performTouchInput { down(alca(1250)); repeat(20) { moveBy(anda(50)) }; repeat(4) { moveBy(Offset(0f, dp(12f))) }; repeat(10) { moveBy(anda(50)) }; up() }
        assertEquals("pega 0", central.pedidos.first()); assertEquals("larga 0", central.pedidos.last()); assertEquals(1, central.pedidos.count { it == "pega 0" })
        val v = levados(0); assertEquals("$v", v.sorted(), v)
        val folga = (regra.activity.let { android.view.ViewConfiguration.get(it).scaledTouchSlop } / dp(1f) / 300 * 5000).toInt()       /* o que o dedo anda antes de o Android contar como arrasto */
        assertTrue("o que conta é quanto o dedo andou: $v", v.last() in 1250 + 1500 - folga - 60..1250 + 1500 + 10)
        regra.onAllNodesWithText("até 2", substring = true, useUnmergedTree = true).assertCountEquals(1); no("canal-1-valor").assertContentDescriptionContains("Vai subir até", substring = true)
        /* para baixo, e além do começo da barra */
        poe(Cena.ativo); central.pedidos.clear()
        no("canal-2-barra").performScrollTo().performTouchInput { down(alca(900)); repeat(30) { moveBy(anda(-50)) }; up() }
        assertEquals(0, levados(1).last()); assertEquals("larga 1", central.pedidos.last()); assertTrue(levados(1).all { it in 0..900 })
    }

    /** Só começando na alça, e só arrastando de lado. */
    @Test fun tocarNaBarraNaoMudaNada() {
        monta(Cena.ativo); val barra = no("canal-1-barra").performScrollTo()
        barra.performTouchInput { click(alca(4000)) }; barra.performTouchInput { click(alca(1250)) }; barra.performTouchInput { longClick(alca(1250), 900) }
        barra.performTouchInput { down(alca(4000)); repeat(10) { moveBy(anda(-200)) }; up() }
        barra.performTouchInput { down(alca(100)); repeat(20) { moveBy(anda(200)) }; up() }
        assertEquals(emptyList<String>(), central.pedidos)
        /* o dedo que rola a página pode começar na alça */
        val antes = barra.getUnclippedBoundsInRoot().top
        barra.performTouchInput { down(alca(1250)); repeat(20) { moveBy(Offset(1f, -dp(8f))) }; up() }; regra.waitForIdle()
        assertTrue("não rolou", barra.getUnclippedBoundsInRoot().top < antes - 60.dp); assertEquals(emptyList<String>(), central.pedidos)
        /* também meio torto e depressa: 30 graus a 500 dp/s, 15 graus a 2000 dp/s */
        for ((dx, dy, n) in listOf(Triple(4f, 7f, 20), Triple(8.3f, 31f, 5))) for (sinal in listOf(1, -1)) {
            barra.performScrollTo(); val topo = barra.getUnclippedBoundsInRoot().top
            barra.performTouchInput { down(alca(1250)); repeat(n) { moveBy(Offset(sinal * dp(dx), -dp(dy))) }; up() }; regra.waitForIdle()
            assertTrue("não rolou com $dx, $dy", barra.getUnclippedBoundsInRoot().top < topo - 60.dp); assertEquals("$dx, $dy", emptyList<String>(), central.pedidos)
        }
        /* outro dedo, que não começou na alça, não assume a barra */
        barra.performScrollTo().performTouchInput { down(1, alca(1250)); down(2, alca(4000)); up(1); repeat(10) { moveBy(2, anda(-100)) }; up(2) }; assertEquals(emptyList<String>(), central.pedidos)
    }

    /** Toque perdido, barra que o app tirou da mão, "Parar todos" com outro dedo, canal que sumiu da tela. */
    @Test fun barraQueSaiDaMao() {
        monta(Cena.ativo); no("canal-1-barra").performScrollTo().performTouchInput { down(alca(1250)); repeat(10) { moveBy(anda(50)) }; cancel() }
        assertEquals("desiste 0", central.pedidos.last()); assertTrue("larga 0" !in central.pedidos)
        poe(Cena.ativo); central.pedidos.clear(); central.segura = false
        no("canal-1-barra").performTouchInput { down(alca(1250)); repeat(10) { moveBy(anda(50)) }; up() }
        assertEquals("depois do não, o dedo não manda mais nada", 1, levados(0).size); assertEquals(2, central.pedidos.size)
        central.segura = true; poe(Cena.ativo); central.pedidos.clear()
        val b = no("canal-1-barra").fetchSemanticsNode().boundsInRoot; val p = no("parar").fetchSemanticsNode().boundsInRoot.center
        val x = b.left + dp(18f) + (b.width - dp(36f)) * 1250 / 5000
        regra.onRoot().performTouchInput { down(0, Offset(x, b.center.y)); repeat(8) { moveBy(0, Offset(dp(6f), 0f)) }; down(1, p); advanceEventTime(60); up(1); repeat(3) { moveBy(0, Offset(dp(6f), 0f)) }; up(0) }
        assertTrue("${central.pedidos}", "parar" in central.pedidos && "pega 0" in central.pedidos)
        poe(Cena.ativo); central.pedidos.clear()
        no("canal-1-barra").performTouchInput { down(alca(1250)); repeat(10) { moveBy(anda(50)) } }; poe(Cena.falha); some("canal-1-barra"); assertEquals("desiste 0", central.pedidos.last())
    }

    /** Parado, armado ou parando a barra não anda; no limite de tensão e na rampa final ela ainda desce, e quem decide é o [br.fes.nucleo.Controle]. */
    @Test fun barraSoAndaQuandoVale() {
        monta(Cena.armado)
        for ((t, vale) in listOf(Cena.parado to false, Cena.armado to false, Cena.parando to false, Cena.conferindo to false, Cena.saturado to true, Cena.terminando to true, Cena.zero to true, Cena.toquePronto to true)) {
            poe(t); central.pedidos.clear(); val c = t.vista.corrente[0]
            no("canal-1-barra").performScrollTo().performTouchInput { down(alca(c)); repeat(10) { moveBy(anda(60)) }; up() }
            assertEquals("$c, ${t.vista.fase}", vale, levados(0).isNotEmpty()); assertEquals(vale, "larga 0" in central.pedidos)
        }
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
        val folga = no("avisos").getUnclippedBoundsInRoot().top - no("canal-1-mais").getUnclippedBoundsInRoot().bottom; assertTrue("sobra só $folga", folga >= 12.dp)      /* a barra de cima muda de altura de um celular para outro */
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
        no("canal-1-porque").assertTextContains("Canal 1: a saída chegou ao limite de tensão. Para tentar subir de novo, baixe um pouco antes. Na barra, depois de baixar, tire o dedo e pegue a alça outra vez.")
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

    /** Ligado sem corrente não é "Estimulando", e abaixo de 7 mA o silêncio do aparelho não quer dizer eletrodo preso. Nada disso tira o "+" do lugar. */
    @Test fun ligadoEmZero() {
        fun com(corrente: Int) = br.fes.app.telas.tela(vista(estado(Fase.ATIVO, resta = 1800, canais = listOf(canal(corrente, corrente, ligado = true), canal(), canal())), pronta.ajustes))
        monta(Cena.zero); no("estado").assertTextContains("Ligado, em zero"); some("pouco-para-saber"); val mais = no("canal-1-mais").getUnclippedBoundsInRoot()
        poe(com(100)); no("estado").assertTextContains("Estimulando"); no("canal-1-estado").assertTextContains("Contraindo"); no("pouco-para-saber").assertExists(); assertEquals(mais, no("canal-1-mais").getUnclippedBoundsInRoot())
        poe(com(700)); no("estado").assertTextContains("Estimulando"); some("pouco-para-saber"); assertEquals(mais, no("canal-1-mais").getUnclippedBoundsInRoot())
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

    /** Os pulsos seguem a etapa escolhida e o botão abre o estudo certo. Durante a sessão ele some: sair do app esconderia o Parar todos. */
    @Test fun pulsosEEstudo() {
        val abertos = mutableListOf<String>(); central = FakeCentral(Cena.parado)
        regra.setContent { CompositionLocalProvider(LocalUriHandler provides object : UriHandler { override fun openUri(uri: String) { abertos += uri } }) { Montado(central) } }
        toca("aba-programas"); rolaEToca("programa-knutson16"); no("pulsos").performScrollTo().assertTextContains("20 s de descanso", substring = true)
        rolaEToca("etapa-1"); no("pulsos").assertTextContains("10 s de descanso", substring = true); rolaEToca("abrir-estudo"); assertEquals(listOf(Programas.de("knutson16").link), abertos)
        no("palavras").performScrollTo().assertTextContains("Flexores", substring = true); poe(Cena.ativo); no("pulsos").assertExists(); some("abrir-estudo")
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
        /* na falha o conselho é deixar a parada apertada: nada na tela pede para soltar. Reconhecida, pede, menos quando os 12 V têm de sair antes */
        for ((n, fase, pede) in listOf(Triple(24, Fase.FALHA, false), Triple(28, Fase.FALHA, false), Triple(48, Fase.FALHA, false), Triple(41, Fase.ESPERA, false), Triple(48, Fase.ESPERA, true))) {
            poe(tela(vista(estado(fase, n, 1, testeFeito = false, parada = true)))); no("parada-apertada").assertExists()
            for (t in listOf("Solte o botão", "Solte para continuar")) regra.onAllNodesWithText(t, substring = true).assertCountEquals(if (pede) 1 else 0)
        }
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

    /** Por toque: um botão por movimento. Contraindo, o mesmo botão solta; no descanso, fica apagado e conta os segundos. */
    @Test fun umBotaoPorMovimento() {
        monta(Cena.toquePronto)
        some("acao"); no("botao-1").assertIsEnabled().assertContentDescriptionContains("Canal 1"); no("botao-2").assertIsEnabled(); some("botao-3")
        no("estado").assertTextContains("Esperando seu toque")
        for (c in 1..2) { no("canal-$c-mais").assertIsNotEnabled(); no("canal-$c-menos").assertIsEnabled() }
        Thread.sleep(800); toca("botao-2"); assertEquals(listOf("contrai 1"), central.pedidos)
        poe(Cena.toqueContraindo)
        no("botao-1").assertIsEnabled().assertContentDescriptionContains("Soltar: Canal 1"); no("canal-1-mais").assertIsEnabled(); no("canal-2-mais").assertIsNotEnabled()
        Thread.sleep(800); toca("botao-1"); assertEquals(listOf("contrai 1", "solta"), central.pedidos)
        poe(Cena.toqueDescanso)
        no("botao-1").assertIsNotEnabled().assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Descanso, 8 segundos")); no("botao-2").assertIsEnabled()
        no("estado").assertTextContains("Esperando seu toque")
        val t = Cena.toqueDescanso; val e = t.vista.estado!!
        poe(t.copy(vista = t.vista.copy(estado = e.copy(canais = e.canais.mapIndexed { i, x -> x.copy(faltaS = if (i == 0) 1 else 5) }))))
        no("estado").assertTextContains("Descanso"); no("botao-2").assertIsNotEnabled(); no("botao-1").assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Descanso, 1 segundo"))
        poe(Cena.toqueDescanso); no("por-toque").performScrollTo().assertTextContains("A corrente só sobe durante a contração.", substring = true)
        toca("parar"); assertEquals("parar", central.pedidos.last())
    }

    /** O segundo de dois toques seguidos não solta o que o primeiro começou. */
    @Test fun toqueDuploNaoSolta() {
        monta(Cena.toquePronto); Thread.sleep(800); toca("botao-1")
        poe(Cena.toqueContraindo); toca("botao-1"); assertEquals("cedo demais", listOf("contrai 0"), central.pedidos)
        Thread.sleep(800); toca("botao-1"); assertEquals(listOf("contrai 0", "solta"), central.pedidos)
    }

    /** Contrair, descansar e ficar pronto não mexe em nenhum botão, em tela pequena e com letra grande. */
    @Test fun toqueNaoMexeNosBotoes() = toqueSemMexer(411.dp, 914.dp, 1f)
    @Test fun toqueNaoMexeNosBotoesEmTelaPequena() = toqueSemMexer(360.dp, 640.dp, 1.3f)
    private fun toqueSemMexer(largura: Dp, altura: Dp, letra: Float) {
        central = FakeCentral(Cena.toquePronto)
        regra.setContent { DeviceConfigurationOverride(DeviceConfigurationOverride.ForcedSize(DpSize(largura, altura))) { Montado(central, letra) } }
        val onde = { listOf("botao-1", "botao-2", "parar", "canal-1-mais", "canal-2-mais").map { no(it).getUnclippedBoundsInRoot() } }
        val antes = onde()
        for ((nome, t) in listOf("contraindo" to Cena.toqueContraindo, "descanso" to Cena.toqueDescanso, "pronto" to Cena.toquePronto)) { poe(t); assertEquals(nome, antes, onde()) }
    }

    @Test fun trocaDoModoFicaMarcada() {
        monta(Cena.livre); toca("aba-ajustar")
        rolaEToca("modo-toque"); assertTrue(central.tela.value.escolha!!.ajustes.porToque); no("modo-toque").assertIsSelected()
        no("modo-mudou").assertTextContains("No estudo: o ciclo se repetia sozinho.", substring = true)
        rolaEToca("canal-2-botao-2"); assertEquals(1, central.tela.value.escolha!!.ajustes.canais[1].botao)
        rolaEToca("modo-ciclo"); some("modo-mudou"); some("canal-2-botao-2")
        poe(Cena.parado); some("modo-toque"); no("modo").performScrollTo().assertTextContains("O ciclo se repete sozinho.")
    }

    /** Cada programa de estudo mostra onde vão os eletrodos: no desenho e em palavras, para a mão direita e para a esquerda. */
    @Test fun eletrodosDeCadaPrograma() {
        monta(Cena.semConexao.copy(escolha = null)); toca("aba-programas")
        for (p in Programas.todos) {
            rolaEToca("programa-${p.codigo}")
            val e = p.eletrodos
            if (e == null) { some("eletrodos"); assertTrue("${p.codigo} sem desenho", p.livre) }
            else {
                no("eletrodos").assertExists(); no("eletrodos-mao").performScrollTo().assertTextContains("Eletrodos na mão direita")
                for (c in e.pontos.map { it.canal }.distinct()) no("lugares-$c").performScrollTo().assertIsDisplayed().assertTextContains("Canal $c")
                no("eletrodos-precisao").performScrollTo().assertTextContains(e.precisao.texto, substring = true)
                rolaEToca("eletrodos-troca"); no("eletrodos-mao").assertTextContains("Eletrodos na mão esquerda")
            }
            rolaEToca("programa-${p.codigo}")
        }
        poe(Cena.semConexao.copy(escolha = null, esquerda = false)); rolaEToca("programa-stowe"); no("eletrodos-mao").performScrollTo().assertTextContains("Eletrodos na mão esquerda")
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
