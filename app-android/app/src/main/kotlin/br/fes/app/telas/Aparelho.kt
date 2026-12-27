package br.fes.app.telas

import android.Manifest
import android.app.NotificationManager
import android.bluetooth.BluetoothAdapter
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import br.fes.app.Achado
import br.fes.app.CANAL_LIGACAO
import br.fes.app.Central
import br.fes.app.Demonstracao
import br.fes.app.Modo
import br.fes.app.Radio
import br.fes.app.Tela
import br.fes.nucleo.CANAIS
import br.fes.nucleo.Controle
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Recusa

/** Para onde ir a partir das telas de aparelho. */
class Caminhos(val camera: () -> Unit, val digitar: () -> Unit, val sessao: () -> Unit)

@Composable
fun TelaInicio(central: Central, caminhos: Caminhos) = Corpo {
    Texto("Estimulador de três canais para a mão", Modifier.semantics { heading() }, Letra.titulo)
    Espaco(8.dp)
    Texto(BANCADA, Modifier.testTag("bancada"), Letra.secao, LocalCores.current.graveTexto)
    Espaco(8.dp)
    Texto("Este app comanda a caixa por Bluetooth e precisa do código que vem com ela. Sem a caixa, você pode ver a demonstração.")
    Espaco(16.dp)
    ComoComecar(central, caminhos)
}

@Composable
private fun ComoComecar(central: Central, caminhos: Caminhos) {
    Botao("Ler o código com a câmera", Modifier.fillMaxWidth().testTag("ler-codigo"), principal = true, faz = caminhos.camera)
    Espaco(8.dp)
    Botao("Digitar o código", Modifier.fillMaxWidth().testTag("digitar-codigo"), faz = caminhos.digitar)
    Espaco(8.dp)
    Demonstracoes(central, caminhos)
}

/** Sem a caixa: a placa de hoje, ou a que também lê o músculo. */
@Composable
private fun Demonstracoes(central: Central, caminhos: Caminhos, pode: Boolean = true) {
    Botao("Ver a demonstração", Modifier.fillMaxWidth().testTag("demonstracao"), pode) { central.demonstracao(); caminhos.sessao() }
    Espaco(8.dp)
    Botao("Demonstração com leitor de músculo", Modifier.fillMaxWidth().testTag("demonstracao-leitor"), pode) { central.demonstracao(comLeitor = true); caminhos.sessao() }
}

@Composable
fun TelaDigitar(central: Central, guardou: () -> Unit) = Corpo {
    /* o código é segredo: não entra no estado que o Android guarda em disco */
    var texto by remember { mutableStateOf("") }
    var errou by remember { mutableStateOf(false) }
    val guarda = { if (central.guardaChave(texto)) guardou() else errou = true }
    Texto("Digite o código da caixa", Modifier.semantics { heading() }, Letra.titulo)
    Espaco(8.dp)
    Texto("Começa com FES1: e tem 37 letras, números e sinais. Maiúsculas e minúsculas fazem diferença.")
    Espaco()
    OutlinedTextField(
        texto, { texto = it.take(60); errou = false }, Modifier.fillMaxWidth().testTag("codigo").semantics { contentDescription = "Código da caixa" },
        textStyle = Letra.numero, isError = errou, shape = Canto,
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Password, imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { guarda() }),
    )
    if (errou) Texto("Este código não está certo. Confira letra por letra.", Modifier.testTag("codigo-erro").semantics { liveRegion = LiveRegionMode.Polite }, Letra.botao, LocalCores.current.graveTexto)
    Espaco()
    Botao("Guardar o código", Modifier.fillMaxWidth().testTag("guardar"), texto.isNotBlank(), principal = true) { guarda() }
}

