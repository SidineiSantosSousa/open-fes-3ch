package br.fes.app.telas

import android.content.res.Configuration
import android.os.ParcelFileDescriptor
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.DeviceConfigurationOverride
import androidx.compose.ui.test.ForcedSize
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import br.fes.app.Modo
import br.fes.app.Pessoa
import br.fes.app.Tela
import br.fes.app.avisoDe
import br.fes.nucleo.Evento
import br.fes.nucleo.Fase
import br.fes.nucleo.FaseLeitura
import br.fes.nucleo.Fim
import br.fes.nucleo.Ordem
import br.fes.nucleo.Pedido
import br.fes.nucleo.Ponto
import br.fes.nucleo.Qualidade
import br.fes.nucleo.Resultado
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TestWatcher
import org.junit.runner.Description
import org.junit.runner.RunWith

/** A leitura do músculo nas telas: a folha em que se aprende e a sessão pelo esforço. */
@RunWith(AndroidJUnit4::class)
class MusculoTeste {
    @get:Rule(order = 0) val gira = object : TestWatcher() {
        /* como no DeitadoTeste, mas só nos testes que pedem */
        override fun starting(d: Description) { if (d.methodName.endsWith("Deitada")) manda(if ("Pequena" in d.methodName) "wm size 1680x945" else "wm size 2400x1080") }
        override fun finished(d: Description) { if (d.methodName.endsWith("Deitada")) manda("wm size reset") }
        private fun manda(c: String) = ParcelFileDescriptor.AutoCloseInputStream(InstrumentationRegistry.getInstrumentation().uiAutomation.executeShellCommand(c)).use { it.readBytes() }
    }
    @get:Rule(order = 1) val regra = createAndroidComposeRule<ComponentActivity>()
    private lateinit var central: FakeCentral

