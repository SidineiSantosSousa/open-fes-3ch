package br.fes.app

import br.fes.nucleo.AjusteCanal
import br.fes.nucleo.Ajustes
import br.fes.nucleo.AparelhoFicticio
import br.fes.nucleo.Campo
import br.fes.nucleo.Chave
import br.fes.nucleo.Evento
import br.fes.nucleo.Fase
import br.fes.nucleo.FaseLeitura
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Ordem
import br.fes.nucleo.Parada
import br.fes.nucleo.Ponto
import br.fes.nucleo.Resultado
import br.fes.app.telas.EM_ZERO
import br.fes.app.telas.ESPERANDO
import br.fes.app.telas.LivreDesde
import br.fes.app.telas.Papel
import br.fes.app.telas.papel
import br.fes.app.telas.titulo
import br.fes.app.telas.tocaNoMovimento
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
        var subiu = 0; var chave: Chave? = null; var caminho: Caminho? = null; var comLeitor = false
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
        var cortado = false; /** Só não chega nada ao celular. */ var surdo = false; var fechado = false; val linhas = mutableListOf<Boolean>()
        val caixa = AparelhoFicticio(s.chave!!, s::sorteia, s::agora, s.comLeitor) { b -> s.depois(20) { if (!fechado && !cortado && !surdo) o.recebeu(b) } }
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
        ate("subir a 8 mA", 20_000) { c.sobe(0); t.vista.corrente[0] >= 800 }; s.anda(1000)      /* com 7 mA ou mais a placa percebe o eletrodo solto */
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

    /* ---- com a placa que lê o músculo ---- */

    /** Dois movimentos: o do canal 1 e o dos canais 2 e 3. */
    private val doisMovimentos = AjusteCanal(true, 25).let { Ajustes(40, 200, 80, 10, 10, 60, 30, 10, listOf(it, it.copy(botao = 1), it.copy(botao = 1, inicio = 5)), porToque = true) }
    private val caixa get() = s.caminho!!.caixa
    private fun armado(pessoa: String? = "Pessoa A") {
        s.comLeitor = true; conecta(); assertTrue(c.escolhe("livre")); assertTrue(c.destrava(true)); assertTrue(c.muda(doisMovimentos))
        if (pessoa != null) assertTrue(c.novaPessoa(pessoa))
        testa(caixa::botaoParada); arma()
    }
    private fun arma() { ate("poder armar") { t.vista.podeArmar }; assertTrue(c.armar()); ate("armar") { t.vista.podeIniciar } }
    private fun inicia() { assertTrue(c.iniciar()); ate("iniciar") { t.vista.podeContrair(0) } }
    private fun aprende(b: Int) { assertTrue(c.ensina(b)); assertNull(t.recado); ate("acabar de aprender") { t.leitorLivre } }
    /** Aprende o primeiro movimento, inicia e escolhe o esforço. */
    private fun porEsforco() { armado(); aprende(0); inicia(); assertFalse("a sessão começa por toque", t.vista.porEsforco); assertTrue(c.porEsforco(true)) }
    private fun escutando(b: Int = 0) { assertTrue(c.escuta(b)); ate("a vez da pessoa") { t.vista.leitura?.fase == FaseLeitura.ESCUTA } }
    private fun nadaNoRegistro() { val l = guarda().registro().map { it.texto } + t.registro.map { it.texto }; assertFalse("$l", l.any { x -> listOf("Pessoa", "µV", "ponto", "prendi", "sforço").any { it in x } }) }
    private fun guarda() = Guarda(pasta.root, CofreDeMentira)

    @Test fun aprenderGuardaOPonto() {
        armado(); assertTrue(t.vista.temLeitor); assertFalse("nada aprendido ainda", t.temEsforco)
        aprende(0); val um = t.ponto(0)!!; assertEquals(0, um.canal); assertTrue("$um", um.vale && um.vezes > 3); assertTrue(t.recado, t.recado!!.startsWith("Aprendi. O esforço deu ")); assertNull(t.ponto(1))
        caixa.sinal(2, 30, 400); aprende(1); assertEquals("entre os dois canais, o de sinal melhor", 2, t.ponto(1)!!.canal); assertEquals(setOf("livre/1", "livre/2+3"), t.quem!!.pontos.keys); assertEquals(um, t.ponto(0))
        assertTrue(t.recado, t.recado!!.endsWith("Canal lido: 3.")); assertEquals(Fase.ARMADO, t.vista.fase); assertEquals(emptyList<Aviso>(), s.avisos)
        assertEquals("já está no disco", t.pessoas, guarda().preferencias().pessoas); assertEquals("Pessoa A", guarda().preferencias().pessoa); nadaNoRegistro()
        inicia(); assertTrue(t.temEsforco); assertNull("outra fase, outro assunto", t.recado)
        /* fechar e abrir o app não perde nada */
        val antes = t.quem; c.parar(); c.desliga(); ate("desligar") { t.modo == Modo.NENHUM }; c = nova(); assertEquals(antes, t.quem)
    }

    /** O sinal que não serve não apaga o que já estava aprendido, e a tela diz o que houve com cada canal. */
    @Test fun naoAprenderDeixaOPontoAntigo() {
        armado(); aprende(1); val antes = t.quem
        for ((estraga, conserta, diz) in listOf<Triple<() -> Unit, () -> Unit, String>>(
            Triple({ for (k in 1..2) caixa.sinal(k, 30, 20) }, { for (k in 1..2) caixa.sinal(k, 30, 200) }, "Canais 2 e 3: o esforço foi fraco ou curto demais."),
            Triple({ for (k in 1..2) caixa.eletrodoSolto(k, true) }, { for (k in 1..2) caixa.eletrodoSolto(k, false) }, "Canais 2 e 3: interferência demais, ou eletrodo solto."),
            Triple({ caixa.leitorMudo(1, true); caixa.eletrodoSolto(2, true) }, { caixa.leitorMudo(1, false); caixa.eletrodoSolto(2, false) }, "Canal 2: o leitor não respondeu. Canal 3: interferência demais, ou eletrodo solto."),
        )) { estraga(); aprende(1); assertTrue(t.recado, t.recado!!.startsWith("Não aprendi. ") && diz in t.recado!!); assertEquals(antes, t.quem); conserta() }
        nadaNoRegistro()
    }

    /** O novo toma o lugar do antigo, mesmo bem diferente, e a tela avisa. */
    @Test fun bemDiferenteDaUltimaVez() {
        armado(); aprende(0); assertFalse(Ponto.BEM_DIFERENTE in t.recado!!); aprende(0); assertFalse("parecido: ${t.recado}", Ponto.BEM_DIFERENTE in t.recado!!)
        caixa.sinal(0, 30, 900); aprende(0); assertTrue(t.recado, t.recado!!.endsWith(" " + Ponto.BEM_DIFERENTE)); assertTrue(t.ponto(0)!!.esforco > 600)
    }

    @Test fun experimentarNaoContraiNada() {
        armado(); assertFalse("sem ponto não há o que experimentar", c.experimenta(0)); aprende(0)
        assertTrue(c.experimenta(0)); assertNull(t.recado); assertFalse("um pedido de cada vez", c.experimenta(0) || c.ensina(0) || c.iniciar()); ate("a vez da pessoa") { t.vista.leitura?.fase == FaseLeitura.ESCUTA }
        caixa.fazForca(0, true); ate("passar do ponto", 3000) { t.recado != null }; assertEquals("Passou do ponto. Com a sessão ligada, isso começaria a contração.", t.recado)
        assertEquals(Fase.ARMADO, t.vista.fase); s.anda(3000); assertEquals(0, t.vista.contracoes.sum()); assertTrue(t.leitorLivre)
        /* de novo, ainda com força: o músculo tem de relaxar antes */
        assertTrue(c.experimenta(0)); ate("não relaxar", 12_000) { t.recado != null }; assertTrue(t.recado, t.recado!!.startsWith("O músculo não relaxou a tempo."))
    }

    /** Um toque, um esforço, uma contração. Com o músculo ainda tenso, nada mais acontece. */
    @Test fun esforcoSoltaUmaContracaoESoUma() {
        porEsforco(); s.anda(3000); assertTrue("sem toque nada escuta", t.leitorLivre)
        escutando(); assertEquals(0, t.vista.contracoes.sum()); assertFalse((0..2).any(t.vista::contraindo)); assertFalse("os outros esperam", c.escuta(1) || c.contrai(1))
        caixa.fazForca(0, true); ate("contrair", 3000) { t.vista.contraindo(0) }; assertEquals("Esforço percebido. Pode soltar a força.", t.recado); assertEquals(listOf(1, 0, 0), t.vista.contracoes); assertFalse(t.vista.contraindo(1))
        ate("acabar", 20_000) { !t.vista.contraindo(0) }; repeat(400) { s.anda(50); assertTrue("nada abre outra janela sozinho", t.leitorLivre && !t.vista.contraindo(0)) }
        assertEquals(listOf(1, 0, 0), t.vista.contracoes); assertTrue("o modo continua", t.vista.porEsforco)
        /* sem ponto, contrai por toque; e o toque continua valendo para todos */
        assertFalse(c.escuta(1)); assertTrue(c.contrai(1)); ate("contrair o segundo", 3000) { t.vista.contraindo(1) }; ate("acabar", 20_000) { !t.vista.contraindo(1) }
        assertTrue(c.porEsforco(false)); ate("pronto", 20_000) { t.vista.podeContrair(0) }; assertFalse(c.escuta(0)); assertTrue(c.contrai(0)); ate("contrair por toque", 3000) { t.vista.contraindo(0) }
        assertEquals(emptyList<Aviso>(), s.avisos); nadaNoRegistro()
    }

    @Test fun semEsforcoOTempoAcaba() {
        porEsforco(); assertTrue(c.mudaJanela(3))
        for (n in 1..3) { escutando(); assertFalse("com a janela aberta nada muda", c.mudaJanela(10) || c.maisFacil(0) || c.maisDificil(0)); ate("acabar o tempo", 5000) { t.recado != null }; assertTrue(t.recado, t.recado!!.startsWith("O tempo acabou. O sinal chegou a ")); assertEquals("na terceira vez, o conselho", n == 3, "Mais fácil" in t.recado!!) }
        assertEquals(0, t.vista.contracoes.sum()); s.anda(20_000); assertTrue(t.leitorLivre); assertTrue(t.recado != null)
        assertTrue(c.contrai(0)); assertNull("outro pedido, outro assunto", t.recado)
    }

    @Test fun cancelarEmCadaFase() {
        armado(); aprende(0); val ponto = t.quem
        fun fases(abre: () -> Boolean, quais: List<FaseLeitura>) { for (f in quais) {
            assertTrue("$f", abre()); ate("$f") { t.vista.leitura?.fase == f }; assertTrue(c.cancela()); assertFalse("uma vez só", c.cancela()); ate("fechar", 2000) { t.leitorLivre }
            assertNull("foi a pessoa que quis", t.recado); assertEquals(ponto, t.quem); s.anda(4000); assertTrue(t.leitorLivre)
        } }
        fases({ c.ensina(0) }, listOf(FaseLeitura.PREPARA, FaseLeitura.DESCANSO, FaseLeitura.ESFORCO)); fases({ c.experimenta(0) }, listOf(FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA))
        inicia(); assertTrue(c.porEsforco(true)); fases({ c.escuta(0) }, listOf(FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA)); assertEquals(0, t.vista.contracoes.sum()); assertTrue(t.vista.porEsforco)
        escutando(); assertTrue("voltar ao toque também fecha", c.porEsforco(false)); ate("fechar", 2000) { t.leitorLivre }; assertEquals(emptyList<Aviso>(), s.avisos)
    }

    /** Parar vale em qualquer fase. Depois, tudo volta a "por toque" e nada recomeça. */
    @Test fun pararEmCadaFase() {
        armado(); aprende(0); val ponto = t.quem
        fun para() { c.parar(); assertTrue(t.leitorLivre); ate("parar") { t.vista.parada == Parada.NENHUMA && t.vista.fase == Fase.ESPERA }; assertFalse(t.vista.porEsforco); assertNull(t.recado); assertEquals(ponto, t.quem); s.anda(5000); assertTrue(t.leitorLivre); assertEquals(Fase.ESPERA, t.vista.fase) }
        for (f in listOf(FaseLeitura.PREPARA, FaseLeitura.DESCANSO, FaseLeitura.ESFORCO)) { assertTrue(c.ensina(0)); ate("$f") { t.vista.leitura?.fase == f }; para(); arma() }
        for (f in listOf(FaseLeitura.PREPARA, FaseLeitura.RELAXA, FaseLeitura.ESCUTA)) { inicia(); assertFalse(t.vista.porEsforco); assertTrue(c.porEsforco(true)); assertTrue(c.escuta(0)); ate("$f") { t.vista.leitura?.fase == f }; caixa.fazForca(0, true); para(); caixa.fazForca(0, false); arma() }
        assertEquals(emptyList<Aviso>(), s.avisos)
    }

    /** A conexão cai com a janela aberta: o app diz que não sabe, e ao voltar é por toque. O ponto continua guardado. */
    @Test fun quedaComAJanelaAberta() {
        porEsforco(); val ponto = t.quem; escutando(); s.caminho!!.cai(); s.anda(100)
        assertTrue(t.leitorLivre); assertFalse(t.vista.porEsforco); assertNull(t.recado); assertEquals("A conexão caiu", t.aviso!!.titulo); assertEquals(ponto, t.quem)
        c.reconecta(); ate("reconectar") { t.vista.fase == Fase.ESPERA }; s.anda(5000); assertTrue(t.leitorLivre); assertFalse(t.vista.porEsforco)
        /* no aprendizado, o mesmo */
        ate("poder testar") { t.vista.podeTestar }; testa(caixa::botaoParada); arma(); assertTrue(c.ensina(0)); ate("esforço") { t.vista.leitura?.fase == FaseLeitura.ESFORCO }; s.caminho!!.cai(); s.anda(100); assertTrue(t.leitorLivre); assertEquals(ponto, t.quem)
    }

    /** Sair da tela fecha a janela que soltaria uma contração. O aprendizado, que não contrai nada, segue. */
    @Test fun sairDaTelaFechaAJanela() {
        armado(); assertTrue(c.ensina(0)); ate("esforço") { t.vista.leitura?.fase == FaseLeitura.ESFORCO }; c.paraDeSubir(); s.anda(500); assertFalse(t.leitorLivre); ate("aprender") { t.ponto(0) != null }
        inicia(); assertTrue(c.porEsforco(true)); escutando(); c.paraDeSubir(); caixa.fazForca(0, true); ate("fechar", 2000) { t.leitorLivre }; s.anda(3000); assertEquals(0, t.vista.contracoes.sum())
    }

    /** Com a T2, os pontos guardados não aparecem nem valem. */
    @Test fun semLeitorNadaMuda() {
        armado(); aprende(0); c.parar(); c.desliga(); ate("desligar") { t.modo == Modo.NENHUM }
        s.comLeitor = false; c.reconecta(); ate("conectar") { t.vista.podeTestar }; assertFalse(t.vista.temLeitor); assertNotNull("continua guardado", t.ponto(0)); assertFalse(t.temEsforco)
        testa(caixa::botaoParada); arma(); assertFalse(c.ensina(0) || c.experimenta(0)); inicia(); assertFalse(c.porEsforco(true) || c.escuta(0) || c.cancela()); assertTrue(c.contrai(0)); assertEquals(emptyList<Aviso>(), s.avisos)
    }

    /** Sem pessoa não há onde guardar. */
    @Test fun semPessoaNaoAprende() { armado(pessoa = null); assertFalse(c.ensina(0)); assertTrue(c.novaPessoa("Pessoa A")); assertTrue("armado ainda dá para escolher", c.ensina(0)) }

    @Test fun ajusteAndaDentroDosLimites() {
        armado(); assertFalse(c.maisFacil(0) || c.maisDificil(0)); aprende(0); val p = t.ponto(0)!!; val recado = t.recado
        assertTrue(c.maisFacil(0)); assertEquals((p.gatilho * 7 + 4) / 8, t.ponto(0)!!.gatilho); assertEquals("só o ponto muda", p, t.ponto(0)!!.copy(gatilho = p.gatilho)); assertEquals(recado, t.recado)
        var n = 0; while (c.maisFacil(0)) assertTrue(++n < 40); assertEquals(p.minimo, t.ponto(0)!!.gatilho); n = 0; while (c.maisDificil(0)) assertTrue(++n < 40); assertEquals(p.maximo, t.ponto(0)!!.gatilho)
        assertEquals(t.pessoas, guarda().preferencias().pessoas); assertFalse(c.maisFacil(7) || c.maisDificil(-1))
        /* em sessão o ajuste continua valendo, e não mexe na corrente nem no modo */
        inicia(); assertTrue(c.maisFacil(0)); assertTrue(c.mudaJanela(20)); assertFalse(c.mudaJanela(4)); assertEquals(20, t.quem!!.janela); assertEquals(listOf(0, 0, 0), t.vista.corrente); assertFalse(t.vista.porEsforco)
    }

    @Test fun pessoasTrocamForaDaSessao() {
        armado(); aprende(0); assertTrue(c.novaPessoa("  Pessoa   B ")); assertEquals("Pessoa B", t.pessoa); assertNull("o recado era da outra", t.recado); assertNull("cada uma com os seus", t.ponto(0))
        assertFalse(c.novaPessoa("pessoa a") || c.novaPessoa(" ") || c.novaPessoa("x".repeat(25)) || c.escolhePessoa("Pessoa C") || c.apagaPessoa("Pessoa C")); assertTrue(c.escolhePessoa("Pessoa A")); assertNotNull(t.ponto(0))
        assertTrue(c.ensina(0)); assertFalse("no meio da leitura não", c.escolhePessoa("Pessoa B") || c.novaPessoa("Pessoa C") || c.apagaPessoa("Pessoa A")); assertTrue(c.cancela()); ate("fechar") { t.leitorLivre }
        inicia(); fun nega(q: String) { assertFalse(q, t.podeTrocar || c.escolhePessoa("Pessoa B") || c.novaPessoa("Pessoa C") || c.apagaPessoa("Pessoa A")) }; nega("em sessão")
        s.caminho!!.cortado = true; ate("ficar sem notícia", 2000) { !t.vista.atual }; assertEquals(Ligacao.CONECTADA, t.vista.ligacao); nega("em sessão, sem notícia"); s.caminho!!.cortado = false
        c.parar(); ate("parar") { t.vista.fase == Fase.ESPERA }; assertTrue(c.apagaPessoa("Pessoa A")); assertNull(t.pessoa); assertEquals(listOf("Pessoa B"), t.pessoas.map { it.nome }); assertFalse(t.temEsforco)
        for (n in 2..8) assertTrue("$n", c.novaPessoa("Pessoa $n")); assertFalse("a nona não", c.novaPessoa("Pessoa 9")); assertEquals(t.pessoas, guarda().preferencias().pessoas); assertEquals("Pessoa 8", guarda().preferencias().pessoa); nadaNoRegistro()
    }

    /** Na demonstração com leitor dá para fazer o caminho inteiro. As pessoas de lá não se misturam com as de verdade. */
    @Test fun demonstracaoComLeitor() {
        assertTrue(c.novaPessoa("Pessoa A")); val antes = guarda().preferencias()
        c.demonstracao(comLeitor = true); assertEquals(emptyList<Pessoa>(), t.pessoas); assertNull(t.quem); ate("conectar") { t.vista.podeTestar }; assertTrue(t.vista.temLeitor)
        assertTrue(c.escolhe("livre")); assertTrue(c.destrava(true)); assertTrue(c.muda(doisMovimentos)); assertTrue(c.novaPessoa("Pessoa B")); testa(c::botaoParada); arma(); aprende(0); inicia(); assertTrue(c.porEsforco(true)); escutando()
        c.fazForca(0, true); assertEquals(setOf(0), t.forca); ate("contrair", 3000) { t.vista.contraindo(0) }; c.fazForca(0, false); assertEquals(emptySet<Int>(), t.forca); c.fazForca(9, true); c.fazForca(2, true); assertEquals(setOf(2), t.forca)
        c.desliga(); ate("sair", 3000) { t.modo == Modo.NENHUM }; assertEquals(listOf("Pessoa A"), t.pessoas.map { it.nome }); assertEquals("Pessoa A", t.pessoa); assertEquals(emptySet<Int>(), t.forca); assertEquals(antes, guarda().preferencias())
        c.fazForca(0, true); assertEquals(emptySet<Int>(), t.forca)
        c.demonstracao(); ate("conectar") { t.vista.podeTestar }; assertFalse("a outra continua sem leitor", t.vista.temLeitor)
    }

    /** Quem ia tocar em "Cancelar" bem na hora em que o esforço bastou acha ali "Soltar". Nenhum toque começou essa contração: ela acaba na hora. */
    @Test fun cancelarLogoDepoisDoEsforcoSolta() {
        porEsforco(); var n = 0
        /* nulo: a tela ainda não se refez, e o botão ainda dizia "Cancelar" */
        for (ms in listOf(0L, 50, 100, 200, 300, 450, 600, 650, null)) {
            ate("pronto", 30_000) { t.vista.podeEscutar(0) }; escutando(); assertEquals(Papel.CANCELA, papel(t, 0)); caixa.fazForca(0, true); ate("o esforço bastar", 3000) { papel(t, 0) != Papel.CANCELA }; val mudou = s.t; caixa.fazForca(0, false)
            s.anda(ms ?: 0); if (ms == null) c.tocaNoMovimento(0, Papel.CANCELA, 5000) else c.tocaNoMovimento(0, papel(t, 0), s.t - mudou)
            s.anda(2500); assertFalse("$ms ms depois ela continuou", t.vista.contraindo(0)); assertEquals(++n, t.vista.contracoes[0])
        }
        assertEquals(emptyList<Aviso>(), s.avisos)
    }

    /** O segundo de dois toques seguidos continua sem desfazer o que o primeiro começou. */
    @Test fun segundoToqueNaoDesfazOPrimeiro() {
        armado(); aprende(0); inicia(); c.tocaNoMovimento(0, papel(t, 0), 5000); ate("contrair", 1500) { papel(t, 0) == Papel.SOLTA }; val mudou = s.t
        for (ms in listOf(0, 350, 699)) { s.anda(mudou + ms - s.t); c.tocaNoMovimento(0, papel(t, 0), s.t - mudou) }; s.anda(2500); assertTrue(t.vista.contraindo(0)); c.tocaNoMovimento(0, papel(t, 0), s.t - mudou); s.anda(2500); assertFalse(t.vista.contraindo(0))
        assertTrue(c.porEsforco(true)); ate("pronto", 20_000) { t.vista.podeEscutar(0) }; c.tocaNoMovimento(0, papel(t, 0), 5000); val abriu = s.t; assertEquals(Papel.CANCELA, papel(t, 0))
        s.anda(400); c.tocaNoMovimento(0, papel(t, 0), s.t - abriu); assertFalse(t.vista.janela!!.fechando); s.anda(400); c.tocaNoMovimento(0, papel(t, 0), s.t - abriu); assertTrue(t.vista.janela!!.fechando); ate("fechar", 2000) { t.leitorLivre }; assertEquals(listOf(1, 0, 0), t.vista.contracoes)
    }

    /** Um pedido que se perde no rádio não deixa recado, mas acende os mesmos botões que o que acaba. A guarda conta de quando o leitor ficou livre. */
    @Test fun pedidoPerdidoTambemSeguraOToque() {
        armado(); val livre = LivreDesde(); assertEquals(0L, livre.olha(t.leitorLivre, s.t)); s.caminho!!.cortado = true; assertTrue(c.ensina(0)); s.anda(100); s.caminho!!.cortado = false; assertFalse(t.leitorLivre); livre.olha(t.leitorLivre, s.t)
        ate("dar por perdido", 4000) { t.leitorLivre }; assertNull("não há resultado nenhum", t.vista.desfecho); assertNull(t.recado); assertTrue(t.vista.podeIniciar); assertEquals(s.t, livre.olha(t.leitorLivre, s.t))
    }

    /** O esforço não muda a corrente: a subida que ficou pela metade acaba no toque que abre a espera. O registro diz isso uma vez. */
    @Test fun subidaPelaMetadeAcabaNoToqueDoEsforco() {
        fun linhas() = t.registro.count { it.texto == "A corrente parou de subir: o esforço não muda a corrente. Para subir, use a barra ou \"+\" durante a contração." }
        armado(); aprende(0); inicia(); assertTrue(c.contrai(0)); ate("contrair", 1500) { t.vista.podeSubir(0) }; assertTrue(c.pega(0)); assertTrue(c.leva(0, 300)); c.larga(0); ate("3 mA", 5000) { t.vista.corrente[0] == 300 && !t.vista.subindo(0) }; ate("descansar", 20_000) { t.vista.podeContrair(0) }
        assertTrue(c.porEsforco(true)); escutando(); assertEquals("nada subia", 0, linhas()); assertTrue(c.cancela()); ate("fechar", 2000) { t.leitorLivre }
        assertTrue(c.pega(0)); assertTrue(c.leva(0, 2000)); c.larga(0); assertTrue(t.vista.subindo(0)); escutando(); assertFalse(t.vista.subindo(0)); assertEquals(1, linhas())
        caixa.fazForca(0, true); ate("contrair", 3000) { t.vista.contraindo(0) }; caixa.fazForca(0, false); ate("acabar", 20_000) { !t.vista.contraindo(0) }; assertEquals(300, t.vista.corrente[0]); assertEquals(1, linhas()); assertEquals(emptyList<Aviso>(), s.avisos)
    }

    /** Três vezes seguidas sem chegar lá: a conta é de uma pessoa e de um ponto só. */
    @Test fun aContaDasVezesNaoPassaDeUmaPessoaParaOutra() {
        armado(); aprende(0); assertTrue(c.mudaJanela(3)); assertTrue(c.novaPessoa("Pessoa B")); aprende(0); assertTrue(c.mudaJanela(3))
        fun aconselha(): Boolean { assertTrue(c.experimenta(0)); ate("acabar o tempo", 12_000) { t.recado != null }; assertTrue(t.recado, t.recado!!.startsWith("O tempo acabou. O sinal chegou a ")); return "aprenda de novo" in t.recado!! }
        assertEquals(listOf(false, false), List(2) { aconselha() }); assertTrue(c.escolhePessoa("Pessoa A")); assertEquals("as vezes da outra não contam", listOf(false, false, true), List(3) { aconselha() })
        assertTrue(c.maisFacil(0)); assertEquals("nem as do ponto antigo", listOf(false, false, true), List(3) { aconselha() })
    }

    /** Sem notícia por mais de 1 s o app fecha a espera, e diz isso: antes ela sumia calada. */
    @Test fun aEsperaQueFechaSozinhaDizPorQue() {
        porEsforco(); escutando(); s.caminho!!.surdo = true; ate("ficar sem notícia", 1500) { !t.vista.atual }; s.caminho!!.surdo = false; ate("fechar", 2000) { t.leitorLivre && t.vista.atual }
        assertEquals("A notícia da placa atrasou e a espera fechou. Toque para tentar de novo.", t.recado); assertTrue("a sessão continua, por esforço", t.vista.porEsforco); assertEquals(0, t.vista.contracoes.sum()); escutando(); assertNull(t.recado)
    }

    /** A recusa por descanso só é notícia para quem pediu uma janela. Para os outros toques, a tela já mostra. */
    @Test fun recusaPorDescanso() {
        val diz = "Um canal ainda contrai, descansa ou vai começar. Espere e toque de novo."
        for (o in Ordem.entries) { val e = Evento.Negada(o, Resultado.DESCANSO, 0, null); assertEquals("$o", if (o.abre) diz else null, avisoDe(e)?.texto); assertEquals("$o", o.abre, fraseDe(e, null)?.texto?.endsWith(diz) == true) }
        assertEquals("O aparelho não aceitou escutar o esforço", avisoDe(Evento.Negada(Ordem.ESCUTAR, Resultado.DESCANSO, 0, null))!!.titulo)
    }
}