@Composable
fun TelaAparelho(t: Tela, central: Central, demonstracao: Demonstracao, pedePermissoes: () -> Unit, caminhos: Caminhos) = Corpo {
    Texto("Aparelho", Modifier.semantics { heading() }, Letra.titulo)
    Espaco(8.dp)
    if (t.modo == Modo.DEMONSTRACAO) {
        Texto("Você está na demonstração. Nenhum aparelho de verdade é comandado.")
        Espaco()
        Botao("Sair da demonstração", Modifier.fillMaxWidth().testTag("desligar")) { central.desliga() }
        if (t.vista.ligacao == Ligacao.CONECTADA) Provocar(t, demonstracao)
    } else if (t.numero == null) {
        Texto("Nenhum código guardado. Escolha como começar.")
        Espaco()
        ComoComecar(central, caminhos)
    } else {
        Texto("Número ${emGrupos(t.numero)}", Modifier.testTag("numero"), Letra.numero)
        Miudo("Confira se é igual ao da etiqueta da sua caixa.")
        Espaco()
        if (t.modo == Modo.APARELHO) Conversa(t, central) else Ligar(t, central, pedePermissoes)
        if (t.radio == Radio.PRONTO) SemNotificacao(pedePermissoes)
    }
    Mao(t, central)
    if (t.modo != Modo.NENHUM) Manutencao(t, central)
    if (t.modo == Modo.NENHUM && t.numero != null) {
        Secao("Outras opções")
        val duvida = t.vista.podeParar
        if (duvida) { Texto("Não sei se o aparelho parou. Antes, reconecte, ou aperte o botão vermelho da caixa e toque em \"Já apertei\".", Modifier.testTag("duvida"), Letra.botao); Espaco(8.dp) }
        Demonstracoes(central, caminhos, !duvida)
        Espaco(8.dp)
        ComPergunta("Esquecer este aparelho", "Para conectar de novo, será preciso ler o código outra vez. Esquecer?", "Esquecer", "esquecer", !duvida) { central.esqueceAparelho() }
    }
}

/** Sem esta permissão não há "Parar todos" fora da tela do app, e a pessoa tem de saber. */
@Composable
private fun SemNotificacao(pede: () -> Unit) {
    val contexto = LocalContext.current
    val semPermissao = { Build.VERSION.SDK_INT >= 33 && ContextCompat.checkSelfPermission(contexto, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED }
    /* permitidas, mas desligadas nos ajustes do Android: pedir a permissão de novo não resolve */
    val desligada = { contexto.getSystemService(NotificationManager::class.java).let { !it.areNotificationsEnabled() || it.getNotificationChannel(CANAL_LIGACAO)?.importance == NotificationManager.IMPORTANCE_NONE } }
    var pedir by remember { mutableStateOf(semPermissao()) }
    var ajustar by remember { mutableStateOf(desligada()) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { pedir = semPermissao(); ajustar = desligada() }
    if (!pedir && !ajustar) return
    Espaco()
    Texto("As notificações do app estão desligadas. Com o app fora da tela, \"Parar todos\" não aparece: só o botão vermelho da caixa para na hora.", Modifier.testTag("sem-notificacao"))
    Espaco(8.dp)
    Botao(if (pedir) "Permitir as notificações" else "Abrir os ajustes de notificação", Modifier.fillMaxWidth().testTag("permitir-notificacao")) {
        if (pedir) pede() else contexto.startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, contexto.packageName))
    }
}

/** Ligação aberta ou se abrindo. */
@Composable
private fun Conversa(t: Tela, central: Central) {
    val v = t.vista
    val conectado = v.ligacao == Ligacao.CONECTADA
    val recusa = v.recusa
    if (conectado) Texto("Conectado.", estilo = Letra.secao)
    else if (recusa != null) {
        val pareia = recusa == Recusa.APERTE_PAREAR
        Texto(recusa.texto, Modifier.testTag("recusa").semantics { liveRegion = LiveRegionMode.Assertive }, if (pareia) Letra.titulo else Letra.secao)
        if (pareia) Texto("Depois disso, a caixa aceita um celular novo por 60 segundos e o app conecta. Se o tempo passar, segure o botão de novo.", Modifier.padding(top = 8.dp))
    } else Texto("Conectando. Deixe o celular perto da caixa.", Modifier.semantics { liveRegion = LiveRegionMode.Polite }, Letra.secao)
    Espaco()
    if (conectado && v.podeParar) { Miudo("Desconectar também para a sessão, sem a rampa."); Espaco(6.dp) }
    Botao(if (conectado) "Desconectar" else "Cancelar", Modifier.fillMaxWidth().testTag("desligar")) { central.desliga() }
}

