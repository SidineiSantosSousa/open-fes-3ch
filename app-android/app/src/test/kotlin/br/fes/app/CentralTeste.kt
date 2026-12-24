package br.fes.app

import br.fes.nucleo.AparelhoFicticio
import br.fes.nucleo.Campo
import br.fes.nucleo.Chave
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Parada
import br.fes.app.telas.EM_ZERO
import br.fes.app.telas.ESPERANDO
import br.fes.app.telas.titulo
import java.util.PriorityQueue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A central de verdade contra a caixa fictícia, com relógio de mentira. */
class CentralTeste {
    @get:Rule val pasta = TemporaryFolder()

    private class Tarefa(val quando: Long, val ordem: Int, val f: () -> Unit)
    private class SistemaDeMentira : Sistema {
        var t = 1000L; private var n = 0
        val tarefas = PriorityQueue<Tarefa>(compareBy({ it.quando }, { it.ordem }))
        var estadoRadio = Radio.PRONTO
        var achou: ((Achado) -> Unit)? = null
        val avisos = mutableListOf<Aviso>()
        var subiu = 0; var chave: Chave? = null; var caminho: Caminho? = null
        override fun agora() = t
        override fun sorteia(n: Int) = ByteArray(n) { (Math.random() * 256).toInt().toByte() }
        override fun depois(ms: Long, f: () -> Unit) { tarefas += Tarefa(t + ms, n++, f) }
        override fun noDisco(f: () -> Unit) = f()
        override fun radio() = estadoRadio
        override fun procura(achou: (Achado) -> Unit, falhou: () -> Unit) { this.achou = achou }
        override fun paraDeProcurar() { achou = null }
        override fun transporte(endereco: String, ouvinte: Ouvinte): Transporte = Caminho(this, ouvinte).also { caminho = it }
        override fun avisa(a: Aviso, real: Boolean) { avisos += a }
        override fun cala() {}
        override fun ficaLigado(): Boolean { subiu++; return true }
        fun anda(ms: Long) { val fim = t + ms; while (tarefas.isNotEmpty() && tarefas.peek()!!.quando <= fim) { val x = tarefas.poll()!!; t = x.quando; x.f() }; t = fim }
    }
    /** Rádio de mentira, que pode ser cortado sem aviso ou cair. */
    private class Caminho(private val s: SistemaDeMentira, private val o: Ouvinte) : Transporte {
        var cortado = false; var fechado = false; val linhas = mutableListOf<Boolean>()
        val caixa = AparelhoFicticio(s.chave!!, s::sorteia, s::agora) { b -> s.depois(20) { if (!fechado && !cortado) o.recebeu(b) } }
        override fun abre() = s.depois(300) { if (!fechado) { caixa.conectou(); o.abriu(); bate() } }
        override fun escreve(linha: ByteArray, urgente: Boolean) { linhas += urgente; s.depois(20) { if (!fechado && !cortado) caixa.recebe(linha) } }
        override fun fecha() { fechado = true }
        fun cai() { fechado = true; s.depois(0) { o.caiu("A ligação Bluetooth caiu.") } }
        private fun bate() { if (!fechado) { caixa.tique(); s.depois(20, ::bate) } }
    }

    private val s = SistemaDeMentira()
    private val chave = Chave(ByteArray(8) { 1 }, ByteArray(16) { 2 })
    private lateinit var c: CentralReal
    private val t get() = c.tela.value

    private fun nova() = CentralReal(s, Guarda(pasta.root, CofreDeMentira))
    @Before fun prepara() { s.chave = chave; c = nova() }

