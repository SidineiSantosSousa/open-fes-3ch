package br.fes.app.telas

import br.fes.app.DEPOIS_DO_LIMITE
import br.fes.app.Modo
import br.fes.app.Tela
import br.fes.nucleo.AjusteCanal
import br.fes.nucleo.Ajustes
import br.fes.nucleo.Campo
import br.fes.nucleo.Controle
import br.fes.nucleo.Escolha
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Motivo
import br.fes.nucleo.Ordem
import br.fes.nucleo.Parada
import br.fes.nucleo.Ponto
import br.fes.nucleo.Vista
import br.fes.nucleo.mostraCorrente

/* O que a tela diz em cada situação. Só contas e frases, sem desenho. */

const val BANCADA = "Versão de bancada: só carga artificial. Não ligar em pessoas."
const val APERTE = "Aperte agora o botão vermelho da caixa."
const val PEDIDO = "Valor pedido. A placa não mede a corrente."

/** Sessão por toque em andamento: o lugar do botão de ação é dos botões de contrair. */
val Vista.pedeToque get() = atual && fase == Fase.ATIVO && emVigor?.porToque == true && !parada.pedindo && !conferindo
val Vista.armando get() = esperando == Ordem.PROGRAMA || esperando == Ordem.ARMAR || fase == Fase.ARMANDO

fun titulo(t: Tela): String {
    val v = t.vista
    return when {
        v.parada.pedindo -> "Parando, aguardando o aparelho"
        v.parada != Parada.NENHUMA -> "Parada não confirmada"
        v.semNoticia -> "Estado desconhecido"
        t.modo == Modo.NENHUM -> if (t.numero == null) "Nenhum aparelho" else "Sem conexão"
        t.ligando || v.ligacao != Ligacao.CONECTADA -> "Conectando"
        v.conferindo -> "Parada confirmada"
        v.armando -> "Armando"
        v.esperando == Ordem.TESTAR -> "Começando o teste"
        else -> when (v.fase) {
            null -> "Estado desconhecido"
            Fase.INICIO -> "O aparelho está ligando"
            Fase.ESPERA -> "Parado, saídas desligadas"
            Fase.TESTE -> "Teste de partida"
            Fase.ARMANDO -> "Armando"
            Fase.ARMADO -> "Armado, ainda sem estímulo"
            Fase.ATIVO -> {
                val porToque = v.emVigor?.porToque == true; val canais = v.estado!!.canais
                when {
                    !t.leitorLivre -> LENDO
                    porToque && canais.indices.none(v::contraindo) -> if (v.emVigor!!.botoes.indices.all { v.faltaBotao(it) > 0 }) "Descanso" else ESPERANDO
                    /* por toque, a corrente guardada num canal em descanso não está saindo */
                    canais.indices.all { canais[it].agora == 0 && (v.corrente[it] == 0 || porToque && !v.contraindo(it)) } -> EM_ZERO
                    else -> "Estimulando"
                }
            }
            Fase.TERMINANDO -> ENCERRANDO
            Fase.FALHA -> "Bloqueado por falha"
            Fase.DESCONHECIDA -> "Estado que este app não conhece"
        }
    }
}

fun comQuem(t: Tela) = when {
    t.modo == Modo.DEMONSTRACAO -> "Demonstração: nenhum aparelho de verdade"
    t.numero != null -> "Aparelho ${emGrupos(t.numero)}"
    else -> "Nenhum código guardado"
}
fun emGrupos(numero: String) = numero.chunked(4).joinToString(" ")

/** Tempo restante: o que se vê e o que o leitor de tela fala. */
fun tempo(v: Vista): Pair<String, String>? {
    val e = v.estado ?: return null
    if (!e.fase.emSessao || v.parada.pedindo || v.conferindo) return null
    if (!v.atual) return "Tempo restante desconhecido".let { it to it }
    if (e.fase == Fase.TERMINANDO) return "Tempo terminado".let { it to it }
    val m = e.restaS / 60; val s = e.restaS % 60
    return "Restam $m:${"%02d".format(s)}" to "Restam $m min e $s s"
}

fun nomeDoPrograma(e: Escolha) = e.registro.nome + (e.registro.etapas.getOrNull(e.etapa)?.let { ", ${it.nome.lowercase()}" } ?: "")

/** Por que programa e ajustes não podem mudar agora. Nulo: podem. */
fun porqueNaoMexe(v: Vista): String? = when {
    v.podeProgramar -> null
    !v.atual -> "Não sei se o aparelho parou. Reconecte, ou aperte o botão da caixa, antes de mudar os valores."
    v.conferindo -> "Conferindo a parada."
    v.fase == Fase.TESTE -> "Espere o teste de partida terminar para mudar os valores."
    v.fase?.energizada == true -> "Durante a sessão só a corrente muda. Pare para mudar o resto."
    else -> "Aguardando a resposta do aparelho."
}

