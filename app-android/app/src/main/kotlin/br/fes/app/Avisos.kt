package br.fes.app

import br.fes.nucleo.Escolha
import br.fes.nucleo.Evento
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Motivo
import br.fes.nucleo.Ordem
import br.fes.nucleo.Parada
import br.fes.nucleo.Programas
import br.fes.nucleo.Resultado
import br.fes.nucleo.mostraCorrente

/* Só texto: o que cada acontecimento vira no registro, na tela e na notificação. */

private const val BOTAO = "Aperte o botão vermelho da caixa."

private fun nome(o: Ordem) = when (o) {
    Ordem.TESTAR -> "fazer o teste de partida"; Ordem.PROGRAMA -> "usar o programa"; Ordem.ARMAR -> "armar"; Ordem.INICIAR -> "iniciar"
    Ordem.CORRENTE -> "mudar a corrente"; Ordem.RECONHECER -> "reconhecer a falha"; Ordem.CALIBRAR -> "calibrar"; Ordem.CONTRAIR -> "começar a contração"; Ordem.SOLTAR -> "soltar"
    Ordem.ENSINAR -> "aprender o sinal"; Ordem.EXPERIMENTAR -> "experimentar sem choque"; Ordem.ESCUTAR -> "escutar o esforço"; Ordem.CANCELAR -> "cancelar a leitura"
}

/** Campo recusado em PROGRAMA, pelos números de protocolo/README.md. */
private fun campo(n: Int) = when (n) {
    1 -> "frequência"; 2 -> "intervalo entre fases"; 3 -> "ciclo"; 4 -> "duração da sessão"; 5 -> "nenhum canal incluído"; 6 -> "duração da fase"
    7 -> "tempo ligado longo demais"; 8 -> "tempos que não cabem no ciclo"; 9 -> "área do eletrodo"; else -> null
}

private fun negada(e: Evento.Negada): String {
    if (e.ordem.abre && e.resultado == Resultado.DESCANSO) return "Um canal ainda contrai, descansa ou vai começar. Espere e toque de novo."
    val c = if (e.ordem == Ordem.PROGRAMA && e.resultado == Resultado.FAIXA) campo(e.campo) else null
    return e.resultado.texto + if (c == null) "" else " Confira: $c" + (if (e.canal != null && e.campo >= 6) ", canal ${e.canal!! + 1}." else ".")
}

/** Um toque dado no instante em que a contração acabava ou o descanso ainda não tinha passado: a tela já mostra, não é notícia. A espera pelo esforço não: ela abriria e sumiria sem dizer por quê. */
private val Evento.Negada.passouDaHora get() = resultado == Resultado.SEM_CONTRACAO || resultado == Resultado.DESCANSO && !ordem.abre

