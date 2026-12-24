package br.fes.app

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.RequestMultiplePermissions
import androidx.lifecycle.lifecycleScope
import br.fes.app.telas.Aplicativo
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

class TelaPrincipal : ComponentActivity() {
    private val app get() = application as App
    private var pediuEm = 0L                                    /* 0: nenhum pedido aberto */

    private val pedido = registerForActivityResult(RequestMultiplePermissions()) {
        val demorou = SystemClock.elapsedRealtime() - pediuEm
        pediuEm = 0
        app.central.confereRadio()
        /* resposta na hora quer dizer negada de vez: o Android nem mostrou a pergunta, e só resta a tela de ajustes */
        if (it.isNotEmpty() && Permissoes.faltam(this).isNotEmpty() && demorou < 400) startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (savedInstanceState == null) preparaTeste(intent, app.central)
        setContent { Aplicativo(app.central, app.central, ::pedePermissoes) }
        lifecycleScope.launch {
            app.central.tela.map { it.energizada }.distinctUntilChanged().collect { if (it) window.addFlags(FLAG_KEEP_SCREEN_ON) else window.clearFlags(FLAG_KEEP_SCREEN_ON) }
        }
    }

    override fun onNewIntent(intent: Intent) { super.onNewIntent(intent); preparaTeste(intent, app.central) }

    /* a permissão ou o Bluetooth podem ter mudado com o app fora da tela */
    override fun onStart() { super.onStart(); app.visivel = true; app.central.confereRadio() }
    override fun onStop() { app.visivel = false; app.central.paraDeSubir(); super.onStop() }

    private fun pedePermissoes() {
        val faltam = Permissoes.faltam(this)
        if (faltam.isEmpty()) { app.central.confereRadio(); return }
        if (pediuEm != 0L) return
        pediuEm = SystemClock.elapsedRealtime()
        pedido.launch(faltam.toTypedArray())
    }
}
