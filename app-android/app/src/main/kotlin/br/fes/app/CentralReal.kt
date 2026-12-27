package br.fes.app

import br.fes.nucleo.Ajustes
import br.fes.nucleo.CANAIS
import br.fes.nucleo.Chave
import br.fes.nucleo.Controle
import br.fes.nucleo.Desfecho
import br.fes.nucleo.Escolha
import br.fes.nucleo.Evento
import br.fes.nucleo.Fase
import br.fes.nucleo.Ligacao
import br.fes.nucleo.Parada
import br.fes.nucleo.Ponto
import br.fes.nucleo.Programas
import br.fes.nucleo.Vista
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/** Liga as telas, o [Controle], o rádio e os arquivos. Uma por processo, sempre na linha principal.
    Nada aqui arma, inicia ou reconecta por conta própria. A corrente só sobe até onde a pessoa pediu, com a tela à vista: ver [Controle.leva]. */
class CentralReal(private val sistema: Sistema, private val guarda: Guarda) : Central, Demonstracao {
    private val celular = guarda.celular(sistema::sorteia)
    private var prefs = guarda.preferencias()
    private var chave = guarda.chave()
    /** Conversa com a caixa de verdade. Continua existindo sem ligação, porque lembra se ela ficou com energia. */
    private var aparelho = chave?.let(::novoControle)
    /** Com quem se fala agora: o aparelho ou a caixa fictícia. */
    private var controle = aparelho
    private var transporte: Transporte? = null
    private var tentando: String? = null                        /* endereço da ligação atual */
    private var fechaAte: Long? = null                          /* esperando a parada ser confirmada para desligar */
    private var semConversa = 0L                                /* desde quando se espera a primeira resposta */
    private var escolhaAntes: Escolha? = null                   /* a de verdade, enquanto dura a demonstração */
    private var sai: (Evento) -> Boolean = { false }            /* quando o aviso da tela perde o sentido e sai sozinho */
    private var naFila: Pair<Aviso, (Evento) -> Boolean>? = null    /* o comum mais novo, à espera de a pessoa fechar o grave */
    private var busca = 0
    private val vistos = LinkedHashMap<String, Achado>()
    private var listaMarcada = false
    private var registroMarcado = false
    private var deTeste: ((Ouvinte) -> Transporte)? = null

    private val _tela = MutableStateFlow(Tela(escolha = prefs.ultima?.let(prefs.escolhas::get), registro = guarda.registro(), esquerda = prefs.esquerda, pessoas = prefs.pessoas, pessoa = prefs.pessoa))
    override val tela: StateFlow<Tela> = _tela.asStateFlow()

    private val agora get() = _tela.value
    private val demo get() = agora.modo == Modo.DEMONSTRACAO
    /** Pode haver energia na caixa de verdade, com ou sem ligação. */
    private val duvida get() = aparelho?.vista?.podeParar == true
    private val emUso get() = transporte != null && controle?.vista?.let { it.ligacao == Ligacao.CONECTADA && it.podeParar } == true

    init { confereRadio() }

    private fun novoControle(k: Chave) = Controle(k, celular, sistema::sorteia, sistema::agora, { l, u -> transporte?.escreve(l, u) }, ::aconteceu)

    private fun publica(muda: Tela.() -> Tela = { this }) {
        val v = controle?.vista ?: Vista(); val t = agora.muda()
        _tela.value = t.copy(vista = v, numero = chave?.numero, conhecido = chave != null && (deTeste != null || prefs.endereco != null), recado = t.recado.takeIf { v.desfecho != null })
    }

    private inline fun ordem(f: Controle.() -> Boolean): Boolean = (controle?.f() ?: false).also { publica() }

    /* ---- aparelho ---- */

