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
    Espaco()
    for (p in Programas.todos) {
        val este = aberto == p.codigo
        HorizontalDivider(thickness = 2.dp, color = LocalCores.current.linha)
        Row(
            Modifier.fillMaxWidth().heightIn(min = ALTURA).testTag("programa-${p.codigo}").clickable(role = Role.Button) { aberto = if (este) null else p.codigo }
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
        p.observacao?.let { Fato("Atenção:", it) }
        Miudo(p.fonte)
        if (p.etapas.isNotEmpty()) {
            Texto("Etapa do estudo", estilo = Letra.botao)
            Opcoes { p.etapas.forEachIndexed { i, e -> Opcao(e.nome, etapa == i, "etapa-$i", pode) { etapa = i } } }
        }
        if (atual != null && atual.etapa == etapa) {
            Texto(if (t.vista.fase?.energizada == true) "Em uso agora." else if (pode) "Carregado. A corrente começa em zero." else "Carregado.", Modifier.testTag("carregado"), Letra.botao)
            Botao("Ver os ajustes", Modifier.fillMaxWidth().testTag("ver-ajustes"), faz = ajustar)
        } else Botao(if (atual == null) "Carregar este programa" else "Trocar para esta etapa", Modifier.fillMaxWidth().testTag("carregar"), pode, principal = true) { central.escolhe(p.codigo, etapa) }
    }
}

@Composable
private fun Fato(nome: String, texto: String) =
    Text(buildAnnotatedString { withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(nome) }; append(" $texto") }, color = LocalCores.current.tinta, style = Letra.corpo)