    private fun ate(nome: String, limite: Long = 60_000, f: () -> Boolean) { val fim = s.t + limite; while (!f()) { assertTrue("não chegou: $nome; ${t.vista}", s.t < fim); s.anda(50) } }
    private fun conecta() { assertTrue(c.guardaChave(chave.texto())); c.liga("AA"); ate("conectar") { t.vista.fase == Fase.ESPERA && t.vista.estado!!.esperaS == 0 } }
    private fun programa() {
        assertTrue(c.escolhe("huang")); assertTrue(c.destrava(true))
        assertTrue(c.leituraDaFase(200))
        val a = t.escolha!!.ajustes
        assertTrue(c.muda(a.com(Campo.SUBIDA, 10).com(Campo.DESCIDA, 10).comCanal(0, a.canais[0].copy(areaCm2 = 25))))
    }
    private fun testa(aperta: (Boolean) -> Unit) {
        assertTrue(c.testar()); ate("passo 4") { t.vista.estado!!.passoTeste == 4 }
        aperta(true); s.anda(500); aperta(false); ate("fim do teste") { t.vista.podeArmar }
    }
    private fun ativa() {
        conecta(); programa(); testa { s.caminho!!.caixa.botaoParada(it) }
        assertTrue(c.armar()); ate("armar") { t.vista.podeIniciar }
        assertTrue(c.iniciar()); ate("iniciar") { t.vista.podeSubir(0) }
        assertTrue(c.sobe(0)); ate("corrente") { t.vista.corrente[0] > 0 && t.vista.esperando == null }
    }

    @Test fun chaveErradaNaoTrocaNada() { assertFalse(c.guardaChave("oi")); assertNull(t.numero); assertTrue(c.guardaChave(" ${chave.texto()}\n")); assertEquals(chave.numero, t.numero); assertFalse(t.conhecido) }

    @Test fun sessaoInteiraSemAvisoEParadaConfirmada() {
        ativa()
        assertEquals("nada fora do esperado", emptyList<Aviso>(), s.avisos)
        assertTrue(t.energizada); assertTrue(t.conhecido); assertEquals(1, s.subiu)
        c.parar(); assertEquals(Parada.PEDINDO, t.vista.parada); assertTrue("urgente", s.caminho!!.linhas.last())
        ate("parar") { t.vista.parada == Parada.NENHUMA && t.vista.fase == Fase.ESPERA }
        assertEquals(emptyList<Aviso>(), s.avisos); assertNull(t.aviso)
        s.anda(5000); assertEquals("nada recomeça", Fase.ESPERA, t.vista.fase)
    }

    private val correntes get() = t.registro.map { it.texto }.filter { "corrente pedida" in it }

    @Test fun arrastarABarraSobeAosPoucosEAnotaUmaVez() {
        ativa(); assertFalse("sem pegar a barra, nada", c.leva(0, 2000)); val n = correntes.size
        assertTrue(c.pega(0)); assertTrue(c.leva(0, 900)); assertTrue(c.leva(0, 1000)); c.larga(0); assertEquals(1000, t.vista.ponto(0)); assertTrue(t.vista.corrente[0] < 200)
        var antes = t.vista.corrente[0]; val fim = s.t + 60_000
        while (t.vista.corrente[0] < 1000) { s.anda(50); val a = t.vista.corrente[0]; assertTrue("$antes, $a", a - antes in 0..100); antes = a; assertTrue(s.t < fim) }
        s.anda(300); assertNull(t.vista.destino[0]); assertEquals(listOf("Canal 1: corrente pedida 10,0 mA."), correntes.drop(n)); assertEquals(emptyList<Aviso>(), s.avisos)
        assertTrue(c.pega(0)); assertTrue(c.leva(0, 300)); c.larga(0); ate("descer", 200) { t.vista.corrente[0] == 300 }
        assertFalse(c.pega(-1)); assertFalse(c.pega(7)); assertFalse(c.leva(7, 100)); c.larga(9); c.desiste(-2)
    }