    override fun guardaChave(texto: String): Boolean {
        val nova = Chave.le(texto) ?: return false
        if (emUso) return false
        if (chave?.texto() == nova.texto()) { fecha(); return true }
        if (duvida) return false
        fecha()
        if (chave?.numero != nova.numero) prefere { copy(endereco = null) }
        deTeste = null
        trocaChave(nova)
        if (guarda.chave(nova)) anota("O código do aparelho foi guardado.")
        else mostra(Aviso("O código não ficou guardado", "Dá para usar agora. Ao abrir o app de novo, será preciso ler o código outra vez.", false), som = false)
        return true
    }

    override fun esqueceAparelho(): Boolean {
        if (chave == null || emUso || duvida) return false
        fecha()
        if (!guarda.apagaChave()) return false
        prefere { copy(endereco = null) }
        deTeste = null
        trocaChave(null)
        anota("O aparelho foi esquecido.")
        return true
    }

    private fun trocaChave(k: Chave?) { chave = k; aparelho = k?.let(::novoControle); controle = aparelho; publica() }

    override fun confereRadio() {
        val r = if (deTeste != null) Radio.PRONTO else sistema.radio()
        if (r != Radio.PRONTO) {
            paraDeProcurar()
            if (agora.modo == Modo.APARELHO) fecha(if (r == Radio.DESLIGADO) "O Bluetooth do celular foi desligado." else "O app ficou sem permissão de usar o Bluetooth.")
        }
        publica { copy(radio = r) }
    }

    override fun procura() {
        confereRadio()
        if (agora.radio != Radio.PRONTO || agora.procurando || transporte != null) return
        vistos.clear()
        if (deTeste != null) { publica { copy(achados = listOf(Achado(ENDERECO_TESTE, "Placa simulada", 0, true))) }; return }
        publica { copy(procurando = true, procurou = false, achados = emptyList()) }
        val esta = ++busca
        sistema.procura({ if (esta == busca) achou(it) }) {
            if (esta == busca) { paraDeProcurar(); mostra(Aviso("A busca não começou", "Espere meio minuto e procure de novo. Se repetir, desligue e ligue o Bluetooth do celular.", false), som = false) }
        }
        sistema.depois(BUSCA_MS) { if (esta == busca) { paraDeProcurar(); publica { copy(procurou = true) } } }
    }

    override fun paraDeProcurar() {
        if (!agora.procurando) return
        busca++
        sistema.paraDeProcurar()
        publica { copy(procurando = false, achados = ordenados()) }
    }

    private fun achou(a: Achado) {
        val v = vistos[a.endereco]
        /* o maior sinal já visto, e não o último, para a lista não ficar trocando de ordem debaixo do dedo */
        vistos[a.endereco] = if (v == null) a else Achado(a.endereco, a.nome ?: v.nome, maxOf(a.sinal, v.sinal), a.parece || v.parece)
        if (listaMarcada) return
        listaMarcada = true
        sistema.depois(LISTA_MS) { listaMarcada = false; if (agora.procurando) publica { copy(achados = ordenados()) } }
    }
    private fun ordenados() = vistos.values.sortedWith(compareByDescending<Achado> { it.parece }.thenByDescending { it.sinal })

    override fun liga(endereco: String) {
        val c = aparelho ?: return
        if (transporte != null) return
        confereRadio()
        if (agora.radio != Radio.PRONTO) return
        paraDeProcurar()
        tentando = endereco
        publica { copy(procurou = false) }
        comeca(Modo.APARELHO, c) { deTeste?.invoke(it) ?: sistema.transporte(endereco, it) }
        if (!sistema.ficaLigado()) anota("O Android não deixou o app ficar ativo com a tela apagada. Mantenha o app na tela.", true)
    }

    override fun reconecta() { liga(if (deTeste != null) ENDERECO_TESTE else prefs.endereco ?: return) }