/** A linha debaixo de "O botão de parada está apertado". Na falha o conselho é deixar apertado, e nada aqui o desfaz. Reconhecida a falha, volta a pedir para soltar, menos quando os 12 V têm de sair antes. */
fun soltarOBotao(v: Vista): String? = when {
    Motivo.tiraOs12V(v.estado!!.motivo) -> TIRE_ANTES
    v.fase == Fase.FALHA -> SEM_LER.takeIf { v.estado!!.podeEstarSemLer }
    else -> "Solte o botão da caixa para continuar." + semLer(v)
}
private const val TIRE_ANTES = "Tire os 12 V antes de soltar o botão."
/** Uma placa que não lê tensão nenhuma mostra a parada apertada para sempre. */
private const val SEM_LER = "Se o botão está solto e este aviso não sai, tire os 12 V e não use o aparelho."
private fun semLer(v: Vista) = if (v.estado!!.podeEstarSemLer) " $SEM_LER" else ""

/** O que falta do lado do aparelho para testar ou armar. */
fun faltaNoAparelho(v: Vista, paraArmar: Boolean): String? = when {
    v.ligacao != Ligacao.CONECTADA || !v.atual -> "Conecte o aparelho."
    v.parada != Parada.NENHUMA || v.conferindo -> "Espere a parada ser confirmada."
    v.fase == Fase.FALHA -> "Reconheça a falha antes."
    v.fase != Fase.ESPERA -> "O aparelho não está parado."
    v.estado!!.paradaApertada -> "O botão de parada da caixa está apertado. " + if (Motivo.tiraOs12V(v.estado!!.motivo)) TIRE_ANTES else "Solte para continuar." + semLer(v)
    v.estado!!.esperaS > 0 -> "Espere ${v.estado!!.esperaS} s. O aparelho está descarregando."
    paraArmar && !v.estado!!.testeFeito -> "Faça o teste de partida antes."
    v.esperando != null -> "Aguardando a resposta do aparelho."
    else -> null
}

/** Dois toques seguidos: enquanto a primeira ordem não volta, o botão continua aceso e o [Central] recusa o segundo. */
private fun Vista.semEspera() = if (esperando == Ordem.CORRENTE) copy(esperando = null) else this
fun sobeAceso(v: Vista, c: Int) = v.semEspera().podeSubir(c)
fun baixaAceso(v: Vista, c: Int) = v.semEspera().podeBaixar(c)

/** Por que o "+" deste canal está apagado. Nulo: está aceso, é só uma espera curta, ou [porToque] já diz. */
fun porqueNaoSobe(v: Vista, c: Int): String? {
    val e = v.estado
    return when {
        sobeAceso(v, c) || e == null || !v.atual || v.conferindo || v.parada != Parada.NENHUMA -> null
        v.fase == Fase.TERMINANDO -> "A sessão está terminando: agora só dá para baixar."
        v.fase != Fase.ATIVO -> "A corrente só muda com o estímulo ligado."
        e.canais[c].saturado -> "A saída chegou ao limite de tensão. $DEPOIS_DO_LIMITE"
        v.emVigor == null -> "O app não sabe qual programa está no aparelho. Pare e arme de novo."
        v.ponto(c) >= v.emVigor!!.tetoCorrente -> "Máximo do aparelho com esta duração de fase: ${mostraCorrente(v.emVigor!!.tetoCorrente)}. Não é valor de tratamento."
        else -> null
    }
}

/** Escrito na alça da barra: a corrente pedida ou, enquanto ela não chega lá, até onde vai. */
fun rotuloDaBarra(v: Vista, c: Int) = (if (v.subindo(c)) "até " else "") + mostraCorrente(v.ponto(c))
/** O fim da barra, sem casas quando o número é redondo. */
fun fimDaBarra(teto: Int) = if (teto % 100 == 0) "${teto / 100} mA" else mostraCorrente(teto)

val COMO_SUBIR = "Arraste a alça da barra até a corrente que quer. Tocar na barra não muda nada. Para cima, ela sobe aos poucos e só durante a contração. Para baixo, muda na hora. O + soma ${junto(Controle.PASSO)}; do zero, pede ${junto(Controle.MINIMA)}. O valor grande é o da contração. O deste instante segue as rampas e vai a zero no descanso."
/** Número e unidade sempre na mesma linha. */
private fun junto(corrente: Int) = mostraCorrente(corrente).replace(' ', '\u00A0')

/** Sempre à vista numa sessão por toque, antes dos canais: se surgisse no meio, os botões fugiriam do dedo. */
fun porToque(botoes: Int) = "Cada contração espera um toque ${if (botoes == 1) "no botão" else "num dos botões"} acima de Parar todos. A corrente só sobe durante a contração."
/** Abaixo disso a placa nem sempre percebe: o silêncio dela não quer dizer que o eletrodo está preso. */
const val POUCO_PARA_SABER = "Abaixo de 7 mA o aparelho pode não perceber um eletrodo solto."

