//! O X: com pulsos, a janela só some com a parada confirmada pela placa. Sem confirmação, o segundo X fecha.

mod comum;
mod painel_mesa;

use comum::{Defeito, Rumo, segura};
use nucleo::painel::{Campo, Dialogo, Efeito, Gesto};
use nucleo::perfis::ARQUIVO;
use nucleo::quadro as q;
use painel_mesa::Mesa;

const X: Gesto = Gesto::Fecha { veto: true };

fn sumiu(m: &Mesa) -> bool {
    m.efeitos.contains(&Efeito::Some)
}

#[test]
fn o_x_espera_a_placa_parar() {
    let mut m = Mesa::pulsa();
    assert!(!m.faz(X));
    assert!(!sumiu(&m));
    m.anda(0.1);
    assert!(sumiu(&m), "{}", m.registro());
    m.parada();
}

#[test]
fn sem_resposta_da_placa_o_primeiro_x_nao_fecha() {
    let mut m = Mesa::pulsa();
    m.cabo.corta.set(true);
    assert!(!m.faz(X));
    m.anda(2.5);
    assert!(!sumiu(&m), "fechou sem a parada confirmada");
    assert!(m.v().parar.contains("NÃO CONFIRMADA"));
    assert_eq!(m.disse("Não fechei"), 1, "diz uma vez só\n{}", m.registro());
    assert!(m.faz(X), "o segundo X fecha");
    m.anda(0.5);
}

/// Com um PARAR ainda sem confirmação o X espera, mesmo sem este PC no comando: pode ser o celular com pulsos.
#[test]
fn parada_pendente_tambem_segura_o_x() {
    let mut m = Mesa::nova(false);
    m.abre();
    m.anda(0.6);
    m.cabo.corta.set(true);
    m.faz(Gesto::Parar);
    assert!(!m.faz(X));
    m.anda(0.5);
    assert!(!sumiu(&m), "fechou sem a parada confirmada");
    m.anda(0.7);
    assert!(m.registro().contains("Não fechei"));
    m.cabo.corta.set(false);
    m.anda(0.3);
    assert!(m.p.l.parada.is_none());
    assert!(!sumiu(&m), "desistiu de fechar: só com outro X");
    assert!(m.faz(X));
}

#[test]
fn largar_e_fechar_espera_a_confirmacao() {
    let mut m = Mesa::pulsa();
    m.cabo.corta.set(true);
    m.clica(Gesto::Comanda);
    assert!(!m.faz(X));
    m.anda(0.1);
    assert!(!sumiu(&m));
    m.cabo.corta.set(false);
    m.anda(0.3);
    m.parada();
    assert!(sumiu(&m), "confirmada, fecha");
}

#[test]
fn o_cabo_cai_ao_fechar() {
    let mut m = Mesa::pulsa();
    m.cabo.corta.set(true);
    assert!(!m.faz(X));
    m.anda(0.2);
    m.cabo.ao_ler.set(Defeito::Erro);
    m.anda(0.2);
    assert!(!sumiu(&m), "fechou com a parada sem confirmação");
    assert!(m.registro().contains("Não fechei"));
    assert!(m.faz(X));
}

#[test]
fn o_windows_desligando_nao_espera() {
    let mut m = Mesa::pulsa();
    let marca = m.cabo.quantas();
    assert!(m.faz(Gesto::Fecha { veto: false }));
    assert!(m.cabo.tipos(marca).contains(&q::PARAR), "mas manda parar antes");
    m.cabo.passa(20);
    m.parada();
}

/// O PARAR do X descobre que o cabo caiu: com a sequência viva também não fecha sem confirmação.
#[test]
fn com_sequencia_e_o_cabo_caindo() {
    let mut m = Mesa::testada(false);
    m.sequencia("corrente 1 2\nespera 50\n");
    m.confirma();
    m.clica(Gesto::Arma);
    m.espera(6.0, |m| m.p.l.estado.is_some_and(|e| e.canais[0].pedida == 200));
    m.cabo.ao_escrever.set(Defeito::Erro);
    assert!(!m.faz(X), "fechou com pulsos na placa");
    m.anda(0.1);
    assert!(!sumiu(&m));
    assert!(m.registro().contains("Não fechei"));
    assert_eq!(m.disse("Sequência encerrada: a janela foi fechada."), 1, "{}", m.registro());
    m.cabo.passa(1700);
    m.parada();
    assert!(m.faz(X));
}

/// O X com um aprendizado ou uma escuta aberta: para, espera a confirmação e fecha, e o que a sessão deixou por gravar vai para o disco.
#[test]
fn com_uma_leitura_aberta() {
    for em_sessao in [false, true] {
        let mut m = Mesa::t3(&[":1"], &[(Campo::Duracao, "300")]);
        if em_sessao {
            m.arma_e_inicia();
            m.anda(0.3);
            m.clica(Gesto::Facilita(0));
            m.clica(Gesto::PeloEsforco(true));
            m.contrai(0);
        } else {
            m.arma();
            m.clica(Gesto::Aprende(0));
        }
        m.anda(1.0);
        // a confirmação chega, e nenhum ESTADO depois dela
        m.cabo.filtra_volta(|x| if x.tipo == q::ESTADO { Rumo::Some } else { Rumo::Passa });
        let marca = m.cabo.quantas();
        assert!(!m.faz(X));
        m.anda(0.1);
        assert!(m.cabo.tipos(marca).contains(&q::PARAR));
        m.parada();
        assert_eq!(m.cabo.leitor("fase"), 0);
        assert!(sumiu(&m), "{}", m.registro());
        assert_eq!(m.ponto_gravado(":1"), if em_sessao { 44 } else { 50 });
    }
}

/// O disco que não aceita os perfis não segura a janela, e depois que ela some ninguém tenta de novo.
#[test]
fn com_o_arquivo_de_perfis_preso() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    m.clica(Gesto::Facilita(0));
    let preso = segura(&m.pasta.caminho().join("perfis").join(ARQUIVO));
    assert!(!m.faz(X));
    m.anda(0.1);
    assert!(sumiu(&m), "{}", m.registro());
    m.parada();
    drop(preso);
    // nem com o Esc apertado: `Mesa` vê se alguma coisa ainda acontece
    m.esc = true;
    m.anda(0.5);
    assert!(!m.p.defeito());
    assert_eq!(m.ponto_gravado(":1"), 50);
}

/// Com um defeito, ou sem nada aberto, o X fecha na hora.
#[test]
fn sem_motivo_para_esperar() {
    let mut m = Mesa::nova(false);
    assert!(m.faz(X));
    let mut m = Mesa::nova(false);
    m.abre();
    m.anda(0.6);
    m.escolhe_arquivo(Dialogo::Sequencia, m.pasta.escreve("a.txt", "corrente 1 1\nespera 1\n"));
    m.p.quebrou("erro de teste");
    assert!(m.faz(X));

    // o defeito aparece no próprio X: o PARAR já saiu, e o segundo X fecha
    let mut m = Mesa::t3(&[":1"], &[]);
    m.quebra_calendario.set(true);
    let marca = m.cabo.quantas();
    assert!(!m.faz(X) && m.p.defeito());
    assert!(m.cabo.tipos(marca).contains(&q::PARAR));
    assert!(m.faz(X));

    // e se é o PARAR do X que quebra, não há o que esperar
    let mut m = Mesa::pulsa();
    m.cabo.ao_escrever.set(Defeito::Panico);
    assert!(m.faz(X) && m.p.defeito());
    m.cabo.passa(2000);
    m.parada();
}
