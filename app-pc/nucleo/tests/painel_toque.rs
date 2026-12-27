//! Por toque: cada contração espera um clique, e a tela diz o que cada canal faz enquanto isso.

mod comum;
mod painel_mesa;

use nucleo::painel::{Ajuste, Campo, Gesto, Toque};
use nucleo::quadro as q;
use painel_mesa::Mesa;

/// O canal 1 está pronto e com 8 mA ou mais.
fn livre(m: &mut Mesa) {
    m.espera(9.0, |m| m.v().b_toque[0].liga);
    m.anda(0.4);
}

#[test]
fn vai_contrair() {
    let mut m = Mesa::testada(false);
    m.clica(Gesto::Inclui(2, true));
    m.digita(&[(Campo::Inicio(2), "5")]);
    m.clica(Gesto::PorToque(true));
    m.digita(&[(Campo::Ligado, "2"), (Campo::Repouso, "8"), (Campo::Subida, "0,5"), (Campo::Descida, "0,5")]);
    m.arma_e_inicia();
    m.anda(0.3);
    for i in [0, 1] {
        m.espera(12.0, |m| m.p.l.pronto(m.cabo.agora(), &[i + 1]));
        m.contrai(i);
        if i == 0 {
            m.espera(1.2, |m| m.estado(1).puxa);
            m.corrente(1, Ajuste::Mais);
        }
        m.anda(0.6);
    }
    let n = m.cabo.pulsos()[1];
    m.espera(3.0, |m| m.v().fase.texto == "LIGADA, vai contrair");
    let (botao, aviso) = (&m.v().b_toque[1].texto, &m.canal(2).aviso.texto);
    assert_eq!((botao.as_str(), aviso.as_str()), ("Vai contrair", "vai contrair"));
    assert!(m.v().b_solta.liga);
    m.solta();
    m.anda(0.4);
    let texto = &m.v().b_toque[1].texto;
    let falta = texto.strip_prefix("Canal 2: ").and_then(|t| t.strip_suffix(" s"));
    assert!(falta.is_some_and(|f| f.len() == 1 && f.bytes().all(|b| b.is_ascii_digit())), "{texto}");
    assert_eq!(m.v().fase.texto, "LIGADA, nenhum canal contraindo");
    assert!(!m.v().b_solta.liga);
    m.anda(6.0);
    assert_eq!(m.cabo.pulsos()[1], n, "o canal 2 não chegou a soltar pulso");
    m.para();
}

/// O tempo do ensaio acaba no meio de uma contração, e a placa ainda desce a rampa: daí em diante nenhum botão contrai nem solta.
#[test]
fn o_tempo_acaba_numa_contracao() {
    let campos = [(Campo::Duracao, "5"), (Campo::Ligado, "9"), (Campo::Repouso, "4"), (Campo::Descida, "3")];
    let mut m = Mesa::pronta(true, &campos);
    m.contrai(0);
    m.espera(2.0, |m| m.canal(1).mais);
    m.corrente(1, Ajuste::Mais);
    m.espera(6.0, |m| m.fase() == Some(6));
    let v = m.v();
    assert!(!v.b_toque[1].liga && !v.b_todos.liga && !v.b_solta.liga);
    assert!(m.canal(1).menos && m.p.energia());
    m.espera(3.5, |m| !m.p.energia());
    m.parada();
}

#[test]
fn o_titulo_com_um_canal_ainda_por_comecar() {
    let mut m = Mesa::testada(false);
    m.clica(Gesto::Inclui(2, true));
    m.digita(&[(Campo::Inicio(1), "3")]);
    m.clica(Gesto::PorToque(true));
    m.digita(&[(Campo::Ligado, "6"), (Campo::Repouso, "6"), (Campo::Subida, "0,5"), (Campo::Descida, "0,5")]);
    m.arma_e_inicia();
    m.anda(0.3);
    m.contrai(0);
    m.espera(6.0, |m| m.estado(1).puxa);
    m.arrasta(1, 1000);
    m.espera(30.0, |m| m.v().b_todos.liga);
    assert_eq!(m.cabo.alvo(1), 1000);
    m.clica(Gesto::Contrai(Toque::Todos));
    m.espera(1.0, |m| m.estado(2).ligado);
    m.anda(1.0);
    assert!(!m.estado(1).ligado);
    // o canal 2 contrai em zero, e o 1, com corrente guardada, ainda vai começar
    assert_eq!(m.canal(1).aviso.texto, "vai contrair");
    assert_eq!(m.v().fase.texto, "LIGADA, vai contrair");
    m.espera(3.0, |m| m.v().fase.texto == "COM PULSOS");
    m.para();
}

