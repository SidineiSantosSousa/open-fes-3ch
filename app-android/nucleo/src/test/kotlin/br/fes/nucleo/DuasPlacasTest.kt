package br.fes.nucleo

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** O que vale com a T2 vale com a placa que lê o músculo: a mesma lista de testes, com a outra placa. */
class PlacaT3Test : PlacaVivaTest() {
    override fun bancada(ida: Int, volta: Int, f: Bancada.() -> Unit) = bancadaT3(ida, volta, f)
}

/** Com a T2 nada da leitura existe. Em todo teste com ela, a bancada também confere que nada aparece e que nenhuma ordem nova sai. */
class SemLeitorTest : ComPlaca() {
    @Test fun `placa sem leitor não mostra nem manda nada da leitura`() = bancada {
        fun nada(quando: String) {
            assertFalse(quando, vista.temLeitor || vista.podeEscolherEsforco || vista.podeCancelar || vista.sobra || (0 until CANAIS).any { vista.podeEnsinar(it) || vista.podeEscutar(it) }); assertNull(vista.ordemDaVez); assertNull(vista.nivel); assertEquals(0f, vista.barra, 0f)
            val l = linhas; for (b in 0 until CANAIS) assertFalse(quando, ensinar(b) || experimentar(b, ponto(b)) || escutar(b, ponto(b))); assertFalse(quando, porEsforco(true) || cancelar()); assertEquals(quando, l, linhas); assertFalse(vista.porEsforco)
        }
        nada("sem conexão"); pareia(); nada("conectado"); testado(); armado(umBotaoCada); nada("armado"); check(iniciar()); ate(600, "ativo") { vista.fase == Fase.ATIVO && vista.livre }; nada("em sessão")
        check(contrai(0)); ate(900, "contrair") { vista.podeSubir(0) }; nada("contraindo"); assertTrue("voltar para por toque vale sempre, e não faz nada", porEsforco(false)); check(parar()); ate(500, "parar") { vista.fase == Fase.ESPERA }; nada("parado")
    }

    /** Uma mensagem de leitura verdadeira para uma tela que não pediu nada: prova de vida, e mais nada. */
    @Test fun `leitura sem pedido não muda a tela`() = bancadaT3 {
        testado(); armado(umBotaoCada); check(ensinar(0)); ate(2000, "ler") { vista.leitura != null }; check(cancelar()); fim(300); val antes = vista; val n = eventos.size; soChega { it.tipo == Tipo.LEITURA }; anda(700); assertEquals(antes, vista); assertEquals(n, eventos.size)
    }
}
