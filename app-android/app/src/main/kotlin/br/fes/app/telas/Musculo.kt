package br.fes.app.telas

import android.os.SystemClock
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Modo
import br.fes.app.Pessoa
import br.fes.app.Tela
import br.fes.nucleo.CANAIS
import br.fes.nucleo.CanalLeitura
import br.fes.nucleo.Desfecho
import br.fes.nucleo.Fase
import br.fes.nucleo.FaseLeitura
import br.fes.nucleo.Fim
import br.fes.nucleo.Janela
import br.fes.nucleo.Leitura
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Pedido
import br.fes.nucleo.Ponto
import br.fes.nucleo.Qualidade
import br.fes.nucleo.Vista
import kotlin.math.roundToInt

/* A leitura do músculo: a folha em que a pessoa aprende o sinal dela, e o que a sessão ganha para começar a contração pelo esforço.
   Só existe com a placa que tem leitor e em programa por toque. Nada aqui mostra nem muda a corrente. */

const val LEITURA = "Leitura do músculo"

/** Há o que aprender: a placa lê o músculo e as contrações esperam a pessoa. */
val Tela.temLeitura get() = vista.temLeitor && ajustes?.porToque == true
/** O painel fica do começo ao fim da sessão, mesmo quando não vale: assim nada abaixo dele sai do lugar. */
val Tela.temPainel get() = temEsforco && vista.ligacao == Ligacao.CONECTADA && vista.estado?.fase?.emSessao == true

/* ---- o sinal ---- */

/** Quanto do sinal chega, e onde fica o ponto. Uma ajuda: o número ao lado diz a mesma coisa. */
@Composable
private fun BarraDoSinal(v: Vista, modifier: Modifier) {
    val c = LocalCores.current
    val ponto = v.janela?.gatilho ?: 0
    val passou = ponto > 0 && (v.nivel ?: 0) >= ponto
    Canvas(modifier.clearAndSetSemantics {}) {
        val folga = 4.dp.toPx(); val canto = CornerRadius(4.dp.toPx()); val g = 1.5.dp.toPx()
        val onde = Offset(0f, folga); val tudo = Size(size.width, size.height - 2 * folga)
        drawRoundRect(c.fundo, onde, tudo, canto)
        if (v.barra > 0) drawRoundRect(if (passou) c.ok else c.tinta, onde, Size(size.width * v.barra, tudo.height), canto)
        drawRoundRect(c.suave, onde + Offset(g / 2, g / 2), Size(tudo.width - g, tudo.height - g), canto, Stroke(g))
        /* o ponto, com uma beirada clara para aparecer também por cima da barra cheia */
        if (ponto > 0) for ((largo, cor) in listOf(8.dp.toPx() to c.folha, 4.dp.toPx() to c.tinta)) drawRect(cor, Offset((size.width - largo) / 2, 0f), Size(largo, size.height))
    }
}

/** [estilo], menor se preciso para [texto] caber em uma linha. A conta é em pontos da tela: em sp, a letra grande do Android não cresce por igual. */
@Composable
internal fun queCabe(texto: String, estilo: TextStyle, largura: Dp): TextStyle {
    val regua = rememberTextMeasurer()
    return with(LocalDensity.current) {
        val f = minOf(1f, largura.toPx() / regua.measure(texto, estilo, maxLines = 1, softWrap = false).size.width)
        estilo.copy(fontSize = (estilo.fontSize.toPx() * f).toSp(), lineHeight = (estilo.lineHeight.toPx() * f).toSp())
    }
}

