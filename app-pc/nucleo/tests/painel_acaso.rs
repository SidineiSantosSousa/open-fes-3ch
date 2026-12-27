//! A T3 com cliques, esforço, fio solto, cabo ruim e paradas ao acaso, de semente fixa: cada canal só contrai depois de um clique dele, no máximo uma vez por clique, e nunca com o leitor aberto.

mod comum;
mod painel_mesa;

use comum::Sorteio;
use nucleo::ligacao::Modo;
use nucleo::painel::{Ajuste, Campo, Gesto, Toque};
use painel_mesa::{Campos, Mesa, aceso};
use std::collections::BTreeSet;

/// O que a placa fez, contra os cliques da pessoa. Canais 1 e 2.
#[derive(Default)]
struct Conta {
    cliques: [u32; 2],
    contracoes: [u32; 2],
    ligado: [bool; 2],
    /// o que a tela mandou fazer, sem o tempo
    ordens: BTreeSet<String>,
}

impl Conta {
    #[track_caller]
    fn anda(&mut self, m: &mut Mesa, voltas: usize) {
        for _ in 0..voltas {
            m.volta();
            if let Some(l) = &m.v().leitor {
                self.ordens.insert(l.ordem.texto.split(':').next().unwrap_or_default().to_string());
            }
            let agora = m.puxando();
            for c in 0..2 {
                self.contracoes[c] += u32::from(agora[c] && !self.ligado[c]);
                self.ligado[c] = agora[c];
                let (contraiu, clicou) = (self.contracoes[c], self.cliques[c]);
                assert!(contraiu <= clicou, "canal {}: {contraiu} contrações, {clicou} cliques", c + 1);
            }
            assert!(!agora.contains(&true) || m.lendo() == 0, "contraiu com o leitor aberto");
        }
    }
}

/// `atraso`: os começos são atrasados, e logo depois de um movimento vem muitas vezes o outro. É aí que uma escuta poderia abrir com um canal ainda por contrair.
#[track_caller]
fn ao_acaso(semente: u64, passos: usize, aprendidos: &[&str], campos: Campos, atraso: bool) -> Conta {
    let mut r = Sorteio::novo(semente);
    let mut m = Mesa::t3_em_sessao(aprendidos, campos);
    let mut x = Conta::default();
    let contrai = |i| Gesto::Contrai(Toque::Movimento(i));
    let mut botoes: Vec<Gesto> =
        (0..3).flat_map(|_| [contrai(0), contrai(1), Gesto::Contrai(Toque::Todos)]).collect();
    botoes.extend([Gesto::Contrai(Toque::Soltar), Gesto::Inicia]);
    botoes.extend([Ajuste::Zerar, Ajuste::Menos, Ajuste::Mais].map(|a| Gesto::Corrente(1, a)));
    for i in [0, 1] {
        botoes.extend([Gesto::Aprende(i), Gesto::Prova(i), Gesto::Facilita(i), Gesto::Dificulta(i)]);
    }
    let canais = |g: &Gesto| -> &[usize] {
        match g {
            Gesto::Contrai(Toque::Movimento(0)) => &[0],
            Gesto::Contrai(Toque::Movimento(1)) => &[1],
            Gesto::Contrai(Toque::Todos) => &[0, 1],
            _ => &[],
        }
    };
    // sem corrente não há pulso, e um pulso na hora errada não apareceria
    for i in 0..if atraso { 2 } else { 0 } {
        m.espera(9.0, |m| m.v().b_toque[i].liga);
        x.cliques[i] += 1;
        m.contrai(i);
        for _ in 0..100 {
            x.anda(&mut m, 1);
            if m.canal(i + 1).mais {
                break;
            }
        }
        m.corrente(i + 1, Ajuste::Mais);
        x.anda(&mut m, 50);
    }

    let mut foi: Option<usize> = None;
    for _ in 0..passos {
        let segue = foi.filter(|_| r.fracao() < 0.6);
        let (sorte, g) = match segue {
            Some(i) => (0.0, contrai(1 - i)),
            None => (r.fracao(), r.escolhe(&botoes)),
        };
        foi = None;
        if sorte < 0.6 {
            if aceso(m.v(), &g) {
                if atraso && let Gesto::Contrai(Toque::Movimento(i)) = g {
                    foi = Some(i);
                }
                if !m.pedido() {
                    canais(&g).iter().for_each(|&c| x.cliques[c] += 1);
                }
                m.clica(g);
            }
        } else if sorte < 0.75 {
            let (canal, forca) = (r.escolhe(&[1, 1, 2]), r.escolhe(&[0, 0, 30, 120, 200]));
            m.cabo.diz(&[&format!("forca {canal} {forca}")]);
        } else if sorte < 0.8 {
            m.cabo.diz(&[&format!("rede 1 {}", r.escolhe(&[60, 60, 60, 260]))]);
        } else if sorte < 0.97 {
            let marca = Gesto::PeloEsforco(r.fracao() < 0.9);
            if aceso(m.v(), &marca) {
                m.clica(marca);
            }
        } else if sorte < 0.98 {
            m.cabo.corta.set(true);
            x.anda(&mut m, r.escolhe(&[15, 60, 125]));
            m.cabo.corta.set(false);
            x.anda(&mut m, 20);
        } else if sorte >= 0.99 {
            m.faz(Gesto::Parar);
        }

        if m.p.l.modo == Modo::Olhando {
            x.anda(&mut m, 200);
            m.comanda_de_novo();
            x.anda(&mut m, 20);
        }
        if m.fase() == Some(1) {
            m.arma();
        }
        x.anda(&mut m, 1 + r.ate(if foi.is_some() { 13 } else { 29 }));
    }
    assert!(!m.p.defeito(), "{}", m.registro());
    assert_eq!(m.cabo.e("infracoes"), "0", "{}", m.cabo.e("primeira"));
    m.nada_da_pessoa();
    x
}

/// Os sorteios juntos passaram por tudo o que interessa: sem isso não provam nada.
#[track_caller]
fn provou(contas: &[Conta]) {
    for c in 0..2 {
        let contracoes: u32 = contas.iter().map(|x| x.contracoes[c]).sum();
        assert!(contracoes as usize > 2 * contas.len(), "canal {}: só {contracoes}", c + 1);
    }
    let ordens: BTreeSet<&str> = contas.iter().flat_map(|x| &x.ordens).map(String::as_str).collect();
    for quer in ["Espere", "Relaxe", "Faça força", "Faça força, esforço 1 de 3"] {
        assert!(ordens.contains(quer), "nenhum chegou em {quer}: {ordens:?}");
    }
}

#[test]
fn com_dois_pelo_esforco() {
    let campos = [(Campo::Ligado, "2"), (Campo::Repouso, "1"), (Campo::Subida, "0"), (Campo::Descida, "0")];
    provou(&[7, 8, 9, 10].map(|semente| ao_acaso(semente, 220, &[":1", ":2"], &campos, false)));
}

#[test]
fn com_um_pelo_esforco_e_outro_por_toque() {
    let campos = [
        (Campo::Ligado, "0,5"),
        (Campo::Repouso, "1"),
        (Campo::Subida, "0"),
        (Campo::Descida, "0"),
        (Campo::Inicio(1), "0,2"),
        (Campo::Inicio(2), "0,8"),
    ];
    provou(&[5, 6, 7, 8].map(|semente| ao_acaso(semente, 160, &[":1"], &campos, true)));
}