/** Os títulos mais longos com o estímulo ligado, numa sessão por toque e no ciclo que se repete. */
const val ESPERANDO = "Esperando seu toque"
/** Cabe no lugar do de cima. */
const val LENDO = "Lendo o músculo"
const val EM_ZERO = "Ligado, em zero"
const val ENCERRANDO = "Encerrando pela rampa"

const val ESTADO_MAIS_LONGO = "Eletrodo solto: canal zerado"

fun estadoDoCanal(v: Vista, c: Int): String {
    val k = v.estado?.canais?.get(c) ?: return ""
    return when {
        v.conferindo -> "Parado"
        v.fase == Fase.ARMADO -> "Armado, em zero"
        v.fase?.emSessao != true -> "Desligado"
        k.solto -> ESTADO_MAIS_LONGO
        k.saturado -> "Saída no limite de tensão"
        v.fase == Fase.TERMINANDO -> "Encerrando"
        v.emVigor?.porToque == true -> (if (k.noTempoLigado) "Contraindo" else if (v.contraindo(c)) "Vai contrair" else if (k.faltaS > 0) "Descanso, ${k.faltaS} s" else "Pronto") + if (v.corrente[c] == 0) ", em zero" else ""
        v.corrente[c] == 0 -> "Em zero"
        k.noTempoLigado -> "Contraindo"
        k.faltaS > 0 -> "Em repouso, ${k.faltaS} s"
        else -> "Em repouso"
    }
}

/** De onde veio cada valor, sempre dito na conferência. */
fun origemDoValor(e: Escolha, c: Campo) = e.procedencia(c) ?: when {
    e.ajustes[c] == null -> if (e.registro.livre) "Falta digitar." else "Não informado no estudo. Falta digitar."
    e.registro.livre -> "Digitado por você."
    else -> "Valor do estudo."
}

private fun s(v: Int) = Campo.LIGADO.comUnidade(v).replace(' ', '\u00A0')

/** O ciclo em palavras, para quem não vê o desenho. */
fun cicloEmPalavras(a: Ajustes): String? {
    val c = a.ciclo ?: return null
    if (a.porToque) return "Cada toque pede uma contração de ${s(a.ligado!!)}. Depois vem um descanso de ao menos ${s(a.repouso!!)}."
    return "Cada ciclo dura ${s(c)}: ${s(a.ligado!!)} ligado e ${s(a.repouso!!)} de repouso."
}
fun canalEmPalavras(a: Ajustes, k: AjusteCanal): String? {
    val ligado = a.ligado ?: return null
    val partes = if (a.subida != null && a.descida != null && a.subida!! + a.descida!! <= ligado) ": sobe em ${s(a.subida!!)}, firme por ${s(ligado - a.subida!! - a.descida!!)}, desce em ${s(a.descida!!)}" else ""
    val liga = if (!a.porToque) "Liga em ${s(k.inicio)}" else if (k.inicio == 0) "Liga no toque" else "Liga ${s(k.inicio)} depois do toque"
    return "$liga e fica ${s(ligado)}$partes."
}

fun sinalEmPalavras(dbm: Int) = when { dbm >= -60 -> "Sinal forte: está perto"; dbm >= -78 -> "Sinal médio"; else -> "Sinal fraco: chegue mais perto" }

/** Com vírgula e [casas] casas. */
fun comVirgula(v: Double, casas: Int) = "%.${casas}f".format(java.util.Locale.ROOT, v).replace('.', ',')

/** O que acontece em cada passo do teste, na ordem de firmware/t2/nucleo/autoteste.c. A placa que lê o músculo confere o leitor no mesmo passo 7. */
fun passoDoTeste(n: Int, leitor: Boolean = false) = when (n) {
    1 -> "Conferindo se os canais estão sem energia."
    2 -> "Conferindo a chave de energia."
    3 -> "Conferindo a proteção contra travamento."
    4 -> "Conferindo o botão de parada."
    5 -> "Ligando um canal."
    6 -> "Conferindo a corrente pedida e o aviso de saída aberta."
    7 -> "Conferindo a proteção contra pulsos demais" + if (leitor) " e o leitor do músculo." else "."
    8 -> "Conferindo a proteção contra pulso longo."
    9 -> "Conferindo se o canal volta a funcionar."
    else -> "Começando."
}

fun falhouNoTeste(motivo: Int) = motivo == Motivo.SEM_PARADA_NO_TESTE || motivo in 41..55

/* ---- leitura do músculo: só com a placa que tem leitor ---- */

