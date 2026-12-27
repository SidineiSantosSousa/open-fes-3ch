//! A barra de corrente: a mão escolhe um ponto e a corrente vai atrás dele, até algo tirar a barra da mão.

mod comum;
mod painel_mesa;

use nucleo::ligacao::{Canal, TETO, le_estado};
use nucleo::numeros::ma;
use nucleo::painel::{Ajuste, Barra, Campo, Cor, Gesto};
use nucleo::quadro as q;
use painel_mesa::Mesa;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn a_corrente_vai_aos_poucos_ate_o_ponto_da_barra() {
    let mut m = Mesa::pronta(false, &[]);
    m.leva(1, 2000);
    m.faz(Gesto::Larga(1));
    m.volta();
    let p = m.p.l.ponto(1);
    assert!((p - 2000).abs() <= 50, "{p}");
    assert!(m.cabo.alvo(1) < 300, "sobe aos poucos");
    assert_eq!(m.alca(1), format!("até {} mA", ma(p)));
    m.espera(5.0, |m| m.cabo.alvo(1) == p);
    m.anda(0.4);
    assert_eq!(m.canal(1).valor, format!("{} mA", ma(p)));
    assert_eq!(m.alca(1), format!("{} mA", ma(p)));

    m.arrasta(1, 500);
    m.anda(0.2);
    assert!((m.cabo.alvo(1) - 500).abs() <= 50);
    m.arrasta(1, 9000);
    assert_eq!(m.p.l.ponto(1), TETO, "passar do fim vale o fim da barra");
    m.arrasta(1, -900);
    m.anda(0.2);
    assert_eq!((m.cabo.alvo(1), m.p.l.ponto(1), m.cabo.alvo(2)), (0, 0, 0));
    m.para();
}

#[test]
fn sem_a_barra_na_mao_nada_muda() {
    let mut m = Mesa::pronta(false, &[]);
    m.corrente(1, Ajuste::Mais);
    m.anda(1.0);
    let v = m.cabo.alvo(1);
    assert_eq!(v, 100);
    let marca = m.cabo.quantas();
    for g in
        [Gesto::Leva(1, 3000), Gesto::Larga(1), Gesto::Leva(1, 0), Gesto::Desiste(1), Gesto::Leva(1, TETO)]
    {
        let leva = matches!(g, Gesto::Leva(..));
        assert_eq!(m.faz(g), !leva, "sem a barra na mão, só Leva responde");
        m.anda(0.1);
    }
    // encostar na alça e soltar não muda nada
    assert!(m.clica(Gesto::Pega(1)));
    m.anda(0.1);
    m.faz(Gesto::Larga(1));
    m.anda(0.5);
    assert_eq!(m.cabo.vezes(q::CORRENTE, marca), 0);
    assert_eq!((m.cabo.alvo(1), m.p.l.destino), (v, [None; 3]));
    // o segundo aperto, já arrastando, vale
    m.leva(1, v + 600);
    assert!(m.p.l.ponto(1) > 500);
    m.para();
}

#[test]
fn parar_no_meio_do_arrasto() {
    let mut m = Mesa::pronta(false, &[]);
    for g in [Gesto::Esc { repetida: false }, Gesto::Parar, Gesto::Parar] {
        if m.fase() != Some(5) {
            m.arma_e_inicia();
        }
        m.leva(1, 3000);
        m.anda(1.0);
        assert!(m.cabo.alvo(1) > 300);
        m.faz(g);
        m.anda(0.4);
        m.parada();
        for k in 0..5 {
            assert!(!m.faz(Gesto::Leva(1, 3000 + 50 * k)), "a barra já não está na mão");
            m.anda(0.05);
        }
        m.faz(Gesto::Larga(1));
        assert_eq!(m.p.l.destino, [None; 3]);
        assert_eq!(m.canal(1).barra, Barra::default());
        m.anda(5.0);
    }
    m.arma_e_inicia();
    m.anda(3.0);
    assert_eq!(m.cabo.alvo(1), 0, "nada fica para a sessão seguinte");
    m.para();
}

#[test]
fn a_barra_sai_da_mao_e_a_corrente_fica_onde_esta() {
    let mut m = Mesa::pronta(false, &[]);
    for espera in [0.6, 0.4] {
        m.leva(1, 4000);
        m.anda(espera);
        m.faz(Gesto::Desiste(1));
        m.anda(0.2);
        let v = m.cabo.alvo(1);
        assert!((200..1200).contains(&v), "{v}");
        assert!(!m.faz(Gesto::Leva(1, 4500)));
        m.anda(2.0);
        assert_eq!((m.cabo.alvo(1), m.p.l.ponto(1)), (v, v));
        m.corrente(1, Ajuste::Zerar);
        m.anda(0.4);
    }
    m.para();
}

