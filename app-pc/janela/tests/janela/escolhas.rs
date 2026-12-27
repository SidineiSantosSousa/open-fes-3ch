//! As listas da janela, as escolhas de arquivo do Windows e a página dos programas.

use crate::amostras;
use crate::painel_mesa::Mesa;
use crate::tela::{Bancada, Quadro, Tela};
use gpui_kit::test::ElementSnapshot;
use gpui_kit::{Role, px, size};
use nucleo::painel::{Dialogo, Gesto, Lista, Vista};
use std::cell::Cell;
use std::rc::Rc;

fn com_portas(n: usize, alto: f32) -> Tela<Quadro> {
    let mut itens = vec!["Escolha a porta do adaptador".to_string()];
    itens.extend((1..=n).map(|i| format!("COM{i}")));
    let vista = Vista { portas: Lista { itens, escolhido: 0, liga: true }, ..amostras::fechada() };
    let mut t = Tela::abre(Quadro { vista, ..Default::default() }, size(px(1040.), px(alto)));
    t.desenha();
    t
}

/// As portas são relidas antes de a lista abrir, e escolher um item manda o lugar dele.
#[test]
fn a_lista_das_portas() {
    let mut t = com_portas(3, 922.);
    t.clica("portas");
    assert_eq!(t.gestos(), [Gesto::ListaPortas]);
    assert_eq!(t.acha("portas").expanded(), Some(true));
    t.clica(("item", 2usize));
    assert_eq!(t.gestos(), [Gesto::EscolhePorta(2)]);
    assert!(!t.tem("itens"));
    // o que já estava escolhido não é uma escolha
    t.clica("portas");
    t.clica(("item", 0usize));
    assert_eq!(t.gestos(), [Gesto::ListaPortas]);
    // um clique fora só a fecha
    t.clica("portas");
    t.clica("ensaio");
    assert!(!t.tem("itens"));
    assert_eq!(t.gestos(), [Gesto::ListaPortas]);
    // e outra janela na frente também
    t.clica("portas");
    t.sai_da_frente();
    assert!(!t.tem("itens"));
}

/// O teclado das listas do Windows.
#[test]
fn a_lista_pelo_teclado() {
    let mut t = com_portas(3, 922.);
    t.tecla("tab");
    assert!(t.com_o_teclado("portas"));
    for abre in ["f4", "alt-down", "space", "enter"] {
        t.tecla(abre);
        assert!(t.tem("itens"), "{abre}");
        t.tecla("f4");
        assert!(!t.tem("itens"));
    }
    t.gestos();
    t.tecla("f4");
    for tecla in ["down", "down", "up", "end", "home", "down"] {
        t.tecla(tecla);
    }
    t.tecla("enter");
    assert_eq!(t.gestos(), [Gesto::ListaPortas, Gesto::EscolhePorta(1)]);
    // fechada, a seta já escolhe o vizinho
    t.tecla("down");
    assert_eq!(t.gestos(), [Gesto::EscolhePorta(1)]);
    // uma letra vai ao seguinte que começa com ela
    t.tecla("f4");
    for tecla in ["end", "c", "c", "c", "x"] {
        t.tecla(tecla);
    }
    t.tecla("enter");
    t.tecla("c");
    t.tecla("x");
    assert_eq!(t.gestos(), [Gesto::ListaPortas, Gesto::EscolhePorta(3), Gesto::EscolhePorta(1)]);
    // o Tab leva o item marcado e fecha a lista
    for sai in ["tab", "shift-tab"] {
        t.clica("portas");
        t.tecla("end");
        t.gestos();
        t.tecla(sai);
        assert!(!t.tem("itens"), "{sai}");
        assert_eq!(t.gestos(), [Gesto::EscolhePorta(3)]);
    }
    // o Esc fecha a lista, e continua sendo a parada
    t.clica("portas");
    t.gestos();
    t.tecla("escape");
    assert!(!t.tem("itens"));
    assert_eq!(t.gestos(), [Gesto::Esc { repetida: false }]);
}

