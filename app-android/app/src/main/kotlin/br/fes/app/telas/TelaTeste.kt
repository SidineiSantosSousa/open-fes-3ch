package br.fes.app.telas

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import br.fes.app.Demonstracao
import br.fes.app.Modo
import br.fes.app.Tela
import br.fes.nucleo.Estado
import br.fes.nucleo.Fase
import br.fes.nucleo.Motivo
import br.fes.nucleo.Vista

/** Teste de partida. Quem começa é o botão de ação, embaixo; aqui fica a confirmação que ele exige. */
@Composable
fun TelaTeste(t: Tela, vazio: Boolean, confirma: (Boolean) -> Unit, demonstracao: Demonstracao) = Corpo {
    val v = t.vista
    val e = v.estado
    if (v.fase != Fase.TESTE) { Texto("Teste de partida", Modifier.semantics { heading() }, Letra.titulo); Espaco(8.dp) }
    if (!v.atual || e == null) { Texto("Sem notícia do aparelho. Conecte para fazer o teste.", Modifier.testTag("desconhecido")); return@Corpo }
    if (v.fase == Fase.TESTE) {
        Andamento(e)
        if (t.modo == Modo.DEMONSTRACAO) { Espaco(20.dp); BotaoDeMentira(demonstracao) }
        return@Corpo
    }
    Resultado(v, e)
    if (v.fase == Fase.ESPERA && !e.testeFeito) {
        Texto("O aparelho confere as próprias proteções antes da primeira sessão. No meio, o app pede para você apertar o botão vermelho da caixa.")
        Espaco()
        Opcao("Não há nada ligado nas saídas", vazio, "confirmar-vazio", nota = "Tire os cabos das três saídas e só então toque aqui.", papel = Role.Checkbox) { confirma(!vazio) }
        faltaNoAparelho(v, paraArmar = false)?.let { Espaco(); Texto(it, Modifier.testTag("falta"), Letra.botao) }
    }
}

@Composable
private fun Resultado(v: Vista, e: Estado) {
    if (v.fase == Fase.FALHA || (!e.testeFeito && falhouNoTeste(e.motivo))) {
        Texto("O teste não passou", Modifier.testTag("teste-falhou"), Letra.secao, LocalCores.current.graveTexto)
        Texto(Motivo.texto(e.motivo, e.canalMotivo))
        Motivo.oQueFazer(e.motivo)?.let { Texto(it, Modifier.padding(top = 6.dp), Letra.botao) }
        Espaco(16.dp)
    } else if (e.testeFeito) {
        Texto("O teste passou", Modifier.testTag("teste-passou"), Letra.secao, LocalCores.current.ok)
        Texto("Já dá para armar a sessão.")
    }
}

@Composable
private fun Andamento(e: Estado) {
    Texto("Passo ${e.passoTeste} de 9", Modifier.testTag("passo"), Letra.secao)
    Espaco(8.dp)
    Column(Modifier.testTag(if (e.passoTeste == 4) "aperte" else "fazendo").semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Assertive }) {
        if (e.passoTeste == 4) Texto(if (e.paradaApertada) "Agora solte o botão." else "Aperte o botão vermelho da caixa. Depois solte.", estilo = Letra.corrente, cor = LocalCores.current.graveTexto)
        else Texto(passoDoTeste(e.passoTeste), estilo = Letra.titulo)
    }
    if (e.passoTeste >= 5) { Espaco(); Texto("Os passos de 5 a 9 se repetem em cada um dos três canais.") }
}

/** Só na demonstração: faz as vezes do botão vermelho da caixa. */
@Composable
fun BotaoDeMentira(d: Demonstracao) {
    Texto("Na demonstração, estes botões fazem o papel do botão vermelho:")
    Espaco(8.dp)
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
        Botao("Apertar", Modifier.weight(1f).testTag("demo-apertar")) { d.botaoParada(true) }
        Botao("Soltar", Modifier.weight(1f).testTag("demo-soltar")) { d.botaoParada(false) }
    }
}