/** A ordem do momento e os segundos, em uma linha que tem sempre a mesma altura. */
@Composable
private fun Ordem(v: Vista, estilo: TextStyle) = BoxWithConstraints(Modifier.fillMaxWidth()) {
    val c = LocalCores.current
    val letra = queCabe("$FORCA  20 s", estilo.copy(fontFeatureSettings = "tnum"), maxWidth)
    val ordem = partes(v.ordemDaVez ?: "Espere").first; val s = v.leitura?.segundos
    val cor = if (ordem == FORCA) c.ok else c.tinta
    Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
        Text(ordem, Modifier.clearAndSetSemantics {}, cor, style = letra, maxLines = 1, softWrap = false)
        if (s != null) Text("$s s", Modifier.testTag("segundos").semantics { contentDescription = if (s == 1) "Falta 1 segundo" else "Faltam $s segundos" }, cor, style = letra, maxLines = 1, softWrap = false)
    }
}

/** Um recado: a primeira frase em destaque e o resto embaixo. */
private fun emDuas(recado: String): Pair<String, String> { val i = recado.indexOf(". "); return if (i < 0) recado to "" else recado.substring(0, i + 1) to recado.substring(i + 2) }

/** Os recados mais compridos que cada pedido pode deixar, para guardar o lugar deles. */
private fun recadosLongos(pedido: Pedido, canais: Int): List<String> {
    fun acaba(fim: Fim, pico: Int = 88, q: (Int) -> Qualidade = { Qualidade.NADA }) = Desfecho(Janela(pedido, 0, List(canais) { it }), fim, Leitura(FaseLeitura.PARADO, fim, 0, 0, 0, 0, 100, 0, pico, List(CANAIS) { CanalLeitura(null, 0, 0, q(it), 10, 888, 30) }), semTempo = 9).recado
    val fins = if (pedido == Pedido.APRENDER) listOf(acaba(Fim.APRENDEU) { Qualidade.BOM } + " " + Ponto.BEM_DIFERENTE, acaba(Fim.NAO_APRENDEU) { Qualidade.FRACO }, acaba(Fim.NAO_APRENDEU) { listOf(Qualidade.REDE, Qualidade.ESCALA, Qualidade.FRACO)[it] })
    else listOf(acaba(Fim.TEMPO), acaba(Fim.TEMPO, 100), acaba(Fim.NAO_RELAXOU), acaba(Fim.ESCALA), acaba(Fim.MUDO))
    return fins.mapNotNull { it }
}

/* ---- a folha ---- */

/** Leva o começo de um pedaço da folha para o alto da parte que rola. */
class Rolagem(val estado: ScrollState) {
    var dentro: LayoutCoordinates? = null
    suspend fun ate(x: LayoutCoordinates?) { val d = dentro; if (d != null && x != null && d.isAttached && x.isAttached) estado.scrollTo(d.localPositionOf(x).y.roundToInt()) }
}

@Composable
fun TelaMusculo(t: Tela, central: Central, rolagem: Rolagem) = Corpo {
    val v = t.vista
    val lendo = v.janela?.let { it.pedido != Pedido.ESCUTAR } == true
    Texto(LEITURA, Modifier.semantics { heading() }, Letra.titulo)
    Espaco(8.dp)
    /* a ordem do momento tem de aparecer, mesmo se a pessoa rolou até o movimento */
    val visor = remember { arrayOfNulls<LayoutCoordinates>(1) }
    LaunchedEffect(lendo) { if (lendo) rolagem.ate(visor[0]) }
    Visor(t, central, Modifier.onPlaced { visor[0] = it })
    Secao("Pessoa")
    Quem(t, central)
    Secao("Movimentos")
    Texto(Ponto.DICA)
    faltaParaAprender(t)?.let { Espaco(8.dp); Texto(it.first, Modifier.testTag("aprender-porque"), Letra.botao) }
    /* uma leitura acaba sozinha, e o botão que a pessoa ia tocar pode ter acabado de acender */
    val livre = remember { LivreDesde() }.olha(t.leitorLivre, SystemClock.uptimeMillis())
    for (b in t.movimentos.indices) { Espaco(); Movimento(t, b, central, livre) }
    val p = t.quem ?: return@Corpo
    Secao("Tempo para o esforço")
    Texto("Quanto a placa espera pela força, depois que o músculo relaxou.")
    Espaco(8.dp)
    Column(Modifier.fillMaxWidth().selectableGroup(), Arrangement.spacedBy(8.dp)) {
        for (linha in Ponto.JANELAS.chunked(if (LocalDensity.current.fontScale > 1.1f) 2 else 4)) Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
            for (s in linha) OpcaoCurta("$s\u00A0s", s == p.janela, "janela-$s", Modifier.weight(1f), t.leitorLivre, "$s segundos") { central.mudaJanela(s) }
        }
    }
    Secao("Apagar")
    /* a pergunta é mais alta que o botão: a folha rola até ela caber inteira. Aí o segundo de dois toques seguidos pode cair no "Apagar" dela */
    var alto by remember { mutableIntStateOf(0) }
    var cresceu by remember { mutableLongStateOf(0L) }
    LaunchedEffect(cresceu) { if (cresceu != 0L) rolagem.estado.scrollTo(rolagem.estado.maxValue) }
    Box(Modifier.onSizeChanged { if (alto in 1 until it.height) cresceu = SystemClock.uptimeMillis(); alto = it.height }) {
        key(p.nome) { ComPergunta("Apagar ${p.nome}", "O apelido e tudo o que foi aprendido com ele saem deste celular. Apagar?", "Apagar", "apagar-pessoa", t.podeTrocar) { if (SystemClock.uptimeMillis() - cresceu >= GUARDA_MS) central.apagaPessoa(p.nome) } }
    }
}