    /** A caixa fictícia tem chave, escolha e conversa próprias: nada do que se faz nela fica para o aparelho. */
    override fun demonstracao(comLeitor: Boolean) {
        if (transporte != null || duvida) return
        paraDeProcurar()
        tiraAviso()                                             /* o que é do aparelho de verdade está no registro */
        val k = Chave(sistema.sorteia(8), sistema.sorteia(16))
        escolhaAntes = agora.escolha
        publica { copy(pessoas = emptyList(), pessoa = null) }
        comeca(Modo.DEMONSTRACAO, novoControle(k)) { TransporteDemo(k, sistema, comLeitor, it) }
    }

    private fun comeca(modo: Modo, c: Controle, cria: (Ouvinte) -> Transporte) {
        lateinit var t: Transporte
        t = cria(object : Ouvinte {
            override fun abriu() {
                if (transporte !== t) return
                semConversa = sistema.agora()
                c.conectou()
                publica { copy(ligando = false) }
                bate(t, c)
            }
            override fun recebeu(b: ByteArray) { if (transporte === t) { c.recebe(b); publica() } }
            override fun caiu(porque: String) { if (transporte === t) fecha(porque) }
        })
        controle = c
        transporte = t
        publica { copy(modo = modo, ligando = true, travado = true) }
        anota(if (modo == Modo.DEMONSTRACAO) "Começou." else "Conectando.")
        t.abre()
    }

    private fun bate(t: Transporte, c: Controle) {
        if (transporte !== t) return
        c.tique()
        val v = c.vista
        val ate = fechaAte
        /* espera o estado, e não só a resposta: sem ele a queda contaria como em uso */
        if (ate != null && (!v.podeParar || sistema.agora() >= ate)) { fecha(); return }
        if (v.ligacao != Ligacao.ABRINDO || v.recusa != null) semConversa = sistema.agora()
        else if (sistema.agora() - semConversa >= MUDO_MS) {
            semConversa = Long.MAX_VALUE                        /* uma vez só */
            mostra(Aviso("O aparelho não respondeu", "O Bluetooth ligou, mas não houve resposta. Confira se é a caixa certa, se ela está ligada e se o código lido é o dela.", false), som = false, sai = ::conectou)
        }
        publica()
        sistema.depois(TIQUE_MS) { bate(t, c) }
    }

    /** Com energia nas saídas, primeiro para e espera a confirmação por um momento. */
    override fun desliga() {
        if (transporte == null || fechaAte != null) return
        if (!emUso) { fecha(); return }
        fechaAte = sistema.agora() + DESPEDIDA_MS
        if (controle?.vista?.parada?.pedindo != true) parar()
    }

    /** Único lugar que encerra uma ligação, seja qual for a causa. [porque] nulo: a pessoa pediu. */
    private fun fecha(porque: String? = null) {
        val t = transporte ?: return
        transporte = null; fechaAte = null
        t.fecha()
        controle?.caiu()
        anota(if (porque != null) "Sem conexão. $porque" else if (demo) "Terminou." else "Desconectado.")
        if (porque != null) mostra(Aviso("Sem conexão com o aparelho", porque, false), som = false, sai = ::conectou)
        if (demo) { tiraAviso(); publica { copy(escolha = escolhaAntes, pessoas = prefs.pessoas, pessoa = prefs.pessoa, forca = emptySet()) } }
        controle = aparelho
        publica { copy(modo = Modo.NENHUM, ligando = false, travado = true) }
    }

    /** Só a variante de testes chama: troca o rádio por outro caminho, com uma chave de mentira que não vai para o disco. */
    internal fun usaTeste(k: Chave, cria: (Ouvinte) -> Transporte) {
        if (emUso) return
        fecha()
        deTeste = cria
        trocaChave(k)
        reconecta()
    }

    /* ---- programa e ajustes ---- */

    private val podeMexer get() = controle?.vista?.podeProgramar ?: true

    private fun grava(e: Escolha, travado: Boolean = agora.travado): Boolean {
        if (!demo) prefere { copy(ultima = Guarda.nome(e), escolhas = escolhas + (Guarda.nome(e) to e)) }
        publica { copy(escolha = e, travado = travado) }
        return true
    }