#[test]
fn sem_a_janela_na_frente_a_corrente_para_de_subir() {
    let mut m = Mesa::pronta(false, &[(Campo::Ligado, "60")]);
    for larga in [true, false] {
        m.faz(Gesto::Frente(true));
        m.leva(1, 4000);
        if larga {
            m.faz(Gesto::Larga(1));
        }
        m.anda(1.0);
        m.faz(Gesto::Frente(false));
        m.anda(0.3);
        let v = m.cabo.alvo(1);
        assert!((300..2500).contains(&v), "{v}");
        m.anda(3.0);
        assert_eq!((m.cabo.alvo(1), m.p.l.destino), (v, [None; 3]));
        assert!(m.registro().contains("A corrente parou de subir: esta janela saiu da frente."));
        assert!(!m.faz(Gesto::Leva(1, 4500)), "a barra saiu da mão");
        m.faz(Gesto::Frente(true));
        m.anda(2.0);
        assert_eq!(m.cabo.alvo(1), v, "voltar para a frente não retoma");
        m.corrente(1, Ajuste::Zerar);
        m.anda(0.4);
    }
    let n = m.disse("saiu da frente");
    m.faz(Gesto::Frente(false));
    m.faz(Gesto::Frente(true));
    assert_eq!((n, m.disse("saiu da frente")), (2, 2), "sem nada subindo, não diz nada");

    // o ponto já alcançado também sai da mão
    m.leva(1, 800);
    m.espera(5.0, |m| m.p.l.destino[0].is_none());
    let v = m.cabo.alvo(1);
    m.faz(Gesto::Frente(false));
    assert!(!m.faz(Gesto::Leva(1, 2500)));
    m.anda(1.5);
    assert_eq!((m.cabo.alvo(1), m.p.l.destino[0]), (v, None));

    m.faz(Gesto::Frente(true));
    m.arrasta(2, 4000);
    m.anda(1.0);
    m.faz(Gesto::Frente(false));
    m.anda(0.3);
    let v = m.cabo.alvo(2);
    assert!(v > 300, "{v}");
    m.anda(3.0);
    assert_eq!((m.cabo.alvo(2), m.p.l.destino), (v, [None; 3]), "vale para qualquer canal");

    // a descida que esperava a vez sai ao perder a frente
    m.faz(Gesto::Frente(true));
    assert!(m.clica(Gesto::Pega(2)));
    assert!(m.faz(Gesto::Leva(2, 250)));
    assert!(m.faz(Gesto::Leva(2, 100)));
    m.faz(Gesto::Frente(false));
    m.anda(0.3);
    assert_eq!(m.cabo.alvo(2), 100);
    m.para();
}

#[test]
fn pegar_de_novo_no_meio_da_subida_continua_do_ponto() {
    let mut m = Mesa::pronta(false, &[(Campo::Ligado, "60")]);
    m.arrasta(1, 3000);
    m.anda(0.6);
    let p = m.p.l.ponto(1);
    assert!(m.cabo.alvo(1) < 800);
    assert!(m.clica(Gesto::Pega(1)));
    assert_eq!(m.p.l.ponto(1), p, "a mão pega a alça onde ela está, e não na corrente");
    m.faz(Gesto::Leva(1, p + 100));
    m.anda(0.05);
    let novo = m.p.l.ponto(1);
    assert!((p..=p + 200).contains(&novo), "{p} {novo}");
    m.faz(Gesto::Larga(1));
    m.espera(8.0, |m| m.cabo.alvo(1) == novo);
    m.para();
}

#[test]
fn soltar_larga_o_ponto_da_barra() {
    let campos = [(Campo::Ligado, "6"), (Campo::Repouso, "2"), (Campo::Subida, "1"), (Campo::Descida, "1")];
    let mut m = Mesa::pronta(true, &campos);
    m.contrai(0);
    m.espera(2.0, |m| m.estado(1).puxa);
    m.arrasta(1, 4000);
    m.espera(4.0, |m| m.cabo.alvo(1) >= 550);
    assert!(m.alca(1).contains("até"));
    m.solta();
    m.anda(0.3);
    assert!(!m.alca(1).contains("até"));
    m.espera(6.0, |m| m.v().b_toque[0].liga);
    let v = m.cabo.alvo(1);
    m.contrai(0);
    m.anda(5.0);
    assert_eq!(m.cabo.alvo(1), v, "a contração seguinte não sobe a corrente");
    m.para();
}