@Composable
private fun Ligar(t: Tela, central: Central, pedePermissoes: () -> Unit) {
    val contexto = LocalContext.current
    val ligaBluetooth = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { central.confereRadio() }
    when (t.radio) {
        Radio.NAO_TEM -> Texto("Este celular não tem o Bluetooth que a caixa usa. Aqui só dá para ver a demonstração.", Modifier.testTag("radio"))
        Radio.SEM_PERMISSAO -> {
            Texto("O app precisa da sua permissão para usar o Bluetooth.", Modifier.testTag("radio"))
            Espaco(8.dp)
            Botao("Permitir o Bluetooth", Modifier.fillMaxWidth().testTag("permitir"), principal = true, faz = pedePermissoes)
        }
        Radio.DESLIGADO -> {
            Texto("O Bluetooth do celular está desligado.", Modifier.testTag("radio"))
            Espaco(8.dp)
            Botao("Ligar o Bluetooth", Modifier.fillMaxWidth().testTag("ligar-bluetooth"), principal = true) {
                val pode = ContextCompat.checkSelfPermission(contexto, Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED
                ligaBluetooth.launch(Intent(if (pode) BluetoothAdapter.ACTION_REQUEST_ENABLE else Settings.ACTION_BLUETOOTH_SETTINGS))
            }
        }
        Radio.PRONTO -> Busca(t, central)
    }
}

@Composable
private fun Busca(t: Tela, central: Central) {
    Texto(if (t.conhecido) "Para conectar, use o botão embaixo. Se ele não achar a caixa, procure de novo." else "Ligue a caixa e deixe o celular perto dela.")
    Espaco(8.dp)
    Botao(if (t.procurando) "Parar de procurar" else "Procurar a caixa", Modifier.fillMaxWidth().testTag("procurar"), principal = !t.conhecido && !t.procurando && t.achados.isEmpty()) {
        if (t.procurando) central.paraDeProcurar() else central.procura()
    }
    if (t.procurando) Texto("Procurando por perto.", Modifier.padding(top = 8.dp).semantics { liveRegion = LiveRegionMode.Polite })
    val (caixas, outros) = t.achados.partition { it.parece }
    if (caixas.isNotEmpty()) { Espaco(); Texto("Toque na sua caixa:", estilo = Letra.botao); for (a in caixas) UmAchado(a, central) }
    else if (t.procurou) {
        Espaco()
        Texto("Não encontrei a caixa.", Modifier.testTag("nao-achei").semantics { liveRegion = LiveRegionMode.Polite }, Letra.secao)
        Texto("Veja se ela está ligada, chegue o celular perto dela e procure de novo.")
    }
    /* a busca vê também os aparelhos dos vizinhos: eles não podem parecer a caixa */
    if (outros.isEmpty()) return
    var abertos by rememberSaveable { mutableStateOf(false) }
    Espaco()
    Botao(if (abertos) "Esconder os outros aparelhos" else "Ver outros aparelhos por perto", Modifier.fillMaxWidth().testTag("outros")) { abertos = !abertos }
    if (!abertos) return
    Espaco(8.dp)
    Texto("Nenhum destes se identificou como a caixa. Se souber que um deles é ela, toque nele: o app confere o código antes de comandar.")
    for (a in outros) UmAchado(a, central)
}

@Composable
private fun UmAchado(a: Achado, central: Central) {
    Espaco(8.dp)
    Botao((a.nome ?: "Sem nome") + "\n" + (if (a.parece) "Parece ser a caixa. " else "") + sinalEmPalavras(a.sinal) + ".", Modifier.fillMaxWidth().testTag("achado-${a.endereco}")) { central.liga(a.endereco) }
}

/** Situações que a caixa fictícia sabe imitar. */
@Composable
private fun Provocar(t: Tela, d: Demonstracao) {
    Secao("Provocar situações")
    if (t.vista.temLeitor) {
        Texto("Fazer força com um músculo fictício, por canal. Faça na hora em que a tela pedir, e relaxe depois. No aprendizado, ele segue a tela sozinho:")
        for (c in 0 until CANAIS) { Espaco(8.dp); Opcao("Fazer força no ${c + 1}", c in t.forca, "demo-forca-${c + 1}", papel = Role.Checkbox) { d.fazForca(c, c !in t.forca) } }
        Espaco()
    }
    BotaoDeMentira(d)
    Espaco()
    Texto("Soltar e prender um eletrodo fictício. Como na placa, com pouca corrente o aviso pode não aparecer:")
    for (c in 0 until CANAIS) {
        Espaco(8.dp)
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
            Botao("Soltar no ${c + 1}", Modifier.weight(1f).testTag("demo-solta-${c + 1}")) { d.eletrodoSolto(c, true) }
            Botao("Prender no ${c + 1}", Modifier.weight(1f).testTag("demo-prende-${c + 1}")) { d.eletrodoSolto(c, false) }
        }
    }
}