    /** Tela fora da frente, eletrodo solto, "Parar todos" e queda: a corrente não sobe mais, nem quando tudo volta. */
    @Test fun nadaSobeDepois() {
        ativa(); fun sobe() { assertTrue(c.pega(0)); assertTrue(c.leva(0, 4000)); ate("8 mA") { t.vista.corrente[0] >= 800 } }
        sobe(); c.paraDeSubir(); s.anda(200); val v = t.vista.corrente[0]; assertFalse(c.leva(0, 4000)); s.anda(30_000); assertEquals(v, t.vista.corrente[0]); assertNull(t.vista.destino[0])
        val caixa = s.caminho!!.caixa
        sobe(); caixa.eletrodoSolto(0, true); ate("soltar") { t.vista.estado!!.canais[0].solto }; assertNull(t.vista.destino[0]); caixa.eletrodoSolto(0, false); s.anda(30_000); assertEquals(0, t.vista.corrente[0]); assertTrue("o aviso continua", t.vista.estado!!.canais[0].solto)
        sobe(); c.parar(); assertFalse(c.leva(0, 4000)); ate("parar") { t.vista.parada == Parada.NENHUMA && t.vista.podeArmar }; assertFalse(c.pega(0))
        assertTrue(c.armar()); ate("armar") { t.vista.podeIniciar }; assertTrue(c.iniciar()); ate("iniciar") { t.vista.podeSubir(0) }; s.anda(30_000); assertEquals(0, t.vista.corrente[0])
        sobe(); s.caminho!!.cai(); s.anda(100); assertNull(t.vista.destino[0]); assertFalse(c.pega(0)); c.paraDeSubir()
    }

    /** O sistema tomou o toque no meio do arrasto: não é largar, e nada mais sobe. */
    @Test fun perderOToqueAcabaASubida() {
        ativa(); assertTrue(c.pega(0)); assertTrue(c.leva(0, 4000)); ate("8 mA") { t.vista.corrente[0] >= 800 }; c.desiste(0); s.anda(200)
        val v = t.vista.corrente[0]; assertNull(t.vista.destino[0]); s.anda(30_000); assertEquals(v, t.vista.corrente[0]); assertFalse(c.leva(0, 4000))
    }

    /** Por toque, o título só convida a tocar quando algum botão aceita. */
    @Test fun tituloPorToque() {
        conecta(); assertTrue(c.escolhe("cauraugh")); assertTrue(c.leituraDaFase(200)); val a = t.escolha!!.ajustes; assertTrue(c.muda(a.copy(canais = a.canais.map { if (it.ativo) it.copy(areaCm2 = 16) else it }))); assertEquals(emptyList<String>(), t.escolha!!.ajustes.problemas())
        testa { s.caminho!!.caixa.botaoParada(it) }; assertTrue(c.armar()); ate("armar") { t.vista.podeIniciar }; assertTrue(c.iniciar()); ate("iniciar") { t.vista.podeContrair(0) }
        val ditos = mutableListOf(titulo(t)); fun nota() { val x = titulo(t); if (x != ditos.last()) ditos += x; assertEquals("$ditos", x == ESPERANDO, t.vista.podeContrair(0)) }
        assertTrue(c.contrai(0)); s.anda(500); repeat(700) { s.anda(50); nota() }
        assertEquals(listOf(ESPERANDO, EM_ZERO, "Descanso", ESPERANDO), ditos)
    }