#[test]
fn no_limite_a_tela_diz_o_que_fazer() {
    let mut m = Mesa::pronta(false, &[]);
    m.cabo.diz(&["ohms 1 2400"]);
    m.arrasta(1, 4000);
    m.espera(15.0, |m| m.estado(1).saturado);
    m.anda(0.1);
    assert_eq!(m.canal(1).aviso.texto, "no limite: baixe e pegue a barra de novo");
    assert!(!m.canal(1).mais);
    m.corrente(1, Ajuste::Menos);
    m.anda(0.4);
    assert!(!m.canal(1).aviso.texto.contains("baixe"));
    assert!(m.canal(1).mais);
    m.para();
}

/// O fio do canal se solta com pulsos: a placa zera o canal, e a tela diz. O outro canal continua.
#[test]
fn a_carga_solta() {
    let mut m = Mesa::pronta(false, &[(Campo::Ligado, "60")]);
    m.arrasta(1, 1000);
    m.arrasta(2, 1000);
    m.espera(5.0, |m| [1, 2].map(|c| m.estado(c).pedida) == [1000; 2]);
    m.cabo.diz(&["ohms 1 0"]);
    m.espera(3.0, |m| m.canal(1).aviso.texto == "carga solta: zerado");
    assert_eq!((m.canal(1).aviso.cor, &m.canal(1).valor[..]), (Cor::Ambar, "0,0 mA"));
    m.anda(0.5);
    assert_eq!([1, 2].map(|c| m.cabo.alvo(c)), [0, 1000]);
    assert_eq!((&m.canal(2).aviso.texto[..], m.canal(2).aviso.cor), ("", Cor::Clara));
    m.para();
}

/// Placa com defeito, que zera o canal de novo poucos pulsos depois de cada subida. O ESTADO do meio, com o aviso apagado, se perde no cabo: o canal zerado ainda é notícia nova, e a barra não o religa sozinha.
#[test]
fn a_carga_solta_outra_vez_com_a_noticia_perdida() {
    for hz in ["20", "35", "50", "100"] {
        for k in 0..10 {
            let campos = [(Campo::Frequencia, hz), (Campo::Fase, "300"), (Campo::Ligado, "60")];
            let mut m = Mesa::pronta(false, &campos);
            m.cabo.diz(&["defeito satura_preso 1 1"]);
            m.corrente(1, Ajuste::Mais);
            m.espera(4.0, |m| m.estado(1).solto);
            m.anda(0.7 + 0.025 * f64::from(k));
            let perdeu = Rc::new(Cell::new(false));
            let foi = perdeu.clone();
            m.cabo.filtra_volta(move |x| {
                let apagado = x.tipo == q::ESTADO && le_estado(&x.dados).is_some_and(|e| !e.canais[0].solto);
                if apagado && !foi.replace(true) { comum::Rumo::Some } else { comum::Rumo::Passa }
            });
            m.arrasta(1, 500);
            let (mut subidas, mut antes) = (0, 0);
            for _ in 0..150 {
                m.volta();
                let agora = m.cabo.alvo(1);
                subidas += u32::from(agora > 0 && antes == 0);
                antes = agora;
            }
            let como = format!("{hz} Hz, {k}");
            assert!(perdeu.get(), "{como}");
            assert_eq!((subidas, antes, m.p.l.destino[0]), (1, 0, None), "{como}");
            assert_eq!(m.canal(1).aviso.texto, "carga solta: zerado", "{como}");
            m.para();
        }
    }
}

/// Com menos de 7 mA, a placa não ter avisado não prova que há carga, e a tela conta isso.
#[test]
fn ate_7_ma_nao_da_para_saber() {
    let mut m = Mesa::pronta(false, &[(Campo::Ligado, "60")]);
    for (ate, aviso) in
        [(100, "não dá para saber se há carga"), (650, "não dá para saber se há carga"), (700, "")]
    {
        m.arrasta(1, ate);
        m.espera(3.0, |m| m.estado(1).pedida == ate);
        assert_eq!((&m.canal(1).aviso.texto[..], m.canal(1).aviso.cor), (aviso, Cor::Clara), "{ate}");
    }
    m.para();
}

