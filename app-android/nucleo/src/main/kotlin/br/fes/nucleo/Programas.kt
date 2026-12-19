package br.fes.nucleo

import kotlinx.serialization.Serializable

/** Uma etapa do estudo: troca parte dos valores do programa. */
class Etapa(val nome: String, val muda: (Ajustes) -> Ajustes)

/** Registro de um programa usado num estudo. Não é recomendação. Fontes em docs/programas-avc.md.
    Campo que o artigo não informou fica nulo. [faseImpressa]: duração escrita no artigo, sem dizer se é por fase ou do pulso inteiro. */
class Programa(
    val codigo: String, val nome: String, val fonte: String, val para: String, val dose: String, val resultado: String, val observacao: String?, val onde: String,
    val faseImpressa: Int?, val base: Ajustes, val etapas: List<Etapa> = emptyList(), val faixaFrequencia: IntRange? = null,
) {
    val livre get() = faseImpressa == null
    /** Os valores do estudo nesta etapa, sem a duração da fase, que a pessoa escolhe. */
    fun valores(etapa: Int): Ajustes = etapas.getOrNull(etapa)?.muda?.invoke(base) ?: base
    /** Leituras possíveis da duração impressa, da menor carga para a maior. O segundo valor diz se o aparelho aceita. */
    val opcoesFase: List<Pair<Int, Boolean>> get() = faseImpressa?.let { f -> listOf(f / 2, f).map { it to (it in Campo.FASE.min..Campo.FASE.max) } } ?: emptyList()
}

/** O que a pessoa escolheu e mudou. É isto que o celular guarda; a corrente nunca é guardada. */
@Serializable
data class Escolha(val programa: String, val etapa: Int = 0, val ajustes: Ajustes, /** Leitura escolhida da duração impressa. */ val faseEscolhida: Int? = null) {
    val registro: Programa get() = Programas.de(programa)
    val origem: Ajustes get() = registro.valores(etapa)
    /** Algum valor difere do estudo. Preencher um campo que o artigo deixou vazio também conta. */
    val alterada: Boolean get() = !registro.livre && (alterados().isNotEmpty() || canaisAlterados())

    fun alterados(): List<Campo> = if (registro.livre) emptyList() else Campo.entries.filter { c ->
        if (c == Campo.FASE) ajustes.fase != null && ajustes.fase != faseEscolhida else ajustes[c] != origem[c]
    }
    private fun canaisAlterados() = ajustes.canais.zip(origem.canais).any { (a, o) -> a.ativo != o.ativo || a.inicio != o.inicio }

    /** De onde veio o valor, para ficar sempre escrito ao lado dele. Nulo: é o valor do estudo, ou o campo está vazio. */
    fun procedencia(c: Campo): String? {
        val p = registro
        val v = ajustes[c]
        val o = origem[c]
        return when {
            p.livre -> null
            c == Campo.FASE && v == null -> "O estudo informa ${p.faseImpressa} µs. Falta escolher, em Ajustar, como usar esse valor."
            c == Campo.FREQUENCIA && p.faixaFrequencia != null -> (if (v == null) "Falta digitar." else "Escolhido por você.") + " O estudo usou de ${p.faixaFrequencia.first} a ${p.faixaFrequencia.last} Hz." +
                if (v != null && v !in p.faixaFrequencia) " Este valor está fora." else ""
            v == null -> null
            c == Campo.FASE && v == faseEscolhida -> "Escolhido por você. O estudo informa ${p.faseImpressa} µs, sem dizer se é por fase."
            c == Campo.FASE -> "Alterado por você. O estudo informa ${p.faseImpressa} µs."
            c == Campo.INTERVALO && v == o -> "Mínimo do aparelho. Não consta no estudo."
            c == Campo.INTERVALO || o == null -> "Escolhido por você. Não consta no estudo."
            v != o -> "Alterado por você. No estudo: ${c.comUnidade(o)}."
            else -> null
        }
    }

