package br.fes.app.telas

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Tela
import br.fes.nucleo.AREA_MAX
import br.fes.nucleo.AjusteCanal
import br.fes.nucleo.Ajustes
import br.fes.nucleo.CANAIS
import br.fes.nucleo.Campo
import br.fes.nucleo.Escolha
import br.fes.nucleo.Programa

@Composable
fun TelaAjustar(t: Tela, central: Central, programas: () -> Unit) = Corpo {
    val e = t.escolha
    if (e == null) {
        Texto("Nenhum programa escolhido.", estilo = Letra.secao)
        Espaco(8.dp)
        Botao("Ver programas", Modifier.fillMaxWidth().testTag("ver-programas"), faz = programas)
        return@Corpo
    }
    val porque = porqueNaoMexe(t.vista)
    val pode = porque == null
    val livre = pode && !t.travado
    /* durante a sessão vale o que está no aparelho */
    val a = t.vista.emUso ?: e.ajustes
    Texto(nomeDoPrograma(e), Modifier.semantics { heading() }, Letra.secao)
    if (e.alterada) Miudo("Alterado por você", Modifier.testTag("alterado"))
    Espaco(8.dp)
    Texto(porque ?: if (t.travado) travado(e) else "Destravado. O que você mudar fica marcado.", Modifier.testTag("porque-travado"))
    Espaco(8.dp)
    Botao(if (t.travado) "Destravar ajustes" else "Travar ajustes", Modifier.fillMaxWidth().testTag("trava"), pode) { central.destrava(t.travado) }
    if (e.alterada) { Espaco(8.dp); ComPergunta("Voltar aos valores do estudo", "O que você mudou neste programa será apagado. As áreas dos eletrodos ficam. Voltar?", "Voltar", "volta-estudo", livre) { central.voltaAoEstudo() } }

    if (e.registro.opcoesFase.isNotEmpty()) LeituraDaFase(e, pode, central)

    Secao("Canais")
    for (c in a.canais.indices) ParteDoCanal(e, a, c, pode, livre, central)

    Secao("Como cada contração começa")
    e.mudouNoModo()?.let { Miudo(it, Modifier.testTag("modo-mudou")); Espaco(6.dp) }
    if (livre) Opcoes {
        Opcao("O ciclo se repete sozinho", !a.porToque, "modo-ciclo") { central.muda(e.ajustes.copy(porToque = false)) }
        Opcao("Espera um toque seu", a.porToque, "modo-toque", nota = "Cada movimento tem um botão na sessão. O mesmo botão solta antes da hora.") { central.muda(e.ajustes.copy(porToque = true)) }
    } else Texto(if (a.porToque) "Cada contração espera um toque seu." else "O ciclo se repete sozinho.", Modifier.testTag("modo"), Letra.botao)

    Secao(if (a.porToque) "Uma contração" else "Um ciclo")
    Ciclo(a, e.registro)

    Secao("Valores para todos os canais")
    for (c in Campo.entries) {
        val nota = e.procedencia(c)
        val vazio = if (e.registro.livre || c == Campo.FASE && e.registro.faseImpressa != null || c in e.registro.faixas) "vazio" else "não informado no estudo"
        if (livre) NumeroDe(c, a[c], nota ?: if (a[c] == null) "Agora: $vazio." else null, a.nome(c)) { central.muda(e.ajustes.com(c, it)) }
        else Valor(a.nome(c), a[c]?.let(c::comUnidade) ?: vazio, nota, tagDe(c), a[c] == null)
    }
    Contas(t, a)
}

/** O que dá para mudar com os ajustes travados, ou por que é preciso destravar. */
private fun travado(e: Escolha) = "Travado. " + when {
    Campo.entries.any { e.ajustes[it] == null && !(it == Campo.FASE && e.registro.faseImpressa != null) } -> "Faltam valores que você precisa digitar: toque em Destravar ajustes."
    e.registro.opcoesFase.isEmpty() -> "Só a área dos eletrodos pode mudar."
    else -> "Só a área dos eletrodos e a leitura da duração da fase podem mudar."
}

