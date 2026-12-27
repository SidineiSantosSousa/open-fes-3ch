package br.fes.app.telas

import br.fes.app.Achado
import br.fes.app.Aviso
import br.fes.app.Central
import br.fes.app.Demonstracao
import br.fes.app.Linha
import br.fes.app.Modo
import br.fes.app.Pessoa
import br.fes.app.Radio
import br.fes.app.Tela
import br.fes.nucleo.AjusteCanal
import br.fes.nucleo.Ajustes
import br.fes.nucleo.CanalEstado
import br.fes.nucleo.CanalLeitura
import br.fes.nucleo.Desfecho
import br.fes.nucleo.Escolha
import br.fes.nucleo.Estado
import br.fes.nucleo.Fase
import br.fes.nucleo.FaseLeitura
import br.fes.nucleo.Fim
import br.fes.nucleo.Janela
import br.fes.nucleo.Leitura
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Motivo
import br.fes.nucleo.Parada
import br.fes.nucleo.Pedido
import br.fes.nucleo.Ponto
import br.fes.nucleo.Programas
import br.fes.nucleo.Qualidade
import br.fes.nucleo.Recusa
import br.fes.nucleo.Vista
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update

/** Central de mentira: guarda o que foi pedido e só mexe no que não depende de aparelho. */
class FakeCentral(inicio: Tela = Tela()) : Central, Demonstracao {
    override val tela = MutableStateFlow(inicio)
    val pedidos = mutableListOf<String>()
    private fun pedido(s: String) = pedidos.add(s)

    override fun guardaChave(texto: String): Boolean { pedido("guardaChave"); if (!texto.startsWith("FES1:")) return false; tela.update { it.copy(numero = NUMERO) }; return true }
    override fun esqueceAparelho(): Boolean { tela.update { it.copy(numero = null, conhecido = false) }; return pedido("esqueceAparelho") }
    override fun confereRadio() { pedido("confereRadio") }
    override fun procura() { pedido("procura") }
    override fun paraDeProcurar() { pedido("paraDeProcurar") }
    override fun liga(endereco: String) { pedido("liga $endereco") }
    override fun reconecta() { pedido("reconecta") }
    override fun demonstracao(comLeitor: Boolean) { pedido(if (comLeitor) "demonstracao com leitor" else "demonstracao") }
    override fun desliga() { pedido("desliga") }
    override fun escolhe(programa: String, etapa: Int): Boolean { tela.update { it.copy(escolha = Programas.escolhe(programa, etapa, it.escolha), travado = true) }; return pedido("escolhe $programa $etapa") }
    override fun destrava(sim: Boolean): Boolean { tela.update { it.copy(travado = !sim) }; return pedido("destrava $sim") }
    override fun muda(a: Ajustes): Boolean { tela.update { it.copy(escolha = it.escolha!!.copy(ajustes = a)) }; return pedido("muda") }
    override fun leituraDaFase(us: Int): Boolean { tela.update { val e = it.escolha!!; it.copy(escolha = e.copy(ajustes = e.ajustes.copy(fase = us), faseEscolhida = us)) }; return pedido("leituraDaFase $us") }
    override fun voltaAoEstudo(): Boolean { tela.update { it.copy(escolha = it.escolha!!.volta()) }; return pedido("voltaAoEstudo") }
    override fun parar() { pedido("parar") }
    override fun testar() = pedido("testar")
    override fun armar() = pedido("armar")
    override fun iniciar() = pedido("iniciar")
    override fun reconhecer() = pedido("reconhecer")
    override fun sobe(canal: Int) = pedido("sobe $canal")
    override fun baixa(canal: Int) = pedido("baixa $canal")
    override fun zera(canal: Int) = pedido("zera $canal")
    /** Falso: a barra sai da mão, como depois de um "−" ou de um eletrodo solto. */
    var segura = true
    override fun pega(canal: Int): Boolean { pedido("pega $canal"); return tela.value.vista.podeArrastar(canal) }
    override fun leva(canal: Int, corrente: Int): Boolean { pedido("leva $canal $corrente"); if (segura) tela.update { it.copy(vista = it.vista.copy(destino = it.vista.destino.mapIndexed { i, x -> if (i == canal) corrente else x })) }; return segura }
    override fun larga(canal: Int) { pedido("larga $canal") }
    override fun desiste(canal: Int) { pedido("desiste $canal") }
    override fun paraDeSubir() { pedido("paraDeSubir") }
    override fun contrai(botao: Int) = pedido("contrai $botao")
    override fun solta() = pedido("solta")
    override fun calibra(mv: Int) = pedido("calibra $mv")
    override fun fechaAviso() { tela.update { it.copy(aviso = null) }; pedido("fechaAviso") }
    override fun jaApertei() { tela.update { it.copy(aviso = null, vista = it.vista.copy(parada = Parada.NENHUMA, incerto = false)) }; pedido("jaApertei") }
    override fun maoEsquerda(sim: Boolean) { tela.update { it.copy(esquerda = sim) }; pedido("maoEsquerda $sim") }
    override fun limpaRegistro() { tela.update { it.copy(registro = emptyList()) }; pedido("limpaRegistro") }
    override fun novaPessoa(nome: String): Boolean { tela.update { val p = Pessoa(Pessoa.limpa(nome)); it.copy(pessoas = it.pessoas + p, pessoa = p.nome) }; return pedido("novaPessoa") }
    override fun escolhePessoa(nome: String): Boolean { tela.update { it.copy(pessoa = nome) }; return pedido("escolhePessoa $nome") }
    override fun apagaPessoa(nome: String): Boolean { tela.update { it.copy(pessoas = it.pessoas.filter { p -> p.nome != nome }, pessoa = null) }; return pedido("apagaPessoa $nome") }
    override fun mudaJanela(segundos: Int): Boolean { tela.update { it.copy(pessoas = it.pessoas.map { p -> if (p.nome == it.pessoa) p.copy(janela = segundos) else p }) }; return pedido("mudaJanela $segundos") }
    override fun ensina(botao: Int) = pedido("ensina $botao")
    override fun experimenta(botao: Int) = pedido("experimenta $botao")
    override fun maisFacil(botao: Int) = pedido("maisFacil $botao")
    override fun maisDificil(botao: Int) = pedido("maisDificil $botao")
    override fun porEsforco(sim: Boolean): Boolean { tela.update { it.copy(vista = it.vista.copy(porEsforco = sim)) }; return pedido("porEsforco $sim") }
    override fun escuta(botao: Int) = pedido("escuta $botao")
    override fun cancela() = pedido("cancela")
    override fun fazForca(canal: Int, sim: Boolean) { tela.update { it.copy(forca = if (sim) it.forca + canal else it.forca - canal) }; pedido("fazForca $canal $sim") }
    override fun botaoParada(apertado: Boolean) { pedido("botaoParada $apertado") }
    override fun eletrodoSolto(canal: Int, solto: Boolean) { pedido("eletrodoSolto $canal $solto") }
}

