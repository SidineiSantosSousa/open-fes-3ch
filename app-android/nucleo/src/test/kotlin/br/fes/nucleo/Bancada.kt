package br.fes.nucleo

import java.util.Random

/** Um aplicativo, uma placa e o rádio entre os dois, em tempo simulado. A pessoa é quem chama as funções. Com [t3], a placa é a que lê o músculo.
    Em todo passo confere as regras que valem sempre, qualquer que seja o teste: ver [confere]. */
class Bancada(semente: Long = 1, var ida: Int = 15, var volta: Int = 15, private val t3: Boolean = false) : AutoCloseable {
    val placa = PlacaViva(t3)
    val sorte = Random(semente)
    var t = 0L; private set
    val eventos = mutableListOf<Evento>()
    private val trilha = ArrayDeque<String>()
    lateinit var agora: Retrato; private set
    lateinit var controle: Controle; private set
    val vista get() = controle.vista

    /* rádio: blocos de 20 bytes, um a cada passo */
    private class Saindo(val bytes: ByteArray) { var foi = 0 }
    private val fila = ArrayDeque<Saindo>()
    private val indo = ArrayDeque<Pair<Long, ByteArray>>()
    private val vindo = ArrayDeque<Pair<Long, ByteArray>>()
    var cortaIda = false; var cortaVolta = false
    /** Alguém no caminho segura só as mensagens PARAR. */
    var barraParar = false
    /** Parte dos blocos que some, de 0 a 1. */
    var perda = 0.0
    private var querLigar = false
    private var ligado = false                                 /* como o aplicativo vê */
    private var cairEm = -1L
    /** Quanto o celular demora para notar que a conexão caiu. */
    var notaQueda = 0
    /** O aplicativo travou: nem conta o tempo, nem lê o rádio. */
    var travado = false
    /** Linhas inteiras que a placa mandou, para repetir ou estragar. */
    val ouvidas = mutableListOf<ByteArray>()
    private var ouvindo = ByteArray(0)
    /** Blocos a caminho do celular. */
    val chegando get() = vindo.size
    var desvia: ((ByteArray) -> Unit)? = null
    /** Quanto cada bloco de 20 bytes ocupa na ida: um rádio lento faz fila. */
    var blocoMs = PASSO; private var blocoEm = 0L
    /** Daqui em diante só as respostas chegam ao celular. O ESTADO é a linha comprida, a que mais se perde. */
    fun semEstado() = soChega { it.tipo != Tipo.ESTADO }
    /** Ao contrário: as respostas é que se perdem. Todas, ou só as de um tipo de ordem. */
    fun semResposta(de: Int? = null) = soChega { it.tipo == Tipo.ESTADO || it.tipo == Tipo.LEITURA || de != null && it.dados.u8(0) != de }
    /** Perde-se o sinal do músculo, com o resultado, e o resto chega. */
    fun semLeitura() = soChega { it.tipo != Tipo.LEITURA }
    fun soChega(vale: (Quadro) -> Boolean) {
        var linha = ByteArray(0)
        desvia = { b -> for (x in b) { linha += x; if (x == '\n'.code.toByte()) { var chega = false; Linha.Leitor { chega = vale(it) }.recebe(linha); if (chega) controle.recebe(linha); linha = ByteArray(0) } } }
    }