    /** Dois botões, um em descanso e o outro pronto: ainda dá para tocar. */
    @Test fun tituloComDoisBotoes() {
        conecta(); assertTrue(c.escolhe("ramirez")); assertTrue(c.destrava(true)); val a = t.escolha!!.ajustes; assertTrue(c.muda(a.copy(fase = 300, ligado = 40, repouso = 100, canais = a.canais.map { if (it.ativo) it.copy(areaCm2 = 16) else it }))); assertEquals(emptyList<String>(), t.escolha!!.ajustes.problemas())
        testa { s.caminho!!.caixa.botaoParada(it) }; assertTrue(c.armar()); ate("armar") { t.vista.podeIniciar }; assertTrue(c.iniciar()); ate("iniciar") { t.vista.podeContrair(0) && t.vista.podeContrair(1) }
        assertTrue(c.contrai(0)); s.anda(500); ate("acabar a contração", 20_000) { (0 until 3).none(t.vista::contraindo) }
        assertTrue(t.vista.faltaBotao(0) > 0); assertEquals(0, t.vista.faltaBotao(1)); assertEquals(ESPERANDO, titulo(t))
        assertTrue(c.contrai(1)); s.anda(500); assertEquals(EM_ZERO, titulo(t))
        /* o primeiro fica com 8 mA guardados e descansa: tocar no segundo, ainda em zero, não estimula ninguém */
        ate("pronto", 30_000) { t.vista.podeContrair(0) }; assertTrue(c.contrai(0)); ate("contrair") { t.vista.podeSubir(0) }; assertTrue(c.pega(0)); assertTrue(c.leva(0, 800)); c.larga(0); ate("8 mA saindo", 5_000) { t.vista.estado!!.canais[0].agora == 800 }; assertEquals("Estimulando", titulo(t))
        ate("acabar", 20_000) { (0 until 3).none(t.vista::contraindo) }; ate("pronto", 30_000) { t.vista.podeContrair(1) }; assertEquals(800, t.vista.corrente[0]); assertTrue(c.contrai(1)); s.anda(600); assertTrue(t.vista.contraindo(2)); assertFalse(t.vista.contraindo(0)); assertEquals(EM_ZERO, titulo(t))
    }

    /** Zerada, a corrente ainda leva um instante para sumir: até lá o título não diz zero. */
    @Test fun tituloAindaSaindo() {
        ativa(); assertTrue(c.pega(0)); assertTrue(c.leva(0, 500)); c.larga(0); ate("5 mA saindo", 20_000) { t.vista.estado!!.canais[0].agora == 500 }; assertTrue(c.zera(0)); var viu = false
        repeat(200) { s.anda(5); val v = t.vista; val sai = v.estado!!.canais.any { it.agora > 0 }; if (v.corrente.all { it == 0 }) { viu = viu || sai; assertEquals("saindo: $sai", if (sai) "Estimulando" else EM_ZERO, titulo(t)) } }
        assertTrue("o caso não aconteceu", viu)
    }

    @Test fun quedaEmUsoAvisaUmaVezENaoReconecta() {
        ativa(); s.caminho!!.cai(); s.anda(100)
        assertEquals(Ligacao.DESLIGADA, t.vista.ligacao); assertEquals(Modo.NENHUM, t.modo)
        assertEquals(1, s.avisos.size); assertTrue(t.aviso!!.grave); assertEquals("A conexão caiu", t.aviso!!.titulo)
        val antes = s.subiu; s.anda(60_000); assertEquals(antes, s.subiu); assertEquals(Modo.NENHUM, t.modo)
        assertFalse("sem saber do aparelho, não mexe no programa", c.escolhe("zhou"))
        c.fechaAviso(); assertNull(t.aviso)
        c.reconecta(); ate("reconectar") { t.vista.fase != null }
        s.anda(3000); assertFalse(t.vista.estado!!.fase.emSessao)
    }

    @Test fun silencioNoMeioDaParadaMandaAoBotao() {
        ativa(); s.caminho!!.cortado = true
        c.parar(); s.anda(1200); assertEquals(Parada.DEMORANDO, t.vista.parada)
        assertTrue(t.aviso!!.grave); assertTrue("botão vermelho" in t.aviso!!.texto)
        s.anda(2000); assertEquals(Parada.SEM_CONFIRMACAO, t.vista.parada); assertTrue("botão vermelho" in t.aviso!!.texto)
        assertEquals("um aviso para a demora e um para a queda", 2, s.avisos.size)
        s.caminho!!.cortado = false
        ate("voltar a conversar") { t.vista.parada == Parada.NENHUMA }
        assertFalse("o aviso grave sai quando o aparelho confirma", t.aviso?.grave == true)
    }

