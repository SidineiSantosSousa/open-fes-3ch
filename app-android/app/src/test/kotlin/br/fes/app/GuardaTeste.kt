package br.fes.app

import br.fes.nucleo.Chave
import br.fes.nucleo.Ponto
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

    /* ---- pessoas ---- */

    private val ponto = Ponto(1, 64, 30, 200, 1_797_600_000_000)

    @Test fun pessoasVoltamIguais() {
        val p = Preferencias(pessoas = listOf(Pessoa("Pessoa A", mapOf("cauraugh/1+2" to ponto, "livre/2" to ponto.copy(gatilho = 80)), 10), Pessoa("Pessoa B")), pessoa = "Pessoa A")
        assertTrue(guarda.preferencias(p)); assertEquals(p, guarda.preferencias())
    }

    /** O arquivo de antes das pessoas continua abrindo, com tudo o que tinha. */
    @Test fun arquivoAntigoContinuaAbrindo() {
        val e = Programas.escolhe("zhou", 1); guarda.preferencias(Preferencias("AA", false, Guarda.nome(e), mapOf(Guarda.nome(e) to e)))
        val f = File(pasta.root, "preferencias.json"); assertFalse("vazio não vai para o arquivo", "pessoa" in f.readText())
        assertEquals(Preferencias("AA", false, "zhou/1", mapOf("zhou/1" to e)), guarda.preferencias())
        f.writeText("""{"endereco":"AA","esquerda":false}"""); assertEquals(Preferencias("AA", false), guarda.preferencias())
    }

    /** O que não vale some sozinho, sem levar o resto do arquivo. */
    @Test fun pessoaEstragadaNaoLevaAsOutras() {
        val boa = Pessoa("Pessoa A", mapOf("livre/2" to ponto))
        guarda.preferencias(Preferencias("AA", pessoas = listOf(boa.copy(pontos = boa.pontos + ("livre/3" to ponto) + ("livre/2+3" to ponto.copy(gatilho = 5)) + ("x" to ponto) + ("livre/1+2" to ponto.copy(canal = 7)), janela = 4), Pessoa("pessoa a"), Pessoa(" "), Pessoa("y".repeat(25)), Pessoa("Pessoa   B")), pessoa = "Pessoa C"))
        assertEquals(Preferencias("AA", pessoas = listOf(boa, Pessoa("Pessoa B"))), guarda.preferencias())
        guarda.preferencias(Preferencias(pessoas = List(12) { Pessoa("Pessoa $it") })); assertEquals(Pessoa.MAXIMO, guarda.preferencias().pessoas.size)
    }

    /** Um campo que não abre some sozinho. O endereço, a mão, os programas, a outra pessoa e os outros pontos ficam. */
    @Test fun campoEstragadoNaoLevaOResto() {
        val e = Programas.escolhe("zhou", 1); val resto = Preferencias("AA", false, "zhou/1", mapOf("zhou/1" to e), listOf(Pessoa("Pessoa B", mapOf("livre/2" to ponto), 10)), "Pessoa B"); guarda.preferencias(resto)
        val f = File(pasta.root, "preferencias.json"); val certo = f.readText(); fun abre(de: String, para: String): Preferencias { assertTrue(de, de in certo); f.writeText(certo.replace(de, para)); return guarda.preferencias() }
        val bom = """{"canal":1,"gatilho":64,"repouso":30,"esforco":200,"quando":1797600000000}"""; val a = Pessoa("Pessoa A", mapOf("livre/2" to ponto)); fun com(p: Pessoa) = resto.copy(pessoas = listOf(p) + resto.pessoas)
        fun mais(pessoa: String) = abre("\"pessoas\":[", "\"pessoas\":[$pessoa,")
        fun comPonto(x: String) = mais("""{"nome":"Pessoa A","pontos":{"livre/1+2":$x,"livre/2":$bom}}""")
        assertEquals("inteiro", com(a.copy(pontos = mapOf("livre/1+2" to ponto, "livre/2" to ponto))), comPonto(bom)); assertEquals("campo de outra versão", com(a.copy(pontos = mapOf("livre/1+2" to ponto, "livre/2" to ponto))), comPonto(bom.replace("}", ",\"novo\":[1]}")))
        for (x in listOf(bom.replace("\"gatilho\":64,", ""), bom.replace("64", "null"), bom.replace("64", "80.5"), bom.replace("\"canal\":1", "\"canal\":99999999999"), "null", "\"x\"", "[]")) assertEquals(x, com(a), comPonto(x))
        assertEquals("sem o apelido", resto, mais("""{"pontos":{"livre/2":$bom}}""")); assertEquals("pessoa que é número", resto, mais("7")); assertEquals("pontos nulo", com(Pessoa("Pessoa A")), mais("""{"nome":"Pessoa A","pontos":null}""")); assertEquals("tempo que é texto", com(a), mais("""{"nome":"Pessoa A","janela":"dez","pontos":{"livre/2":$bom}}"""))
        /* fora das pessoas é igual */
        assertEquals(resto.copy(endereco = null), abre("\"endereco\":\"AA\"", "\"endereco\":{}")); assertEquals(resto.copy(esquerda = true), abre("\"esquerda\":false", "\"esquerda\":\"x\"")); assertEquals(resto, abre("\"escolhas\":{", "\"escolhas\":{\"huang/0\":{\"programa\":5},"))
        assertEquals(resto.copy(pessoas = emptyList(), pessoa = null), abre("\"pessoas\":[", "\"pessoas\":7,\"antes\":["))
    }

    @Test fun apelidos() {
        val ha = listOf(Pessoa("Pessoa A"))
        for (n in listOf("B", "Pessoa B", "ç".repeat(24), "\uD83D\uDE42".repeat(24), "  Pessoa  AA ")) assertNull(n, Pessoa.problema(n, ha))
        for ((n, diz) in listOf("" to "Escreva", " \n " to "Escreva", "z".repeat(25) to "24 letras", "a\u0007b" to "24 letras", " pessoa  a " to "Já há uma pessoa")) assertTrue(n, diz in Pessoa.problema(n, ha)!!)
        assertTrue("Apague uma" in Pessoa.problema("Pessoa I", List(8) { Pessoa("Pessoa $it") })!!); assertEquals("Pessoa B", Pessoa.limpa(" Pessoa \t B\n"))
    }
}