    /* pessoa e regras */
    private val agenda = mutableListOf<Pair<Long, () -> Unit>>()
    var apertaNoTeste = true
    private var noPasso4 = false
    private var pediuTeste = -1L; private var pediuArmar = -1L
    private val subiuEm = LongArray(CANAIS) { -1 }; private var baixouEm = 0L
    /** O que a barra autoriza: até que corrente e, depois de cancelada, até que hora. */
    private class Licenca(val valor: Int, var vence: Long = Long.MAX_VALUE)
    private val pontos = List(CANAIS) { ArrayList<Licenca>() }
    private val barraEm = LongArray(CANAIS) { -1 }
    /** Quando a pessoa abriu a última janela do esforço, e quando deu em cada canal o último toque que pode fazer a corrente subir. */
    private var escutouEm = -1L; private val quisSubirEm = LongArray(CANAIS) { -1 }
    /** Linhas que o aplicativo mandou. */ var linhas = 0; private set
    private var desligarAte = -1L
    private var porToque: Ajustes? = null                      /* programa armado, quando cada contração espera um toque */
    private val tocouEm = LongArray(CANAIS) { -1 }
    private var semLigacaoDesde = 0L; private var ligadaDesde = -1L
    private var entendendo = false
    var vezesAtivo = 0; private set
    /** Chave de energia com defeito: as ilhas ligam sem ordem, e o app não tem como impedir. */
    var chaveRuim = false
    /** Um pedido da pessoa ao leitor de músculo: vale por uma ordem, uma janela e no máximo uma contração. [contrai]: os canais que o esforço solta; nenhum no aprendizado e na prova. */
    private class Pedida(val pedido: Pedido, val contrai: List<Int>, val ponto: Ponto?, val segundos: Int, val em: Long) { var saiu = false; var abriu = false; var usou = false }
    private var pedida: Pedida? = null
    private val deLeitura = HashSet<Long>()                    /* contadores das LEITURA desta sessão */
    private var parouDeLer = 0L; private var escondidaDesde = -1L      /* a placa lê e a tela não mostra, desde esta hora */
    /** Contrações que o esforço soltou, vistas na placa. */ var porEsforco = 0; private set

    init { appNovo(); anda(5) }

    fun appNovo(celular: Int = 7, chave: Chave = placa.chave()) {
        controle = Controle(chave, ByteArray(8) { celular.toByte() }, { n -> ByteArray(n).also(sorte::nextBytes) }, { t }, ::envia, ::evento)
        noPasso4 = false
    }

    fun nota(s: String) { trilha += "%.3f  %s".format(t / 1000.0, s); if (trilha.size > 60) trilha.removeFirst() }
    fun falha(s: String): Nothing = throw AssertionError("aos ${t / 1000.0} s: $s\nplaca: ${agora.fase} motivo ${agora.motivo} ilhas ${agora.ilhas} alvo ${agora.alvo}\napp: $vista\n" + trilha.joinToString("\n"))

    private fun evento(e: Evento) {
        eventos += e; nota("evento $e")
        if (e is Evento.ParadaMudou && e.parada == Parada.NENHUMA && !entendendo && agora.ilhas) falha("o app confirmou a parada com as ilhas ligadas")
    }

    /* ---- rádio ---- */

    private fun envia(linha: ByteArray, urgente: Boolean) {
        linhas++; olha(linha)
        if (urgente) fila.removeAll { it.foi == 0 }
        if (barraParar) Linha.Leitor { if (it.tipo != Tipo.PARAR) fila += Saindo(linha) }.recebe(linha) else fila += Saindo(linha)
    }

    /** Cada mensagem do app: nenhuma cita uma LEITURA, e o leitor só recebe pedido da pessoa, uma vez e com os números dela. */
    private fun olha(linha: ByteArray) = Linha.Leitor { q ->
        if (q.tipo == Tipo.OLA || q.tipo == Tipo.CONFIRMA || q.tipo == Tipo.PARAR) return@Leitor
        if (q.dados.u32(0) in deLeitura) falha("a ordem ${q.tipo} citou uma LEITURA")
        val d = q.dados.copyOfRange(4, q.dados.size); val p = pedida
        if (!t3 && (q.tipo == Tipo.ESCUTAR || q.tipo == Tipo.ENSINAR)) falha("ordem ${q.tipo} a uma placa sem leitor")
        if (q.tipo != Tipo.ESCUTAR && (q.tipo != Tipo.ENSINAR || d.u8(0) == 0)) return@Leitor
        if (p == null || p.saiu) falha("o app abriu outra janela sozinho")
        p.saiu = true; nota("pede ao leitor: ${q.tipo} ${d.toList()}")
        if ((p.pedido == Pedido.APRENDER) != (q.tipo == Tipo.ENSINAR)) falha("a pessoa pediu ${p.pedido} e saiu a ordem ${q.tipo}")
        if (q.tipo == Tipo.ESCUTAR && d.toList() != (byteArrayOf(p.contrai.sumOf { 1 shl it }.toByte(), p.ponto!!.canal.toByte()) + le16(p.ponto.gatilho) + p.segundos.toByte()).toList()) falha("a janela não saiu como a pessoa pediu")
    }.recebe(linha)