/** Os movimentos do programa em uso, na ordem dos botões. */
val Tela.movimentos: List<String> get() { val a = ajustes ?: return emptyList(); val p = escolha?.registro ?: return emptyList(); return a.botoes.indices.map { p.movimento(a, it) } }

/** A pessoa escolhida e o que ela já aprendeu neste programa. */
fun quemAprendeu(t: Tela): String {
    val p = t.quem ?: return "Nenhuma pessoa escolhida. $SO_POR_TOQUE"
    val (sim, nao) = t.movimentos.indices.partition { t.ponto(it) != null }
    fun nomes(l: List<Int>) = l.joinToString(", ") { t.movimentos[it] }
    return "${p.nome}. " + if (sim.isEmpty()) "Nada aprendido neste programa. $SO_POR_TOQUE" else "Aprendido: ${nomes(sim)}." + if (nao.isEmpty()) "" else " Falta: ${nomes(nao)}."
}
private const val SO_POR_TOQUE = "As contrações são só por toque."

/** Algum ponto deste programa é de outro dia. Nulo: nenhum. */
fun aprendaDeNovo(t: Tela, agora: Long): String? = t.movimentos.indices.firstNotNullOfOrNull { b -> t.ponto(b)?.let { conselho(it, agora) } }
/** O que [Ponto.idade] aconselha depois da data. */
private fun conselho(p: Ponto, agora: Long) = p.idade(agora).substringAfter(". ", "").ifEmpty { null }

/** Um ponto em uma frase: de onde vem e onde está entre os dois níveis aprendidos. */
fun pontoEmPalavras(p: Ponto) = "Canal lido: ${p.canal + 1}. Ponto em ${microvolts(p.gatilho)}, entre ${microvolts(p.repouso)} no repouso e ${microvolts(p.esforco)} no esforço."
/** De décimos de µV. */
fun microvolts(n: Int) = (if (n < 1000) comVirgula(n / 10.0, 1) else "${(n + 5) / 10}") + "\u00A0µV"

/** O que a barra do sinal mostra, em número. Vazio: ainda não dá para dizer. */
fun sinalEmNumero(v: Vista): String {
    val n = v.nivel ?: return ""; val ponto = v.janela!!.gatilho
    return if (ponto == 0) microvolts(n) else if (n < 10 * ponto) "${100 * n / ponto}% do ponto" else "${n / ponto} vezes o ponto"
}
const val SINAL_MAIS_LONGO = "88 vezes o ponto"

/** A ordem do momento em duas partes: a que se lê de longe e o resto. */
fun partes(ordem: String): Pair<String, String> { for (o in listOf(FORCA, "Relaxe")) if (ordem.startsWith(o)) return o to ordem.removePrefix(o).trimStart(',', ' '); return ordem to "" }
const val FORCA = "Faça força"

/** Para aprender ou experimentar, falta isto: o que fazer e por quê. Nulo: nada falta. */
fun faltaParaAprender(t: Tela): Pair<String, String>? {
    val v = t.vista
    return when {
        v.ligacao == Ligacao.CONECTADA && v.estado?.fase?.emSessao == true -> "Com o estímulo ligado não dá para aprender." to "Pare tudo e arme de novo."
        t.quem == null -> "Escolha a pessoa." to "O que a placa aprender fica guardado para ela, só neste celular."
        v.fase == Fase.ARMADO -> null
        else -> "Arme a sessão para aprender." to listOfNotNull(faltaNoAparelho(v, paraArmar = true), NADA_CONTRAI).joinToString(" ")
    }
}
private const val NADA_CONTRAI = "Nada contrai enquanto a placa aprende."
/** O começo, quando nada falta e nada aconteceu ainda. */
val COMO_APRENDER = "Pronto para aprender." to "Toque em \"Aprender\" no movimento. Leva de 31 a 45 s: descanso e três esforços, e a tela diz a hora de cada um. $NADA_CONTRAI"

/** Por que a pessoa não pode mudar agora. Nulo: pode. */
fun porqueNaoTroca(t: Tela): String? = when {
    t.podeTrocar -> null
    !t.leitorLivre -> ESPERE_A_LEITURA
    else -> "Durante a sessão a pessoa não muda. Pare para trocar."
}

const val ESPERE_A_LEITURA = "Espere a leitura acabar, ou cancele."

/** Em sessão, o que fazer enquanto não há recado nem leitura. */
fun dicaDoEsforco(t: Tela): String = when {
    !t.vista.podeEscolherEsforco -> ""
    !t.vista.porEsforco -> "Escolha \"Por esforço\" para o botão do movimento esperar a sua força."
    else -> "Toque no movimento, relaxe e espere \"$FORCA\"." + if (t.movimentos.indices.any { t.ponto(it) == null }) " O botão que diz \"Por toque\" contrai na hora." else ""
}