    @Test fun pararSemConexaoDizQueNaoChegou() { conecta(); c.desliga(); s.anda(100); c.parar(); assertEquals(Parada.NAO_CHEGOU, t.vista.parada); assertTrue(t.aviso!!.grave); c.fechaAviso(); assertEquals(Parada.NENHUMA, t.vista.parada) }

    @Test fun desligarEmUsoParaAntes() {
        ativa(); c.desliga()
        assertEquals(Modo.APARELHO, t.modo); assertTrue(t.vista.parada.pedindo)
        ate("desligar", 3000) { t.modo == Modo.NENHUM }
        assertFalse(t.vista.estado!!.fase.energizada); assertEquals(emptyList<Aviso>(), s.avisos)
    }

    @Test fun desligarSemRespostaAvisa() { ativa(); s.caminho!!.cortado = true; c.desliga(); s.anda(2000); assertEquals(Modo.NENHUM, t.modo); assertTrue(s.caminho!!.fechado); assertTrue(t.aviso!!.grave) }

    @Test fun bluetoothDesligadoFechaTudo() { ativa(); s.estadoRadio = Radio.DESLIGADO; c.confereRadio(); assertTrue(s.caminho!!.fechado); assertEquals(Modo.NENHUM, t.modo); assertTrue(t.aviso!!.grave); c.reconecta(); assertEquals(Modo.NENHUM, t.modo) }

    @Test fun emUsoNaoTrocaChaveNemPrograma() {
        ativa(); val antes = t.escolha
        assertFalse(c.guardaChave(Chave(ByteArray(8) { 9 }, ByteArray(16)).texto())); assertFalse(c.esqueceAparelho())
        assertFalse(c.escolhe("zhou")); assertFalse(c.muda(antes!!.ajustes.com(Campo.FREQUENCIA, 50))); assertFalse(c.leituraDaFase(200)); assertFalse(c.voltaAoEstudo())
        assertEquals(antes, t.escolha); assertEquals(chave.numero, t.numero)
    }

    @Test fun travaSoDeixaMudarArea() {
        assertTrue(c.escolhe("sentandreu35", 2)); assertTrue(t.travado)
        val a = t.escolha!!.ajustes
        assertFalse(c.muda(a.com(Campo.FREQUENCIA, 50)))
        assertTrue(c.muda(a.comCanal(0, a.canais[0].copy(areaCm2 = 16))))
        assertFalse("150 cabe, 100 não", c.leituraDaFase(100)); assertTrue(c.leituraDaFase(150)); assertEquals(150, t.escolha!!.faseEscolhida)
        c.destrava(true); assertTrue(c.muda(t.escolha!!.ajustes.com(Campo.FREQUENCIA, 50))); assertTrue(t.escolha!!.alterada)
        assertTrue(c.escolhe("zhou", 1)); assertTrue(t.travado); assertEquals(16, t.escolha!!.ajustes.canais[0].areaCm2)
        assertTrue(c.escolhe("sentandreu35", 2)); assertTrue(t.travado); assertEquals("o que foi digitado volta", 50, t.escolha!!.ajustes.frequencia)
        assertFalse(c.voltaAoEstudo()); c.destrava(true); assertTrue(c.voltaAoEstudo()); assertEquals(35, t.escolha!!.ajustes.frequencia); assertEquals(16, t.escolha!!.ajustes.canais[0].areaCm2); assertNull(t.escolha!!.faseEscolhida)
        assertFalse(c.escolhe("nada"))
    }

