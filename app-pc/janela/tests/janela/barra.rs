//! A mão na barra de corrente, com o mouse da janela.

use crate::comum::Defeito;
use crate::painel_mesa::Mesa;
use crate::tela::{ALTA, Bancada};
use gpui_kit::{point, px, size};
use nucleo::painel::Gesto;

/// Com 5 mA no canal 1, e o teclado longe do PARAR TUDO.
fn bancada() -> Bancada {
    let mut b = Bancada::nova(Mesa::pulsa());
    assert!(b.v().canais[0].barra.pode);
    b.tecla("tab");
    assert!(!b.com_o_teclado("parar"));
    b.gestos();
    b
}

#[test]
fn arrastar_a_alca_leva_a_corrente() {
    let mut b = bancada();
    let fim = b.leva(1, 2000);
    assert!(b.com_o_teclado("parar"), "com a alça na mão, Enter e Espaço param");
    b.sobe(fim);
    let g = b.gestos();
    assert_eq!((g.first(), g.last()), (Some(&Gesto::Pega(1)), Some(&Gesto::Larga(1))));
    let [.., Gesto::Leva(1, ponto), _] = g[..] else { panic!("{g:?}") };
    assert!((ponto - 2000).abs() <= 2, "{ponto}");
    assert!(g[1..g.len() - 1].iter().all(|x| matches!(x, Gesto::Leva(1, _))), "{g:?}");
    // solto o botão, o mouse não está mais preso
    b.passa(fim + point(px(80.), px(0.)));
    assert_eq!(b.gestos(), []);
    b.espera(20., |v| v.canais[0].barra.pedida == Some(ponto));
}

/// Uma tecla presa no meio do arraste não muda o que soltar faz: a alça fica onde a mão a deixou.
#[test]
fn a_alca_se_larga_com_uma_tecla_presa() {
    let mut b = bancada();
    let fim = b.leva(1, 2000);
    let ponto = b.v().canais[0].barra.ponto;
    b.gestos();
    b.repete("f5", 1);
    b.sobe(fim);
    assert_eq!(b.gestos().last(), Some(&Gesto::Larga(1)));
    assert_eq!(b.v().canais[0].barra.ponto, ponto);
}

/// Passar do fim da barra, ou da borda da janela, vale o fim dela.
#[test]
fn passar_do_fim_vale_o_fim() {
    let mut b = bancada();
    let alca = b.alca(1);
    b.desce(alca);
    b.anda_o_mouse(point(px(3000.), px(-200.)));
    assert_eq!(b.gestos(), [Gesto::Pega(1), Gesto::Leva(1, 5000)]);
    b.anda_o_mouse(point(px(-900.), px(2000.)));
    assert_eq!(b.gestos(), [Gesto::Leva(1, 0)]);
    b.sobe(point(px(-900.), px(2000.)));
    assert_eq!(b.gestos(), [Gesto::Larga(1)]);
}

/// Nada disto muda a corrente, nem tira o teclado de onde está.
#[test]
fn so_vale_puxar_pela_alca() {
    let mut b = bancada();
    let (alca, meio, fim) = (b.alca(1), b.em(1, 2500), b.em(1, 5000));
    let quem = b.o_do_teclado().path().to_vec();
    for onde in [alca, alca + point(px(30.), px(0.)), meio, fim] {
        b.desce(onde);
        b.sobe(onde);
        b.na(|window, cx| {
            use gpui_kit::test::{ClickOptions, TestWindowExt};
            let canto = window.find(("barra", 1usize)).bounds().origin;
            window.click_with_options(
                ("barra", 1usize),
                ClickOptions::new().with_count(2).with_offset(onde - canto),
                cx,
            );
        });
    }
    // a mão treme
    b.desce(alca);
    b.anda_o_mouse(alca + point(px(2.5), px(0.)));
    b.anda_o_mouse(alca - point(px(2.5), px(0.)));
    b.sobe(alca);
    // começa ao lado da alça, ou embaixo dela, e passa por cima
    for de in [alca + point(px(30.), px(0.)), alca + point(px(0.), px(24.))] {
        b.desce(de);
        b.anda_o_mouse(alca);
        b.anda_o_mouse(meio);
        b.sobe(meio);
    }
    b.passa(alca);
    b.passa(meio);
    b.roda(("barra", 1usize), -40.);
    b.roda(("barra", 1usize), 40.);
    b.volta();
    assert_eq!(b.gestos(), []);
    assert_eq!(b.o_do_teclado().path(), quem);
}

/// Com a alça na mão, qualquer uma destas teclas para tudo, e o resto do arraste não vale mais.
#[test]
fn com_a_alca_na_mao_o_teclado_para() {
    for tecla in ["escape", "enter", "space"] {
        let mut b = bancada();
        let ate = b.leva(1, 1500);
        b.gestos();
        b.tecla(tecla);
        let parada = if tecla == "escape" { Gesto::Esc { repetida: false } } else { Gesto::Parar };
        assert_eq!(b.gestos(), [parada], "{tecla}");
        // o movimento seguinte ainda pergunta, e o painel não deixa: a alça sai da mão
        b.anda_o_mouse(ate + point(px(40.), px(0.)));
        assert!(matches!(b.gestos()[..], [Gesto::Leva(1, _)]));
        b.anda_o_mouse(ate + point(px(60.), px(0.)));
        b.sobe(ate + point(px(60.), px(0.)));
        assert_eq!(b.gestos(), []);
        b.parou();
        assert_eq!(b.cabo.alvo(1), 0);
    }
}