#[test]
fn contrair_logo_depois_de_baixar() {
    let mut m = Mesa::pronta(true, &[(Campo::Ligado, "4"), (Campo::Repouso, "1")]);
    m.contrai(0);
    m.espera(1.0, |m| m.estado(1).puxa);
    m.arrasta(1, 900);
    m.espera(4.0, |m| m.p.l.destino[0].is_none());
    let mut v = m.cabo.alvo(1);
    assert!(v > 700, "{v}");
    livre(&mut m);
    assert_eq!(m.canal(1).aviso.texto, "em repouso");
    m.demora(60);
    m.anda(0.3);
    let saiu = "A contração não saiu: esta janela saiu da frente.";
    let mut n = 0;
    for cancela in [None, Some(Gesto::Contrai(Toque::Soltar)), Some(Gesto::Frente(false))] {
        livre(&mut m);
        n = m.cabo.pulsos()[0];
        m.corrente(1, Ajuste::Menos);
        v -= 50;
        assert!(m.v().b_toque[0].liga);
        m.contrai(0);
        m.anda(0.02);
        assert!(m.p.l.toque_espera() && m.v().b_solta.liga, "o clique espera a placa, e Soltar o cancela");
        assert!(!m.v().b_toque[0].liga);
        let sair = cancela == Some(Gesto::Frente(false));
        let contrai = cancela.is_none();
        if let Some(g) = cancela {
            m.clica(g);
        }
        m.anda(1.5);
        assert_eq!((m.cabo.pulsos()[0] > n, m.cabo.alvo(1)), (contrai, v));
        assert_eq!(m.registro().contains(saiu), sair);
    }
    m.faz(Gesto::Frente(true));
    m.anda(1.5);
    assert_eq!(m.cabo.pulsos()[0], n, "voltar para a frente não contrai");
    m.para();
}

#[test]
fn menos_de_1_ma_fica_em_zero() {
    let mut m = Mesa::pronta(true, &[(Campo::Frequencia, "35"), (Campo::Ligado, "1"), (Campo::Repouso, "1")]);
    let mut zeros = 0;
    for falta in [180, 200, 220, 240, 260, 280] {
        m.espera(6.0, |m| m.v().b_toque[0].liga);
        if m.canal(1).zera {
            m.corrente(1, Ajuste::Zerar);
        }
        m.anda(0.4);
        m.contrai(0);
        m.espera(2.0, |m| m.estado(1).puxa);
        m.anda(1.0 - f64::from(falta) / 1000.0 - 0.14);
        if m.canal(1).mais {
            m.corrente(1, Ajuste::Mais);
        }
        m.espera(3.0, |m| m.v().b_toque[0].liga);
        m.anda(0.4);
        let k = m.estado(1).pedida;
        zeros += u32::from(k == 0);
        assert!(k == 0 || k >= 100, "{k}");
        let n = m.cabo.pulsos()[0];
        m.contrai(0);
        m.espera(2.0, |m| m.estado(1).puxa);
        m.anda(0.4);
        let visto = (m.cabo.pulsos()[0] > n, m.v().fase.texto == "COM PULSOS");
        assert_eq!(visto, (k > 0, k > 0), "falta {falta}, k {k}, {}", m.v().fase.texto);
    }
    assert!(zeros > 0);
    m.para();
}