/// Uma lista comprida numa tela baixa: ela nunca passa por cima do alto da janela.
#[test]
fn a_lista_aberta_nao_cobre_o_parar() {
    for alto in [520., 611., 922.] {
        for n in [1, 9, 60] {
            let mut t = com_portas(n, alto);
            t.clica("portas");
            let (itens, meio) = (t.acha("itens").bounds(), t.acha("meio").bounds());
            assert!(itens.top() >= meio.top() && itens.bottom() <= px(alto), "{n} portas, {alto}: {itens:?}");
        }
    }
}

/// Uma lista que se apaga ou cuja página rola não fica aberta.
#[test]
fn a_lista_se_fecha_quando_deixa_de_valer() {
    let mut t = com_portas(3, 611.);
    t.clica("portas");
    t.roda("ordens", -30.);
    t.desenha();
    assert!(!t.tem("itens"));
    t.roda("ordens", 30.);
    t.clica("portas");
    assert!(t.tem("itens"));
    let mut vista = t.quem.borrow().vista.clone();
    vista.portas.liga = false;
    t.mostra(vista);
    assert!(!t.tem("itens"));
    t.gestos();
    t.clica("portas");
    t.tecla("f4");
    assert!(!t.tem("itens"));
    assert_eq!(t.gestos(), []);
}

#[test]
fn a_chave_vem_de_um_arquivo() {
    let mut b = Bancada::nova(Mesa::nova(false));
    let chave = b.pasta.escreve("chave-T2-teste.txt", b.cabo.chave());
    b.clica("chave");
    assert_eq!(b.win.escolha.borrow().as_ref().map(|x| x.qual), Some(Dialogo::Chave));
    b.anda(0.1);
    assert_eq!(b.v().t_chave, "Sem chave: dá para olhar e parar.");
    // desistir não muda nada
    b.win.escolha.borrow().as_ref().expect("aberta").responde(None);
    b.anda(0.1);
    assert_eq!(b.v().t_chave, "Sem chave: dá para olhar e parar.");
    b.clica("chave");
    b.win.escolha.borrow().as_ref().expect("aberta").responde(Some(chave.clone()));
    b.gestos();
    b.volta();
    assert_eq!(b.gestos(), [Gesto::Arquivo(Some(chave))]);
    assert_eq!(b.v().t_chave, "chave-T2-teste.txt");
}

/// Quem ia abrir a escolha foi embora sem responder: a janela não fica esperando, e o registro diz.
#[test]
fn a_escolha_de_arquivo_que_nao_abre() {
    let mut b = Bancada::nova(Mesa::nova(false));
    b.clica("chave");
    b.gestos();
    b.win.escolha.take();
    b.volta();
    assert_eq!(b.gestos(), [Gesto::NaoAbriu]);
    assert!(b.registro().ends_with("Não consegui abrir a escolha de arquivo. Tente de novo."));
    b.clica("chave");
    assert!(b.win.escolha.borrow().is_some());
}

/// A placa desta mesa se diz ligada pelo celular quando o teste mandar.
fn com_o_celular() -> (Bancada, Rc<Cell<bool>>) {
    let (mut m, liga) = (Mesa::nova(false), Rc::new(Cell::new(false)));
    let ligou = liga.clone();
    m.finge(move |n| {
        if ligou.get() {
            n.fase(5);
            n.quem(1);
        }
    });
    m.abre();
    m.anda(0.6);
    (Bancada::nova(m), liga)
}