    fun liga() { querLigar = true }
    /** A conexão cai. */
    fun cai() { nota("a conexão caiu"); querLigar = false; placa.manda("solta") }
    fun religa() { nota("a placa perdeu a energia e voltou"); placa.manda("religa") }

    private fun passaRadio() {
        if (t >= blocoEm) fila.firstOrNull()?.let { s ->
            blocoEm = t + blocoMs
            val fim = minOf(s.foi + 20, s.bytes.size)
            if (!cortaIda && sorte.nextDouble() >= perda) indo += maxOf(t + ida, indo.lastOrNull()?.first ?: 0) to s.bytes.copyOfRange(s.foi, fim)
            s.foi = fim
            if (fim == s.bytes.size) fila.removeFirst()
        }
        while (indo.isNotEmpty() && indo.first().first <= t) placa.escreve(indo.removeFirst().second)
    }

    private fun chegou(hora: Long, b: ByteArray) {
        for (x in b) { ouvindo += x; if (x == '\n'.code.toByte()) { if (t3) conta(ouvindo); ouvidas += ouvindo; if (ouvidas.size > 50) ouvidas.removeFirst(); ouvindo = ByteArray(0) } }
        for (i in b.indices step 20) if (!cortaVolta && sorte.nextDouble() >= perda)
            vindo += maxOf(hora + volta, vindo.lastOrNull()?.first ?: 0) to b.copyOfRange(i, minOf(i + 20, b.size))
    }

    private fun conta(linha: ByteArray) = Linha.Leitor { q -> if (q.tipo == Tipo.LEITURA) deLeitura += q.conta else if (q.tipo == Tipo.RESPOSTA && q.dados.u8(0) == Tipo.CONFIRMA) deLeitura.clear() }.recebe(linha)

    private fun ligacao() {
        if (agora.conectado && !ligado && cairEm < 0) { ligado = true; controle.conectou() }
        if (!agora.conectado && ligado && cairEm < 0) { cairEm = t + notaQueda; fila.clear(); indo.clear(); vindo.clear() }
        if (cairEm in 0..t) { cairEm = -1; ligado = false; fila.clear(); controle.caiu() }
        if (querLigar && !agora.conectado && !ligado) placa.manda("conecta")
    }

    /* ---- tempo ---- */

    fun anda(ms: Int) { repeat((ms + PASSO - 1) / PASSO) { passo() } }

    fun passo() {
        passaRadio()
        val antes = if (::agora.isInitialized) agora else null
        agora = placa.anda(PASSO)
        t = agora.ms
        for ((h, b) in agora.radio) chegou(h, b)
        if (!travado) {
            ligacao()
            while (vindo.isNotEmpty() && vindo.first().first <= t) { val b = vindo.removeFirst().second; desvia?.invoke(b) ?: controle.recebe(b) }
            if (t % 50 == 0L) controle.tique()
        }
        for (a in agenda.filter { it.first <= t }) { agenda.remove(a); a.second() }
        if (apertaNoTeste) {
            val agora4 = vista.fase == Fase.TESTE && vista.estado!!.passoTeste == 4
            if (agora4 && !noPasso4) { daqui(300) { placa.manda("parada 1") }; daqui(800) { placa.manda("parada 0") } }
            noPasso4 = agora4
        }
        if (antes != null) confere(antes)
    }

    fun daqui(ms: Int, faz: () -> Unit) { agenda += (t + ms) to faz }
    fun ate(limite: Int, oque: String, quando: () -> Boolean): Int {
        val t0 = t
        while (!quando()) { if (t - t0 >= limite) falha("não aconteceu em $limite ms: $oque"); passo() }
        return (t - t0).toInt()
    }

    /* ---- a pessoa ---- */