    private fun prefere(muda: Preferencias.() -> Preferencias) {
        val p = prefs.muda()
        if (p == prefs) return
        prefs = p
        sistema.noDisco { guarda.preferencias(p) }
    }

    /** Volta ao que a pessoa já tinha digitado neste programa e etapa. As áreas são dos eletrodos dela e seguem as de agora. */
    override fun escolhe(programa: String, etapa: Int): Boolean {
        if (!podeMexer || Programas.todos.none { it.codigo == programa }) return false
        val nova = Programas.escolhe(programa, etapa, agora.escolha)
        val antiga = (if (demo) null else prefs.escolhas[Guarda.nome(nova)]) ?: return grava(nova, travado = true)
        val canais = antiga.ajustes.canais.zip(nova.ajustes.canais) { a, n -> a.copy(areaCm2 = n.areaCm2 ?: a.areaCm2) }
        return grava(antiga.copy(ajustes = antiga.ajustes.copy(canais = canais)), travado = true)
    }

    override fun destrava(sim: Boolean): Boolean {
        if (agora.escolha == null || sim && !podeMexer) return false
        publica { copy(travado = !sim) }
        return true
    }

    override fun muda(a: Ajustes): Boolean {
        val e = agora.escolha ?: return false
        fun semAreas(x: Ajustes) = x.copy(canais = x.canais.map { it.copy(areaCm2 = null) })
        if (!podeMexer || a.canais.size != CANAIS || agora.travado && semAreas(a) != semAreas(e.ajustes)) return false
        return grava(e.copy(ajustes = a))
    }

    override fun leituraDaFase(us: Int): Boolean {
        val e = agora.escolha ?: return false
        if (!podeMexer || (us to true) !in e.registro.opcoesFase) return false
        return grava(e.copy(ajustes = e.ajustes.copy(fase = us), faseEscolhida = us))
    }

    override fun voltaAoEstudo(): Boolean {
        val e = agora.escolha ?: return false
        return podeMexer && !agora.travado && !e.registro.livre && grava(e.volta(), travado = false)
    }

    /* ---- sessão ---- */

    override fun parar() { ordem { parar() } }
    override fun testar() = ordem { testar() }
    override fun armar(): Boolean { val a = agora.escolha?.ajustes ?: return false; return ordem { armar(a) } }
    override fun iniciar() = ordem { iniciar() }
    override fun reconhecer() = ordem { reconhecer() }
    override fun sobe(canal: Int) = ordem { canal in 0 until CANAIS && sobe(canal) }
    override fun baixa(canal: Int) = ordem { canal in 0 until CANAIS && baixa(canal) }
    override fun zera(canal: Int) = ordem { canal in 0 until CANAIS && zera(canal) }
    override fun pega(canal: Int) = ordem { canal in 0 until CANAIS && pega(canal) }
    override fun leva(canal: Int, corrente: Int) = ordem { canal in 0 until CANAIS && leva(canal, corrente) }
    override fun larga(canal: Int) { if (canal in 0 until CANAIS) ordem { larga(canal); true } }
    override fun desiste(canal: Int) { if (canal in 0 until CANAIS) ordem { desiste(canal); true } }
    override fun paraDeSubir() { ordem { paraDeSubir(); true } }
    override fun contrai(botao: Int) = ordem { contrai(botao) }
    override fun solta() = ordem { solta() }
    override fun calibra(mv: Int) = ordem { calibrar(mv) }

    /* ---- leitura do músculo ---- */

    override fun ensina(botao: Int) = agora.quem != null && ordem { ensinar(botao) }
    override fun experimenta(botao: Int) = comPonto(botao) { p, s -> experimentar(botao, p, s) }
    override fun porEsforco(sim: Boolean) = (!sim || agora.temEsforco) && ordem { porEsforco(sim) }
    override fun escuta(botao: Int) = comPonto(botao) { p, s -> escutar(botao, p, s) }
    override fun cancela() = ordem { cancelar() }
    private inline fun comPonto(b: Int, f: Controle.(Ponto, Int) -> Boolean): Boolean { val p = agora.ponto(b) ?: return false; return ordem { f(p, agora.quem!!.janela) } }