#[test]
fn o_windows_toma_o_mouse_e_a_mao_desiste_uma_vez() {
    let mut b = bancada();
    let ate = b.leva(1, 1500);
    b.gestos();
    b.win.mouse.set(false);
    b.volta();
    b.volta();
    assert_eq!(b.gestos(), [Gesto::Desiste(1)]);
    b.win.mouse.set(true);
    b.anda_o_mouse(ate + point(px(50.), px(0.)));
    b.sobe(ate);
    assert_eq!(b.gestos(), []);
    // e o botão que subiu sem aviso
    let ate = b.leva(1, 1800);
    b.gestos();
    b.passa(ate + point(px(1.), px(0.)));
    b.passa(ate + point(px(50.), px(0.)));
    assert_eq!(b.gestos(), [Gesto::Desiste(1)]);
}

/// Mudar o tamanho da janela com a alça na mão não faz o ponto saltar.
#[test]
fn a_janela_muda_de_tamanho_e_a_mao_desiste() {
    let mut b = bancada();
    let ate = b.leva(1, 1500);
    b.gestos();
    b.muda_de_tamanho(size(px(1300.), ALTA.height));
    assert_eq!(b.gestos(), [Gesto::Desiste(1)]);
    b.anda_o_mouse(ate + point(px(90.), px(0.)));
    b.sobe(ate);
    assert_eq!(b.gestos(), []);
    // pegando de novo, tudo volta a valer
    b.anda(0.2);
    let ate = b.leva(1, 1000);
    b.sobe(ate);
    let g = b.gestos();
    assert_eq!((g.first(), g.last()), (Some(&Gesto::Pega(1)), Some(&Gesto::Larga(1))));
}

/// Sair da frente: primeiro o painel fica sabendo, e só depois a alça sai da mão, sem outro gesto. Voltar não a devolve.
#[test]
fn sair_da_frente_larga_a_alca_sem_outro_gesto() {
    let mut b = bancada();
    let ate = b.leva(1, 1500);
    b.gestos();
    b.sai_da_frente();
    assert_eq!(b.gestos(), [Gesto::Frente(false)]);
    b.anda_o_mouse(ate + point(px(50.), px(0.)));
    b.volta();
    assert_eq!(b.gestos(), []);
    b.volta_para_a_frente();
    b.anda_o_mouse(ate + point(px(70.), px(0.)));
    b.sobe(ate);
    assert_eq!(b.gestos(), [Gesto::Frente(true)]);
}

/// O clique que traz a janela para a frente também pega a alça. O Windows só avisa que ela veio depois dele.
#[test]
fn a_alca_vem_com_o_clique_que_traz_a_janela() {
    let mut b = bancada();
    b.sai_da_frente();
    let (de, ate) = (b.alca(1), b.em(1, 2000));
    b.gestos();
    b.desce(de);
    b.volta_para_a_frente();
    for k in 1..=4 {
        b.anda_o_mouse(de + (ate - de) * (k as f32 / 4.));
        b.volta();
    }
    b.sobe(ate);
    let g = b.gestos();
    assert_eq!((&g[..2], g.last()), (&[Gesto::Frente(true), Gesto::Pega(1)][..], Some(&Gesto::Larga(1))));
    b.espera(20., |v| v.canais[0].barra.pedida.is_some_and(|x| (x - 2000).abs() <= 2));
}

/// Pegar de novo no meio da subida parte do ponto escolhido, e não da corrente que já sai.
#[test]
fn pegar_no_meio_da_subida_parte_do_ponto() {
    let mut b = bancada();
    let ate = b.leva(1, 3000);
    b.sobe(ate);
    b.anda(0.2);
    let barra = b.v().canais[0].barra;
    let ponto = barra.ponto.expect("a barra tem um ponto");
    assert!(barra.pedida.is_some_and(|x| x < ponto), "{barra:?}");
    b.gestos();
    let alca = b.alca(1);
    b.desce(alca);
    b.anda_o_mouse(alca + point(px(4.), px(0.)));
    let g = b.gestos();
    let [Gesto::Pega(1), Gesto::Leva(1, vai)] = g[..] else { panic!("{g:?}") };
    assert!((ponto..=ponto + 200).contains(&vai), "de {ponto} para {vai}");
}

/// Uma barra apagada não vem para a mão.
#[test]
fn a_barra_apagada_nao_se_pega() {
    let mut b = Bancada::nova(Mesa::testada(false));
    assert!(!b.v().canais[0].barra.pode);
    b.gestos();
    for onde in [b.em(1, 0), b.em(1, 2500)] {
        b.desce(onde);
        b.anda_o_mouse(onde + point(px(60.), px(0.)));
        b.sobe(onde);
    }
    assert_eq!(b.gestos(), []);
}

/// Um defeito no meio do arraste devolve o mouse. O PARAR TUDO continua valendo.
#[test]
fn um_defeito_larga_a_alca() {
    let mut b = bancada();
    let ate = b.leva(1, 1500);
    b.gestos();
    b.cabo.ao_ler.set(Defeito::Panico);
    b.volta();
    assert!(b.quem.borrow().p.defeito());
    b.anda_o_mouse(ate + point(px(50.), px(0.)));
    b.sobe(ate);
    b.desce(ate);
    b.sobe(ate);
    assert_eq!(b.gestos(), []);
    b.clica("parar");
    assert_eq!(b.gestos(), [Gesto::Parar]);
}