    fun testar() = controle.testar().also { if (it) { nota("testar"); pediuTeste = t; desligarAte = -1 } }
    fun armar(a: Ajustes = AJUSTES) = controle.armar(a).also { if (it) { nota("armar"); pediuArmar = t; desligarAte = -1; porToque = a.takeIf { it.porToque }; tocouEm.fill(-1) } }
    fun iniciar() = controle.iniciar().also { if (it) nota("iniciar") }
    fun sobe(c: Int) = controle.sobe(c).also { if (it) { nota("sobe $c"); quisSubirEm[c] = t; if (vista.destino[c] != null) autoriza(c, vista.ponto(c)) else subiuEm[c] = t } }
    fun baixa(c: Int) = controle.baixa(c).also { if (it) { nota("baixa $c"); baixouEm = t; cancela(c) } }
    fun zera(c: Int) = controle.zera(c).also { if (it) { nota("zera $c"); baixouEm = t; cancela(c) } }
    /** Com a janela do esforço aberta não é um toque para subir: só baixa. */
    fun pega(c: Int) = controle.pega(c).also { if (it) { nota("pega a barra $c"); if (vista.janela == null) quisSubirEm[c] = t } }
    /** Leva a barra a um ponto, em centésimos de mA. */
    fun leva(c: Int, v: Int): Boolean {
        val antes = vista.corrente[c]
        if (!controle.leva(c, v)) return false
        val p = vista.ponto(c); nota("leva a barra $c a $v: $p")
        if (p > maxOf(Controle.MINIMA, v + Controle.PASSO / 2) || p > 5000) falha("o dedo foi a $v e a barra a $p")
        autoriza(c, p); barraEm[c] = t; if (p < antes) baixouEm = t      /* a ordem já pode ter saído, mesmo que no mesmo instante a pessoa solte */
        return true
    }
    fun larga(c: Int) { nota("larga a barra $c"); controle.larga(c) }
    fun arrasta(c: Int, v: Int) { check(pega(c)); check(leva(c, v)); larga(c) }
    /** O sistema tomou o toque. */
    fun desiste(c: Int) { nota("desiste da barra $c"); controle.desiste(c); baixouEm = t; cancela(c) }
    fun saiDaTela() { nota("sai da tela"); controle.paraDeSubir(); baixouEm = t; for (c in 0 until CANAIS) cancela(c) }
    private fun autoriza(c: Int, v: Int) { cancela(c); pontos[c] += Licenca(v) }
    /** Daqui em diante, só o que já estava a caminho ainda pode subir. */
    private fun cancela(c: Int) { for (p in pontos[c]) if (p.vence == Long.MAX_VALUE) p.vence = t + VALE }
    fun contrai(b: Int) = controle.contrai(b).also { if (it) { nota("contrai $b"); for (c in vista.emVigor!!.botoes[b]) tocouEm[c] = t } }
    fun solta() = controle.solta().also { if (it) { nota("solta"); for (c in 0 until CANAIS) cancela(c) } }
    fun parar() = controle.parar().also { nota("parar: $it"); for (c in 0 until CANAIS) cancela(c); if (it && desligarAte < 0) desligarAte = t + PRAZO_PARADA }
    fun entendi() { entendendo = true; controle.entendi(); entendendo = false }

    /* o leitor de músculo */
    fun ensinar(b: Int) = pede(Pedida(Pedido.APRENDER, emptyList(), null, 0, t)) { controle.ensinar(b) }
    fun experimentar(b: Int, p: Ponto, segundos: Int = Ponto.JANELA_PADRAO) = pede(Pedida(Pedido.EXPERIMENTAR, emptyList(), p, segundos, t)) { controle.experimentar(b, p, segundos) }
    fun escutar(b: Int, p: Ponto, segundos: Int = Ponto.JANELA_PADRAO) = pede(Pedida(Pedido.ESCUTAR, vista.emVigor?.botoes?.getOrNull(b) ?: emptyList(), p, segundos, t)) { controle.escutar(b, p, segundos) }.also { if (it) escutouEm = t }
    /** A ordem pode sair dentro de [faz]. */
    private fun pede(p: Pedida, faz: () -> Boolean): Boolean { val antes = pedida; pedida = p; return faz().also { if (it) nota("a pessoa pede: ${p.pedido}") else pedida = antes } }
    fun cancelar() = controle.cancelar().also { if (it) nota("cancelar") }
    fun porEsforco(sim: Boolean) = controle.porEsforco(sim).also { if (it) nota("por esforço: $sim") }
    /** A força que a pessoa faz, em décimos de µV. */ fun forca(c: Int, n: Int) = placa.manda("forca ${c + 1} $n")
    /** O sinal com o músculo parado. */ fun repouso(c: Int, n: Int) = placa.manda("repouso ${c + 1} $n")
    /** A pessoa segue o aprendizado com esta força; zero: não segue. */ fun obedece(c: Int, n: Int) = placa.manda("obedece ${c + 1} $n")

