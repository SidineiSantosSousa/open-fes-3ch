package br.fes.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.IBinder
import android.os.PowerManager
import android.widget.RemoteViews
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/** Canal da notificação que leva o "Parar todos". Desligado nos ajustes do Android, o botão some fora do app. */
internal const val CANAL_LIGACAO = "conexao"

/** Mantém o app vivo enquanto há ligação e mostra o estado com "Parar todos" na notificação.
    Sai sozinho quando a ligação acaba. Se o processo morrer, não volta: os sinais de vida param e o aparelho se desliga. */
class SessaoServico : Service() {
    private data class Retrato(val modo: Modo, val texto: String, val energizada: Boolean)

    private val escopo = MainScope()
    private val notificacoes by lazy { getSystemService(NotificationManager::class.java) }
    private val acordado by lazy { getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "fes:sessao").apply { setReferenceCounted(false) } }
    private val central get() = (application as App).central
    private var naFrente = false

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        notificacoes.deleteNotificationChannel("ligacao")       /* a primeira versão; a importância de um canal não sobe depois de criado */
        /* importância normal, mas sem som: a baixa some no fim da lista e na tela de bloqueio de alguns celulares */
        notificacoes.createNotificationChannel(NotificationChannel(CANAL_LIGACAO, "Ligação com o aparelho", NotificationManager.IMPORTANCE_DEFAULT).apply { setShowBadge(false); setSound(null, null); enableVibration(false) })
        escopo.launch {
            central.tela.map { Retrato(it.modo, emPalavras(it), it.energizada) }.distinctUntilChanged().collect {
                if (it.modo != Modo.APARELHO) { stopSelf(); return@collect }
                if (naFrente) notificacoes.notify(NUMERO, notificacao(it.texto))
                if (it.energizada) acordado.acquire(ACORDADO_MS) else acordado.release()
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == PARAR) central.parar()
        /* o Android novo deixa arrastar a notificação para fora; com a ligação aberta ela volta, porque leva o "Parar todos" */
        if (intent?.action == REPOR && naFrente && central.tela.value.modo == Modo.APARELHO) notificacoes.notify(NUMERO, notificacao(emPalavras(central.tela.value)))
        if (!naFrente && central.tela.value.modo == Modo.APARELHO) try {
            startForeground(NUMERO, notificacao(emPalavras(central.tela.value)), ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
            naFrente = true
        } catch (_: SecurityException) { stopSelf() } catch (_: IllegalStateException) { stopSelf() }    /* o app segue, só que preso à tela */
        return START_NOT_STICKY
    }

    /** A pessoa tirou o app da lista de recentes: para tudo e desliga. */
    override fun onTaskRemoved(rootIntent: Intent?) = central.desliga()

    override fun onDestroy() {
        escopo.cancel()
        acordado.release()
        super.onDestroy()
    }

    private fun notificacao(texto: String): Notification {
        fun pedido(n: Int, qual: String) = PendingIntent.getService(this, n, Intent(this, SessaoServico::class.java).setAction(qual), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        /* o botão vai no corpo: como ação comum, a Xiaomi só o mostra depois de abrir a notificação */
        fun corpo(qual: Int, frase: String) = RemoteViews(packageName, qual).apply { setTextViewText(R.id.texto, frase); setOnClickPendingIntent(R.id.parar, pedido(1, PARAR)) }
        return Notification.Builder(this, CANAL_LIGACAO)
            .setSmallIcon(R.drawable.ic_notificacao).setContentTitle("FES mão").setContentText(texto).setStyle(Notification.DecoratedCustomViewStyle())
            .setCustomContentView(corpo(R.layout.notificacao, emPoucasPalavras(texto))).setCustomBigContentView(corpo(R.layout.notificacao_aberta, texto))
            /* colorida, o Android 16 não a junta com os avisos graves; junta, o grupo fechado esconde o botão */
            .setColorized(true).setColor(getColor(R.color.notificacao))
            .setContentIntent(abreApp(this)).setDeleteIntent(pedido(2, REPOR)).setOngoing(true).setOnlyAlertOnce(true).setShowWhen(false)
            .setCategory(Notification.CATEGORY_SERVICE).setVisibility(Notification.VISIBILITY_PUBLIC)
            .setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
            .build()
    }

    private companion object {
        const val NUMERO = 1
        const val PARAR = "br.fes.app.PARAR"; const val REPOR = "br.fes.app.REPOR"
        const val ACORDADO_MS = 70 * 60_000L                        /* a sessão mais longa tem 60 min */
    }
}
