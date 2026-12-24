package br.fes.app

import br.fes.nucleo.Ajustes
import br.fes.nucleo.Escolha
import br.fes.nucleo.Vista
import kotlinx.coroutines.flow.StateFlow

/** Um aparelho Bluetooth visto por perto. Quem prova que é a caixa da pessoa é a chave, não o nome. */
data class Achado(val endereco: String, val nome: String?, /** dBm */ val sinal: Int, /** Anuncia o serviço do módulo da placa. */ val parece: Boolean)

enum class Radio { PRONTO, SEM_PERMISSAO, DESLIGADO, NAO_TEM }

/** Com quem o app conversa. DEMONSTRACAO: aparelho fictício dentro do próprio app, sem rádio. */
enum class Modo { NENHUM, APARELHO, DEMONSTRACAO }

data class Linha(/** ms desde 1970 */ val quando: Long, val texto: String, val grave: Boolean = false)

/** Aviso que fica na tela até a pessoa fechar ou outro tomar o lugar. */
data class Aviso(val titulo: String, val texto: String, val grave: Boolean)

/** Tudo o que as telas precisam. Nada de segredo aqui: só o número do aparelho. */
data class Tela(
    val vista: Vista = Vista(),
    val modo: Modo = Modo.NENHUM,
    /** Número do aparelho cuja chave está guardada. Nulo: falta ler o código. */
    val numero: String? = null,
    val radio: Radio = Radio.PRONTO,
    val procurando: Boolean = false,
    /** A última busca foi até o fim. Parada no meio não conta: não dá para dizer que a caixa não está perto. */
    val procurou: Boolean = false,
    val achados: List<Achado> = emptyList(),
    /** Tentando abrir a ligação de rádio, antes de qualquer conversa. */
    val ligando: Boolean = false,
    /** Já conectou antes a este aparelho: dá para reconectar sem procurar. */
    val conhecido: Boolean = false,
    val escolha: Escolha? = null,
    val travado: Boolean = true,
    val registro: List<Linha> = emptyList(),
    val aviso: Aviso? = null,
    /** Mão que segura e toca o celular. */
    val esquerda: Boolean = true,
)

/** O que as telas podem pedir. Tudo na linha principal. Os que devolvem falso não fizeram nada. */
interface Central {
    val tela: StateFlow<Tela>

    /* aparelho */
    /** Lê o texto do QR code ou digitado. Falso: não é uma chave. Troca a chave guardada. */
    fun guardaChave(texto: String): Boolean
    /** Falso com o aparelho em uso, ou sem saber se ele parou. */
    fun esqueceAparelho(): Boolean
    /** Permissão concedida ou negada, Bluetooth ligado ou desligado. */
    fun confereRadio()
    fun procura()
    fun paraDeProcurar()
    fun liga(endereco: String)
    fun reconecta()
    /** Não começa sem saber se o aparelho de verdade parou. */
    fun demonstracao()
    fun desliga()

    /* programa e ajustes; só valem com [Vista.podeProgramar] */
    fun escolhe(programa: String, etapa: Int = 0): Boolean
    fun destrava(sim: Boolean): Boolean
    /** Troca os ajustes. Com a trava fechada só a área dos eletrodos pode mudar. */
    fun muda(a: Ajustes): Boolean
    /** Leitura da duração impressa no artigo. Não precisa destravar. */
    fun leituraDaFase(us: Int): Boolean
    /** Só com a trava aberta. */
    fun voltaAoEstudo(): Boolean

    /* sessão */
    fun parar()
    fun testar(): Boolean
    fun armar(): Boolean
    fun iniciar(): Boolean
    fun reconhecer(): Boolean
    fun sobe(canal: Int): Boolean
    fun baixa(canal: Int): Boolean
    fun zera(canal: Int): Boolean
    /** O dedo pegou a barra do canal. Falso: agora ela não anda. */
    fun pega(canal: Int): Boolean
    /** Novo ponto da barra, em centésimos de mA. Falso: a barra saiu da mão, e o dedo tem de pegar de novo. */
    fun leva(canal: Int, corrente: Int): Boolean
    /** O dedo saiu: a corrente continua até o ponto. */
    fun larga(canal: Int)
    /** O toque se perdeu: a corrente fica onde está. */
    fun desiste(canal: Int)
    /** A tela saiu da frente: nenhuma corrente continua subindo. */
    fun paraDeSubir()
    /** Por toque: uma contração dos canais deste botão, na ordem de [Ajustes.botoes]. */
    fun contrai(botao: Int): Boolean
    /** Acaba a contração antes da hora, pela rampa. */
    fun solta(): Boolean
    fun calibra(mv: Int): Boolean

    /* tela */
    /** Fecha o aviso. Não vale como certeza de que o aparelho parou. */
    fun fechaAviso()
    /** A pessoa disse que apertou o botão da caixa: some a dúvida sobre a parada. */
    fun jaApertei()
    fun maoEsquerda(sim: Boolean)
    fun limpaRegistro()
}