/** O alto da folha. Lendo, mostra a ordem do momento em letra grande; parado, o que aconteceu ou o que falta. A altura é a mesma, para os botões de baixo não saírem do lugar. */
@Composable
private fun Visor(t: Tela, central: Central, modifier: Modifier) {
    val v = t.vista; val c = LocalCores.current
    val j = v.janela?.takeIf { it.pedido != Pedido.ESCUTAR }
    val (titulo, texto) = t.recado?.let(::emDuas) ?: faltaParaAprender(t) ?: COMO_APRENDER
    val canais = t.ajustes?.botoes?.maxOfOrNull { it.size } ?: 1
    val longos = remember(canais) { recadosLongos(Pedido.APRENDER, canais) + recadosLongos(Pedido.EXPERIMENTAR, 1) }
    Box(
        modifier.fillMaxWidth().background(c.folha, Canto).border(BorderStroke(if (j != null) 3.dp else 1.5.dp, if (j != null) c.tinta else c.linha), Canto).testTag("visor")
            .semantics { liveRegion = if (j != null) LiveRegionMode.Assertive else LiveRegionMode.Polite; contentDescription = if (j != null) v.ordemDaVez!! else "$titulo $texto" }.padding(14.dp, 12.dp),
    ) {
        Column(if (j == null) Modifier.alpha(0f).clearAndSetSemantics {} else Modifier) {
            LugarFixo(t.movimentos.maxByOrNull { it.length }?.let { "Experimentando: $it" } ?: "", Letra.botao) { if (j != null) Texto((if (j.pedido == Pedido.APRENDER) "Aprendendo: " else "Experimentando: ") + t.movimentos.getOrElse(j.botao) { "" }, Modifier.testTag("visor-movimento"), Letra.botao, c.suave) }
            Ordem(v, Letra.corrente)
            LugarFixo("até o sinal baixar", Letra.secao) { Texto(partes(v.ordemDaVez ?: "").second.ifEmpty { "sem choque" }, Modifier.clearAndSetSemantics {}, Letra.secao) }
            Espaco(6.dp)
            /* o segundo de dois toques em "Aprender" pode cair aqui */
            val desde = remember(j != null) { SystemClock.uptimeMillis() }
            val cancela = @Composable { m: Modifier -> Botao("Cancelar", m.testTag("cancelar"), v.podeCancelar && j != null) { if (SystemClock.uptimeMillis() - desde >= GUARDA_MS) central.cancela() } }
            val sinal = @Composable { m: Modifier -> Column(m) { BarraDoSinal(v, Modifier.fillMaxWidth().height(34.dp)); LugarFixo(SINAL_MAIS_LONGO, Letra.botao) { Texto(sinalEmNumero(v), Modifier.testTag("sinal"), Letra.botao) } } }
            /* lado a lado, a ordem e o "Cancelar" aparecem juntos também em tela baixa */
            if (LocalDensity.current.fontScale > 1.3f) { sinal(Modifier.fillMaxWidth()); Espaco(8.dp); cancela(Modifier.fillMaxWidth()) }
            else Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) { if (t.esquerda) cancela(Modifier); sinal(Modifier.weight(1f)); if (!t.esquerda) cancela(Modifier) }
        }
        for (x in longos) Recado(emDuas(x), Modifier.alpha(0f))
        if (j == null) Recado(titulo to texto, Modifier)
    }
}
@Composable
private fun Recado(x: Pair<String, String>, modifier: Modifier) = Column(modifier.clearAndSetSemantics {}) { Texto(x.first, estilo = Letra.secao); if (x.second.isNotEmpty()) { Espaco(4.dp); Texto(x.second) } }