/** O artigo não diz se a duração é de cada fase ou do pulso inteiro. Quem decide é a pessoa; a menor carga vem primeiro. */
@Composable
private fun LeituraDaFase(e: Escolha, pode: Boolean, central: Central) {
    val impressa = e.registro.faseImpressa!!
    Secao("Duração da fase")
    Texto("O estudo informa $impressa µs, sem dizer se é cada fase ou o pulso inteiro. Como usar?")
    Espaco(8.dp)
    Opcoes {
        for ((us, aceita) in e.registro.opcoesFase) {
            val leitura = if (us == impressa) "Como se fosse o valor de cada fase. O dobro da carga da outra leitura." else "Como se fosse o pulso inteiro. Menor carga."
            Opcao("$us µs por fase", aceita && e.ajustes.fase == us && e.faseEscolhida == us, "fase-$us", pode && aceita,
                if (aceita) leitura else "Não dá para usar: o aparelho não faz fase menor que ${Campo.FASE.min} µs.") { central.leituraDaFase(us) }
        }
    }
}

@Composable
private fun ParteDoCanal(e: Escolha, a: Ajustes, c: Int, pode: Boolean, livre: Boolean, central: Central) {
    val k = a.canais[c]
    val tag = "canal-${c + 1}"
    val muda = { x: AjusteCanal -> central.muda(e.ajustes.comCanal(c, x)); Unit }
    Row(Modifier.fillMaxWidth().padding(top = 10.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Marca(c, 24.dp)
        Texto("Canal ${c + 1}, ${if (k.ativo) "na sessão" else "fora da sessão"}", Modifier.semantics { heading() }, Letra.botao)
    }
    e.mudouNoCanal(c)?.let { Miudo(it, Modifier.testTag("$tag-mudou")) }
    if (livre) {
        Espaco(8.dp)
        Botao(if (k.ativo) "Tirar o canal ${c + 1} da sessão" else "Incluir o canal ${c + 1} na sessão", Modifier.fillMaxWidth().testTag("$tag-incluir")) { muda(k.copy(ativo = !k.ativo)) }
    }
    if (!k.ativo) return
    if (pode) Numero("Área do eletrodo do canal ${c + 1}", "cm²", k.areaCm2, 1, AREA_MAX, 1, "de 1 a $AREA_MAX cm²", "$tag-area", Int::toString, { x -> x.trim().toIntOrNull()?.takeIf { it in 1..AREA_MAX } },
        "Leia em cm² na embalagem do eletrodo. Com carga de teste, use a do eletrodo que ela imita.", true) { muda(k.copy(areaCm2 = it)) }
    else Valor("Área do eletrodo", k.areaCm2?.let { "$it cm²" } ?: "vazia", tag = "$tag-area", falta = k.areaCm2 == null)
    val s = Campo.LIGADO
    val fim = a.ciclo?.let { (it - a.ligado!!).coerceAtLeast(0) } ?: Campo.REPOUSO.max
    if (livre && a.porToque) {
        Texto("Botão que liga o canal ${c + 1}")
        Espaco(6.dp)
        Opcoes { for (b in 0 until CANAIS) Opcao(e.registro.movimentos.getOrNull(b) ?: "Botão ${b + 1}", k.botao == b, "$tag-botao-${b + 1}") { muda(k.copy(botao = b)) } }
        Espaco(6.dp)
    }
    if (livre) Numero(if (a.porToque) "Espera do canal ${c + 1} depois do toque" else "Começo do canal ${c + 1} no ciclo", s.unidade, k.inicio, 0, fim, 5, "de 0 a ${s.comUnidade(fim)}", "$tag-inicio", s::mostra, { x -> decimos(x)?.takeIf { it in 0..fim } },
        "Começos diferentes ligam um canal depois do outro.") { muda(k.copy(inicio = it)) }
    else Valor(if (a.porToque) "Espera depois do toque" else "Começa no ciclo em", s.comUnidade(k.inicio), tag = "$tag-inicio")
}

/** Segundos digitados, com até uma casa, em décimos. */
private fun decimos(texto: String): Int? = try { texto.trim().replace(',', '.').toBigDecimalOrNull()?.movePointRight(1)?.intValueExact() } catch (_: ArithmeticException) { null }

/** Os canais num ciclo. O desenho é só para ver; as frases embaixo dizem o mesmo. */
@Composable
private fun Ciclo(a: Ajustes, registro: Programa) {
    val cores = LocalCores.current
    val ciclo = a.ciclo
    val ativos = a.canais.indices.filter { a.canais[it].ativo }
    if (ciclo == null || ativos.isEmpty()) { Texto("O desenho aparece quando houver um canal na sessão, tempo ligado e repouso."); return }
    val ligado = a.ligado!!
    val rampas = (a.subida ?: ligado) + (a.descida ?: ligado) <= ligado
    val sobe = if (rampas) a.subida!! else 0
    val desce = if (rampas) a.descida!! else 0
    Column(Modifier.fillMaxWidth().background(cores.folha).padding(12.dp).clearAndSetSemantics { }) {
        for ((b, grupo) in (if (a.porToque) a.botoes else listOf(ativos)).withIndex()) {
            if (a.porToque) Miudo("Toque em \"${registro.movimento(a, b)}\"")
            for (c in grupo) Curva(a, c, ciclo, ligado, sobe, desce)
        }
        Row(Modifier.fillMaxWidth().padding(start = 32.dp), Arrangement.SpaceBetween) { Miudo("0 s"); Miudo(Campo.LIGADO.comUnidade(ciclo)) }
    }
    Espaco(8.dp)
    cicloEmPalavras(a)?.let { Texto(it, Modifier.testTag("ciclo-texto")) }
    for (c in ativos) canalEmPalavras(a, a.canais[c])?.let { Espaco(6.dp); Texto("Canal ${c + 1}. $it") }
    if (!rampas) { Espaco(6.dp); Miudo("Rampas ainda sem valor, ou maiores que o tempo ligado.") }
}

/** Um canal no desenho: rampa, tempo firme e rampa. */
@Composable
private fun Curva(a: Ajustes, c: Int, ciclo: Int, ligado: Int, sobe: Int, desce: Int) {
    val cores = LocalCores.current
    Row(Modifier.fillMaxWidth().padding(vertical = 4.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        Marca(c, 22.dp)
        Canvas(Modifier.weight(1f).height(44.dp)) {
            fun x(d: Int) = size.width * d / ciclo
            val base = size.height - 1.dp.toPx(); val alto = 4.dp.toPx()
            val inicio = a.canais[c].inicio; val fim = inicio + ligado
            drawLine(cores.suave, Offset(0f, base), Offset(size.width, base), 2.dp.toPx())
            if (fim <= ciclo) drawPath(Path().apply { moveTo(x(inicio), base); lineTo(x(inicio + sobe), alto); lineTo(x(fim - desce), alto); lineTo(x(fim), base); close() }, cores.canais[c])
        }
    }
}

@Composable
private fun Contas(t: Tela, a: Ajustes) {
    val f = a.frequencia
    val fase = a.fase
    val usadas = if (t.vista.atual && fase != null) t.vista.corrente.withIndex().filter { it.value > 0 } else emptyList()
    if (f == null && usadas.isEmpty()) return
    Secao("Contas")
    if (f != null) Texto("Um pulso a cada ${comVirgula(1000.0 / f, 1)} ms.")
    for ((c, ca) in usadas) {
        val carga = ca / 100.0 * fase!! / 1000
        Texto("Canal ${c + 1}, pela corrente pedida: ${comVirgula(carga, 2)} µC por fase" + (a.canais[c].areaCm2?.let { ", ${comVirgula(carga / it, 3)} µC/cm²" } ?: "") + ".", Modifier.testTag("carga-${c + 1}"))
    }
}
