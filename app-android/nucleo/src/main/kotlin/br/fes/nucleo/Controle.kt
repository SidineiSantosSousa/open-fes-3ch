package br.fes.nucleo

/** Ligação com o aparelho. Conectado só vale depois que os dois lados provaram saber a chave. */
enum class Ligacao { DESLIGADA, ABRINDO, CONECTADA }

/** Andamento de um "Parar todos". */
enum class Parada {
    NENHUMA, PEDINDO,
    /** Passou de 1 s sem resposta. */ DEMORANDO,
    /** Não havia como mandar. */ NAO_CHEGOU,
    /** A conexão caiu antes da resposta. */ SEM_CONFIRMACAO;
    val pedindo get() = this == PEDINDO || this == DEMORANDO
}

enum class Recusa(val texto: String) {
    SEM_CHAVE("Este aparelho ainda não tem chave gravada."),
    APERTE_PAREAR("Segure o botão PAREAR da caixa por 3 segundos, com um palito de plástico."),
    OCUPADO("O aparelho está em uso. Aperte o botão de parada da caixa e espere."),
    MEMORIA("A memória do aparelho está com defeito. Não use."),
    OUTRO("O computador está no comando, ou pediu para comandar. Feche o programa do computador e tente de novo. Se continuar assim, espere 1 minuto."),
    DESCONHECIDA("O aparelho recusou a conexão.");
    companion object { fun de(n: Int) = when (n) { 1 -> SEM_CHAVE; 2 -> APERTE_PAREAR; 3 -> OCUPADO; 4 -> MEMORIA; 5 -> OUTRO; else -> DESCONHECIDA } }
}

enum class Ordem {
    TESTAR, PROGRAMA, ARMAR, INICIAR, CORRENTE, RECONHECER, CALIBRAR, CONTRAIR, SOLTAR;
    /** Põe energia nas ilhas. */ val liga get() = this == TESTAR || this == ARMAR
}

/** O que aconteceu, uma vez cada. Serve para avisos e para o registro. */
sealed interface Evento {
    data object Conectou : Evento
    data class Caiu(val emUso: Boolean) : Evento
    data class Recusou(val porque: Recusa) : Evento
    data class Mudou(val de: Fase?, val para: Estado) : Evento
    /** Parou depois de estar com energia, inclusive o fim do teste. */
    data class Parou(val estado: Estado) : Evento
    data class Soltou(val canal: Int) : Evento
    data class Saturou(val canal: Int) : Evento
    /** A corrente pedida mudou. Um arrasto na barra conta uma vez, quando a corrente para. */
    data class Corrente(val canal: Int, val valor: Int) : Evento
    /** Por toque: a contração acabou no meio da subida, e o próximo toque começa nesta corrente, menor que a pedida. */
    data class Ficou(val canal: Int, val valor: Int) : Evento
    /** Fim de uma sessão por toque: quantas contrações de cada botão de [ajustes]. */
    data class Contracoes(val ajustes: Ajustes, val vezes: List<Int>) : Evento
    data class Negada(val ordem: Ordem, val resultado: Resultado, val campo: Int, val canal: Int?) : Evento
    data class SemResposta(val ordem: Ordem) : Evento
    data class ParadaMudou(val parada: Parada) : Evento
    data class Armando(val ajustes: Ajustes) : Evento
}