    override fun novaPessoa(nome: String): Boolean {
        if (!agora.podeTrocar || Pessoa.problema(nome, agora.pessoas) != null) return false
        return Pessoa(Pessoa.limpa(nome)).let { gente(agora.pessoas + it, it.nome) }
    }
    override fun escolhePessoa(nome: String) = agora.podeTrocar && agora.pessoas.any { it.nome == nome } && gente(agora.pessoas, nome)
    override fun apagaPessoa(nome: String): Boolean {
        if (!agora.podeTrocar || agora.pessoas.none { it.nome == nome }) return false
        return gente(agora.pessoas.filter { it.nome != nome }, agora.pessoa.takeIf { it != nome })
    }
    override fun mudaJanela(segundos: Int): Boolean { val p = agora.quem ?: return false; return agora.leitorLivre && segundos in Ponto.JANELAS && refaz(p.copy(janela = segundos)) }
    override fun maisFacil(botao: Int) = ajusta(botao, Ponto::maisFacil)
    override fun maisDificil(botao: Int) = ajusta(botao, Ponto::maisDificil)
    private fun ajusta(b: Int, passo: (Ponto) -> Ponto?): Boolean {
        val p = agora.quem ?: return false; val novo = agora.ponto(b)?.let(passo) ?: return false
        return agora.leitorLivre && refaz(p.copy(pontos = p.pontos + (agora.chave(b)!! to novo)))
    }

    /** Único lugar que muda as pessoas. As da demonstração não vão para o disco. */
    private fun gente(pessoas: List<Pessoa>, pessoa: String?): Boolean {
        if (!demo) prefere { copy(pessoas = pessoas, pessoa = pessoa) }
        publica { copy(pessoas = pessoas, pessoa = pessoa, recado = recado.takeIf { pessoa == this.pessoa }) }
        return true
    }
    private fun refaz(p: Pessoa) = gente(agora.pessoas.map { if (it.nome == p.nome) p else it }, p.nome)

    /** Um pedido ao leitor acabou. O que foi aprendido fica guardado, e nada disto vai para o registro. */
    private fun acabou(d: Desfecho) {
        val p = agora.quem; val e = agora.escolha; val novo = d.ponto(System.currentTimeMillis()); var recado = d.recado
        if (p != null && e != null && novo != null) {
            val qual = Ponto.chave(e.programa, d.janela.canais)
            if (p.pontos[qual]?.let(novo::mudouMuito) == true) recado += " " + Ponto.BEM_DIFERENTE
            refaz(p.copy(pontos = p.pontos + (qual to novo)))
        }
        publica { copy(recado = recado) }
    }

    override fun botaoParada(apertado: Boolean) { (transporte as? TransporteDemo)?.aparelho?.botaoParada(apertado) }
    override fun eletrodoSolto(canal: Int, solto: Boolean) { if (canal in 0 until CANAIS) (transporte as? TransporteDemo)?.aparelho?.eletrodoSolto(canal, solto) }
    override fun fazForca(canal: Int, sim: Boolean) {
        if (canal !in 0 until CANAIS) return
        ((transporte as? TransporteDemo) ?: return).aparelho.fazForca(canal, sim)
        publica { copy(forca = if (sim) forca + canal else forca - canal) }
    }

    /* ---- tela, registro e avisos ---- */

    override fun fechaAviso() {
        controle?.entendi()
        val proximo = naFila
        tiraAviso()
        if (proximo != null) mostra(proximo.first, som = false, sai = proximo.second)
    }

    override fun jaApertei() { controle?.apertou(); tiraAviso() }