/* Situações prontas. Números inventados só para os testes e as fotos de tela. */

const val NUMERO = "4f2a91c07be3d508"

/** Dois canais alternados, sem nada por preencher. */
val pronta: Escolha = Programas.escolhe("stowe").let { e ->
    e.copy(ajustes = e.ajustes.copy(fase = 150, canais = e.ajustes.canais.mapIndexed { i, c -> if (i < 2) c.copy(areaCm2 = 25) else c }), faseEscolhida = 150)
}

/** Dois movimentos, cada um com o seu botão: 5 s de contração e 10 s de descanso. */
val porToque: Escolha = Programas.escolhe("livre").let { e ->
    e.copy(ajustes = e.ajustes.copy(frequencia = 40, fase = 200, intervalo = 80, subida = 10, descida = 10, ligado = 50, repouso = 100, sessao = 30, porToque = true, canais = List(3) { AjusteCanal(it < 2, 25, 0, it) }))
}

fun canal(escolhida: Int = 0, agora: Int = 0, saturado: Boolean = false, solto: Boolean = false, ligado: Boolean = false, faltaS: Int = 0) = CanalEstado(escolhida, agora, saturado, solto, ligado, true, faltaS)

fun estado(
    fase: Fase, motivo: Int = Motivo.NENHUM, canalMotivo: Int? = null, passo: Int = 0, testeFeito: Boolean = true, parada: Boolean = false, espera: Int = 0, resta: Int = 0,
    canais: List<CanalEstado> = List(3) { canal() }, toque: Boolean = false, leitor: Boolean = false, lendo: Boolean = false,
) = Estado(fase, motivo, canalMotivo, passo, testeFeito, true, parada, false, espera, resta, 12_050, 12_010, if (fase.energizada) 11_980 else 20, 1234, 0, 2, canais, -12, toque, leitor, lendo)

fun vista(e: Estado, emVigor: Ajustes? = null) =
    Vista(Ligacao.CONECTADA, null, e, true, Parada.NENHUMA, null, emVigor, if (e.fase.emSessao) e.canais.map { it.escolhida } else List(3) { 0 })

