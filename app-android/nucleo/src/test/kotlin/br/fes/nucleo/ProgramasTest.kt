package br.fes.nucleo

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** As durações de fase para experimentar o programa. O segundo valor diz se o aparelho aceita. */
internal val Programa.fasesDeTeste get() = base.fase?.let { listOf(it to true) } ?: opcoesFase.ifEmpty { listOf(150 to true, 200 to true) }

/** Completa o que o estudo não diz: um dos extremos, quando ele dá uma faixa, ou um valor qualquer. Só para teste. */
internal fun Programa.completo(etapa: Int, fase: Int, alto: Boolean): Ajustes {
    var a = valores(etapa).copy(fase = fase)
    for (c in Campo.entries) if (a[c] == null) a = a.com(c, faixas[c]?.let { if (alto) it.last else it.first } ?: if (c == Campo.SESSAO) 30 else 10)
    return a.copy(canais = a.canais.map { if (it.ativo) it.copy(areaCm2 = 16) else it })
}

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
        assertEquals(Programas.todos.size, Programas.todos.map { it.codigo }.toSet().size); assertEquals(16, Programas.todos.size)
        cada { p, e, a ->
            for (c in Campo.entries) a[c]?.let { assertTrue("${p.codigo}/$e $c = $it", it in c.min..c.max) }
            assertEquals("${p.codigo}: a duração só vem pronta quando o artigo diz o que ela conta", mapOf("nussbaum" to 150, "leguillou" to 200)[p.codigo], a.fase); if (a.fase != null) assertNull(p.codigo, p.faseImpressa)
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
            "huang", "knutson26" -> listOf(Campo.FASE, Campo.SUBIDA, Campo.DESCIDA)
            "knutson16" -> listOf(Campo.FASE, Campo.DESCIDA)
            "ramirez" -> listOf(Campo.FASE, Campo.LIGADO, Campo.REPOUSO)
            "nussbaum" -> listOf(Campo.FREQUENCIA, Campo.SUBIDA, Campo.DESCIDA, Campo.REPOUSO)
            "leguillou" -> listOf(Campo.SUBIDA, Campo.DESCIDA, Campo.REPOUSO, Campo.SESSAO)
            else -> listOf(Campo.FASE)
        }
        assertEquals("${p.codigo}/$e", esperados, faltam)
        val q = a.problemas()
        assertTrue(q.toString(), q.any { it.startsWith("Falta preencher: ") && esperados.all { c -> it.contains(a.nome(c).lowercase()) } })
        assertEquals("${p.codigo}/$e: ${q}", 2, q.size)       /* o outro é a área, ou o canal no personalizado */
        if (!p.livre) for ((fase, aceita) in p.fasesDeTeste) for (alto in listOf(false, true)) {
            val cheio = p.completo(e, fase, alto)
            assertEquals("${p.codigo}/$e com $fase µs: ${cheio.problemas()}", aceita, cheio.problemas().isEmpty())
        }
    }

    @Test fun `duração impressa tem duas leituras`() {
        assertEquals(listOf(150 to true, 300 to true), Programas.de("sentandreu35").opcoesFase)
        assertEquals("no estudo de 200 µs só uma leitura cabe no aparelho", listOf(100 to false, 200 to true), Programas.de("huang").opcoesFase)
        assertEquals(listOf(250 to true, 500 to true), Programas.de("zhou").opcoesFase)
        assertTrue(Programas.LIVRE.opcoesFase.isEmpty())
    }

    @Test fun `cada programa mostra os eletrodos dos canais que usa`() {
        val usados = Programas.todos.filter { !it.livre }.onEach { p ->
            val e = p.eletrodos!!
            val canais = (0 until maxOf(1, p.etapas.size)).flatMap { i -> p.valores(i).canais.withIndex().filter { it.value.ativo }.map { it.index + 1 } }.toSortedSet()
            assertEquals(p.codigo, canais, e.pontos.map { it.canal }.toSortedSet()); assertTrue(p.codigo, canais.all { c -> e.pontos.count { it.canal == c } == 2 && e.pontos.filter { it.canal == c }.map { it.face }.toSet().size == 1 })
            assertTrue("${p.codigo}: dentro do antebraço", e.pontos.all { it.y in 188f..460f && it.x in -40f..45f && it.lugar.endsWith(".") }); assertTrue(p.codigo, e.precisao.texto.isNotEmpty())
            assertTrue("${p.codigo}: sem fonte do lugar", e.fonte != null || e.precisao == Precisao.MARCOS || e.precisao == Precisao.MEDIDA)
            /* eletrodos que não se encostam */
            for (a in e.pontos) for (b in e.pontos) if (a !== b && a.face == b.face && p.codigo != "wilson") assertTrue("${p.codigo}: ${a.lugar} em cima de ${b.lugar}", kotlin.math.abs(a.x - b.x) >= ((a.largo ?: a.mm) + (b.largo ?: b.mm)) / 2 || kotlin.math.abs(a.y - b.y) >= (a.mm + b.mm) / 2)
        }
        assertEquals(15, usados.size); assertEquals(listOf("cronica", "geral", "mistos", "primeiros"), Programas.grupos.map { it.codigo }); assertEquals(Programas.grupos.map { it.codigo }, usados.map { it.grupo }.distinct())
    }

    /** programas/LISTA.md é escrita pela conta do PC (app-pc/nucleo/src/programas.rs): as duas têm de dizer o mesmo. */
    @Test fun `pulsos em palavras iguais aos da lista`() {
        val lista = java.io.File("../../programas/LISTA.md").readText().replace("\r\n", "\n"); assertTrue(Programas.palavras in lista); assertNull(Programas.LIVRE.pulsos(0))
        for (p in Programas.todos.filter { !it.livre }) {
            val parte = lista.substringAfter("\n### ${p.nome}\n", "").substringBefore("\n### "); assertTrue(p.codigo, p.para in parte)
            if (p.etapas.isEmpty()) assertTrue("${p.codigo}: ${p.pulsos(0)}", "\n**Pulsos:** ${p.pulsos(0)}\n" in parte)
            else p.etapas.forEachIndexed { i, e -> assertTrue("${p.codigo}/$i: ${p.pulsos(i)}", "\n- ${e.nome}: ${p.pulsos(i)}\n" in parte) }
        }
    }

    @Test fun `programas por toque`() {
        val t = Programas.todos.filter { it.base.porToque }; assertEquals(listOf("cauraugh", "ramirez", "leguillou"), t.map { it.codigo })
        for (p in t) { assertEquals(p.codigo, p.movimentos.size, p.base.botoes.size); assertEquals(p.movimentos, p.base.botoes.indices.map { p.movimento(p.base, it) }) }
        val r = Programas.de("ramirez").base; assertEquals("abrir usa dois canais, pegar um", listOf(listOf(0, 1), listOf(2)), r.botoes); assertEquals(listOf(0, 5, 0), r.canais.map { it.inicio })
        assertTrue("os outros não têm nome de botão", Programas.todos.none { !it.base.porToque && it.movimentos.isNotEmpty() })
    }

    @Test fun `valor que não é bem o do artigo leva aviso`() {
        val c = Programas.escolhe("cauraugh"); val aviso = "O estudo fazia cerca de 90 min; o aparelho vai até 60."
        assertEquals(60, c.ajustes.sessao); assertEquals(aviso, c.procedencia(Campo.SESSAO)); assertEquals("Alterado por você. $aviso", c.copy(ajustes = c.ajustes.com(Campo.SESSAO, 40)).procedencia(Campo.SESSAO))
        val n = Programas.escolhe("nussbaum"); val inteiro = "A revisão aceita 200 ou 300 µs e conta o pulso inteiro, com as duas fases."
        assertEquals("o artigo diz que conta o pulso inteiro: metade para cada fase, sem perguntar", 150, n.ajustes.fase); assertTrue(n.registro.opcoesFase.isEmpty()); assertEquals(inteiro, n.procedencia(Campo.FASE)); assertFalse(n.alterada)
        n.copy(ajustes = n.ajustes.copy(fase = 160)).let { assertTrue(it.alterada); assertEquals(listOf(Campo.FASE), it.alterados()); assertEquals("Alterado por você. $inteiro", it.procedencia(Campo.FASE)); assertEquals(150, it.volta().ajustes.fase) }
        assertEquals("Falta digitar. O estudo usou de 30 a 60 s.", n.procedencia(Campo.REPOUSO)); assertEquals("Escolhido por você. O estudo usou de 30 a 60 s. Este valor está fora.", n.copy(ajustes = n.ajustes.com(Campo.REPOUSO, 290)).procedencia(Campo.REPOUSO))
        val l = Programas.escolhe("leguillou"); assertEquals("o artigo diz que é por fase", 200, l.ajustes.fase); assertTrue(l.registro.opcoesFase.isEmpty()); assertNull(l.procedencia(Campo.FASE)); assertFalse(l.alterada)
        assertEquals("Alterado por você. No estudo: 200 µs.", l.copy(ajustes = l.ajustes.copy(fase = 210)).procedencia(Campo.FASE)); assertEquals("Falta digitar. O estudo usou de 0,5 a 2 s. Era a espera mínima entre dois comandos.", l.procedencia(Campo.REPOUSO))
        val k = Programas.escolhe("knutson16"); assertEquals("Falta digitar. O estudo usou de 0 a 250 µs, sem dizer se é por fase.", k.procedencia(Campo.FASE)); assertTrue(k.registro.opcoesFase.isEmpty())
        assertEquals("Escolhido por você. O estudo usou de 0 a 250 µs, sem dizer se é por fase. Este valor está fora.", k.copy(ajustes = k.ajustes.copy(fase = 260)).procedencia(Campo.FASE))
    }

    @Test fun `etapas mudam o que o estudo mudou`() {
        val k = Programas.de("knutson26"); assertEquals(listOf(60 to 140, 80 to 120, 100 to 100), k.etapas.indices.map { k.valores(it).ligado!! to k.valores(it).repouso!! })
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

    @Test fun `botão e começo mudados no mesmo canal são ditos os dois`() {
        val e = Programas.escolhe("ramirez"); fun com(f: (AjusteCanal) -> AjusteCanal) = e.copy(ajustes = e.ajustes.comCanal(1, f(e.ajustes.canais[1]))).mudouNoCanal(1)
        val botao = "Botão trocado por você. No estudo: Abrir."; val comeco = "Começo alterado por você. No estudo: 0,5 s."
        assertNull(com { it }); assertEquals(botao, com { it.copy(botao = 1) }); assertEquals(comeco, com { it.copy(inicio = 9) }); assertEquals("$botao $comeco", com { it.copy(botao = 1, inicio = 9) }); assertEquals("Tirado por você. No estudo, este canal faz parte.", com { it.copy(ativo = false, botao = 1) })
    }

    @Test fun `botões do modo por toque`() {
        val c = AjusteCanal(true, 16); val a = Bancada.AJUSTES
        assertTrue("no ciclo automático não há botão", a.botoes.isEmpty()); assertEquals(listOf(listOf(0, 1)), a.copy(porToque = true).botoes)
        assertEquals(listOf(listOf(1), listOf(0, 2)), a.copy(porToque = true, canais = listOf(c.copy(botao = 2), c, c.copy(botao = 2))).botoes)
        assertEquals("canal fora da sessão não tem botão", listOf(listOf(2)), a.copy(porToque = true, canais = listOf(c.copy(ativo = false), AjusteCanal(), c.copy(botao = 1))).botoes)
        assertEquals("só o terceiro byte muda", listOf(2), a.bytes().indices.filter { a.bytes()[it] != a.copy(porToque = true).bytes()[it] }); assertEquals(37, a.bytes().size)
        assertTrue(a.copy(porToque = true).resumo().startsWith("por toque; ")); assertFalse("toque" in a.resumo())
    }

    @Test fun `escolha guardada pela versão anterior continua valendo`() {
        val velha = """{"programa":"stowe","etapa":0,"ajustes":{"frequencia":40,"intervalo":80,"canais":[{"ativo":true,"areaCm2":16},{"ativo":true,"inicio":300},{}]}}"""
        val e = json.decodeFromString(Escolha.serializer(), velha)
        assertFalse(e.ajustes.porToque); assertEquals(listOf(0, 0, 0), e.ajustes.canais.map { it.botao }); assertEquals(300, e.ajustes.canais[1].inicio)
    }

    @Test fun `problemas em frases`() {
        val a = Bancada.AJUSTES
        assertEquals(emptyList<String>(), a.problemas())
        fun um(x: Ajustes, trecho: String) { val q = x.problemas(); assertTrue("$q", q.size == 1 && q[0].contains(trecho)) }
        um(a.copy(canais = List(CANAIS) { AjusteCanal() }), "ao menos um canal")
        um(a.comCanal(1, AjusteCanal(true, null)), "área do eletrodo: canal 2"); um(a.comCanal(1, AjusteCanal(true, 201)), "área"); um(a.copy(fase = null), "duração de cada fase")
        um(a.copy(frequencia = 101), "de 1 a 100 Hz"); um(a.copy(subida = 31, descida = 30), "rampas somam"); um(a.copy(fase = 501), "Duração de cada fase")
        um(a.comCanal(0, AjusteCanal(true, 16, 41)), "Não cabe no ciclo de 10 s: canal 1"); um(a.comCanal(0, AjusteCanal(true, 16, -1)), "Não cabe")
        um(a.comCanal(0, AjusteCanal(true, 16, 41)), "aumente o repouso."); um(a.copy(porToque = true).comCanal(0, AjusteCanal(true, 16, 41)), "aumente o descanso mínimo entre contrações.")
        um(a.copy(subida = 0, descida = 60), "Deixe ao menos 0,5 s antes dela."); um(a.copy(porToque = true, subida = 4, descida = 56), "só sobe antes da rampa de descida"); assertEquals(emptyList<String>(), a.copy(subida = 5, descida = 55).problemas())
        /* por toque, um pulso no alto da rampa em toda contração: 1/35 s e mais 0,1 s, em décimos para cima */
        val t = a.copy(porToque = true, subida = 10, descida = 10); um(t.copy(ligado = 21), "ao menos 0,2 s de corrente firme"); assertEquals(emptyList<String>(), t.copy(ligado = 22).problemas()); um(t.copy(ligado = 30, frequencia = 1), "ao menos 1,1 s de corrente firme"); assertEquals(emptyList<String>(), t.copy(ligado = 31, frequencia = 1).problemas())
        um(a.copy(porToque = true, subida = 5, descida = 55), "corrente firme entre as rampas")
        assertEquals(5000, a.copy(fase = 500).tetoCorrente); assertEquals(0, a.copy(fase = null).tetoCorrente)
    }
}
