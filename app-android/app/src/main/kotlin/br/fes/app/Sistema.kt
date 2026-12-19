package br.fes.app

import android.bluetooth.BluetoothManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import java.security.SecureRandom
import java.util.concurrent.Executors

/** O que a central pede ao celular. Separado para a central poder ser testada no computador. */
interface Sistema {
    /** ms, sem voltar atrás, contando também com a tela apagada. */
    fun agora(): Long
    fun sorteia(n: Int): ByteArray
    /** Na linha principal. Pedidos com a mesma demora saem na ordem em que entraram. */
    fun depois(ms: Long, f: () -> Unit)
    /** Fora da linha principal, um de cada vez e em ordem. */
    fun noDisco(f: () -> Unit)
    fun radio(): Radio
    fun procura(achou: (Achado) -> Unit, falhou: () -> Unit)
    fun paraDeProcurar()
    fun transporte(endereco: String, ouvinte: Ouvinte): Transporte
    /** Som e vibração. [real] falso: demonstração, que só avisa com o app na tela. */
    fun avisa(a: Aviso, real: Boolean)
    fun cala()
    /** Mantém o app vivo com a tela apagada. Termina sozinho quando a ligação acaba. Falso: o Android não deixou. */
    fun ficaLigado(): Boolean
}

internal class SistemaAndroid(private val ctx: Context) : Sistema {
    private val principal = Handler(Looper.getMainLooper())
    private val disco = Executors.newSingleThreadExecutor()
    private val sorte = SecureRandom()
    private val avisador = Avisador(ctx)
    private var busca: Busca? = null
    /** O app está na tela. */
    var visivel = false

    override fun agora() = SystemClock.elapsedRealtime()
    override fun sorteia(n: Int) = ByteArray(n).also(sorte::nextBytes)
    override fun depois(ms: Long, f: () -> Unit) { principal.postDelayed(f, ms) }
    override fun noDisco(f: () -> Unit) { disco.execute(f) }

    override fun radio(): Radio {
        val a = ctx.getSystemService(BluetoothManager::class.java)?.adapter
        return when {
            a == null || !ctx.packageManager.hasSystemFeature(PackageManager.FEATURE_BLUETOOTH_LE) -> Radio.NAO_TEM
            !Permissoes.radio(ctx) -> Radio.SEM_PERMISSAO
            !a.isEnabled -> Radio.DESLIGADO
            else -> Radio.PRONTO
        }
    }

    override fun procura(achou: (Achado) -> Unit, falhou: () -> Unit) {
        paraDeProcurar()
        val b = Busca(ctx, achou, falhou)
        busca = b
        if (!b.comeca()) principal.post(falhou)
    }
    override fun paraDeProcurar() { busca?.para(); busca = null }

    override fun transporte(endereco: String, ouvinte: Ouvinte): Transporte = TransporteBle(ctx, endereco, ouvinte)
    override fun avisa(a: Aviso, real: Boolean) { if (real || visivel) avisador.avisa(a, visivel) }
    override fun cala() = avisador.cala()

    /* startService, e não startForegroundService: este derruba o app se a ligação acabar antes de o serviço subir */
    override fun ficaLigado(): Boolean = try { ctx.startService(Intent(ctx, SessaoServico::class.java)) != null } catch (_: IllegalStateException) { false }
}
