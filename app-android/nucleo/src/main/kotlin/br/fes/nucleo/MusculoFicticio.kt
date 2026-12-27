package br.fes.nucleo

import kotlin.math.sqrt

/** O leitor de músculo do [AparelhoFicticio], com as fases, os prazos, as recusas e as contas de firmware/t3/nucleo/musculo.c.
    Lá, cada bloco de 50 ms sai de 60 leituras do conversor. Aqui o bloco já nasce com a força do sinal, inventada. */
internal class MusculoFicticio {
    /** A pessoa de mentira e os fios de um canal. Forças em décimos de µV. */
    class Pessoa {
        /** Com o músculo parado. */ var repouso = 30
        /** Força de quem segue o aprendizado; zero: não segue. */ var obedece = 200
        /** Força que ela faz agora, por conta própria. */ var forca = 0
        var solto = false; var mudo = false
    }
    val pessoas = List(CANAIS) { Pessoa() }

    private class Canal {
        var agora = 0.0                                         /* a força muda em uns 50 ms */
        var soma = 0.0; var ms = 0; val potencias = DoubleArray(BLOCOS); var cortes = 0
        var nivel = SEM_NIVEL; var rede = 0.0; var parada = 0; var mudo = false
        /* aprendizado */
        val topo = IntArray(DURA); val esforcos = IntArray(Leitura.ESFORCOS); val duras = IntArray(Leitura.ESFORCOS); var repouso = 0; var trecho = 0; var soltos = 0
        var nRede = 0; var nCorte = 0; var nMudo = 0
        val ruins get() = nRede + nCorte + nMudo
        val perdido get() = ruins >= PERDIDO
        var qualidade = Qualidade.NADA; var deuRepouso = 0; var deuEsforco = 0; var deuGatilho = 0
    }
    private var canais = List(CANAIS) { Canal() }
    private val lidos get() = canais.indices.filter { quais shr it and 1 == 1 }

    var fase = FaseLeitura.PARADO; private set
    val ocupado get() = fase != FaseLeitura.PARADO
    private var fim = Fim.NENHUM; /** De quantas já acabaram. */ var numero = 0; private set; private var quais = 0; private var vez = 0
    private var gatilho = 0; private var levouDs = 0; private var pico = 0
    private var ms = 0; private var janelaMs = 0; private var quieto = 0; private var proximoBloco = 0
    private var ensino = false; private var contrai = 0; private var canal = 0; private var solta = 0
    private var blocos = 0; private var calmo = 0; private var alto = 0; private var cortados = 0; private var total = 0
    private var acaso = 2463534242L                             /* sempre a mesma sequência: a demonstração se repete */

    fun ensina(quais: Int) {
        ensino = true; total = 0; gatilho = 0
        for (k in canais) {
            k.topo.fill(0); k.esforcos.fill(0); k.repouso = 0; k.trecho = 0; k.nRede = 0; k.nCorte = 0; k.nMudo = 0
            k.qualidade = Qualidade.NADA; k.deuRepouso = 0; k.deuEsforco = 0; k.deuGatilho = 0
        }
        abre(quais)
    }

    /** [contrai] zero: prova sem choque. */
    fun escuta(contrai: Int, canal: Int, gatilho: Int, janelaS: Int) {
        ensino = false; this.contrai = contrai; this.canal = canal; janelaMs = janelaS * 1000; this.gatilho = gatilho
        abre(1 shl canal)
    }

    fun para(porque: Fim) {
        if (!ocupado) return
        solta = 0; fim = porque; numero = numero + 1 and 0xFF; quais = 0; vez = 0
        vai(FaseLeitura.PARADO)
    }

    /** Em cada sessão que abre ou fecha: fecha o leitor e esquece tudo, menos a pessoa de mentira. */
    fun esquece() {
        para(Fim.CANCELADA); fim = Fim.NENHUM; numero = 0; gatilho = 0; levouDs = 0; pico = 0; quieto = 0
        canais = List(CANAIS) { Canal() }
    }

    private fun abre(q: Int) {
        quais = q; vez = 0; levouDs = 0; pico = 0; alto = 0; solta = 0; cortados = 0
        for (k in canais) k.agora = 0.0
        recomeca(); vai(FaseLeitura.PREPARA)
    }
    private fun vai(f: FaseLeitura) { fase = f; ms = 0 }
    private fun recomeca() {
        blocos = 0; calmo = 0; proximoBloco = PRIMEIRO_BLOCO_MS
        for (k in canais) { k.soma = 0.0; k.ms = 0; k.cortes = 0; k.nivel = SEM_NIVEL; k.rede = 0.0; k.parada = 0; k.mudo = false }
    }

    private fun duracao() = when (fase) {
        FaseLeitura.RELAXA -> RELAXA_MAX_MS; FaseLeitura.ESCUTA -> janelaMs
        FaseLeitura.DESCANSO -> if (vez > 0) DESCANSO_MS else DESCANSO1_MS
        FaseLeitura.ESFORCO -> ESFORCO_MS
        else -> 0
    }