/** Retrato do momento, para a tela. */
data class Vista(
    val ligacao: Ligacao = Ligacao.DESLIGADA,
    val recusa: Recusa? = null,
    /** Último estado informado. Fica guardado depois de uma queda, mas então [atual] é falso. */
    val estado: Estado? = null,
    /** Há notícia recente do aparelho. Falso: a tela tem de dizer que não sabe. */
    val atual: Boolean = false,
    val parada: Parada = Parada.NENHUMA,
    val esperando: Ordem? = null,
    /** Programa mandado ao aparelho nesta sessão de uso. */
    val emVigor: Ajustes? = null,
    /** Corrente escolhida em cada canal, em centésimos de mA. É pedido, não medição. */
    val corrente: List<Int> = List(CANAIS) { 0 },
    /** Ponto que a pessoa escolheu na barra, enquanto a corrente ainda não chegou nele. Nulo: vale [corrente]. */
    val destino: List<Int?> = List(CANAIS) { null },
    /** O aparelho confirmou a parada, mas o [estado] ainda é de antes dela: nada de ordem nova até chegar outro. */
    val conferindo: Boolean = false,
    /** A conexão acabou em uso, ou uma ordem de ligar ficou sem resposta: pode haver energia sem o app saber. Só sai com notícia nova ou com [Controle.apertou]. */
    val incerto: Boolean = false,
    /** Por toque: contrações aceitas nesta sessão, por botão. */
    val contracoes: List<Int> = List(CANAIS) { 0 },
) {
    val fase: Fase? get() = estado?.fase?.takeIf { atual }
    /** O aparelho ouve, e ninguém mandou parar. */
    private val ouve get() = ligacao == Ligacao.CONECTADA && atual && !conferindo && parada == Parada.NENHUMA
    /** O aparelho pode receber uma ordem nova. As que a barra manda sozinha não contam: não podem fazer um botão perder o toque. */
    val livre get() = ouve && esperando == null
    /** Mexer em programa e ajustes: nunca com energia nas saídas, nem sem saber se há. */
    val podeProgramar get() = when { estado == null -> true; !atual -> !semNoticia; else -> !incerto && !conferindo && !estado.fase.energizada && esperando == null }
    /** Pode haver energia nas saídas e não há notícia: a tela tem de dizer que não sabe. */
    val semNoticia get() = !atual && (incerto || energiaNoUltimo)
    private val energiaNoUltimo get() = ligacao == Ligacao.CONECTADA && estado?.fase?.energizada == true
    /** Programa que vale no aparelho agora. Nulo quando os ajustes estão livres: aí vale o que a pessoa escolheu. */
    val emUso: Ajustes? get() = emVigor?.takeIf { !podeProgramar }
    val podeTestar get() = livre && fase == Fase.ESPERA && estado!!.esperaS == 0 && !estado.paradaApertada
    val podeArmar get() = podeTestar && estado!!.testeFeito
    val podeIniciar get() = livre && fase == Fase.ARMADO
    val podeReconhecer get() = livre && fase == Fase.FALHA
    /** Parar está disponível sempre que há, ou pode haver, energia nas saídas. */
    val podeParar get() = parada != Parada.NENHUMA || incerto || energiaNoUltimo || esperando == Ordem.ARMAR || esperando == Ordem.PROGRAMA || esperando == Ordem.TESTAR
    fun podeBaixar(c: Int) = ouve && fase?.emSessao == true && (corrente[c] > 0 || esperando == Ordem.CORRENTE || destino[c] != null)
    /** Por toque, a corrente só sobe durante a contração: a pessoa sente cada passo. */
    fun podeSubir(c: Int) = podeEscolher(c) && livre && ponto(c) < emVigor!!.tetoCorrente && (!emVigor.porToque || estado!!.canais[c].puxa)

    /** Na barra, vale escolher um ponto mais alto mesmo em repouso: a corrente espera a próxima contração para subir. */
    fun podeEscolher(c: Int) = ouve && fase == Fase.ATIVO && emVigor != null && emVigor.canais[c].ativo && !estado!!.canais[c].saturado
    fun podeArrastar(c: Int) = podeEscolher(c) || podeBaixar(c)
    /** Onde a barra está. */
    fun ponto(c: Int) = destino[c] ?: corrente[c]
    /** A corrente ainda vai subir até o ponto escolhido. */
    fun subindo(c: Int) = ponto(c) > corrente[c]

    /** Por toque: o canal está contraindo, ou ainda vai começar por causa do último toque. */
    fun contraindo(c: Int): Boolean {
        val a = emVigor?.takeIf { it.porToque && fase == Fase.ATIVO } ?: return false
        val e = estado!!.canais[c]
        return e.noTempoLigado || a.canais[c].ativo && (e.faltaS - 1) * 10 >= a.ciclo!! - a.canais[c].inicio - a.ligado!!
    }
    /** Segundos até este botão valer de novo. */
    fun faltaBotao(b: Int) = emVigor?.botoes?.getOrNull(b)?.maxOf { estado?.canais?.get(it)?.faltaS ?: 0 } ?: 0
    /** Vale também com uma ordem de corrente sem resposta: o toque espera por ela. Ver [Controle.contrai]. */
    fun podeContrair(b: Int) = ouve && (esperando == null || esperando == Ordem.CORRENTE) && fase == Fase.ATIVO && emVigor?.botoes?.getOrNull(b) != null && faltaBotao(b) == 0
    /** Soltar é menos corrente: vale mesmo com outra ordem no caminho. */
    val podeSoltar get() = ouve && fase == Fase.ATIVO && emVigor?.porToque == true &&
        (esperando == Ordem.CONTRAIR || (0 until CANAIS).any(::contraindo))
}

/** Conversa com o aparelho segundo protocolo/README.md. Não conhece Android, tela nem rádio.
    Tudo é chamado da mesma linha de execução, a da tela: se a tela travar, os sinais de vida param e o aparelho se desliga sozinho.
    [envia] recebe linhas prontas; urgente: jogar fora as linhas que ainda não começaram a sair. [agora] em ms, sem voltar atrás. */
