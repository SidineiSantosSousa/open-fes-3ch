package br.fes.app

import com.google.zxing.BarcodeFormat
import com.google.zxing.qrcode.QRCodeWriter
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class LeitorQrTeste {
    private val texto = "FES1:" + "AbC-_9xZ".repeat(4)
    private val codigo = QRCodeWriter().encode(texto, BarcodeFormat.QR_CODE, 240, 240)

    /** Imagem deitada, com o código fora do centro e sobra no fim de cada linha, menos na última. */
    private fun imagem(passo: Int, claro: Int = 220, escuro: Int = 30, gira: Boolean = false) = ByteArray(passo * 359 + 480) { i ->
        val x = i % passo - 150; val y = i / passo - 70
        if (i % passo >= 480) 99 else if (x in 0 until 240 && y in 0 until 240 && (if (gira) codigo[y, 239 - x] else codigo[x, y])) escuro.toByte() else claro.toByte()
    }

    @Test fun leComSobraNaLinha() = assertEquals(texto, LeitorQr.le(imagem(512), 480, 360, 512))
    @Test fun leSemSobra() = assertEquals(texto, LeitorQr.le(imagem(480), 480, 360))
    @Test fun leGirado() = assertEquals(texto, LeitorQr.le(imagem(512, gira = true), 480, 360, 512))
    @Test fun leClaroSobreEscuro() = assertEquals(texto, LeitorQr.le(imagem(512, claro = 30, escuro = 220), 480, 360, 512))
    @Test fun semCodigo() = assertNull(LeitorQr.le(ByteArray(480 * 360) { 120 }, 480, 360))
    @Test fun tamanhoErrado() { assertNull(LeitorQr.le(ByteArray(100), 480, 360)); assertNull(LeitorQr.le(ByteArray(0), 0, 0)) }
}
