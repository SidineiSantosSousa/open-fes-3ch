package br.fes.nucleo

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ProgramasTest {
    private val json = Json
    private fun cada(f: (Programa, Int, Ajustes) -> Unit) { for (p in Programas.todos) for (e in 0 until maxOf(1, p.etapas.size)) f(p, e, p.valores(e)) }
    private fun comArea(a: Ajustes) = a.copy(canais = a.canais.map { if (it.ativo) it.copy(areaCm2 = 16) else it })

    @Test fun `campo digitado`() {
        for ((t, v) in listOf("2" to 20, "2,5" to 25, "2.5" to 25, " 2,50 " to 25, "0" to 0, "10" to 100, "0,1" to 1)) assertEquals(t, v, Campo.SUBIDA.le(t))
        for (t in listOf("", " ", "a", "2,55", "-1", "10,1", "1e9", "1e999999", "1,2,3", "123456789", "2 s", "∞", "NaN")) assertNull(t, Campo.SUBIDA.le(t))
        for (c in Campo.entries) {
            for (v in listOf(c.min, c.min + 1, c.max)) assertEquals("$c $v", v, c.le(c.mostra(v)))
            assertNull("$c", c.le(c.mostra(c.max + 1)))
        }
        assertNull(Campo.FREQUENCIA.le("0")); assertNull(Campo.FREQUENCIA.le("35,5")); assertEquals(35, Campo.FREQUENCIA.le("35,0"))
        assertEquals("2,5 s", Campo.SUBIDA.comUnidade(25)); assertEquals("2 s", Campo.SUBIDA.comUnidade(20)); assertEquals("de 0 a 10 s", Campo.SUBIDA.faixa)
        assertEquals("12,5 mA", mostraCorrente(1250)); assertEquals("0,0 mA", mostraCorrente(0)); assertEquals("14,06 mA", mostraCorrente(1406))
    }

    @Test fun `valores de todos os programas cabem nas faixas`() {
        assertEquals(Programas.todos.size, Programas.todos.map { it.codigo }.toSet().size); assertEquals(8, Programas.todos.size)
        cada { p, e, a ->
            for (c in Campo.entries) a[c]?.let { assertTrue("${p.codigo}/$e $c = $it", it in c.min..c.max) }
            assertNull("${p.codigo}: a duração é escolha da pessoa", a.fase)
            assertTrue("${p.codigo}: nenhuma área inventada", a.canais.all { it.areaCm2 == null })
            assertEquals(CANAIS, a.canais.size)
            assertEquals(p.livre, a.canais.none { it.ativo })
        }
    }

    @Test fun `cada programa pede só o que falta`() = cada { p, e, a ->
        val faltam = Campo.entries.filter { a[it] == null }
        val esperados = when (p.codigo) {
            "livre" -> Campo.entries
            "wilson" -> listOf(Campo.FREQUENCIA, Campo.FASE, Campo.SUBIDA, Campo.DESCIDA)
            "huang" -> listOf(Campo.FASE, Campo.SUBIDA, Campo.DESCIDA)
            else -> listOf(Campo.FASE)
        }
        assertEquals("${p.codigo}/$e", esperados, faltam)
        val q = a.problemas()
        assertTrue(q.toString(), q.any { it.startsWith("Falta preencher: ") && esperados.all { c -> it.contains(c.nome.lowercase()) } })
        assertEquals("${p.codigo}/$e: ${q}", 2, q.size)       /* o outro é a área, ou o canal no personalizado */
        if (!p.livre) for ((fase, aceita) in p.opcoesFase) {
            val cheio = comArea(a).copy(fase = fase, frequencia = a.frequencia ?: p.faixaFrequencia!!.first, subida = a.subida ?: 10, descida = a.descida ?: 10)
            assertEquals("${p.codigo}/$e com $fase µs: ${cheio.problemas()}", aceita, cheio.problemas().isEmpty())
        }
    }

    @Test fun `duração impressa tem duas leituras`() {
        assertEquals(listOf(150 to true, 300 to true), Programas.de("sentandreu35").opcoesFase)
        assertEquals("no estudo de 200 µs só uma leitura cabe no aparelho", listOf(100 to false, 200 to true), Programas.de("huang").opcoesFase)
        assertEquals(listOf(250 to true, 500 to true), Programas.de("zhou").opcoesFase)
        assertTrue(Programas.LIVRE.opcoesFase.isEmpty())
    }

    @Test fun `etapas mudam o que o estudo mudou`() {
        val s = Programas.de("sentandreu35")
        assertEquals(listOf(250, 250, 250, 200, 150, 100, 50), s.etapas.indices.map { s.valores(it).repouso })
        assertEquals(listOf(20, 20, 10, 10, 10, 10, 10), s.etapas.indices.map { s.valores(it).subida })
        assertEquals(listOf(listOf(0), listOf(1)), (0..1).map { e -> Programas.de("zhou").valores(e).canais.withIndex().filter { it.value.ativo }.map { it.index } })
        val st = Programas.de("stowe").valores(0)
        assertEquals("um canal de cada vez", 300, st.canais[1].inicio); assertTrue(st.canais[1].inicio >= st.ligado!!); assertTrue(st.canais[1].inicio + st.ligado <= st.ciclo!!)
        assertEquals(s.valores(0), Programas.escolhe("sentandreu35", -5).ajustes); assertEquals(s.etapas.size - 1, Programas.escolhe("sentandreu35", 99).etapa)
        assertTrue(Programas.escolhe("não existe").registro.livre)
    }

    @Test fun `de onde veio cada valor`() {
        val e = Programas.escolhe("sentandreu35")
        assertFalse(e.alterada); assertNull(e.procedencia(Campo.FREQUENCIA)); assertEquals("O estudo informa 300 µs. Falta escolher, em Ajustar, como usar esse valor.", e.procedencia(Campo.FASE))
        assertEquals("Mínimo do aparelho. Não consta no estudo.", e.procedencia(Campo.INTERVALO))
        val lida = e.copy(ajustes = e.ajustes.copy(fase = 150), faseEscolhida = 150)
        assertFalse("escolher a leitura não é alterar", lida.alterada); assertEquals("Escolhido por você. O estudo informa 300 µs, sem dizer se é por fase.", lida.procedencia(Campo.FASE))
        val outra = lida.copy(ajustes = lida.ajustes.copy(fase = 200))
        assertTrue(outra.alterada); assertEquals(listOf(Campo.FASE), outra.alterados()); assertEquals("Alterado por você. O estudo informa 300 µs.", outra.procedencia(Campo.FASE))
        val f = e.copy(ajustes = e.ajustes.com(Campo.FREQUENCIA, 40))
        assertTrue(f.alterada); assertEquals("Alterado por você. No estudo: 35 Hz.", f.procedencia(Campo.FREQUENCIA))
        assertEquals("Alterado por você. No estudo: 2 s.", e.copy(ajustes = e.ajustes.com(Campo.SUBIDA, 25)).procedencia(Campo.SUBIDA))
        assertEquals("Escolhido por você. Não consta no estudo.", e.copy(ajustes = e.ajustes.com(Campo.INTERVALO, 100)).procedencia(Campo.INTERVALO))
        val h = Programas.escolhe("huang"); val h2 = h.copy(ajustes = h.ajustes.com(Campo.SUBIDA, 10))
        assertTrue(h2.alterada); assertEquals("Escolhido por você. Não consta no estudo.", h2.procedencia(Campo.SUBIDA))
        val areas = e.copy(ajustes = comArea(e.ajustes))
        assertFalse("a área é do eletrodo da pessoa", areas.alterada)
        assertTrue("trocar de canal é alterar", e.copy(ajustes = e.ajustes.comCanal(1, AjusteCanal(true, 16))).alterada)
        assertTrue(e.copy(ajustes = e.ajustes.comCanal(0, e.ajustes.canais[0].copy(inicio = 10))).alterada)
        val livre = Programas.escolhe("livre").let { it.copy(ajustes = it.ajustes.com(Campo.FREQUENCIA, 30)) }
        assertFalse(livre.alterada); assertNull(livre.procedencia(Campo.FREQUENCIA))
    }

    @Test fun `voltar ao estudo e trocar de programa mantêm só as áreas`() {
        val e = Programas.escolhe("stowe").let { it.copy(ajustes = comArea(it.ajustes).com(Campo.FREQUENCIA, 20).copy(fase = 150), faseEscolhida = 150) }
        val v = e.volta()
        assertFalse(v.alterada); assertEquals(40, v.ajustes.frequencia); assertNull(v.ajustes.fase); assertNull(v.faseEscolhida)
        assertEquals(listOf(16, 16, null), v.ajustes.canais.map { it.areaCm2 })
        assertEquals(listOf(16, 16, null), Programas.escolhe("huang", 0, e).ajustes.canais.map { it.areaCm2 })
        assertEquals(e, json.decodeFromString(Escolha.serializer(), json.encodeToString(Escolha.serializer(), e)))
    }

    @Test fun `problemas em frases`() {
        val a = Bancada.AJUSTES
        assertEquals(emptyList<String>(), a.problemas())
        fun um(x: Ajustes, trecho: String) { val q = x.problemas(); assertTrue("$q", q.size == 1 && q[0].contains(trecho)) }
        um(a.copy(canais = List(CANAIS) { AjusteCanal() }), "ao menos um canal")
        um(a.comCanal(1, AjusteCanal(true, null)), "área do eletrodo: canal 2"); um(a.comCanal(1, AjusteCanal(true, 201)), "área"); um(a.copy(fase = null), "duração de cada fase")
        um(a.copy(frequencia = 101), "de 1 a 100 Hz"); um(a.copy(subida = 31, descida = 30), "rampas somam"); um(a.copy(fase = 501), "Duração de cada fase")
        um(a.comCanal(0, AjusteCanal(true, 16, 41)), "Não cabe no ciclo de 10 s: canal 1"); um(a.comCanal(0, AjusteCanal(true, 16, -1)), "Não cabe")
        assertEquals(5000, a.copy(fase = 500).tetoCorrente); assertEquals(0, a.copy(fase = null).tetoCorrente)
    }
}
