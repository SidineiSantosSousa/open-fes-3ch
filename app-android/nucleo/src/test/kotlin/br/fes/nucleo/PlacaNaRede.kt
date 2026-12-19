package br.fes.nucleo

import java.io.IOException
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.LinkedBlockingQueue
import kotlin.concurrent.thread

/* Placa simulada em tempo real, para usar com o emulador do Android, que a vê em 10.0.2.2:7700.
     ./gradlew :nucleo:placaNaRede --console=plain -q
   Porta 7700: os bytes do rádio. Abrir a conexão é o celular conectar; fechar é a conexão cair.
   Porta 7701 e o próprio teclado: uma ordem por linha, da tabela abaixo.
   Só atende neste computador. A chave é a da placa simulada, igual em toda parte: não serve para aparelho de verdade. */

private const val PASSO = 5
private val DEFEITOS = listOf("q1_curto", "q2_curto", "q3_curto", "parada_soldada", "radio_mudo", "saude_morta", "sem_repeticao", "sem_fase", "eco_morto", "eco_preso", "satura_morto", "satura_preso", "apaga_saude", "par_mv", "queda_mv", "vin_mv")
private val AJUDA = """
    parear       segura o botão PAREAR por 3,2 s
    parar        aperta a parada física
    soltar       solta a parada física
    toque        aperta a parada por 0,5 s, para o passo 4 do teste
    ohms N       carga nas três saídas; 0 é eletrodo solto
    ohms C N     carga só no canal C, de 1 a 3
    cair         derruba a conexão
    religa       tira e põe a energia
    defeito NOME VALOR [CANAL]
                 ${DEFEITOS.joinToString(" ")}
    estado       como está a placa agora
    chave        texto do QR code
    fim          encerra
""".trimIndent()

private class Pedido(val texto: String, val responde: (String) -> Unit)

/** Uma conexão TCP no lugar da conexão Bluetooth. Lê numa linha própria: só assim se sabe que o outro lado fechou. */
private class Celular(private val s: Socket) {
    private val chegou = LinkedBlockingQueue<ByteArray>()
    @Volatile var fechou = false; private set
    init {
        s.tcpNoDelay = true
        thread(isDaemon = true) {
            val b = ByteArray(512)
            try { while (true) { val n = s.getInputStream().read(b); if (n < 0) break; chegou.put(b.copyOf(n)) } } catch (_: IOException) {}
            fechou = true
        }
    }
    fun le(): ByteArray? = chegou.poll()
    fun escreve(b: ByteArray) { try { s.getOutputStream().write(b) } catch (_: IOException) { fechou = true } }
    fun fecha() = s.close()
}

private fun atende(porta: Int, cada: (Socket) -> Unit) {
    val s = ServerSocket(porta, 5, InetAddress.getByName("127.0.0.1"))
    thread(isDaemon = true) { while (true) cada(s.accept()) }
}

fun main() {
    val pedidos = LinkedBlockingQueue<Pedido>(); val chegou = LinkedBlockingQueue<Celular>()
    atende(7700) { chegou.put(Celular(it)) }
    atende(7701) { s -> thread(isDaemon = true) {
        try { s.use { val sai = it.getOutputStream(); it.getInputStream().bufferedReader().forEachLine { l -> pedidos.put(Pedido(l) { r -> try { sai.write("$r\n".toByteArray()) } catch (_: IOException) {} }) } } } catch (_: IOException) {}
    } }
    thread(isDaemon = true) { generateSequence(::readlnOrNull).forEach { pedidos.put(Pedido(it, ::println)) } }
    PlacaViva().use { placa ->
        println("Placa simulada em 127.0.0.1:7700; ordens em 127.0.0.1:7701 ou aqui.\n${placa.chave().texto()}\n$AJUDA")
        Ponte(placa).roda(pedidos, chegou)
    }
}

private class Ponte(private val placa: PlacaViva) {
    private var agora = placa.anda(PASSO)
    private val inicio = System.nanoTime() / 1_000_000 - agora.ms
    private val depois = mutableListOf<Pair<Long, String>>()
    private var celular: Celular? = null
    private var conectado = false
    private var fim = false

    private fun solta() { placa.manda("solta"); celular?.fecha(); celular = null; conectado = false }

    fun roda(pedidos: LinkedBlockingQueue<Pedido>, chegou: LinkedBlockingQueue<Celular>) {
        var antes = ""
        while (!fim) {
            while (true) { val p = pedidos.poll() ?: break; p.responde(ordem(p.texto.trim().split(Regex("\\s+")))) }
            for (a in depois.filter { it.first <= agora.ms }) { depois.remove(a); placa.manda(a.second) }
            if (celular?.fechou == true) solta()
            chegou.poll()?.let { if (celular == null) celular = it else it.fecha() }       /* a placa só aceita um celular */
            /* o módulo demora a ficar pronto: até lá a conexão espera */
            if (celular != null) if (conectado) while (true) placa.escreve(celular?.le() ?: break) else placa.manda("conecta")

            agora = placa.anda((System.nanoTime() / 1_000_000 - inicio - agora.ms).coerceIn(PASSO.toLong(), 100).toInt())
            if (conectado && !agora.conectado) solta()
            conectado = celular != null && agora.conectado
            for ((_, b) in agora.radio) celular?.escreve(b)
            val d = resumo()
            if (d != antes) { println("%.1f s  %s".format(agora.ms / 1000.0, d)); antes = d }
            val falta = agora.ms - (System.nanoTime() / 1_000_000 - inicio)
            if (falta > 0) Thread.sleep(falta)
        }
    }

    private fun resumo() = "${agora.fase}, motivo ${agora.motivo}, passo ${agora.passo}, ilhas ${if (agora.ilhas) "ligadas" else "desligadas"}, celular ${if (agora.conectado) "conectado" else "solto"}"

    private fun ordem(l: List<String>): String {
        val n = l.drop(1)
        when (l[0]) {
            "parear" -> { placa.manda("parear 1"); depois += agora.ms + 3200 to "parear 0" }
            "parar" -> placa.manda("parada 1")
            "soltar" -> placa.manda("parada 0")
            "toque" -> { placa.manda("parada 1"); depois += agora.ms + 500 to "parada 0" }
            "cair" -> solta()
            "religa" -> placa.manda("religa")
            "fim" -> fim = true
            "ohms" -> {
                val canais = if (n.size == 2) listOf(n[0]) else listOf("1", "2", "3")
                if (n.size !in 1..2 || canais.any { it !in listOf("1", "2", "3") } || n.last().toIntOrNull() !in 0..1_000_000) return "Use: ohms N ou ohms CANAL N"
                for (c in canais) placa.manda("ohms $c ${n.last()}")
            }
            "defeito" -> {
                if (!Regex("[a-z0-9_]+ [0-9]{1,6}( [1-3])?").matches(n.joinToString(" ")) || n[0] !in DEFEITOS) return "Use: defeito NOME VALOR [CANAL]. Nomes: ${DEFEITOS.joinToString(" ")}"
                placa.manda("defeito " + n.joinToString(" "))
            }
            "chave" -> return placa.chave().texto()
            "estado" -> return resumo() + "\npulsos ${agora.pulsos}; corrente escolhida ${agora.alvo} e pedida agora ${agora.agora}, em µA; infrações ${agora.infracoes} ${agora.primeira}"
            "" -> return ""
            else -> return AJUDA
        }
        return "ok"
    }
}
