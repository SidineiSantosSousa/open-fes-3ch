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
    TESTAR, PROGRAMA, ARMAR, INICIAR, CORRENTE, RECONHECER, CALIBRAR;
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
    data class Corrente(val canal: Int, val valor: Int) : Evento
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
    /** O aparelho confirmou a parada, mas o [estado] ainda é de antes dela: nada de ordem nova até chegar outro. */
    val conferindo: Boolean = false,
    /** A conexão acabou em uso, ou uma ordem de ligar ficou sem resposta: pode haver energia sem o app saber. Só sai com notícia nova ou com [Controle.apertou]. */
    val incerto: Boolean = false,
) {
    val fase: Fase? get() = estado?.fase?.takeIf { atual }
    /** O aparelho pode receber uma ordem nova. */
    val livre get() = ligacao == Ligacao.CONECTADA && atual && !conferindo && parada == Parada.NENHUMA && esperando == null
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
    fun podeBaixar(c: Int) = ligacao == Ligacao.CONECTADA && atual && !conferindo && parada == Parada.NENHUMA && fase?.emSessao == true && (corrente[c] > 0 || esperando == Ordem.CORRENTE)
    fun podeSubir(c: Int) = livre && fase == Fase.ATIVO && emVigor != null && emVigor.canais[c].ativo && !estado!!.canais[c].saturado && corrente[c] < emVigor.tetoCorrente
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

    private class Pendente(val ordem: Ordem, val quando: Long, val canal: Int, val valor: Int)

    private val leitor = Linha.Leitor(::quadro)
    private var ligado = false
    private var sorteado: ByteArray? = null                     /* do último OLÁ */
    private var proposta: ByteArray? = null                     /* chave de sessão à espera da resposta a CONFIRMA */
    private var sessao: ByteArray? = null
    private var conta = 0L
    private var doAparelho = 0L                                 /* contador da última mensagem ouvida */
    private var ouvido = 0L
    private var olaEm = 0L
    private var vivoEm = 0L
    private val pendentes = LinkedHashMap<Long, Pendente>()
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
        if (vista.atual && t - ouvido >= VELHO_MS) vista = vista.copy(atual = false)
        if (vista.parada.pedindo) {                             /* calado de propósito: mesmo sem ouvir o PARAR, o aparelho para em 1,5 s */
            if (t - paradaEnvio >= PARAR_MS) mandaParar()
            if (t - paradaEm >= DEMORA_MS) parada(Parada.DEMORANDO)
            return
        }
        val perdidas = pendentes.filterValues { t - it.quando >= RESPOSTA_MS }
        for ((k, v) in perdidas) { pendentes.remove(k); if (v.ordem == Ordem.PROGRAMA) armarDepois = null; if (v.ordem.liga) vista = vista.copy(incerto = true); espera(); avisa(Evento.SemResposta(v.ordem)) }
        if (t - vivoEm >= VIVO_MS) { vivoEm = t; manda(Tipo.VIVO) }
    }

    /* ---- ordens da pessoa; falso: não vale agora e nada foi mandado ---- */

    /** "Parar todos". Vale sempre. Falso: não chegou ao aparelho, e a pessoa tem de usar o botão da caixa. */
    fun parar(): Boolean {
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
        vista = vista.copy(emVigor = a)
        avisa(Evento.Armando(a))
        return true
    }

    fun iniciar(): Boolean = vista.podeIniciar && ordem(Ordem.INICIAR, Tipo.INICIAR)
    fun reconhecer(): Boolean = vista.podeReconhecer && ordem(Ordem.RECONHECER, Tipo.RECONHECER)
    fun calibrar(mv: Int): Boolean = vista.livre && vista.fase == Fase.ESPERA && mv in -CALIBRA_MAX..CALIBRA_MAX && ordem(Ordem.CALIBRAR, Tipo.CALIBRAR, le16(mv))

    /** Um toque em "+". Só depois de respondida a ordem anterior, para dois toques sem querer não somarem. */
    fun sobe(c: Int): Boolean {
        if (!vista.podeSubir(c)) return false
        val v = vista.corrente[c]
        return corrente(c, minOf(if (v < MINIMA) MINIMA else v + PASSO, vista.emVigor!!.tetoCorrente))
    }

    /** Um toque em "−". Vale mesmo com outra ordem no caminho. */
    fun baixa(c: Int): Boolean {
        if (!vista.podeBaixar(c)) return false
        val ja = pendentes.values.filter { it.ordem == Ordem.CORRENTE && it.canal == c }.minOfOrNull { it.valor } ?: Int.MAX_VALUE
        val v = minOf(vista.corrente[c], ja)                    /* parte do menor: um "−" nunca resulta em mais do que está na tela */
        return corrente(c, if (v - PASSO < MINIMA) 0 else v - PASSO)
    }

    fun zera(c: Int): Boolean = vista.podeBaixar(c) && corrente(c, 0)

    private fun corrente(c: Int, v: Int) = ordem(Ordem.CORRENTE, Tipo.CORRENTE, byteArrayOf(c.toByte()) + le16(v), c, v)

    /* ---- por dentro ---- */

    private fun ordem(o: Ordem, tipo: Int, d: ByteArray = ByteArray(0), canal: Int = 0, valor: Int = 0): Boolean {
        if (sessao == null) return false
        pendentes[conta + 1] = Pendente(o, agora(), canal, valor)      /* antes de enviar: a resposta pode vir dentro do envio */
        espera()
        manda(tipo, d)
        return true
    }

    private fun espera() { vista = vista.copy(esperando = pendentes.values.lastOrNull()?.ordem ?: aceita) }

    /** Toda mensagem, menos PARAR, cita a última ouvida do aparelho: assim ele sabe a idade máxima dela. */
    private fun manda(tipo: Int, d: ByteArray = ByteArray(0), urgente: Boolean = false) {
        val k = sessao ?: return
        envia(Linha.escreve(Quadro.monta(k, SENTIDO_APP, tipo, ++conta, if (tipo == Tipo.PARAR) d else le32(doAparelho) + d)), urgente)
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
        sessao?.fill(0)
        sessao = null; proposta = null; sorteado = null; entrou = false
        pendentes.clear(); armarDepois = null; aceita = null
        leitor.limpa()
        vista = vista.copy(atual = false, incerto = incerto, conferindo = false, esperando = null, emVigor = null, corrente = List(CANAIS) { 0 })
        if (!tinha) return
        if (parando) parada(Parada.SEM_CONFIRMACAO)
        avisa(Evento.Caiu(emUso))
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
                if (q.tipo == Tipo.ESTADO) Estado.le(q.dados)?.let(::estado) else if (k != null && q.dados.size == 10) resposta(q.dados)
            }
        }
    }

    private fun desafio(q: Quadro) {
        val s = sorteado ?: return
        if (q.dados.size != 24 || !q.confere(chave.segredo, SENTIDO_APARELHO)) return
        if (!iguais(q.dados.copyOfRange(16, 24), s) || !iguais(q.dados.copyOfRange(0, 8), chave.id)) return
        val nova = cmac(chave.segredo, byteArrayOf('S'.code.toByte()) + celular + s + q.dados.copyOfRange(8, 16))
        sorteado = null                                         /* um desafio por OLÁ */
        proposta = nova; conta = 1; doAparelho = 0
        envia(Linha.escreve(Quadro.monta(nova, SENTIDO_APP, Tipo.CONFIRMA, 1)), true)
    }

    private fun resposta(d: ByteArray) {
        val tipo = d.u8(0); val r = Resultado.de(d.u8(1)); val qual = d.u32(2); val extra = d.u32(6)
        if (tipo == Tipo.PARAR) { if (vista.parada.pedindo && qual >= paradaConta && r == Resultado.FEITO) { vista = vista.copy(conferindo = true); parou() }; return }
        val p = pendentes.remove(qual) ?: return                /* VIVO recusado: o problema aparece pelo silêncio */
        if (!r.ok) {
            if (p.ordem == Ordem.PROGRAMA) armarDepois = null
            if (p.ordem == Ordem.PROGRAMA || p.ordem == Ordem.ARMAR) vista = vista.copy(emVigor = null)
            espera()
            /* só PROGRAMA fora da faixa diz campo e canal; em CORRENTE o canal é o do pedido */
            val faixa = p.ordem == Ordem.PROGRAMA && r == Resultado.FAIXA
            avisa(Evento.Negada(p.ordem, r, if (faixa) (extra and 0xFF).toInt() else 0, if (p.ordem == Ordem.CORRENTE) p.canal else if (faixa) (extra shr 8 and 0xFF).toInt().takeIf { it < CANAIS } else null))
            return
        }
        if (p.ordem == Ordem.CORRENTE) {
            vista = vista.copy(corrente = vista.corrente.mapIndexed { i, v -> if (i == p.canal) p.valor else v })
            avisa(Evento.Corrente(p.canal, p.valor))
        }
        if (p.ordem == Ordem.TESTAR || p.ordem == Ordem.ARMAR) energizadoAntes = true     /* já pode haver energia, mesmo que o próximo ESTADO mostre parado */
        if (p.ordem == Ordem.TESTAR || p.ordem == Ordem.ARMAR || p.ordem == Ordem.INICIAR || p.ordem == Ordem.RECONHECER) aceita = p.ordem
        val dados = armarDepois
        if (p.ordem == Ordem.PROGRAMA && dados != null) {
            armarDepois = null
            val resumo = crc16(dados)
            if (extra == resumo.toLong()) ordem(Ordem.ARMAR, Tipo.ARMAR, le16(resumo))
            else { vista = vista.copy(emVigor = null); avisa(Evento.Negada(Ordem.PROGRAMA, Resultado.FALTA_PROGRAMA, 0, null)) }
        }
        espera()
    }

    private fun estado(e: Estado) {
        val antes = vista.estado
        val energia = e.fase.energizada
        vista = vista.copy(estado = e, atual = true, incerto = false, conferindo = false, corrente = if (e.fase.emSessao) e.canais.map { it.escolhida } else List(CANAIS) { 0 })
        aceita = null; espera()
        if (!entrou) { entrou = true; avisa(Evento.Conectou) }
        when (vista.parada) {
            Parada.PEDINDO, Parada.DEMORANDO -> if (!energia && e.ultimoContador >= paradaConta) parou()
            Parada.NAO_CHEGOU, Parada.SEM_CONFIRMACAO -> if (energia) parar() else parou()   /* só agora dá para cumprir ou confirmar a parada pedida */
            Parada.NENHUMA -> {}
        }
        if (faseAntes != e.fase) avisa(Evento.Mudou(faseAntes, e))
        if (!energia && pendentes.values.none { it.ordem == Ordem.PROGRAMA || it.ordem == Ordem.ARMAR }) vista = vista.copy(emVigor = null)
        if (energizadoAntes && !energia) avisa(Evento.Parou(e))
        if (e.fase.emSessao && antes != null) for (c in 0 until CANAIS) {
            if (e.canais[c].solto && !antes.canais[c].solto) avisa(Evento.Soltou(c))
            if (e.canais[c].saturado && !antes.canais[c].saturado) avisa(Evento.Saturou(c))
        }
        energizadoAntes = energia
        faseAntes = e.fase
    }

    private fun parou() { parada(Parada.NENHUMA); vivoEm = agora(); manda(Tipo.VIVO) }

    companion object {
        const val PASSO = 50                                    /* 0,5 mA por toque */
        const val MINIMA = 100                                  /* abaixo de 1 mA o aparelho não solta pulso */
        const val CALIBRA_MAX = 150
        private const val OLA_MS = 2000L
        private const val VIVO_MS = 400L
        private const val VELHO_MS = 1000L
        private const val SILENCIO_MS = 1800L
        private const val PARAR_MS = 300L
        private const val DEMORA_MS = 1000L
        private const val RESPOSTA_MS = 1000L
    }
}