    /** Devolve os canais a contrair agora: no máximo uma vez por janela. */
    fun passa1ms(pulsando: Boolean): Int {
        if (pulsando) quieto = 0 else if (quieto < QUIETO_MS) quieto++
        if (!ocupado) return 0
        sente()
        if (fase != FaseLeitura.PREPARA && --proximoBloco == 0) { proximoBloco = BLOCO_MS; bloco() }
        val agora = solta; solta = 0
        if (!ocupado) return agora
        ms++
        when (fase) {
            FaseLeitura.PREPARA -> if (quieto >= QUIETO_MS && ms >= ASSENTA_MS) { recomeca(); vai(if (ensino) FaseLeitura.DESCANSO else FaseLeitura.RELAXA) }
            FaseLeitura.RELAXA -> if (ms >= duracao()) para(Fim.NAO_RELAXOU)
            FaseLeitura.ESCUTA -> if (ms >= duracao()) para(Fim.TEMPO)
            FaseLeitura.DESCANSO -> if (ms >= duracao() && (vez == 0 || ms >= DESCANSO_MAX_MS || soltaram())) {
                for (k in canais) { k.repouso = maxOf(k.repouso, k.trecho); k.topo.fill(0) }
                vez++; vai(FaseLeitura.ESFORCO)
            }
            FaseLeitura.ESFORCO -> if (ms >= duracao()) {
                for (k in canais) { k.esforcos[vez - 1] = k.topo[TOPO - 1]; k.duras[vez - 1] = k.topo[DURA - 1] }
                if (vez >= Leitura.ESFORCOS) conclui() else { for (k in canais) { k.soltos = 0; k.trecho = 0 }; vai(FaseLeitura.DESCANSO) }
            }
            else -> {}
        }
        return 0
    }

    /* ---- a pessoa e o sinal dela ---- */

    /** No aprendizado a pessoa segue a tela sozinha, com meio segundo de atraso para começar e para soltar. */
    private fun sente() {
        val aprende = fase == FaseLeitura.DESCANSO || fase == FaseLeitura.ESFORCO
        for (i in lidos) {
            val p = pessoas[i]; val k = canais[i]
            val quer = if (!aprende || p.obedece == 0) p.forca else if (if (fase == FaseLeitura.ESFORCO) ms > DEMORA_MS else vez > 0 && ms <= DEMORA_MS) p.obedece else 0
            k.agora += (quer - k.agora) / 50
            k.soma += k.agora * k.agora + p.repouso.toDouble() * p.repouso + RUIDO * RUIDO; k.ms++
        }
    }
    /** De 1 - [ate] a 1 + [ate]. */
    private fun varia(ate: Double): Double { acaso = (acaso * 1664525 + 1013904223) and 0xFFFFFFFFL; return 1 + ate * (acaso / 2147483648.0 - 1) }

    /* ---- as contas da placa ---- */

    private fun bloco() {
        if (blocos < 255) blocos++
        total++
        for (i in lidos) {
            val k = canais[i]; val p = pessoas[i]; val forca = sqrt(k.soma / k.ms) * varia(VARIA)
            k.mudo = p.mudo; k.parada = if (p.mudo) ESCURO else CLARO
            val corta = p.mudo || forca > CORTA                 /* sem luz a leitura fica no fim da escala */
            for (j in BLOCOS - 1 downTo 1) k.potencias[j] = k.potencias[j - 1]
            k.potencias[0] = forca * forca
            k.cortes = k.cortes shl 1 or (if (corta) 1 else 0) and 0xFF
            k.rede += ((if (p.mudo) 0 else if (p.solto) REDE_SOLTO else REDE) * varia(VARIA) - k.rede) / 4
            /* o nível: média das últimas 6 potências sem as 2 maiores */
            k.nivel = if (blocos >= BLOCOS && k.cortes and (1 shl BLOCOS) - 1 == 0 && !p.mudo) minOf(SEM_NIVEL - 1, sqrt(k.potencias.sorted().take(BLOCOS - FORA).average()).toInt()) else SEM_NIVEL
            if (ensino) anota(k, corta)
            k.soma = 0.0; k.ms = 0
        }
        if (!ensino) julga() else if (lidos.all { canais[it].perdido }) conclui()
    }

    private fun anota(k: Canal, corta: Boolean) {
        val x = k.nivel
        if (k.mudo) k.nMudo++ else if (k.rede > REDE_MAX) k.nRede++ else if (corta) k.nCorte++
        if (fase == FaseLeitura.DESCANSO && vez > 0) {
            /* depois de um esforço, o repouso é o fim do descanso, com o músculo já solto. No fim do prazo vale do jeito que estiver */
            if (x == SEM_NIVEL || ms < DESCANSO_MAX_MS - CALMO_MS && x * 10 > k.repouso * SOLTO_X10) { k.soltos = 0; k.trecho = 0; return }
            k.soltos++; k.trecho = maxOf(k.trecho, x)
            return
        }
        if (x == SEM_NIVEL) return
        if (fase == FaseLeitura.DESCANSO) { if (ms >= DEMORA1_MS) k.repouso = maxOf(k.repouso, x) }
        else if (ms >= 300 && x > k.topo[DURA - 1]) { k.topo[DURA - 1] = x; k.topo.sortDescending() }
    }