/* ---- a pessoa ---- */

@Composable
private fun Quem(t: Tela, central: Central) {
    var trocando by rememberSaveable { mutableStateOf(false) }
    var criando by rememberSaveable { mutableStateOf(false) }
    val quem = t.quem; val pode = t.podeTrocar
    val pronto = { trocando = false; criando = false }
    if (quem != null && !trocando) Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Texto(quem.nome, Modifier.weight(1f).testTag("pessoa"), Letra.secao)
        Botao("Trocar", Modifier.testTag("trocar-pessoa"), pode) { trocando = true }
    } else {
        Opcoes { t.pessoas.forEachIndexed { i, p -> Opcao(p.nome, p.nome == t.pessoa, "pessoa-${i + 1}", pode) { if (central.escolhePessoa(p.nome)) pronto() } } }
        if (t.pessoas.isEmpty()) Apelido(t, central, pode, foco = false, pronto)
        else {
            Espaco(8.dp)
            if (criando) { Apelido(t, central, pode, foco = true, pronto); Espaco(8.dp); Botao("Desistir", Modifier.fillMaxWidth().testTag("apelido-desiste")) { criando = false } }
            else Botao("Outra pessoa", Modifier.fillMaxWidth().testTag("outra-pessoa"), pode && t.pessoas.size < Pessoa.MAXIMO) { criando = true }
            if (t.pessoas.size >= Pessoa.MAXIMO) { Espaco(6.dp); Miudo("Já há ${Pessoa.MAXIMO} pessoas. Apague uma para criar outra.") }
        }
    }
    val porque = porqueNaoTroca(t)
    /* armado, uma leitura pode começar: o lugar da explicação já fica guardado */
    if (porque != null || t.vista.fase == Fase.ARMADO) { Espaco(6.dp); LugarFixo(ESPERE_A_LEITURA, Letra.miudo) { if (porque != null) Miudo(porque, Modifier.testTag("pessoa-porque")) } }
    if (t.modo == Modo.DEMONSTRACAO) { Espaco(6.dp); Miudo("As pessoas criadas na demonstração somem quando ela acaba.") }
}

@Composable
private fun Apelido(t: Tela, central: Central, pode: Boolean, foco: Boolean, pronto: () -> Unit) {
    /* é da pessoa: não entra no estado que o Android guarda em disco */
    var texto by remember { mutableStateOf("") }
    var erro by remember { mutableStateOf<String?>(null) }
    val quer = remember { FocusRequester() }
    if (foco) LaunchedEffect(Unit) { quer.requestFocus() }
    val cria = { erro = Pessoa.problema(texto, t.pessoas); if (erro == null && central.novaPessoa(texto)) pronto() }
    Texto("Um apelido basta. Fica só neste celular.")
    Espaco(6.dp)
    OutlinedTextField(
        texto, { texto = it.take(60); erro = null }, Modifier.fillMaxWidth().focusRequester(quer).testTag("apelido").semantics { contentDescription = "Apelido" }, pode,
        textStyle = Letra.numero, singleLine = true, isError = erro != null, shape = Canto,
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.Words, autoCorrectEnabled = false, imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { cria() }),
    )
    erro?.let { Texto(it, Modifier.testTag("apelido-erro").semantics { liveRegion = LiveRegionMode.Polite }, Letra.botao, LocalCores.current.graveTexto) }
    Espaco(8.dp)
    Botao("Criar", Modifier.fillMaxWidth().testTag("criar-pessoa"), pode && texto.isNotBlank(), principal = true, faz = cria)
}

