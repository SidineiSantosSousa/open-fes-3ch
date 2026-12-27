package br.fes.nucleo

import java.util.Random
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** O leitor de músculo do aparelho fictício e o programa de verdade da placa T3: as mesmas ordens, nas mesmas horas, com a mesma pessoa de mentira.
    As respostas e as fases têm de ser iguais, nas mesmas horas. Os números saem de sinais com ruído diferente, e têm de ser parecidos. */
class LeitorIgualTest {
    private val porToque = Bancada.AJUSTES.copy(porToque = true, canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, botao = 1), AjusteCanal()))

    /** Uma mudança contada pela LEITURA: a hora, a fase, a vez, como acabou a última e o número dela. */
    private data class Mudou(val t: Int, val fase: FaseLeitura, val vez: Int, val fim: Fim, val numero: Int)

    private class Par(private val placa: PlacaViva) {
        val real = CelularCru(placa); val falso = FicticioTest.Cru(comLeitor = true); var t = 0; private set
        val doReal = mutableListOf<Mudou>(); val doFalso = mutableListOf<Mudou>(); private var vReal: Leitura? = null; private var vFalso: Leitura? = null
        /** Horas de cada LEITURA. */ val horasReal = mutableListOf<Int>(); val horasFalso = mutableListOf<Int>()
        init { falso.abre(); falso.anda(10_500); falso.testa(); real.testa(); real.alinha(); while (falso.t % 400 != 0L) falso.anda(1) }
        private fun nota(onde: MutableList<Mudou>, l: Leitura) { val m = Mudou(t, l.fase, l.vez, l.fim, l.numero); if (onde.lastOrNull()?.copy(t = t) != m) onde += m }
        fun anda(ms: Int) = repeat(ms / 5) {
            real.anda(5); falso.anda(5); t += 5
            real.leitura?.takeIf { it !== vReal }?.let { vReal = it; horasReal += t; nota(doReal, it) }; falso.leitura?.takeIf { it !== vFalso }?.let { vFalso = it; horasFalso += t; nota(doFalso, it) }
        }
        fun limpa() { doReal.clear(); doFalso.clear(); horasReal.clear(); horasFalso.clear() }
        /** O mesmo celular abre outra sessão nos dois. */
        fun reabre() { real.abre(); falso.ola(); real.alinha(); while (falso.t % 400 != 0L) falso.anda(1); limpa() }
        /** A mesma resposta dos dois. */
        fun ordem(tipo: Int, vararg d: Int): Resultado? {
            real.resposta = null; falso.resposta = null; val b = ByteArray(d.size) { d[it].toByte() }; real.manda(tipo, b); falso.manda(tipo, b); anda(15)
            assertEquals("aos $t ms, ordem $tipo ${d.toList()}, em ${real.estado!!.fase}", real.resposta, falso.resposta); return real.resposta
        }
        fun escuta(contrai: Int, canal: Int, gatilho: Int, janela: Int) = ordem(Tipo.ESCUTAR, contrai, canal, gatilho and 255, gatilho shr 8, janela)
        fun arma(a: Ajustes) { val d = a.bytes(); assertEquals(real.programa(d).u8(1), falso.programa(d)!!.ordinal); val r = crc16(d); anda(100); assertEquals(Resultado.COMECOU, ordem(Tipo.ARMAR, r and 255, r shr 8)); anda(900) }
        fun para() { ordem(Tipo.PARAR); anda(1000) }
        /** A pessoa, em décimos de µV. */
        fun sinal(c: Int, repouso: Int, esforco: Int, obedece: Boolean = true) { placa.manda("repouso ${c + 1} $repouso"); placa.manda("obedece ${c + 1} ${if (obedece) esforco else 0}"); falso.a.sinal(c, repouso, esforco, obedece) }
        fun forca(c: Int, n: Int) { placa.manda("forca ${c + 1} $n"); falso.a.fazForca(c, n > 0) }
        fun solto(c: Int, sim: Boolean) { placa.manda("ohms ${c + 1} ${if (sim) 0 else 500}"); falso.a.eletrodoSolto(c, sim) }
        fun mudo(c: Int, sim: Boolean) { placa.manda("leitor ${c + 1} ${if (sim) 0 else 1}"); falso.a.leitorMudo(c, sim) }
        fun aberto() = real.estado!!.lendo || falso.estado!!.lendo
        fun ateFechar(limite: Int) { val t0 = t; while (doReal.lastOrNull()?.fase != FaseLeitura.PARADO || doFalso.lastOrNull()?.fase != FaseLeitura.PARADO) { check(t - t0 < limite) { "não fechou: $doReal e $doFalso" }; anda(5) } }
        /** As mesmas mudanças, nas mesmas horas. [folga]: quanto as que dependem do nível podem se afastar. A vez dela, com o músculo parado, e os prazos não dependem. */
        fun confere(caso: String, folga: Int) {
            assertEquals("$caso\nplaca: $doReal\nfictício: $doFalso", doReal.map { it.copy(t = 0) }, doFalso.map { it.copy(t = 0) })
            for ((a, b) in doReal zip doFalso) assertTrue("$caso: placa $a, fictício $b", abs(a.t - b.t) <= if (a.fase == FaseLeitura.ESCUTA || a.fim == Fim.TEMPO || a.fim == Fim.NAO_RELAXOU) minOf(folga, 30) else folga)
        }
    }
    private fun par(f: Par.() -> Unit) = PlacaViva(t3 = true).use { Par(it).f() }

    private fun Random.entre(a: Int, b: Int) = a + nextInt(b - a + 1)
    /** Parecidos: um não passa de [vezes] o outro. */
    private fun perto(oque: String, a: Int, b: Int, vezes: Double) = assertTrue("$oque: placa $a, fictício $b", a == b || maxOf(a, b) <= vezes * minOf(a, b) + 1)

    /** Sinais de todo tipo nos três canais: bons, fracos, fio solto, leitor mudo. */
    @Test fun `os dois aprendem o mesmo`() {
        val vistas = mutableSetOf<Qualidade>(); val fins = mutableSetOf<Fim>()
        par {
            arma(porToque.copy(canais = List(CANAIS) { AjusteCanal(true, 16) }))
            for (semente in 1L..14L) {
                val s = Random(semente); val quais = s.entre(1, 7); var caso = "semente $semente, canais $quais"
                for (c in 0 until CANAIS) {
                    val r = s.entre(12, 60); val bom = s.nextInt(3) > 0; val e = if (bom) r * s.entre(30, 120) / 10 else r * s.entre(0, 5) / 10; val defeito = s.nextInt(6); solto(c, defeito == 0); mudo(c, defeito == 1); sinal(c, r, e)
                    caso += "; canal ${c + 1}: repouso $r, esforço $e" + (if (defeito == 0) ", solto" else if (defeito == 1) ", mudo" else "")
                }
                limpa(); assertEquals(Resultado.COMECOU, ordem(Tipo.ENSINAR, quais)); ateFechar(50_000); anda(20); confere(caso, 60)
                val a = real.leitura!!; val b = falso.leitura!!; fins += a.fim; assertEquals(caso, a.quais, b.quais)
                for (c in 0 until CANAIS) {
                    val x = a.canais[c]; val y = b.canais[c]; val onde = "$caso; canal ${c + 1}"; assertEquals(onde, x.qualidade, y.qualidade); vistas += x.qualidade
                    if (quais shr c and 1 == 1) { assertTrue("$onde: parada ${x.parada} e ${y.parada}", abs(x.parada - y.parada) <= 40); if (x.qualidade != Qualidade.MUDO) perto("$onde, rede", x.rede, y.rede, 1.25) }
                    if (x.qualidade == Qualidade.BOM || x.qualidade == Qualidade.FRACO) { perto("$onde, repouso", x.repouso, y.repouso, 1.7); perto("$onde, esforço", x.esforco, y.esforco, 1.35); perto("$onde, ponto", x.gatilho, y.gatilho, 1.5) }
                }
                anda(s.nextInt(4000))
            }
        }
        assertEquals("tem de passar por tudo", setOf(Qualidade.NADA, Qualidade.BOM, Qualidade.FRACO, Qualidade.REDE, Qualidade.MUDO), vistas); assertEquals(setOf(Fim.APRENDEU, Fim.NAO_APRENDEU), fins)
    }

    /** Um tranco no fio é forte, mas curto: não vale como esforço. Um segundo de força vale. */
    @Test fun `um tranco não ensina nada`() = par {
        arma(porToque); sinal(0, 12, 400, obedece = false)
        for ((dura, certo) in listOf(150 to Qualidade.FRACO, 1000 to Qualidade.BOM)) {
            limpa(); assertEquals(Resultado.COMECOU, ordem(Tipo.ENSINAR, 1))
            for (vez in 1..Leitura.ESFORCOS) {
                while (doReal.lastOrNull()?.let { it.fase == FaseLeitura.ESFORCO && it.vez == vez } != true) anda(5)
                anda(1000); forca(0, 400); anda(dura); forca(0, 0); anda(1000)
            }
            ateFechar(20_000); anda(20)
            for (l in listOf(real.leitura!!, falso.leitura!!)) with(l.canais[0]) { assertEquals("$dura ms", certo, qualidade); assertTrue("$dura ms: só a força não basta, esforço $esforco e repouso $repouso", esforco > 2 * repouso) }
            anda(1000)
        }
    }

    /** A janela em sessão, com a contração, e a prova sem choque. Cada uma acaba de um jeito. */
    @Test fun `as duas janelas acabam igual`() {
        val fins = mutableMapOf<Fim, Int>()
        for (emSessao in listOf(false, true)) par {
            arma(porToque.copy(ligado = 30, repouso = 10, sessao = 10)); if (emSessao) assertEquals(Resultado.FEITO, ordem(Tipo.INICIAR)); anda(1000)
            for (semente in 1L..40L) {
                val s = Random(semente); val c = s.nextInt(2); val g = s.entre(60, 400); val tenso = s.nextInt(6) == 0; val janela = s.entre(3, 6); val quer = s.nextInt(5)
                val caso = "semente $semente, em sessão $emSessao, canal ${c + 1}, ponto $g, tenso $tenso, $janela s, caso $quer"; for (i in 0..1) { solto(i, false); mudo(i, false); sinal(i, 12, 0) }
                if (tenso) { sinal(c, 12, 2 * g); forca(c, 2 * g) } else forca(c, 0); anda(500); limpa(); val pulsos = real.estado!!.canais[c].faltaS
                assertEquals(caso, 0, pulsos); assertEquals(caso, Resultado.COMECOU, escuta(if (emSessao) 1 shl c else 0, c, g, janela))
                /* a força, o defeito ou nada, um tempo depois de abrir */
                anda(s.entre(300, 500) * 5); if (!tenso) when (quer) { 0, 1 -> { sinal(c, 12, 2 * g); forca(c, 2 * g) }; 2 -> { sinal(c, 12, g / 2); forca(c, g / 2) }; 3 -> if (s.nextBoolean()) solto(c, true) else mudo(c, true); else -> ordem(if (emSessao) Tipo.DISPARAR else Tipo.ENSINAR, 0) }
                ateFechar(16_000); anda(20); confere(caso, 260); val f = doReal.last().fim; fins.merge(f, 1, Int::plus); if (f == Fim.TEMPO || f == Fim.BASTOU) { perto("$caso, pico", real.leitura!!.pico, falso.leitura!!.pico, 1.6); assertTrue(caso, abs(real.leitura!!.levouDs - falso.leitura!!.levouDs) <= 3) }
                anda(600); for (i in 0..1) assertEquals("$caso, contração do canal ${i + 1}", real.estado!!.canais[i].noTempoLigado, falso.estado!!.canais[i].noTempoLigado); assertEquals(caso, emSessao && f == Fim.BASTOU, real.estado!!.canais[c].noTempoLigado); forca(c, 0); anda(3500)
                /* o resultado vai de novo por 3 s, a cada 0,2 s, para não se perder */
                for ((horas, fim) in listOf(horasReal to doReal.last().t, horasFalso to doFalso.last().t)) { val depois = horas.filter { it >= fim }; assertTrue("$caso: $depois", depois.last() - fim in 2750..3050 && depois.size in 14..17) }
            }
        }
        for (f in listOf(Fim.BASTOU, Fim.TEMPO, Fim.NAO_RELAXOU, Fim.REDE, Fim.MUDO, Fim.CANCELADA)) assertTrue("tem de passar por tudo: $fins", fins.getOrDefault(f, 0) >= 3)
    }

    /** Cada recusa, uma por uma, e as mesmas ordens sorteadas em qualquer estado. */
    @Test fun `as duas recusam as mesmas ordens`() = par {
        val vistos = mutableMapOf<Pair<Int, Resultado?>, Int>()
        fun da(r: Resultado, tipo: Int, vararg d: Int) = assertEquals("ordem $tipo ${d.toList()} em ${real.estado!!.fase}", r, ordem(tipo, *d))
        fun daEscuta(r: Resultado, contrai: Int, canal: Int, gatilho: Int, janela: Int) = assertEquals("escutar $contrai $canal $gatilho $janela em ${real.estado!!.fase}", r, escuta(contrai, canal, gatilho, janela))
        /* parado */
        da(Resultado.ESTADO, Tipo.ENSINAR, 1); da(Resultado.ESTADO, Tipo.ENSINAR, 0); daEscuta(Resultado.ESTADO, 0, 0, 50, 5); da(Resultado.FORMATO, Tipo.ENSINAR); da(Resultado.FORMATO, Tipo.ENSINAR, 1, 0); da(Resultado.FORMATO, Tipo.ESCUTAR, 0, 0, 50, 0); da(Resultado.FORMATO, Tipo.ESCUTAR, 0, 0, 50, 0, 5, 0)
        /* programa que não é por toque */
        arma(porToque.copy(porToque = false)); da(Resultado.ESTADO, Tipo.ENSINAR, 1); da(Resultado.ESTADO, Tipo.ENSINAR, 0); daEscuta(Resultado.ESTADO, 0, 0, 50, 5); da(Resultado.FEITO, Tipo.INICIAR); daEscuta(Resultado.ESTADO, 1, 0, 50, 5); para()
        /* armado */
        arma(porToque); da(Resultado.FEITO, Tipo.ENSINAR, 0); for (q in listOf(4, 5, 7, 8, 9, 255)) da(Resultado.CANAL, Tipo.ENSINAR, q); daEscuta(Resultado.ESTADO, 1, 0, 50, 5); for (c in listOf(2, 3, 9, 255)) daEscuta(Resultado.CANAL, 0, c, 50, 5)
        for ((g, j) in listOf(9 to 5, 0 to 5, 20_001 to 5, 65_535 to 5, 50 to 2, 50 to 0, 50 to 21, 50 to 255)) daEscuta(Resultado.FAIXA, 0, 0, g, j); for ((g, j) in listOf(10 to 3, 20_000 to 20)) { daEscuta(Resultado.COMECOU, 0, 1, g, j); anda(300); da(Resultado.FEITO, Tipo.ENSINAR, 0) }
        da(Resultado.COMECOU, Tipo.ENSINAR, 3); anda(300); assertTrue(real.estado!!.lendo && falso.estado!!.lendo); da(Resultado.ESTADO, Tipo.ENSINAR, 1); daEscuta(Resultado.ESTADO, 0, 0, 50, 5); da(Resultado.ESTADO, Tipo.INICIAR); da(Resultado.ESTADO, Tipo.DISPARAR, 0); da(Resultado.FEITO, Tipo.ENSINAR, 0); da(Resultado.FEITO, Tipo.INICIAR)
        /* em sessão */
        da(Resultado.ESTADO, Tipo.ENSINAR, 1); da(Resultado.ESTADO, Tipo.ENSINAR, 0); for (q in listOf(4, 8, 255)) daEscuta(Resultado.CANAL, q, 0, 50, 5); daEscuta(Resultado.COMECOU, 3, 0, 50, 5); da(Resultado.ESTADO, Tipo.DISPARAR, 1); da(Resultado.SEM_CONTRACAO, Tipo.CORRENTE, 0, 100, 0); da(Resultado.FEITO, Tipo.CORRENTE, 0, 0, 0); daEscuta(Resultado.ESTADO, 1, 0, 50, 5)
        da(Resultado.FEITO, Tipo.DISPARAR, 0); da(Resultado.FEITO, Tipo.DISPARAR, 1); anda(500); for ((q, c) in listOf(1 to 0, 2 to 1, 0 to 1)) daEscuta(Resultado.DESCANSO, q, c, 50, 5); anda(6000); daEscuta(Resultado.DESCANSO, 1, 0, 50, 5); daEscuta(Resultado.DESCANSO, 3, 1, 50, 5); daEscuta(Resultado.COMECOU, 2, 0, 50, 5); da(Resultado.FEITO, Tipo.DISPARAR, 0); para(); da(Resultado.ESTADO, Tipo.ENSINAR, 1)
        /* sorteadas, sempre longe de uma virada: ali a demora da serial, que só a placa tem, decidiria a resposta */
        for (semente in 1L..6L) {
            val s = Random(semente); arma(porToque.copy(ligado = 30, repouso = 10, porToque = s.nextInt(5) > 0))
            repeat(60) {
                do anda(100 + 5 * s.nextInt(200)) while (listOf(doReal, doFalso).any { m -> m.isNotEmpty() && t - m.last().t < 60 } || real.estado!!.canais.map { it.noTempoLigado to it.faltaS } != falso.estado!!.canais.map { it.noTempoLigado to it.faltaS } || real.estado!!.lendo != falso.estado!!.lendo)
                val (tipo, r) = when (s.nextInt(9)) { 0, 1 -> Tipo.ENSINAR to ordem(Tipo.ENSINAR, s.nextInt(10)); 2, 3, 4 -> Tipo.ESCUTAR to escuta(s.nextInt(5), s.nextInt(4), if (s.nextInt(6) == 0) s.nextInt(12) else 50, 1 + s.nextInt(21)); 5, 6 -> Tipo.DISPARAR to ordem(Tipo.DISPARAR, s.nextInt(5)); 7 -> Tipo.INICIAR to ordem(Tipo.INICIAR); else -> Tipo.CORRENTE to ordem(Tipo.CORRENTE, s.nextInt(3), s.nextInt(2) * 100, 0) }
                vistos.merge(tipo to r, 1, Int::plus)
            }
            para()
        }
        for (par in listOf(Tipo.ENSINAR to Resultado.COMECOU, Tipo.ENSINAR to Resultado.FEITO, Tipo.ENSINAR to Resultado.ESTADO, Tipo.ENSINAR to Resultado.CANAL, Tipo.ESCUTAR to Resultado.COMECOU, Tipo.ESCUTAR to Resultado.ESTADO, Tipo.ESCUTAR to Resultado.CANAL, Tipo.ESCUTAR to Resultado.FAIXA, Tipo.INICIAR to Resultado.ESTADO, Tipo.INICIAR to Resultado.FEITO, Tipo.DISPARAR to Resultado.FEITO)) assertTrue("tem de passar por $par: $vistos", vistos.getOrDefault(par, 0) > 0)
    }

    /** Um canal que só começa 3 s depois do toque. Nesse meio tempo nada contrai, e mesmo assim nenhuma janela abre: a contração viria com ela aberta. Soltar antes disso libera. */
    @Test fun `canal que ainda vai começar também recusa`() = par {
        arma(porToque.copy(canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, inicio = 30, botao = 1), AjusteCanal()), ligado = 30, repouso = 40)); assertEquals(Resultado.FEITO, ordem(Tipo.INICIAR)); anda(500)
        fun ligados() = listOf(real.estado!!, falso.estado!!).map { e -> e.canais.any { it.noTempoLigado } }.distinct().single()
        assertEquals(Resultado.FEITO, ordem(Tipo.DISPARAR, 2)); repeat(3) { anda(800); assertFalse(ligados()); assertEquals(Resultado.DESCANSO, escuta(1, 0, 50, 5)); assertEquals("a prova sem choque também", Resultado.DESCANSO, escuta(0, 0, 50, 5)) }
        anda(1500); assertTrue(ligados()); assertEquals(Resultado.DESCANSO, escuta(1, 0, 50, 5)); anda(2500); assertFalse(ligados()); assertEquals("acabou", Resultado.COMECOU, escuta(1, 0, 50, 5)); assertEquals(Resultado.FEITO, ordem(Tipo.DISPARAR, 0)); anda(4000)
        assertEquals(Resultado.FEITO, ordem(Tipo.DISPARAR, 2)); anda(1000); assertEquals(Resultado.DESCANSO, escuta(1, 0, 50, 5)); assertEquals(Resultado.FEITO, ordem(Tipo.DISPARAR, 0)); anda(500); assertEquals("solto antes de começar", Resultado.COMECOU, escuta(1, 0, 50, 5)); anda(3000); assertFalse(ligados())
        /* uma contração cortada pela parada não fica na conta da sessão seguinte */
        assertEquals(Resultado.FEITO, ordem(Tipo.DISPARAR, 0)); anda(4000); assertEquals(Resultado.FEITO, ordem(Tipo.DISPARAR, 2)); anda(500); para(); arma(porToque); assertEquals(Resultado.COMECOU, escuta(0, 0, 50, 5))
    }

    /** O que a placa aprendeu é de quem estava ligado. Outra sessão começa sem nada, e o primeiro fim volta a ser o número 1. */
    @Test fun `cada sessão começa sem nada da outra`() = par {
        fun cada(f: (Leitura) -> Unit) { f(real.leitura!!); f(falso.leitura!!) }
        arma(porToque); sinal(0, 12, 200); assertEquals(Resultado.COMECOU, ordem(Tipo.ENSINAR, 1)); ateFechar(50_000); anda(20); cada { assertEquals(Fim.APRENDEU to 1, it.fim to it.numero); assertEquals(Qualidade.BOM, it.canais[0].qualidade) }
        limpa(); assertEquals(Resultado.COMECOU, escuta(0, 0, 70, 5)); anda(500); cada { assertTrue("na mesma sessão fica", it.canais[0].gatilho > 0); assertEquals(Fim.APRENDEU to 1, it.fim to it.numero) }; assertEquals(Resultado.FEITO, ordem(Tipo.ENSINAR, 0)); anda(20); cada { assertEquals(Fim.CANCELADA to 2, it.fim to it.numero) }
        para(); reabre(); arma(porToque); assertEquals(Resultado.COMECOU, escuta(0, 0, 70, 5)); anda(500)
        cada { l -> assertTrue("${l.fase}", l.fase != FaseLeitura.PARADO); assertEquals(Fim.NENHUM to 0, l.fim to l.numero); for (c in l.canais) { assertEquals(Qualidade.NADA, c.qualidade); assertEquals(listOf(0, 0, 0), listOf(c.repouso, c.esforco, c.gatilho)) } }
        assertEquals(Resultado.FEITO, ordem(Tipo.ENSINAR, 0)); anda(20); cada { assertEquals(Fim.CANCELADA to 1, it.fim to it.numero) }
    }

    /** A falha trava tudo, o prazo de armado espera o aprendizado e a parada fecha a janela. */
    @Test fun `falha e parada fecham as duas`() = par {
        arma(porToque); assertEquals(Resultado.COMECOU, ordem(Tipo.ENSINAR, 1)); anda(3000); ordem(Tipo.PARAR); anda(300); assertEquals(Fim.CANCELADA, real.leitura!!.fim); assertEquals(Fim.CANCELADA, falso.leitura!!.fim); assertEquals(real.estado!!.copy(quadrosRecusados = 0, ultimoContador = 0, entradaMv = 0, parMv = 0, saiMv = 0).toString().substringBefore("canais"), falso.estado!!.copy(quadrosRecusados = 0, ultimoContador = 0, entradaMv = 0, parMv = 0, saiMv = 0).toString().substringBefore("canais"))
        anda(12_000); arma(porToque); sinal(0, 12, 200); anda(50_000); assertEquals(Resultado.COMECOU, ordem(Tipo.ENSINAR, 1)); anda(50_000); for (e in listOf(real.estado!!, falso.estado!!)) assertEquals("não desarma enquanto aprende", Fase.ARMADO, e.fase); anda(45_000); for (e in listOf(real.estado!!, falso.estado!!)) assertEquals(Fase.ESPERA to Motivo.ARMADO_SEM_USO, e.fase to e.motivo)
    }
}
