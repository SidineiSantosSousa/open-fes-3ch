package br.fes.app

import android.annotation.SuppressLint
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothStatusCodes
import android.bluetooth.le.BluetoothLeScanner
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ParcelUuid
import java.util.UUID

/* Endereços do módulo PB-03F, em protocolo/README.md */
private val SERVICO: UUID = UUID.fromString("55535343-FE7D-4AE5-8FA9-9FAFD205E455")
private val ESCRITA: UUID = UUID.fromString("49535343-1E4D-4BD9-BA61-23C647249616")
private val NOTIFICACAO: UUID = UUID.fromString("49535343-8841-43F4-A8D4-ECBE34729BB3")
private val LIGA_NOTIFICACAO: UUID = UUID.fromString("00002902-0000-1000-8000-00805F9B34FB")

/** Procura sem filtro: não se sabe se o módulo anuncia o serviço. Os resultados chegam na linha principal. */
@SuppressLint("MissingPermission")                              /* sem permissão vira SecurityException, tratada aqui */
internal class Busca(ctx: Context, private val achou: (Achado) -> Unit, private val falhou: () -> Unit) : ScanCallback() {
    private val scanner: BluetoothLeScanner? = ctx.getSystemService(BluetoothManager::class.java)?.adapter?.bluetoothLeScanner

    fun comeca(): Boolean = try {
        scanner?.startScan(null, ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build(), this) != null
    } catch (_: SecurityException) { false } catch (_: IllegalStateException) { false }

    fun para() { try { scanner?.stopScan(this) } catch (_: SecurityException) {} catch (_: IllegalStateException) {} }

    override fun onScanResult(tipo: Int, r: ScanResult) {
        val nome = r.scanRecord?.deviceName ?: try { r.device.name } catch (_: SecurityException) { null }
        achou(Achado(r.device.address, nome, r.rssi, r.scanRecord?.serviceUuids?.contains(ParcelUuid(SERVICO)) == true))
    }
    override fun onScanFailed(codigo: Int) = falhou()
}

/** Ligação Bluetooth com o módulo da placa. Todos os avisos do Android são pedidos na linha principal.
    Qualquer problema passa por [acaba]: fecha tudo e avisa uma vez. */
@SuppressLint("MissingPermission")                              /* sem permissão vira SecurityException, tratada em [tenta] */
internal class TransporteBle(private val ctx: Context, private val endereco: String, private val ouvinte: Ouvinte) : Transporte, BluetoothGattCallback() {
    private val principal = Handler(Looper.getMainLooper())
    private var gatt: BluetoothGatt? = null
    private var escrita: BluetoothGattCharacteristic? = null
    private var pronto = false
    private var acabou = false

    private val fila = ArrayDeque<ByteArray>()
    private var linha = ByteArray(0)                            /* em trânsito: vai até o fim, para não sair pela metade */
    private var saiu = 0
    private var escrevendo = false

    private val demorouAbrir = Runnable { acaba(NAO_ABRIU) }
    private val demorouEscrever = Runnable { acaba("O aparelho deixou de receber as mensagens.") }
    private val escreveBloco: Runnable = Runnable { bloco() }

    override fun abre() = tenta {
        principal.postDelayed(demorouAbrir, ABRIR_MS)
        gatt = ctx.getSystemService(BluetoothManager::class.java).adapter.getRemoteDevice(endereco)
            .connectGatt(ctx, false, this, BluetoothDevice.TRANSPORT_LE, BluetoothDevice.PHY_LE_1M_MASK, principal)
        if (gatt == null) acaba(NAO_ABRIU)
    }

    override fun escreve(linha: ByteArray, urgente: Boolean) {
        if (acabou) return
        if (urgente) fila.clear()
        fila.addLast(linha)
        proximo()
    }

    override fun fecha() {
        acabou = true; pronto = false
        fila.clear()
        for (r in listOf(demorouAbrir, demorouEscrever, escreveBloco)) principal.removeCallbacks(r)
        val g = gatt ?: return
        gatt = null
        try { g.disconnect(); g.close() } catch (_: SecurityException) {}
    }

    private fun acaba(porque: String) {
        if (acabou) return
        fecha()
        principal.post { ouvinte.caiu(porque) }
    }

    private inline fun tenta(f: () -> Unit) {
        if (acabou) return
        try { f() } catch (_: SecurityException) { acaba("O app ficou sem permissão de usar o Bluetooth.") } catch (_: IllegalArgumentException) { acaba(NAO_ABRIU) }
    }

    /* ---- abrir ---- */

    override fun onConnectionStateChange(g: BluetoothGatt, status: Int, novo: Int) = tenta {
        when {
            status == BluetoothGatt.GATT_SUCCESS && novo == BluetoothProfile.STATE_CONNECTED -> {
                g.requestConnectionPriority(BluetoothGatt.CONNECTION_PRIORITY_HIGH)
                if (!g.discoverServices()) acaba(NAO_ABRIU)
            }
            /* o 133 do Android cai aqui: quer dizer só que não deu */
            else -> acaba((if (pronto) "A ligação Bluetooth caiu." else NAO_ABRIU) + " Código $status.")
        }
    }

