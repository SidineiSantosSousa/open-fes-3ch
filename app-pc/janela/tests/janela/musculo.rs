//! A caixa da T3.

use crate::painel_mesa::Mesa;
use crate::tela::{Bancada, nome};
use gpui_kit::ElementId;
use nucleo::painel::Gesto;

fn armada() -> Bancada {
    let mut b = Bancada::nova(Mesa::t3_armada(&[":1"], &[]));
    b.volta();
    b.desenha();
    assert!(b.quem.borrow().p.energia());
    b.gestos();
    b
}

/// Com energia, o teclado vai para o PARAR TUDO depois de cada clique que abre ou muda uma leitura: Enter ou Espaço presos não abrem outra.
#[test]
fn com_energia_o_teclado_volta_ao_parar() {
    let casos: [(ElementId, Gesto); 5] = [
        (("aprende", 0usize).into(), Gesto::Aprende(0)),
        (("prova", 0usize).into(), Gesto::Prova(0)),
        (("facil", 0usize).into(), Gesto::Facilita(0)),
        (("dificil", 0usize).into(), Gesto::Dificulta(0)),
        (("tempo", 10usize).into(), Gesto::Tempo(10)),
    ];
    for (id, gesto) in casos {
        let mut b = armada();
        assert!(b.acesa(id.clone()), "{id}");
        b.clica(id.clone());
        assert_eq!(b.gestos(), std::slice::from_ref(&gesto));
        assert!(b.com_o_teclado("parar"), "{gesto:?}");
        b.repete("enter", 1);
        assert_eq!(b.gestos(), [Gesto::Parar]);
        b.parou();
    }
}

/// A seta numa opção de tempo escolhe a seguinte, e também leva ao PARAR TUDO.
#[test]
fn a_seta_escolhe_o_tempo() {
    let mut b = armada();
    b.vai_ate("tempo-5");
    b.gestos();
    b.tecla("right");
    assert_eq!(b.gestos(), [Gesto::Tempo(10)]);
    assert!(b.com_o_teclado("parar"));
}

/// "Novo..." troca a linha do perfil pela do nome, no mesmo lugar, e leva o teclado para o nome.
#[test]
fn o_nome_do_perfil_novo() {
    let mut b = Bancada::nova(Mesa::t3(&[], &[]));
    b.volta();
    b.desenha();
    let (perfis, embaixo) = (b.acha("perfis").bounds(), b.acha(("aprende", 0usize)).bounds());
    b.clica("novo");
    b.desenha();
    assert_eq!(nome(&b.o_do_teclado()), "nome");
    let campo = b.acha("nome").bounds();
    assert!((campo.center().y - perfis.center().y).abs() <= gpui_kit::px(1.));
    assert_eq!(b.acha(("aprende", 0usize)).bounds(), embaixo);
    // até 24 letras
    b.escreve("Bancada da oficina 20256789");
    let escrito = b.v().leitor.expect("a caixa da T3").nome.texto;
    assert!(escrito.chars().count() <= 24, "{escrito}");
    b.tecla("ctrl-a");
    b.escreve("Oficina");
    b.gestos();
    b.tecla("enter");
    assert_eq!(b.gestos(), [Gesto::GuardaPerfil]);
    let leitor = b.v().leitor.expect("a caixa da T3");
    assert_eq!((leitor.nomeando, leitor.perfis.itens[leitor.perfis.escolhido].as_str()), (false, "Oficina"));

    // o Esc dentro do nome fecha o campo
    b.clica("novo");
    b.escreve("Outra");
    b.tecla("escape");
    assert!(!b.v().leitor.expect("a caixa da T3").nomeando);
}

/// Enter preso em "Apagar" não apaga.
#[test]
fn enter_preso_em_apagar_nao_apaga() {
    let mut b = Bancada::nova(Mesa::t3(&[], &[]));
    b.volta();
    b.vai_ate("apaga");
    b.aperta("enter");
    b.repete("enter", 20);
    b.larga("enter");
    let leitor = b.v().leitor.expect("a caixa da T3");
    assert!(leitor.perfis.itens.contains(&"Pessoa A".to_string()), "{:?}", leitor.perfis);
}

/// Com energia nenhuma lista se abre.
#[test]
fn com_energia_a_lista_dos_perfis_nao_abre() {
    let mut b = armada();
    b.clica("perfis");
    assert!(!b.tem("itens"));
    assert_eq!(b.gestos(), []);
}