    /** Trancado, nem o modo nem o botão de um canal mudam. Destravado, a mudança fica marcada. */
    @Test fun travaTambemGuardaOModo() {
        assertTrue(c.escolhe("sentandreu35")); val a = t.escolha!!.ajustes
        assertFalse(c.muda(a.copy(porToque = true))); assertFalse(c.muda(a.comCanal(1, a.canais[1].copy(ativo = true)))); assertFalse(c.muda(a.comCanal(0, a.canais[0].copy(botao = 1, areaCm2 = 16)))); assertEquals(a, t.escolha!!.ajustes)
        c.destrava(true); assertTrue(c.muda(a.copy(porToque = true))); assertTrue(t.escolha!!.alterada); assertNotNull(t.escolha!!.mudouNoModo())
    }

    /** Por toque, com dois botões: nada sai sem toque, a corrente só sobe durante a contração, soltar vale na hora e o descanso segura o botão. */
    @Test fun porToqueContraiSoltaEDescansa() {
        conecta(); assertTrue(c.escolhe("livre")); assertTrue(c.destrava(true)); val canal = br.fes.nucleo.AjusteCanal(true, 25)
        assertTrue(c.muda(br.fes.nucleo.Ajustes(40, 200, 80, 10, 10, 60, 30, 10, listOf(canal, canal.copy(botao = 1), canal.copy(botao = 1, inicio = 5)), porToque = true)))
        assertFalse("nada para contrair", c.contrai(0) || c.solta())
        testa { s.caminho!!.caixa.botaoParada(it) }; assertTrue(c.armar()); ate("armar") { t.vista.podeIniciar }; assertFalse("armado não contrai", c.contrai(0)); assertTrue(c.iniciar()); ate("iniciar") { t.vista.fase == Fase.ATIVO && t.vista.podeContrair(0) }
        s.anda(4000); assertFalse(t.vista.contraindo(0) || t.vista.podeSubir(0)); assertFalse(c.sobe(0)); assertFalse(c.solta()); assertFalse(c.contrai(2) || c.contrai(-1))
        assertTrue(c.contrai(0)); assertFalse("um toque de cada vez", c.contrai(0)); ate("contrair", 1500) { t.vista.podeSubir(0) }
        assertTrue(c.sobe(0)); ate("subir", 1500) { t.vista.corrente[0] > 0 && t.vista.esperando == null }; assertFalse("o outro botão não contraiu", t.vista.podeSubir(1))
        assertTrue(c.solta()); ate("soltar", 2500) { !t.vista.contraindo(0) }; assertFalse("ainda no descanso", c.contrai(0)); assertTrue(t.vista.faltaBotao(0) in 1..4)
        assertTrue("o outro botão está livre", c.contrai(1)); ate("contrair o 2 e o 3", 2500) { t.vista.podeSubir(1) && t.vista.podeSubir(2) }
        c.parar(); ate("parar") { t.vista.parada == Parada.NENHUMA && t.vista.fase == Fase.ESPERA }; assertFalse(c.contrai(0) || c.solta()); assertEquals(emptyList<Aviso>(), s.avisos)
    }

    @Test fun tudoVoltaDepoisDeFechar() {
        conecta(); programa(); c.maoEsquerda(false); c.desliga(); s.anda(1000)
        val antes = t; c = nova()
        assertEquals(antes.escolha, t.escolha); assertEquals(antes.numero, t.numero); assertEquals(antes.registro, t.registro)
        assertTrue(t.conhecido); assertTrue(t.travado); assertFalse(t.esquerda); assertEquals(Modo.NENHUM, t.modo)
        assertFalse(t.registro.any { chave.texto().drop(5) in it.texto || chave.numero in it.texto })
        assertTrue(c.esqueceAparelho()); assertNull(t.numero); assertFalse(t.conhecido); c = nova(); assertNull(t.numero)
    }