    /** O que a pessoa mudou neste canal em relação ao estudo. Nulo: nada. */
    fun mudouNoCanal(c: Int): String? {
        if (registro.livre) return null
        val a = ajustes.canais[c]; val o = origem.canais[c]
        return when {
            a.ativo && !o.ativo -> "Incluído por você. No estudo, este canal fica fora."
            !a.ativo && o.ativo -> "Tirado por você. No estudo, este canal faz parte."
            a.ativo && a.inicio != o.inicio -> "Começo alterado por você. No estudo: ${Campo.LIGADO.comUnidade(o.inicio)}."
            else -> null
        }
    }

    /** Volta aos valores do estudo, mantendo as áreas, que são dos eletrodos da pessoa. */
    fun volta(): Escolha = Programas.escolhe(programa, etapa, this)
}

object Programas {
    private const val S = 10                                   /* décimos por segundo */
    private fun canais(vararg c: Int, inicio: Map<Int, Int> = emptyMap()) = List(CANAIS) { AjusteCanal(ativo = it in c, inicio = inicio[it] ?: 0) }
    private fun valores(f: Int?, rampa: Int?, ligado: Int?, repouso: Int?, min: Int?, canais: List<AjusteCanal>) =
        Ajustes(f, null, Campo.INTERVALO.min, rampa?.times(S), rampa?.times(S), ligado?.times(S), repouso?.times(S), min, canais)
    private fun etapa(nome: String, rampa: Int, repouso: Int, min: Int) = Etapa(nome) { it.copy(subida = rampa * S, descida = rampa * S, repouso = repouso * S, sessao = min) }

    private const val RAMPAS = "O artigo não diz se as rampas estão dentro dos 5 s. Aqui contam como incluídas."
    private const val PARA1 = "AVC há 1 a 15 meses, 60 a 86 anos. Só participou quem já estendia o punho ao menos 5° por conta própria. A pessoa fazia força junto com o estímulo, além da fisioterapia. O descanso encurta ao longo das semanas."
    private const val EXTENSORES = "Canal 1: extensores do punho e dos dedos"
    private val ETAPAS1 = listOf(
        etapa("Sessões 1 e 2", 2, 25, 20), etapa("Sessão 3", 2, 25, 30), etapa("Semana 2", 1, 25, 30), etapa("Semana 3", 1, 20, 30),
        etapa("Semana 4", 1, 15, 30), etapa("Semanas 5 e 6", 1, 10, 30), etapa("Semanas finais", 1, 5, 30),
    )

    val LIVRE = Programa("livre", "Personalizado", "Sem estudo associado.", "Começa vazio. Todos os valores são digitados por você.", "", "", null, "Você escolhe os canais", null, Ajustes())

