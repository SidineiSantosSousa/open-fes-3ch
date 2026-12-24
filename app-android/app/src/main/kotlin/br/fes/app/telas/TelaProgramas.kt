package br.fes.app.telas

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Tela
import br.fes.nucleo.Programa
import br.fes.nucleo.Programas

@Composable
fun TelaProgramas(t: Tela, central: Central, ajustar: () -> Unit) = Corpo {
    var aberto by rememberSaveable { mutableStateOf(t.escolha?.programa) }
    Texto("Registros de estudos, não recomendação", Modifier.testTag("nao-recomendacao"), Letra.secao)
    Texto("A escolha cabe a um profissional de saúde. $BANCADA")
    porqueNaoMexe(t.vista)?.let { Espaco(8.dp); Texto(it, Modifier.testTag("porque-travado"), Letra.botao) }
    for (g in Programas.grupos) {
        val programas = Programas.todos.filter { it.grupo == g.codigo }
        if (programas.isEmpty()) continue
        Secao(g.nome)
        g.resumo?.let { Texto(it, Modifier.testTag("resumo-${g.codigo}")); Espaco(8.dp) }
        for (p in programas) Linha(p, t, central, aberto == p.codigo, { aberto = it }, ajustar)
    }
    Secao("Sem estudo")
    Linha(Programas.LIVRE, t, central, aberto == Programas.LIVRE.codigo, { aberto = it }, ajustar)
    Secao("Palavras destes textos")
    Texto(Programas.palavras, Modifier.testTag("palavras"))
}

@Composable
private fun Linha(p: Programa, t: Tela, central: Central, este: Boolean, abre: (String?) -> Unit, ajustar: () -> Unit) {
    HorizontalDivider(color = LocalCores.current.linha)
    Row(
        Modifier.fillMaxWidth().heightIn(min = ALTURA).testTag("programa-${p.codigo}").clickable(role = Role.Button) { abre(if (este) null else p.codigo) }
            .semantics { stateDescription = if (este) "Aberto" else "Fechado" }.padding(vertical = 10.dp),
        Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Texto(p.nome, estilo = Letra.botao)
            if (t.escolha?.programa == p.codigo) Miudo(if (t.escolha.alterada) "Carregado, alterado por você" else "Carregado", Modifier.testTag("marca-carregado"))
        }
        Texto(if (este) "Fechar" else "Ler", estilo = Letra.botao, cor = LocalCores.current.suave)
    }
    if (este) Detalhe(p, t, central, ajustar)
}

@Composable
private fun Detalhe(p: Programa, t: Tela, central: Central, ajustar: () -> Unit) {
    val pode = t.vista.podeProgramar
    val atual = t.escolha?.takeIf { it.programa == p.codigo }
    var etapa by rememberSaveable(p.codigo) { mutableIntStateOf(atual?.etapa ?: 0) }
    Column(Modifier.fillMaxWidth().background(LocalCores.current.folha).padding(14.dp), Arrangement.spacedBy(10.dp)) {
        Texto(p.para)
        if (p.dose.isNotEmpty()) Fato("No estudo:", p.dose)
        if (p.resultado.isNotEmpty()) Fato("Resultado:", p.resultado)
        Texto(p.onde + ".")
        p.eletrodos?.let { e ->
            DesenhoEletrodos(e)
            Texto(e.precisao.texto + " " + e.texto, Modifier.testTag("eletrodos-precisao"))
            e.fonte?.let { Miudo("Lugar tirado de: $it") }
            Miudo("É uma região aproximada, não o ponto certo para cada pessoa.")
        }
        p.observacao?.let { Fato("Atenção:", it) }
        Miudo(p.fonte)
        /* durante a sessão, sair do app esconderia o Parar todos */
        if (!p.livre && t.vista.fase?.energizada != true) { val navegador = LocalUriHandler.current; Botao("Abrir o estudo", Modifier.fillMaxWidth().testTag("abrir-estudo")) { runCatching { navegador.openUri(p.link) } } }
        if (p.etapas.isNotEmpty()) {
            Texto("Etapa do estudo", estilo = Letra.botao)
            Opcoes { p.etapas.forEachIndexed { i, e -> Opcao(e.nome, etapa == i, "etapa-$i", pode) { etapa = i } } }
        }
        p.pulsos(etapa)?.let { Fato("Pulsos:", it, "pulsos") }
        if (atual != null && atual.etapa == etapa) {
            Texto(if (t.vista.fase?.energizada == true) "Em uso agora." else if (pode) "Carregado. A corrente começa em zero." else "Carregado.", Modifier.testTag("carregado"), Letra.botao)
            Botao("Ver os ajustes", Modifier.fillMaxWidth().testTag("ver-ajustes"), faz = ajustar)
        } else Botao(if (atual == null) "Carregar este programa" else "Trocar para esta etapa", Modifier.fillMaxWidth().testTag("carregar"), pode, principal = true) { central.escolhe(p.codigo, etapa) }
    }
}

@Composable
private fun Fato(nome: String, texto: String, tag: String = "") =
    Text(buildAnnotatedString { withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(nome) }; append(" $texto") }, Modifier.testTag(tag), color = LocalCores.current.tinta, style = Letra.corpo)