    fun ohms(n: Int) { for (c in 1..CANAIS) placa.manda("ohms $c $n") }
    /** Espera o módulo, segura PAREAR e abre a sessão. */
    fun pareia() {
        liga()
        placa.manda("parear 1"); anda(5000); placa.manda("parear 0")
        ate(5000, "conectar") { vista.ligacao == Ligacao.CONECTADA && vista.atual }
    }
    /** Pareado e com o teste de partida aprovado. Carga de 500 ohms nas saídas. */
    fun testado() {
        pareia()
        ate(12000, "poder testar") { vista.podeTestar }
        check(testar())
        ate(30000, "passar no teste") { vista.podeArmar }
        ohms(500)
    }
    fun armado(a: Ajustes = AJUSTES) {
        if (!vista.podeArmar) ate(12000, "poder armar") { vista.podeArmar }
        check(armar(a)); ate(2500, "ficar armado") { vista.podeIniciar }
    }
    /** Em sessão, com [toques] subidas em cada canal ativo. */
    fun ativo(toques: Int = 0, a: Ajustes = AJUSTES) {
        armado(a); check(iniciar()); ate(1000, "ficar ativo") { vista.fase == Fase.ATIVO && vista.livre }
        repeat(toques) { for (c in 0 until CANAIS) if (a.canais[c].ativo) toca(c) }
    }
    fun toca(c: Int) { ate(1500, "poder subir") { vista.podeSubir(c) }; check(sobe(c)) }

    /* ---- regras que valem sempre ---- */

    private fun confere(antes: Retrato) {
        val v = vista
        if (agora.infracoes > 0) falha("a placa quebrou uma regra: ${agora.primeira}")

        /* energia e corrente só vêm de um pedido da pessoa, e de um pedido recente */
        if (agora.fase != antes.fase) {
            nota("placa ${antes.fase} -> ${agora.fase}, motivo ${agora.motivo}")
            if (agora.fase == Fase.TESTE) { if (pediuTeste < 0 || t - pediuTeste > VALE) falha("teste sem pedido"); pediuTeste = -1 }
            if (agora.fase == Fase.ARMANDO) { if (pediuArmar < 0 || t - pediuArmar > 2 * VALE) falha("armou sem pedido"); pediuArmar = -1 }
            if (agora.fase == Fase.ATIVO) vezesAtivo++
        }
        ligadaDesde = if (!agora.ilhas) -1 else if (ligadaDesde < 0) t else ligadaDesde
        if (!chaveRuim && agora.ilhas && !agora.fase.energizada && !antes.fase.energizada) falha("ilhas ligadas fora de hora")
        for (c in 0 until CANAIS) {
            if (v.destino[c] != null) barraEm[c] = t else cancela(c)
            if (agora.solto(c) && !antes.solto(c) || agora.saturado(c) && !antes.saturado(c)) pontos[c].clear()
            pontos[c].removeAll { it.vence < t }
            val subiu = agora.alvo[c] - antes.alvo[c]
            if (subiu > 0 && (subiuEm[c] < 0 || t - subiuEm[c] > VALE) && pontos[c].none { agora.alvo[c] <= it.valor * 10 }) falha("a corrente do canal ${c + 1} subiu sem pedido")
            if (subiu > 1000) falha("a corrente do canal ${c + 1} subiu $subiu µA de uma vez")
            if (subiu > 0 && escutouEm >= 0 && t - escutouEm > VALE && quisSubirEm[c] <= escutouEm) falha("a corrente do canal ${c + 1} subiu depois do pedido do esforço, sem um toque novo")      /* até VALE ainda pode chegar o passo que já estava no rádio */
        }

        /* por toque, só sai pulso na contração que a pessoa pediu */
        porToque?.let { a -> if (antes.fase.emSessao && agora.fase.emSessao) for (c in 0 until CANAIS) if (agora.pulsos[c] > antes.pulsos[c] && (tocouEm[c] < 0 || t - tocouEm[c] > (a.canais[c].inicio + a.ligado!!) * 100 + VALE)) falha("o canal ${c + 1} contraiu sem toque") }

        musculo(antes)

        /* parar corta a energia no prazo e nada volta */
        if (desligarAte in 0..t && agora.ilhas) falha("ilhas ligadas depois do prazo de parar")
        if (v.ligacao == Ligacao.CONECTADA) semLigacaoDesde = t else if (t - semLigacaoDesde > PRAZO_PARADA && agora.ilhas) falha("ilhas ligadas sem conexão")

        /* o que a tela mostra */
        val caminho = ida + volta + 2 * BLOCOS
        if (!chaveRuim && agora.ilhas && !travado && !v.podeParar) falha("ilhas ligadas e o app não oferece parar")
        if (v.atual && !travado && ligadaDesde >= 0 && t - ligadaDesde > caminho + 1300 && v.estado!!.fase == Fase.ESPERA) falha("ilhas ligadas e o app mostra espera")
        for (c in 0 until CANAIS) if (v.atual && !travado && (subiuEm[c] < 0 || t - subiuEm[c] > caminho + VALE) && t - baixouEm > caminho + VALE && v.fase?.emSessao == true) {
            /* em µA. Subindo pela barra, há sempre um passo no caminho */
            val mostra = v.corrente[c] * 10 + if (barraEm[c] < 0 || t - barraEm[c] > caminho + VALE) 0 else if (v.corrente[c] < Controle.MINIMA) 1000 else 500
            if (agora.alvo[c] >= mostra + 10) falha("canal ${c + 1}: a placa tem ${agora.alvo[c]} µA e o app mostra $mostra")
            if (agora.entregue[c] * 100 > mostra * 1.04 + 300) falha("canal ${c + 1}: a placa entrega ${agora.entregue[c]} décimos de mA e o app mostra $mostra µA")
        }
    }

