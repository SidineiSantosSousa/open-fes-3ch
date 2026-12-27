package br.fes.nucleo

import java.time.Instant
import java.time.ZoneId
import kotlinx.serialization.Serializable

/* O sinal do músculo, só na placa que tem leitor ([Estado.leitor]). Mostra esforço, não movimento, e nunca muda a corrente.
   Todo nível está em décimos de µV: 64 é 6,4 µV. São contas da placa, não medição calibrada.
   Os números das três listas são os de firmware/t3/nucleo/musculo.h. */

/** O que o leitor está fazendo agora. */
enum class FaseLeitura {
    PARADO, /** Espera a sobra do último choque passar. */ PREPARA, /** O músculo tem de relaxar antes de valer. */ RELAXA, /** É a vez da pessoa. */ ESCUTA,
    /** Do aprendizado. */ DESCANSO, /** Do aprendizado. */ ESFORCO, DESCONHECIDA
}

/** Como acabou uma janela de escuta ou um aprendizado. */
enum class Fim {
    NENHUM, BASTOU, TEMPO, NAO_RELAXOU, /** Interferência demais, ou eletrodo solto. */ REDE, /** Sinal maior do que a placa consegue ler. */ ESCALA, /** O leitor não respondeu. */ MUDO,
    /** Foi a pessoa, uma parada ou uma queda. */ CANCELADA, /** Ao menos um canal serviu. */ APRENDEU, NAO_APRENDEU,
    /** Acabou, e o app não soube como: as mensagens com o resultado se perderam. */ DESCONHECIDO
}

/** O que o aprendizado deu em um canal. */
enum class Qualidade { NADA, BOM, /** O esforço foi fraco ou curto demais. */ FRACO, REDE, ESCALA, MUDO, DESCONHECIDA }

/** [nivel] nulo: ainda não dá para dizer. [rede]: 60 Hz, em µV. [parada]: tensão do leitor sem sinal, em mV. Os quatro últimos são do último aprendizado; [gatilho] zero: não serviu. */
data class CanalLeitura(val nivel: Int?, val rede: Int, val parada: Int, val qualidade: Qualidade, val repouso: Int, val esforco: Int, val gatilho: Int)

/** Uma mensagem LEITURA. */
data class Leitura(
    val fase: FaseLeitura, /** Do que acabou por último. */ val fim: Fim, /** Muda a cada fim. */ val numero: Int, /** Canais lidos agora, um bit para cada. */ val quais: Int,
    /** Esforço do aprendizado, de 1 a 3; 0 no primeiro descanso. */ val vez: Int, /** Décimos de segundo até o fim da fase. */ val faltaDs: Int,
    /** Ponto de disparo desta janela. */ val gatilho: Int, /** Décimos de segundo até o esforço bastar. */ val levouDs: Int, /** Maior nível desta janela. */ val pico: Int,
    val canais: List<CanalLeitura>,
) {
    /** A ordem do momento, para a letra grande. */
    val ordem: String get() = when (fase) {
        FaseLeitura.RELAXA -> "Relaxe"
        FaseLeitura.ESCUTA -> "Faça força"
        FaseLeitura.DESCANSO -> if (faltaDs > 0) "Relaxe" else "Relaxe até o sinal baixar"
        FaseLeitura.ESFORCO -> "Faça força, esforço $vez de $ESFORCOS"
        else -> "Espere"
    }
    /** Os segundos que faltam, para o lado da [ordem]. Nulo: esta fase não tem contagem para mostrar. */
    val segundos: Int? get() = if (fase == FaseLeitura.ESCUTA || fase == FaseLeitura.ESFORCO || fase == FaseLeitura.DESCANSO && faltaDs > 0) maxOf(1, (faltaDs + 9) / 10) else null
    /** O sinal chegou ao ponto desta janela. Sozinho não basta: a placa pede também que ele suba bem acima do que já se via antes da vez da pessoa. */
    val chegou get() = gatilho in 1..pico

    /** O que o aprendizado deu para um movimento: entre os canais que serviram, o de maior esforço em relação ao repouso. Nulo: nenhum serviu. [quando] em ms desde 1970. */
    fun ponto(canais: List<Int>, quando: Long): Ponto? = canais.filter { this.canais[it].qualidade == Qualidade.BOM }
        .map { this.canais[it].run { Ponto(it, gatilho, repouso, esforco, quando) } }.filter { it.vale }.maxByOrNull { it.vezes }

    companion object {
        const val TAMANHO = 11 + 12 * CANAIS
        const val ESFORCOS = 3
        private const val SEM_NIVEL = 0xFFFF
        fun le(d: ByteArray): Leitura? {
            if (d.size != TAMANHO) return null
            return Leitura(FaseLeitura.entries.getOrElse(d.u8(0)) { FaseLeitura.DESCONHECIDA }, Fim.entries.getOrElse(d.u8(1)) { Fim.DESCONHECIDO }, d.u8(2), d.u8(3), d.u8(4), d.u8(5), d.u16(6), d.u8(8), d.u16(9),
                List(CANAIS) { i -> val k = 11 + 12 * i
                    CanalLeitura(d.u16(k).takeIf { it != SEM_NIVEL }, d.u16(k + 2), d.u8(k + 4) * 20, Qualidade.entries.getOrElse(d.u8(k + 5)) { Qualidade.DESCONHECIDA }, d.u16(k + 6), d.u16(k + 8), d.u16(k + 10)) })
        }
    }
}

