//! O teclado: o Esc de qualquer lugar, a ordem da tecla Tab e a tecla que fica embaixo.

use crate::amostras;
use crate::painel_mesa::Mesa;
use crate::tela::{Bancada, Quadro, Tela, nome};
use gpui_kit::{Role, px, size};
use nucleo::painel::{Ajuste, Campo, Gesto, Toque, Vista};
use std::collections::BTreeSet;

fn quadro(vista: Vista, alto: f32) -> Tela<Quadro> {
    let mut t = Tela::abre(Quadro { vista, ..Default::default() }, size(px(1040.), px(alto)));
    t.desenha();
    t.gestos();
    t
}

fn com_perfis(mut v: Vista) -> Vista {
    if let Some(leitor) = &mut v.leitor {
        leitor.nomeando = false;
    }
    v
}

/// A tecla Tab passa por todos os controles acesos, numa tela baixa, e o meio rola até mostrar cada um inteiro. De onde quer que esteja, o Esc para.
#[test]
fn a_tecla_tab_passa_por_tudo_e_o_esc_vale_em_todos() {
    for vista in [
        amostras::fechada(),
        amostras::sessao(),
        com_perfis(amostras::t3_nomeando()),
        amostras::t3_nomeando(),
    ] {
        let mut t = quadro(vista, 611.);
        let de_teclado = |papel| {
            matches!(
                papel,
                Role::Button | Role::CheckBox | Role::ComboBox | Role::TextInput | Role::RadioButton
            )
        };
        let mut faltam = BTreeSet::new();
        for e in t.tudo() {
            // das opções de tempo só a escolhida entra na conta: entre elas andam as setas
            let outra = e.role() == Some(Role::RadioButton) && e.checked() != Some(true);
            if e.role().is_some_and(de_teclado) && e.disabled() != Some(true) && !outra {
                faltam.insert(nome(&e));
            }
        }
        let mut ordem = vec![];
        for _ in 0..80 {
            t.tecla("tab");
            t.desenha();
            let e = t.o_do_teclado();
            let quem = nome(&e);
            if ordem.contains(&quem) {
                break;
            }
            if t.acha("meio").bounds().intersects(&e.bounds()) {
                let meio = t.acha("meio").bounds();
                assert!(
                    e.bounds().top() >= meio.top() && e.bounds().bottom() <= meio.bottom(),
                    "{quem} não está inteiro na tela"
                );
            }
            t.tecla("escape");
            t.repete("escape", 1);
            assert_eq!(
                t.gestos(),
                [false, true].map(|repetida| Gesto::Esc { repetida }),
                "com o teclado em {quem}"
            );
            assert_eq!(nome(&t.o_do_teclado()), quem, "o Esc não muda o teclado de lugar");
            faltam.remove(&quem);
            ordem.push(quem);
        }
        assert!(faltam.is_empty(), "o Tab não passou por {faltam:?}, só por {ordem:?}");
    }
}

/// A tecla presa se diz repetida: sem energia ela não vale, e quem sabe disso é o painel.
#[test]
fn o_esc_preso_se_diz_repetido() {
    let mut t = quadro(amostras::sessao(), 922.);
    t.tecla("escape");
    t.repete("escape", 2);
    assert_eq!(t.gestos(), [false, true, true].map(|repetida| Gesto::Esc { repetida }));
}

#[test]
fn o_esc_para_a_placa() {
    let mut b = Bancada::nova(Mesa::pulsa());
    b.tecla("tab");
    b.tecla("escape");
    b.parou();
    // e o Esc que só o Windows viu, com um menu dele aberto ou a janela em movimento
    let mut b = Bancada::nova(Mesa::pulsa());
    b.win.esc.set(true);
    b.parou();
}

/// Sem ninguém com o teclado o Esc também vale, e uma vez só.
#[test]
fn o_esc_sem_ninguem_com_o_teclado() {
    let mut t = quadro(amostras::sessao(), 922.);
    t.na(|window, cx| window.blur(cx));
    t.tecla("escape");
    assert_eq!(t.gestos(), [Gesto::Esc { repetida: false }]);
    t.tecla("tab");
    t.tecla("a");
    assert_eq!(t.gestos(), []);
}

/// O controle que tinha o teclado some da tela: o teclado vai para o PARAR TUDO.
#[test]
fn o_teclado_de_quem_sumiu_vai_para_o_parar() {
    let mut t = quadro(amostras::sessao(), 922.);
    t.vai_ate("toque-2");
    let mut v = amostras::sessao();
    v.b_toque[2].mostra = false;
    t.mostra(v);
    assert!(!t.tem(("toque", 2usize)) && t.com_o_teclado("parar"));
}

/// O Esc de outra janela do programa é dela.
#[test]
fn o_esc_de_outra_janela_nao_e_desta() {
    let mut t = quadro(amostras::sessao(), 922.);
    let outra = t.cx.add_empty_window();
    outra.simulate_keystrokes("escape");
    let foi = t.gestos();
    assert!(!foi.iter().any(|x| matches!(x, Gesto::Esc { .. })), "{foi:?}");
}

