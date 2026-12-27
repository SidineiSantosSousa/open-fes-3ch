//! Por toque: um clique, uma contração, com a corrente que a pessoa escolheu.

mod comum;

use comum::{Banca, no_ciclo, por_toque};
use nucleo::ligacao::Programa;
use nucleo::{quadro as q, textos};

const DEMOROU: &str = "A contração não saiu: a placa demorou a responder.";

/// Contração de 4 s sem rampas, com este descanso.
fn seco(repouso: f64) -> Programa {
    Programa { toque: true, repouso, ..no_ciclo() }
}

#[test]
fn um_clique_uma_contracao() {
    let mut b = Banca::armada(false, &Programa { inicio: [0.0, 1.5, 0.0], ..por_toque() });
    let gravado = "toque=1 ciclo=100 sessao=300 canal1=1,1,200,0,10,40,10 canal2=1,1,200,15,10,40,10";
    assert!(b.cabo.programa().contains(gravado), "{}", b.cabo.programa());
    assert!(!b.toca(&[1]), "armada ainda não contrai");
    b.comeca();
    assert!(b.estado().por_toque);
    assert!(!b.corrente(1, 200), "sem contração não sobe");
    let n = b.cabo.pulsos();
    b.anda(8.0);
    assert_eq!(b.cabo.pulsos(), n, "sem toque não há pulso");

    assert!(!b.toca(&[3]), "canal fora do ensaio");
    assert!(b.toca(&[1]));
    assert!(!b.toca(&[1]), "segundo clique antes da resposta");
    b.espera(0.3, |b| !b.l.esperando());
    assert!(!b.toca(&[1]), "segundo clique antes do ESTADO");
    b.espera(0.4, |b| b.canal(1).ligado);
    assert!(b.corrente(1, 200));
    b.anda(0.5);
    assert_eq!(b.canal(1).pedida, 200);
    assert!([9, 10].contains(&b.canal(1).falta_s));
    b.anda(6.0);
    assert!(!b.canal(1).ligado);
    assert!(!b.corrente(1, 400) && !b.toca(&[1]));
    assert!(b.corrente(1, 100), "baixar vale sempre");
    let m = b.cabo.pulsos();
    assert!(m[0] > n[0] + 50);
    assert_eq!(m[1..], n[1..]);
    b.espera(5.0, |b| b.pronto(&[1]));
    b.anda(20.0);
    assert_eq!(b.cabo.pulsos(), m, "não repete sozinho");

    assert!(b.toca(&[1]));
    b.anda(2.0);
    assert!(b.toca(&[]));
    b.espera(1.5, |b| !b.canal(1).ligado);
    assert!([4, 5].contains(&b.canal(1).falta_s));
    assert_eq!(b.disse("descanso"), 0);
    b.para();
    b.anda(0.1);
    b.parada();
    b.anda(0.4);
    assert!(!b.toca(&[1]) && !b.toca(&[]));
    b.limpa();
}

/// O ponto da barra acaba em "Soltar": o clique seguinte contrai, no máximo, com a corrente que já saiu.
#[test]
fn soltar_desiste_da_barra() {
    let mut b = Banca::em_sessao(false, &Programa { ligado: 6.0, repouso: 2.0, ..por_toque() });
    let maior = |b: &Banca| [1, 2, 3].map(|c| b.cabo.alvo(c)).into_iter().max().unwrap();
    for c in [1, 2] {
        b.espera(8.0, |b| b.pronto(&[c]));
        assert!(b.toca(&[c]));
        b.espera(1.0, |b| b.canal(c).puxa);
        b.arrasta(c, 4000);
        b.espera(5.0, |b| b.canal(c).pedida >= 550);
        assert!(b.toca(&[]));
        assert_eq!(b.l.destino[c - 1], None);
        b.espera(6.0, |b| b.pronto(&[c]));
        let v = maior(&b);
        assert!((450..=750).contains(&v), "{v}");
        assert!(b.toca(&[c]));
        b.anda(5.0);
        assert_eq!(maior(&b), v, "subiu sem ninguém pedir");
        assert_eq!(b.l.ponto(c), v);

        b.espera(8.0, |b| b.pronto(&[c]));
        assert!(b.toca(&[c]));
        b.espera(1.0, |b| b.canal(c).puxa);
        assert!(b.pega(c) && b.leva(c, 3000));
        b.anda(0.3);
        assert!(b.toca(&[]));
        assert!(!b.leva(c, 3500), "a barra ainda na mão também larga");
        b.anda(9.0);
        assert!(maior(&b) < 1200);
        assert!(b.passo(c, None));
        b.anda(0.4);
    }
    b.limpa();
}