/** O que uma pessoa aprendeu para um movimento: o canal lido, de 0 a 2, e o nível que solta a contração. A placa não guarda nada disto, e só o [gatilho] e o [canal] vão para ela, em cada ordem de escutar.
    Vale para um dia e um lugar dos eletrodos: ver [idade]. */
@Serializable
data class Ponto(val canal: Int, val gatilho: Int, val repouso: Int, val esforco: Int, /** ms desde 1970 */ val quando: Long) {
    /** O ponto cabe entre o repouso e o esforço, e a placa o aceita. Falso: o arquivo está estragado, e este ponto não serve. */
    val vale get() = canal in 0 until CANAIS && repouso in 1..NIVEL_MAX && esforco in 1..NIVEL_MAX && gatilho in minimo..maximo
    /** Quantas vezes o esforço passou do repouso. */
    val vezes get() = esforco.toDouble() / repouso
    /** A faixa do ajuste: de 1,15 vez o repouso a 0,9 vez o esforço, sem sair do que a placa aceita. */
    val minimo get() = maxOf(GATILHO_MIN, (repouso * 23 + 19) / 20)
    val maximo get() = minOf(GATILHO_MAX, esforco * 9 / 10)

    /** O mesmo ponto, um passo mais perto do repouso. Nulo: chegou ao limite, e o botão apaga. */
    fun maisFacil() = anda(7).takeIf { it.gatilho < gatilho }
    /** Um passo mais perto do esforço. Nulo: chegou ao limite. */
    fun maisDificil() = anda(9).takeIf { it.gatilho > gatilho }
    private fun anda(oitavos: Int) = if (vale) copy(gatilho = ((gatilho * oitavos + 4) / 8).coerceIn(minimo, maximo)) else this

    /** Repouso ou esforço mais de duas vezes maior ou menor que os de [antes]: um eletrodo pode ter mudado de lugar. Ver [BEM_DIFERENTE]. */
    fun mudouMuito(antes: Ponto): Boolean {
        fun longe(a: Int, b: Int) = a > 2L * b || b > 2L * a
        return longe(repouso, antes.repouso) || longe(esforco, antes.esforco)
    }