/** Linha do registro. Nulo: não vale uma linha, ou outro acontecimento já conta. */
fun fraseDe(e: Evento, escolha: Escolha?): Linha? {
    fun l(texto: String, grave: Boolean = false) = Linha(0, texto, grave)
    return when (e) {
        Evento.Conectou -> l("Conectou ao aparelho.")
        is Evento.Caiu -> if (e.emUso) l("A conexão caiu durante o uso.", true) else l("A conversa com o aparelho terminou.")
        is Evento.Recusou -> l("O aparelho recusou a conexão. ${e.porque.texto}")
        is Evento.Mudou -> when (e.para.fase) {
            Fase.TESTE -> l("O teste de partida começou.")
            Fase.ARMADO -> l("O aparelho armou. Corrente em zero.")
            Fase.ATIVO -> l("A sessão começou. Corrente em zero.")
            Fase.TERMINANDO -> l("A sessão está terminando, pela rampa de descida.")
            Fase.FALHA -> l("Falha. ${e.para.porque}", true)
            Fase.DESCONHECIDA -> l("O aparelho informou um estado que este app não conhece.", true)
            Fase.INICIO, Fase.ESPERA, Fase.ARMANDO -> null
        }
        is Evento.Parou -> if (e.estado.fase == Fase.FALHA) null else if (e.estado.motivo == Motivo.NENHUM) l("O aparelho parou e não disse o motivo.", true) else l("Parou. ${e.estado.porque}")
        is Evento.Soltou -> l("Canal ${e.canal + 1}: o aparelho avisou eletrodo solto e zerou a corrente pedida.", true)
        is Evento.Saturou -> l("Canal ${e.canal + 1}: a saída chegou ao limite de tensão. A corrente pedida baixou.", true)
        is Evento.Corrente -> l("Canal ${e.canal + 1}: corrente pedida ${mostraCorrente(e.valor)}.")
        is Evento.Ficou -> l("Canal ${e.canal + 1}: nesta contração a corrente só chegou a ${mostraCorrente(e.valor)}. O próximo toque começa daí.")
        Evento.ParouDeSubir -> l("A corrente parou de subir: o esforço não muda a corrente. Para subir, use a barra ou \"+\" durante a contração.")
        is Evento.Contracoes -> l("Contrações pedidas na sessão: " + (escolha?.registro ?: Programas.LIVRE).let { p -> e.ajustes.botoes.indices.joinToString("; ") { b -> "${p.movimento(e.ajustes, b).lowercase()}, ${e.vezes[b]}" } } + ".")
        is Evento.Negada -> if (e.passouDaHora) null else l("O aparelho não aceitou ${nome(e.ordem)}. ${negada(e)}")
        is Evento.SemResposta -> l("O aparelho não respondeu ao pedido de ${nome(e.ordem)}.")
        is Evento.ParadaMudou -> when (e.parada) {
            Parada.PEDINDO -> l("Parar todos: pedido mandado.")
            Parada.DEMORANDO -> l("Parar todos: o aparelho ainda não respondeu.", true)
            Parada.NAO_CHEGOU -> l("Parar todos: sem conexão, o pedido não foi mandado.", true)
            Parada.SEM_CONFIRMACAO -> l("Parar todos: a conexão caiu antes da resposta.", true)
            Parada.NENHUMA -> null
        }
        is Evento.Acabou -> null                               /* o fim de uma leitura do músculo é da tela que a pediu. Nada do sinal dela entra no registro */
        is Evento.Armando -> {
            val p = escolha?.registro
            val qual = if (p == null) "" else " \"${p.nome}\"" + (p.etapas.getOrNull(escolha.etapa)?.let { ", ${it.nome}" } ?: "") + if (escolha.alterada) ", alterado por você" else ""
            l("Programa$qual mandado: ${e.ajustes.resumo()}.")
        }
    }
}

/** Aviso na tela, com som e vibração. Nulo para o que é esperado, como a parada pedida e o teste que passou. */
fun avisoDe(e: Evento): Aviso? = when (e) {
    is Evento.Caiu -> if (e.emUso) Aviso("A conexão caiu", "O aparelho deve parar sozinho em até 2 segundos. Na dúvida, aperte o botão vermelho da caixa. Nada volta sozinho.", true) else null
    is Evento.Mudou -> if (e.para.fase == Fase.FALHA) Aviso("O aparelho parou por falha", e.para.recado, true) else null
    is Evento.Parou -> if (e.estado.fase == Fase.FALHA) null else when (e.estado.motivo) {
        Motivo.PEDIDO_APP, Motivo.FIM_SESSAO, Motivo.TESTE_OK -> null
        Motivo.PARADA_FISICA, Motivo.SEM_COMUNICACAO, Motivo.ARMADO_SEM_USO -> Aviso("O aparelho parou", e.estado.recado, false)
        Motivo.SEM_PARADA_NO_TESTE -> Aviso("O teste não passou", e.estado.recado, true)
        Motivo.NENHUM -> Aviso("O aparelho parou", "Ele não disse o motivo. Pode ter ficado sem energia e ligado de novo.", true)
        else -> Aviso("O aparelho parou", e.estado.recado, true)
    }
    is Evento.Soltou -> Aviso("Canal ${e.canal + 1}: eletrodo solto", "O aparelho zerou a corrente deste canal. Pare tudo antes de mexer no eletrodo ou no cabo.", false)
    is Evento.Saturou -> saturado(e.canal)
    is Evento.Negada -> if (e.passouDaHora) null else if (e.ordem == Ordem.CORRENTE && e.resultado == Resultado.SATURADO) saturado(e.canal) else Aviso("O aparelho não aceitou ${nome(e.ordem)}", negada(e), false)
    is Evento.SemResposta -> Aviso("Sem resposta do aparelho", "Você pediu para ${nome(e.ordem)} e ele não respondeu. Veja na tela o estado dele antes de tentar de novo. Na dúvida, toque em Parar todos.", false)
    is Evento.ParadaMudou -> when (e.parada) {
        Parada.DEMORANDO -> Aviso("A parada não foi confirmada", "$BOTAO O app continua pedindo.", true)
        Parada.NAO_CHEGOU -> Aviso("O pedido de parar não chegou", "O celular está sem conexão com o aparelho. $BOTAO", true)
        Parada.SEM_CONFIRMACAO -> Aviso("A parada não foi confirmada", "A conexão caiu antes da resposta. $BOTAO", true)
        Parada.NENHUMA, Parada.PEDINDO -> null
    }
    Evento.Conectou, is Evento.Recusou, is Evento.Corrente, is Evento.Ficou, Evento.ParouDeSubir, is Evento.Armando, is Evento.Contracoes, is Evento.Acabou -> null
}

