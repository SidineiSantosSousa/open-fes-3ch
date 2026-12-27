package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private val CHAVE = Chave(ByteArray(8) { it.toByte() }, ByteArray(16) { (it * 7).toByte() })

private fun ajustes(sessaoMin: Int = 1, descida: Int = 10) = Ajustes(35, 300, 80, 10, descida, 60, 40, sessaoMin,
    listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, 40), AjusteCanal()))

/** O app de verdade ([Controle]) ligado ao aparelho fictício, com relógio simulado e tiques de 50 ms. */
internal class Banco(chaveDoApp: Chave = CHAVE, comLeitor: Boolean = false) {
    var t = 1_000L
    var mudo = false                                            /* o app travou: nada mais sai dele */
    val eventos = mutableListOf<Evento>()
    private var n = 0
    private val sorteia = { k: Int -> n++; ByteArray(k) { (n * 31 + it).toByte() } }
    val segredo get() = CHAVE.segredo; val celular = ByteArray(8) { 9 }
    /** Quem estiver no meio do caminho: devolve a linha que segue, ou nulo. */
    var doApp: (ByteArray) -> ByteArray? = { it }; var daPlaca: (ByteArray) -> ByteArray? = { it }
    val aparelho: AparelhoFicticio = AparelhoFicticio(CHAVE, sorteia, { t }, comLeitor) { l -> daPlaca(l)?.let(controle::recebe) }
    val controle: Controle = Controle(chaveDoApp, celular, sorteia, { t }, { linha, _ -> doApp(linha)?.let(aparelho::recebe) }, { eventos += it })
    val v get() = controle.vista
    val e get() = v.estado!!

    fun anda(ms: Int) = repeat(ms) { t++; if (t % 50 == 0L) { if (!mudo) controle.tique(); aparelho.tique() } }
    fun ate(limite: Int, cond: () -> Boolean): Int { var k = 0; while (!cond()) { assertTrue("não chegou em $limite ms: $v", k < limite); anda(1); k++ }; return k }
    fun conecta() { aparelho.conectou(); controle.conectou(); ate(1000) { v.atual } }
    /** O app percebe o silêncio e abre outra sessão sozinho, sem mandar ordem nenhuma. */
    fun reconecta() { ate(2_500) { eventos.any { it is Evento.Caiu } }; ate(5_000) { v.atual } }
    fun testa() {
        ate(11_000) { v.podeTestar }
        assertTrue(controle.testar())
        ate(2_000) { e.passoTeste == 4 }
        anda(5_000); assertEquals(4, e.passoTeste)
        aparelho.botaoParada(true); anda(400); assertTrue(e.paradaApertada); aparelho.botaoParada(false)
        ate(9_000) { v.fase == Fase.ESPERA }
        assertTrue(e.testeFeito); assertEquals(Motivo.TESTE_OK, e.motivo)
    }
    fun ativa(a: Ajustes = ajustes()) {
        conecta(); testa()
        assertTrue(controle.armar(a)); ate(1_500) { v.podeIniciar }
        assertTrue(controle.iniciar()); ate(500) { v.fase == Fase.ATIVO }
    }
    /** Sobe como a pessoa: um toque por vez, à espera da resposta. */
    fun sobeAte(c: Int, valor: Int) { while (v.corrente[c] < valor) { ate(500) { v.podeSubir(c) }; assertTrue(controle.sobe(c)); ate(500) { v.livre } } }
    /** Depois de parar, nada volta sozinho. */
    fun morto() { repeat(300) { anda(100); if (v.atual) { assertFalse(e.fase.energizada); assertTrue(e.canais.all { it.agora == 0 && it.escolhida == 0 }) } } }
}

class FicticioTest {
    @Test fun sessaoInteira() {
        val b = Banco(); b.conecta()
        assertTrue(b.eventos.contains(Evento.Conectou)); assertFalse(b.e.testeFeito)
        assertTrue("ao ligar espera a descarga", b.e.esperaS in 9..10); assertFalse(b.v.podeTestar)
        b.testa(); assertEquals(Motivo.TESTE_OK, b.e.motivo)
        val a = ajustes()
        assertTrue(b.controle.armar(a)); b.ate(1_500) { b.v.podeIniciar }
        assertTrue(b.e.canais.all { it.saude }); assertTrue(b.e.programaAceito)
        assertTrue(b.controle.iniciar()); b.ate(500) { b.v.fase == Fase.ATIVO }
        assertEquals(listOf(0, 0, 0), b.v.corrente); assertTrue(b.e.restaS in 59..60)
        b.sobeAte(0, 1000); b.sobeAte(1, 800)
        var m0 = 0; var m1 = 0; var zerou = false
        repeat(200) { b.anda(50); m0 = maxOf(m0, b.e.canais[0].agora); m1 = maxOf(m1, b.e.canais[1].agora); if (b.e.canais[0].agora == 0) zerou = true }
        assertEquals(1000, m0); assertEquals(800, m1); assertTrue("repouso do ciclo", zerou)
        assertEquals(0, b.e.canais[2].agora); assertFalse(b.controle.sobe(2))
        b.ate(62_000) { b.v.fase == Fase.ESPERA }
        assertEquals(Motivo.FIM_SESSAO, b.e.motivo); assertNull(b.v.emVigor); b.morto()
        assertTrue("arma de novo só por ordem", b.controle.armar(a)); b.ate(1_500) { b.v.podeIniciar }
        assertEquals(listOf(0, 0, 0), b.v.corrente)
        assertTrue(b.eventos.none { it is Evento.Negada || it is Evento.SemResposta || it is Evento.Caiu }); assertEquals(0, b.e.quadrosRecusados); assertEquals(0, b.controle.quadrosRuins)
    }