class Controle(
    private val chave: Chave,
    private val celular: ByteArray,
    private val sorteia: (Int) -> ByteArray,
    private val agora: () -> Long,
    private val envia: (linha: ByteArray, urgente: Boolean) -> Unit,
    private val avisa: (Evento) -> Unit,
) {
    init { require(celular.size == 8) }

    private class Pendente(val ordem: Ordem, val quando: Long, val canal: Int, val valor: Int, /** Mandada pelo app, atrás do ponto da barra ou para repetir, e não por um toque. */ val daBarra: Boolean, /** Pedia menos do que a tela mostrava. */ val desce: Boolean)
    /** [naMao]: a pessoa está arrastando. [soDesce]: nada mais sobe até ela pegar a barra de novo; uma descida já escolhida continua indo. [desceEm] e [sobeEm]: quando pode sair a próxima ordem de cada lado.
        [andou]: último sinal de que o ponto ainda interessa. [porAnotar]: corrente aceita que ainda não virou [Evento.Corrente], ou -1. [cheia]: por toque, a corrente que o canal tinha na contração, ou a última que foi para o registro.
        [paraBaixo]: o ponto foi escolhido para baixar, e por isso nunca faz a corrente subir. [avisado]: a resposta de uma ordem já contou o limite de tensão, e o ESTADO que vem não avisa de novo. */
    private class Barra { var naMao = false; var soDesce = false; var desceEm = 0L; var sobeEm = 0L; var andou = 0L; var porAnotar = -1; var cheia = 0; var paraBaixo = false; var avisado = false }

    private val leitor = Linha.Leitor(::quadro)
    private var ligado = false
    private var sorteado: ByteArray? = null                     /* do último OLÁ */
    private var proposta: ByteArray? = null                     /* chave de sessão à espera da resposta a CONFIRMA */
    private var sessao: ByteArray? = null
    private var conta = 0L
    private var doAparelho = 0L                                 /* contador da última mensagem ouvida */
    private var doEstado = 0L                                   /* contador do último ESTADO */
    private var ouvido = 0L                                     /* última mensagem boa */
    private var estadoEm = 0L                                   /* último ESTADO: uma RESPOSTA não renova o que a tela mostra */
    private var olaEm = 0L
    private var vivoEm = 0L
    private val pendentes = LinkedHashMap<Long, Pendente>()
    private val barras = List(CANAIS) { Barra() }
    private var vez = 0                                         /* último canal que a barra subiu: com dois subindo, um passo de cada */
    private var demora = 0L                                     /* quanto uma resposta tem levado: a pior, que vai sendo esquecida */
    private var caladoEm = -RESPOSTA_MS                         /* último aviso de falta de resposta */
    private var soltando = false                                /* "Soltar" que o aparelho ainda não confirmou */
    private var soltouNa = 0L                                   /* a conta das ordens quando a pessoa tocou nele: só uma contração pedida depois o dá por cumprido */
    private var toque = -1                                      /* botão de contrair que espera uma descida ser confirmada, ou -1 */
    private var toqueEm = 0L
    private var tetos = List(CANAIS) { 0 }                      /* onde cada barra estava na hora do toque: a contração não começa acima disso */
    private var armarDepois: ByteArray? = null                  /* programa à espera de aceite, para armar em seguida */
    private var aceita: Ordem? = null                           /* ordem aceita cujo efeito ainda não veio num ESTADO */
    private var paradaConta = 0L
    private var paradaEm = 0L
    private var paradaEnvio = 0L
    private var energizadoAntes = false
    private var faseAntes: Fase? = null
    private var entrou = false                                  /* já avisou que conectou nesta sessão */

    var vista = Vista(); private set
    val quadrosRuins get() = leitor.ruins

    /* ---- rádio ---- */

    fun conectou() {
        perde()
        ligado = true
        vista = vista.copy(ligacao = Ligacao.ABRINDO, recusa = null)
        ola()
    }

    fun caiu() {
        ligado = false
        perde()
        vista = vista.copy(ligacao = Ligacao.DESLIGADA, recusa = null)
    }

    fun recebe(b: ByteArray) { if (ligado) leitor.recebe(b) }

    /** Chamar a cada 50 ms, mais ou menos. */
    fun tique() {
        if (!ligado) return
        val t = agora()
        if (sessao == null) { if (t - olaEm >= OLA_MS) ola(); return }
        if (t - ouvido >= SILENCIO_MS) { perde(); vista = vista.copy(ligacao = Ligacao.ABRINDO); ola(); return }
        if (vista.atual && t - estadoEm >= VELHO_MS) { val esperava = toque >= 0; paraDeSubir(); vista = vista.copy(atual = false); if (esperava) { caladoEm = t; avisa(Evento.SemResposta(Ordem.CONTRAIR)) } }
        if (vista.parada.pedindo) {                             /* calado de propósito: mesmo sem ouvir o PARAR, o aparelho para em 1,5 s */
            if (t - paradaEnvio >= PARAR_MS) mandaParar()
            if (t - paradaEm >= DEMORA_MS) parada(Parada.DEMORANDO)
            return
        }
        val perdidas = pendentes.filterValues { t - it.quando >= RESPOSTA_MS && (t - estadoEm < FRESCO_MS || it.ordem != Ordem.CONTRAIR) }      /* sem notícia nova não se sabe se o toque valeu: quem diz é o próximo ESTADO */
        pendentes.keys -= perdidas.keys                         /* não se sabe o que o aparelho ouviu: nada mais sobe. Uma descida continua tentando */
        if (perdidas.isNotEmpty()) for (c in 0 until CANAIS) acabaSubida(c)
        for (v in perdidas.values) { if (v.ordem == Ordem.PROGRAMA) armarDepois = null; if (v.ordem.liga) vista = vista.copy(incerto = true); espera(); if (!v.daBarra || t - caladoEm >= RESPOSTA_MS) { caladoEm = t; avisa(Evento.SemResposta(v.ordem)) } }      /* de um furo só no rádio, um aviso só */
        if (t - vivoEm >= VIVO_MS) { vivoEm = t; manda(Tipo.VIVO) }
        /* "Soltar" que se perdeu no rádio vai de novo, enquanto houver o que soltar. Uma contração pedida depois dele também solta os outros canais: só se ela se perder ele volta a ir */
        if (soltando && toque < 0 && vista.podeSoltar && pendentes.values.none { it.ordem == Ordem.CONTRAIR || it.ordem == Ordem.SOLTAR && noCaminho(it) }) ordem(Ordem.SOLTAR, Tipo.DISPARAR, byteArrayOf(0), daBarra = true)
        val primeiro = vez + 1
        for (k in 0 until CANAIS) { val c = (primeiro + k) % CANAIS; segue(c); if (!barras[c].naMao && vista.destino[c] == null) anota(c) }
        contraiJa()
    }

    /* ---- ordens da pessoa; falso: não vale agora e nada foi mandado ---- */

    /** "Parar todos". Vale sempre. Falso: não chegou ao aparelho, e a pessoa tem de usar o botão da caixa. */
    fun parar(): Boolean {
        esqueceTudo()
        pendentes.clear(); armarDepois = null; espera()
        if (sessao == null) { parada(Parada.NAO_CHEGOU); return false }
        if (!vista.parada.pedindo) { paradaConta = conta + 1; paradaEm = agora(); parada(Parada.PEDINDO) }
        mandaParar()
        return true
    }

    /** A pessoa leu o aviso de parada não confirmada. */
    fun entendi() { if (!vista.parada.pedindo) parada(Parada.NENHUMA) }

    /** A pessoa disse que apertou o botão da caixa. Sem conversa com o aparelho, é a única certeza que se pode ter. */
    fun apertou() { entendi(); if (sessao == null) vista = vista.copy(incerto = false) }

    /** A pessoa confirmou que não há nada ligado nas saídas. */
    fun testar(): Boolean = vista.podeTestar && ordem(Ordem.TESTAR, Tipo.TESTAR, byteArrayOf(0xA5.toByte()))

    /** Manda o programa e, se o aparelho aceitar exatamente ele, arma. Corrente em zero. */
    fun armar(a: Ajustes): Boolean {
        if (!vista.podeArmar || a.problemas().isNotEmpty()) return false
        val d = a.bytes()
        if (!ordem(Ordem.PROGRAMA, Tipo.PROGRAMA, d)) return false
        armarDepois = d
        vista = vista.copy(emVigor = a, contracoes = List(CANAIS) { 0 })
        avisa(Evento.Armando(a))
        return true
    }

    fun iniciar(): Boolean = vista.podeIniciar && ordem(Ordem.INICIAR, Tipo.INICIAR)
    fun reconhecer(): Boolean = vista.podeReconhecer && ordem(Ordem.RECONHECER, Tipo.RECONHECER)
    fun calibrar(mv: Int): Boolean = vista.livre && vista.fase == Fase.ESPERA && mv in -CALIBRA_MAX..CALIBRA_MAX && ordem(Ordem.CALIBRAR, Tipo.CALIBRAR, le16(mv))

    /** Um toque em "+". Só depois de respondida a ordem anterior, para dois toques sem querer não somarem.
        Se a corrente ainda vai para o ponto da barra, o toque põe o ponto um passo acima. */
    fun sobe(c: Int): Boolean {
        if (!vista.podeSubir(c)) return false
        if (vista.destino[c] != null) { barras[c].soDesce = false; escolhe(c, maxOf(MINIMA, vista.ponto(c) + PASSO)); return true }
        val v = menor(c)                                        /* um "+" soma um passo ao que o aparelho tem, também com uma descida da barra ainda sem resposta */
        return corrente(c, minOf(if (v < MINIMA) MINIMA else v + PASSO, vista.emVigor!!.tetoCorrente))
    }

    /** Um toque em "−". Vale mesmo com outra ordem no caminho. */
    fun baixa(c: Int): Boolean {
        if (!vista.podeBaixar(c)) return false
        val v = minOf(menor(c), vista.destino[c] ?: Int.MAX_VALUE)      /* um "−" nunca resulta em mais do que está na tela, nem do ponto em que o dedo deixou a barra */
        return desce(c, if (v - PASSO < MINIMA) 0 else v - PASSO)
    }

    fun zera(c: Int) = vista.podeBaixar(c) && desce(c, 0)

    /** Por toque: uma contração dos canais deste botão. Os outros, se estiverem contraindo, soltam. */
    fun contrai(b: Int): Boolean {
        if (!vista.podeContrair(b)) return false
        toque = b; toqueEm = agora(); tetos = List(CANAIS, vista::ponto); contraiJa()
        return true
    }
    /** Manda o toque quando o aparelho já confirmou as descidas destes canais até onde a barra estava na hora do toque: a contração não começa acima disso, e a outra mão pode continuar baixando. Sem confirmação, a contração não vem. */
    private fun contraiJa() {
        if (toque < 0) return
        val b = toque; val canais = vista.emVigor!!.botoes[b]
        if (canais.none { baixando(it) && pedidas(it).max() > tetos[it] }) { toque = -1; ordem(Ordem.CONTRAIR, Tipo.DISPARAR, byteArrayOf(canais.sumOf { 1 shl it }.toByte()), b) }
        else if (agora() - toqueEm < RESPOSTA_MS) espera()
        else { toque = -1; espera(); avisa(Evento.SemResposta(Ordem.CONTRAIR)) }
    }
    /** Acaba a contração antes da hora, com a rampa de descida. */
    fun solta(): Boolean { if (!vista.podeSoltar) return false; paraDeSubir(); soltando = true; soltouNa = conta; return ordem(Ordem.SOLTAR, Tipo.DISPARAR, byteArrayOf(0)) }

    private fun corrente(c: Int, v: Int, daBarra: Boolean = false) = ordem(Ordem.CORRENTE, Tipo.CORRENTE, byteArrayOf(c.toByte()) + le16(v), c, v, daBarra)
    /** O que o canal tem na tela e o que ele terá com as ordens sem resposta que passam em [quais]. */
    private fun pedidas(c: Int, quais: (Pendente) -> Boolean = { true }) = pendentes.values.filter { it.ordem == Ordem.CORRENTE && it.canal == c && quais(it) }.map { it.valor } + vista.corrente[c]
    /** A menor corrente que o canal tem ou vai ter com as ordens que já saíram. */
    private fun menor(c: Int) = pedidas(c).min()
    /** Ainda pode estar no caminho. Passado o triplo do que uma resposta leva, a ordem conta como perdida: a descida vai de novo, sem esperar 1 s pelo aviso. */
    private fun noCaminho(p: Pendente) = agora() - p.quando < (3 * demora).coerceIn(PERDIDA_MS, RESPOSTA_MS)

    /* ---- a barra de corrente: a pessoa escolhe um ponto e a corrente vai atrás ---- */

    /** O dedo pegou a barra. Só então [leva] vale, e só até algo tirar a barra da mão: "−", "Zerar", "Soltar", parar, eletrodo solto, falta de notícia.
        Quando falta tensão ou uma ordem fica sem resposta, a barra continua na mão, mas daí em diante só baixa. */
    fun pega(c: Int): Boolean { if (vista.podeArrastar(c)) { barras[c].naMao = true; barras[c].soDesce = false }; return barras[c].naMao }

    /** Novo ponto, em centésimos de mA. Para baixo, a corrente muda na hora. Para cima, sobe aos poucos: ver [segue]. Falso: a barra saiu da mão, e o dedo tem de pegar de novo. */
    fun leva(c: Int, valor: Int): Boolean {
        if (!barras[c].naMao || !vista.podeArrastar(c)) return false
        val p = if (valor < MINIMA / 2) 0 else maxOf(MINIMA, (valor + PASSO / 2) / PASSO * PASSO)
        escolhe(c, if (vista.podeEscolher(c) && !barras[c].soDesce) p else minOf(p, menor(c)))
        segue(c)
        return true
    }

    /** O dedo saiu da barra. A corrente continua até o ponto escolhido. */
    fun larga(c: Int) { barras[c].naMao = false }

    /** O sistema tomou o toque, ou a tela saiu da frente: nada mais sobe. Uma descida já escolhida sai agora, e continua indo até o aparelho confirmar. */
    fun desiste(c: Int) {
        if (baixando(c)) desce(c, minOf(vista.ponto(c), menor(c)), daBarra = true) else esquece(c)
    }
    fun paraDeSubir() { toque = -1; for (c in 0 until CANAIS) desiste(c); espera() }
    /** Baixa já, e nada mais sobe. O valor fica como ponto da barra até o aparelho confirmar: se a ordem se perder no rádio, vai de novo. Ver [segue]. */
    private fun desce(c: Int, v: Int, daBarra: Boolean = false): Boolean {
        barras[c].naMao = false; barras[c].soDesce = true; escolhe(c, v)
        return vista.podeBaixar(c) && corrente(c, v, daBarra)
    }

    private fun poe(c: Int, ponto: Int?) { vista = vista.copy(destino = vista.destino.mapIndexed { i, x -> if (i == c) ponto else x }) }
    private fun escolhe(c: Int, ponto: Int) { barras[c].andou = agora(); barras[c].paraBaixo = ponto < vista.corrente[c] && ponto <= menor(c); poe(c, minOf(ponto, vista.emVigor?.tetoCorrente ?: ponto)) }

    /** Leva a corrente para o ponto escolhido. Descer é uma ordem só. Subir é um passo por vez, no ritmo em que o aparelho aplica e só enquanto a pessoa sente a contração:
        assim o pedido nunca corre na frente do que já está saindo, e um toque em "−" ou "Parar" acaba a subida ali mesmo. */
    private fun segue(c: Int) {
        val d = vista.destino[c] ?: return
        val b = barras[c]; val t = agora(); val v = vista.corrente[c]
        when {
            d == v && pedidas(c).size == 1 -> poe(c, null)      /* chegou, e nada mais no caminho */
            querDescer(c) && vezDeDescer(c) -> { b.desceEm = t + DESCE_MS; corrente(c, minOf(d, menor(c)), daBarra = true) }
            d > v && t >= b.sobeEm && pendentes.isEmpty() && vista.podeEscolher(c) && vista.estado!!.canais[c].puxa && t - estadoEm < FRESCO_MS -> {
                val novo = minOf(d, if (v < MINIMA) MINIMA else v + PASSO)
                b.sobeEm = t + (novo - v) * SOBE_MS_POR_CENTESIMO; b.andou = t; vez = c
                corrente(c, novo, daBarra = true)
            }
            t - b.andou >= DESISTE_MS -> esquece(c)             /* escolhido há muito tempo: não surpreende ninguém na próxima contração */
        }
    }
    /** Há uma descida que o aparelho ainda não confirmou. Na dúvida entre o que ele tem e o que vai ter, vale o maior: repetir uma descida não faz mal. */
    private fun baixando(c: Int): Boolean { val d = vista.destino[c]; return d != null && d < pedidas(c).max() }
    private fun querDescer(c: Int): Boolean { val d = vista.destino[c]; return d != null && d < pedidas(c, ::noCaminho).min() && vista.podeBaixar(c) }
    /** Arrastando para baixo sai uma ordem por canal a cada tanto e, somando os canais, duas no caminho: num rádio lento, uma fila atrasaria a última e os sinais de vida. A vez é de quem espera há mais tempo. */
    private fun vezDeDescer(c: Int): Boolean {
        val eu = barras[c].desceEm; val daBarra = pendentes.values.filter { it.daBarra }
        val indo = daBarra.count(::noCaminho)
        return agora() >= eu && (indo == 0 || indo == 1 && daBarra.size < 3) && (0 until CANAIS).none { it != c && barras[it].desceEm < eu && querDescer(it) }
    }

    /** Uma ordem de corrente não valeu, quase sempre porque o aparelho já tem menos do que a tela mostra, e o próximo ESTADO conta por quê.
        Verdadeiro: não há o que avisar, porque ninguém tocou em "+". */
    private fun naoValeu(p: Pendente, r: Resultado, solto: Boolean): Boolean {
        val c = p.canal
        when (r) {
            /* a contração acabou, ou faltou tensão, e ele baixou sozinho. Uma descida já escolhida continua valendo e sai na vez dela */
            Resultado.SEM_CONTRACAO, Resultado.PASSO, Resultado.SATURADO -> {
                if (p.valor < vista.corrente[c]) mostra(c, p.valor)
                if (r != Resultado.SEM_CONTRACAO) { acabaSubida(c); limite(c); return true }      /* nenhum passo daqui passa de 2 mA: se este passou, o aparelho já tinha baixado sozinho */
                barras[c].sobeEm = agora() + PROXIMO_ESTADO_MS
                if (barras[c].paraBaixo) barras[c].soDesce = true      /* ele já tem menos do que a pessoa escolheu ao baixar: este arrasto não sobe */
            }
            else -> if (solto) { mostra(c, 0); esquece(c) } else acabaSubida(c)      /* solto: o canal já estava em zero, e o aparelho não o religou */
        }
        return p.desce || solto || p.daBarra && r in listOf(Resultado.SEM_CONTRACAO, Resultado.ESTADO, Resultado.TRAVADO)
    }
    /** Nada mais sobe. Com a barra na mão o arrasto continua valendo, só para baixo. */
    private fun acabaSubida(c: Int) { barras[c].soDesce = true; if (vista.subindo(c)) poe(c, null); if (!barras[c].naMao && vista.destino[c] == null) anota(c) }
    /** Um limite de tensão, um aviso: conta quem chegar primeiro, a resposta de uma ordem ou o ESTADO. */
    private fun limite(c: Int) { if (!barras[c].avisado && vista.estado?.canais?.get(c)?.saturado == false) { barras[c].avisado = true; avisa(Evento.Saturou(c)) } }
    private fun mostra(c: Int, valor: Int) { barras[c].cheia = valor; vista = vista.copy(corrente = vista.corrente.mapIndexed { i, v -> if (i == c) valor else v }) }

    /** A corrente fica onde está, e a barra volta para ela. */
    private fun esquece(c: Int) { barras[c].naMao = false; if (vista.destino[c] != null) poe(c, null); anota(c) }
    private fun esqueceTudo() { soltando = false; toque = -1; for (c in 0 until CANAIS) esquece(c) }
    /** Um arrasto vira um acontecimento só, com o valor em que a corrente parou. */
    private fun anota(c: Int) { val v = barras[c].porAnotar; if (v >= 0) { barras[c].porAnotar = -1; barras[c].cheia = v; avisa(Evento.Corrente(c, v)) } }

    /* ---- por dentro ---- */

    private fun ordem(o: Ordem, tipo: Int, d: ByteArray = ByteArray(0), canal: Int = 0, valor: Int = 0, daBarra: Boolean = false): Boolean {
        if (sessao == null) return false
        pendentes[conta + 1] = Pendente(o, agora(), canal, valor, daBarra, desce = valor < vista.corrente[canal])      /* antes de enviar: a resposta pode vir dentro do envio */
        espera()
        manda(tipo, d)
        return true
    }

    /** "Contrair" vem primeiro: com um "−" mandado logo depois dele, ele ainda não vale de novo, e "Soltar" continua valendo. */
    private fun espera() { vista = vista.copy(esperando = if (toque >= 0 || aceita == Ordem.CONTRAIR || pendentes.values.any { it.ordem == Ordem.CONTRAIR }) Ordem.CONTRAIR else pendentes.values.lastOrNull { !it.daBarra }?.ordem ?: aceita) }

    /** Toda mensagem, menos PARAR, cita a última ouvida do aparelho: assim ele sabe a idade máxima dela.
        CORRENTE cita o último ESTADO: uma RESPOSTA que chega depois de um ESTADO perdido não prova que esta tela já sabe que o eletrodo soltou. */
    private fun manda(tipo: Int, d: ByteArray = ByteArray(0), urgente: Boolean = false) {
        val k = sessao ?: return
        envia(Linha.escreve(Quadro.monta(k, SENTIDO_APP, tipo, ++conta, if (tipo == Tipo.PARAR) d else le32(if (tipo == Tipo.CORRENTE) doEstado else doAparelho) + d)), urgente)
    }

    private fun mandaParar() { paradaEnvio = agora(); manda(Tipo.PARAR, urgente = true) }

    private fun parada(p: Parada) { if (vista.parada != p) { vista = vista.copy(parada = p); avisa(Evento.ParadaMudou(p)) } }

    private fun ola() {
        val s = sorteia(8)
        sorteado = s; proposta = null; olaEm = agora()
        envia(Linha.escreve(Quadro.monta(chave.segredo, SENTIDO_APP, Tipo.OLA, 0, celular + s)), true)
    }

    /** A sessão acabou sem despedida. O aparelho para sozinho; o app não sabe mais o estado dele. */
    private fun perde() {
        val tinha = sessao != null
        val parando = vista.parada.pedindo
        val emUso = !vista.conferindo && (energizadoAntes || vista.incerto || pendentes.values.any { it.ordem.liga })     /* parada já confirmada: não é queda em uso */
        val incerto = if (tinha) emUso || parando else vista.incerto
        esqueceTudo()
        sessao?.fill(0)
        sessao = null; proposta = null; sorteado = null; entrou = false
        pendentes.clear(); armarDepois = null; aceita = null
        leitor.limpa()
        val programa = vista.emVigor
        vista = vista.copy(atual = false, incerto = incerto, conferindo = false, esperando = null, emVigor = null, corrente = List(CANAIS) { 0 })
        if (!tinha) return
        if (parando) parada(Parada.SEM_CONFIRMACAO)
        avisa(Evento.Caiu(emUso))
        contou(programa)
    }

    private fun quadro(q: Quadro) {
        val k = sessao
        when (q.tipo) {
            Tipo.DESAFIO -> if (k == null) desafio(q)
            Tipo.RECUSA -> if (k == null && q.dados.size == 1) {
                val r = Recusa.de(q.dados.u8(0))
                /* sem chave gravada o aparelho não tem como assinar; as outras só valem assinadas */
                if ((r == Recusa.SEM_CHAVE || q.confere(chave.segredo, SENTIDO_APARELHO)) && vista.recusa != r) { vista = vista.copy(recusa = r); avisa(Evento.Recusou(r)) }
            }
            Tipo.RESPOSTA, Tipo.ESTADO -> {
                val c = k ?: proposta ?: return
                if (!q.confere(c, SENTIDO_APARELHO) || q.conta <= doAparelho) return
                if (k == null) {
                    if (q.tipo != Tipo.RESPOSTA || q.dados.size != 10 || q.dados.u8(0) != Tipo.CONFIRMA || q.dados.u8(1) != 0) return
                    sessao = c; proposta = null; vivoEm = agora()
                    vista = vista.copy(ligacao = Ligacao.CONECTADA, recusa = null)
                }
                doAparelho = q.conta; ouvido = agora()
                if (q.tipo == Tipo.ESTADO) Estado.le(q.dados)?.let { doEstado = q.conta; estado(it) } else if (k != null && q.dados.size == 10) resposta(q.dados)
                contraiJa()
            }
        }
    }

    private fun desafio(q: Quadro) {
        val s = sorteado ?: return
        if (q.dados.size != 24 || !q.confere(chave.segredo, SENTIDO_APARELHO)) return
        if (!iguais(q.dados.copyOfRange(16, 24), s) || !iguais(q.dados.copyOfRange(0, 8), chave.id)) return
        val nova = cmac(chave.segredo, byteArrayOf('S'.code.toByte()) + celular + s + q.dados.copyOfRange(8, 16))
        sorteado = null                                         /* um desafio por OLÁ */
        proposta = nova; conta = 1; doAparelho = 0; doEstado = 0
        envia(Linha.escreve(Quadro.monta(nova, SENTIDO_APP, Tipo.CONFIRMA, 1)), true)
    }

    private fun resposta(d: ByteArray) {
        val tipo = d.u8(0); val r = Resultado.de(d.u8(1)); val qual = d.u32(2); val extra = d.u32(6)
        if (tipo == Tipo.PARAR) { if (vista.parada.pedindo && qual >= paradaConta && r == Resultado.FEITO) { vista = vista.copy(conferindo = true); parou() }; return }
        val p = pendentes.remove(qual) ?: return                /* VIVO recusado: o problema aparece pelo silêncio */
        demora = maxOf(agora() - p.quando, demora * 7 / 8)
        if (p.ordem == Ordem.CORRENTE || p.ordem == Ordem.SOLTAR) pendentes.entries.removeAll { it.key < qual && it.value.ordem == p.ordem && it.value.canal == p.canal }      /* perdeu-se a ordem anterior, ou só a resposta dela: esta já diz como o canal ficou */
        /* o aparelho já tinha baixado sozinho por falta de tensão, e a tela ainda não sabia: este arrasto não sobe mais. Uma ordem aceita apagou o aviso lá, e nenhum ESTADO vai trazê-lo */
        if (p.ordem == Ordem.CORRENTE && (r == Resultado.PASSO || r.ok && extra and 1L != 0L) && vista.estado?.canais?.get(p.canal)?.saturado == false) { barras[p.canal].soDesce = true; limite(p.canal) }
        if (p.ordem == Ordem.SOLTAR) { if (r.ok || r == Resultado.ESTADO || r == Resultado.TRAVADO) soltando = false; espera(); return }      /* recusado porque a sessão acabou: o ESTADO já conta */
        if (!r.ok) {
            if (p.ordem == Ordem.CORRENTE && naoValeu(p, r, solto = r == Resultado.ESTADO && extra and 2L != 0L)) { espera(); return }
            if (p.ordem == Ordem.PROGRAMA) armarDepois = null
            if (p.ordem == Ordem.PROGRAMA || p.ordem == Ordem.ARMAR) vista = vista.copy(emVigor = null)
            espera()
            /* só PROGRAMA fora da faixa diz campo e canal; em CORRENTE o canal é o do pedido */
            val faixa = p.ordem == Ordem.PROGRAMA && r == Resultado.FAIXA
            avisa(Evento.Negada(p.ordem, r, if (faixa) (extra and 0xFF).toInt() else 0, if (p.ordem == Ordem.CORRENTE) p.canal else if (faixa) (extra shr 8 and 0xFF).toInt().takeIf { it < CANAIS } else null))
            return
        }
        if (p.ordem == Ordem.CORRENTE) {
            val mudou = vista.corrente[p.canal] != p.valor      /* uma descida repetida que chega duas vezes conta uma */
            mostra(p.canal, p.valor)
            if (barras[p.canal].soDesce && vista.subindo(p.canal)) acabaSubida(p.canal)      /* o dedo já tinha voltado para cima */
            if (!p.daBarra) { barras[p.canal].porAnotar = -1; avisa(Evento.Corrente(p.canal, p.valor)) } else if (mudou) barras[p.canal].porAnotar = p.valor
        }
        if (p.ordem == Ordem.CONTRAIR) contraiu(qual, p.canal)
        if (p.ordem == Ordem.TESTAR || p.ordem == Ordem.ARMAR) energizadoAntes = true     /* já pode haver energia, mesmo que o próximo ESTADO mostre parado */
        if (p.ordem == Ordem.TESTAR || p.ordem == Ordem.ARMAR || p.ordem == Ordem.INICIAR || p.ordem == Ordem.RECONHECER || p.ordem == Ordem.CONTRAIR) aceita = p.ordem
        val dados = armarDepois
        if (p.ordem == Ordem.PROGRAMA && dados != null) {
            armarDepois = null
            val resumo = crc16(dados)
            if (extra == resumo.toLong()) ordem(Ordem.ARMAR, Tipo.ARMAR, le16(resumo))
            else { vista = vista.copy(emVigor = null); avisa(Evento.Negada(Ordem.PROGRAMA, Resultado.FALTA_PROGRAMA, 0, null)) }
        }
        espera()
    }

    /** O aparelho aceitou a contração deste botão, pedida na ordem [qual]. Ela também soltou os outros canais. */
    private fun contraiu(qual: Long, b: Int) { if (qual > soltouNa) soltando = false; vista = vista.copy(contracoes = vista.contracoes.mapIndexed { i, v -> if (i == b) v + 1 else v }) }

    /** Fecha a conta da sessão por toque, uma vez só. */
    private fun contou(programa: Ajustes?) {
        val vezes = vista.contracoes
        if (programa == null || vezes.sum() == 0) return
        vista = vista.copy(contracoes = List(CANAIS) { 0 })
        avisa(Evento.Contracoes(programa, vezes))
    }

    private fun estado(e: Estado) {
        estadoEm = agora()
        val antes = vista.estado; val tinha = vista.corrente
        val programa = vista.emVigor
        val energia = e.fase.energizada
        if (e.fase != Fase.ATIVO) { toque = -1; soltando = false }
        /* o aparelho montou este ESTADO depois de todas as ordens até [Estado.ultimoContador]: as que mudam a corrente já estão nele, e não faz falta a resposta que se perdeu */
        val contadas = pendentes.filter { it.key <= e.ultimoContador && (it.value.ordem == Ordem.CORRENTE || it.value.ordem == Ordem.SOLTAR) }
        pendentes.keys -= contadas.keys
        /* uma contração também: antes do toque o canal estava descansado, e agora falta tempo para a próxima */
        val contraindo = pendentes.filter { (k, p) -> p.ordem == Ordem.CONTRAIR && k <= e.ultimoContador && e.fase == Fase.ATIVO && programa?.botoes?.getOrNull(p.canal)?.all { e.canais[it].faltaS > 0 } == true }
        pendentes.keys -= contraindo.keys; for ((k, p) in contraindo) contraiu(k, p.canal)
        /* e a fase nova responde pela ordem que a pediu */
        pendentes.values.removeAll { when (it.ordem) { Ordem.TESTAR -> e.fase == Fase.TESTE; Ordem.ARMAR -> e.fase == Fase.ARMANDO || e.fase == Fase.ARMADO; Ordem.INICIAR -> e.fase.emSessao; Ordem.RECONHECER -> e.fase == Fase.ESPERA; else -> false } }
        vista = vista.copy(estado = e, atual = true, incerto = false, conferindo = false, corrente = if (e.fase.emSessao) e.canais.map { it.escolhida } else List(CANAIS) { 0 })
        aceita = null; espera()
        val baixou = (0 until CANAIS).filter { c -> canal(c, antes?.canais?.get(c), e, tinha[c], contadas.values.any { it.ordem == Ordem.CORRENTE && it.canal == c && it.valor == e.canais[c].escolhida }) }
        if (contadas.values.any { it.ordem == Ordem.SOLTAR } && (0 until CANAIS).none { vista.contraindo(it) && (e.canais[it].puxa || !e.canais[it].noTempoLigado) }) soltando = false
        if (!entrou) { entrou = true; avisa(Evento.Conectou) }
        when (vista.parada) {
            Parada.PEDINDO, Parada.DEMORANDO -> if (!energia && e.ultimoContador >= paradaConta) parou()
            Parada.NAO_CHEGOU, Parada.SEM_CONFIRMACAO -> if (energia) parar() else parou()   /* só agora dá para cumprir ou confirmar a parada pedida */
            Parada.NENHUMA -> {}
        }
        if (faseAntes != e.fase) avisa(Evento.Mudou(faseAntes, e))
        if (!energia && pendentes.values.none { it.ordem == Ordem.PROGRAMA || it.ordem == Ordem.ARMAR }) vista = vista.copy(emVigor = null)
        if (energizadoAntes && !energia) avisa(Evento.Parou(e))
        if (!e.fase.emSessao && faseAntes?.emSessao == true) contou(programa)
        if (e.fase.emSessao && antes != null) for (c in 0 until CANAIS) {
            if (e.canais[c].solto && !antes.canais[c].solto) avisa(Evento.Soltou(c))
            if (e.canais[c].saturado && !antes.canais[c].saturado && !barras[c].avisado) avisa(Evento.Saturou(c))
            barras[c].avisado = false
            if (c in baixou) avisa(Evento.Ficou(c, e.canais[c].escolhida))
        }
        energizadoAntes = energia
        faseAntes = e.fase
    }

    /** O que um ESTADO novo muda na barra e no registro de um canal. [valeu]: ele responde por uma ordem que pediu a corrente que está nele. Sem isso, uma corrente maior é de um passo que o app já dava por perdido.
        Verdadeiro: por toque, a contração acabou no meio da subida, e o aparelho guardou menos do que está no registro. Só se sabe quanto quando a rampa de descida acaba. */
    private fun canal(c: Int, antes: CanalEstado?, e: Estado, tinha: Int, valeu: Boolean): Boolean {
        val b = barras[c]; val k = e.canais[c]; val tem = k.escolhida
        if (!e.fase.emSessao || k.solto && antes?.solto != true) { esquece(c); b.cheia = 0; return false }
        if (tem != tinha && (valeu || tem > tinha || tem == vista.destino[c])) { b.porAnotar = tem; b.cheia = tem }
        else if (b.porAnotar >= 0 && pedidas(c).size == 1) b.porAnotar = tem      /* sem ordem no caminho, a corrente que ficou é a deste ESTADO */
        if (k.saturado && antes?.saturado != true) b.soDesce = true
        if (vista.subindo(c) && (b.soDesce || b.paraBaixo || !vista.podeEscolher(c))) acabaSubida(c)      /* [paraBaixo]: a contração acabou antes, e o aparelho guardou menos do que a pessoa escolheu ao baixar */
        if (k.puxa || k.saturado) b.cheia = tem                  /* da queda por falta de tensão a pessoa já é avisada */
        val ficou = e.porToque && !k.noTempoLigado && b.porAnotar < 0 && vista.destino[c] == null && tem <= b.cheia - ANOTA_MIN
        if (ficou) b.cheia = tem
        return ficou
    }

    private fun parou() { parada(Parada.NENHUMA); vivoEm = agora(); manda(Tipo.VIVO) }

    companion object {
        const val PASSO = 50                                    /* 0,5 mA por toque */
        const val MINIMA = 100                                  /* abaixo de 1 mA o aparelho não solta pulso */
        const val PERCEBE_SOLTO = 700                           /* abaixo de 7 mA ele não percebe um eletrodo solto */
        const val CALIBRA_MAX = 150
        private const val OLA_MS = 2000L
        private const val VIVO_MS = 400L
        private const val VELHO_MS = 1000L
        private const val FRESCO_MS = 600L                      /* com dois ESTADO perdidos em seguida a subida espera: a contração pode ter acabado */
        private const val SILENCIO_MS = 1800L
        private const val PARAR_MS = 300L
        private const val DEMORA_MS = 1000L
        private const val RESPOSTA_MS = 1000L
        private const val PERDIDA_MS = 300L                     /* no rádio mais rápido, daí em diante uma descida sem resposta vai de novo */
        private const val ANOTA_MIN = 10                        /* 0,1 mA */
        private const val SOBE_MS_POR_CENTESIMO = 2L            /* o aparelho aplica 5 mA por segundo: SUBIDA_UA_POR_MS, em ajustes.h */
        private const val DESCE_MS = 100L                       /* arrastando para baixo, uma ordem a cada tanto e a última sempre */
        private const val PROXIMO_ESTADO_MS = 300L
        private const val DESISTE_MS = 120_000L
    }
}