    /** Quando foi aprendido. De outro dia, já com o conselho de aprender de novo. [agora] em ms desde 1970. */
    fun idade(agora: Long, fuso: ZoneId = ZoneId.systemDefault()): String {
        val foi = Instant.ofEpochMilli(quando).atZone(fuso); val hoje = Instant.ofEpochMilli(agora).atZone(fuso)
        fun dois(n: Int) = "$n".padStart(2, '0')
        return if (foi.toLocalDate() == hoje.toLocalDate()) "Aprendido hoje, ${dois(foi.hour)}:${dois(foi.minute)}"
        else "Aprendido em ${dois(foi.dayOfMonth)}/${dois(foi.monthValue)}${if (foi.year == hoje.year) "" else "/${foi.year}"}. O sinal muda de um dia para o outro: aprenda de novo antes de usar."
    }

    companion object {
        const val GATILHO_MIN = 10                              /* 1 µV */
        const val GATILHO_MAX = 20_000                          /* 2 mV: o maior sinal que a placa lê sem cortar */
        private const val NIVEL_MAX = 0xFFFE
        /** Tempos para o esforço, em segundos. A placa aceita de 3 a 20. */ val JANELAS = listOf(3, 5, 10, 20)
        const val JANELA_PADRAO = 5
        const val DICA = "Faça só o movimento pedido, com o braço apoiado. A placa percebe esforço, não movimento, e pode ouvir o músculo vizinho."
        const val BEM_DIFERENTE = "Bem diferente da última vez. Confira se os eletrodos estão no mesmo lugar."

        /** Onde guardar o ponto de um movimento: o programa e os canais do botão. Trocar de programa ou de canais é outro movimento. */
        fun chave(programa: String, canais: List<Int>) = programa + "/" + canais.sorted().joinToString("+") { "${it + 1}" }
    }
}

/** O que se pede ao leitor. */
enum class Pedido { /** Descanso e esforço guiados, de 31 a 45 s. */ APRENDER, /** Uma janela de escuta sem choque nenhum. */ EXPERIMENTAR, /** Uma janela de escuta que solta no máximo uma contração. */ ESCUTAR }

/** O que a pessoa pediu ao leitor e ainda não acabou, desde o toque. Há no máximo uma. */
data class Janela(
    val pedido: Pedido, /** Na ordem de [Ajustes.botoes]. */ val botao: Int, /** Canais lidos. */ val canais: List<Int>,
    /** O nível que solta a contração; zero no aprendizado. */ val gatilho: Int = 0,
    /** Maior nível visto até aqui. */ val maior: Int = 0,
    /** Já cancelada; falta o aparelho confirmar. */ val fechando: Boolean = false,
)

/** Como acabou uma [Janela]. [leitura]: a mensagem com o resultado, ou nula se ela se perdeu. [semTempo]: quantas vezes seguidas o tempo acabou neste movimento com o mesmo ponto, contando esta.
    [facil]: "Mais fácil" pode ajudar: ainda há passo, e em nenhuma dessas vezes o sinal chegou ao ponto. Se chegou, um ponto mais baixo deixaria o repouso sozinho soltar a contração.
    [atrasou]: a notícia da placa atrasou, e o app fechou a janela por conta própria. */
data class Desfecho(val janela: Janela, val fim: Fim, val leitura: Leitura? = null, val semTempo: Int = 0, val facil: Boolean = true, val atrasou: Boolean = false) {
    /** O esforço soltou uma contração. */
    val contraiu get() = fim == Fim.BASTOU && janela.pedido == Pedido.ESCUTAR
    /** O que foi aprendido, para guardar. [quando] em ms desde 1970. Nulo: nada mudou, e o ponto antigo continua. */
    fun ponto(quando: Long): Ponto? = if (fim == Fim.APRENDEU) leitura?.ponto(janela.canais, quando) else null

