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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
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
import br.fes.nucleo.Parada

enum class Aba(val nome: String) { SESSAO("Sessão"), AJUSTAR("Ajustar"), PROGRAMAS("Programas"), REGISTRO("Registro") }
/** Telas que abrem no lugar da aba, sem cobrir o rodapé. */
enum class Folha { APARELHO, CAMERA, DIGITAR, TESTE, CONFERENCIA, MUSCULO }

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
    var pedida by rememberSaveable { mutableStateOf<Folha?>(null) }
    /* sem leitor, a folha do músculo não existe. Uma função: o botão de voltar do celular pode chegar antes de a tela ser refeita */
    fun aberta() = pedida.takeIf { it != Folha.MUSCULO || t.temLeitura }
    val folha = aberta()
    var vazio by rememberSaveable { mutableStateOf(false) }     /* "não há nada ligado": vale para um teste só */
    var altoDoTopo by remember { mutableIntStateOf(0) }
    var altoDoToque by remember { mutableIntStateOf(0) }
    var altoDoVisor by remember { mutableIntStateOf(0) }
    val abre = { f: Folha? -> pedida = f; vazio = false }
    val vai = { a: Aba -> aba = a; abre(null) }
    val volta = { val f = aberta(); abre(if ((f == Folha.CAMERA || f == Folha.DIGITAR) && t.numero != null) Folha.APARELHO else null) }
    /* voltar só troca de tela; nunca para nem começa nada */
    BackHandler(folha != null || aba != Aba.SESSAO) { if (aberta() != null) volta() else aba = Aba.SESSAO }

    /* uma leitura acaba sozinha, e "Iniciar" volta para o lugar de um botão que a pessoa podia estar tocando */
    val livre = remember { LivreDesde() }.olha(t.leitorLivre, SystemClock.uptimeMillis())
    val acao = acao(t, central, folha, vazio, { vazio = false }, abre, { SystemClock.uptimeMillis() - livre >= GUARDA_MS })
    val antesDoAviso = remember(t.aviso) { t.vista.desfecho }
    val visor = visorFica(t, antesDoAviso)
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
        val folga = altura / LocalDensity.current.fontScale
        val apertado = deitado || digitando || folga < 640.dp || t.temPainel
        /* a escolha entre toque e esforço fica acima dos botões de movimento, à vista. Onde isso espremeria os canais, ela abre o conteúdo da sessão */
        val painelEmbaixo = t.temPainel && !digitando && folha != Folha.CONFERENCIA && !deitado && folga >= 680.dp
        /* altura que um aviso pode ter: ele rola por dentro, e o "Entendi" é a última coisa dele. Com o painel, ele fica com o lugar que sobra depois da ordem do momento e de uma tira do conteúdo.
           Os 150 são o "Parar todos", as abas e o risco; os 72, a escolha e o vão acima dela; os 16, a borda do conteúdo; os 36 e os 64 [P], a tira */
        val aviso = if (!t.temPainel) altura * (if (apertado) 0.26f else 0.4f) else with(LocalDensity.current) {
            val resto = altura - 150.dp - (altoDoTopo + altoDoToque).toDp()
            if (painelEmbaixo) resto - 72.dp - (if (visor) altoDoVisor.toDp() else 0.dp) - 36.dp else minOf(resto - 64.dp, maxOf(altura * 0.2f, resto - 16.dp - altoDoVisor.toDp()))
        }.coerceAtLeast(40.dp)

        val meio: @Composable (Modifier) -> Unit = { m ->
            Column(m.background(c.fundo)) {
                /* pouca altura: o topo cresce até uma vez e meia, e só a ordem de apertar o botão fica presa; a explicação rola, no começo do conteúdo */
                val d = LocalDensity.current
                CompositionLocalProvider(LocalDensity provides if (apertado) Density(d.density, minOf(d.fontScale, 1.5f)) else d) {
                    Topo(t, apertado, folha == Folha.APARELHO, Modifier.onSizeChanged { altoDoTopo = it.height }) { abre(if (folha == Folha.APARELHO) null else Folha.APARELHO) }
                    AvisoDeParada(t, central, titulo = true, resto = !apertado)
                }
                key(aba, folha) {
                    val rolagem = rememberScrollState()
                    if (apertado) LaunchedEffect(t.vista.parada) { if (t.vista.parada != Parada.NENHUMA && !digitando) rolagem.scrollTo(0) }
                    /* o que fazer em cada passo do teste está no alto: tem de aparecer mesmo se a pessoa rolou */
                    if (folha == Folha.TESTE) LaunchedEffect(t.vista.fase, t.vista.estado?.passoTeste) { rolagem.scrollTo(0) }
                    val pedaco = remember { Rolagem(rolagem) }
                    Column(Modifier.weight(1f).fillMaxWidth().testTag("conteudo").verticalScroll(rolagem).onPlaced { pedaco.dentro = it }) {
                        if (apertado) AvisoDeParada(t, central, titulo = false, resto = true)
                        if (folha != null && folha != Folha.CONFERENCIA) Box(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp), if (t.esquerda) Alignment.TopStart else Alignment.TopEnd) { Botao("Voltar", Modifier.testTag("voltar"), faz = volta) }
                        when (folha) {
                            Folha.APARELHO -> TelaAparelho(t, central, demonstracao, pedePermissoes, caminhos)
                            Folha.CAMERA -> TelaCamera(central, caminhos.digitar) { abre(Folha.APARELHO) }
                            Folha.DIGITAR -> TelaDigitar(central) { abre(Folha.APARELHO) }
                            Folha.TESTE -> TelaTeste(t, vazio, { vazio = it }, demonstracao)
                            Folha.CONFERENCIA -> TelaConferencia(t, central, { vai(Aba.SESSAO) }, { vai(Aba.PROGRAMAS) }, { vai(Aba.AJUSTAR) })
                            Folha.MUSCULO -> TelaMusculo(t, central, pedaco)
                            null -> when (aba) {
                                Aba.SESSAO -> if (semNada(t)) TelaInicio(central, caminhos) else TelaSessao(t, central, t.temPainel && !painelEmbaixo && !digitando, { altoDoVisor = it }, { abre(Folha.MUSCULO) }) { vai(Aba.PROGRAMAS) }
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
                if (!digitando) Column((if (deitado) Modifier.weight(1f, fill = false) else Modifier.heightIn(max = aviso)).testTag("avisos").verticalScroll(rememberScrollState())) { Avisos(t, central, folha) }
                HorizontalDivider(thickness = 2.dp, color = c.linha)
                if (painelEmbaixo) PainelDoEsforco(t, central, visor, Modifier.padding(start = 12.dp, end = 12.dp, top = 8.dp)) { altoDoVisor = it }
                /* a nota cede o lugar ao aviso: assim ele não cobre os botões do canal. Com o painel em cima ela fica, e com a altura dos botões de movimento: senão a escolha desceria */
                if (!digitando && folha != Folha.CONFERENCIA && t.vista.pedeToque) Box(Modifier.onSizeChanged { altoDoToque = it.height }) { Contracao(t, central) }
                else if (!digitando && acao != null && (acao.faz != null || t.aviso == null || painelEmbaixo))
                    Box(if (painelEmbaixo) Modifier.heightIn(min = with(LocalDensity.current) { altoDoToque.toDp() }) else Modifier, Alignment.Center) { BotaoDeAcao(acao) }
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

private fun acao(t: Tela, central: Central, folha: Folha?, vazio: Boolean, comecou: () -> Unit, abre: (Folha?) -> Unit, podeIniciar: () -> Boolean): Acao? {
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
            Fase.ARMADO -> if (t.leitorLivre) Acao("Iniciar estímulo", v.podeIniciar) { if (podeIniciar() && central.iniciar()) abre(null) }
                else if (folha == Folha.MUSCULO) Acao(LENDO, false) {} else Acao("Ver a leitura") { abre(Folha.MUSCULO) }
            Fase.FALHA -> Acao("Reconhecer falha", v.podeReconhecer) { central.reconhecer() }
            /* o recado segura o lugar: sem ele, um segundo toque em "Iniciar" cairia no "+" de um canal */
            Fase.ATIVO, Fase.TERMINANDO -> Acao(PEDIDO, faz = null)
            else -> Acao("Aguarde", false) {}
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Topo(t: Tela, apertado: Boolean, aberto: Boolean, modifier: Modifier, aparelho: () -> Unit) {
    val c = LocalCores.current
    /* com energia nas saídas, ou sem saber, o topo inverte: dá para ver de longe */
    val ligado = t.vista.fase?.energizada == true || t.vista.semNoticia
    val tinta = if (ligado) c.sobreTinta else c.tinta
    Column(modifier.fillMaxWidth().background(if (ligado) c.tinta else c.folha).padding(16.dp, if (apertado) 4.dp else 8.dp)) {
        FlowRow(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, itemVerticalAlignment = Alignment.CenterVertically) {
            val letra = if (apertado) Letra.secao else Letra.titulo
            val titulo = @Composable { Texto(titulo(t), Modifier.padding(end = 12.dp).testTag("estado").semantics { heading(); liveRegion = LiveRegionMode.Polite }, letra, tinta) }
            /* com o estímulo ligado, o texto que muda não pode trocar de linha: empurraria os botões da corrente */
            val painel = t.temPainel && !t.vista.parada.pedindo        /* com o painel, o topo tem a mesma altura do começo ao fim da sessão */
            if (painel || t.vista.fase == Fase.ATIVO) LugarFixo(if (painel) ENCERRANDO else (if (t.vista.pedeToque) ESPERANDO else EM_ZERO) + "  ", letra, texto = titulo) else titulo()
            if (painel && (!t.vista.atual || t.vista.fase != Fase.ATIVO)) Texto("Restam 60:00", Modifier.alpha(0f).clearAndSetSemantics {}, Letra.numero)
            else tempo(t.vista)?.takeIf { t.vista.atual || !apertado }?.let { (texto, fala) -> LugarFixo(if (t.vista.fase == Fase.ATIVO) "Restam 60:00" else "", Letra.numero) { Texto(texto, Modifier.testTag("tempo").semantics { contentDescription = fala }, Letra.numero, tinta) } }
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
        else if (v.fase == Fase.FALHA && e != null) Faixa("O aparelho parou por falha", e.recado, true, "aviso-falha")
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
