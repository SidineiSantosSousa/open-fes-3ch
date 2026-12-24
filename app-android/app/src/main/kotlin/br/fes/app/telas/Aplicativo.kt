package br.fes.app.telas

import android.os.SystemClock
import android.view.WindowManager.LayoutParams.FLAG_SECURE
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import br.fes.app.Central
import br.fes.app.Demonstracao
import br.fes.app.Modo
import br.fes.app.Radio
import br.fes.app.Tela
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Motivo
import br.fes.nucleo.Parada

enum class Aba(val nome: String) { SESSAO("Sessão"), AJUSTAR("Ajustar"), PROGRAMAS("Programas"), REGISTRO("Registro") }
/** Telas que abrem no lugar da aba, sem cobrir o rodapé. */
enum class Folha { APARELHO, CAMERA, DIGITAR, TESTE, CONFERENCIA }

/** O botão de ação do momento. Com [faz] nulo, é só um recado no lugar dele. */
private class Acao(val texto: String, val habilitada: Boolean = true, val principal: Boolean = true, val faz: (() -> Unit)?)

@Composable
fun Aplicativo(central: Central, demonstracao: Demonstracao, pedePermissoes: () -> Unit) {
    val t by central.tela.collectAsStateWithLifecycle()
    Tema(t.esquerda) { Moldura(t, central, demonstracao, pedePermissoes) }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Moldura(t: Tela, central: Central, demonstracao: Demonstracao, pedePermissoes: () -> Unit) {
    var aba by rememberSaveable { mutableStateOf(Aba.SESSAO) }
    var folha by rememberSaveable { mutableStateOf<Folha?>(null) }
    var vazio by rememberSaveable { mutableStateOf(false) }     /* "não há nada ligado": vale para um teste só */
    val abre = { f: Folha? -> folha = f; vazio = false }
    val vai = { a: Aba -> aba = a; abre(null) }
    val volta = { abre(if ((folha == Folha.CAMERA || folha == Folha.DIGITAR) && t.numero != null) Folha.APARELHO else null) }
    /* voltar só troca de tela; nunca para nem começa nada */
    BackHandler(folha != null || aba != Aba.SESSAO) { if (folha != null) volta() else aba = Aba.SESSAO }

    val acao = acao(t, central, folha, vazio, { vazio = false }, abre)
    val caminhos = Caminhos({ abre(Folha.CAMERA) }, { abre(Folha.DIGITAR) }, { vai(Aba.SESSAO) })
    val c = LocalCores.current

    /* o código da caixa é segredo: fora da miniatura dos recentes e das fotos de tela */
    if (folha == Folha.CAMERA || folha == Folha.DIGITAR) {
        val janela = LocalActivity.current?.window
        DisposableEffect(janela) { janela?.addFlags(FLAG_SECURE); onDispose { janela?.clearFlags(FLAG_SECURE) } }
    }

    BoxWithConstraints(Modifier.fillMaxSize().background(c.folha).windowInsetsPadding(WindowInsets.systemBars.union(WindowInsets.displayCutout))) {
        /* medidas sem o teclado: se ele mudasse a montagem, o campo em uso seria desfeito */
        val altura = maxHeight
        val deitado = maxWidth >= 620.dp && maxWidth > altura && altura < 520.dp
        val digitando = WindowInsets.isImeVisible
        val apertado = deitado || digitando || altura / LocalDensity.current.fontScale < 640.dp

        val meio: @Composable (Modifier) -> Unit = { m ->
            Column(m.background(c.fundo)) {
                /* pouca altura: o topo cresce até uma vez e meia, e só a ordem de apertar o botão fica presa; a explicação rola, no começo do conteúdo */
                val d = LocalDensity.current
                CompositionLocalProvider(LocalDensity provides if (apertado) Density(d.density, minOf(d.fontScale, 1.5f)) else d) {
                    Topo(t, apertado, folha == Folha.APARELHO) { abre(if (folha == Folha.APARELHO) null else Folha.APARELHO) }
                    AvisoDeParada(t, central, titulo = true, resto = !apertado)
                }
                key(aba, folha) {
                    val rolagem = rememberScrollState()
                    if (apertado) LaunchedEffect(t.vista.parada) { if (t.vista.parada != Parada.NENHUMA && !digitando) rolagem.scrollTo(0) }
                    /* o que fazer em cada passo do teste está no alto: tem de aparecer mesmo se a pessoa rolou */
                    if (folha == Folha.TESTE) LaunchedEffect(t.vista.fase, t.vista.estado?.passoTeste) { rolagem.scrollTo(0) }
                    Column(Modifier.weight(1f).fillMaxWidth().testTag("conteudo").verticalScroll(rolagem)) {
                        if (apertado) AvisoDeParada(t, central, titulo = false, resto = true)
                        if (folha != null && folha != Folha.CONFERENCIA) Box(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp), if (t.esquerda) Alignment.TopStart else Alignment.TopEnd) { Botao("Voltar", Modifier.testTag("voltar"), faz = volta) }
                        when (folha) {
                            Folha.APARELHO -> TelaAparelho(t, central, demonstracao, pedePermissoes, caminhos)
                            Folha.CAMERA -> TelaCamera(central, caminhos.digitar) { abre(Folha.APARELHO) }
                            Folha.DIGITAR -> TelaDigitar(central) { abre(Folha.APARELHO) }
                            Folha.TESTE -> TelaTeste(t, vazio, { vazio = it }, demonstracao)
                            Folha.CONFERENCIA -> TelaConferencia(t, central, { vai(Aba.SESSAO) }, { vai(Aba.PROGRAMAS) }, { vai(Aba.AJUSTAR) })
                            null -> when (aba) {
                                Aba.SESSAO -> if (semNada(t)) TelaInicio(central, caminhos) else TelaSessao(t, central) { vai(Aba.PROGRAMAS) }
                                Aba.AJUSTAR -> TelaAjustar(t, central) { vai(Aba.PROGRAMAS) }
                                Aba.PROGRAMAS -> TelaProgramas(t, central) { vai(Aba.AJUSTAR) }
                                Aba.REGISTRO -> TelaRegistro(t, central)
                            }
                        }
                    }
                }
            }
        }
        /* com o teclado aberto sobra pouco lugar: fica só o Parar, logo acima dele */
        val pe: @Composable (Modifier) -> Unit = { m ->
            Column(m.background(c.folha), Arrangement.Bottom) {
                /* embaixo e com altura limitada: um aviso que surge no meio da sessão não pode tirar o "+" de um canal de baixo do dedo */
                if (!digitando) Column((if (deitado) Modifier.weight(1f, fill = false) else Modifier.heightIn(max = altura * if (apertado) 0.26f else 0.4f)).testTag("avisos").verticalScroll(rememberScrollState())) { Avisos(t, central, folha) }
                HorizontalDivider(thickness = 2.dp, color = c.linha)
                /* a nota cede o lugar ao aviso: assim ele não cobre os botões do canal */
                if (!digitando && folha != Folha.CONFERENCIA && t.vista.pedeToque) Contracao(t, central)
                else if (!digitando && acao != null && (acao.faz != null || t.aviso == null)) BotaoDeAcao(acao)
                PararTodos(t.vista.podeParar) { central.parar() }
                if (!digitando) Abas(if (folha == null) aba else null, vai)
            }
        }
        if (deitado) Row(Modifier.fillMaxSize().imePadding()) {
            if (t.esquerda) pe(Modifier.width(320.dp).fillMaxHeight())
            meio(Modifier.weight(1f).fillMaxHeight())
            if (!t.esquerda) pe(Modifier.width(320.dp).fillMaxHeight())
        } else Column(Modifier.fillMaxSize().imePadding()) { meio(Modifier.weight(1f).fillMaxWidth()); pe(Modifier.fillMaxWidth()) }
    }
}

