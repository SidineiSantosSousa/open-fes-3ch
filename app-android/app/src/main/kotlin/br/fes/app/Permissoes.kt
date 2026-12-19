package br.fes.app

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build

object Permissoes {
    private val RADIO = listOf(Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT)

    fun tem(ctx: Context, qual: String) = ctx.checkSelfPermission(qual) == PackageManager.PERMISSION_GRANTED
    fun radio(ctx: Context) = RADIO.all { tem(ctx, it) }
    /** Pedida à parte, só na hora de ler o código. */
    fun camera(ctx: Context) = tem(ctx, Manifest.permission.CAMERA)

    /** O que falta pedir para conectar. Sem a de notificações o app funciona, mas sem o "Parar todos" fora da tela. */
    fun faltam(ctx: Context): List<String> =
        (if (Build.VERSION.SDK_INT >= 33) RADIO + Manifest.permission.POST_NOTIFICATIONS else RADIO).filterNot { tem(ctx, it) }
}