    private fun soltaram() = lidos.all { canais[it].perdido || canais[it].soltos * BLOCO_MS >= CALMO_MS }

    private fun conclui() {
        val limite = total / 10                                 /* até um décimo de blocos ruins passa */
        for (i in lidos) {
            val k = canais[i]
            k.deuRepouso = k.repouso; k.deuEsforco = k.esforcos.sorted()[1]      /* o segundo mais fraco */
            val durou = k.duras.sorted()[1] * 10 >= DURA_X10 * k.repouso            /* um tranco é forte, mas curto */
            k.deuGatilho = sqrt(k.repouso.toDouble() * k.deuEsforco).toInt()
            k.qualidade = when {
                k.ruins > limite || k.repouso == 0 -> if (k.nMudo >= k.nRede && k.nMudo >= k.nCorte) Qualidade.MUDO else if (k.nRede >= k.nCorte) Qualidade.REDE else Qualidade.ESCALA
                k.deuEsforco * 10 >= SEPARA_X10 * k.repouso && durou && k.deuGatilho >= Ponto.GATILHO_MIN -> Qualidade.BOM
                else -> Qualidade.FRACO
            }
            if (k.qualidade != Qualidade.BOM) k.deuGatilho = 0
        }
        para(if (lidos.any { canais[it].qualidade == Qualidade.BOM }) Fim.APRENDEU else Fim.NAO_APRENDEU)
    }

    private fun julga() {
        val k = canais[canal]; val x = k.nivel
        if (k.mudo) { para(Fim.MUDO); return }
        if (k.rede > REDE_MAX) { para(Fim.REDE); return }
        if (k.cortes and 1 == 1 && ++cortados >= 10) { para(Fim.ESCALA); return }
        if (x == SEM_NIVEL) { calmo = 0; return }
        if (fase == FaseLeitura.RELAXA) {
            if (x * 5 < gatilho * 4) { calmo++; alto = maxOf(alto, x) } else { calmo = 0; alto = 0 }
            if (calmo >= RELAXA_NIVEIS) { calmo = 0; vai(FaseLeitura.ESCUTA) }
            return
        }
        pico = maxOf(pico, x)
        /* passou do ponto duas vezes seguidas, e bem acima do repouso de agora */
        calmo = if (x >= gatilho && x * 5 >= alto * 7) calmo + 1 else 0
        if (calmo < 2) return
        levouDs = ms / 100
        para(Fim.BASTOU)
        solta = contrai
    }

    /** Os dados da mensagem LEITURA. */
    fun bytes(): ByteArray {
        var d = byteArrayOf(fase.ordinal.toByte(), fim.ordinal.toByte(), numero.toByte(), quais.toByte(), vez.toByte(), ((maxOf(0, duracao() - ms) + 99) / 100).toByte()) + le16(gatilho) + levouDs.toByte() + le16(pico)
        for (k in canais) d += le16(k.nivel) + le16(k.rede.toInt()) + k.parada.toByte() + k.qualidade.ordinal.toByte() + le16(k.deuRepouso) + le16(k.deuEsforco) + le16(k.deuGatilho)
        return d
    }

    private companion object {
        /* de firmware/t3/nucleo/musculo.h e musculo.c */
        const val QUIETO_MS = 500; const val ASSENTA_MS = 250
        const val REDE_MAX = 200
        const val RELAXA_MAX_MS = 8000; const val RELAXA_NIVEIS = 6
        const val DESCANSO1_MS = 6000; const val DESCANSO_MS = 5000; const val DESCANSO_MAX_MS = 12_000; const val DEMORA1_MS = 2500; const val CALMO_MS = 2500
        const val SOLTO_X10 = 15; const val ESFORCO_MS = 5000; const val PERDIDO = 90; const val SEPARA_X10 = 15; const val DURA_X10 = 12
        const val SEM_NIVEL = 0xFFFF
        const val BLOCO_MS = 50; const val BLOCOS = 6; const val FORA = 2; const val TOPO = 5; const val DURA = 11
        const val PRIMEIRO_BLOCO_MS = 84                        /* antes do primeiro bloco, duas voltas da rede enchem o filtro */
        /* fictícias, à semelhança da pessoa e do circuito de firmware/t3/testes/simulador_t3.c */
        const val DEMORA_MS = 500
        const val RUIDO = 15.0; const val VARIA = 0.08
        const val REDE = 60; const val REDE_SOLTO = 560
        const val CORTA = 6500
        const val CLARO = 146; const val ESCURO = 165
    }
}