/// A mão baixou a barra duas vezes e logo clicou no canal: a segunda descida esperava a vez, e sai antes do clique, que espera a resposta. A contração já começa com ela.
#[test]
fn contrair_leva_a_descida() {
    for (c, outro) in [(1, 2), (2, 1)] {
        let mut b = Banca::em_sessao(false, &seco(1.0));
        assert!(b.toca(&[c]));
        b.arrasta(c, 1500);
        b.espera(6.0, |b| b.cabo.alvo(c) == 1500);
        b.espera(9.0, |b| b.pronto(&[c]) && b.pronto(&[outro]));
        assert!(b.pega(c) && b.leva(c, 1200) && b.leva(c, 300));
        b.larga(c);
        let n = b.cabo.quantas();
        let saiu = |b: &Banca| -> Vec<u8> { b.cabo.tipos(n).into_iter().filter(|&t| t != q::VIVO).collect() };
        assert!(b.toca(&[outro]), "mesmo que o clique seja no outro canal");
        assert_eq!(saiu(&b), [q::CORRENTE]);
        b.anda(0.1);
        assert_eq!(saiu(&b), [q::CORRENTE, q::DISPARAR]);
        b.anda(0.5);
        assert_eq!((b.cabo.alvo(c), b.l.destino[c - 1]), (300, None));

        b.espera(9.0, |b| b.pronto(&[c]));
        assert!(b.pega(c) && b.leva(c, 200) && b.leva(c, 100) && b.leva(c, 0));
        assert!(b.toca(&[c]));
        b.anda(1.0);
        assert_eq!(b.cabo.alvo(c), 0);
        b.limpa();
    }
}

/// O clique em contrair logo depois de baixar. Com a descida perdida no cabo, a contração não vem com a corrente antiga: tudo para. "Soltar" e parar acabam a espera.
#[test]
fn contrair_espera_a_descida() {
    let cheia = || {
        let mut b = Banca::em_sessao(false, &seco(1.0));
        assert!(b.toca(&[1]));
        b.arrasta(1, 1500);
        b.espera(6.0, |b| b.cabo.alvo(1) == 1500);
        b.espera(9.0, |b| b.pronto(&[1]));
        b
    };
    for atraso in [0, 60, 200] {
        let mut b = cheia();
        b.cabo.ida.set(atraso);
        b.cabo.volta.set(atraso);
        b.arrasta(1, 300);
        let n = b.cabo.pulsos()[0];
        assert!(b.toca(&[1]));
        let mut contraiu = false;
        b.ate(1.5, |b| {
            if b.cabo.pulsos()[0] > n {
                contraiu = true;
                assert_eq!(b.cabo.alvo(1), 300, "{atraso}");
            }
            false
        });
        assert!(contraiu, "{atraso}");
        b.limpa();
    }

    let mut b = cheia();
    let n = b.cabo.pulsos();
    b.cabo.corta.set(true);
    b.arrasta(1, 300);
    assert!(b.toca(&[1]));
    b.cabo.corta.set(false);
    b.anda(0.9);
    assert_eq!((b.cabo.pulsos(), b.l.parada), (n, None));
    b.anda(0.4);
    assert_eq!(b.disse("A placa não respondeu a uma ordem. Mandei parar."), 1);
    b.anda(1.0);
    assert_eq!(b.cabo.pulsos(), n);
    b.parada();
    b.limpa();

    let solta = |b: &mut Banca| assert!(b.toca(&[]));
    let para = |b: &mut Banca| b.para();
    for acaba in [&solta as &dyn Fn(&mut Banca), &para] {
        let mut b = cheia();
        b.cabo.ida.set(60);
        b.cabo.volta.set(60);
        let n = b.cabo.pulsos();
        b.arrasta(1, 300);
        assert!(b.toca(&[1]));
        b.anda(0.04);
        assert!(b.l.esperando() && b.l.toque_espera());
        acaba(&mut b);
        assert!(!b.l.toque_espera());
        b.anda(2.0);
        assert_eq!((b.cabo.pulsos(), b.l.toque_espera()), (n, false));
        b.limpa();
    }
}