#[test]
fn so_sai_pulso_depois_do_clique() {
    let mut m = Mesa::testada(false);
    m.clica(Gesto::PorToque(true));
    m.clica(Gesto::Inclui(2, true));
    m.digita(&[
        (Campo::Inicio(2), "1,5"),
        (Campo::Ligado, "6"),
        (Campo::Repouso, "3"),
        (Campo::Subida, "1"),
        (Campo::Descida, "1"),
        (Campo::Duracao, "120"),
    ]);
    m.arma_e_inicia();
    assert!(m.registro().contains("por toque"));
    let p = m.cabo.pulsos();
    m.anda(5.0);
    assert_eq!(m.cabo.pulsos(), p);
    assert!(!m.canal(1).mais && !m.v().b_solta.liga && !m.v().b_toque[2].liga);
    assert!(m.v().b_todos.liga);

    m.contrai(0);
    assert!(!m.v().b_toque[0].liga, "um clique, uma contração");
    m.espera(1.0, |m| m.canal(1).mais);
    assert!(!m.canal(2).mais);
    for _ in 0..4 {
        m.espera(1.0, |m| m.canal(1).mais);
        m.corrente(1, Ajuste::Mais);
    }
    m.anda(0.6);
    let visto = (&m.canal(1).valor[..], &m.v().b_toque[0].texto[..], &m.v().fase.texto[..]);
    assert_eq!(visto, ("2,5 mA", "Contraindo", "COM PULSOS"));
    assert!(m.cabo.pulsos()[0] > p[0]);

    m.solta();
    m.espera(1.6, |m| m.v().fase.texto == "LIGADA, nenhum canal contraindo");
    let texto = &m.v().b_toque[0].texto;
    assert!(["Canal 1: 2 s", "Canal 1: 3 s"].contains(&&texto[..]), "{texto}");
    assert!(!m.canal(1).mais && !m.v().b_todos.liga);
    assert!(m.v().b_toque[1].liga, "o descanso é de cada canal");
    m.espera(5.0, |m| m.v().b_todos.liga);
    let p = m.cabo.pulsos();
    m.clica(Gesto::Contrai(Toque::Todos));
    m.espera(2.0, |m| m.canal(2).mais);
    m.corrente(2, Ajuste::Mais);
    m.anda(1.0);
    let r = m.cabo.pulsos();
    assert!(r[0] > p[0] && r[1] > p[1]);
    m.anda(12.0);
    let p = m.cabo.pulsos();
    m.anda(8.0);
    assert_eq!(m.cabo.pulsos(), p, "não repete sozinho");

    // o canal 1 descansa com corrente guardada e o 2, em zero, é o único que contrai: não sai nada, e a tela diz isso
    m.corrente(2, Ajuste::Zerar);
    m.anda(0.3);
    m.contrai(1);
    m.espera(3.0, |m| m.estado(2).ligado);
    m.anda(0.3);
    let valor = &m.canal(1).valor;
    assert!(valor.starts_with("2,") && valor.ends_with(" mA"), "{valor}");
    assert_eq!((m.v().fase.texto.as_str(), m.cabo.pulsos()), ("LIGADA, corrente em zero", p));
    m.corrente(2, Ajuste::Mais);
    m.espera(1.0, |m| m.v().fase.texto == "COM PULSOS");

    m.faz(Gesto::Parar);
    m.anda(0.4);
    m.parada();
    let v = m.v();
    let botoes = v.b_toque.iter().map(|b| b.liga).chain([v.b_todos.liga, v.b_solta.liga]);
    assert!(!botoes.into_iter().any(|x| x));
}

#[test]
fn enter_preso_no_botao_contrai_uma_vez_so() {
    let mut m = Mesa::testada(false);
    m.clica(Gesto::PorToque(true));
    m.digita(&[(Campo::Ligado, "3"), (Campo::Repouso, "1")]);
    m.arma_e_inicia();
    m.anda(0.3);
    let marca = m.cabo.quantas();
    m.contrai(0);
    // o botão se apagou: a tecla presa só chega nele se a janela deixar, e então não vale nada
    for _ in 0..40 {
        assert!(!m.v().b_toque[0].liga);
        m.faz(Gesto::Contrai(Toque::Movimento(0)));
        m.anda(0.035);
    }
    assert_eq!(m.cabo.vezes(q::DISPARAR, marca), 1);
    m.para();
}
