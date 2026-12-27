package br.fes.nucleo

const val CANAIS = 3

enum class Fase { INICIO, ESPERA, TESTE, ARMANDO, ARMADO, ATIVO, TERMINANDO, FALHA, DESCONHECIDA;
    /** As ilhas podem estar com energia. Estado que o app não conhece conta como energizado. */
    val energizada get() = this != INICIO && this != ESPERA && this != FALHA
    val emSessao get() = this == ATIVO || this == TERMINANDO
}

/** Correntes em centésimos de mA. São as **pedidas**: a placa não mede a corrente. */
data class CanalEstado(val escolhida: Int, val agora: Int, val saturado: Boolean, val solto: Boolean, val noTempoLigado: Boolean, val saude: Boolean,
    /** Segundos até a próxima contração do ciclo ou, por toque, até poder tocar de novo. */ val faltaS: Int = 0,
    /** No tempo ligado e antes da rampa de descida: é quando a pessoa sente uma subida. */ val puxa: Boolean = noTempoLigado)

/** O que o aparelho informou sobre si mesmo. */
data class Estado(
    val fase: Fase, val motivo: Int, val canalMotivo: Int?, val passoTeste: Int,
    val testeFeito: Boolean, val programaAceito: Boolean, val paradaApertada: Boolean, val pareamentoAberto: Boolean,
    val esperaS: Int, val restaS: Int, val entradaMv: Int, val parMv: Int, val saiMv: Int,
    val ultimoContador: Long, val pulsosPulados: Int, val quadrosRecusados: Int,
    val canais: List<CanalEstado>, val correcaoMv: Int, val porToque: Boolean = false,
    /** Esta placa lê o sinal do músculo. Falso na T2: nada de [Leitura] existe para ela. */ val leitor: Boolean = false,
    /** Há uma janela de escuta ou um aprendizado aberto. */ val lendo: Boolean = false,
) {
    /** Por que parou. */ val porque get() = Motivo.texto(motivo, canalMotivo, leitor)
    /** O mesmo, com o que fazer. */ val recado get() = Motivo.recado(motivo, canalMotivo, leitor)
    /** A placa que lê o músculo parou por ficar sem ler as tensões, ou por atraso: são o mesmo número. Sem ler, ela mostra a parada apertada com o botão solto. */
    val podeEstarSemLer get() = leitor && motivo == Motivo.ATRASOU

    companion object {
        fun le(d: ByteArray): Estado? {
            if (d.size != TAMANHO) return null
            val bits = d.u8(4)
            fun bit(v: Int, n: Int) = v shr n and 1 == 1
            return Estado(
                Fase.entries.getOrElse(d.u8(0)) { Fase.DESCONHECIDA }, d.u8(1), d.u8(2).takeIf { it < CANAIS }, d.u8(3),
                bit(bits, 0), bit(bits, 1), bit(bits, 2), bit(bits, 3),
                d.u8(5), d.u16(6), d.u16(8), d.u16(10), d.u16(12), d.u32(14), d.u16(18), d.u16(20),
                List(CANAIS) { i -> val k = 22 + 6 * i; val b = d.u8(k + 4); CanalEstado(d.u16(k), d.u16(k + 2), bit(b, 0), bit(b, 1), bit(b, 2), bit(b, 3), d.u8(k + 5), bit(b, 4)) },
                d.s16(40), bit(bits, 4), bit(bits, 5), bit(bits, 6),
            )
        }
        const val TAMANHO = 42
    }
}

/** Respostas do aparelho às ordens. O número é o do protocolo. */
enum class Resultado(val texto: String) {
    FEITO("Feito."), COMECOU("Começou."), ESTADO("O aparelho não aceita isso agora."),
    FAIXA("Um valor está fora do que o aparelho aceita."), TRAVADO("O aparelho está bloqueado por falha."),
    FALTA_TESTE("Falta o teste de partida."), FALTA_PROGRAMA("O programa não confere com o que está no aparelho. Arme de novo."),
    PARADA("O botão de parada está apertado. Solte para continuar."), TENSAO("A fonte está fora de 10,5 a 13,5 V. Confira a fonte."),
    ESPERE("Espere o aparelho descarregar e tente de novo."), SATURADO("A saída chegou ao limite de tensão. Para tentar subir de novo, baixe um pouco antes."),
    CANAL("Este canal está fora da sessão."), MEMORIA("A memória do aparelho está com defeito."),
    CONTADOR("A mensagem chegou repetida e não valeu. Tente de novo."), FORMATO("O aparelho não entendeu a mensagem. O app e o aparelho podem ser de versões diferentes."),
    PASSO("A subida foi grande demais de uma vez."), VELHA("A ordem chegou tarde e não valeu. Tente de novo."),
    DESCANSO("O canal ainda está no descanso. Espere a contagem."), SEM_CONTRACAO("A corrente só sobe durante a contração."),
    DESCONHECIDO("O aparelho respondeu algo que este app não conhece.");
    val ok get() = this == FEITO || this == COMECOU
    companion object { fun de(n: Int) = entries.getOrElse(n) { DESCONHECIDO }.let { if (n >= DESCONHECIDO.ordinal) DESCONHECIDO else it } }
}

/** Por que o aparelho parou. Os números são os de firmware/t3/nucleo/falhas.h, que tem todos os da T2; de 20 em diante é falha. */
object Motivo {
    const val NENHUM = 0; const val PEDIDO_APP = 1; const val FIM_SESSAO = 2; const val PARADA_FISICA = 3; const val SEM_COMUNICACAO = 4
    const val ARMADO_SEM_USO = 5; const val TESTE_OK = 6; const val SEM_PARADA_NO_TESTE = 7; const val PEDIDO_PC = 8; const val SEM_PC = 9; const val ATRASOU = 25; const val BATE = 43