#[test]
fn a_descida_que_apaga_o_limite_deixa_a_barra_so_descer() {
    let mut m = Mesa::pronta(false, &[(Campo::Ligado, "60")]);
    m.cabo.diz(&["ohms 1 2400"]);
    m.demora(20);
    m.leva(1, 1800);
    m.espera(15.0, |m| m.cabo.bits(1) & 1 != 0);
    assert!(!m.estado(1).saturado, "a tela ainda não sabe");
    let x = m.p.l.ponto(1);
    assert!(m.faz(Gesto::Leva(1, x - 900)));
    m.anda(0.7);
    let v = m.cabo.alvo(1);
    assert!(v < 1100, "{v}");
    assert!(!m.estado(1).saturado);
    let limite = "anal 1 chegou ao limite de tensão";
    assert_eq!(m.disse(limite), 1, "diz uma vez só\n{}", m.registro());
    assert_eq!(m.canal(1).aviso.texto, "para subir, solte e pegue a barra de novo");
    m.faz(Gesto::Leva(1, x));
    m.anda(1.5);
    assert_eq!(m.cabo.alvo(1), v, "na mesma pegada só desce");
    m.faz(Gesto::Larga(1));
    m.anda(0.1);
    assert!(!m.canal(1).aviso.texto.contains("solte"));
    m.demora(0);
    m.anda(0.1);
    m.arrasta(1, 1200);
    m.espera(3.0, |m| m.cabo.alvo(1) == m.p.l.ponto(1) && m.cabo.alvo(1) > v);
    m.para();
}

#[test]
fn subir_pela_barra_nao_apaga_os_botoes() {
    let mut m = Mesa::pronta(false, &[(Campo::Ligado, "20"), (Campo::Repouso, "0")]);
    m.arrasta(1, 4800);
    let mut n = 0;
    while m.cabo.alvo(1) < 4000 {
        m.volta();
        n += 1;
        for canal in [1, 2] {
            assert!(m.canal(canal).zera && m.canal(canal).mais, "volta {n}, canal {canal}");
        }
        assert!(n < 600);
    }
    m.corrente(1, Ajuste::Menos);
    m.anda(1.0);
    let a = m.cabo.alvo(1);
    assert!(a < 4100, "{a}");
    assert_eq!(m.p.l.ponto(1), a);
    m.arrasta(1, a + 600);
    let v = m.p.l.ponto(1);
    m.corrente(1, Ajuste::Mais);
    assert_eq!(m.p.l.ponto(1), v + 50, "o mais leva o ponto adiante");
    m.corrente(1, Ajuste::Zerar);
    m.anda(0.5);
    assert_eq!((m.cabo.alvo(1), m.p.l.ponto(1)), (0, 0));
    m.para();
}

#[test]
fn por_toque_a_barra_espera_o_clique() {
    let campos = [(Campo::Ligado, "4"), (Campo::Repouso, "2"), (Campo::Subida, "1"), (Campo::Descida, "1")];
    let mut m = Mesa::pronta(true, &campos);
    m.arrasta(1, 1000);
    m.anda(3.0);
    let p = m.p.l.ponto(1);
    assert_eq!(m.cabo.alvo(1), 0, "sem contração nada sobe");
    assert!(!m.canal(1).mais);
    m.contrai(0);
    let mut n = 0;
    while m.cabo.alvo(1) < p {
        m.volta();
        n += 1;
        assert!(n < 15 || m.v().b_solta.liga && m.v().b_toque[1].liga, "volta {n}");
        assert!(n < 300);
    }
    m.espera(1.0, |m| m.canal(1).mais);
    m.solta();
    m.espera(1.0, |m| m.estado(1).ligado && !m.estado(1).puxa);
    assert!(!m.canal(1).mais, "na rampa de descida nada sobe");
    assert!(m.canal(1).menos);
    m.para();
}

#[test]
fn so_olhando_a_barra_nao_sai_do_lugar() {
    let mut m = Mesa::nova(false);
    m.abre();
    m.anda(0.6);
    assert_eq!(m.canal(1).barra, Barra::default());
    let k = Canal { pedida: 2000, agora: 1500, ligado: true, saude: true, puxa: true, ..Canal::default() };
    m.finge(move |x| {
        x.fase(5);
        x.canal(1, k);
    });
    m.anda(0.5);
    let mostra = Barra { pode: false, pedida: Some(2000), agora: Some(1500), ponto: Some(2000) };
    assert_eq!(m.canal(1).barra, mostra, "mostra a corrente, apagada");
    let marca = m.cabo.quantas();
    assert!(!m.faz(Gesto::Pega(1)));
    assert!(!m.faz(Gesto::Leva(1, 4000)));
    m.faz(Gesto::Larga(1));
    m.anda(0.3);
    assert_eq!(m.canal(1).barra, mostra);
    assert!(m.cabo.tipos(marca).iter().all(|&t| t == q::OLHAR), "só pergunta o estado");
    m.cabo.filtra_volta(|_| comum::Rumo::Passa);
    m.anda(0.5);
    assert_eq!(m.canal(1).barra, Barra::default());
    m.clica(Gesto::AbreOuFecha);
    m.anda(0.1);
}