/// O celular liga a placa com uma escolha aberta: ela se fecha sozinha, e o PARAR TUDO continua à vista e valendo.
#[test]
fn com_energia_nenhuma_escolha_fica_aberta() {
    let (mut b, liga) = com_o_celular();
    b.clica("chave");
    liga.set(true);
    b.gestos();
    b.espera(2., |v| v.por_cima);
    b.volta();
    assert!(b.win.escolha.borrow().as_ref().is_some_and(|x| x.fechou()));
    assert_eq!(b.quem.borrow().p.dialogo(), None);
    assert!(b.win.por_cima.get(), "com energia a janela fica por cima das outras");
    assert_eq!(b.gestos(), [Gesto::Arquivo(None)]);
    b.tecla("escape");
    assert_eq!(b.gestos(), [Gesto::Esc { repetida: false }]);

    let (mut b, liga) = com_o_celular();
    b.clica("programa");
    assert!(b.tem("lista") && !b.tem("meio"));
    liga.set(true);
    b.espera(2., |v| v.por_cima);
    b.volta();
    b.desenha();
    assert!(!b.tem("lista") && b.tem("meio") && b.com_o_teclado("parar"));
    assert_eq!(b.quem.borrow().p.dialogo(), None);
    b.gestos();
    b.tecla("enter");
    assert_eq!(b.gestos(), [Gesto::Parar]);
    // e com ela a lista não abre
    b.clica("programa");
    assert!(!b.tem("lista"));
}

/// A página dos programas toma o lugar do meio, embaixo do PARAR TUDO.
#[test]
fn a_pagina_dos_programas() {
    let mut b = Bancada::com(Mesa::nova(false), size(px(1040.), px(785.)));
    b.volta();
    let parar = b.acha("parar").bounds();
    b.clica("programa");
    let (lista, registro) = (b.acha("lista").bounds(), b.acha("registro").bounds());
    assert_eq!(b.acha("parar").bounds(), parar);
    assert!(lista.top() >= b.acha("sobre").bounds().bottom() && lista.bottom() <= registro.top());
    assert!(lista.size.height > px(300.), "{lista:?}");
    // na janela mais estreita, o aviso cabe numa linha
    let aviso = |e: &ElementSnapshot| e.value().is_some_and(|x| x.starts_with("Registros de estudos"));
    let aviso = b.tudo().into_iter().find(aviso).expect("a página abre com o aviso");
    assert_eq!(aviso.bounds().size.height, px(20.));

    // "Voltar" não muda o ensaio, e o teclado volta para o botão
    b.gestos();
    b.na(|window, cx| {
        let voltar = gpui_kit::test::TestQueryExt::find_by_label(window, "Voltar").path().last().cloned();
        gpui_kit::test::TestWindowExt::click(window, voltar.expect("há um botão de voltar"), cx);
    });
    assert_eq!(b.gestos(), [Gesto::Estudo(None)]);
    b.desenha();
    assert!(b.tem("meio") && b.com_o_teclado("programa"));

    // com a lista das etapas aberta, o primeiro clique no PARAR TUDO vale. O Esc a fecha, depois fecha a página, e não é uma parada
    b.clica("programa");
    b.gestos();
    let etapas = |b: &mut Bancada| {
        let tudo = b.tudo();
        tudo.into_iter().find(|e| e.role() == Some(Role::ComboBox)).expect("este programa tem etapas")
    };
    let abre = |b: &mut Bancada| {
        let onde = etapas(b).bounds().center();
        b.desce(onde);
        b.sobe(onde);
        assert_eq!(etapas(b).expanded(), Some(true));
    };
    abre(&mut b);
    b.clica("parar");
    assert_eq!(b.gestos(), [Gesto::Parar]);
    assert_eq!(etapas(&mut b).expanded(), Some(false));
    abre(&mut b);
    b.tecla("escape");
    assert_eq!(etapas(&mut b).expanded(), Some(false));
    assert_eq!(b.gestos(), []);
    b.tecla("escape");
    assert_eq!(b.gestos(), [Gesto::Estudo(None)]);
    b.desenha();
    assert!(b.tem("meio"));

    // levar um programa pelo teclado
    b.tecla("enter");
    assert!(b.tem("lista"));
    let antes = b.v().t_ensaio;
    for _ in 0..40 {
        b.tecla("down");
        b.tecla("enter");
        if !b.tem("lista") {
            break;
        }
    }
    assert!(b.tem("meio"), "algum programa se usa sem mais nenhuma escolha");
    let g = b.gestos();
    assert!(matches!(g.last(), Some(Gesto::Estudo(Some(_)))), "{g:?}");
    assert_ne!(b.v().t_ensaio, antes);
}
