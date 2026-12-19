package br.fes.nucleo

import com.google.zxing.BinaryBitmap
import com.google.zxing.RGBLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.Encoder
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.sin

/** O QR code que firmware/t2/ferramentas/qr.py desenha. Exemplos só com chaves falsas; refazer com
    `python qr.py > qr-falsos.txt` se o desenho mudar. */
class QrTest {
    private val lado = 29
    private fun arquivo(nome: String) = javaClass.getResource("/$nome")!!.readText()
    private val exemplos = arquivo("qr-falsos.txt").lines().filter { it.isNotBlank() }.map { it.split(" ").let { (t, m) -> t to m } }

    /** Lê como a câmera: várias tentativas, cada uma com outra inclinação. Numa imagem só, o localizador do ZXing
        perde perto de 1 em cada 100 desenhos, mesmo certos; por isso o app também tem de tentar quadro após quadro. */
    private fun le(preto: (Int, Int) -> Boolean): String? = listOf(0, 2, 4, 7, 11).firstNotNullOfOrNull { graus ->
        val n = 340; val zoom = 6.3; val co = cos(graus * PI / 180); val si = sin(graus * PI / 180)
        val p = IntArray(n * n) { i ->
            val x = (i % n - n / 2) / zoom; val y = (i / n - n / 2) / zoom
            if (preto(floor(y * co - x * si + lado / 2.0).toInt(), floor(x * co + y * si + lado / 2.0).toInt())) 0 else 0xFFFFFF
        }
        try { QRCodeReader().decode(BinaryBitmap(HybridBinarizer(RGBLuminanceSource(n, n, p)))).text } catch (_: ReaderException) { null }
    }

    @Test fun leTodos() {
        assertEquals(40, exemplos.size)
        for ((texto, m) in exemplos) {
            assertEquals(lado * lado, m.length)
            assertEquals(texto, le { l, c -> l in 0 until lado && c in 0 until lado && m[l * lado + c] == '1' })
            assertNotNull(Chave.le(texto))
        }
    }

    /** Quadrinho por quadrinho igual a outro programa que segue o mesmo padrão, inclusive na máscara. */
    @Test fun igualAoZxing() {
        for ((texto, m) in exemplos) {
            val z = Encoder.encode(texto, ErrorCorrectionLevel.M)
            assertEquals(3, z.version.versionNumber)
            assertEquals(texto, (0 until lado).joinToString("") { l -> (0 until lado).joinToString("") { c -> z.matrix.get(c, l).toString() } }, m)
        }
    }

    @Test fun leOSvg() {
        val pretos = Regex("""M(\d+) (\d+)h1v1h-1z""").findAll(arquivo("chave-falsa.svg")).map { it.groupValues[2].toInt() - 4 to it.groupValues[1].toInt() - 4 }.toSet()
        assertEquals(exemplos[0].first, le { l, c -> l to c in pretos })
    }
}