/** O arrasto em que o limite chegou não sobe mais: quem está com o dedo na barra tem de pegar de novo. "Soltar" já é um botão. */
const val DEPOIS_DO_LIMITE = "Para tentar subir de novo, baixe um pouco antes. Na barra, depois de baixar, tire o dedo e pegue a alça outra vez."

private fun saturado(canal: Int?) = Aviso(
    if (canal == null) "Limite de tensão" else "Canal ${canal + 1}: limite de tensão",
    "O aparelho não consegue entregar a corrente escolhida e não compensa. $DEPOIS_DO_LIMITE Se acontecer sempre, pare e confira os eletrodos.", false)

/** O estado em uma frase, para a notificação. Sem números que mudam a toda hora. */
fun emPalavras(t: Tela): String {
    val v = t.vista
    return when {
        v.parada == Parada.PEDINDO -> "Pedindo para parar."
        v.conferindo -> "Parada confirmada."
        v.parada == Parada.DEMORANDO || v.parada == Parada.SEM_CONFIRMACAO || v.parada == Parada.NAO_CHEGOU -> "Parada sem confirmação. $BOTAO"
        v.semNoticia -> "Não sei se o aparelho parou. $BOTAO"
        t.ligando -> "Conectando ao aparelho."
        v.ligacao == Ligacao.DESLIGADA -> "Sem conexão."
        v.recusa != null -> v.recusa!!.texto
        v.ligacao == Ligacao.ABRINDO -> "Esperando resposta do aparelho."
        else -> when (v.fase) {
            null -> "Sem notícia do aparelho."
            Fase.INICIO, Fase.ESPERA -> if (v.esperando == Ordem.TESTAR) "Começando o teste de partida." else "Conectado. Sem estímulo."
            Fase.TESTE -> "Fazendo o teste de partida."
            Fase.ARMANDO -> "Armando. Sem estímulo."
            Fase.ARMADO -> "Armado. Sem estímulo."
            Fase.ATIVO -> "Sessão em andamento."
            Fase.TERMINANDO -> "Sessão terminando."
            Fase.FALHA -> "Falha no aparelho. $BOTAO"
            Fase.DESCONHECIDA -> "Estado desconhecido. $BOTAO"
        }
    }
}

/** A mesma frase na notificação fechada, onde só cabem poucas palavras. Primeiro o que fazer. */
fun emPoucasPalavras(frase: String) = if (BOTAO in frase) "Aperte o botão vermelho da caixa" else frase

/** Há, ou pode haver, energia nas saídas com o app ainda em contato. */
val Tela.energizada: Boolean get() = vista.ligacao == Ligacao.CONECTADA && vista.podeParar