    /** A placa só lê a pedido da pessoa. Cada pedido abre no máximo uma janela, e cada janela solta no máximo uma contração. E a tela não esconde nem inventa uma leitura. */
    private fun musculo(antes: Retrato) {
        val v = vista; val m = agora.musculo; val a = antes.musculo; val p = pedida
        if (m == null || a == null) { if (v.temLeitor || v.podeEscolherEsforco || v.porEsforco || v.janela != null || v.leitura != null || v.desfecho != null || v.sobra) falha("a placa não lê o músculo, e o app mostra leitura"); return }
        if (m.fase != a.fase) { nota("leitor ${a.fase} -> ${m.fase}" + if (m.numero != a.numero) ", fim ${m.fim}" else ""); if (!m.ocupado) parouDeLer = t }
        if (m.ocupado && !a.ocupado) { if (p == null || !p.saiu || p.abriu || t - p.em > VALE + 1000) falha("a placa começou a ler sem pedido"); p.abriu = true }
        if (m.ocupado && a.ocupado && agora.pulsos != antes.pulsos) falha("saiu pulso com o leitor aberto")
        if (m.numero != a.numero && m.fim == Fim.BASTOU && p != null && p.contrai.isNotEmpty()) {
            if (p.usou) falha("a mesma janela soltou duas contrações")
            p.usou = true; porEsforco++; for (c in p.contrai) tocouEm[c] = t
        }
        if (v.porEsforco && (v.fase != null && v.fase != Fase.ATIVO || v.parada != Parada.NENHUMA || v.ligacao != Ligacao.CONECTADA)) falha("por esforço fora da sessão")
        if (travado) return
        escondidaDesde = if (!m.ocupado || !v.atual || v.janela != null || v.sobra) -1 else if (escondidaDesde < 0) t else escondidaDesde
        if (escondidaDesde >= 0 && t - escondidaDesde > ida + volta + 2 * BLOCOS + 1300) falha("a placa lê o músculo e o app não mostra")
        if (!m.ocupado && v.janela != null && t - maxOf(parouDeLer, p!!.em) > 8000) falha("a janela acabou faz tempo e o app ainda a mostra")
    }

    override fun close() = placa.close()

    companion object {
        const val PASSO = 5
        const val PRAZO_PARADA = 1600                          /* 1,5 s do aparelho e folga */
        private const val VALE = 1700                          /* a placa recusa ordem com 1,5 s ou mais */
        private const val BLOCOS = 40                          /* a maior linha tem 4 blocos */
        private val CANAL = AjusteCanal(true, 16)
        /** Números só para o teste; não são recomendação. */
        val AJUSTES = Ajustes(35, 300, 80, 10, 10, 60, 40, 5, listOf(CANAL, CANAL, AjusteCanal()))
    }
}
