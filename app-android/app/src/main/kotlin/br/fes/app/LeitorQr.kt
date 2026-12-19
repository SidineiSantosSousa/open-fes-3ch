package br.fes.app

import androidx.camera.core.ImageAnalysis
import com.google.zxing.BinaryBitmap
import com.google.zxing.LuminanceSource
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader

/** Só QR code, sem rede e sem guardar imagem. */
object LeitorQr {
    /** [luz]: um byte de brilho por ponto, linhas de [passo] bytes. A última linha pode vir sem a sobra.
        O código pode estar em qualquer rotação, e também claro sobre escuro. Nulo: não há código legível. */
    fun le(luz: ByteArray, largura: Int, altura: Int, passo: Int = largura): String? {
        if (largura <= 0 || altura <= 0 || passo < largura || luz.size < passo * (altura - 1) + largura) return null
        val inteira = if (luz.size >= passo * altura) luz else luz.copyOf(passo * altura)
        val f = PlanarYUVLuminanceSource(inteira, passo, altura, 0, 0, largura, altura, false)
        return decodifica(f) ?: decodifica(f.invert())
    }

    private fun decodifica(f: LuminanceSource): String? =
        try { QRCodeReader().decode(BinaryBitmap(HybridBinarizer(f))).text } catch (_: ReaderException) { null }

    /** [achou] é chamado na linha do analisador, a cada imagem em que houver um código. */
    fun analisador(achou: (String) -> Unit) = ImageAnalysis.Analyzer { imagem ->
        val texto = imagem.use {
            val y = it.planes[0]
            val b = ByteArray(y.buffer.remaining()).also(y.buffer::get)
            le(b, it.width, it.height, y.rowStride)
        }
        if (texto != null) achou(texto)
    }
}
