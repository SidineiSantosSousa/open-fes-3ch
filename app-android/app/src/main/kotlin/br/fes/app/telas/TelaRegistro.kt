package br.fes.app.telas

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.HorizontalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import br.fes.app.Central
import br.fes.app.Linha
import br.fes.app.Tela
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

private val DIA = DateTimeFormatter.ofPattern("dd/MM/yyyy")
private val HORA = DateTimeFormatter.ofPattern("HH:mm:ss")
private const val POR_VEZ = 60

/** Do mais novo para o mais velho. */
@Composable
fun TelaRegistro(t: Tela, central: Central) = Corpo {
    val linhas = remember(t.registro) { t.registro.sortedBy { it.quando }.asReversed() }
    var quantas by rememberSaveable { mutableIntStateOf(POR_VEZ) }
    if (linhas.isEmpty()) { Texto("Nada registrado ainda.", Modifier.testTag("registro-vazio")); return@Corpo }
    val zona = ZoneId.systemDefault()
    for ((dia, doDia) in linhas.take(quantas).groupBy { DIA.format(Instant.ofEpochMilli(it.quando).atZone(zona)) }) {
        Espaco(8.dp)
        Secao(dia, linha = false)
        for (l in doDia) UmaLinha(l, HORA.format(Instant.ofEpochMilli(l.quando).atZone(zona)))
    }
    if (linhas.size > quantas) { Espaco(); Botao("Mostrar mais antigas", Modifier.fillMaxWidth().testTag("mais-antigas")) { quantas += POR_VEZ } }
    Espaco()
    Miudo("O registro fica só neste celular.")
    Espaco(8.dp)
    ComPergunta("Apagar o registro", "Apagar todas as linhas? Não dá para desfazer.", "Apagar", "apagar-registro") { central.limpaRegistro() }
}

@Composable
private fun UmaLinha(l: Linha, hora: String) {
    Row(Modifier.fillMaxWidth().testTag(if (l.grave) "linha-grave" else "linha").semantics(mergeDescendants = true) {}.padding(vertical = 8.dp), Arrangement.spacedBy(10.dp)) {
        if (l.grave) Placa()
        Column {
            Texto(if (l.grave) "$hora, grave" else hora, estilo = Letra.botao, cor = if (l.grave) LocalCores.current.graveTexto else LocalCores.current.suave)
            Texto(l.texto)
        }
    }
    HorizontalDivider(color = LocalCores.current.linha)
}
