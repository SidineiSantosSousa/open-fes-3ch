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
    TESTAR, PROGRAMA, ARMAR, INICIAR, CORRENTE, RECONHECER, CALIBRAR, CONTRAIR, SOLTAR,
    /** Daqui em diante, só com leitor de músculo. */ ENSINAR, EXPERIMENTAR, ESCUTAR, CANCELAR;
    /** Põe energia nas ilhas. */ val liga get() = this == TESTAR || this == ARMAR
    /** Pede uma [Janela]. */ val abre get() = this == ENSINAR || this == EXPERIMENTAR || this == ESCUTAR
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
    /** Por esforço: a corrente ainda ia subir até o ponto da barra, e a subida acabou no toque que abriu a [Janela]. */
    data object ParouDeSubir : Evento
    /** Fim de uma sessão por toque: quantas contrações de cada botão de [ajustes]. */
    data class Contracoes(val ajustes: Ajustes, val vezes: List<Int>) : Evento
    data class Negada(val ordem: Ordem, val resultado: Resultado, val campo: Int, val canal: Int?) : Evento
    data class SemResposta(val ordem: Ordem) : Evento
    data class ParadaMudou(val parada: Parada) : Evento
    data class Armando(val ajustes: Ajustes) : Evento
    /** Acabou uma [Janela]. Cada pedido aceito por [Controle.ensinar], [Controle.experimentar] ou [Controle.escutar] acaba uma vez só: aqui, em [Negada] ou em [SemResposta]. */
    data class Acabou(val como: Desfecho) : Evento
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
    /** Por toque: contrações desta sessão, por botão, começadas pelo toque ou pelo esforço. */
    val contracoes: List<Int> = List(CANAIS) { 0 },
    /* daqui em diante, só com leitor de músculo: ver [temLeitor] */
    /** A pessoa escolheu começar as contrações pelo esforço. Toda sessão começa em falso, e volta a falso com qualquer parada, queda ou fim. */
    val porEsforco: Boolean = false,
    /** O que foi pedido ao leitor e ainda não acabou. */
    val janela: Janela? = null,
    /** O que o aparelho disse da [janela] há menos de 1 s. Nulo com ela aberta: a tela diz "Espere". */
    val leitura: Leitura? = null,
    /** Como acabou a última [janela]. Sai quando a pessoa pede outra coisa ou o aparelho muda de estado. */
    val desfecho: Desfecho? = null,
    /** Um pedido que o app deu por perdido ainda pode abrir uma janela no aparelho. O app já mandou fechar, e isto dura menos de 1 s. */
    val sobra: Boolean = false,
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
    val podeIniciar get() = livre && fase == Fase.ARMADO && !lendo
    val podeReconhecer get() = livre && fase == Fase.FALHA
    /** Parar está disponível sempre que há, ou pode haver, energia nas saídas. */
    val podeParar get() = parada != Parada.NENHUMA || incerto || energiaNoUltimo || esperando == Ordem.ARMAR || esperando == Ordem.PROGRAMA || esperando == Ordem.TESTAR
    fun podeBaixar(c: Int) = ouve && fase?.emSessao == true && (corrente[c] > 0 || esperando == Ordem.CORRENTE || destino[c] != null)
    /** Por toque, a corrente só sobe durante a contração: a pessoa sente cada passo. */
    fun podeSubir(c: Int) = podeEscolher(c) && livre && ponto(c) < emVigor!!.tetoCorrente && (!emVigor.porToque || estado!!.canais[c].puxa)

    /** Na barra, vale escolher um ponto mais alto mesmo em repouso: a corrente espera a próxima contração para subir. Com a janela do esforço aberta, não: ele nunca muda a corrente. */
    fun podeEscolher(c: Int) = ouve && fase == Fase.ATIVO && emVigor != null && emVigor.canais[c].ativo && !estado!!.canais[c].saturado && !escutando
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
    fun podeContrair(b: Int) = ouve && (esperando == null || esperando == Ordem.CORRENTE) && fase == Fase.ATIVO && emVigor?.botoes?.getOrNull(b) != null && faltaBotao(b) == 0 && !lendo
    /** Soltar é menos corrente: vale mesmo com outra ordem no caminho. */
    val podeSoltar get() = ouve && fase == Fase.ATIVO && emVigor?.porToque == true &&
        (esperando == Ordem.CONTRAIR || (0 until CANAIS).any(::contraindo))

    /** Esta placa lê o sinal do músculo. Falso: nada do que vem abaixo existe para a pessoa. */
    val temLeitor get() = estado?.leitor == true
    /** O leitor aceita um pedido por vez, e com ele aberto não sai choque. */
    private val lendo get() = janela != null || sobra
    /** Está aberta uma janela que pode soltar uma contração. */
    val escutando get() = janela?.pedido == Pedido.ESCUTAR
    /** Aprender, ou experimentar sem choque, o movimento deste botão: só armado, antes de iniciar. */
    fun podeEnsinar(b: Int) = livre && fase == Fase.ARMADO && temLeitor && !lendo && emVigor?.botoes?.getOrNull(b) != null
    /** Mostrar a escolha entre toque e esforço. */
    val podeEscolherEsforco get() = ouve && fase == Fase.ATIVO && temLeitor && emVigor?.porToque == true
    /** Abrir uma janela de escuta para este botão. Ao contrário do toque, ela espera os outros canais acabarem. */
    fun podeEscutar(b: Int) = porEsforco && temLeitor && podeContrair(b) && todosSoltos
    /** Por toque: com certeza nenhum canal contrai nem vai contrair. [CanalEstado.faltaS] vem arredondado para cima e para em 255: na dúvida a contração ainda não acabou, e a espera a mais não passa de 1 s. */
    val todosSoltos: Boolean get() {
        val a = emVigor?.takeIf { it.porToque && fase == Fase.ATIVO } ?: return false
        return estado!!.canais.zip(a.canais).none { (e, k) -> e.noTempoLigado || k.ativo && e.faltaS * 10 > minOf(FALTA_CERTA_S * 10, a.ciclo!! - k.inicio - a.ligado!!) }
    }
    /** A contração que sai neste botão, ou está para sair, foi o esforço que começou, e não um toque. */
    fun peloEsforco(b: Int) = desfecho?.let { it.contraiu && it.janela.botao == b } == true && (esperando == Ordem.CONTRAIR || emVigor?.botoes?.getOrNull(b)?.any(::contraindo) == true)
    /** Desistir da [janela], em qualquer fase dela. */
    val podeCancelar get() = ouve && janela != null && !janela.fechando
    /** A ordem do momento, em letra grande. Nulo: não há nada aberto. Os segundos estão em [Leitura.segundos]. */
    val ordemDaVez: String? get() = janela?.let { leitura?.ordem ?: "Espere" }
    /** O maior nível, neste momento, entre os canais lidos. Nulo: ainda não dá para dizer. */
    val nivel: Int? get() = janela?.canais?.mapNotNull { leitura?.canais?.get(it)?.nivel }?.maxOrNull()
    /** Quanto encher da barra do sinal, de 0 a 1. Escutando, o ponto de disparo fica sempre no meio dela. Aprendendo, a escala cresce com o maior sinal já visto. */
    val barra: Float get() {
        val fim = janela?.let { if (it.pedido == Pedido.APRENDER) maxOf(BARRA_MIN, it.maior * 5 / 4) else 2 * it.gatilho } ?: return 0f
        return if (fim > 0) ((nivel ?: 0).toFloat() / fim).coerceIn(0f, 1f) else 0f
    }
    private companion object { const val BARRA_MIN = 200 /* 20 µV */; const val FALTA_CERTA_S = 254 /* com 255 podem faltar mais */ }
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

    private class Pendente(val ordem: Ordem, val quando: Long, val canal: Int, val valor: Int, /** Mandada pelo app, atrás do ponto da barra ou para repetir, e não por um toque. */ val daBarra: Boolean, /** Pedia menos do que a tela mostrava. */ val desce: Boolean, /** Saiu com o canal marcado como solto. */ val solto: Boolean)
    /** [naMao]: a pessoa está arrastando. [soDesce]: nada mais sobe até ela pegar a barra de novo; uma descida já escolhida continua indo. [desceEm] e [sobeEm]: quando pode sair a próxima ordem de cada lado.
        [andou]: último sinal de que o ponto ainda interessa. [porAnotar]: corrente aceita que ainda não virou [Evento.Corrente], ou -1. [cheia]: por toque, a corrente que o canal tinha na contração, ou a última que foi para o registro.
        [paraBaixo]: o ponto foi escolhido para baixar, e por isso nunca faz a corrente subir. [avisado]: a resposta de uma ordem já contou o limite de tensão, e o ESTADO que vem não avisa de novo. */
    private class Barra { var naMao = false; var soDesce = false; var desceEm = 0L; var sobeEm = 0L; var andou = 0L; var porAnotar = -1; var cheia = 0; var paraBaixo = false; var avisado = false }
    /** Por botão: as janelas seguidas que acabaram pelo tempo com o mesmo [ponto]. O de outra pessoa é outro. [chegou]: em alguma o sinal foi até ele. */
    private class Seguidas { var ponto: Ponto? = null; var vezes = 0; var chegou = false
        fun zera(p: Ponto?) { ponto = p; vezes = 0; chegou = false }
    }

    private val leitor = Linha.Leitor(::quadro)
    private var ligado = false
    private var sorteado: ByteArray? = null                     /* do último OLÁ */
    private var proposta: ByteArray? = null                     /* chave de sessão à espera da resposta a CONFIRMA */
    private var sessao: ByteArray? = null
    private var conta = 0L
    private var ultima = 0L                                     /* contador da última mensagem ouvida: uma repetida não passa */
    private var faltaram = 0L                                   /* mensagens do aparelho que se perderam desde o último ESTADO: o contador dele pulou */
    private var doAparelho = 0L                                 /* o mesmo, sem contar LEITURA: é o que as ordens citam */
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
    private var escuta: ByteArray? = null                       /* o [toque] pede uma janela de escuta, com estes dados, e não uma contração */
    private var abriuCom = 0L                                   /* conta da ordem que pediu a janela */
    private var aberta = false                                  /* o aparelho já disse que a abriu */
    private var fechar = false                                  /* há, ou pode haver, uma janela a fechar no aparelho: a ordem vai de novo até ele confirmar */
    private var fechouCom = 0L                                  /* conta da primeira ordem de fechar, ou 0 */
    private var fechouEm = 0L                                   /* quando saiu a última */
    private var apagouEm = 0L                                   /* um ESTADO já disse que ela acabou, e falta a LEITURA que diz como */
    private var leituraEm = 0L
    private var atrasou = false                                 /* a janela está fechando por falta de notícia, e não a pedido da pessoa */
    private val seguidas = List(CANAIS) { Seguidas() }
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
        if (vista.leitura != null && t - leituraEm >= VELHO_MS) vista = vista.copy(leitura = null)
        if (vista.atual && t - estadoEm >= VELHO_MS) {
            val esperava = if (toque >= 0) doToque else null
            largaToque(); if (vista.escutando && !vista.janela!!.fechando) atrasou = true
            paraDeSubir(); vista = vista.copy(atual = false)
            if (esperava != null) { caladoEm = t; avisa(Evento.SemResposta(esperava)) }
        }
        if (vista.parada.pedindo) {                             /* calado de propósito: mesmo sem ouvir o PARAR, o aparelho para em 1,5 s */
            if (t - paradaEnvio >= PARAR_MS) mandaParar()
            if (t - paradaEm >= DEMORA_MS) parada(Parada.DEMORANDO)
            return
        }
        val perdidas = pendentes.filterValues { t - it.quando >= RESPOSTA_MS && (t - estadoEm < FRESCO_MS || it.ordem != Ordem.CONTRAIR && !it.ordem.abre) }      /* sem notícia nova não se sabe se o toque valeu: quem diz é o próximo ESTADO */
        pendentes.keys -= perdidas.keys                         /* não se sabe o que o aparelho ouviu: nada mais sobe. Uma descida continua tentando */
        if (perdidas.isNotEmpty()) for (c in 0 until CANAIS) acabaSubida(c)
        for (v in perdidas.values) {
            if (v.ordem == Ordem.PROGRAMA) armarDepois = null
            if (v.ordem.liga) vista = vista.copy(incerto = true)
            val calada = v.ordem.abre && !perdeJanela() || v.ordem == Ordem.CANCELAR && vista.janela == null
            espera()
            if (!calada && (!v.daBarra || t - caladoEm >= RESPOSTA_MS)) { caladoEm = t; avisa(Evento.SemResposta(v.ordem)) }      /* de um furo só no rádio, um aviso só */
        }
        if (t - vivoEm >= VIVO_MS) { vivoEm = t; manda(Tipo.VIVO) }
        /* "Soltar" que se perdeu no rádio vai de novo, enquanto houver o que soltar. Uma contração pedida depois dele também solta os outros canais: só se ela se perder ele volta a ir */
        if (soltando && toque < 0 && vista.podeSoltar && pendentes.values.none { it.ordem == Ordem.CONTRAIR || it.ordem == Ordem.SOLTAR && noCaminho(it) }) ordem(Ordem.SOLTAR, Tipo.DISPARAR, byteArrayOf(0), daBarra = true)
        if (apagouEm > 0 && t - apagouEm >= RESULTADO_MS) termina(Fim.DESCONHECIDO)
        if (fechar && t - fechouEm >= PERDIDA_MS && pendentes.values.none { it.ordem == Ordem.CANCELAR && noCaminho(it) }) mandaFechar(daBarra = true)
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
        armarDepois = d; for (s in seguidas) s.zera(null)
        vista = vista.copy(emVigor = a, contracoes = List(CANAIS) { 0 }, desfecho = null)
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
        vista = vista.copy(desfecho = null)
        toca(b)
        return true
    }
    private fun toca(b: Int) { toque = b; toqueEm = agora(); tetos = List(CANAIS, vista::ponto); contraiJa() }
    /** Manda o toque quando o aparelho já confirmou as descidas destes canais até onde a barra estava na hora do toque: a contração não começa acima disso, e a outra mão pode continuar baixando. Sem confirmação, a contração não vem.
        Por esforço é igual, com uma janela de escuta no lugar da contração. */
    private fun contraiJa() {
        if (toque < 0) return
        val b = toque; val canais = vista.emVigor!!.botoes[b]
        if (canais.none { baixando(it) && pedidas(it).max() > tetos[it] }) {
            val d = escuta; toque = -1; escuta = null
            if (d == null) ordem(Ordem.CONTRAIR, Tipo.DISPARAR, byteArrayOf(bits(canais)), b) else ordem(Ordem.ESCUTAR, Tipo.ESCUTAR, d, b)
        }
        else if (agora() - toqueEm < RESPOSTA_MS) espera()
        else { val o = doToque; largaToque(); espera(); avisa(Evento.SemResposta(o)) }
    }
    private val doToque get() = if (escuta == null) Ordem.CONTRAIR else Ordem.ESCUTAR
    /** O toque não vale mais, e nada foi mandado. */
    private fun largaToque() { toque = -1; if (escuta != null) { escuta = null; vista = vista.copy(janela = null) } }
    private fun bits(canais: List<Int>) = canais.sumOf { 1 shl it }.toByte()
    /** Acaba a contração antes da hora, com a rampa de descida. */
    fun solta(): Boolean { if (!vista.podeSoltar) return false; paraDeSubir(); soltando = true; soltouNa = conta; return ordem(Ordem.SOLTAR, Tipo.DISPARAR, byteArrayOf(0)) }

    /* ---- o leitor de músculo: um pedido da pessoa abre uma janela, que solta no máximo uma contração. Nada aqui abre outra ---- */

    /** Aprende o sinal do movimento deste botão, com descanso e esforço guiados e sem choque nenhum. O que foi aprendido vem em [Evento.Acabou]: ver [Desfecho.ponto]. */
    fun ensinar(b: Int): Boolean {
        if (!vista.podeEnsinar(b)) return false
        val canais = vista.emVigor!!.botoes[b]
        abre(Janela(Pedido.APRENDER, b, canais))
        return ordem(Ordem.ENSINAR, Tipo.ENSINAR, byteArrayOf(bits(canais)), b)
    }

    /** Uma janela igual à da sessão, sem choque: só diz se o esforço bastou. */
    fun experimentar(b: Int, p: Ponto, segundos: Int = Ponto.JANELA_PADRAO): Boolean {
        if (!vista.podeEnsinar(b) || !cabe(b, p, segundos)) return false
        if (seguidas[b].ponto != p) seguidas[b].zera(p)
        abre(Janela(Pedido.EXPERIMENTAR, b, listOf(p.canal), p.gatilho))
        return ordem(Ordem.EXPERIMENTAR, Tipo.ESCUTAR, pedido(emptyList(), p, segundos), b)
    }

    /** Escolhe entre o toque e o esforço. Voltar ao toque vale sempre, e fecha a janela aberta. */
    fun porEsforco(sim: Boolean): Boolean {
        if (sim && !vista.podeEscolherEsforco) return false
        if (!sim && vista.escutando) fechaJanela()
        vista = vista.copy(porEsforco = sim)
        return true
    }

    /** Por esforço: abre uma janela para o movimento deste botão. O esforço que passar do ponto solta uma contração, com a corrente que já está pedida: uma subida da barra ainda pendente acaba aqui. */
    fun escutar(b: Int, p: Ponto, segundos: Int = Ponto.JANELA_PADRAO): Boolean {
        if (!vista.podeEscutar(b) || !cabe(b, p, segundos)) return false
        if (seguidas[b].ponto != p) seguidas[b].zera(p)
        val subia = (0 until CANAIS).any(vista::subindo)
        for (c in 0 until CANAIS) acabaSubida(c)
        abre(Janela(Pedido.ESCUTAR, b, listOf(p.canal), p.gatilho))
        escuta = pedido(vista.emVigor!!.botoes[b], p, segundos)
        toca(b)
        if (subia) avisa(Evento.ParouDeSubir)
        return true
    }

    /** Desiste do que foi pedido ao leitor, em qualquer fase. */
    fun cancelar(): Boolean { if (!vista.podeCancelar) return false; fechaJanela(); return true }

    private fun cabe(b: Int, p: Ponto, segundos: Int) = p.vale && p.canal in vista.emVigor!!.botoes[b] && segundos in JANELA_MIN_S..JANELA_MAX_S
    /** Dados de ESCUTAR. Sem canais a contrair, é a prova sem choque. */
    private fun pedido(contrai: List<Int>, p: Ponto, segundos: Int) = byteArrayOf(bits(contrai), p.canal.toByte()) + le16(p.gatilho) + segundos.toByte()
    private fun abre(j: Janela) { aberta = false; apagouEm = 0; atrasou = false; vista = vista.copy(janela = j, leitura = null, desfecho = null) }

    /** O aparelho abriu a janela pedida. */
    private fun abriu() { aberta = true; pendentes.values.removeAll { it.ordem.abre }; espera() }

    private fun fechaJanela() {
        val j = vista.janela ?: return
        if (toque >= 0) { toque = -1; termina(Fim.CANCELADA); return }      /* a ordem de abrir ainda não tinha saído */
        if (j.fechando) return
        vista = vista.copy(janela = j.copy(fechando = true), leitura = null)
        fechar = true; fechouCom = 0; mandaFechar()
    }
    private fun mandaFechar(daBarra: Boolean = false) { fechouEm = agora(); ordem(Ordem.CANCELAR, if (vista.estado?.fase == Fase.ATIVO) Tipo.DISPARAR else Tipo.ENSINAR, byteArrayOf(0), daBarra = daBarra) }

    /** O pedido de abrir ficou sem resposta. Atrasado no rádio, ele ainda pode valer, e uma janela que a pessoa não vê não pode ficar aberta: a ordem de fechar vai atrás dele. Falso: a pessoa já tinha desistido, e não falta aviso nenhum. */
    private fun perdeJanela(): Boolean {
        if (vista.janela?.fechando == true) return false
        vista = vista.copy(janela = null, leitura = null, sobra = true)
        fechar = true; fechouCom = 0
        return true
    }

    /** A janela fechou no aparelho, ou nem chegou a ser pedida. O fim conta uma vez: daqui em diante as LEITURA repetidas não acham mais o que acabar. */
    private fun termina(fim: Fim, l: Leitura? = null) {
        val j = vista.janela ?: return
        val s = seguidas[j.botao]
        if (fim == Fim.TEMPO) { s.vezes++; if (l?.chegou == true) s.chegou = true } else s.zera(s.ponto)
        val como = Desfecho(j.copy(fechando = false), fim, l, s.vezes, facil = !s.chegou && s.ponto?.maisFacil() != null, atrasou = atrasou && fim == Fim.CANCELADA)
        pendentes.values.removeAll { it.ordem.abre || it.ordem == Ordem.CANCELAR }
        escuta = null; aberta = false; fechar = false; apagouEm = 0
        vista = vista.copy(janela = null, leitura = null, desfecho = como)
        if (como.contraiu) {
            contraiu(abriuCom, j.botao)
            if (l != null) aceita = Ordem.CONTRAIR              /* a contração ainda não veio num ESTADO, como na que começa pelo toque */
            if (j.fechando) { soltando = true; soltouNa = conta }      /* a pessoa desistiu no mesmo instante: a contração solta */
        }
        espera()
        avisa(Evento.Acabou(como))
    }

    /** A LEITURA diz a fase e o resultado. Ela só acaba uma janela que o aparelho já tinha dito que abriu: até lá, o que chega ainda é a repetição do fim de outra. */
    private fun leitura(l: Leitura) {
        val j = vista.janela ?: return
        if (toque >= 0) return
        if (l.fase == FaseLeitura.PARADO) { if (aberta) termina(l.fim, l); return }
        if (!aberta) abriu()
        apagouEm = 0
        if (j.fechando) return
        leituraEm = agora()
        vista = vista.copy(leitura = l)
        vista.nivel?.let { if (it > j.maior) vista = vista.copy(janela = j.copy(maior = it)) }
    }

    /** O ESTADO diz se há janela aberta, mas não como ela acabou. */
    private fun janela(e: Estado) {
        val fechou = !e.lendo && fechouCom in 1..e.ultimoContador      /* a ordem de fechar passou por lá, e nada que saiu antes dela abre depois */
        val j = vista.janela
        if (j == null) {
            if (e.lendo && vista.parada == Parada.NENHUMA) { if (!fechar) { fechar = true; fechouCom = 0 } } else if (fechou) fechar = false
            if (vista.sobra != fechar) vista = vista.copy(sobra = fechar)
            return
        }
        if (e.fase != if (j.pedido == Pedido.ESCUTAR) Fase.ATIVO else Fase.ARMADO) { atrasou = false; termina(Fim.CANCELADA); return }      /* a parada, a falha e o fim da sessão fecham a janela na placa */
        if (toque >= 0) return
        val contraiu = j.pedido == Pedido.ESCUTAR && vista.emVigor?.botoes?.getOrNull(j.botao)?.all { e.canais[it].faltaS > 0 } == true      /* a placa só abre com eles descansados: se agora falta tempo, foi o esforço */
        if (e.lendo) { if (!aberta && abriuCom <= e.ultimoContador) abriu(); apagouEm = 0 }
        else if (contraiu && (aberta || abriuCom <= e.ultimoContador)) termina(Fim.BASTOU)
        else if (fechar && fechou) termina(Fim.CANCELADA)
        else if (aberta && apagouEm == 0L) { apagouEm = agora(); vista = vista.copy(leitura = null) }
    }

    private fun corrente(c: Int, v: Int, daBarra: Boolean = false) = ordem(Ordem.CORRENTE, Tipo.CORRENTE, byteArrayOf(c.toByte()) + le16(v), c, v, daBarra)
    /** O que o canal tem na tela e o que ele terá com as ordens sem resposta que passam em [quais]. */
    private fun pedidas(c: Int, quais: (Pendente) -> Boolean = { true }) = pendentes.values.filter { it.ordem == Ordem.CORRENTE && it.canal == c && quais(it) }.map { it.valor } + vista.corrente[c]
    /** A menor corrente que o canal tem ou vai ter com as ordens que já saíram. */
    private fun menor(c: Int) = pedidas(c).min()
    /** Ainda pode estar no caminho. Passado o triplo do que uma resposta leva, a ordem conta como perdida: a descida vai de novo, sem esperar 1 s pelo aviso. */
    private fun noCaminho(p: Pendente) = agora() - p.quando < (3 * demora).coerceIn(PERDIDA_MS, RESPOSTA_MS)

    /* ---- a barra de corrente: a pessoa escolhe um ponto e a corrente vai atrás ---- */

    /** O dedo pegou a barra. Só então [leva] vale, e só até algo tirar a barra da mão: "−", "Zerar", "Soltar", parar, eletrodo solto, falta de notícia.
        Quando falta tensão ou uma ordem fica sem resposta, a barra continua na mão, mas daí em diante só baixa. Pega com a janela do esforço aberta, também: nem na contração que ele soltar ela sobe. */
    fun pega(c: Int): Boolean { if (vista.podeArrastar(c)) { barras[c].naMao = true; barras[c].soDesce = vista.escutando }; return barras[c].naMao }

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
    /** Uma janela que soltaria uma contração também fecha: a pessoa não está vendo a tela. */
    fun paraDeSubir() { if (vista.escutando) fechaJanela(); toque = -1; for (c in 0 until CANAIS) desiste(c); espera() }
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
    private fun esqueceTudo() { soltando = false; toque = -1; atrasou = false; termina(Fim.CANCELADA); fechar = false; vista = vista.copy(porEsforco = false, sobra = false); for (c in 0 until CANAIS) esquece(c) }
    /** Um arrasto vira um acontecimento só, com o valor em que a corrente parou. */
    private fun anota(c: Int) { val v = barras[c].porAnotar; if (v >= 0) { barras[c].porAnotar = -1; barras[c].cheia = v; avisa(Evento.Corrente(c, v)) } }

    /* ---- por dentro ---- */

    private fun ordem(o: Ordem, tipo: Int, d: ByteArray = ByteArray(0), canal: Int = 0, valor: Int = 0, daBarra: Boolean = false): Boolean {
        if (sessao == null) return false
        pendentes[conta + 1] = Pendente(o, agora(), canal, valor, daBarra, desce = valor < vista.corrente[canal], solto = vista.estado?.canais?.get(canal)?.solto == true)      /* antes de enviar: a resposta pode vir dentro do envio */
        if (o.abre) abriuCom = conta + 1 else if (o == Ordem.CANCELAR && fechouCom == 0L) fechouCom = conta + 1
        espera()
        manda(tipo, d)
        return true
    }

    /** "Contrair" vem primeiro: com um "−" mandado logo depois dele, ele ainda não vale de novo, e "Soltar" continua valendo. */
    private fun espera() { vista = vista.copy(esperando = if (toque >= 0) doToque else if (aceita == Ordem.CONTRAIR || pendentes.values.any { it.ordem == Ordem.CONTRAIR }) Ordem.CONTRAIR else pendentes.values.lastOrNull { !it.daBarra }?.ordem ?: aceita) }

    /** Toda mensagem, menos PARAR, cita a última ouvida do aparelho, sem contar LEITURA: assim ele sabe a idade máxima dela.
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
            Tipo.RESPOSTA, Tipo.ESTADO, Tipo.LEITURA -> {
                val c = k ?: proposta ?: return
                if (!q.confere(c, SENTIDO_APARELHO) || q.conta <= ultima) return
                if (k == null) {
                    if (q.tipo != Tipo.RESPOSTA || q.dados.size != 10 || q.dados.u8(0) != Tipo.CONFIRMA || q.dados.u8(1) != 0) return
                    sessao = c; proposta = null; vivoEm = agora()
                    vista = vista.copy(ligacao = Ligacao.CONECTADA, recusa = null)
                }
                faltaram += q.conta - ultima - 1; ultima = q.conta; ouvido = agora()
                /* ela prova que o aparelho está vivo, e mais nada: citada, provaria que chegou um ESTADO de antes dela que pode ter se perdido */
                if (q.tipo == Tipo.LEITURA) { Leitura.le(q.dados)?.let(::leitura); return }
                doAparelho = q.conta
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
        proposta = nova; conta = 1; ultima = 0; faltaram = 0; doAparelho = 0; doEstado = 0
        envia(Linha.escreve(Quadro.monta(nova, SENTIDO_APP, Tipo.CONFIRMA, 1)), true)
    }

    private fun resposta(d: ByteArray) {
        val tipo = d.u8(0); val r = Resultado.de(d.u8(1)); val qual = d.u32(2); val extra = d.u32(6)
        if (tipo == Tipo.PARAR) { if (vista.parada.pedindo && qual >= paradaConta && r == Resultado.FEITO) { vista = vista.copy(conferindo = true); parou() }; return }
        val p = pendentes.remove(qual) ?: return                /* VIVO recusado: o problema aparece pelo silêncio */
        demora = maxOf(agora() - p.quando, demora * 7 / 8)
        if (p.ordem == Ordem.CORRENTE || p.ordem == Ordem.SOLTAR || p.ordem == Ordem.CANCELAR) pendentes.entries.removeAll { it.key < qual && it.value.ordem == p.ordem && it.value.canal == p.canal }      /* perdeu-se a ordem anterior, ou só a resposta dela: esta já diz como o canal ficou */
        /* o aparelho já tinha baixado sozinho por falta de tensão, e a tela ainda não sabia: este arrasto não sobe mais. Uma ordem aceita apagou o aviso lá, e nenhum ESTADO vai trazê-lo */
        if (p.ordem == Ordem.CORRENTE && (r == Resultado.PASSO || r.ok && extra and 1L != 0L) && vista.estado?.canais?.get(p.canal)?.saturado == false) { barras[p.canal].soDesce = true; limite(p.canal) }
        if (p.ordem == Ordem.SOLTAR) { if (r.ok || r == Resultado.ESTADO || r == Resultado.TRAVADO) soltando = false; espera(); return }      /* recusado porque a sessão acabou: o ESTADO já conta */
        if (p.ordem == Ordem.CANCELAR) { espera(); return }      /* a janela fechou, e quem diz como é a LEITURA ou o ESTADO que vem */
        if (!r.ok) {
            if (p.ordem.abre) { fechar = false; vista = vista.copy(janela = null, leitura = null) }      /* nada abriu: não há o que fechar, nem por que segurar os botões */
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
            if (p.valor > 0) vista = vista.copy(estado = vista.estado?.semAviso(p.canal))
            if (barras[p.canal].soDesce && vista.subindo(p.canal)) acabaSubida(p.canal)      /* o dedo já tinha voltado para cima */
            if (!p.daBarra) { barras[p.canal].porAnotar = -1; avisa(Evento.Corrente(p.canal, p.valor)) } else if (mudou) barras[p.canal].porAnotar = p.valor
        }
        if (p.ordem == Ordem.CONTRAIR) contraiu(qual, p.canal)
        if (p.ordem.abre) abriu()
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

    /** Começou uma contração deste botão, pedida na ordem [qual], pelo toque ou pelo esforço. Os outros canais estão soltos. */
    private fun contraiu(qual: Long, b: Int) { if (qual > soltouNa) soltando = false; vista = vista.copy(contracoes = vista.contracoes.mapIndexed { i, v -> if (i == b) v + 1 else v }) }

    /** Fecha a conta da sessão por toque, uma vez só. */
    private fun contou(programa: Ajustes?) {
        val vezes = vista.contracoes
        if (programa == null || vezes.sum() == 0) return
        vista = vista.copy(contracoes = List(CANAIS) { 0 })
        avisa(Evento.Contracoes(programa, vezes))
    }

    /** O aparelho apaga o aviso de eletrodo solto ao aceitar uma subida, e pode zerar o canal de novo poucos pulsos depois. Se o ESTADO do meio se perde, o aviso que vem ainda é notícia nova. */
    private fun Estado.semAviso(c: Int) = copy(canais = canais.mapIndexed { i, k -> if (i == c) k.copy(solto = false) else k })

    private fun estado(e: Estado) {
        estadoEm = agora()
        val tinha = vista.corrente
        val programa = vista.emVigor
        val energia = e.fase.energizada
        if (e.fase != faseAntes && vista.desfecho != null) vista = vista.copy(desfecho = null)
        if (e.fase != Fase.ATIVO) { toque = -1; soltando = false; vista = vista.copy(porEsforco = false) }
        if (e.fase != Fase.ATIVO && e.fase != Fase.ARMADO) fechar = false
        /* o aparelho montou este ESTADO depois de todas as ordens até [Estado.ultimoContador]: as que mudam a corrente já estão nele, e não faz falta a resposta que se perdeu */
        val contadas = pendentes.filter { it.key <= e.ultimoContador && (it.value.ordem == Ordem.CORRENTE || it.value.ordem == Ordem.SOLTAR || it.value.ordem == Ordem.CANCELAR) }
        pendentes.keys -= contadas.keys
        /* a subida de um canal solto ficou sem resposta. Se faltou mensagem do aparelho, ele pode ter aceitado, apagado o aviso e zerado de novo, mas nunca antes de chegar a 1 mA. Se não faltou, quem se perdeu foi a ordem, e o aviso é o de antes */
        val antes = contadas.values.filter { faltaram > 0 && it.ordem == Ordem.CORRENTE && it.valor > 0 && it.solto && agora() - it.quando >= MINIMA * SOBE_MS_POR_CENTESIMO }.fold(vista.estado) { a, p -> a?.semAviso(p.canal) }
        faltaram = 0
        /* uma contração também: antes do toque o canal estava descansado, e agora falta tempo para a próxima */
        val contraindo = pendentes.filter { (k, p) -> p.ordem == Ordem.CONTRAIR && k <= e.ultimoContador && e.fase == Fase.ATIVO && programa?.botoes?.getOrNull(p.canal)?.all { e.canais[it].faltaS > 0 } == true }
        pendentes.keys -= contraindo.keys; for ((k, p) in contraindo) contraiu(k, p.canal)
        /* e a fase nova responde pela ordem que a pediu */
        pendentes.values.removeAll { when (it.ordem) { Ordem.TESTAR -> e.fase == Fase.TESTE; Ordem.ARMAR -> e.fase == Fase.ARMANDO || e.fase == Fase.ARMADO; Ordem.INICIAR -> e.fase.emSessao; Ordem.RECONHECER -> e.fase == Fase.ESPERA; else -> false } }
        vista = vista.copy(estado = e, atual = true, incerto = false, conferindo = false, corrente = if (e.fase.emSessao) e.canais.map { it.escolhida } else List(CANAIS) { 0 })
        aceita = null; espera()
        janela(e)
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
        const val PERCEBE_SOLTO = 700                           /* abaixo de 7 mA ele pode não perceber um eletrodo solto */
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
        private const val RESULTADO_MS = 3000L                  /* o aparelho repete o resultado por 3 s */
        private const val JANELA_MIN_S = 3; private const val JANELA_MAX_S = 20      /* segundos que a placa aceita */
    }
}