/// "−" ou "Zerar", em qualquer canal, e logo contrair: o clique vale, espera a resposta e já começa com a corrente nova.
#[test]
fn contrair_logo_depois_de_um_botao() {
    for cabo in [0, 20, 60, 200] {
        let mut b = Banca::em_sessao(false, &Programa { duracao: 290, ..seco(1.0) });
        assert!(b.toca(&[1]));
        b.arrasta(1, 1000);
        b.espera(6.0, |b| b.cabo.alvo(1) == 1000);
        b.cabo.ida.set(cabo);
        b.cabo.volta.set(cabo);
        for (canal, quanto, fica) in [(1, Some(-50), 950), (2, None, 950), (1, Some(-50), 900), (1, None, 0)]
        {
            let quem = (cabo, canal, quanto);
            b.espera(9.0, |b| b.pronto(&[1]));
            b.anda(0.5);
            assert!(b.passo(canal, quanto));
            assert!(b.pronto(&[1]) && b.toca(&[1]), "{quem:?}");
            assert!(!b.pronto(&[1]) && !b.toca(&[1]), "um clique só");
            b.espera(1.2, |b| b.cabo.bits(1) & 4 != 0);
            assert_eq!(b.cabo.alvo(1), fica, "{quem:?}");
        }
        b.limpa();
    }
}

/// O clique espera a descida, e a janela sai da frente, ou a placa fica 1 s sem dar notícia: a contração não vem, nem depois.
#[test]
fn contrair_que_espera_e_cancelado() {
    let espera = |engasgo, antes| {
        let mut b = Banca::em_sessao(false, &seco(0.0));
        assert!(b.toca(&[1]));
        b.arrasta(1, 800);
        b.espera(6.0, |b| b.cabo.alvo(1) == 800);
        b.espera(9.0, |b| b.pronto(&[1]));
        b.anda(0.1);
        b.cabo.volta.set(engasgo);
        b.anda(antes);
        let n = b.cabo.pulsos()[0];
        (b, n)
    };
    let (mut b, n) = espera(0, 0.0);
    b.cabo.ida.set(60);
    b.cabo.volta.set(60);
    b.arrasta(1, 300);
    assert!(b.toca(&[1]) && b.l.toque_espera());
    assert!(b.sai());
    assert!(!b.l.toque_espera() && !b.sai());
    b.anda(2.0);
    assert_eq!((b.cabo.pulsos()[0], b.cabo.alvo(1)), (n, 300), "a descida vale");
    b.limpa();

    let mut caladas = 0;
    for engasgo in [700, 800, 900] {
        for antes in [0.2, 0.4, 0.6] {
            let (mut b, n) = espera(engasgo, antes);
            if !b.ouve() {
                continue;
            }
            b.arrasta(1, 300);
            if !b.toca(&[1]) {
                continue;
            }
            b.anda(2.8);
            let disse = b.disse(DEMOROU);
            caladas += disse;
            assert!(disse <= 1);
            let nao_saiu = disse > 0 || b.disse("Mandei parar") > 0;
            assert_ne!(b.cabo.pulsos()[0] > n, nao_saiu, "{engasgo} {antes}: {:?}", b.d.avisos);
        }
    }
    assert!(caladas > 2);
}

/// A resposta chega, mas a tela já está sem ESTADO há 1 s: o clique não sai, e isso é dito.
#[test]
fn a_resposta_chega_tarde_para_o_clique() {
    let mut b = Banca::em_sessao(false, &seco(0.0));
    assert!(b.toca(&[1]));
    b.arrasta(1, 800);
    b.espera(6.0, |b| b.cabo.alvo(1) == 800);
    b.espera(9.0, |b| b.pronto(&[1]));
    b.cabo.perde(&[q::ESTADO]);
    // na volta que vem a notícia faz 1 s
    b.espera(1.2, |b| b.l.sem_noticia(b.t() + 0.02));
    assert!(!b.sem_noticia());
    let n = b.cabo.pulsos()[0];
    b.arrasta(1, 300);
    assert!(b.toca(&[1]) && b.l.toque_espera());
    b.trava(20);
    assert!(!b.l.esperando(), "a resposta veio nesta volta");
    assert_eq!((b.disse(DEMOROU), b.l.toque_espera()), (1, false));
    b.anda(1.0);
    assert_eq!((b.disse(DEMOROU), b.cabo.pulsos()[0]), (1, n));
}

