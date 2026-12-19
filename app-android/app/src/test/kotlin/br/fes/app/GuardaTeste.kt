package br.fes.app

import br.fes.nucleo.Chave
import br.fes.nucleo.Programas
import java.io.File
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Troca os bytes, para dar para ver se algo foi para o disco sem passar pelo cofre. */
internal object CofreDeMentira : Cofre {
    override fun fecha(b: ByteArray) = ByteArray(b.size) { (b[it].toInt() xor 0x5A).toByte() }
    override fun abre(b: ByteArray) = fecha(b)
}

class GuardaTeste {
    @get:Rule val pasta = TemporaryFolder()
    private val guarda by lazy { Guarda(pasta.root, CofreDeMentira) }
    private val chave = Chave(ByteArray(8) { it.toByte() }, ByteArray(16) { (it * 3).toByte() })

    @Test fun chaveVaiCifradaEVolta() {
        assertNull(guarda.chave())
        assertTrue(guarda.chave(chave))
        assertEquals(chave.texto(), guarda.chave()!!.texto())
        assertFalse(pasta.root.walk().filter(File::isFile).any { chave.texto() in it.readText(Charsets.ISO_8859_1) })
        assertTrue(guarda.apagaChave()); assertNull(guarda.chave())
    }

    @Test fun cofreComDefeitoNaoDerruba() {
        val ruim = object : Cofre { override fun fecha(b: ByteArray) = error("sem chave"); override fun abre(b: ByteArray) = error("sem chave") }
        guarda.chave(chave)
        val g = Guarda(pasta.root, ruim)
        assertNull(g.chave()); assertFalse(g.chave(chave))
        assertEquals("a antiga continua", chave.texto(), guarda.chave()!!.texto())
    }

    @Test fun celularNaoMuda() {
        val a = guarda.celular { n -> ByteArray(n) { 7 } }
        assertArrayEquals(a, guarda.celular { error("não era para sortear de novo") })
    }

    @Test fun preferenciasERegistroVoltamIguais() {
        val e = Programas.escolhe("zhou", 1).let { it.copy(ajustes = it.ajustes.copy(fase = 250), faseEscolhida = 250) }
        val p = Preferencias("AA:BB:CC:DD:EE:FF", false, Guarda.nome(e), mapOf(Guarda.nome(e) to e))
        assertTrue(guarda.preferencias(p)); assertEquals(p, guarda.preferencias())
        val l = listOf(Linha(1, "a \"b\"\nç"), Linha(2, "grave", true))
        assertTrue(guarda.registro(l)); assertEquals(l, guarda.registro())
    }

    @Test fun arquivosEstragadosValemComoVazios() {
        guarda.chave(chave); guarda.preferencias(Preferencias("x")); guarda.registro(listOf(Linha(1, "a"))); guarda.celular { ByteArray(it) }
        for (f in pasta.root.listFiles()!!) f.writeBytes(f.readBytes().let { it.copyOf(it.size / 2) })
        assertNull(guarda.chave()); assertEquals(Preferencias(), guarda.preferencias()); assertEquals(emptyList<Linha>(), guarda.registro())
        assertEquals(8, guarda.celular { ByteArray(it) }.size)
    }

    @Test fun escolhaQueNaoExisteMaisESaltada() {
        val e = Programas.escolhe("huang")
        guarda.preferencias(Preferencias(escolhas = mapOf("huang/0" to e, "outro/0" to e.copy(programa = "outro"), "huang/7" to e.copy(etapa = 7), "livre/0" to Programas.escolhe("livre").let { it.copy(ajustes = it.ajustes.copy(canais = emptyList())) })))
        assertEquals(setOf("huang/0"), guarda.preferencias().escolhas.keys)
    }
}