@Composable
private fun Mao(t: Tela, central: Central) {
    Secao("Mão que toca o celular")
    Opcoes {
        Opcao("Esquerda", t.esquerda, "mao-esquerda") { central.maoEsquerda(true) }
        Opcao("Direita", !t.esquerda, "mao-direita") { central.maoEsquerda(false) }
    }
}

@Composable
private fun Manutencao(t: Tela, central: Central) {
    var aberta by rememberSaveable { mutableStateOf(false) }
    Secao("Manutenção")
    Botao(if (aberta) "Esconder os números" else "Mostrar os números", Modifier.fillMaxWidth().testTag("manutencao")) { aberta = !aberta }
    if (!aberta) return
    val v = t.vista
    val e = v.estado?.takeIf { v.atual }
    if (e == null) { Espaco(8.dp); Texto("Sem leitura agora: o aparelho não está respondendo.", Modifier.testTag("sem-leitura")); return }
    Valor("Entrada", "${e.entradaMv} mV", "O aparelho só arma com 10500 a 13500 mV.", "man-entrada")
    Valor("PAR", "${e.parMv} mV", "Tensão depois do botão de parada.", "man-par")
    Valor("SAI", "${e.saiMv} mV", "Tensão que vai para os canais.", "man-sai")
    Valor("Pulsos pulados", "${e.pulsosPulados}", tag = "man-pulados")
    Valor("Mensagens recusadas", "${e.quadrosRecusados}", tag = "man-recusadas")
    Valor("Correção em uso", "${e.correcaoMv} mV", tag = "man-correcao")
    Espaco()
    Texto("Calibrar a correção", Modifier.semantics { heading() }, Letra.botao)
    Texto("Corrige a diferença de leitura entre PAR e SAI nesta placa. Mude só na bancada, com multímetro. O valor fica gravado no aparelho.")
    if (!v.livre || v.fase != Fase.ESPERA) { Espaco(6.dp); Texto("Só dá para calibrar com o aparelho parado.", Modifier.testTag("calibrar-porque"), Letra.botao); return }
    val max = Controle.CALIBRA_MAX
    var novo by rememberSaveable(e.correcaoMv) { mutableIntStateOf(e.correcaoMv) }
    Numero("Correção nova", "mV", novo, -max, max, 1, "de -$max a $max mV", "calibrar", Int::toString, { x -> x.trim().toIntOrNull()?.takeIf { it in -max..max } }, sinal = true) { novo = it }
    Espaco(8.dp)
    Botao("Gravar no aparelho", Modifier.fillMaxWidth().testTag("calibrar-gravar"), novo != e.correcaoMv) { central.calibra(novo) }
}
