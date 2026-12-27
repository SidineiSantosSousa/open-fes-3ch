//! Um gesto num controle apagado não faz nada: nem na tela, nem no registro, nem na placa. A janela não o deixaria sair, mas uma tecla ou um clique pode chegar tarde.

mod comum;
mod painel_mesa;

use nucleo::painel::{Caixa, Campo, Gesto};
use painel_mesa::{Mesa, aceso, impossivel, todos_os_gestos};
use std::collections::BTreeSet;

/// O nome dela, e como se chega nela.
type Situacao = (&'static str, fn() -> Mesa);

/// Situações da T2 e da T3, das mais apagadas às mais acesas.
fn situacoes() -> Vec<Situacao> {
    vec![
        ("porta fechada", || Mesa::nova(false)),
        ("só olhando", || {
            let mut m = Mesa::nova(false);
            m.abre();
            m.anda(0.6);
            m
        }),
        ("pedindo o comando", || {
            let mut m = Mesa::nova(false);
            m.abre();
            m.p.usa_chave(&m.cabo.chave(), "chave-teste.txt").expect("a chave serve");
            m.anda(0.6);
            m.clica(Gesto::Comanda);
            m.anda(1.5);
            m
        }),
        ("no comando, sem o teste", || {
            let mut m = Mesa::nova(false);
            m.comanda();
            m
        }),
        ("no teste de partida", || {
            let mut m = Mesa::nova(false);
            m.comanda();
            m.cabo.diz(&["ohms 1 0", "ohms 2 0", "ohms 3 0"]);
            m.espera(12.0, |m| m.v().vazias.liga);
            m.marca(Caixa::Vazias);
            m.clica(Gesto::Testa);
            m.anda(1.0);
            m
        }),
        ("testada", || Mesa::testada(false)),
        ("com uma sequência aberta", || {
            let mut m = Mesa::testada(false);
            m.sequencia("corrente 1 2\nespera 50\n");
            m
        }),
        ("com uma sequência rodando", || {
            let mut m = Mesa::testada(false);
            m.sequencia("corrente 1 2\nespera 50\n");
            m.confirma();
            m.clica(Gesto::Arma);
            m.espera(6.0, |m| m.p.l.estado.is_some_and(|e| e.canais[0].pedida == 200));
            m
        }),
        ("armada", || {
            let mut m = Mesa::testada(false);
            m.arma();
            m
        }),
        ("em sessão, no ciclo", || Mesa::pronta(false, &[])),
        ("com corrente", Mesa::pulsa),
        ("por toque, antes do clique", || Mesa::pronta(true, &[])),
        ("contraindo", || {
            let mut m = Mesa::pronta(true, &[(Campo::Ligado, "10")]);
            m.contrai(0);
            m.espera(1.0, |m| m.canal(1).mais);
            m
        }),
        ("parando, sem resposta", || {
            let mut m = Mesa::pulsa();
            m.cabo.corta.set(true);
            m.faz(Gesto::Parar);
            m.anda(0.2);
            m
        }),
        ("sem notícia", || {
            let mut m = Mesa::pulsa();
            m.cabo.corta.set(true);
            m.anda(1.2);
            m
        }),
        ("com uma falha", || {
            let mut m = Mesa::testada(false);
            m.cabo.diz(&["defeito q1_curto 1", "defeito q2_curto 1", "defeito q3_curto 1"]);
            m.espera(3.0, |m| m.fase() == Some(7));
            m
        }),
        ("o celular com energia", || {
            let mut m = Mesa::nova(false);
            m.finge(|x| {
                x.fase(5);
                x.quem(1);
            });
            m.abre();
            m.anda(0.6);
            m
        }),
        ("com um defeito", || {
            let mut m = Mesa::pulsa();
            m.p.quebrou("erro de teste");
            m.volta();
            m
        }),
        ("T3 sem perfil", || {
            let mut m = Mesa::nova(true);
            m.comanda();
            m
        }),
        ("dando nome a um perfil", || {
            let mut m = Mesa::nova(true);
            m.comanda();
            m.clica(Gesto::NovoPerfil);
            m
        }),
        ("com um defeito, dando nome a um perfil", || {
            let mut m = Mesa::nova(true);
            m.comanda();
            m.clica(Gesto::NovoPerfil);
            m.p.quebrou("erro de teste");
            m.volta();
            m
        }),
        ("T3 com perfil", || Mesa::t3(&[":1"], &[])),
        ("T3 armada", || Mesa::t3_armada(&[":1"], &[])),
        ("aprendendo", || {
            let mut m = Mesa::t3_armada(&[":1"], &[]);
            m.clica(Gesto::Aprende(0));
            m.anda(2.0);
            m
        }),
        ("T3 em sessão", || Mesa::t3_em_sessao(&[":1"], &[])),
        ("escutando", || {
            let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
            m.clica(Gesto::PeloEsforco(true));
            m.contrai(0);
            m.anda(2.6);
            m
        }),
    ]
}

/// Não há o que este gesto faça: a escolha já fechou, ou a barra não está na mão.
fn sem_efeito(m: &Mesa, g: &Gesto) -> bool {
    match g {
        Gesto::Arquivo(_) | Gesto::NaoAbriu | Gesto::Estudo(_) => m.p.dialogo().is_none(),
        Gesto::Leva(..) | Gesto::Larga(_) | Gesto::Desiste(_) => true,
        _ => false,
    }
}

#[test]
fn um_gesto_em_controle_apagado_nao_faz_nada() {
    let mut provados = BTreeSet::new();
    for (onde, monta) in situacoes() {
        let mut m = monta();
        for g in todos_os_gestos() {
            let apagado = !aceso(m.v(), &g) || sem_efeito(&m, &g);
            if impossivel(m.v(), &g) || !apagado {
                continue;
            }
            let (vista, linhas, mandou) = (m.v().clone(), m.p.registro().len(), m.cabo.quantas());
            m.faz(g.clone());
            assert_eq!(*m.v(), vista, "{onde}: {g:?} mudou a tela");
            assert_eq!((m.p.registro().len(), m.cabo.quantas()), (linhas, mandou), "{onde}: {g:?}");
            assert!(m.efeitos.is_empty(), "{onde}: {g:?}: {:?}", m.efeitos);
            provados.insert(format!("{g:?}"));
        }
    }
    // cada controle foi visto apagado pelo menos uma vez: sem isso o teste não diria nada dele
    let sempre_vale =
        |g: &&Gesto| matches!(g, Gesto::Parar | Gesto::Esc { .. } | Gesto::Frente(_) | Gesto::Pega(_));
    let todos = todos_os_gestos();
    let faltou: Vec<_> =
        todos.iter().filter(|g| !sempre_vale(g) && !provados.contains(&format!("{g:?}"))).collect();
    assert!(faltou.is_empty(), "nunca apagados: {faltou:?}");
}
