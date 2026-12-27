//! Fechar, defeito e o que a janela pede ao Windows.

use crate::comum::Defeito;
use crate::painel_mesa::Mesa;
use crate::tela::Bancada;
use gpui_kit::VisualTestContext;
use nucleo::painel::Gesto;

/// O X da janela. Verdadeiro se ela sumiu já.
fn fecha(b: &mut Bancada) -> bool {
    let sumiu = VisualTestContext::from_window(b.janela, &b.cx).simulate_close();
    b.cx.run_until_parked();
    sumiu
}

#[test]
fn sem_energia_a_janela_some_ja() {
    let mut b = Bancada::nova(Mesa::nova(false));
    b.volta();
    assert!(fecha(&mut b));
    assert_eq!(b.gestos().first(), Some(&Gesto::Fecha { veto: true }));
}

/// Com pulsos a janela manda parar, espera a placa dizer que parou, e só então some.
#[test]
fn com_pulsos_a_janela_espera_a_placa_parar() {
    let mut b = Bancada::nova(Mesa::pulsa());
    assert!(!fecha(&mut b));
    assert!(b.aberta());
    for _ in 0..100 {
        b.volta();
        if !b.aberta() {
            break;
        }
    }
    assert!(!b.aberta(), "{}", b.registro());
    assert_eq!((b.cabo.e("ilhas"), b.cabo.e("fase")), ("0".into(), "1".into()));
    assert!(!b.cabo.aberta.get());
}

/// O programa acaba sem passar pelo X, como quando o Windows desliga: a parada sai antes.
#[test]
fn acabar_manda_parar() {
    let b = Bancada::nova(Mesa::pulsa());
    b.cx.quit();
    b.cx.run_until_parked();
    assert_eq!(b.gestos().last(), Some(&Gesto::Fecha { veto: false }));
    b.cabo.passa(300);
    assert_eq!((b.cabo.e("ilhas"), b.cabo.e("fase")), ("0".into(), "1".into()));
}

/// Um defeito do programa: tudo se apaga menos a faixa de cima, e o X fecha.
#[test]
fn com_defeito_so_o_parar_vale() {
    let mut b = Bancada::nova(Mesa::pulsa());
    b.cabo.ao_ler.set(Defeito::Panico);
    b.volta();
    b.desenha();
    assert_eq!(b.acha("parar").label(), Some("DEFEITO: aperte o botão de parada da placa"));
    for e in b.tudo() {
        let nome = e.path().last().map(|x| x.to_string());
        if nome.as_deref() != Some("parar") && e.role().is_some_and(|x| x == gpui_kit::Role::Button) {
            assert_eq!(e.disabled(), Some(true), "{nome:?}");
        }
    }
    assert!(b.registro().contains("quebrou ao ler"), "{}", b.registro());
    b.gestos();
    b.clica("parar");
    b.tecla("escape");
    assert_eq!(b.gestos(), [Gesto::Parar, Gesto::Esc { repetida: false }]);
    assert!(fecha(&mut b));
}

/// Com energia a janela fica por cima das outras, e só com ela.
#[test]
fn por_cima_das_outras_so_com_energia() {
    let mut b = Bancada::nova(Mesa::pulsa());
    b.volta();
    assert!(b.win.por_cima.get());
    b.clica("parar");
    b.anda(1.);
    assert!(!b.win.por_cima.get());
}