/// Enter preso no "+" sobe uma vez, e a repetição cai no PARAR TUDO.
#[test]
fn enter_preso_no_mais_sobe_uma_vez() {
    let mut b = Bancada::nova(Mesa::pulsa());
    b.espera(2., |v| v.canais[0].mais);
    b.vai_ate("mais-1");
    b.gestos();
    b.aperta("enter");
    assert!(b.com_o_teclado("parar"));
    b.repete("enter", 1);
    b.larga("enter");
    assert_eq!(b.gestos(), [Gesto::Corrente(1, Ajuste::Mais), Gesto::Parar]);
    b.parou();
}

/// Enter preso no "−" baixa até zero. O botão se apaga, e o teclado vai para o PARAR TUDO, nunca para o "+" ao lado.
#[test]
fn enter_preso_no_menos_acaba_no_parar() {
    let mut b = Bancada::nova(Mesa::pulsa());
    b.espera(2., |v| v.canais[0].menos);
    b.vai_ate("menos-1");
    b.gestos();
    let mut antes = b.v().canais[0].barra.ponto;
    b.aperta("enter");
    while b.v().canais[0].menos {
        let agora = b.v().canais[0].barra.ponto;
        assert!(agora <= antes, "a corrente subiu: {antes:?}, {agora:?}");
        antes = agora;
        b.volta();
        if b.v().canais[0].menos {
            b.repete("enter", 1);
        }
    }
    b.desenha();
    assert!(b.com_o_teclado("parar"));
    let g = b.gestos();
    assert!(g.iter().all(|x| *x == Gesto::Corrente(1, Ajuste::Menos)), "{g:?}");
}

/// Espaço vale uma vez por aperto, ao subir a tecla, como num botão do Windows.
#[test]
fn espaco_vale_uma_vez_por_aperto() {
    let mut b = Bancada::nova(Mesa::pulsa());
    b.espera(2., |v| v.canais[0].menos);
    b.vai_ate("menos-1");
    b.gestos();
    b.aperta("space");
    b.repete("space", 3);
    assert_eq!(b.gestos(), []);
    b.larga("space");
    assert_eq!(b.gestos(), [Gesto::Corrente(1, Ajuste::Menos)]);
}

/// No PARAR TUDO, Enter e Espaço valem ao descer, com qualquer outra tecla embaixo.
#[test]
fn enter_e_espaco_param_com_outra_tecla_embaixo() {
    let mut t = quadro(amostras::sessao(), 922.);
    for com in ["", "shift-", "ctrl-", "alt-"] {
        for tecla in ["enter", "space"].map(|tecla| format!("{com}{tecla}")) {
            t.aperta("a");
            t.aperta(&tecla);
            assert_eq!(t.gestos(), [Gesto::Parar], "{tecla}");
            t.larga("a");
            t.larga(&tecla);
            assert_eq!(t.gestos(), [], "{tecla}");
        }
    }
}

/// Nos outros controles, Enter só vale sozinho.
#[test]
fn enter_com_outra_tecla_so_vale_no_parar() {
    let mut t = quadro(amostras::sessao(), 922.);
    t.vai_ate("mais-1");
    for tecla in ["shift-enter", "ctrl-enter", "alt-enter"] {
        t.tecla(tecla);
        assert_eq!(t.gestos(), [], "{tecla}");
    }
    t.tecla("enter");
    assert_eq!(t.gestos(), [Gesto::Corrente(1, Ajuste::Mais)]);
}

/// O Espaço desceu no "+", e outra janela tomou a frente e ficou com o soltar. Na volta, o teclado ainda está ali, e o soltar de outra tecla não sobe nada.
#[test]
fn o_espaco_pela_metade_nao_vale() {
    let mut t = quadro(amostras::sessao(), 922.);
    t.vai_ate("mais-1");
    t.aperta("space");
    t.sai_da_frente();
    t.volta_para_a_frente();
    assert!(t.com_o_teclado(("mais", 1usize)));
    t.gestos();
    t.larga("enter");
    assert_eq!(t.gestos(), []);
}

/// Enter preso no botão de contrair: uma contração, e a repetição para tudo.
#[test]
fn enter_preso_em_contrair_contrai_uma_vez() {
    let mut b = Bancada::nova(Mesa::pronta(true, &[]));
    b.espera(6., |v| v.b_toque[0].liga);
    b.vai_ate("toque-0");
    b.gestos();
    b.aperta("enter");
    b.repete("enter", 1);
    assert_eq!(b.gestos(), [Gesto::Contrai(Toque::Movimento(0)), Gesto::Parar]);
    b.parou();
}

/// O painel sabe em que campo a pessoa escreve, e não escreve por cima dela.
#[test]
fn o_painel_sabe_em_que_campo_se_escreve() {
    let mut b = Bancada::nova(Mesa::nova(false));
    b.volta();
    assert_eq!(b.quem.borrow().escrevendo, None);
    b.clica(("campo", Campo::Ligado.lugar()));
    b.volta();
    assert_eq!(b.quem.borrow().escrevendo, Some(Campo::Ligado));
    b.gestos();
    b.tecla("ctrl-a");
    b.escreve("3");
    b.escreve(",5");
    assert_eq!(b.gestos().last(), Some(&Gesto::Digita(Campo::Ligado, "3,5".into())));
    assert_eq!(b.v().campos[Campo::Ligado.lugar()].texto, "3,5");
    b.tecla("tab");
    b.volta();
    assert_eq!(b.quem.borrow().escrevendo, Some(Campo::Repouso));
    b.tecla("escape");
    b.clica("parar");
    b.volta();
    assert_eq!(b.quem.borrow().escrevendo, None);
}