    /** O que dizer à pessoa. Nulo: foi ela que cancelou, ou uma parada, que tem aviso próprio. */
    val recado: String? get() = when (fim) {
        Fim.BASTOU -> if (contraiu) "Esforço percebido. Pode soltar a força." else "Passou do ponto. Com a sessão ligada, isso começaria a contração."
        Fim.TEMPO -> when {
            leitura == null || leitura.gatilho == 0 -> "O tempo acabou. Toque para tentar de novo."
            leitura.chegou -> "O sinal chegou ao ponto, mas não o bastante. Relaxe bem antes e, na hora da força, segure um pouco mais."
            else -> "O tempo acabou. O sinal chegou a ${leitura.pico * 100 / leitura.gatilho}% do ponto. Toque para tentar de novo."
        } + if (semTempo < CANSOU) "" else if (facil && leitura?.chegou != true) " Se preferir, use \"Mais fácil\", ou aprenda de novo." else " Se preferir, aprenda de novo."
        Fim.NAO_RELAXOU -> "O músculo não relaxou a tempo. Apoie o braço, espere um pouco e toque de novo."
        Fim.REDE -> "Interferência demais, ou eletrodo solto. $PARE_ANTES"
        Fim.ESCALA -> "O sinal passou do que a placa consegue ler. Pode ser fio balançando ou eletrodo mal colado. $PARE_ANTES"
        Fim.MUDO -> "O leitor deste canal não respondeu. Continue por toque. Se repetir, não use a leitura."
        Fim.CANCELADA -> if (atrasou) "A notícia da placa atrasou e a espera fechou. Toque para tentar de novo." else null
        Fim.APRENDEU, Fim.NAO_APRENDEU -> ponto(0)?.let { "Aprendi. O esforço deu ${"%.1f".format(java.util.Locale.ROOT, it.vezes).replace('.', ',')} vezes o repouso. Canal lido: ${it.canal + 1}." }
            ?: leitura?.let { l -> naoAprendi(janela.canais.groupBy { l.canais[it].qualidade }) } ?: NAO_SOUBE
        Fim.NENHUM, Fim.DESCONHECIDO -> if (leitura == null) NAO_SOUBE else "A placa acabou por um motivo que este app não conhece."
    }

    /** O porquê de cada canal, com os iguais juntos, e o que fazer. Primeiro o que se conserta: um fio. Um leitor que não responde não melhora com outra tentativa. */
    private fun naoAprendi(q: Map<Qualidade, List<Int>>): String {
        fun nomes(c: List<Int>) = if (c.size == 1) "Canal ${c[0] + 1}" else "Canais ${c.dropLast(1).joinToString { "${it + 1}" }} e ${c.last() + 1}"
        return "Não aprendi. " + q.entries.joinToString("") { (x, c) -> "${nomes(c)}: ${porque(x)}. " } + when {
            Qualidade.REDE in q || Qualidade.ESCALA in q -> "Pare tudo, confira os três eletrodos do canal e tente de novo."
            Qualidade.MUDO in q || Qualidade.NADA in q || Qualidade.DESCONHECIDA in q -> "Siga por toque. Se repetir, não use a leitura."
            else -> "Apoie o braço e tente de novo. Se continuar assim, siga por toque: nem todo músculo dá sinal bastante."
        }
    }
    private fun porque(q: Qualidade) = when (q) {
        Qualidade.BOM -> "o ponto ficou fora do que a placa aceita"
        Qualidade.FRACO -> "o esforço foi fraco ou curto demais"
        Qualidade.REDE -> "interferência demais, ou eletrodo solto"
        Qualidade.ESCALA -> "o sinal passou do que a placa consegue ler"
        Qualidade.MUDO -> "o leitor não respondeu"
        Qualidade.NADA, Qualidade.DESCONHECIDA -> "sem resultado"
    }

    private companion object {
        const val CANSOU = 3
        const val PARE_ANTES = "Pare tudo antes de mexer em eletrodo ou fio."
        const val NAO_SOUBE = "Acabou, mas não soube o resultado: a resposta da placa se perdeu. Toque para tentar de novo."
    }
}
