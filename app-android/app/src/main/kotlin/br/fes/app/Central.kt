package br.fes.app

import br.fes.nucleo.Ajustes
import br.fes.nucleo.Escolha
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Ponto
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
    /* daqui em diante, só com a placa que lê o músculo: ver [Vista.temLeitor] */
    /** Quem usa este celular. A demonstração tem uma lista à parte, que some no fim dela. */
    val pessoas: List<Pessoa> = emptyList(),
    /** Apelido da escolhida, uma das [pessoas]. */
    val pessoa: String? = null,
    /** O que dizer do último pedido ao leitor. Sai quando a pessoa pede outra coisa ou o aparelho muda de estado. */
    val recado: String? = null,
    /** Demonstração: canais em que a pessoa de mentira faz força. */
    val forca: Set<Int> = emptySet(),
) {
    val quem: Pessoa? get() = pessoas.find { it.nome == pessoa }
    /** Os que valem agora: os do aparelho em uso ou, com ele parado, os escolhidos. */
    val ajustes: Ajustes? get() = vista.emUso ?: escolha?.ajustes
    /** Onde fica guardado o ponto do movimento deste botão. */
    fun chave(botao: Int): String? = ajustes?.botoes?.getOrNull(botao)?.let { canais -> escolha?.let { Ponto.chave(it.programa, canais) } }
    /** O que a pessoa escolhida já aprendeu para o movimento deste botão. */
    fun ponto(botao: Int): Ponto? = chave(botao)?.let { quem?.pontos?.get(it) }
    /** Há ao menos um movimento que pode começar pelo esforço. Não muda durante uma sessão: ver [podeTrocar]. */
    val temEsforco get() = vista.temLeitor && ajustes?.botoes.orEmpty().indices.any { ponto(it) != null }
    /** Com o leitor ocupado, nem o ponto nem o tempo mudam. */
    val leitorLivre get() = vista.janela == null && !vista.sobra
    /** Trocar, criar ou apagar pessoa. Nunca durante uma sessão, mesmo sem notícia dela: os botões da tela contam com os pontos de quem começou. */
    val podeTrocar get() = leitorLivre && !(vista.ligacao == Ligacao.CONECTADA && vista.estado?.fase?.emSessao == true)
}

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
    /** Não começa sem saber se o aparelho de verdade parou. [comLeitor]: com a caixa fictícia que lê o músculo. */
    fun demonstracao(comLeitor: Boolean = false)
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

    /* leitura do músculo; só com a placa que tem leitor. Nada daqui faz a corrente subir */
    /** Cria e já escolhe. Falso: ver [Pessoa.problema] e [Tela.podeTrocar]. */
    fun novaPessoa(nome: String): Boolean
    fun escolhePessoa(nome: String): Boolean
    /** Apaga o apelido e tudo o que foi aprendido com ele. */
    fun apagaPessoa(nome: String): Boolean
    /** Tempo para o esforço da pessoa escolhida: um de [Ponto.JANELAS]. */
    fun mudaJanela(segundos: Int): Boolean
    /** Aprende o sinal deste movimento, sem choque. O ponto só é guardado, e só toma o lugar do antigo, se der certo. */
    fun ensina(botao: Int): Boolean
    /** Uma janela igual à da sessão, sem choque. */
    fun experimenta(botao: Int): Boolean
    /** Um passo do ponto na direção do repouso. */
    fun maisFacil(botao: Int): Boolean
    fun maisDificil(botao: Int): Boolean
    /** Em sessão: escolhe entre o esforço e o toque. */
    fun porEsforco(sim: Boolean): Boolean
    /** Por esforço: abre uma janela de escuta. O esforço que passar do ponto solta uma contração, e só uma, com a corrente que já está pedida. Uma subida da barra ainda pendente acaba aqui. */
    fun escuta(botao: Int): Boolean
    /** Desiste do que foi pedido ao leitor. */
    fun cancela(): Boolean

    /* tela */
    /** Fecha o aviso. Não vale como certeza de que o aparelho parou. */
    fun fechaAviso()
    /** A pessoa disse que apertou o botão da caixa: some a dúvida sobre a parada. */
    fun jaApertei()
    fun maoEsquerda(sim: Boolean)
    fun limpaRegistro()
}