fun tela(v: Vista = Vista(), escolha: Escolha? = pronta, modo: Modo = Modo.APARELHO) = Tela(vista = v, modo = modo, numero = NUMERO, conhecido = true, escolha = escolha)

/** Abrir, com os canais 1 e 2, e pegar, com o 3. */
val abrirEPegar: Escolha = Programas.escolhe("ramirez").let { e ->
    e.copy(ajustes = e.ajustes.copy(fase = 300, ligado = 50, repouso = 100, canais = e.ajustes.canais.map { it.copy(areaCm2 = 16) }))
}

/** O que a pessoa inventada já aprendeu: só o primeiro movimento. */
val pontoDeAbrir = Ponto(0, 184, 64, 523, System.currentTimeMillis())
val pessoaA = Pessoa("Pessoa A", mapOf("ramirez/1+2" to pontoDeAbrir))

object Cena {
    val primeira = Tela()
    val parado = tela(vista(estado(Fase.ESPERA, Motivo.PEDIDO_APP)))
    val semTeste = tela(vista(estado(Fase.ESPERA, testeFeito = false)))
    val armado = tela(vista(estado(Fase.ARMADO, resta = 1800), pronta.ajustes))
    val zero = tela(vista(estado(Fase.ATIVO, resta = 1800), pronta.ajustes))
    val ativo = tela(vista(estado(Fase.ATIVO, resta = 1104, canais = listOf(canal(1250, 800, ligado = true), canal(900), canal())), pronta.ajustes))
    /** Barras com o ponto escolhido à frente da corrente, uma no tempo ligado e outra no repouso. */
    val subindo = tela(vista(estado(Fase.ATIVO, resta = 1104, canais = listOf(canal(1250, 1250, ligado = true), canal(900, faltaS = 4), canal())), pronta.ajustes).copy(destino = listOf(2000, 4800, null)))
    val saturado = tela(vista(estado(Fase.ATIVO, resta = 1104, canais = listOf(canal(1710, 1710, saturado = true, ligado = true), canal(0, 0, solto = true), canal())), pronta.ajustes))
    val terminando = tela(vista(estado(Fase.TERMINANDO, resta = 0, canais = listOf(canal(1250, 400, ligado = true), canal(900), canal())), pronta.ajustes))
    val semNoticia = ativo.copy(vista = ativo.vista.copy(ligacao = Ligacao.DESLIGADA, atual = false, incerto = true, emVigor = null, corrente = List(3) { 0 }), modo = Modo.NENHUM)
    val semConexao = tela(Vista(), modo = Modo.NENHUM)
    val conferindo = ativo.copy(vista = ativo.vista.copy(conferindo = true))
    val parando = ativo.copy(vista = ativo.vista.copy(parada = Parada.PEDINDO))
    val demorando = ativo.copy(vista = ativo.vista.copy(parada = Parada.DEMORANDO))
    val naoChegou = semNoticia.copy(vista = semNoticia.vista.copy(parada = Parada.NAO_CHEGOU))
    val falha = tela(vista(estado(Fase.FALHA, 24, 0, testeFeito = false)))
    fun teste(passo: Int, modo: Modo = Modo.APARELHO) = tela(vista(estado(Fase.TESTE, passo = passo, testeFeito = false)), modo = modo)
    val testeFalhou = tela(vista(estado(Fase.FALHA, 48, 1, testeFeito = false)))
    val paradaNaoVista = tela(vista(estado(Fase.ESPERA, 7, testeFeito = false)))
    val avisado = ativo.copy(aviso = Aviso("Canal 2: eletrodo solto", "O aparelho zerou a corrente deste canal. Pare tudo antes de mexer no eletrodo ou no cabo.", false))
    val recusado = tela(Vista(ligacao = Ligacao.ABRINDO, recusa = Recusa.APERTE_PAREAR))
    val busca = tela(Vista(), modo = Modo.NENHUM).copy(conhecido = false, procurando = true, achados = listOf(Achado("A", "PB-03F", -52, true), Achado("B", null, -84, false)))
    val naoAchou = busca.copy(procurando = false, procurou = true, achados = listOf(Achado("B", null, -84, false)))
    val semPermissao = semConexao.copy(radio = Radio.SEM_PERMISSAO)
    val bluetoothDesligado = semConexao.copy(radio = Radio.DESLIGADO)
    val demonstracao = ativo.copy(modo = Modo.DEMONSTRACAO, numero = null)
    val incompleto = tela(vista(estado(Fase.ESPERA)), Programas.escolhe("huang"))
    val livre = parado.copy(travado = false, escolha = pronta.copy(ajustes = pronta.ajustes.copy(frequencia = 35, canais = pronta.ajustes.canais.mapIndexed { i, c -> if (i == 1) c.copy(inicio = 120) else if (i == 2) AjusteCanal() else c })))
    private fun toque(vararg c: CanalEstado) = tela(vista(estado(Fase.ATIVO, resta = 1500, canais = c.toList() + canal(), toque = true), porToque.ajustes), porToque)
    val toquePronto = toque(canal(1200), canal(900))
    val toqueContraindo = toque(canal(1200, 1200, ligado = true, faltaS = 14), canal(900))
    val toqueDescanso = toque(canal(1200, faltaS = 8), canal(900))
    val toqueEscolhido = toquePronto.copy(vista = toquePronto.vista.copy(destino = listOf(1800, null, null)))
    val toqueParado = tela(vista(estado(Fase.ESPERA)), porToque)
    val registro = parado.copy(registro = listOf(
        Linha(1_797_600_000_000, "Conectou ao aparelho."), Linha(1_797_600_060_000, "O teste de partida começou."), Linha(1_797_600_110_000, "Parou. O teste de partida passou."),
        Linha(1_797_600_200_000, "A sessão começou. Corrente em zero."), Linha(1_797_600_320_000, "Canal 2: o aparelho avisou eletrodo solto e zerou a corrente pedida.", true),
        Linha(1_797_600_360_000, "Parar todos: pedido mandado."), Linha(1_797_690_000_000, "Conectou ao aparelho."),
    ))
    /* com a placa que lê o músculo */
    private fun comLeitor(fase: Fase, vararg c: CanalEstado, resta: Int = 1500, lendo: Boolean = false, pessoa: Pessoa? = pessoaA) =
        tela(vista(estado(fase, resta = resta, canais = List(3) { c.getOrElse(it) { canal() } }, toque = true, leitor = true, lendo = lendo), abrirEPegar.ajustes.takeIf { fase.energizada }), abrirEPegar).copy(pessoas = listOfNotNull(pessoa, Pessoa("Pessoa B")), pessoa = pessoa?.nome)
    /** Uma janela aberta: a fase, quanto falta e o nível no canal 1. Nível nulo: ainda não dá para dizer. */
    fun lendo(antes: Tela, pedido: Pedido, fase: FaseLeitura, falta: Int = 0, nivel: Int? = null, vez: Int = 0, botao: Int = 0): Tela {
        val canais = if (pedido == Pedido.APRENDER) abrirEPegar.ajustes.botoes[botao] else listOf(0); val ponto = if (pedido == Pedido.APRENDER) 0 else pontoDeAbrir.gatilho
        val leitura = Leitura(fase, Fim.NENHUM, 1, canais.sumOf { 1 shl it }, vez, falta, ponto, 0, nivel ?: 0, List(3) { CanalLeitura(nivel.takeIf { _ -> it == 0 }, 20, 1450, Qualidade.NADA, 0, 0, 0) })
        return antes.copy(vista = antes.vista.copy(estado = antes.vista.estado!!.copy(lendo = true), janela = Janela(pedido, botao, canais, ponto, maxOf(320, nivel ?: 0)), leitura = leitura, desfecho = null), recado = null)
    }
    /** A mesma janela, já fechada, com o recado que ela deixou. */
    fun acabou(antes: Tela, fim: Fim, seguidas: Int = 1, pico: Int = 129, qualidades: List<Qualidade> = List(3) { Qualidade.BOM }): Tela {
        val leitura = Leitura(FaseLeitura.PARADO, fim, 2, 0, 0, 0, pontoDeAbrir.gatilho, 0, pico, List(3) { CanalLeitura(null, 20, 1450, qualidades[it], 64, if (it == 0) 523 else 300, 184) })
        val como = Desfecho(antes.vista.janela!!, fim, leitura, seguidas)
        return antes.copy(vista = antes.vista.copy(estado = antes.vista.estado!!.copy(lendo = false), janela = null, leitura = null, desfecho = como), recado = como.recado)
    }
    private val desligada = Fase.ESPERA
    val musculoSemPessoa = comLeitor(desligada, resta = 0, pessoa = null)
    val musculoParado = comLeitor(desligada, resta = 0)
    val musculoArmado = comLeitor(Fase.ARMADO, resta = 1800)
    val aprendendoEspere = lendo(musculoArmado, Pedido.APRENDER, FaseLeitura.PREPARA)
    val aprendendoRelaxe = lendo(musculoArmado, Pedido.APRENDER, FaseLeitura.DESCANSO, 42, 58)
    val aprendendoForca = lendo(musculoArmado, Pedido.APRENDER, FaseLeitura.ESFORCO, 31, 487, 2)
    val aprendendoSolta = lendo(musculoArmado, Pedido.APRENDER, FaseLeitura.DESCANSO, 0, 143, 2)
    val aprendeu = acabou(aprendendoForca, Fim.APRENDEU)
    val naoAprendeu = acabou(aprendendoForca, Fim.NAO_APRENDEU, qualidades = listOf(Qualidade.REDE, Qualidade.ESCALA, Qualidade.NADA))
    val experimentando = lendo(musculoArmado, Pedido.EXPERIMENTAR, FaseLeitura.ESCUTA, 38, 201)
    val esforcoToque = comLeitor(Fase.ATIVO, canal(1200), canal(1000), canal(900))
    val esforcoPronto = esforcoToque.copy(vista = esforcoToque.vista.copy(porEsforco = true))
    val escutandoEspere = lendo(esforcoPronto, Pedido.ESCUTAR, FaseLeitura.PREPARA)
    val escutandoRelaxe = lendo(esforcoPronto, Pedido.ESCUTAR, FaseLeitura.RELAXA, 71, 96)
    val escutandoForca = lendo(esforcoPronto, Pedido.ESCUTAR, FaseLeitura.ESCUTA, 38, 129)
    val esforcoTempo = acabou(escutandoForca, Fim.TEMPO, 3)
    val esforcoFio = acabou(escutandoForca, Fim.ESCALA)
    private val contraindo = estado(Fase.ATIVO, resta = 1490, canais = listOf(canal(1200, 1200, ligado = true, faltaS = 14), canal(1000, 1000, ligado = true, faltaS = 14), canal(900)), toque = true, leitor = true)
    val esforcoContraindo = acabou(escutandoForca, Fim.BASTOU).let { it.copy(vista = it.vista.copy(estado = contraindo)) }
    val esforcoTerminando = comLeitor(Fase.TERMINANDO, canal(1200, 400, ligado = true), canal(1000, 330, ligado = true), canal(900), resta = 0)
    /** Com outro programa, que se repete sozinho, não há o que escutar. */
    val musculoSemToque = parado.copy(vista = vista(estado(Fase.ESPERA, leitor = true)), pessoas = listOf(pessoaA), pessoa = pessoaA.nome)
    val doMusculo = mapOf(
        "musculoSemPessoa" to musculoSemPessoa, "musculoParado" to musculoParado, "musculoArmado" to musculoArmado, "aprendendoRelaxe" to aprendendoRelaxe, "aprendendoForca" to aprendendoForca, "aprendeu" to aprendeu, "naoAprendeu" to naoAprendeu,
        "experimentando" to experimentando, "esforcoToque" to esforcoToque, "esforcoPronto" to esforcoPronto, "escutandoRelaxe" to escutandoRelaxe, "escutandoForca" to escutandoForca, "esforcoTempo" to esforcoTempo, "esforcoContraindo" to esforcoContraindo,
        "esforcoTerminando" to esforcoTerminando, "esforcoAvisado" to escutandoForca.copy(aviso = avisado.aviso), "esforcoParando" to esforcoPronto.copy(vista = esforcoPronto.vista.copy(parada = Parada.PEDINDO, porEsforco = false)),
        "esforcoSemNoticia" to esforcoToque.copy(vista = esforcoToque.vista.copy(atual = false)), "musculoSemToque" to musculoSemToque,
    )
    val todas = doMusculo + mapOf(
        "primeira" to primeira, "parado" to parado, "semTeste" to semTeste, "armado" to armado, "ativo" to ativo, "subindo" to subindo, "saturado" to saturado, "terminando" to terminando,
        "semNoticia" to semNoticia, "semConexao" to semConexao, "conferindo" to conferindo, "parando" to parando, "demorando" to demorando, "naoChegou" to naoChegou, "falha" to falha, "teste" to teste(4),
        "avisado" to avisado, "recusado" to recusado, "busca" to busca, "demonstracao" to demonstracao, "incompleto" to incompleto, "livre" to livre,
        "toquePronto" to toquePronto, "toqueEscolhido" to toqueEscolhido, "toqueContraindo" to toqueContraindo, "toqueDescanso" to toqueDescanso, "toqueParado" to toqueParado,
    )
}