    /** Depois de parar antes da resposta de Armar, os ajustes na tela são os escolhidos, não os que foram mandados. */
    @Test fun pararLogoDepoisDeArmarSoltaOsAjustes() {
        conecta(); programa(); testa { s.caminho!!.caixa.botaoParada(it) }
        assertTrue(c.armar()); c.parar(); ate("parar") { t.vista.podeProgramar && t.vista.parada == Parada.NENHUMA }
        assertNull(t.vista.emUso); s.anda(1000); assertNull(t.vista.emVigor)
        c.destrava(true); assertTrue(c.muda(t.escolha!!.ajustes.com(Campo.FREQUENCIA, 20))); assertNull(t.vista.emUso); assertEquals(20, t.escolha!!.ajustes.frequencia)
    }

    /** Ordem que pode ter ligado as ilhas e ficou sem resposta: parar continua aceso até haver notícia. */
    @Test fun testarSemRespostaDeixaPararAceso() {
        conecta(); assertTrue(c.testar()); s.caminho!!.cortado = true
        repeat(80) { s.anda(50); assertTrue("aos ${(it + 1) * 50} ms: ${t.vista}", t.vista.podeParar) }
        assertTrue(t.vista.semNoticia); assertTrue(t.aviso!!.grave); assertTrue("botão vermelho" in emPalavras(t))
        s.caminho!!.cortado = false; ate("notícia") { t.vista.fase == Fase.ESPERA }
        assertFalse(t.vista.podeParar); assertNull(t.aviso)
    }
    @Test fun quedaLogoDepoisDeTestarEhEmUso() {
        conecta(); assertTrue(c.testar()); s.anda(45); s.caminho!!.cai(); s.anda(100)
        assertEquals("A conexão caiu", t.aviso!!.titulo); assertTrue(t.vista.semNoticia); assertFalse(t.vista.podeProgramar)
    }

    /** Com dúvida sobre a caixa de verdade, nada a esconde. Só "Já apertei" ou notícia nova tira a dúvida. */
    @Test fun duvidaNaoSeEsconde() {
        ativa(); s.caminho!!.cai(); s.anda(100)
        c.demonstracao(); assertEquals(Modo.NENHUM, t.modo); assertFalse(c.esqueceAparelho())
        assertFalse(c.guardaChave(Chave(ByteArray(8) { 9 }, ByteArray(16)).texto())); assertTrue("a mesma chave pode", c.guardaChave(chave.texto()))
        c.fechaAviso(); assertTrue("ler o aviso não é certeza", t.vista.podeParar); assertTrue(t.vista.semNoticia)
        c.jaApertei(); assertFalse(t.vista.podeParar); assertTrue(t.vista.podeProgramar)
        c.demonstracao(); assertEquals(Modo.DEMONSTRACAO, t.modo); c.desliga(); ate("sair") { t.modo == Modo.NENHUM }
        assertTrue(c.esqueceAparelho())
    }

    /** Um aviso grave resolvido sai sozinho e não cala os seguintes. */
    @Test fun falhaResolvidaNaoCalaOsAvisos() {
        ativa(); ate("corrente saindo", 15_000) { t.vista.estado!!.canais[0].agora > 0 }; s.caminho!!.caixa.travaCanal(0)
        ate("falha") { t.aviso?.grave == true }; assertEquals("O aparelho parou por falha", t.aviso!!.titulo)
        ate("reconhecer") { t.vista.podeReconhecer }; assertTrue(c.reconhecer()); ate("espera") { t.vista.fase == Fase.ESPERA }
        assertNull(t.aviso)
    }
    @Test fun comumEsperaOGraveFechar() {
        ativa(); ate("9 mA", 20_000) { c.sobe(0); t.vista.corrente[0] >= 900 }; s.anda(1000)
        s.caminho!!.cortado = true; s.anda(700); c.parar(); s.anda(1100); assertTrue(t.aviso!!.grave); val sons = s.avisos.size
        s.caminho!!.cortado = false; ate("parar") { t.vista.parada == Parada.NENHUMA && t.vista.fase == Fase.ESPERA }
        assertFalse("confirmada, sai", t.aviso?.grave == true); assertTrue(s.avisos.size >= sons)
    }
    @Test fun reconectarTiraOAvisoDeSemConexao() {
        conecta(); s.caminho!!.cai(); s.anda(100); assertEquals("Sem conexão com o aparelho", t.aviso!!.titulo)
        c.reconecta(); ate("reconectar") { t.vista.fase != null }; assertNull(t.aviso)
    }