    private fun tiraAviso() { naFila = null; sai = { false }; sistema.cala(); publica { copy(aviso = null) } }

    private fun conectou(e: Evento) = e == Evento.Conectou
    private fun recomecou(e: Evento) = e is Evento.Mudou && e.para.fase == Fase.ARMADO

    override fun maoEsquerda(sim: Boolean) { prefere { copy(esquerda = sim) }; publica { copy(esquerda = sim) } }

    override fun limpaRegistro() { publica { copy(registro = emptyList()) }; marcaRegistro() }

    private fun anota(texto: String, grave: Boolean = false) {
        val t = if (demo) "Demonstração. $texto" else texto
        publica { copy(registro = (registro + Linha(System.currentTimeMillis(), t, grave)).takeLast(LINHAS)) }
        marcaRegistro()
    }
    private fun marcaRegistro() {
        if (registroMarcado) return
        registroMarcado = true
        sistema.depois(REGISTRO_MS) { registroMarcado = false; val l = agora.registro; sistema.noDisco { guarda.registro(l) } }
    }

    /** Um aviso comum não tira da tela um grave: toca, e espera a vez. [sai] diz com que acontecimento ele some sozinho. */
    private fun mostra(a: Aviso, som: Boolean = true, sai: (Evento) -> Boolean = ::recomecou) {
        val x = if (demo && !a.titulo.startsWith(DEMO)) a.copy(titulo = DEMO + a.titulo) else a
        if (agora.aviso?.grave == true && !x.grave) { if (som) naFila = x to sai }
        else { this.sai = sai; naFila = null; publica { copy(aviso = x) } }
        if (som) sistema.avisa(x, real = !demo)
    }

    /** O aviso que perdeu o sentido sai, e o que estava na fila aparece. */
    private fun arrumaAvisos(e: Evento) {
        if (naFila?.second?.invoke(e) == true) naFila = null
        if (agora.aviso == null || !sai(e)) return
        val proximo = naFila
        tiraAviso()
        if (proximo != null) mostra(proximo.first, som = false, sai = proximo.second)
    }

    /** Chamado de dentro do [Controle]: só anota e avisa, nunca manda ordem. */
    private fun aconteceu(e: Evento) {
        val v = controle?.vista ?: return
        if (e is Evento.Conectou && !demo && deTeste == null) prefere { copy(endereco = tentando) }
        if (e is Evento.Acabou) acabou(e.como)
        fraseDe(e, agora.escolha)?.let { anota(it.texto, it.grave) }
        arrumaAvisos(e)
        if (e is Evento.Caiu && v.parada == Parada.SEM_CONFIRMACAO) return   /* o aviso da parada já diz tudo */
        val a = avisoDe(e) ?: return
        mostra(a, sai = when {
            e is Evento.Caiu || e is Evento.ParadaMudou -> ::confirmou
            e is Evento.Mudou && e.para.fase == Fase.FALHA -> { x -> x is Evento.Mudou && x.para.fase != Fase.FALHA }
            e is Evento.SemResposta -> { x -> recomecou(x) || x is Evento.Mudou && x.para.fase != v.estado?.fase }
            else -> ::recomecou
        })
    }
    /** O aparelho disse que está sem energia. */
    private fun confirmou(e: Evento): Boolean { val v = controle?.vista ?: return false; return (e is Evento.Parou || e is Evento.Conectou || e == Evento.ParadaMudou(Parada.NENHUMA)) && v.atual && v.estado?.fase?.energizada == false }

    private companion object {
        const val TIQUE_MS = 50L
        const val BUSCA_MS = 20_000L
        const val LISTA_MS = 500L
        const val REGISTRO_MS = 300L
        const val DESPEDIDA_MS = 1500L
        const val MUDO_MS = 10_000L
        const val LINHAS = 500
        const val DEMO = "Demonstração. "
        const val ENDERECO_TESTE = "teste"
    }
}