    fun falha(n: Int) = n >= 20

    /** [leitor]: é a placa que lê o músculo, onde um dos números quer dizer mais uma coisa. */
    fun texto(n: Int, canal: Int? = null, leitor: Boolean = false): String {
        val c = if (canal == null) "um canal" else "o canal ${canal + 1}"
        val noCanal = if (canal == null) "em um canal" else "no canal ${canal + 1}"
        return when (n) {
            NENHUM -> "Nenhuma parada registrada."
            PEDIDO_APP -> "Você pediu para parar."
            FIM_SESSAO -> "O tempo da sessão terminou."
            PARADA_FISICA -> "O botão de parada da caixa foi apertado."
            SEM_COMUNICACAO -> "O aparelho ficou sem ouvir o celular e parou sozinho."
            ARMADO_SEM_USO -> "O aparelho ficou 1 minuto armado sem iniciar e desarmou."
            TESTE_OK -> "O teste de partida passou."
            SEM_PARADA_NO_TESTE -> "O aparelho não percebeu o botão de parada ser apertado e solto no teste."
            PEDIDO_PC -> "O computador ligado ao aparelho mandou parar."
            SEM_PC -> "O aparelho ficou sem ouvir o computador e parou sozinho."
            20 -> "A alimentação interna subiu demais."
            21, 22 -> "A energia dos canais caiu: há sobrecarga."
            23 -> "Falha: $c não ficou pronto."
            24 -> "Falha: $c travou por proteção."
            ATRASOU -> if (leitor) "O programa do aparelho atrasou ou ficou sem ler as tensões." else "O programa do aparelho atrasou."
            26 -> "Falha: $c não confirmou a corrente pedida."
            27 -> "Os pulsos saíram incompletos."
            28 -> "Os canais continuaram com energia depois de desligados."
            29 -> "O cristal do relógio do aparelho parou ou não partiu."
            41 -> "Teste, passo 1: os canais já estavam com energia."
            42 -> "Teste, passo 2: a chave de energia ligou sem ordem."
            BATE -> "Teste, passo 3: a proteção contra travamento não agiu."
            44 -> "Teste, passo 4: o botão de parada não cortou a energia."
            45 -> "Teste, passo 5: $c não ficou pronto."
            46 -> "Teste, passo 5: $c deu avisos errados."
            47 -> "Teste, passo 6: $c não confirmou a corrente pedida."
            48 -> "Teste, passo 6: $c não avisou saída aberta. Pode haver algo ligado na saída."
            49 -> "Teste, passo 7: $c deu avisos errados."
            50 -> "Teste, passo 7: a proteção contra pulsos demais não agiu $noCanal."
            51 -> "Teste, passo 8: a proteção contra pulso longo não agiu $noCanal."
            52 -> "Teste, passo 8: a trava não segurou $noCanal."
            53 -> "Teste, passo 8: $c deu avisos errados."
            54 -> "Teste, passo 9: $c não voltou depois da trava."
            55 -> "Teste, passo 7: o leitor do músculo ${if (canal == null) "de um canal" else "do canal ${canal + 1}"} não abriu."
            else -> "Motivo $n, que este app não conhece."
        }
    }

    /** Falhas em que o botão fica apertado até tirar os 12 V, mesmo depois de reconhecidas: soltar pode devolver a energia aos canais, ou o botão não corta. */
    fun tiraOs12V(n: Int) = n == BATE || n == 28 || n == 41 || n == 42 || n == 44

    /** Pode haver energia guardada nas saídas: quem vai mexer num cabo corta antes, espera e só solta o botão depois de reconhecer a falha. */
    private const val CORTE_ANTES = "Aperte o botão de parada e deixe apertado. Espere 15 s,"
    private const val REFAZ = "Depois solte o botão e refaça o teste."

    /** O que a pessoa faz agora. Nulo quando não há nada especial. */
    fun oQueFazer(n: Int): String? = when {
        n == 44 -> "Tire os 12 V. Não use o aparelho: o botão de parada não está funcionando."
        tiraOs12V(n) -> "Aperte o botão de parada da caixa e tire os 12 V. Desarmar pelo app pode não desligar os canais."
        /* o aparelho não distingue quem não apertou de um botão que não abre: primeiro o caso perigoso */
        n == SEM_PARADA_NO_TESTE -> "Se você apertou e soltou, tire os 12 V e não use o aparelho: o botão pode não estar funcionando. Se não deu tempo, refaça o teste."
        n == 48 -> "$CORTE_ANTES tire tudo das saídas e reconheça a falha. $REFAZ"
        n == 24 -> "$CORTE_ANTES solte os cabos das saídas, confira a ligação e reconheça a falha. $REFAZ Se repetir, não use o aparelho."
        /* sem o cristal o aparelho não aceita reconhecer: só sai desligando */
        n == 29 -> "$CORTE_ANTES solte os cabos das saídas e reconheça a falha. Se o aparelho não aceitar, desligue e ligue. $REFAZ Se repetir, não use o aparelho."
        falha(n) -> "$CORTE_ANTES solte os cabos das saídas e reconheça a falha. $REFAZ Se repetir, não use o aparelho."
        else -> null
    }

    /** O motivo e o que fazer, juntos. Na falha o que fazer vem primeiro: com a letra grande do Android só o começo cabe na tela. */
    fun recado(n: Int, canal: Int? = null, leitor: Boolean = false): String = listOfNotNull(texto(n, canal, leitor), oQueFazer(n)).let { if (falha(n)) it.reversed() else it }.joinToString(" ")
}