    @Test fun demonstracaoNaoDeixaNada() {
        assertTrue(c.escolhe("zhou")); val antes = t.escolha
        c.demonstracao(); ate("conectar") { t.vista.fase == Fase.ESPERA && t.vista.estado!!.esperaS == 0 }
        assertEquals(Modo.DEMONSTRACAO, t.modo); assertEquals(0, s.subiu)
        programa(); testa(c::botaoParada)
        c.armar(); ate("armar") { t.vista.podeIniciar }; c.iniciar(); ate("iniciar") { t.vista.podeSubir(0) }; 
        ate("subir a 8 mA", 20_000) { c.sobe(0); t.vista.corrente[0] >= 800 }; s.anda(1000)      /* a placa só percebe eletrodo solto a partir de 7 mA */
        c.eletrodoSolto(0, true); ate("soltar") { t.aviso != null }; assertTrue(t.aviso!!.titulo.startsWith("Demonstração. Canal 1"))
        c.desliga(); ate("sair", 3000) { t.modo == Modo.NENHUM }
        assertEquals(antes, t.escolha); assertNull(t.aviso); assertFalse(t.conhecido); assertNull(t.vista.estado)
        assertTrue(t.registro.all { it.texto.startsWith("Demonstração. ") })
    }

    @Test fun buscaJuntaOrdenaETermina() {
        c.procura(); assertTrue(t.procurando); val f = s.achou!!
        f(Achado("1", "tv", -40, false)); f(Achado("2", null, -80, true)); f(Achado("3", null, -60, false)); f(Achado("3", "fone", -70, false)); s.anda(600)
        assertEquals(listOf("2", "1", "3"), t.achados.map { it.endereco }); assertEquals(Achado("3", "fone", -60, false), t.achados[2])
        s.anda(20_000); assertFalse(t.procurando); assertNull(s.achou); assertEquals(3, t.achados.size); assertTrue(t.procurou)
        c.procura(); assertFalse(t.procurou); c.paraDeProcurar(); s.anda(25_000); assertFalse("parada no meio não é não achou", t.procurou)
    }

    @Test fun caixaMudaGeraAviso() { s.chave = Chave(ByteArray(8) { 1 }, ByteArray(16) { 3 }); assertTrue(c.guardaChave(chave.texto())); c.liga("AA"); s.anda(12_000); assertEquals(Ligacao.ABRINDO, t.vista.ligacao); assertNotNull(t.aviso); c.fechaAviso(); s.anda(20_000); assertNull("uma vez só", t.aviso) }

    @Test fun avisosDizemOQueFazer() {
        ativa(); val e = t.vista.estado!!
        val a = avisoDe(br.fes.nucleo.Evento.Mudou(Fase.ATIVO, e.copy(fase = Fase.FALHA, motivo = 43)))!!
        assertTrue(a.grave); assertTrue("tire os 12 V" in a.texto)
        val b = avisoDe(br.fes.nucleo.Evento.Parou(e.copy(fase = Fase.ESPERA, motivo = 7)))!!
        assertTrue(b.grave); assertEquals("O teste não passou", b.titulo); assertTrue("tire os 12 V e não use o aparelho" in b.texto)
        for (m in listOf(1, 2, 6)) assertNull(avisoDe(br.fes.nucleo.Evento.Parou(e.copy(fase = Fase.ESPERA, motivo = m))))
        assertFalse(t.registro.any { "medida" in it.texto }); assertTrue(t.registro.any { "corrente pedida" in it.texto })
    }
}