/// Canal que começa mais tarde: já conta como contraindo desde o clique, e soltar cancela antes de começar.
#[test]
fn vai_contrair() {
    let quem = |b: &Banca| [1, 2, 3].map(|c| b.l.contraindo(c));
    let mut b = Banca::em_sessao(false, &Programa { inicio: [0.0, 3.0, 0.0], ..por_toque() });
    assert_eq!(quem(&b), [false; 3]);
    let n = b.cabo.pulsos();
    assert!(b.toca(&[2]));
    b.espera(0.5, |b| b.l.contraindo(2));
    assert!(!b.canal(2).ligado);
    b.anda(1.5);
    assert_eq!(quem(&b), [false, true, false]);
    assert!(b.toca(&[]));
    b.anda(0.4);
    assert_eq!(quem(&b), [false; 3]);
    b.anda(6.0);
    assert_eq!(b.cabo.pulsos(), n);

    b.espera(6.0, |b| b.pronto(&[1, 2]));
    assert!(b.toca(&[1, 2]));
    b.anda(0.4);
    assert_eq!(quem(&b), [true, true, false]);
    let mut vistos = vec![];
    b.espera(12.0, |b| {
        let agora = quem(b);
        if vistos.last() != Some(&agora) {
            vistos.push(agora);
        }
        agora == [false; 3]
    });
    assert_eq!(vistos, [[true, true, false], [false, true, false], [false; 3]]);
    b.limpa();

    // até o primeiro pulso, por mais que demore e por mais curta que seja a contração
    let curta = Programa { ligado: 0.5, subida: 0.5, descida: 0.5, inicio: [0.0, 3.5, 0.0], ..por_toque() };
    let mut b = Banca::em_sessao(false, &curta);
    assert!(b.toca(&[2]));
    b.espera(0.5, |b| b.l.contraindo(2));
    let t = b.cabo.ms();
    while !b.canal(2).ligado {
        b.volta();
        assert!(b.l.contraindo(2), "{} ms", b.cabo.ms() - t);
        assert!(b.cabo.ms() - t < 4500);
    }
    assert!(b.cabo.ms() - t > 2800);
    b.espera(2.2, |b| !b.l.contraindo(2));
    b.limpa();
}

/// No modo ciclo não há o que tocar. Se a tela se enganasse, a placa recusaria, e o registro diria.
#[test]
fn toque_no_ciclo_nao_vale() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    assert!(!b.estado().por_toque);
    assert!(!b.toca(&[1]) && !b.toca(&[]));
    b.cabo.mente(|d| d[4] |= 16);
    b.espera(0.4, |b| b.estado().por_toque);
    assert!(b.toca(&[1]));
    b.anda(0.2);
    assert_eq!(b.d.avisos.last().unwrap(), textos::resultado(2).unwrap());
    assert_eq!(b.estado().fase, 5);
    b.limpa();
}

/// O tempo acaba no meio de uma contração: enquanto a placa desce a rampa, nenhum clique contrai nem solta.
#[test]
fn na_rampa_final_nenhum_toque_vale() {
    let mut b = Banca::em_sessao(false, &Programa { duracao: 4, ligado: 9.0, descida: 2.0, ..por_toque() });
    assert!(b.toca(&[1]));
    b.espera(1.0, |b| b.canal(1).puxa);
    assert!(b.corrente(1, 200));
    b.espera(5.0, |b| b.estado().fase == 6);
    assert!(!b.toca(&[2]) && !b.toca(&[]));
    b.espera(3.0, |b| b.estado().fase == 1);
    b.limpa();
}

#[test]
fn toque_recusado_e_dito() {
    let mut b = Banca::em_sessao(false, &por_toque());
    assert!(b.toca(&[1]));
    b.anda(0.3);
    // a tela acha que o canal 1 descansou e que o 2 puxa
    b.cabo.mente(|d| {
        d[22 + 4] &= !4;
        d[22 + 5] = 0;
        d[28 + 4] |= 16;
    });
    b.l.canais = vec![1, 2, 3];
    b.espera(0.5, |b| b.pronto(&[1]) && b.canal(2).puxa);
    assert!(b.toca(&[1]));
    b.anda(0.4);
    assert_eq!(b.d.avisos.last().unwrap(), textos::resultado(17).unwrap());
    assert!(b.toca(&[3]));
    b.anda(0.4);
    assert_eq!(b.d.avisos.last().unwrap(), textos::resultado(11).unwrap());
    assert!(b.corrente(2, 100));
    b.anda(0.4);
    assert_eq!(b.d.avisos.last().unwrap(), textos::resultado(18).unwrap());
    b.limpa();
}
