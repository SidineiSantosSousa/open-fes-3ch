package br.fes.app

/** O que se pode fazer com a caixa fictícia. Sem efeito fora de [Modo.DEMONSTRACAO]. */
interface Demonstracao {
    fun botaoParada(apertado: Boolean)
    fun eletrodoSolto(canal: Int, solto: Boolean)
}