    val todos: List<Programa> = listOf(
        Programa("sentandreu35", "Abrir a mão e estender o punho, 35 Hz", "Sentandreu-Mañó e colegas, 2021. 61 pessoas analisadas; 21 receberam este programa.", PARA1, "3 sessões por semana, 8 semanas.",
            "Melhorou preensão e rigidez. A destreza com blocos não mudou mais que no grupo sem estímulo. O índice de atividades diárias subiu de forma clara só neste grupo; o artigo não compara 35 e 50 Hz diretamente.",
            RAMPAS, EXTENSORES, 300, valores(35, null, 5, null, null, canais(0)), ETAPAS1),
        Programa("sentandreu50", "Abrir a mão e estender o punho, 50 Hz", "Mesmo estudo de 2021, outro grupo. 61 pessoas analisadas; 20 receberam este programa.", PARA1, "3 sessões por semana, 8 semanas.",
            "Melhorou preensão e rigidez. A destreza com blocos não mudou mais que no grupo sem estímulo. O índice de atividades diárias subiu de forma clara só no grupo de 35 Hz; o artigo não compara 35 e 50 Hz diretamente.",
            RAMPAS, EXTENSORES, 300, valores(50, null, 5, null, null, canais(0)), ETAPAS1),
        Programa("rosewilliam", "Extensão lenta, rampas longas",
            "Rosewilliam e colegas, 2012. 90 pessoas recrutadas, 45 para este programa. 67 concluíram; houve 23 mortes, que os autores consideram sem relação com o estudo.",
            "AVC há até 6 semanas, sem função no braço.", "2 ou mais sessões por dia, 5 dias por semana, 6 semanas. Em média, só 28% das sessões previstas foram feitas.",
            "Pequeno ganho de força. A função do braço não melhorou mais que só com fisioterapia.", null, EXTENSORES, 300, valores(40, 6, 15, 15, 30, canais(0))),
        Programa("zhou", "Punho e depois mão", "Zhou e colegas, 2017. 36 pessoas analisadas; 18 receberam este programa.",
            "AVC de 2 semanas a 6 meses. São 10 min de punho, 5 min de descanso e 10 min de mão.", "10 sessões por semana, 4 semanas.",
            "Este grupo terminou atrás do outro, que era controlado pelo braço bom. Os grupos já começaram diferentes, e a função global da mão não foi avaliada. Não havia grupo sem estímulo.",
            "$RAMPAS O app não conduz a pausa de 5 min: punho e mão são duas sessões. Pulso longo: a saída pode chegar cedo ao limite de tensão.",
            "Canal 1: extensor do punho. Canal 2: extensores dos dedos e do polegar", 500, valores(50, 1, 5, 5, 10, canais(0)),
            listOf(Etapa("Punho") { it.copy(canais = canais(0)) }, Etapa("Mão") { it.copy(canais = canais(1)) })),
        Programa("stowe", "Extensores e flexores alternados",
            "Stowe e colegas, 2013. Estudo piloto, 18 participantes com AVC isquêmico; 12 na análise do reflexo. O número de pessoas nos testes de função não está claro no artigo.",
            "AVC há 1 a 10 anos. Cada contração tem 2 s de subida, 6 s firmes e 2 s de descida.", "1 sessão por dia, 10 dias.",
            "Ganho muito pequeno e em parte perdido em 2 semanas. O grupo de comparação só caminhava.",
            "Há uma contração a cada 30 s, ora de um canal, ora do outro. Cada canal descansa 50 s entre as suas.",
            "Canal 1: extensores. Canal 2: flexores, 30 s depois. Um de cada vez", 300, valores(40, 2, 10, 50, 30, canais(0, 1, inicio = mapOf(1 to 30 * S)))),
        Programa("wilson", "Extensão com descanso decrescente", "Wilson e colegas, 2016. 122 pessoas; 39 receberam este programa.",
            "AVC há até 6 meses. O estudo usou de 20 a 40 Hz, conforme o conforto.", "2 sessões por dia útil, 8 semanas. O descanso caía 5 s a cada 3 dias, aproximadamente.",
            "Sem diferença entre os três grupos. Os autores atribuem a melhora provavelmente à recuperação natural. Não havia grupo sem estímulo.",
            "O estudo não informou rampas nem uma frequência única. É preciso destravar e digitar.", EXTENSORES, 300, valores(null, null, 5, null, 40, canais(0)),
            listOf(20, 15, 10, 5).map { off -> Etapa("Descanso $off s") { it.copy(repouso = off * S) } }, 20..40),
        Programa("huang", "Extensão do punho, 10 s por 10 s", "Huang e colegas, 2021. 50 pessoas; 25 receberam este programa.",
            "AVC de 7 dias a 6 meses.", "5 sessões por semana, 3 semanas.",
            "No grupo deste programa, o teste de função do braço não melhorou de forma significativa. Sem diferença significativa de função entre os dois tipos de estímulo comparados. Não havia grupo sem estímulo.",
            "O estudo não informou rampas. É preciso destravar e digitar.", "Canal 1: extensor do punho", 200, valores(35, null, 10, 10, 20, canais(0))),
        LIVRE,
    )

    fun de(codigo: String): Programa = todos.firstOrNull { it.codigo == codigo } ?: LIVRE

    /** Começa um programa com os valores do estudo. As áreas já digitadas continuam. */
    fun escolhe(codigo: String, etapa: Int = 0, antes: Escolha? = null): Escolha {
        val p = de(codigo)
        val e = etapa.coerceIn(0, maxOf(0, p.etapas.size - 1))
        val v = p.valores(e)
        return Escolha(p.codigo, e, v.copy(canais = v.canais.mapIndexed { i, c -> c.copy(areaCm2 = antes?.ajustes?.canais?.getOrNull(i)?.areaCm2) }))
    }
}
