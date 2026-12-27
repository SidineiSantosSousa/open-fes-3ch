package br.fes.nucleo

/** Aparelho de mentira, só para demonstração: deixa experimentar o app sem a placa. Não há saída nenhuma.
    Fala o mesmo protocolo e segue os estados, prazos e respostas de firmware/t2/nucleo ou, com [comLeitor], de firmware/t3/nucleo. O que é mais simples que lá:
    pareamento sempre aberto, tensões fixas, teste de partida que só depende do botão, filtros do pedido sem atraso, sinal do músculo inventado.
    Tudo na mesma linha de execução do [Controle]. O que chega só é tratado no [tique], então [envia] pode entregar direto a [Controle.recebe]. */
class AparelhoFicticio(
    private val chave: Chave,
    private val sorteia: (Int) -> ByteArray,
    private val agora: () -> Long,
    /** Ser a placa que lê o músculo. */ comLeitor: Boolean = false,
    private val envia: (ByteArray) -> Unit,
) {
    /** Como veio em PROGRAMA. Tempos em ms. */
    private class CanalPrograma(val ativo: Boolean, val area: Int, val fase: Int, val inicio: Int, val subida: Int, val firme: Int, val descida: Int) {
        val fim get() = inicio + subida + firme + descida
        /** Corrente máxima, em µA: 50 mA ou 30 µC por fase. */
        val teto get() = minOf(50_000, 30_000_000 / fase)
        val desce get() = inicio + subida + firme               /* aqui começa a rampa de descida */
        fun envelope(t: Int): Int = when {                      /* 0 a 1000 */
            t < inicio || t >= fim -> 0
            t < inicio + subida -> (t - inicio) * 1000 / subida
            t < inicio + subida + firme -> 1000
            else -> (fim - t) * 1000 / descida
        }
    }
    private class Programa(val frequencia: Int, val intervalo: Int, val porToque: Boolean, val ciclo: Int, val sessao: Int, val canais: List<CanalPrograma>)

    /** Saída de um canal. Correntes em µA. */
    private class Saida {
        var alvo = 0; var aplicada = 0; var agora = 0; var envelope = 0
        /** Relógio do canal, de 0 ao ciclo. Por toque, para no fim e espera. */ var cicloMs = 0
        /** Por toque: o pulso mais forte que já saiu, desde a última vez que a pessoa baixou. */ var sentida = 0
        var provada = 0; var satura = 0; var saturado = false; var solto = false
        var contou = 0L                                         /* primeiro ESTADO que contou que soltou */
        var limite = 0L; var ainda = false                      /* o mesmo para o limite de tensão; e quem manda o apagou sem saber dele: o próximo ESTADO conta mesmo assim */
        var proximoUs = 0L
        fun apaga() { alvo = 0; aplicada = 0; agora = 0; envelope = 0 }
        fun zera() { alvo = 0; aplicada = 0; provada = 0; sentida = 0; satura = 0; saturado = false }
    }

    private var relogio = agora()                               /* até onde o aparelho já andou */
    private val fila = ArrayDeque<Pair<Long, ByteArray>>()
    private val leitor = Linha.Leitor(::quadro)

    /* mundo */
    private var paradaApertada = false
    private val eletrodoSolto = BooleanArray(CANAIS)

    /* conversa */
    private var ligado = false
    private var proposta: ByteArray? = null
    private var propostaMs = 0
    private var sessao: ByteArray? = null
    private var recebido = 0L
    private var enviado = 0L
    private var caladoMs = 0L
    private var estadoMs = 0
    private val marcas = ArrayDeque<Pair<Long, Long>>()         /* contador e hora das últimas mensagens; cobre 2 s */
    private var recusadas = 0

    /* estado */
    private var fase = Fase.INICIO
    private var faseMs = 0
    private var motivo = Motivo.NENHUM
    private var canalMotivo: Int? = null
    private var testeFeito = false
    private var travaMs = DESCARGA_MS                           /* ao ligar também espera a descarga */
    private var desligadaMs = 0
    private var armaEm = 0
    private var correcao = 0
    private var passo = 0                                       /* do teste; 0 fora dele */
    private var etapa = 0
    private var etapaMs = 0
    private var apertou = false
    private var soltaMs = 0

    /* estímulo */
    private var programa: Programa? = null
    private var resumo = 0
    private val saidas = List(CANAIS) { Saida() }
    private var sessaoMs = 0
    private var someMs = 0
    private var someTotal = 0
    private var pulsou = false

    /* leitor de músculo; nulo na placa que não tem */
    private val musculo = if (comLeitor) MusculoFicticio() else null
    private var pulso = false                                   /* saiu um pulso desde a última pergunta do leitor */
    private var leituraMs = 0
    private var leituraResta = 0
    private var leituraFase = FaseLeitura.PARADO; private var leituraNumero = 0      /* os da última volta */

    /* ---- rádio ---- */

    fun conectou() { ligado = true }
    fun caiu() { ligado = false; fila.clear(); leitor.limpa(); fecha() }
    fun recebe(bytes: ByteArray) { if (ligado) fila.addLast(agora() to bytes) }

    /** Chamar a cada 50 ms, mais ou menos. Anda de 1 em 1 ms até a hora atual. */
    fun tique() {
        val t = agora()
        if (t - relogio > PULO_MS) relogio = t - PULO_MS        /* o celular dormiu: este tempo basta para parar e descarregar */
        while (relogio < t) { entrega(); relogio++; passa1ms() }
        entrega()
    }

    private fun entrega() { while (fila.isNotEmpty() && fila.first().first <= relogio) leitor.recebe(fila.removeFirst().second) }

    /* ---- o que a pessoa faz com a caixa ---- */

    /** Botão de parada da caixa. Um toque curto, entre dois tiques, também conta. */
    fun botaoParada(apertado: Boolean) { tique(); paradaApertada = apertado }

    /** Até 6 mA o aparelho não percebe que o eletrodo soltou. A placa também pode não perceber abaixo de 7. O leitor de músculo percebe sempre: vê interferência demais. */
    fun eletrodoSolto(canal: Int, solto: Boolean) { eletrodoSolto[canal] = solto; musculo?.pessoas?.get(canal)?.solto = solto }

    /** A pessoa de mentira faz força neste canal, ou relaxa. No aprendizado ela segue a tela sozinha, sem precisar disto. */
    fun fazForca(canal: Int, sim: Boolean) { musculo?.pessoas?.get(canal)?.let { it.forca = if (sim) forcas[canal] else 0 } }
    private val forcas = IntArray(CANAIS) { 200 }
    /** Troca o sinal de um canal, em décimos de µV: com o músculo parado e com força. [obedece] falso: a pessoa não acompanha o aprendizado. */
    fun sinal(canal: Int, repouso: Int, esforco: Int, obedece: Boolean = true) { forcas[canal] = esforco; musculo?.pessoas?.get(canal)?.let { it.repouso = repouso; it.obedece = if (obedece) esforco else 0; if (it.forca > 0) it.forca = esforco } }
    /** O leitor deste canal não responde. */
    fun leitorMudo(canal: Int, mudo: Boolean) { musculo?.pessoas?.get(canal)?.mudo = mudo }

    /** Imita a trava de proteção de um canal, para experimentar a tela de falha. Só age com energia nos canais. */
    fun travaCanal(canal: Int) { if (fase == Fase.ARMADO || fase.emSessao) para(TRAVA_CANAL, canal) }

    /* ---- estados ---- */

    private fun vai(f: Fase) { fase = f; faseMs = 0 }

    private fun para(m: Int, canal: Int? = null) {
        if (m == TRAVA_CANAL && pulsou) travaMs = DESCARGA_MS
        musculo?.para(Fim.CANCELADA)
        for (s in saidas) s.apaga()
        desligadaMs = 0; passo = 0
        testeFeito = if (fase == Fase.TESTE) m == Motivo.TESTE_OK else testeFeito && !Motivo.falha(m)
        motivo = m; canalMotivo = canal
        vai(if (Motivo.falha(m)) Fase.FALHA else Fase.ESPERA)
    }

    private fun passa1ms() {
        faseMs++
        if (travaMs > 0) travaMs--
        if (!fase.energizada) desligadaMs++
        if (paradaApertada && fase.energizada && (fase != Fase.TESTE || passo != 0 && passo != PASSO_PARADA)) para(Motivo.PARADA_FISICA)
        when (fase) {
            Fase.INICIO -> if (faseMs >= INICIO_MS) vai(Fase.ESPERA)
            Fase.TESTE -> teste()
            Fase.ARMANDO -> if (faseMs >= armaEm) vai(Fase.ARMADO)
            Fase.ARMADO -> { musculo?.let { it.passa1ms(false); if (it.ocupado) faseMs = 0 }; if (faseMs >= ARMADO_MS) para(Motivo.ARMADO_SEM_USO) }
            Fase.ATIVO, Fase.TERMINANDO -> { estimula(); if (fase.emSessao) musculo?.let(::le) }
            else -> {}
        }
        conversa1ms()
        if (fase.emSessao) pulsos()
    }

    /** O esforço que bastou solta uma contração dos canais pedidos na janela. */
    private fun le(m: MusculoFicticio) {
        if (fase == Fase.TERMINANDO) m.para(Fim.CANCELADA)
        val quais = m.passa1ms(pulso); pulso = false
        if (quais != 0) disparar(quais)
    }

    private fun teste() {
        val (numero, canal, ms) = TESTE[etapa]
        passo = numero
        etapaMs++
        if (numero == PASSO_PARADA) {                           /* a pessoa aperta, e depois solta por 300 ms seguidos */
            if (etapaMs >= BOTAO_MS) { para(Motivo.SEM_PARADA_NO_TESTE); return }
            if (!apertou) { if (paradaApertada) { apertou = true; etapaMs = 0; soltaMs = 0 }; return }
            soltaMs = if (paradaApertada) 0 else soltaMs + 1
            if (soltaMs < ms) return
        } else if (etapaMs < ms) return
        etapaMs = 0
        if (++etapa == TESTE.size) para(Motivo.TESTE_OK)
    }

    /* ---- estímulo ---- */

    private fun comeca() {
        val p = programa!!
        sessaoMs = 0; pulsou = false
        val periodo = 1_000_000L / p.frequencia
        saidas.forEachIndexed { i, s -> s.apaga(); s.zera(); s.solto = false; s.cicloMs = if (p.porToque) p.ciclo else 0; s.proximoUs = relogio * 1000 + 10_000 + i * (periodo / CANAIS) }
    }

    /** Segundos que faltam, sem contar a rampa final. */
    private fun restaS() = if (fase == Fase.ATIVO) programa!!.sessao / 1000 - sessaoMs / 1000 else 0

    private fun estimula() {
        val p = programa!!
        val fim = fase == Fase.TERMINANDO
        var acabou = false
        if (fim) someMs = maxOf(0, someMs - 1)
        else {
            if (++sessaoMs >= p.sessao) {
                acabou = true
                someTotal = maxOf(1, (0 until CANAIS).maxOf { if (p.canais[it].ativo && saidas[it].agora > 0) p.canais[it].descida else 0 })
                someMs = someTotal
            }
        }
        for ((c, s) in p.canais.zip(saidas)) {
            if (!c.ativo) continue
            if (!fim) { if (s.cicloMs < p.ciclo) s.cicloMs++; if (s.cicloMs >= p.ciclo && !p.porToque) s.cicloMs = 0 }
            if (!fim && !acabou) {
                s.envelope = c.envelope(s.cicloMs)
                if (p.porToque && !puxando(c, s)) {             /* a subida acaba aqui, e o próximo toque não vem mais forte do que um pulso que já saiu */
                    s.alvo = minOf(s.alvo, maxOf(s.sentida, s.agora))
                    if (s.envelope == 0) s.aplicada = minOf(s.aplicada, s.alvo)      /* só em repouso: a rampa de descida segue da altura em que estava */
                }
                if (s.aplicada < s.alvo) s.aplicada = minOf(s.alvo, s.aplicada + SUBIDA_UA)
            }
            var ua = s.aplicada * s.envelope / 1000
            if (fim) ua = ua * (someMs * 1000 / someTotal) / 1000
            s.agora = if (ua < MINIMA_UA) 0 else ua
        }
        if (acabou) fase = Fase.TERMINANDO
        if (fim && someMs == 0) para(Motivo.FIM_SESSAO)
    }

    private fun pulsos() {
        val p = programa!!
        for ((i, s) in saidas.withIndex()) while (s.proximoUs <= relogio * 1000) {
            s.proximoUs += 1_000_000L / p.frequencia
            val solto = eletrodoSolto[i] && s.agora > ACENDE_UA
            if (s.agora > 0) { pulsou = true; pulso = true; if (!solto) s.sentida = maxOf(s.sentida, minOf(s.agora, s.alvo)); contato(s, solto) }
        }
    }

    /** Corrente que não se alcança: primeiro o canal volta a 95% do que já entregou e não sobe; se continua, o eletrodo soltou e ele zera. Abaixo de 7 mA zera direto. */
    private fun contato(s: Saida, saturou: Boolean) {
        if (s.agora < SATUROU_MIN_UA) {                         /* aqui o aviso apagado não prova nada, mas aceso vale */
            if (!saturou) { if (s.satura > 0 && s.alvo < SATUROU_MIN_UA) s.satura--; return }
            s.satura += 2
            if (s.satura >= 2 * SATUROU_PULSOS) { s.zera(); s.solto = true }
            return
        }
        if (!saturou) { if (s.satura > 0) s.satura--; s.provada = maxOf(s.provada, s.agora); return }
        s.satura += 2
        if (s.satura < 2 * SATUROU_PULSOS) return
        val seguro = s.provada - s.provada / 20
        val firme = s.envelope == 1000 && s.aplicada == s.alvo
        if (s.provada == 0 || s.agora < seguro || firme && s.saturado) { s.zera(); s.solto = true; return }
        s.saturado = true; s.satura = 0
        s.alvo = minOf(s.alvo, seguro); s.aplicada = minOf(s.aplicada, seguro)
    }

    /** Da partida do canal até a rampa de descida. */
    private fun puxando(c: CanalPrograma, s: Saida) = s.envelope > 0 && s.cicloMs < c.desce

    /** Um toque. Ou todos os canais pedidos começam, ou nada muda. Quem está ligado e não foi pedido solta. */
    private fun disparar(quais: Int): Resultado {
        val p = programa
        if (fase != Fase.ATIVO || quais != 0 && musculo?.ocupado == true) return foraDaEspera()
        musculo?.para(Fim.CANCELADA)                            /* soltar também fecha a janela */
        if (!p!!.porToque) return Resultado.ESTADO
        if (foraDoPrograma(quais)) return Resultado.CANAL
        if ((0 until CANAIS).any { quais shr it and 1 == 1 && saidas[it].cicloMs < p.ciclo }) return Resultado.DESCANSO
        for ((i, s) in saidas.withIndex()) { val c = p.canais[i]; if (quais shr i and 1 == 1) s.cicloMs = 0 else if (c.ativo && s.cicloMs < c.desce) s.cicloMs = c.desce + c.descida - c.descida * s.envelope / 1000 }
        return Resultado.FEITO
    }

    /** Segundos até a próxima contração do ciclo ou, por toque, até poder tocar de novo. */
    private fun faltaS(i: Int): Int {
        val p = programa; val c = p?.canais?.get(i)
        if (fase != Fase.ATIVO || c == null || !c.ativo) return 0
        val t = saidas[i].cicloMs
        val ms = when { p.porToque -> p.ciclo - t; t < c.inicio -> c.inicio - t; t < c.fim -> 0; else -> p.ciclo - t + c.inicio }
        return minOf(255, (ms + 999) / 1000)
    }

    /* ---- ordens ---- */

    private fun foraDaEspera() = if (fase == Fase.FALHA) Resultado.TRAVADO else Resultado.ESTADO

    private fun testar(): Resultado = when {
        fase != Fase.ESPERA -> foraDaEspera()
        travaMs > 0 -> Resultado.ESPERE
        paradaApertada -> Resultado.PARADA
        else -> { testeFeito = false; etapa = 0; etapaMs = 0; apertou = false; vai(Fase.TESTE); Resultado.COMECOU }
    }

    private fun programar(d: ByteArray): Pair<Resultado, Long> {
        if (d.size != 7 + 10 * CANAIS || d.u8(2) > 1) return Resultado.FORMATO to 0
        val canais = List(CANAIS) { i ->
            val k = 7 + 10 * i
            if (d.u8(k) > 1) return Resultado.FORMATO to 0
            CanalPrograma(d.u8(k) == 1, d.u8(k + 1), d.u16(k + 2), d.u16(k + 4) * 100, d.u8(k + 6) * 100, d.u16(k + 7) * 100, d.u8(k + 9) * 100)
        }
        if (fase != Fase.ESPERA) return foraDaEspera() to 0xFF00
        val p = Programa(d.u8(0), d.u8(1), d.u8(2) == 1, d.u16(3) * 100, d.u16(5) * 1000, canais)
        programa = null
        val (campo, canal) = erro(p) ?: run { programa = p; resumo = crc16(d); return Resultado.FEITO to resumo.toLong() }
        return Resultado.FAIXA to (campo or (canal shl 8)).toLong()
    }

    /** Campo fora da faixa e canal, com os números do protocolo. */
    private fun erro(p: Programa): Pair<Int, Int>? {
        if (p.frequencia !in 1..100) return 1 to 255
        if (p.intervalo !in 80..200) return 2 to 255
        if (p.ciclo !in 1_000..300_000) return 3 to 255
        if (p.sessao !in 1_000..3_600_000) return 4 to 255
        for ((i, c) in p.canais.withIndex()) {
            if (!c.ativo) continue
            if (c.fase !in 120..500) return 6 to i
            if (2 * c.fase * p.frequencia > 100_000) return 7 to i
            if (c.subida > 10_000 || c.descida > 10_000 || c.fim == c.inicio || c.fim > p.ciclo || p.porToque && (c.subida + c.firme < 500 || c.firme < 1000 / p.frequencia + 100)) return 8 to i
            if (c.area == 0) return 9 to i
        }
        return if (p.canais.none { it.ativo }) 5 to 255 else null
    }

    private fun armar(pedido: Int): Resultado = when {
        programa != null && pedido != resumo -> Resultado.FALTA_PROGRAMA
        fase != Fase.ESPERA -> foraDaEspera()
        !testeFeito -> Resultado.FALTA_TESTE
        programa == null -> Resultado.FALTA_PROGRAMA
        travaMs > 0 -> Resultado.ESPERE
        paradaApertada -> Resultado.PARADA
        else -> { armaEm = maxOf(0, REPOUSO_MS - desligadaMs) + ARMANDO_MS; vai(Fase.ARMANDO); Resultado.COMECOU }
    }

    private fun iniciar(): Resultado {
        if (fase != Fase.ARMADO || musculo?.ocupado == true) return foraDaEspera()
        comeca(); vai(Fase.ATIVO)
        return Resultado.FEITO
    }

    private fun ensinar(m: MusculoFicticio, quais: Int): Resultado {
        val p = programa
        if (fase != Fase.ARMADO || !p!!.porToque || quais != 0 && m.ocupado) return foraDaEspera()
        if (quais == 0) { m.para(Fim.CANCELADA); return Resultado.FEITO }
        if (foraDoPrograma(quais)) return Resultado.CANAL
        m.ensina(quais)
        return Resultado.COMECOU
    }

    /** [contrai] zero é a prova sem choque, que vale também antes de iniciar. */
    private fun escutar(m: MusculoFicticio, contrai: Int, canal: Int, gatilho: Int, janelaS: Int): Resultado {
        val p = programa
        if (fase != Fase.ATIVO && (fase != Fase.ARMADO || contrai != 0) || !p!!.porToque || m.ocupado) return foraDaEspera()
        if (canal >= CANAIS || foraDoPrograma(contrai or (1 shl canal))) return Resultado.CANAL
        if (gatilho !in Ponto.GATILHO_MIN..Ponto.GATILHO_MAX || janelaS !in 3..20) return Resultado.FAIXA
        /* nenhum canal contraindo nem por começar, e os pedidos já descansados: quando o esforço vier, a contração pode começar */
        if ((0 until CANAIS).any { fase == Fase.ATIVO && p.canais[it].ativo && saidas[it].cicloMs < p.canais[it].fim || contrai shr it and 1 == 1 && faltaS(it) > 0 }) return Resultado.DESCANSO
        m.escuta(contrai, canal, gatilho, janelaS)
        return Resultado.COMECOU
    }
    private fun foraDoPrograma(quais: Int) = quais shr CANAIS != 0 || (0 until CANAIS).any { quais shr it and 1 == 1 && !programa!!.canais[it].ativo }

    private fun corrente(i: Int, ua: Int): Resultado {
        if (!fase.emSessao) return foraDaEspera()
        val c = programa!!.canais.getOrNull(i)?.takeIf { it.ativo } ?: return Resultado.CANAL
        val s = saidas[i]
        if (ua <= s.alvo) {                                     /* baixar vale na hora */
            if (ua < s.alvo) s.saturado = false
            s.alvo = ua; s.aplicada = minOf(s.aplicada, ua); s.sentida = minOf(s.sentida, ua)
            if (ua == 0) s.zera()
            return Resultado.FEITO
        }
        return when {
            fase == Fase.TERMINANDO -> Resultado.ESTADO
            programa!!.porToque && !puxando(c, s) -> Resultado.SEM_CONTRACAO
            ua > c.teto -> Resultado.FAIXA
            ua - s.alvo > PASSO_UA -> Resultado.PASSO
            s.saturado -> Resultado.SATURADO
            else -> { s.solto = false; s.alvo = ua; Resultado.FEITO }
        }
    }

    private fun reconhecer(): Resultado { if (fase != Fase.FALHA) return Resultado.ESTADO; vai(Fase.ESPERA); return Resultado.FEITO }

    private fun calibrar(mv: Int): Resultado = when {
        fase != Fase.ESPERA -> Resultado.ESTADO
        mv !in -Controle.CALIBRA_MAX..Controle.CALIBRA_MAX -> Resultado.FAIXA
        else -> { correcao = mv; Resultado.FEITO }
    }

    /* ---- conversa ---- */

    private fun manda(k: ByteArray, tipo: Int, conta: Long, d: ByteArray) { if (ligado) envia(Linha.escreve(Quadro.monta(k, SENTIDO_APARELHO, tipo, conta, d))) }

    private fun responde(tipo: Int, conta: Long, r: Resultado, extra: Long = 0) {
        val k = sessao ?: return
        manda(k, Tipo.RESPOSTA, ++enviado, byteArrayOf(tipo.toByte(), r.ordinal.toByte()) + le32(conta) + le32(extra))
    }

    private fun marca() { marcas.addLast(enviado to relogio); if (marcas.size > 8) marcas.removeFirst() }

    /** Há quanto tempo saiu a mensagem citada, que é a idade máxima da ordem. Nulo: citação sem sentido. */
    private fun idade(citada: Long): Long? = if (citada > enviado) null else marcas.lastOrNull { it.first <= citada }?.let { relogio - it.second }

    private fun fecha() {
        if (sessao != null && fase.energizada) para(Motivo.SEM_COMUNICACAO)
        sessao?.fill(0); for (s in saidas) s.ainda = false
        sessao = null; proposta = null
        /* repouso, esforço e ponto são de quem estava ligado: a próxima sessão pode ser de outra pessoa. Ao abrir também passa por aqui */
        musculo?.esquece(); leituraFase = FaseLeitura.PARADO; leituraNumero = 0; leituraResta = 0
    }

    private fun conversa1ms() {
        if (proposta != null && ++propostaMs > PROPOSTA_MS) proposta = null
        if (sessao == null) return
        if (++caladoMs >= VIVO_MS) { fecha(); return }
        if (++estadoMs >= ESTADO_MS) { estadoMs = 0; estado() }
        musculo?.let(::leitura1ms)
    }

    /** LEITURA sai a cada mudança de fase, a cada 200 ms enquanto lê e por mais 3 s, para o resultado chegar. Ela não entra em [marcas]: citada, valeria como a mensagem de antes dela.
        Como na placa, nunca sai colada num ESTADO: pode atrasar até 7 ms. */
    private fun leitura1ms(m: MusculoFicticio) {
        val acabou = m.numero != leituraNumero; val mudou = acabou || m.fase != leituraFase      /* aberta e cancelada na mesma volta, a janela só muda o número */
        leituraFase = m.fase; leituraNumero = m.numero
        if (acabou || m.ocupado) leituraResta = LEITURA_RESTO_MS else if (leituraResta > 0) leituraResta--
        if (mudou) leituraMs = LEITURA_MS else if (leituraMs < LEITURA_MS) leituraMs++
        if (estadoMs in LONGE_MS..ESTADO_MS - LONGE_MS && leituraResta > 0 && leituraMs >= LEITURA_MS) { leituraMs = 0; manda(sessao!!, Tipo.LEITURA, ++enviado, m.bytes()) }
    }

    private fun quadro(q: Quadro) {
        val d = q.dados
        if (d.size > CURTO && (fase == Fase.TESTE || fase.emSessao)) { recusadas++; return }
        if (q.tipo == Tipo.OLA) { if (d.size == 16 && q.confere(chave.segredo, SENTIDO_APP)) ola(d) else recusadas++; return }
        val nova = proposta
        if (q.tipo == Tipo.CONFIRMA && nova != null && d.isEmpty() && q.conta > 0 && q.confere(nova, SENTIDO_APP)) { confirma(nova, q.conta); return }
        val k = sessao
        if (k == null || !q.confere(k, SENTIDO_APP)) { recusadas++; return }
        if (q.tipo == Tipo.PARAR) {                             /* vale sempre, mesmo fora de ordem */
            if (fase.energizada) para(Motivo.PEDIDO_APP)
            recebido = maxOf(recebido, q.conta)
            responde(q.tipo, q.conta, Resultado.FEITO)
            return
        }
        if (q.conta <= recebido) { responde(q.tipo, q.conta, Resultado.CONTADOR, recebido); return }
        recebido = q.conta
        if (d.size < 4) { responde(q.tipo, q.conta, Resultado.FORMATO); return }
        val ms = idade(d.u32(0))
        if (ms == null || ms >= VIVO_MS) { responde(q.tipo, q.conta, Resultado.VELHA); return }
        caladoMs = minOf(caladoMs, ms)                          /* conta da idade, não da chegada */
        if (q.tipo != Tipo.VIVO) ordem(q.tipo, q.conta, d.u32(0), d.copyOfRange(4, d.size))
    }

    private fun ola(d: ByteArray) {
        if (fase.energizada) { manda(chave.segredo, Tipo.RECUSA, 0, byteArrayOf(3)); return }       /* ninguém assume uma sessão em andamento */
        val n = sorteia(8)
        proposta = cmac(chave.segredo, byteArrayOf('S'.code.toByte()) + d + n); propostaMs = 0
        manda(chave.segredo, Tipo.DESAFIO, 0, chave.id + n + d.copyOfRange(8, 16))
    }

    private fun confirma(nova: ByteArray, conta: Long) {
        fecha()
        sessao = nova
        recebido = conta; enviado = 0; caladoMs = 0; estadoMs = ESTADO_MS
        marcas.clear(); for (s in saidas) { s.contou = 0; s.limite = 0 }
        responde(Tipo.CONFIRMA, conta, Resultado.FEITO)
        marca()
    }

    private fun ordem(tipo: Int, conta: Long, citado: Long, d: ByteArray) {
        var extra = 0L
        val r = when {
            tipo == Tipo.TESTAR && d.size == 1 && d.u8(0) == 0xA5 -> testar()
            tipo == Tipo.PROGRAMA -> programar(d).also { extra = it.second }.first
            tipo == Tipo.ARMAR && d.size == 2 -> armar(d.u16(0))
            tipo == Tipo.INICIAR && d.isEmpty() -> iniciar()
            tipo == Tipo.CORRENTE && d.size == 3 -> {
                val s = saidas.getOrNull(d.u8(0)); if (s != null) extra = (if (s.saturado) 1L else 0L) or (if (s.solto) 2L else 0L)
                if (s != null && s.saturado && (s.limite == 0L || citado < s.limite)) s.ainda = true
                /* soltou e quem manda ainda não sabe: o que ele pediu para baixar chegaria aqui como subida */
                if (s != null && s.solto && d.u16(1) != 0 && (s.contou == 0L || citado < s.contou)) Resultado.ESTADO else corrente(d.u8(0), d.u16(1) * 10)
            }
            tipo == Tipo.DISPARAR && d.size == 1 -> disparar(d.u8(0))
            tipo == Tipo.ESCUTAR && d.size == 5 && musculo != null -> escutar(musculo, d.u8(0), d.u8(1), d.u16(2), d.u8(4))
            tipo == Tipo.ENSINAR && d.size == 1 && musculo != null -> ensinar(musculo, d.u8(0))
            tipo == Tipo.RECONHECER && d.isEmpty() -> reconhecer()
            tipo == Tipo.CALIBRAR && d.size == 2 -> calibrar(d.s16(0))
            else -> Resultado.FORMATO
        }
        responde(tipo, conta, r, extra)
    }

    private fun estado() {
        val k = sessao ?: return
        fun bit(b: Boolean, n: Int) = if (b) 1 shl n else 0
        val ilhas = fase == Fase.ARMADO || fase.emSessao || passo > PASSO_PARADA
        val par = if (paradaApertada) 0 else PAR_MV
        /* pareamento aparece fechado, como na placa depois que o celular entra */
        var d = byteArrayOf(fase.ordinal.toByte(), motivo.toByte(), (canalMotivo ?: 255).toByte(), passo.toByte(),
            (bit(testeFeito, 0) or bit(programa != null, 1) or bit(paradaApertada, 2) or bit(programa?.porToque == true, 4) or bit(musculo != null, 5) or bit(musculo?.ocupado == true, 6)).toByte(), ((travaMs + 999) / 1000).toByte()) +
            le16(restaS()) + le16(VIN_MV) + le16(par) + le16(if (ilhas) par - QUEDA_MV else 0) + le32(recebido) + le16(0) + le16(recusadas + leitor.ruins)
        for ((i, s) in saidas.withIndex()) d += le16(s.alvo / 10) + le16(s.agora / 10) + (bit(s.saturado || s.ainda, 0) or bit(s.solto, 1) or bit(s.envelope > 0, 2) or bit(ilhas, 3) or bit(fase == Fase.ATIVO && programa!!.canais[i].ativo && puxando(programa!!.canais[i], s), 4)).toByte() + faltaS(i).toByte()
        enviado++; for (s in saidas) { s.contou = if (!s.solto) 0 else if (s.contou > 0) s.contou else enviado; s.limite = if (!s.saturado) 0 else if (s.limite > 0) s.limite else enviado; s.ainda = false }
        marca()
        manda(k, Tipo.ESTADO, enviado, d + le16(correcao))
    }

    private companion object {
        /* de firmware/t2/nucleo/ajustes.h */
        const val INICIO_MS = 200
        const val DESCARGA_MS = 10_000
        const val REPOUSO_MS = 300
        const val ARMANDO_MS = 180                              /* 100 de preparo, uns 25 até o canal responder e 55 de espera */
        const val ARMADO_MS = 60_000
        const val VIVO_MS = 1500L
        const val ESTADO_MS = 250
        const val PROPOSTA_MS = 5000
        const val CURTO = 16
        const val SUBIDA_UA = 5                                 /* por ms */
        const val PASSO_UA = 2000
        const val MINIMA_UA = 1000
        const val SATUROU_MIN_UA = 10 * Controle.PERCEBE_SOLTO
        const val SATUROU_PULSOS = 5
        const val ACENDE_UA = 6000                              /* o mesmo limite de firmware/t2/testes/simulador.c. No circuito simulado, com a saída aberta, o aviso acende antes: às vezes com 4 mA, sempre de 5 mA em diante */
        const val BOTAO_MS = 60_000
        const val TRAVA_CANAL = 24
        const val PULO_MS = 60_000L
        /* de firmware/t3/nucleo/musculo.h */
        const val LEITURA_MS = 200
        const val LEITURA_RESTO_MS = 3000
        const val LONGE_MS = 4
        /* fictícias: só para as telas terem o que mostrar */
        const val VIN_MV = 12_000
        const val PAR_MV = 5_100
        const val QUEDA_MV = 450

        const val PASSO_PARADA = 4
        /** Passo, canal e duração aproximada em ms. */
        val TESTE: List<Triple<Int, Int?, Int>> = listOf(Triple(1, null, 320), Triple(2, null, 200), Triple(3, null, 350), Triple(PASSO_PARADA, null, 300)) +
            List(CANAIS) { c -> listOf(5 to 480, 6 to 190, 7 to 215, 8 to 495, 9 to 480).map { (p, ms) -> Triple(p, c, ms) } }.flatten()
    }
}
