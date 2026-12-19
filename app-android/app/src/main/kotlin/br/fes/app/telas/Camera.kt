package br.fes.app.telas

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.LocalLifecycleOwner
import br.fes.app.Central
import br.fes.app.LeitorQr
import java.util.concurrent.Executors

@Composable
fun TelaCamera(central: Central, digitar: () -> Unit, guardou: () -> Unit) = Corpo {
    val contexto = LocalContext.current
    val activity = LocalActivity.current
    val confere = { ContextCompat.checkSelfPermission(contexto, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED }
    var pode by remember { mutableStateOf(confere()) }
    var pediu by rememberSaveable { mutableStateOf(false) }
    var errado by remember { mutableStateOf(false) }
    var defeito by remember { mutableStateOf(false) }
    val pede = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { pode = it; pediu = true }
    LaunchedEffect(Unit) { if (!pode && !pediu) pede.launch(Manifest.permission.CAMERA) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { pode = confere() }   /* voltou das configurações */

    Texto("Leia o código da caixa", Modifier.semantics { heading() }, Letra.titulo)
    Espaco(8.dp)
    when {
        defeito -> Texto("A câmera não abriu. Digite o código.", Modifier.testTag("camera-defeito"))
        pode -> {
            Texto("Aponte para o quadrado preto e branco. O app lê sozinho.")
            if (errado) Texto("O código lido não é da caixa. Procure outro na etiqueta.", Modifier.testTag("camera-errado").semantics { liveRegion = LiveRegionMode.Polite }, Letra.botao, LocalCores.current.graveTexto)
            Espaco(8.dp)
            Visor({ defeito = true }) { if (central.guardaChave(it)) guardou() else errado = true }
        }
        pediu -> {
            /* negada de vez, o Android não pergunta mais: só resta abrir as configurações */
            val pergunta = activity != null && ActivityCompat.shouldShowRequestPermissionRationale(activity, Manifest.permission.CAMERA)
            Texto("O app está sem permissão para usar a câmera. Você pode permitir ou digitar o código.", Modifier.testTag("camera-negada"))
            Espaco()
            Botao(if (pergunta) "Permitir a câmera" else "Abrir as configurações do app", Modifier.fillMaxWidth().testTag("camera-permitir")) {
                if (pergunta) pede.launch(Manifest.permission.CAMERA)
                else contexto.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", contexto.packageName, null)))
            }
        }
        else -> Texto("O Android vai pedir permissão para usar a câmera.")
    }
    Espaco()
    Botao("Digitar o código", Modifier.fillMaxWidth().testTag("digitar-codigo"), faz = digitar)
}

/** Imagem da câmera. As leituras chegam de outra linha e voltam para a principal antes de usar. */
@Composable
private fun Visor(falhou: () -> Unit, leu: (String) -> Unit) {
    val contexto = LocalContext.current
    val dono = LocalLifecycleOwner.current
    val aoLer by rememberUpdatedState(leu)
    val visor = remember { PreviewView(contexto).apply { implementationMode = PreviewView.ImplementationMode.COMPATIBLE } }
    DisposableEffect(dono) {
        val principal = ContextCompat.getMainExecutor(contexto)
        val linha = Executors.newSingleThreadExecutor()
        val futuro = ProcessCameraProvider.getInstance(contexto)
        val preview = Preview.Builder().build()
        val leitura = ImageAnalysis.Builder().setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST).build()
        var saiu = false
        leitura.setAnalyzer(linha, LeitorQr.analisador { texto -> principal.execute { if (!saiu) aoLer(texto) } })
        futuro.addListener({
            if (!saiu) try {
                preview.surfaceProvider = visor.surfaceProvider
                futuro.get().bindToLifecycle(dono, CameraSelector.DEFAULT_BACK_CAMERA, preview, leitura)
            } catch (_: Exception) { falhou() }
        }, principal)
        onDispose {
            saiu = true
            leitura.clearAnalyzer()
            if (futuro.isDone) try { futuro.get().unbind(preview, leitura) } catch (_: Exception) { }
            linha.shutdown()
        }
    }
    AndroidView({ visor }, Modifier.fillMaxWidth().height(280.dp).clipToBounds().testTag("visor").semantics { contentDescription = "Imagem da câmera" })
}