    override fun onServicesDiscovered(g: BluetoothGatt, status: Int) = tenta {
        if (status != BluetoothGatt.GATT_SUCCESS) { acaba("$NAO_ABRIU Código $status."); return@tenta }
        val s = g.getService(SERVICO)
        val sai = s?.getCharacteristic(ESCRITA)?.takeIf { it.properties and (BluetoothGattCharacteristic.PROPERTY_WRITE or BluetoothGattCharacteristic.PROPERTY_WRITE_NO_RESPONSE) != 0 }
        val entra = s?.getCharacteristic(NOTIFICACAO)
        val liga = entra?.getDescriptor(LIGA_NOTIFICACAO)
        val valor = when {
            entra == null -> null
            entra.properties and BluetoothGattCharacteristic.PROPERTY_NOTIFY != 0 -> BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
            entra.properties and BluetoothGattCharacteristic.PROPERTY_INDICATE != 0 -> BluetoothGattDescriptor.ENABLE_INDICATION_VALUE
            else -> null
        }
        if (sai == null || liga == null || valor == null) { acaba("Este não parece ser o aparelho. Procure de novo e escolha outro da lista."); return@tenta }
        /* com resposta, quando há, uma escrita perdida aparece como erro */
        sai.writeType = if (sai.properties and BluetoothGattCharacteristic.PROPERTY_WRITE != 0) BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT else BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE
        escrita = sai
        if (!g.setCharacteristicNotification(entra, true) || !escreveDescritor(g, liga, valor)) acaba(NAO_ABRIU)
    }

    override fun onDescriptorWrite(g: BluetoothGatt, d: BluetoothGattDescriptor, status: Int) = tenta {
        if (pronto || d.uuid != LIGA_NOTIFICACAO) return@tenta
        if (status != BluetoothGatt.GATT_SUCCESS) { acaba("$NAO_ABRIU Código $status."); return@tenta }
        principal.removeCallbacks(demorouAbrir)
        pronto = true
        ouvinte.abriu()
    }

    /* ---- receber: o Android 13 trocou a função; só uma das duas é chamada ---- */

    override fun onCharacteristicChanged(g: BluetoothGatt, c: BluetoothGattCharacteristic, valor: ByteArray) { if (!acabou && c.uuid == NOTIFICACAO) ouvinte.recebeu(valor) }
    @Deprecated("Até o Android 12")
    @Suppress("DEPRECATION")
    override fun onCharacteristicChanged(g: BluetoothGatt, c: BluetoothGattCharacteristic) { if (!acabou && c.uuid == NOTIFICACAO) c.value?.let(ouvinte::recebeu) }

    /* ---- escrever: um bloco por vez ---- */

    private fun proximo() {
        if (!pronto || escrevendo) return
        if (saiu >= linha.size) { linha = fila.removeFirstOrNull() ?: return; saiu = 0 }
        escrevendo = true
        principal.postDelayed(demorouEscrever, ESCREVER_MS)
        bloco()
    }

    private fun bloco(): Unit = tenta {
        val g = gatt ?: return@tenta
        val c = escrita ?: return@tenta
        /* o Android recusa enquanto está ocupado; insiste até o prazo da escrita */
        if (!escreveCaracteristica(g, c, linha.copyOfRange(saiu, minOf(saiu + BLOCO, linha.size)))) principal.postDelayed(escreveBloco, OCUPADO_MS)
    }

    override fun onCharacteristicWrite(g: BluetoothGatt, c: BluetoothGattCharacteristic, status: Int) = tenta {
        if (!escrevendo) return@tenta
        principal.removeCallbacks(demorouEscrever)
        if (status != BluetoothGatt.GATT_SUCCESS) { acaba("O aparelho não recebeu uma mensagem. Código $status."); return@tenta }
        escrevendo = false
        saiu += BLOCO
        proximo()
    }

    private fun escreveCaracteristica(g: BluetoothGatt, c: BluetoothGattCharacteristic, b: ByteArray): Boolean =
        if (Build.VERSION.SDK_INT >= 33) g.writeCharacteristic(c, b, c.writeType) == BluetoothStatusCodes.SUCCESS
        else @Suppress("DEPRECATION") { c.value = b; g.writeCharacteristic(c) }

    private fun escreveDescritor(g: BluetoothGatt, d: BluetoothGattDescriptor, b: ByteArray): Boolean =
        if (Build.VERSION.SDK_INT >= 33) g.writeDescriptor(d, b) == BluetoothStatusCodes.SUCCESS
        else @Suppress("DEPRECATION") { d.value = b; g.writeDescriptor(d) }

    private companion object {
        const val BLOCO = 20
        const val ABRIR_MS = 12_000L
        const val ESCREVER_MS = 2000L
        const val OCUPADO_MS = 10L
        const val NAO_ABRIU = "Não deu para conectar. Chegue mais perto, confira se a caixa está ligada e tente de novo. Se repetir, procure o aparelho outra vez."
    }
}
