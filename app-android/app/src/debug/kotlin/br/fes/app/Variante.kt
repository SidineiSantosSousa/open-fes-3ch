package br.fes.app

import android.content.Intent
import android.os.Handler
import android.os.Looper
import br.fes.nucleo.Chave
import java.io.IOException
import java.net.InetSocketAddress
import java.net.Socket
import java.util.concurrent.LinkedBlockingQueue
import kotlin.concurrent.thread

/** Chave de mentira, a mesma que a placa simulada mostra ao abrir (:nucleo:placaNaRede). Não serve para nenhuma caixa. */
private val DE_MENTIRA = ByteArray(24) { (it * 7 + 1).toByte() }.let { Chave(it.copyOfRange(0, 8), it.copyOfRange(8, 24)) }

/** Extras de teste: "rede" conecta na placa simulada; "chave" traz um texto FES1, no lugar do QR code. */
internal fun preparaTeste(intent: Intent, central: CentralReal) {
    val texto = intent.getStringExtra("chave")
    if (intent.hasExtra("rede")) central.usaTeste(texto?.let(Chave::le) ?: DE_MENTIRA, ::TransporteRede)
    else if (texto != null) central.guardaChave(texto)
}

/** A placa simulada no computador, vista de dentro do emulador do Android. */
private class TransporteRede(private val ouvinte: Ouvinte) : Transporte {
    private val principal = Handler(Looper.getMainLooper())
    private val fila = LinkedBlockingQueue<ByteArray>()
    private val soquete = Socket()

    override fun abre() {
        thread(isDaemon = true) {
            try {
                soquete.connect(InetSocketAddress("10.0.2.2", 7700), 5000)
                soquete.tcpNoDelay = true
                val saida = thread(isDaemon = true) {
                    try { while (true) soquete.getOutputStream().write(fila.take()) } catch (_: IOException) { fecha() } catch (_: InterruptedException) {}
                }
                principal.post(ouvinte::abriu)
                val b = ByteArray(256)
                try { while (true) { val n = soquete.getInputStream().read(b); if (n < 0) break; val parte = b.copyOf(n); principal.post { ouvinte.recebeu(parte) } } } finally { saida.interrupt() }
            } catch (_: IOException) {}
            fecha()
            principal.post { ouvinte.caiu("A placa simulada não está respondendo.") }
        }
    }
    override fun escreve(linha: ByteArray, urgente: Boolean) { if (urgente) fila.clear(); fila.put(linha) }
    override fun fecha() { try { soquete.close() } catch (_: IOException) {} }
}