/* ---- os movimentos ---- */

/** Um movimento e o ponto dele. [livre]: quando acabou a última leitura. */
@Composable
private fun Movimento(t: Tela, b: Int, central: Central, livre: Long) {
    val v = t.vista; val c = LocalCores.current; val nome = t.movimentos[b]; val p = t.ponto(b)
    fun depois(f: () -> Unit) { if (SystemClock.uptimeMillis() - livre >= GUARDA_MS) f() }
    Column(Modifier.fillMaxWidth().background(c.folha, Canto).testTag("movimento-${b + 1}").padding(14.dp, 12.dp)) {
        Row(Modifier, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) { for (k in t.ajustes!!.botoes[b]) Marca(k, 24.dp); Texto(nome, Modifier.semantics { heading() }, Letra.secao) }
        /* com o lugar dos textos guardado, aprender não muda os botões de lugar */
        Box {
            Column(Modifier.alpha(0f).clearAndSetSemantics {}) { Miudo(IDADE_MAIS_LONGA); Miudo(PONTO_MAIS_LONGO) }
            Column {
                Texto(idadeNaTela(p) ?: "Ainda não aprendido.", Modifier.testTag("movimento-${b + 1}-idade"), Letra.miudo)
                Miudo(p?.let(::pontoEmPalavras) ?: "Sem o ponto, este movimento contrai só por toque.", Modifier.testTag("movimento-${b + 1}-ponto"))
            }
        }
        Espaco(8.dp)
        Botao("Aprender", Modifier.fillMaxWidth().testTag("aprender-${b + 1}"), v.podeEnsinar(b) && t.quem != null, principal = p == null, fala = "Aprender: $nome") { depois { central.ensina(b) } }
        Espaco(8.dp)
        Botao("Experimentar sem choque", Modifier.fillMaxWidth().testTag("experimentar-${b + 1}"), v.podeEnsinar(b) && p != null, fala = "Experimentar sem choque: $nome") { depois { central.experimenta(b) } }
        Espaco(8.dp)
        Ajuste(t, b, central)
    }
}
private val PONTO_MAIS_LONGO = pontoEmPalavras(Ponto(0, 888, 888, 888, 0))
private const val IDADE_MAIS_LONGA = "Aprendido em 28/08/2028. O sinal muda de um dia para o outro: aprenda de novo antes de usar."

/** Aproxima o ponto do repouso ou do esforço. Só a pessoa muda o ponto. */
@Composable
private fun Ajuste(t: Tela, b: Int, central: Central) = Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), Arrangement.spacedBy(8.dp)) {
    val p = t.ponto(b); val nome = t.movimentos[b]; val lado = Modifier.weight(1f).fillMaxHeight()
    val agora = if (p == null) "" else ", ponto agora em ${microvolts(p.gatilho)}"
    val facil = remember { UmPorVez() }; val dificil = remember { UmPorVez() }
    Botao("Mais fácil", lado.testTag("mais-facil-${b + 1}"), t.leitorLivre && p?.maisFacil() != null, fala = "Mais fácil: $nome$agora") { if (facil.vale(SystemClock.uptimeMillis())) central.maisFacil(b) }
    Botao("Mais difícil", lado.testTag("mais-dificil-${b + 1}"), t.leitorLivre && p?.maisDificil() != null, fala = "Mais difícil: $nome$agora") { if (dificil.vale(SystemClock.uptimeMillis())) central.maisDificil(b) }
}