    private fun monta(t: Tela, letra: Float = 1f, largura: Dp? = null, altura: Dp = 0.dp) {
        central = FakeCentral(t)
        regra.setContent { if (largura == null) Montado(central, letra) else DeviceConfigurationOverride(DeviceConfigurationOverride.ForcedSize(DpSize(largura, altura))) { Montado(central, letra) } }
    }
    private fun poe(t: Tela) { central.tela.value = t; regra.waitForIdle() }
    private fun no(tag: String) = regra.onNodeWithTag(tag)
    private fun toca(tag: String) = no(tag).performClick()
    private fun rolaEToca(tag: String) = no(tag).performScrollTo().performClick()
    private fun some(tag: String) = regra.onAllNodesWithTag(tag).assertCountEquals(0)
    private fun estadoDe(tag: String, s: String) = no(tag).assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, s))
    private fun regiao(tag: String, m: LiveRegionMode) = no(tag).assert(SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, m))
    private fun inteiro(tag: String, onde: String = "") { val n = no(tag).assertIsDisplayed().fetchSemanticsNode(); assertEquals("$tag cortado $onde", n.size.height.toFloat(), n.boundsInRoot.height, 1f) }
    private fun abreFolha() { toca("aba-sessao"); rolaEToca("aprender-sinal") }
    private val doMovimento = listOf("aprender-1", "experimentar-1", "mais-facil-1", "mais-dificil-1", "aprender-2", "experimentar-2", "mais-facil-2", "mais-dificil-2")

    /** A placa sem leitor não mostra nada da leitura, mesmo com pessoas e pontos guardados no celular. */
    @Test fun semLeitorNadaAparece() {
        val gente = listOf(Pessoa("Pessoa A", mapOf("ramirez/1+2" to pontoDeAbrir, "livre/1" to pontoDeAbrir, "livre/2" to pontoDeAbrir.copy(canal = 1))))
        monta(Cena.primeira)
        for ((nome, t) in Cena.todas - Cena.doMusculo.keys) {
            poe(t.copy(pessoas = gente, pessoa = "Pessoa A"))
            for (a in Aba.entries) { toca("aba-${a.name.lowercase()}"); for (tag in listOf("leitura", "aprender-sinal", "leitura-so-por-toque", "painel", "ajuste-do-ponto", "mais-facil-1", "visor")) regra.onAllNodesWithTag(tag).fetchSemanticsNodes().let { assertTrue("$nome, ${a.nome}: $tag", it.isEmpty()) } }
            toca("aparelho"); some("demo-forca-1"); toca("aparelho")
        }
        poe(Cena.toquePronto.copy(pessoas = gente, pessoa = "Pessoa A")); no("botao-1").assertContentDescriptionEquals("Canal 1"); estadoDe("botao-1", "Pronto"); Thread.sleep(800); toca("botao-1"); assertEquals("contrai 0", central.pedidos.last())
    }

    @Test fun aprenderPassoAPasso() {
        monta(Cena.musculoArmado); no("leitura-quem").performScrollTo().assertTextEquals("Pessoa A. Aprendido: Abrir. Falta: Pegar."); some("leitura-antiga"); some("painel")
        abreFolha(); some("aprender-porque"); no("visor").assertContentDescriptionContains("Pronto para aprender.", substring = true); regiao("visor", LiveRegionMode.Polite)
        no("movimento-1-ponto").performScrollTo().assertTextEquals("Canal lido: 1. Ponto em 18,4\u00A0µV, entre 6,4\u00A0µV no repouso e 52,3\u00A0µV no esforço."); no("movimento-1-idade").assertTextContains("Aprendido hoje", substring = true); no("movimento-2-idade").assertTextEquals("Ainda não aprendido.")
        no("experimentar-2").assertIsNotEnabled(); no("mais-facil-2").assertIsNotEnabled(); rolaEToca("aprender-2"); rolaEToca("aprender-1"); assertEquals(listOf("ensina 1", "ensina 0"), central.pedidos); central.pedidos.clear()
        /* cada fase, com a ordem, os segundos e o número que diz o mesmo que a barra */
        poe(Cena.aprendendoEspere); toca("cancelar"); assertEquals("cedo demais", emptyList<String>(), central.pedidos)
        no("visor").assertIsDisplayed().assertContentDescriptionEquals("Espere"); regiao("visor", LiveRegionMode.Assertive); some("segundos"); no("sinal").assertTextEquals(""); no("visor-movimento").assertTextEquals("Aprendendo: Abrir")
        poe(Cena.aprendendoRelaxe); no("visor").assertContentDescriptionEquals("Relaxe"); no("segundos").assertContentDescriptionEquals("Faltam 5 segundos"); no("sinal").assertTextEquals("5,8\u00A0µV")
        poe(Cena.aprendendoForca); no("visor").assertContentDescriptionEquals("Faça força, esforço 2 de 3"); no("segundos").assertContentDescriptionEquals("Faltam 4 segundos"); no("sinal").assertTextEquals("48,7\u00A0µV")
        poe(Cena.aprendendoSolta); no("visor").assertContentDescriptionEquals("Relaxe até o sinal baixar"); some("segundos")
        /* lendo, só se cancela ou se para tudo */
        for (b in doMovimento + listOf("trocar-pessoa", "janela-5", "janela-10", "apagar-pessoa")) no(b).performScrollTo().assertIsNotEnabled(); no("pessoa-porque").assertTextEquals("Espere a leitura acabar, ou cancele."); no("acao").assertIsNotEnabled().assertTextContains(LENDO); no("parar").assertIsEnabled()
        Thread.sleep(800); rolaEToca("cancelar"); assertEquals(listOf("cancela"), central.pedidos); poe(Cena.aprendendoSolta.let { it.copy(vista = it.vista.copy(janela = it.vista.janela!!.copy(fechando = true))) }); no("cancelar").assertIsNotEnabled()
        /* o resultado é lido, e nada recomeça sem outro toque */
        no("experimentar-1").performScrollTo(); poe(Cena.aprendeu); toca("experimentar-1"); assertEquals("cedo demais", 1, central.pedidos.size); Thread.sleep(800); toca("experimentar-1"); assertEquals("experimenta 0", central.pedidos.last())
        no("visor").assertContentDescriptionEquals("Aprendi. O esforço deu 8,2 vezes o repouso. Canal lido: 1."); regiao("visor", LiveRegionMode.Polite); some("cancelar")
        poe(Cena.experimentando); no("visor").assertContentDescriptionEquals("Faça força"); no("visor-movimento").assertTextEquals("Experimentando: Abrir"); no("sinal").assertTextEquals("109% do ponto")
        poe(Cena.naoAprendeu); no("visor").assertContentDescriptionEquals("Não aprendi. Canal 1: interferência demais, ou eletrodo solto. Canal 2: o sinal passou do que a placa consegue ler. Pare tudo, confira os três eletrodos do canal e tente de novo.")
        toca("parar"); assertEquals("parar", central.pedidos.last())
    }

    /** A folha abre sempre. Fora de armado, os botões de aprender ficam apagados e ela diz o que falta. */
    @Test fun foraDeArmadoAFolhaExplica() {
        monta(Cena.musculoSemPessoa); no("leitura-quem").performScrollTo().assertTextContains("Nenhuma pessoa escolhida.", substring = true); abreFolha()
        for ((t, diz) in listOf(Cena.musculoSemPessoa to "Escolha a pessoa.", Cena.musculoArmado.copy(pessoa = null) to "Escolha a pessoa.", Cena.musculoParado to "Arme a sessão para aprender.", Cena.esforcoToque to "Com o estímulo ligado não dá para aprender.",
            Cena.musculoParado.copy(vista = Cena.musculoParado.vista.copy(atual = false, ligacao = br.fes.nucleo.Ligacao.DESLIGADA), modo = Modo.NENHUM) to "Arme a sessão para aprender.")) {
            poe(t); no("aprender-porque").performScrollTo().assertTextEquals(diz); no("visor").assertContentDescriptionContains(diz, substring = true); for (b in 1..2) for (q in listOf("aprender", "experimentar")) no("$q-$b").assertIsNotEnabled()
        }
        /* em sessão, o ajuste do ponto continua valendo, e o tempo também */
        poe(Cena.esforcoToque); rolaEToca("mais-facil-1"); rolaEToca("mais-dificil-1"); rolaEToca("janela-20"); assertEquals(listOf("maisFacil 0", "maisDificil 0", "mudaJanela 20"), central.pedidos); no("janela-20").assertIsSelected(); no("janela-5").assertIsNotSelected()
        no("trocar-pessoa").assertIsNotEnabled(); no("apagar-pessoa").performScrollTo().assertIsNotEnabled(); no("pessoa-porque").assertTextContains("Durante a sessão a pessoa não muda.", substring = true)
        /* outra placa, ou outro programa: a folha não existe mais */
        poe(Cena.toquePronto); some("visor"); no("aba-sessao").assertIsSelected(); poe(Cena.musculoSemToque); some("visor"); no("leitura-so-por-toque").performScrollTo().assertIsDisplayed()
    }

    @Test fun pessoas() {
        monta(Cena.musculoSemPessoa.copy(pessoas = emptyList())); abreFolha(); some("outra-pessoa"); some("janela-5"); some("apagar-pessoa")
        regra.onNodeWithText("Um apelido basta. Fica só neste celular.").performScrollTo().assertIsDisplayed(); no("criar-pessoa").assertIsNotEnabled()
        no("apelido").performScrollTo().performTextReplacement("x".repeat(25)); rolaEToca("criar-pessoa"); no("apelido-erro").assertTextEquals("O apelido vai até 24 letras."); assertEquals(emptyList<String>(), central.pedidos)
        no("apelido").performTextReplacement(" Pessoa  A "); some("apelido-erro"); no("parar").assertIsDisplayed(); rolaEToca("criar-pessoa"); no("pessoa").assertTextEquals("Pessoa A"); some("apelido")
        rolaEToca("trocar-pessoa"); no("pessoa-1").assertIsSelected(); rolaEToca("outra-pessoa"); no("apelido").performScrollTo().performTextReplacement("pessoa a"); rolaEToca("criar-pessoa"); no("apelido-erro").assertTextEquals("Já há uma pessoa com esse apelido.")
        rolaEToca("apelido-desiste"); some("apelido"); rolaEToca("outra-pessoa"); no("apelido").performScrollTo().performTextReplacement("Pessoa B"); rolaEToca("criar-pessoa"); no("pessoa").assertTextEquals("Pessoa B")
        rolaEToca("trocar-pessoa"); rolaEToca("pessoa-1"); no("pessoa").assertTextEquals("Pessoa A"); assertEquals(listOf("novaPessoa", "novaPessoa", "escolhePessoa Pessoa A"), central.pedidos)
        /* apagar pede dois toques, e a pergunta de uma pessoa não vale para outra */
        rolaEToca("apagar-pessoa"); assertEquals(3, central.pedidos.size); poe(central.tela.value.copy(pessoa = "Pessoa B")); some("apagar-pessoa-sim"); poe(central.tela.value.copy(pessoa = "Pessoa A")); rolaEToca("apagar-pessoa"); rolaEToca("apagar-pessoa-nao")
        /* a pergunta aparece inteira sem rolar, e o segundo de dois toques seguidos não apaga */
        rolaEToca("apagar-pessoa"); for (tag in listOf("apagar-pessoa-sim", "apagar-pessoa-nao")) inteiro(tag)
        toca("apagar-pessoa-sim"); assertEquals("cedo demais", 3, central.pedidos.size); rolaEToca("apagar-pessoa"); no("apagar-pessoa-sim").assertIsDisplayed(); Thread.sleep(800); toca("apagar-pessoa-sim")
        assertEquals("apagaPessoa Pessoa A", central.pedidos.last()); no("pessoa-1").performScrollTo().assertTextContains("Pessoa B"); some("pessoa")
        poe(central.tela.value.copy(pessoas = List(8) { Pessoa("Pessoa ${it + 1}") })); no("pessoa-8").performScrollTo().assertIsDisplayed(); no("outra-pessoa").performScrollTo().assertIsNotEnabled()
    }

    /** Por esforço, um toque abre a janela e outro desiste dela. O que não tem ponto contrai na hora e diz isso. */
    @Test fun sessaoPeloEsforco() {
        monta(Cena.esforcoToque); no("painel").assertIsDisplayed(); no("jeito-toque").assertIsSelected(); no("jeito-esforco").assertIsNotSelected(); no("estado").assertTextContains(ESPERANDO)
        Thread.sleep(800); toca("botao-1"); toca("jeito-esforco"); toca("botao-1"); toca("botao-2"); assertEquals(listOf("contrai 0", "porEsforco true", "escuta 0", "contrai 1"), central.pedidos); central.pedidos.clear()
        no("jeito-esforco").assertIsSelected(); no("botao-1").assertContentDescriptionEquals("Abrir, pelo esforço"); estadoDe("botao-1", "Pronto"); no("botao-2").assertContentDescriptionEquals("Pegar"); estadoDe("botao-2", "Por toque")
        no("visor-sessao").assertContentDescriptionEquals("Toque no movimento, relaxe e espere \"Faça força\". O botão que diz \"Por toque\" contrai na hora."); regiao("visor-sessao", LiveRegionMode.Polite)
        poe(Cena.escutandoEspere); toca("botao-1"); assertEquals("o segundo de dois toques", emptyList<String>(), central.pedidos); no("visor-sessao").assertContentDescriptionEquals("Espere"); regiao("visor-sessao", LiveRegionMode.Assertive); no("estado").assertTextContains(LENDO)
        poe(Cena.escutandoRelaxe); no("visor-sessao").assertContentDescriptionEquals("Relaxe"); some("segundos"); no("sinal").assertTextEquals("52% do ponto")
        poe(Cena.escutandoForca); no("visor-sessao").assertContentDescriptionEquals("Faça força"); no("segundos").assertContentDescriptionEquals("Faltam 4 segundos"); no("sinal").assertTextEquals("70% do ponto")
        no("botao-1").assertIsEnabled().assertContentDescriptionEquals("Cancelar: Abrir"); estadoDe("botao-1", "Escutando"); no("botao-2").assertIsNotEnabled(); estadoDe("botao-2", "Espere"); no("mais-facil-1").performScrollTo().assertIsNotEnabled(); no("parar").assertIsEnabled()
        Thread.sleep(800); toca("botao-1"); assertEquals(listOf("cancela"), central.pedidos); poe(Cena.escutandoForca.let { it.copy(vista = it.vista.copy(janela = it.vista.janela!!.copy(fechando = true), leitura = null)) }); no("botao-1").assertIsNotEnabled(); central.pedidos.clear()
        /* o esforço soltou a contração, e não um toque: quem ia tocar em "Cancelar" solta na hora */
        poe(Cena.esforcoContraindo); toca("botao-1"); assertEquals(listOf("solta"), central.pedidos); no("visor-sessao").assertContentDescriptionEquals("Esforço percebido. Pode soltar a força."); no("botao-1").assertContentDescriptionEquals("Soltar: Abrir")
        /* a que um toque começou continua com a guarda contra o toque duplo */
        central.pedidos.clear(); poe(Cena.esforcoPronto); poe(Cena.esforcoContraindo.let { it.copy(vista = it.vista.copy(desfecho = null), recado = null) }); toca("botao-1"); assertEquals("o segundo de dois toques", emptyList<String>(), central.pedidos); Thread.sleep(800); toca("botao-1"); assertEquals(listOf("solta"), central.pedidos)
        poe(Cena.esforcoTempo); no("visor-sessao").assertContentDescriptionEquals("O tempo acabou. O sinal chegou a 70% do ponto. Toque para tentar de novo. Se preferir, use \"Mais fácil\", ou aprenda de novo."); rolaEToca("mais-facil-1"); assertEquals("maisFacil 0", central.pedidos.last())
        toca("jeito-toque"); assertEquals("porEsforco false", central.pedidos.last()); Thread.sleep(800); toca("botao-1"); assertEquals("contrai 0", central.pedidos.last())
    }

    /** Dois toques seguidos em "Mais fácil" andam um passo só. O outro botão tem a sua conta. */
    @Test fun ajusteDeUmPassoPorVez() {
        monta(Cena.esforcoToque); rolaEToca("mais-facil-1"); toca("mais-facil-1"); toca("mais-dificil-1"); toca("mais-dificil-1"); assertEquals(listOf("maisFacil 0", "maisDificil 0"), central.pedidos); Thread.sleep(800); toca("mais-facil-1"); assertEquals(3, central.pedidos.size)
    }

    /** Um aviso aberto não esconde a ordem do momento, nem o resultado que chega depois dele. */
    @Test fun oAvisoNaoEscondeAOrdem() {
        val aviso = Cena.avisado.aviso!!; monta(Cena.esforcoPronto.copy(aviso = aviso), 1f, 411.dp, 914.dp); no("aviso").assertIsDisplayed(); some("visor-sessao")
        for ((t, diz) in listOf(Cena.escutandoEspere to "Espere", Cena.escutandoRelaxe to "Relaxe", Cena.escutandoForca to "Faça força")) { poe(t.copy(aviso = aviso)); no("visor-sessao").assertIsDisplayed().assertContentDescriptionEquals(diz); regiao("visor-sessao", LiveRegionMode.Assertive); no("aviso").assertIsDisplayed() }
        poe(Cena.esforcoTempo.copy(aviso = aviso)); no("visor-sessao").assertIsDisplayed().assertContentDescriptionContains("O tempo acabou.", substring = true); no("aviso").assertIsDisplayed()
        /* o aviso que chega depois do recado toma o lugar dele */
        poe(Cena.esforcoTempo.copy(aviso = aviso.copy(titulo = "Canal 1: eletrodo solto"))); some("visor-sessao")
    }

    @Test fun oBotaoDoAvisoApareceInteiro() = avisoInteiro(411.dp, 914.dp, 1f, longos = true)
    @Test fun oBotaoDoAvisoApareceInteiroComLetraMaior() = avisoInteiro(411.dp, 914.dp, 1.2f)
    @Test fun oBotaoDoAvisoApareceInteiroComOPainelNoConteudo() = avisoInteiro(411.dp, 914.dp, 1.3f, longos = true)
    @Test fun oBotaoDoAvisoApareceInteiroEmTelaEstreita() = avisoInteiro(360.dp, 800.dp, 1f)
    @Test fun oBotaoDoAvisoApareceInteiroEmTelaEstreitaComLetraMaior() = avisoInteiro(360.dp, 800.dp, 1.15f)
    /** O "Entendi" cabe inteiro junto com a ordem do momento, e do conteúdo sobra ao menos a linha do nome do programa. Com [longos], vale até para os avisos mais compridos de uma sessão. Sem ele, para o de eletrodo solto e, sem ordem na tela, para o de recusa: os outros rolam por dentro. */
    private fun avisoInteiro(largura: Dp, altura: Dp, letra: Float, longos: Boolean = false) {
        val solto = avisoDe(Evento.Soltou(1))!!; val recusa = avisoDe(Evento.Negada(Ordem.ESCUTAR, Resultado.DESCANSO, 0, null))!!
        val compridos = listOf(Ordem.CONTRAIR, Ordem.SOLTAR, Ordem.CORRENTE, Ordem.ESCUTAR, Ordem.CANCELAR).flatMap { o -> Resultado.entries.map { Evento.Negada(o, it, 0, 0) } + Evento.SemResposta(o) }.mapNotNull(::avisoDe).sortedByDescending { it.texto.length }.take(4) + avisoDe(Evento.Saturou(0))!!
        val momentos = listOf("pronto" to Cena.esforcoPronto, "espere" to Cena.escutandoEspere, "força" to Cena.escutandoForca, "tempo" to Cena.esforcoTempo)
        monta(Cena.esforcoPronto, letra, largura, altura)
        for (a in listOf(solto, recusa) + if (longos) compridos else emptyList()) for ((nome, t) in if (longos || a === solto) momentos else momentos.take(1)) {
            poe(t.copy(aviso = a)); inteiro("fecha-aviso", "em $nome: ${a.titulo}"); if (nome != "pronto") inteiro("visor-sessao", "em $nome: ${a.titulo}")
            val c = no("conteudo").getUnclippedBoundsInRoot(); assertTrue("$nome, ${a.titulo}: sobra $c", c.bottom - c.top >= 32.dp)
        }
    }

    /** Um pedido que se perde não deixa recado, mas acende os mesmos botões. O toque que já vinha não vale. */
    @Test fun pedidoPerdidoTambemSeguraOToque() {
        monta(Cena.aprendendoEspere); toca("acao"); no("visor").assertIsDisplayed(); poe(Cena.musculoArmado); toca("acao"); rolaEToca("aprender-1"); assertEquals("cedo demais", emptyList<String>(), central.pedidos)
        Thread.sleep(800); toca("aprender-1"); toca("acao"); assertEquals(listOf("ensina 0", "iniciar"), central.pedidos)
    }

    /** Com o app aberto à meia-noite, "hoje" vira data, e aparece o conselho de aprender de novo. */
    @Test fun aMeiaNoiteHojeViraData() {
        var hora = pontoDeAbrir.quando; central = FakeCentral(Cena.musculoArmado); regra.setContent { CompositionLocalProvider(LocalHora provides { hora }) { Montado(central) } }
        some("leitura-antiga"); abreFolha(); no("movimento-1-idade").performScrollTo().assertTextContains("Aprendido hoje", substring = true); hora += 24 * 3_600_000L; regra.mainClock.advanceTimeBy(61_000); regra.waitForIdle()
        no("movimento-1-idade").assertTextContains("Aprendido em", substring = true); rolaEToca("voltar"); no("leitura-antiga").performScrollTo().assertIsDisplayed()
    }

    /** O outro movimento contraindo por toque: a janela espera por ele, e o toque comum não. */
    @Test fun oLeitorEsperaOsOutrosCanais() {
        val e = Cena.esforcoPronto.vista.estado!!; fun com(i: Int) = e.copy(canais = e.canais.mapIndexed { k, x -> if (k == i) x.copy(agora = 900, noTempoLigado = true, faltaS = 14) else x })
        monta(Cena.esforcoPronto.copy(vista = Cena.esforcoPronto.vista.copy(estado = com(2)))); no("botao-1").assertIsNotEnabled(); estadoDe("botao-1", "Espere"); no("botao-2").assertContentDescriptionEquals("Soltar: Pegar").assertIsEnabled()
        poe(Cena.esforcoToque.copy(vista = Cena.esforcoToque.vista.copy(estado = com(2)))); no("botao-1").assertIsEnabled(); estadoDe("botao-1", "Pronto")
    }

    /** Sem nada aprendido, a sessão da placa com leitor é a mesma de antes. */
    @Test fun semPontoNaoHaEscolha() {
        monta(Cena.esforcoToque.copy(pessoa = "Pessoa B")); some("painel"); some("ajuste-do-ponto"); no("leitura-quem").performScrollTo().assertTextContains("Nada aprendido neste programa.", substring = true); no("botao-1").assertContentDescriptionEquals("Abrir")
        val ontem = pessoaA.copy(pontos = pessoaA.pontos.mapValues { it.value.copy(quando = it.value.quando - 40 * 3_600_000L) }); poe(Cena.musculoParado.copy(pessoas = listOf(ontem))); no("leitura-antiga").performScrollTo().assertTextEquals("O sinal muda de um dia para o outro: aprenda de novo antes de usar.")
    }

    /** O aprendizado continua com outra aba aberta, e o botão de ação leva de volta a ele. */
    @Test fun lendoComOutraTelaAberta() {
        monta(Cena.aprendendoForca); no("acao").assertTextContains("Ver a leitura"); toca("acao"); no("visor").assertIsDisplayed(); no("acao").assertTextContains(LENDO).assertIsNotEnabled()
        rolaEToca("voltar"); toca("aba-programas"); assertEquals("voltar não cancela", emptyList<String>(), central.pedidos); no("acao").assertTextContains("Ver a leitura")
        /* a leitura acaba bem na hora do toque: ele não pode iniciar o estímulo */
        poe(Cena.aprendeu); toca("acao"); assertEquals(emptyList<String>(), central.pedidos); no("acao").assertTextContains("Iniciar estímulo"); Thread.sleep(800); toca("acao"); assertEquals(listOf("iniciar"), central.pedidos)
    }

    /** A folha rola sozinha até a ordem do momento, também em tela baixa. */
    @Test fun aOrdemApareceMesmoRolando() {
        monta(Cena.musculoArmado, 1f, 360.dp, 640.dp); abreFolha(); no("aprender-2").performScrollTo(); poe(Cena.aprendendoRelaxe)
        for (tag in listOf("visor", "segundos", "cancelar")) inteiro(tag)
    }

    @Test fun faseNaoMexeNosBotoes() = parados(411.dp, 914.dp, 1f)
    @Test fun faseNaoMexeNosBotoesEmTelaPequena() = parados(360.dp, 640.dp, 1f)
    @Test fun faseNaoMexeNosBotoesEmTelaPequenaComLetraMaior() = parados(360.dp, 640.dp, 1.3f)
    @Test fun faseNaoMexeNosBotoesComLetraGrande() = parados(411.dp, 914.dp, 1.6f)
    @Test fun faseNaoMexeNosBotoesComATelaDeitada() = deitados(1f)
    @Test fun faseNaoMexeNosBotoesComLetraGrandeETelaDeitada() = deitados(1.6f)
    @Test fun faseNaoMexeNosBotoesEmTelaPequenaDeitada() = deitados(1f)
    /** Com o tamanho que [gira] deu à tela. */
    private fun deitados(letra: Float) { regra.waitUntil(5000) { regra.activity.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE }; parados(null, 0.dp, letra) }
    /** Do começo ao fim da sessão, e do aprendizado, nenhum botão sai do lugar, nem quando chega um recado ou um aviso. */
    private fun parados(largura: Dp?, altura: Dp, letra: Float) {
        monta(Cena.esforcoToque, letra, largura, altura); val comAviso = Cena.escutandoForca.copy(aviso = Cena.avisado.aviso)
        for (rola in listOf(null, "canal-2-mais")) {
            poe(Cena.esforcoToque); rola?.let { no(it).performScrollTo() }
            val onde = { listOf("jeito-toque", "jeito-esforco", "botao-1", "botao-2", "parar", "aba-ajustar", "canal-1-mais", "canal-2-mais", "canal-3-mais", "mais-facil-1", "mais-dificil-1", "aprender-sinal").filter { regra.onAllNodesWithTag(it).fetchSemanticsNodes().isNotEmpty() }.associateWith { no(it).getUnclippedBoundsInRoot() } }; val antes = onde()
            for ((nome, t) in listOf("pronto" to Cena.esforcoPronto, "espere" to Cena.escutandoEspere, "relaxe" to Cena.escutandoRelaxe, "força" to Cena.escutandoForca, "aviso" to comAviso, "tempo" to Cena.esforcoTempo, "fio" to Cena.esforcoFio, "contraindo" to Cena.esforcoContraindo,
                "aviso grave" to comAviso.copy(aviso = comAviso.aviso!!.copy(texto = "O aparelho não consegue entregar a corrente escolhida e não compensa. ".repeat(3), grave = true)), "terminando" to Cena.esforcoTerminando, "terminando com aviso" to Cena.esforcoTerminando.copy(aviso = Cena.avisado.aviso), "de novo" to Cena.esforcoToque, "sem notícia" to Cena.doMusculo.getValue("esforcoSemNoticia"))) {
                if (nome == "sem notícia" && rola != null) continue       /* os canais se fecham, e o que resta não tem o que rolar */
                poe(t); val agora = onde(); assertEquals("$nome, $rola", antes.filterKeys(agora::containsKey), agora); if (nome in listOf("terminando", "terminando com aviso", "sem notícia")) assertTrue("$nome: $agora", "jeito-toque" in agora) else assertEquals(nome, 12, agora.size); val c = no("conteudo").getUnclippedBoundsInRoot(); assertTrue("$nome: sobra $c", c.bottom - c.top >= 60.dp)
            }
        }
        poe(Cena.musculoArmado); abreFolha()
        /* a folha rola até a ordem; o que conta é a distância até ela */
        val onde = { val topo = no("visor").getUnclippedBoundsInRoot().top; (doMovimento + listOf("trocar-pessoa", "janela-5", "apagar-pessoa")).associateWith { no(it).getUnclippedBoundsInRoot().let { b -> listOf(b.left, b.top - topo, b.right, b.bottom - topo) } } + listOf("parar", "acao", "aba-ajustar").associateWith { no(it).getUnclippedBoundsInRoot().let { b -> listOf(b.left, b.top, b.right, b.bottom) } } }
        val antes = onde()
        val tempo = Cena.acabou(Cena.experimentando, Fim.TEMPO, 3); val fraco = Cena.acabou(Cena.aprendendoForca, Fim.NAO_APRENDEU, qualidades = List(3) { Qualidade.FRACO }); val diferente = Cena.aprendeu.copy(recado = Cena.aprendeu.recado + " " + Ponto.BEM_DIFERENTE)
        for ((nome, t) in listOf("espere" to Cena.aprendendoEspere, "relaxe" to Cena.aprendendoRelaxe, "força" to Cena.aprendendoForca, "solta" to Cena.aprendendoSolta, "aprendeu" to Cena.aprendeu, "não aprendeu" to Cena.naoAprendeu, "fraco" to fraco, "diferente" to diferente, "experimentando" to Cena.experimentando, "tempo" to tempo, "armado" to Cena.musculoArmado))
            { poe(t); val agora = onde(); for ((tag, b) in antes) b.zip(agora.getValue(tag)).forEach { (x, y) -> assertEquals("folha, $nome, $tag: $b virou ${agora[tag]}", x.value, y.value, 0.2f) } }       /* menos de um ponto da tela */
    }

    @Test fun demonstracaoComLeitor() {
        monta(Cena.primeira); rolaEToca("demonstracao-leitor"); assertEquals("demonstracao com leitor", central.pedidos.last())
        poe(Cena.esforcoToque.copy(modo = Modo.DEMONSTRACAO, numero = null)); toca("aparelho"); no("demo-forca-1").performScrollTo().assertIsNotSelected(); rolaEToca("demo-forca-1"); no("demo-forca-1").assertIsSelected(); rolaEToca("demo-forca-1"); assertEquals(listOf("fazForca 0 true", "fazForca 0 false"), central.pedidos.takeLast(2))
        rolaEToca("voltar"); rolaEToca("aprender-sinal"); regra.onNodeWithText("As pessoas criadas na demonstração somem quando ela acaba.").performScrollTo().assertIsDisplayed()
        poe(Cena.semNoticia); toca("aparelho"); no("demonstracao-leitor").performScrollTo().assertIsNotEnabled()
    }

    /** O pior caso de letra e de tela: a ordem do momento cabe inteira. */
    @Test fun aOrdemCabeComLetraDobrada() {
        monta(Cena.aprendendoForca, 2f, 360.dp, 640.dp); toca("acao"); no("visor").performScrollTo(); val v = no("visor").getUnclippedBoundsInRoot(); val s = no("segundos").getUnclippedBoundsInRoot()
        assertTrue("$s em $v", s.right <= v.right && s.right - s.left > 20.dp); no("cancelar").performScrollTo().assertIsDisplayed()
        poe(Cena.lendo(Cena.esforcoPronto, Pedido.ESCUTAR, FaseLeitura.ESCUTA, 200, 129)); assertEquals(Fase.ATIVO, central.tela.value.vista.fase); rolaEToca("voltar"); no("visor-sessao").performScrollTo(); no("segundos").assertIsDisplayed()
    }
}