    @Test fun pararTodos() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 800); b.anda(3000)
        assertTrue(b.controle.parar()); assertTrue(b.ate(1000) { b.v.parada == Parada.NENHUMA } <= 150)
        b.ate(300) { b.v.fase == Fase.ESPERA }
        assertEquals(Motivo.PEDIDO_APP, b.e.motivo); assertTrue(b.e.testeFeito); b.morto()
    }

    @Test fun pararEmCadaFase() {
        for (quando in listOf(Fase.TESTE, Fase.ARMANDO, Fase.ARMADO)) {
            val b = Banco(); b.conecta()
            if (quando == Fase.TESTE) { b.ate(11_000) { b.v.podeTestar }; b.controle.testar() } else { b.testa(); b.controle.armar(ajustes()) }
            b.ate(1_500) { b.v.fase == quando }
            assertTrue(b.controle.parar()); b.ate(500) { b.v.fase == Fase.ESPERA }
            assertEquals(Motivo.PEDIDO_APP, b.e.motivo); assertEquals(quando != Fase.TESTE, b.e.testeFeito); b.morto()
        }
    }

    @Test fun botaoDaCaixa() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 500)
        b.ate(60) { b.t % 50 == 5L }                            /* toque de 20 ms, inteiro entre dois tiques */
        b.aparelho.botaoParada(true); b.anda(20); b.aparelho.botaoParada(false)
        b.ate(300) { b.v.fase == Fase.ESPERA }; assertEquals(Motivo.PARADA_FISICA, b.e.motivo); b.morto()
        b.aparelho.botaoParada(true); b.anda(300); assertTrue(b.e.paradaApertada); assertFalse(b.v.podeArmar); assertFalse(b.controle.armar(ajustes()))
        b.aparelho.botaoParada(false); b.anda(300); assertTrue(b.v.podeArmar)
    }

    @Test fun semOuvirOCelular() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 500); b.mudo = true
        val inicio = b.t; var ultimo = b.t; var antes = b.e     /* enquanto a sessão existe, o aparelho fala a cada 250 ms */
        repeat(5_000) { b.anda(1); if (b.e !== antes) { antes = b.e; ultimo = b.t } }
        assertTrue("falou por ${ultimo - inicio} ms", ultimo - inicio in 800..1_600)
        b.mudo = false; b.reconecta()
        assertEquals(Motivo.SEM_COMUNICACAO, b.e.motivo); assertEquals(Fase.ESPERA, b.v.fase)
        assertTrue(b.eventos.contains(Evento.Caiu(true))); assertTrue(b.e.testeFeito); b.morto()
    }

    @Test fun conexaoCaiu() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 500)
        b.aparelho.caiu(); b.controle.caiu(); assertFalse(b.v.atual); b.anda(3000); b.conecta()
        assertEquals(Motivo.SEM_COMUNICACAO, b.e.motivo); assertEquals(Fase.ESPERA, b.v.fase); b.morto()
    }

    @Test fun eletrodoSoltou() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 1200); b.sobeAte(1, 500)
        b.ate(12_000) { b.e.canais[0].agora == 1200 }; b.anda(300)
        b.aparelho.eletrodoSolto(0, true); b.ate(800) { b.e.canais[0].solto }
        assertEquals(0, b.v.corrente[0]); assertEquals(500, b.v.corrente[1]); assertEquals(Fase.ATIVO, b.v.fase); assertTrue(b.eventos.contains(Evento.Soltou(0)))
        b.aparelho.eletrodoSolto(0, false); b.anda(12_000); assertEquals("não volta sozinho", 0, b.v.corrente[0])
        b.sobeAte(0, 200); b.anda(300); assertFalse(b.e.canais[0].solto)
    }

    @Test fun soltouEQuemMandaAindaNaoSabe() {
        var cegas = 0; var sabidas = 0
        for (k in 0 until 45) {
            val c = Cru(); c.ativa(ajustes().copy(ligado = 100).bytes()); for (v in 200..1200 step 200) assertEquals(Resultado.FEITO, c.corrente(0, v)); c.anda(6000); assertEquals(1200, c.estado!!.canais[0].agora)
            c.a.eletrodoSolto(0, true); c.anda(20 * k); val sabia = c.estado!!.canais[0].solto; val r = c.corrente(0, 200)
            if (c.extra != 2L) { assertEquals(Resultado.FEITO, r); continue }                /* a placa ainda não tinha percebido: baixou */
            if (sabia) { sabidas++; assertEquals(Resultado.FEITO, r); continue }
            cegas++; assertEquals(Resultado.ESTADO, r); assertEquals(Resultado.FEITO, c.corrente(0, 0)); c.anda(260); assertTrue(c.estado!!.canais[0].solto); assertEquals(0, c.estado!!.canais[0].escolhida); assertEquals(Resultado.FEITO, c.corrente(0, 200)); c.anda(260); assertEquals(200, c.estado!!.canais[0].escolhida)
        }
        assertTrue("cegas $cegas, sabidas $sabidas", cegas >= 5 && sabidas >= 5)
    }

    /** Como na placa: quem baixou sem saber do limite de tensão ainda fica sabendo pelo próximo ESTADO, uma vez. */
    @Test fun faltouTensaoEQuemMandaNaoSabia() {
        var cegas = 0; var sabidas = 0
        for (k in 0 until 60) for (perdido in listOf(false, true)) {
            val c = Cru(); c.ativa(ajustes().copy(ligado = 100).bytes()); for (v in 200..1200 step 200) assertEquals(Resultado.FEITO, c.corrente(0, v)); c.anda(6000 + 4 * k); c.a.eletrodoSolto(0, true); c.anda(5 * k)
            if (perdido && c.estado!!.canais[0].saturado) continue
            var antes = c.ouvida; if (perdido) { var n = 0; while (!c.estado!!.canais[0].saturado && n++ < 600) { antes = c.ouvida; c.anda(1) }; if (!c.estado!!.canais[0].saturado) continue }; val sabia = c.estado!!.canais[0].saturado && !perdido
            c.resposta = null; c.manda(Tipo.CORRENTE, byteArrayOf(0, (500 and 255).toByte(), (500 shr 8).toByte()), if (perdido) antes else c.ouvida); c.anda(3); if (c.extra != 1L) continue; assertEquals(Resultado.FEITO, c.resposta); if (sabia) sabidas++ else cegas++
            fun outro(): Boolean { val e = c.estado; while (c.estado === e) c.anda(1); return c.estado!!.canais[0].saturado }; assertEquals("$k $perdido", !sabia, outro()); assertFalse(outro()); assertEquals(Resultado.FEITO, c.corrente(0, 550))
        }
        assertTrue("cegas $cegas, sabidas $sabidas", cegas >= 5 && sabidas >= 2)
    }

    /** A ordem cita a mensagem logo antes do ESTADO que contou a perda, que ainda não tinha chegado a quem manda. */
    @Test fun soltouECitaAMensagemDeAntes() {
        val c = Cru(); c.ativa(ajustes().copy(ligado = 100).bytes()); for (v in 200..1200 step 200) assertEquals(Resultado.FEITO, c.corrente(0, v)); c.anda(6000)
        c.a.eletrodoSolto(0, true); var antes = c.ouvida; var k = 0; while (!c.estado!!.canais[0].solto) { antes = c.ouvida; c.anda(1); assertTrue(++k < 5000) }
        assertEquals(c.ouvida, antes + 1); c.resposta = null; c.manda(Tipo.CORRENTE, byteArrayOf(0, 200.toByte(), 0), antes); c.anda(3); assertEquals(Resultado.ESTADO, c.resposta); assertEquals(Resultado.FEITO, c.corrente(0, 200))
    }

    @Test fun eletrodoSoltoDesdeOComeco() {
        val b = Banco(); b.ativa(); b.aparelho.eletrodoSolto(0, true)
        b.sobeAte(0, 500); b.anda(12_000); assertEquals("com 5 mA o aviso não acende na demonstração", 500, b.v.corrente[0])
        b.sobeAte(0, 650); b.ate(12_000) { b.e.canais[0].solto }; assertEquals("abaixo de 7 mA o aviso aceso também vale", 0, b.v.corrente[0]); b.anda(300)
        b.sobeAte(0, 800); b.ate(12_000) { b.e.canais[0].solto }; assertEquals(0, b.v.corrente[0])
    }

    @Test fun falhaEReconhecer() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 500); b.ate(12_000) { b.e.canais[0].agora > 0 }; b.anda(200)
        b.aparelho.travaCanal(1); b.ate(500) { b.v.fase == Fase.FALHA }
        assertEquals(24, b.e.motivo); assertEquals(1, b.e.canalMotivo); assertFalse(b.e.testeFeito); assertFalse(b.v.podeTestar)
        assertTrue(b.controle.reconhecer()); b.ate(500) { b.v.fase == Fase.ESPERA }
        assertTrue("espera a descarga", b.e.esperaS in 8..10); assertFalse(b.v.podeTestar); assertFalse(b.v.podeArmar); b.morto()
        assertTrue(b.v.podeTestar); assertFalse("a falha pede novo teste", b.v.podeArmar)
        b.testa(); assertTrue(b.v.podeArmar)
        b.aparelho.travaCanal(0); b.anda(300); assertEquals("sem energia não há trava", Fase.ESPERA, b.v.fase)
    }

    @Test fun prazosDaPessoa() {
        val b = Banco(); b.conecta(); b.ate(11_000) { b.v.podeTestar }; b.controle.testar()
        b.ate(63_000) { b.v.fase == Fase.ESPERA && b.e.motivo != 0 }; assertEquals(Motivo.SEM_PARADA_NO_TESTE, b.e.motivo); assertFalse(b.e.testeFeito)
        b.testa(); b.controle.armar(ajustes()); b.ate(1_500) { b.v.fase == Fase.ARMADO }
        val k = b.ate(62_000) { b.v.fase == Fase.ESPERA }; assertTrue("$k", k in 59_500..60_500); assertEquals(Motivo.ARMADO_SEM_USO, b.e.motivo)
    }

    @Test fun rampaFinal() {
        val b = Banco(); b.ativa(ajustes(descida = 50).copy(ligado = 100, repouso = 15, canais = listOf(AjusteCanal(true, 16), AjusteCanal(), AjusteCanal())))
        b.sobeAte(0, 1000); b.anda(b.e.restaS * 1000 - 2_000)
        b.ate(4_000) { b.v.fase == Fase.TERMINANDO }
        assertEquals(0, b.e.restaS); assertFalse("na rampa final não sobe", b.controle.sobe(0))
        var antes = Int.MAX_VALUE
        val k = b.ate(6_000) { if (b.v.fase == Fase.TERMINANDO) { assertTrue(b.e.canais[0].agora <= antes); antes = b.e.canais[0].agora }; b.v.fase == Fase.ESPERA }
        assertTrue("$k", k in 4_500..5_500); assertEquals(Motivo.FIM_SESSAO, b.e.motivo)
    }

    @Test fun celularDormiu() {
        val b = Banco(); b.ativa(); b.sobeAte(0, 500); b.t += 8 * 3_600_000L
        b.aparelho.tique(); b.controle.tique(); b.reconecta()
        assertEquals(Motivo.SEM_COMUNICACAO, b.e.motivo); b.morto()
    }

    @Test fun chaveDeOutroAparelho() {
        val b = Banco(Chave(CHAVE.id, ByteArray(16) { 1 }))
        b.aparelho.conectou(); b.controle.conectou(); b.anda(10_000)
        assertEquals(Ligacao.ABRINDO, b.v.ligacao); assertNull(b.v.estado)
    }

    /* ---- mensagem por mensagem, sem o Controle para impedir as ordens erradas ---- */

    internal class Cru(comLeitor: Boolean = false) {
        var t = 0L
        private val celular = ByteArray(8) { 5 }; private val sorteado = ByteArray(8) { 6 }
        private var k: ByteArray? = null
        private var ultima = 0L; var leitura: Leitura? = null
        var conta = 0L; var ouvida = 0L; var recusa = 0; var resposta: Resultado? = null; var extra = 0L; var estado: Estado? = null; var vivo = true
        private val leitor: Linha.Leitor = Linha.Leitor { q ->
            when (q.tipo) {
                Tipo.RECUSA -> recusa = q.dados.u8(0)
                Tipo.DESAFIO -> { k = cmac(CHAVE.segredo, byteArrayOf('S'.code.toByte()) + celular + sorteado + q.dados.copyOfRange(8, 16)); conta = 0; ouvida = 0; ultima = 0; manda(Tipo.CONFIRMA) }
                else -> {
                    assertTrue(q.confere(k!!, SENTIDO_APARELHO)); assertTrue(q.conta > ultima); ultima = q.conta
                    if (q.tipo == Tipo.LEITURA) { leitura = Leitura.le(q.dados)!!; return@Leitor }      /* não se cita */
                    ouvida = q.conta
                    if (q.tipo == Tipo.ESTADO) estado = Estado.le(q.dados) else { resposta = Resultado.entries[q.dados.u8(1)]; extra = q.dados.u32(6) }
                }
            }
        }
        val a: AparelhoFicticio = AparelhoFicticio(CHAVE, { ByteArray(it) { 3 } }, { t }, comLeitor) { leitor.recebe(it) }
        fun quadro(tipo: Int, c: Long, d: ByteArray) = a.recebe(Linha.escreve(Quadro.monta(k, SENTIDO_APP, tipo, c, d)))
        fun manda(tipo: Int, d: ByteArray = ByteArray(0), cita: Long = ouvida) = quadro(tipo, ++conta, if (tipo == Tipo.PARAR || tipo == Tipo.CONFIRMA) d else le32(cita) + d)
        fun anda(ms: Int) = repeat(ms) { t++; if (vivo && k != null && t % 400 == 0L) manda(Tipo.VIVO); a.tique() }
        fun pede(tipo: Int, vararg d: Int): Resultado? { resposta = null; manda(tipo, ByteArray(d.size) { d[it].toByte() }); anda(3); return resposta }
        fun programa(d: ByteArray): Resultado? { resposta = null; manda(Tipo.PROGRAMA, d); anda(3); return resposta }
        fun ola() { a.recebe(Linha.escreve(Quadro.monta(CHAVE.segredo, SENTIDO_APP, Tipo.OLA, 0, celular + sorteado))); anda(5) }
        fun arma(resumo: Int) = pede(Tipo.ARMAR, resumo and 255, resumo shr 8)
        fun corrente(c: Int, v: Int) = pede(Tipo.CORRENTE, c, v and 255, v shr 8)
        fun testa() { assertEquals(Resultado.COMECOU, pede(Tipo.TESTAR, 0xA5)); anda(2000); a.botaoParada(true); anda(300); a.botaoParada(false); anda(8000); assertTrue(estado!!.testeFeito) }
        fun abre() { a.conectou(); ola(); assertEquals(Resultado.FEITO, resposta) }
        fun ativa(d: ByteArray = ajustes().bytes()) { abre(); anda(10_500); testa(); programa(d); arma(crc16(d)); anda(700); assertEquals(Resultado.FEITO, pede(Tipo.INICIAR)) }
    }

    @Test fun ordensForaDeHora() {
        val c = Cru(); c.abre(); c.anda(300); val d = ajustes().bytes()
        assertEquals(Resultado.ESPERE, c.pede(Tipo.TESTAR, 0xA5)); assertEquals(Resultado.FORMATO, c.pede(Tipo.TESTAR, 0)); assertEquals(Resultado.FALTA_TESTE, c.arma(0))
        assertEquals(Resultado.ESTADO, c.pede(Tipo.INICIAR)); assertEquals(Resultado.ESTADO, c.corrente(0, 100)); assertEquals(Resultado.ESTADO, c.pede(Tipo.RECONHECER)); assertEquals(Resultado.FORMATO, c.pede(99))
        assertEquals(Resultado.FEITO, c.pede(Tipo.CALIBRAR, -30, 255)); c.anda(300); assertEquals(-30, c.estado!!.correcaoMv); assertEquals(Resultado.FAIXA, c.pede(Tipo.CALIBRAR, 151, 0))
        c.anda(10_500); c.testa(); assertEquals(Resultado.FALTA_PROGRAMA, c.arma(0))
        assertEquals(Resultado.FEITO, c.programa(d)); assertEquals(crc16(d).toLong(), c.extra); assertEquals(Resultado.FALTA_PROGRAMA, c.arma(crc16(d) xor 1))
        c.a.botaoParada(true); assertEquals(Resultado.PARADA, c.arma(crc16(d))); assertEquals(Resultado.PARADA, c.pede(Tipo.TESTAR, 0xA5)); c.a.botaoParada(false)
        assertEquals(Resultado.COMECOU, c.arma(crc16(d))); c.anda(700); assertEquals(Resultado.ESTADO, c.programa(d)); assertEquals(Resultado.FEITO, c.pede(Tipo.INICIAR))
        assertNull("quadro longo com pulsos fica sem resposta", c.programa(d))
    }

    @Test fun programaForaDaFaixa() {
        val c = Cru(); c.abre(); c.anda(300); var bom = ajustes().bytes()
        fun ruim(campo: Int, canal: Int, vararg troca: Pair<Int, Int>) {
            val d = bom.copyOf(); for ((i, v) in troca) d[i] = v.toByte()
            assertEquals(Resultado.FAIXA, c.programa(d)); assertEquals("campo $campo", (campo or (canal shl 8)).toLong(), c.extra)
        }
        ruim(1, 255, 0 to 0); ruim(1, 255, 0 to 101); ruim(2, 255, 1 to 79); ruim(3, 255, 3 to 9, 4 to 0); ruim(4, 255, 5 to 0, 6 to 0); ruim(5, 255, 7 to 0, 17 to 0)
        ruim(6, 0, 9 to 119, 10 to 0); ruim(6, 1, 19 to 0xF5, 20 to 1); ruim(8, 0, 14 to 200); ruim(8, 1, 23 to 101); ruim(9, 1, 18 to 0)
        ruim(8, 0, 13 to 0, 14 to 0, 15 to 0, 16 to 0)
        assertEquals("modo que não existe", Resultado.FORMATO, c.programa(bom.copyOf().also { it[2] = 2 })); assertEquals("formato da versão anterior", Resultado.FORMATO, c.programa(bom.copyOf(36)))
        bom = bom.copyOf().also { it[2] = 1 }; ruim(8, 0, 13 to 0, 14 to 0, 15 to 0)          /* por toque, sem nada antes da rampa de descida */
        c.anda(300); assertFalse("programa recusado não fica", c.estado!!.programaAceito)
    }

    @Test fun correntes() {
        val c = Cru(); c.ativa()
        assertEquals(Resultado.PASSO, c.corrente(0, 201)); assertEquals(Resultado.CANAL, c.corrente(2, 100)); assertEquals(Resultado.CANAL, c.corrente(9, 100))
        for (v in 200..1600 step 200) assertEquals(Resultado.FEITO, c.corrente(0, v))
        while (c.estado!!.canais[0].agora == 0 || c.estado!!.canais[0].agora >= 1600) c.anda(1)
        assertEquals(Resultado.FEITO, c.corrente(0, 300)); c.anda(260); assertTrue("descer é na hora", c.estado!!.canais[0].agora <= 300)
        for (v in 500..4900 step 200) assertEquals(Resultado.FEITO, c.corrente(0, v))
        assertEquals(Resultado.FEITO, c.corrente(0, 5000)); assertEquals(Resultado.FAIXA, c.corrente(0, 5001)); assertEquals(Resultado.FEITO, c.corrente(0, 0))
        val largo = Cru(); largo.ativa(ajustes().copy(fase = 500, frequencia = 100).bytes())
        for (v in 200..5000 step 200) assertEquals(Resultado.FEITO, largo.corrente(0, v))
    }

    @Test fun subidaDe5MaPorSegundo() {
        val c = Cru(); c.ativa(ajustes().copy(subida = 0, descida = 0, repouso = 40).bytes())
        for (v in 200..2000 step 200) c.corrente(0, v)
        c.anda(500); val a = c.estado!!.canais[0].agora; c.anda(1000); val b = c.estado!!.canais[0].agora
        assertTrue("$a a $b", b - a in 490..510)
    }

    /** 1 s sobe, 4 s firme, 1 s desce, 4 s de descanso. Canal 1 num botão, canal 2 no outro. */
    private fun porToque() = ajustes().copy(sessao = 5, canais = listOf(AjusteCanal(true, 16), AjusteCanal(true, 16, 0, 1), AjusteCanal()), porToque = true)

    @Test fun porToqueNaDemonstracao() {
        val b = Banco(); b.ativa(porToque()); b.anda(12_000)
        assertTrue("sem toque nada acontece", b.e.porToque && b.e.canais.none { it.noTempoLigado || it.agora > 0 }); assertFalse("sem contração não sobe", b.v.podeSubir(0)); assertFalse(b.v.podeSoltar)
        assertTrue(b.controle.contrai(0)); b.ate(400) { b.e.canais[0].noTempoLigado }; assertFalse("toque duplo não vale", b.v.podeContrair(0)); assertTrue(b.v.podeSoltar)
        while (b.v.podeSubir(0) && b.v.corrente[0] < 800) { b.controle.sobe(0); b.ate(400) { b.v.livre } }
        assertEquals(800, b.v.corrente[0]); b.ate(7_000) { !b.e.canais[0].noTempoLigado }; assertTrue("${b.e.canais[0].faltaS}", b.e.canais[0].faltaS in 3..4); assertFalse(b.v.podeContrair(0)); assertTrue("o outro botão está pronto", b.v.podeContrair(1))
        b.ate(5_000) { b.v.podeContrair(0) }; b.anda(20_000); assertTrue("não repete sozinho", b.e.canais.all { it.agora == 0 })
        assertTrue(b.controle.contrai(0)); b.ate(3_000) { b.e.canais[0].agora == 800 }; assertTrue(b.controle.solta()); b.ate(1_500) { !b.e.canais[0].noTempoLigado }; assertTrue(b.e.canais[0].faltaS in 3..4)
        b.ate(5_000) { b.v.podeContrair(0) }; assertTrue(b.controle.contrai(0)); b.ate(3_000) { b.e.canais[0].agora == 800 }; assertTrue(b.controle.contrai(1)); b.ate(2_000) { !b.e.canais[0].noTempoLigado }; assertTrue("um solta, o outro começa", b.e.canais[1].noTempoLigado)
        assertEquals(listOf(3, 1, 0), b.v.contracoes); assertTrue(b.eventos.none { it is Evento.Negada || it is Evento.Contracoes }); assertTrue(b.controle.parar()); b.ate(500) { b.v.fase == Fase.ESPERA }; b.morto()
        assertEquals("uma conta por sessão", listOf(Evento.Contracoes(porToque(), listOf(3, 1, 0))), b.eventos.filterIsInstance<Evento.Contracoes>())
    }

    /** Solto no meio da subida, o canal guarda o pulso mais forte que saiu, e não o que foi pedido: com 1,5 s de uma rampa de 3 s, metade dos 7,5 mA aplicados. */
    @Test fun soltarNoMeioDaSubida() {
        val c = Cru(); c.ativa(porToque().copy(subida = 30, ligado = 80).bytes()); assertEquals(Resultado.FEITO, c.pede(Tipo.DISPARAR, 1)); for (v in 200..2000 step 200) assertEquals(Resultado.FEITO, c.corrente(0, v))
        c.anda(1470); assertEquals(Resultado.FEITO, c.pede(Tipo.DISPARAR, 0)); c.anda(1500); val e = c.estado!!.canais[0]; assertTrue("$e", !e.noTempoLigado && e.escolhida in 340..385)
        c.anda(5000); assertEquals(Resultado.FEITO, c.pede(Tipo.DISPARAR, 1)); c.anda(4000); assertEquals(e.escolhida, c.estado!!.canais[0].agora)
        /* baixar vale também para o que já foi sentido */
        assertEquals(Resultado.FEITO, c.corrente(0, 200)); assertEquals(Resultado.FEITO, c.corrente(0, 400)); assertEquals(Resultado.FEITO, c.pede(Tipo.DISPARAR, 0)); c.anda(1500); assertTrue("${c.estado!!.canais[0]}", c.estado!!.canais[0].escolhida in 200..240)
    }

    /** A demonstração e o programa real da placa recebem as mesmas ordens, nas mesmas horas. As respostas têm de ser iguais, e o que cada um conta de si, quase igual.
        Nenhuma ordem cai a menos de 8 ms de uma virada (começo, rampas, fim, descanso): ali a demora da serial, que só a placa tem, decidiria a resposta. */
    @Test fun demonstracaoIgualAPlaca() = PlacaViva().use { placa ->
        val real = CelularCru(placa); val falso = Cru(); falso.abre(); falso.anda(10_500); falso.testa(); real.testa(); val vistas = mutableSetOf<Resultado?>()
        for (semente in 1L..16L) {
            val s = java.util.Random(semente)
            val a = porToque().copy(porToque = semente % 4 != 0L, sessao = 1, subida = s.nextInt(16), descida = s.nextInt(16), ligado = 40 + s.nextInt(20), repouso = 20 + s.nextInt(30),
                canais = List(CANAIS) { AjusteCanal(it < 2 || s.nextBoolean(), 16, if (s.nextInt(3) == 0) s.nextInt(20) else 0) })
            val d = a.bytes(); val r = crc16(d); val ciclo = a.ciclo!! * 100; val sobe = a.subida!! * 100; val cai = a.descida!! * 100; val firme = a.ligado!! * 100 - sobe - cai
            var t = 0; val zero = IntArray(CANAIS)              /* hora em que o relógio de cada canal valia zero */
            fun relogio(c: Int, x: Int) = (x - zero[c]).let { if (a.porToque) it else it % ciclo }
            fun viradas(c: Int) = (a.canais[c].inicio * 100).let { i -> listOf(0, i, i + sobe, i + sobe + firme, i + sobe + firme + cai, ciclo) }
            fun perto(x: Int) = x % 400 !in 12..388 || (0 until CANAIS).any { c -> viradas(c).any { kotlin.math.abs(relogio(c, x) - it) < 8 } }
            /* cada um manda o ESTADO na sua hora: logo depois de uma virada um já conta o novo e o outro ainda não */
            fun virou(x: Int, c: Int) = viradas(c).any { relogio(c, x) - it in 0..265 }
            fun ordem(tipo: Int, dados: ByteArray): Resultado? {
                falso.resposta = null; falso.manda(tipo, dados); falso.anda(8); real.resposta = null; real.manda(tipo, dados); real.anda(8)
                assertEquals("semente $semente, $a\naos $t ms, ordem $tipo ${dados.toList()}", real.resposta, falso.resposta); t += 8
                return real.resposta.also { vistas += it }
            }
            fun espera(ate: Int) { falso.anda(ate - t); real.anda(ate - t); t = ate }
            /* os sinais de vida dos dois contam da mesma hora */
            real.alinha(); while (falso.t % 400 != 0L) falso.anda(1)
            assertEquals(Resultado.FEITO, ordem(Tipo.PROGRAMA, d)); espera(100); assertEquals(Resultado.COMECOU, ordem(Tipo.ARMAR, le16(r))); espera(900); assertEquals(Resultado.FEITO, ordem(Tipo.INICIAR, ByteArray(0)))
            for (c in 0 until CANAIS) zero[c] = 900 - if (a.porToque) ciclo else 0
            for (k in 0 until 70) {
                var x = t + 300 + s.nextInt(60); while (perto(x)) x++
                espera(x)
                val e = real.estado!!; val f = falso.estado!!
                for (c in 0 until CANAIS) if (!virou(x, c)) assertTrue("semente $semente aos $x ms, canal ${c + 1}: placa ${e.canais[c]}, demonstração ${f.canais[c]}", kotlin.math.abs(e.canais[c].escolhida - f.canais[c].escolhida) <= 130 && kotlin.math.abs(e.canais[c].faltaS - f.canais[c].faltaS) <= 1 && e.canais[c].noTempoLigado == f.canais[c].noTempoLigado && e.canais[c].puxa == f.canais[c].puxa)
                assertEquals(a.porToque, f.porToque); assertEquals(e.porToque, f.porToque)
                if (s.nextInt(3) > 0) { val v = maxOf(0, e.canais.maxOf { it.escolhida } + 50 * (s.nextInt(5) - 1)); val c = s.nextInt(CANAIS); ordem(Tipo.CORRENTE, byteArrayOf(c.toByte()) + le16(v)); continue }
                val m = s.nextInt(9)
                if (ordem(Tipo.DISPARAR, byteArrayOf(m.toByte())) == Resultado.FEITO) for (c in 0 until CANAIS) {
                    val i = a.canais[c].inicio * 100; val q = relogio(c, x); val desce = i + sobe + firme
                    val altura = if (q < i) 0 else if (q < i + sobe) (q - i) * 1000 / sobe else 1000
                    if (m shr c and 1 == 1) zero[c] = x else if (a.canais[c].ativo && q < desce) zero[c] = x - (desce + cai - cai * altura / 1000)
                }
            }
            espera(t + 300); ordem(Tipo.PARAR, ByteArray(0)); espera(t + 300); ordem(Tipo.DISPARAR, byteArrayOf(1)); espera(t + 900)
        }
        assertTrue("$vistas", vistas.containsAll(listOf(Resultado.FEITO, Resultado.DESCANSO, Resultado.SEM_CONTRACAO, Resultado.CANAL, Resultado.ESTADO, Resultado.PASSO)))
    }

    @Test fun mensagensVelhasERepetidas() {
        val c = Cru(); c.ativa(); c.corrente(0, 200); val ultima = c.conta
        c.quadro(Tipo.CORRENTE, ultima, le32(c.ouvida) + byteArrayOf(0) + le16(300)); c.anda(3)
        assertEquals(Resultado.CONTADOR, c.resposta); assertEquals(c.conta, c.extra)
        c.manda(Tipo.CORRENTE, byteArrayOf(0) + le16(300), c.ouvida + 5); c.anda(3); assertEquals("cita o futuro", Resultado.VELHA, c.resposta)
        val velha = c.ouvida; c.anda(1900); c.manda(Tipo.CORRENTE, byteArrayOf(0) + le16(300), velha); c.anda(3); assertEquals(Resultado.VELHA, c.resposta)
        c.anda(260); assertEquals(200, c.estado!!.canais[0].escolhida)
        c.ola(); assertEquals("ninguém toma a sessão", 3, c.recusa); c.anda(260); assertEquals(Fase.ATIVO, c.estado!!.fase)
        c.quadro(Tipo.PARAR, 1, ByteArray(0)); c.anda(300); assertEquals("parar vale fora de ordem", Motivo.PEDIDO_APP, c.estado!!.motivo)
    }

    @Test fun vivoGuardadoNaoSeguraASessao() {
        val c = Cru(); c.ativa(); c.anda(500); c.vivo = false; val ouvida = c.ouvida
        repeat(10) { c.manda(Tipo.VIVO, cita = ouvida); c.anda(200) }
        val parou = c.ouvida; c.anda(1000); assertEquals("sessão fechada, ninguém fala", parou, c.ouvida)
        c.vivo = true; c.ola(); c.anda(300); assertEquals(Motivo.SEM_COMUNICACAO, c.estado!!.motivo); assertEquals(Fase.ESPERA, c.estado!!.fase)
    }
}