private fun semNada(t: Tela) = t.numero == null && t.modo == Modo.NENHUM

private fun acao(t: Tela, central: Central, folha: Folha?, vazio: Boolean, comecou: () -> Unit, abre: (Folha?) -> Unit): Acao? {
    val v = t.vista
    return when {
        folha == Folha.CONFERENCIA -> Acao("Voltar", principal = false) { abre(null) }
        v.parada.pedindo -> Acao("Parando", false) {}
        t.modo == Modo.NENHUM -> when {
            t.conhecido && t.radio == Radio.PRONTO -> Acao(if (v.estado != null) "Reconectar" else "Conectar") { central.reconecta() }
            folha == Folha.APARELHO || folha == Folha.CAMERA || folha == Folha.DIGITAR || (semNada(t) && folha == null) -> null
            else -> Acao(if (v.estado != null) "Reconectar" else "Conectar") { abre(Folha.APARELHO) }
        }
        v.ligacao != Ligacao.CONECTADA || !v.atual -> Acao("Conectando", false) {}
        v.armando -> Acao("Armando", false) {}
        else -> when (v.fase) {
            Fase.ESPERA -> when {
                v.estado!!.testeFeito -> Acao("Armar sessão") { abre(Folha.CONFERENCIA) }
                folha == Folha.TESTE -> Acao("Começar o teste", vazio && v.podeTestar) { if (central.testar()) comecou() }
                else -> Acao("Fazer teste de partida") { abre(Folha.TESTE) }
            }
            Fase.TESTE -> if (folha == Folha.TESTE) Acao("Teste em andamento", false) {} else Acao("Ver o teste") { abre(Folha.TESTE) }
            Fase.ARMADO -> Acao("Iniciar estímulo", v.podeIniciar) { if (central.iniciar()) abre(null) }
            Fase.FALHA -> Acao("Reconhecer falha", v.podeReconhecer) { central.reconhecer() }
            /* o recado segura o lugar: sem ele, um segundo toque em "Iniciar" cairia no "+" de um canal */
            Fase.ATIVO, Fase.TERMINANDO -> Acao(PEDIDO, faz = null)
            else -> Acao("Aguarde", false) {}
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Topo(t: Tela, apertado: Boolean, aberto: Boolean, aparelho: () -> Unit) {
    val c = LocalCores.current
    /* com energia nas saídas, ou sem saber, o topo inverte: dá para ver de longe */
    val ligado = t.vista.fase?.energizada == true || t.vista.semNoticia
    val tinta = if (ligado) c.sobreTinta else c.tinta
    Column(Modifier.fillMaxWidth().background(if (ligado) c.tinta else c.folha).padding(16.dp, if (apertado) 4.dp else 8.dp)) {
        FlowRow(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, itemVerticalAlignment = Alignment.CenterVertically) {
            val letra = if (apertado) Letra.secao else Letra.titulo
            val titulo = @Composable { Texto(titulo(t), Modifier.padding(end = 12.dp).testTag("estado").semantics { heading(); liveRegion = LiveRegionMode.Polite }, letra, tinta) }
            /* com o estímulo ligado, o texto que muda não pode trocar de linha: empurraria os botões da corrente */
            if (t.vista.fase == Fase.ATIVO) LugarFixo((if (t.vista.pedeToque) ESPERANDO else EM_ZERO) + "  ", letra, texto = titulo) else titulo()
            tempo(t.vista)?.takeIf { t.vista.atual || !apertado }?.let { (texto, fala) -> LugarFixo(if (t.vista.fase == Fase.ATIVO) "Restam 60:00" else "", Letra.numero) { Texto(texto, Modifier.testTag("tempo").semantics { contentDescription = fala }, Letra.numero, tinta) } }
        }
        Row(
            Modifier.fillMaxWidth().heightIn(min = 48.dp).testTag("aparelho").clickable(onClickLabel = if (aberto) "fechar a tela do aparelho" else "abrir a tela do aparelho", role = Role.Button, onClick = aparelho),
            Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
        ) {
            Texto(comQuem(t), Modifier.weight(1f).testTag("com-quem"), Letra.miudo, tinta)
            Texto(if (aberto) "Fechar" else "Abrir ›", estilo = Letra.botao, cor = tinta)
        }
    }
    HorizontalDivider(thickness = 2.dp, color = c.linha)
}

/** O mais urgente de todos: só aparece quando parar depende da pessoa. */
@Composable
private fun AvisoDeParada(t: Tela, central: Central, titulo: Boolean, resto: Boolean) {
    val porque = when (t.vista.parada) {
        Parada.DEMORANDO -> "O aparelho ainda não respondeu. O app continua pedindo."
        Parada.NAO_CHEGOU -> "O pedido não chegou: sem conexão com o aparelho."
        Parada.SEM_CONFIRMACAO -> "A conexão caiu antes da resposta."
        Parada.NENHUMA, Parada.PEDINDO -> return
    }
    val botao: @Composable ColumnScope.() -> Unit = { Botao("Já apertei", Modifier.fillMaxWidth().testTag("ja-apertei")) { central.jaApertei() } }
    Faixa(if (titulo) APERTE else porque, porque.takeIf { titulo && resto }, grave = true, tag = if (titulo) "aperte-agora" else "aperte-porque", titulao = titulo, botoes = botao.takeIf { resto && !t.vista.parada.pedindo })
}

@Composable
private fun Avisos(t: Tela, central: Central, folha: Folha?) {
    val v = t.vista
    val e = v.estado
    if (v.parada != Parada.NENHUMA) return                      /* um recado por vez: o da parada já está na tela */
    val a = t.aviso
    /* um toque que já vinha a caminho, para o que estava ali antes, não fecha um aviso que ninguém leu */
    val surgiu = remember(a) { SystemClock.uptimeMillis() }
    if (a != null) Faixa(a.titulo, a.texto, a.grave, "aviso") { Botao("Entendi", Modifier.fillMaxWidth().testTag("fecha-aviso")) { if (SystemClock.uptimeMillis() - surgiu >= 700) central.fechaAviso() } }
    if (a?.grave != true) {                                     /* um aviso grave aberto já fala disto */
        if (v.semNoticia) Faixa("Não sei se o aparelho parou", "Para garantir, aperte o botão vermelho da caixa.", true, "sem-noticia") { if (t.modo == Modo.NENHUM) Botao("Já apertei", Modifier.fillMaxWidth().testTag("ja-apertei")) { central.jaApertei() } }
        else if (v.fase == Fase.FALHA && e != null) Faixa("O aparelho parou por falha", Motivo.recado(e.motivo, e.canalMotivo), true, "aviso-falha")
    }
    v.recusa?.takeIf { folha != Folha.APARELHO }?.let { Faixa("O aparelho recusou a conexão", it.texto, tag = "aviso-recusa") }
    if (v.atual && e?.paradaApertada == true && v.fase != Fase.TESTE) Faixa("O botão de parada está apertado", soltarOBotao(v), tag = "parada-apertada")
}

@Composable
private fun BotaoDeAcao(a: Acao) {
    val m = Modifier.fillMaxWidth().padding(12.dp, 8.dp)
    if (a.faz == null) Box(m.heightIn(min = ALTURA), Alignment.Center) { Texto(a.texto, Modifier.testTag("nota-corrente"), Letra.miudo, centro = true) }
    else Botao(a.texto, m.testTag("acao"), a.habilitada, a.principal, faz = a.faz)
}

/** Sempre no mesmo lugar, de ponta a ponta. Nada mais é posto nesta faixa. */
@Composable
private fun PararTodos(pode: Boolean, parar: () -> Unit) {
    val c = LocalCores.current
    Box(
        Modifier.fillMaxWidth().height(84.dp).background(if (pode) c.parar else c.pararApagado).testTag("parar").clickable(pode, role = Role.Button, onClick = parar).padding(16.dp, 8.dp),
        Alignment.Center,
    ) { Text("Parar todos", color = if (pode) c.sobreParar else c.sobrePararApagado, style = Letra.titulo.copy(lineHeight = 1.1.sp * 34), maxLines = 1, autoSize = TextAutoSize.StepBased(18.sp, 34.sp, 1.sp)) }
}

/** As quatro com a mesma letra: a maior em que o nome mais comprido cabe inteiro. */
@Composable
private fun Abas(atual: Aba?, vai: (Aba) -> Unit) = BoxWithConstraints {
    val c = LocalCores.current
    val estilo = Letra.botao.copy(fontSize = 19.sp)
    val regua = rememberTextMeasurer()
    /* a conta é em pontos da tela: em sp, a letra grande do Android não cresce por igual */
    val letra = with(LocalDensity.current) {
        val lugar = (maxWidth / Aba.entries.size - 8.dp).toPx()
        (estilo.fontSize.toPx() * minOf(1f, lugar / Aba.entries.maxOf { regua.measure(it.nome, estilo, maxLines = 1).size.width })).toSp()
    }
    Row(Modifier.fillMaxWidth().selectableGroup()) {
        for (a in Aba.entries) {
            val esta = a == atual
            Column(Modifier.weight(1f).height(ALTURA).background(if (esta) c.marcado else c.folha).testTag("aba-${a.name.lowercase()}").selectable(esta, role = Role.Tab) { vai(a) }) {
                HorizontalDivider(thickness = 5.dp, color = if (esta) c.tinta else c.folha)
                Box(Modifier.weight(1f).fillMaxWidth(), Alignment.Center) { Text(a.nome, color = if (esta) c.tinta else c.suave, style = estilo.copy(fontSize = letra), maxLines = 1, softWrap = false) }
            }
        }
    }
}
