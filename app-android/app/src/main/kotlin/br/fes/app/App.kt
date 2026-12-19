package br.fes.app

import android.app.Application
import android.bluetooth.BluetoothAdapter
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import androidx.core.content.ContextCompat

class App : Application() {
    private lateinit var sistema: SistemaAndroid
    lateinit var central: CentralReal; private set

    /** O app está na tela: os avisos graves não precisam virar notificação. */
    var visivel: Boolean
        get() = sistema.visivel
        set(v) { sistema.visivel = v }

    override fun onCreate() {
        super.onCreate()
        sistema = SistemaAndroid(this)
        central = CentralReal(sistema, Guarda(noBackupFilesDir, CofreAndroid()))
        /* ao desligar o Bluetooth, o Android nem sempre avisa que a ligação caiu */
        ContextCompat.registerReceiver(this, object : BroadcastReceiver() {
            override fun onReceive(c: Context, i: Intent) = central.confereRadio()
        }, IntentFilter(BluetoothAdapter.ACTION_STATE_CHANGED), ContextCompat.RECEIVER_NOT_EXPORTED)
    }
}