/* ---- na aba Sessão ---- */

/** A pessoa, o que ela já aprendeu e o caminho para a folha. */
@Composable
internal fun Aprendizado(t: Tela, abre: () -> Unit) = Column(Modifier.fillMaxWidth().background(LocalCores.current.folha).testTag("leitura").padding(14.dp, 10.dp)) {
    Texto(LEITURA, Modifier.semantics { heading() }, Letra.botao)
    Texto(quemAprendeu(t), Modifier.testTag("leitura-quem"), Letra.miudo)
    conselhoNaTela(t)?.let { Miudo(it, Modifier.testTag("leitura-antiga")) }
    Espaco(8.dp)
    Botao("Aprender o sinal", Modifier.fillMaxWidth().testTag("aprender-sinal"), faz = abre)
}

/** Durante a sessão, o ajuste do ponto de cada movimento aprendido. */
@Composable
internal fun AjusteDosPontos(t: Tela, central: Central) = Column(Modifier.fillMaxWidth().background(LocalCores.current.folha).testTag("ajuste-do-ponto").padding(14.dp, 10.dp), Arrangement.spacedBy(8.dp)) {
    for (b in t.movimentos.indices) t.ponto(b)?.let { p ->
        fun frase(n: Int) = "${t.movimentos[b]}: ponto em ${microvolts(n)}"
        LugarFixo(frase(888), Letra.corpo) { Texto(frase(p.gatilho), Modifier.testTag("ponto-${b + 1}")) }
        Ajuste(t, b, central)
    }
}

/** Acima dos botões de movimento, do começo ao fim da sessão: a escolha entre o toque e o esforço, e o sinal. [visor] falso: cede o lugar a um aviso, ver [visorFica]. [altura]: a que ele ocupa, em pontos da tela. */
@Composable
internal fun PainelDoEsforco(t: Tela, central: Central, visor: Boolean, modifier: Modifier = Modifier, altura: (Int) -> Unit = {}) = Column(modifier.fillMaxWidth().testTag("painel")) {
    val v = t.vista
    if (visor) Column(Modifier.onSizeChanged { altura(it.height) }) { VisorDaSessao(t); Espaco(8.dp) }
    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min).selectableGroup(), Arrangement.spacedBy(8.dp)) {
        val lado = Modifier.weight(1f).fillMaxHeight()
        OpcaoCurta("Por toque", !v.porEsforco, "jeito-toque", lado, v.podeEscolherEsforco) { central.porEsforco(false) }
        OpcaoCurta("Por esforço", v.porEsforco, "jeito-esforco", lado, v.podeEscolherEsforco) { central.porEsforco(true) }
    }
}

@Composable
private fun VisorDaSessao(t: Tela) {
    val v = t.vista; val aberta = v.janela != null
    val recado = t.recado ?: dicaDoEsforco(t)
    val longos = remember { recadosLongos(Pedido.ESCUTAR, 1) }
    Box(Modifier.fillMaxWidth().testTag("visor-sessao").semantics { liveRegion = if (aberta) LiveRegionMode.Assertive else LiveRegionMode.Polite; contentDescription = v.ordemDaVez ?: recado }) {
        Column(if (aberta) Modifier else Modifier.alpha(0f).clearAndSetSemantics {}) {
            Ordem(v, Letra.titulo)
            Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
                BarraDoSinal(v, Modifier.weight(1f).height(26.dp))
                LugarFixo(SINAL_MAIS_LONGO, Letra.miudo, Alignment.CenterEnd) { Texto(sinalEmNumero(v), Modifier.testTag("sinal"), Letra.miudo) }
            }
        }
        LugarFixo("", Letra.miudo, outros = longos) { if (!aberta) Texto(recado, Modifier.clearAndSetSemantics {}, Letra.miudo) }
    }
}
