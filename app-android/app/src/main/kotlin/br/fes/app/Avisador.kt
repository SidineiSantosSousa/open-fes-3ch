package br.fes.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.media.AudioManager
import android.media.ToneGenerator
import android.os.CombinedVibration
import android.os.Handler
import android.os.Looper
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.VibratorManager

internal fun abreApp(ctx: Context): PendingIntent =
    PendingIntent.getActivity(ctx, 0, Intent(ctx, TelaPrincipal::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)

/** Som e vibração. O grave usa o volume de alarme e passa pelo modo silencioso; o comum respeita o silencioso. */
internal class Avisador(private val ctx: Context) {
    private val principal = Handler(Looper.getMainLooper())
    private val notificacoes = ctx.getSystemService(NotificationManager::class.java)
    private val vibrador = ctx.getSystemService(VibratorManager::class.java)
    private var tom: ToneGenerator? = null

    init {
        /* sem som próprio: quem toca é esta classe, com ou sem permissão de notificar */
        notificacoes.createNotificationChannel(NotificationChannel(CANAL, "Avisos graves", NotificationManager.IMPORTANCE_HIGH).apply { setSound(null, null); enableVibration(false) })
    }

    fun avisa(a: Aviso, visivel: Boolean) {
        paraTom()
        val ms = if (a.grave) GRAVE_MS else COMUM_MS
        try {
            tom = ToneGenerator(if (a.grave) AudioManager.STREAM_ALARM else AudioManager.STREAM_NOTIFICATION, ToneGenerator.MAX_VOLUME)
                .apply { startTone(if (a.grave) ToneGenerator.TONE_CDMA_ALERT_CALL_GUARD else ToneGenerator.TONE_PROP_BEEP2, ms) }
            principal.postDelayed(soltaTom, ms + 200L)
        } catch (_: RuntimeException) { tom = null }                /* sem saída de som livre: ficam o texto e a vibração */
        val ritmo = if (a.grave) longArrayOf(0, 600, 200, 600, 200, 600) else longArrayOf(0, 150, 120, 150)
        val uso = if (a.grave) VibrationAttributes.USAGE_ALARM else VibrationAttributes.USAGE_NOTIFICATION
        vibrador.vibrate(CombinedVibration.createParallel(VibrationEffect.createWaveform(ritmo, -1)), VibrationAttributes.Builder().setUsage(uso).build())
        if (a.grave && !visivel) notificacoes.notify(NUMERO, Notification.Builder(ctx, CANAL)
            .setSmallIcon(R.drawable.ic_notificacao).setContentTitle(a.titulo).setContentText(a.texto).setStyle(Notification.BigTextStyle().bigText(a.texto))
            .setCategory(Notification.CATEGORY_ALARM).setVisibility(Notification.VISIBILITY_PUBLIC).setContentIntent(abreApp(ctx)).setAutoCancel(true).build())
    }

    fun cala() { paraTom(); vibrador.cancel(); notificacoes.cancel(NUMERO) }

    private val soltaTom = Runnable(::paraTom)
    private fun paraTom() { principal.removeCallbacks(soltaTom); tom?.release(); tom = null }

    private companion object { const val CANAL = "avisos"; const val NUMERO = 2; const val GRAVE_MS = 3000; const val COMUM_MS = 300 }
}
