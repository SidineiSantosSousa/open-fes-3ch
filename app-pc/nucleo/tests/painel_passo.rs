//! O próximo passo: a dica da caixa Ordens, o botão que a tela destaca, os campos que ela marca e o que fazer com as mãos na placa.

mod comum;
mod painel_mesa;

use comum::Rumo;
use nucleo::painel::{Ajuste, Caixa, Campo, Dialogo, Gesto, NaPlaca, Toque};
use nucleo::quadro as q;
use painel_mesa::{Campos, Mesa};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;

/// Quem nunca viu o programa e só faz o que a dica manda, no lugar que ela diz: na placa de verdade, ou nas caixas da janela da simulada.
struct Novato {
    m: Mesa,
    /// só na placa simulada
    resistores: Option<Rc<Cell<[bool; 3]>>>,
    /// as dicas que ele leu, menos as que só mandam esperar
    ditas: Vec<String>,
    /// o que ele escreve quando a dica pede
    valores: Campos<'static>,
}

const VALORES: Campos<'static> = &[
    (Campo::Frequencia, "20"),
    (Campo::Fase, "300"),
    (Campo::Intervalo, "80"),
    (Campo::Duracao, "300"),
    (Campo::Ligado, "4"),
    (Campo::Repouso, "4"),
    (Campo::Subida, "0,5"),
    (Campo::Descida, "0,5"),
    (Campo::Inicio(1), "0"),
    (Campo::Inicio(2), "0,5"),
    (Campo::Inicio(3), "0"),
];

impl Novato {
    fn novo(m: Mesa, simulada: bool) -> Novato {
        let mut novato = Novato { m, resistores: None, ditas: vec![], valores: VALORES };
        if simulada {
            let resistores = Rc::new(Cell::default());
            novato.m.p.simula(resistores.clone());
            novato.resistores = Some(resistores);
        }
        novato
    }
    /// Põe e tira resistores: canais de 1 a 3.
    fn resistor(&self, canais: &[usize], sim: bool) {
        for canal in canais {
            self.m.cabo.diz(&[&format!("ohms {canal} {}", if sim { 470 } else { 0 })]);
            if let Some(x) = &self.resistores {
                let mut ha = x.get();
                ha[canal - 1] = sim;
                x.set(ha);
            }
        }
    }
    fn parada(&self, sim: bool) {
        self.m.cabo.diz(&[if sim { "parada 1" } else { "parada 0" }]);
    }

    #[track_caller]
    fn faz_o_que_ela_diz(&mut self) {
        let (passo, dica) = (self.m.v().passo.clone(), self.m.v().t_dica.clone());
        match passo {
            Some(Gesto::ListaPortas) => return self.m.escolhe_porta("COM7"),
            Some(Gesto::Pede(Dialogo::Chave)) => {
                let chave = self.m.pasta.escreve("chave.txt", self.m.cabo.chave());
                return self.m.escolhe_arquivo(Dialogo::Chave, chave);
            }
            // na placa de verdade, quem reconhece a falha já esvaziou as saídas
            Some(Gesto::Reconhece) if self.resistores.is_none() => self.resistor(&[1, 2, 3], false),
            _ => {}
        }
        if let Some(gesto) = passo {
            self.m.clica(gesto);
            return;
        }
        let na_placa = dica.strip_prefix("Na janela \"Placa simulada\", ").unwrap_or(&dica);
        match na_placa {
            "Segure PAREAR na placa por 3 segundos." | "marque Segurar PAREAR por 3 s." => {
                self.m.cabo.diz(&["parear 1"]);
                self.m.anda(3.5);
                self.m.cabo.diz(&["parear 0"]);
            }
            "Falta o teste de partida. Marque que as três saídas estão vazias."
            | "Falta o teste de partida. Se não deu tempo, marque as saídas vazias." => {
                self.m.marca(Caixa::Vazias);
            }
            "Aperte e solte o botão de parada da placa." => {
                self.parada(true);
                self.m.anda(0.5);
                self.parada(false);
                // a placa quer ver o botão solto por um tempo
                self.m.anda(0.7);
            }
            "marque e desmarque o botão de parada."
            | "marque o botão de parada."
            | "Falta o resistor do canal 1. Marque antes o botão de parada."
            | "Aperte o botão de parada e deixe apertado." => self.parada(true),
            "agora desmarque o botão de parada."
            | "desmarque o botão de parada."
            | "O botão de parada está apertado. Para seguir, solte." => self.parada(false),
            "desmarque os resistores para testar." | "desmarque os resistores." => {
                self.resistor(&[1, 2, 3], false);
            }
            "marque o resistor do canal 1." => self.resistor(&[1], true),
            "marque o resistor do canal 2." => self.resistor(&[2], true),
            "marque os resistores dos canais 1 e 2." => self.resistor(&[1, 2], true),
            "Com a carga no lugar, marque as duas caixas ao lado de Armar." => {
                if self.resistores.is_none() {
                    // é agora que ela liga a carga
                    self.resistor(&[1, 2], true);
                }
                let qual = if self.m.v().carga.sim { Caixa::Garra } else { Caixa::Carga };
                self.m.marca(qual);
            }
            x if x.starts_with("Para armar, digite ") || x.starts_with("Para armar, corrija ") => {
                let pede = self.m.v().pede.clone();
                assert!(!pede.is_empty(), "{x}");
                let quais: Vec<_> = self.valores.iter().filter(|x| pede.contains(&x.0)).copied().collect();
                self.m.digita(&quais);
            }
            x if x.starts_with("Arraste a alça do canal") => self.m.arrasta(1, 800),
            // esperar também é um passo
            _ => {}
        }
    }

    /// Só com a dica, até a corrente pedida estar na carga do canal 1.
    #[track_caller]
    fn vai_ate_os_pulsos(&mut self) {
        for vez in 0..9000 {
            let dica = self.m.v().t_dica.clone();
            let conta = dica.contains("Espere ") || dica.starts_with("Teste, passo ") || dica.is_empty();
            if !conta && self.ditas.last() != Some(&dica) {
                self.ditas.push(dica);
            }
            if self.m.fase() == Some(5) && self.m.cabo.alvo(1) >= 800 && self.m.puxando()[0] {
                break;
            }
            // olha a cada volta, para nada piscar, e a mão é mais lenta
            if vez % 25 == 0 {
                self.faz_o_que_ela_diz();
            }
            self.m.anda(0.02);
        }
        let chegou = self.m.canal(1).barra.pedida >= Some(800);
        assert!(chegou, "parou em {:#?}\n{}", self.ditas, self.m.registro());
    }
}

/// Da porta fechada até a corrente na carga.
#[test]
fn quem_so_segue_a_dica_chega_aos_pulsos() {
    for (t3, toque) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut m = Mesa::nova(t3);
        m.clica(Gesto::PorToque(toque));
        let mut novato = Novato::novo(m, false);
        novato.vai_ate_os_pulsos();
        let ate_ligar = [
            "Para começar, escolha a porta na lista.",
            "Para começar, clique em Abrir a porta.",
            "Para dar ordens, escolha antes a chave desta placa.",
            "Para dar ordens, clique antes em Comandar por este PC.",
            "Esperando a placa aceitar o comando.",
            "Segure PAREAR na placa por 3 segundos.",
            "Falta o teste de partida. Marque que as três saídas estão vazias.",
            "Falta o teste de partida. Clique em Testar.",
            // até a notícia seguinte da placa
            "Falta o teste de partida.",
            "Aperte e solte o botão de parada da placa.",
            "Com a carga no lugar, marque as duas caixas ao lado de Armar.",
            "Clique em Armar.",
            "Clique em Iniciar.",
        ];
        let corrente: &[&str] = match toque {
            false => &["Arraste a alça do canal para dar corrente."],
            true => &[
                "Arraste a alça do canal. Depois, clique no botão que o contrai.",
                "Agora clique em \"Canal 1\", embaixo das barras.",
            ],
        };
        assert_eq!(novato.ditas, [&ate_ligar[..], corrente].concat(), "T3: {t3}, por toque: {toque}");
        novato.m.para();
    }
}

/// Na placa simulada, com tudo o que já fez alguém parar no meio do caminho: os resistores postos antes do teste, a parada marcada e campos vazios.
#[test]
fn na_placa_simulada_a_dica_desfaz_o_que_trava() {
    for (t3, toque) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut m = Mesa::nova(t3);
        m.clica(Gesto::PorToque(toque));
        m.clica(Gesto::Inclui(2, true));
        m.digita(&[(Campo::Fase, ""), (Campo::Ligado, " "), (Campo::Repouso, ""), (Campo::Inicio(2), "x")]);
        let mut novato = Novato::novo(m, true);
        novato.resistor(&[1, 2, 3], true);
        novato.parada(true);
        novato.vai_ate_os_pulsos();
        let depois_da_porta = novato.ditas.iter().skip(4).map(String::as_str);
        let ate_ligar = [
            "Esperando a placa aceitar o comando.",
            "Na janela \"Placa simulada\", marque Segurar PAREAR por 3 s.",
            "Na janela \"Placa simulada\", desmarque os resistores para testar.",
            "Na janela \"Placa simulada\", desmarque o botão de parada.",
            "Falta o teste de partida. Marque que as três saídas estão vazias.",
            "Falta o teste de partida. Clique em Testar.",
            "Falta o teste de partida.",
            "Na janela \"Placa simulada\", marque e desmarque o botão de parada.",
            "Na janela \"Placa simulada\", agora desmarque o botão de parada.",
            "Na janela \"Placa simulada\", marque os resistores dos canais 1 e 2.",
            "Para armar, digite Fase, Ligado firme e Repouso.",
            "Com a carga no lugar, marque as duas caixas ao lado de Armar.",
            "Clique em Armar.",
            "Clique em Iniciar.",
        ];
        let corrente: &[&str] = match toque {
            false => &["Arraste a alça do canal para dar corrente."],
            true => &[
                "Arraste a alça do canal. Depois, clique no botão que o contrai.",
                "Agora clique em \"Canal 1\", embaixo das barras.",
            ],
        };
        let deve = [&ate_ligar[..], corrente].concat();
        assert_eq!(depois_da_porta.collect::<Vec<_>>(), deve, "T3: {t3}, por toque: {toque}");
        assert_eq!(novato.m.disse("FALHA"), 0, "{}", novato.m.registro());
        novato.m.para();
    }
}

/// O teste feito com alguma coisa nas saídas acaba em falha. A dica leva de volta, na ordem das regras: parada apertada, 15 s, saídas vazias, reconhecer, e só então soltar.
#[test]
fn da_falha_ate_os_pulsos() {
    for simulada in [false, true] {
        let mut m = Mesa::nova(false);
        m.comanda();
        let mut novato = Novato::novo(m, simulada);
        novato.resistor(&[1, 2, 3], true);
        let m = &mut novato.m;
        m.espera(12.0, |m| m.v().vazias.liga);
        m.marca(Caixa::Vazias);
        assert_eq!(m.v().passo.is_none(), simulada, "na simulada, antes de Testar saem os resistores");
        m.clica(Gesto::Testa);
        m.espera(20.0, |m| m.v().t_dica.contains("botão de parada"));
        m.cabo.diz(&["parada 1"]);
        m.anda(0.5);
        m.cabo.diz(&["parada 0"]);
        m.espera(20.0, |m| m.fase() == Some(7));
        assert_eq!(m.p.l.estado.unwrap().motivo, 48);
        novato.vai_ate_os_pulsos();
        let na_real = [
            "Aperte o botão de parada e deixe apertado.",
            "Esvazie as três saídas e clique em Reconhecer a falha.",
            "O botão de parada está apertado. Para seguir, solte.",
            "Falta o teste de partida. Marque que as três saídas estão vazias.",
        ];
        let na_outra = [
            "Na janela \"Placa simulada\", marque o botão de parada.",
            "Na janela \"Placa simulada\", desmarque os resistores.",
            "Clique em Reconhecer a falha.",
            "Na janela \"Placa simulada\", desmarque o botão de parada.",
            "Falta o teste de partida. Marque que as três saídas estão vazias.",
        ];
        let deve = if simulada { &na_outra[..] } else { &na_real[..] };
        assert_eq!(novato.ditas[..deve.len()], *deve);
        novato.m.para();
    }
}

/// Ligada sem o resistor do canal, na placa simulada: a carga só se mexe com a parada apertada, e então tudo se refaz.
#[test]
fn da_carga_solta_ate_os_pulsos() {
    let mut novato = Novato::novo(Mesa::testada(false), true);
    novato.resistor(&[1, 2, 3], false);
    novato.m.arma_e_inicia();
    novato.m.arrasta(1, 800);
    novato.m.espera(5.0, |m| m.p.l.estado.is_some_and(|e| e.canais[0].solto));
    novato.vai_ate_os_pulsos();
    let deve = [
        "Falta o resistor do canal 1. Marque antes o botão de parada.",
        "Na janela \"Placa simulada\", marque o resistor do canal 1.",
        "Na janela \"Placa simulada\", desmarque o botão de parada.",
        "Com a carga no lugar, marque as duas caixas ao lado de Armar.",
        "Clique em Armar.",
        "Clique em Iniciar.",
        "Arraste a alça do canal para dar corrente.",
    ];
    assert_eq!(novato.ditas, deve);
    novato.m.para();
}

/// Na placa simulada dá para devolver o resistor com um clique, sem a parada. O aviso da placa ainda está lá, e uma corrente nova o apaga.
#[test]
fn com_o_resistor_de_volta_a_dica_segue() {
    for toque in [false, true] {
        let mut m = Mesa::testada(false);
        m.clica(Gesto::PorToque(toque));
        let mut novato = Novato::novo(m, true);
        novato.resistor(&[1, 2, 3], false);
        let m = &mut novato.m;
        m.arma_e_inicia();
        if toque {
            m.contrai(0);
            m.espera(1.0, |m| m.canal(1).mais);
        }
        m.arrasta(1, 800);
        m.espera(5.0, |m| m.p.l.estado.is_some_and(|e| e.canais[0].solto));
        assert_eq!(m.v().t_dica, "Falta o resistor do canal 1. Marque antes o botão de parada.");
        novato.resistor(&[1], true);
        novato.m.anda(0.1);
        assert!(novato.m.p.l.estado.is_some_and(|e| e.canais[0].solto), "o aviso ainda está lá");
        novato.vai_ate_os_pulsos();
        assert!(novato.ditas[0].starts_with("Arraste a alça do canal"), "{:?}", novato.ditas);
        let falhou = |dica: &String| dica.contains("resistor") || dica.contains("parada");
        assert!(!novato.ditas.iter().any(falhou), "{:?}", novato.ditas);
        novato.m.para();
    }
}

/// Por toque, com a corrente escolhida, a dica segue o botão que contrai o canal. No descanso, a mesma conta que ele mostra, e de dois a menor; aceso, clique nele; do clique até a contração, nada.
#[test]
fn com_a_corrente_escolhida_a_dica_segue_o_botao() {
    let mut m = Mesa::pronta(true, &[(Campo::Ligado, "2"), (Campo::Repouso, "9")]);
    let texto = |m: &Mesa, i: usize| m.v().b_toque[i].texto.clone();
    let escolhe_no_descanso = |m: &mut Mesa, i: usize| {
        m.espera(5.0, |m| texto(m, i) == "Contraindo");
        m.espera(5.0, |m| texto(m, i) != "Contraindo");
        m.arrasta(i + 1, 800);
    };
    for i in [1, 0] {
        m.contrai(i);
        escolhe_no_descanso(&mut m, i);
    }
    let mut contou = BTreeSet::new();
    while let Some(s) = texto(&m, 1).strip_prefix("Canal 2: ") {
        let deve = format!("Espere {s}. Depois, clique em \"Canal 2\".");
        assert_eq!((&m.v().t_dica, &m.v().passo), (&deve, &None));
        contou.insert(s.to_string());
        m.volta();
    }
    assert!(contou.len() > 4 && texto(&m, 0).starts_with("Canal 1: "), "{contou:?}");
    assert_eq!(m.v().t_dica, "Agora clique em \"Canal 2\", embaixo das barras.");
    assert_eq!(m.v().passo, Some(Gesto::Contrai(Toque::Movimento(1))));

    for cabo in [0, 200] {
        m.cabo.ida.set(cabo);
        m.espera(12.0, |m| m.v().b_toque[1].liga);
        m.contrai(1);
        while texto(&m, 1) != "Contraindo" {
            assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None));
            m.volta();
        }
        m.corrente(2, Ajuste::Zerar);
        escolhe_no_descanso(&mut m, 1);
    }
    m.para();
}

/// Quem ainda está com a corrente em zero não conta, aceso ou no descanso. Com um canal contraindo, a dica espera. E sem notícia da placa o botão se apaga, e ela com ele.
#[test]
fn a_dica_so_fala_do_canal_com_corrente() {
    let mut m = Mesa::pronta(true, &[(Campo::Ligado, "2"), (Campo::Repouso, "9")]);
    let texto = |m: &Mesa, i: usize| m.v().b_toque[i].texto.clone();
    // sem corrente em nenhum, é a alça de quem contrai
    m.contrai(1);
    m.espera(5.0, |m| texto(m, 1) == "Contraindo");
    assert_eq!(m.v().t_dica, "Arraste a alça do canal 2 para dar corrente.");
    m.espera(15.0, |m| m.v().b_toque[1].liga);
    for (i, outro) in [(0, 2), (1, 1)] {
        m.arrasta(outro, 800);
        m.contrai(i);
        m.espera(5.0, |m| texto(m, i) == "Contraindo");
        m.anda(0.3);
        assert_eq!((&texto(&m, i)[..], &m.v().t_dica[..]), ("Contraindo", ""));
        m.corrente(outro, Ajuste::Zerar);
        m.espera(5.0, |m| texto(m, i) != "Contraindo");
    }
    m.arrasta(2, 800);
    assert!(texto(&m, 0).starts_with("Canal 1: "));
    while let Some(s) = texto(&m, 1).strip_prefix("Canal 2: ") {
        assert_eq!(m.v().t_dica, format!("Espere {s}. Depois, clique em \"Canal 2\"."));
        m.volta();
    }
    assert!(m.v().b_toque[0].liga);
    assert_eq!(m.v().t_dica, "Agora clique em \"Canal 2\", embaixo das barras.");
    m.cabo.corta.set(true);
    while m.v().b_toque[1].liga {
        m.volta();
    }
    for _ in 0..20 {
        assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None));
        m.volta();
    }
}

/// No movimento de dois canais basta a corrente de um, e no descanso a conta é a do que demora mais, como no botão.
#[test]
fn com_dois_canais_num_movimento() {
    let mut m = Mesa::testada(false);
    m.estudo("ramirez", 0, None);
    m.digita(VALORES);
    m.digita(&[(Campo::Repouso, "9"), (Campo::Inicio(2), "4")]);
    m.arma_e_inicia();
    m.contrai(0);
    m.espera(5.0, |m| m.v().b_toque[0].texto == "Contraindo");
    assert_eq!(m.v().t_dica, "Arraste as alças dos canais 1 e 2 para dar corrente.");
    m.espera(9.0, |m| m.v().b_toque[0].texto != "Contraindo");
    m.arrasta(1, 800);
    let mut contou = 0;
    while let Some(s) = m.v().b_toque[0].texto.strip_prefix("Abrir: ") {
        assert_eq!(m.v().t_dica, format!("Espere {s}. Depois, clique em \"Abrir\"."));
        contou += 1;
        m.volta();
    }
    assert!(contou > 100, "{contou}");
    assert_eq!(m.v().t_dica, "Agora clique em \"Abrir\", embaixo das barras.");
    // depois da primeira contração com corrente a pessoa já sabe, e a dica se cala também no descanso
    m.contrai(0);
    m.espera(5.0, |m| m.v().b_toque[0].texto == "Contraindo");
    m.espera(9.0, |m| m.v().b_toque[0].texto != "Contraindo");
    m.anda(1.0);
    assert_eq!(m.v().t_dica, "");
    m.para();
}

/// Os 15 s se contam do aperto. Soltar no meio começa a conta de novo, e antes dela ninguém é mandado mexer nas saídas nem reconhecer.
#[test]
fn numa_falha_a_parada_fica_15_s_apertada() {
    let mut m = Mesa::testada(false);
    m.arma_e_inicia();
    m.cabo.diz(&["defeito apaga_saude 1 1"]);
    m.espera(3.0, |m| m.fase() == Some(7));
    let cedo = |m: &Mesa| {
        let dica = &m.v().t_dica;
        assert!(!dica.contains("saídas") && !dica.contains("Reconhecer"), "{dica}");
        assert_eq!(m.v().passo, None);
    };
    m.anda(20.0);
    cedo(&m);
    assert_eq!(m.v().placa, Some(NaPlaca::Aperta));
    m.cabo.diz(&["parada 1"]);
    for _ in 0..700 {
        m.anda(0.02);
        cedo(&m);
    }
    assert!(m.v().t_dica.starts_with("O botão de parada está apertado. Espere "), "{}", m.v().t_dica);
    m.cabo.diz(&["parada 0"]);
    m.anda(0.6);
    assert_eq!(m.v().t_dica, "Aperte o botão de parada e deixe apertado.");
    m.cabo.diz(&["parada 1"]);
    let antes = m.cabo.agora();
    m.espera(20.0, |m| m.v().passo == Some(Gesto::Reconhece));
    let durou = m.cabo.agora() - antes;
    assert!((15.0..15.6).contains(&durou), "{durou}");
    // o 4 é sem o cristal: a placa não sai da falha até desligar
    for (resultado, deve) in
        [(16, "A ordem não valeu. Tente de novo."), (4, "A placa não aceitou. Desligue e ligue os 12 V.")]
    {
        m.cabo.filtra_volta(move |x| match (x.tipo, x.dados.first()) {
            (q::RESPOSTA, Some(&q::RECONHECER)) => {
                let mut dados = x.dados.clone();
                dados[1] = resultado;
                Rumo::Vira(dados)
            }
            (q::ESTADO | q::AVISO, _) => {
                let mut dados = x.dados.clone();
                dados[0] = 7;
                Rumo::Vira(dados)
            }
            _ => Rumo::Passa,
        });
        m.clica(Gesto::Reconhece);
        m.anda(1.0);
        assert_eq!(m.v().t_dica, deve);
    }
}

/// Parada e com o botão apertado, na placa de verdade a carga espera 15 s, contados do aperto, e a espera que a placa pede vem antes. Na simulada o resistor entra e sai com um clique.
#[test]
fn para_mexer_na_carga_sao_15_s_com_a_parada_apertada() {
    const APERTADA: &str = "O botão de parada está apertado.";
    let mut m = Mesa::testada(false);
    let aperta = |m: &mut Mesa| {
        m.cabo.diz(&["parada 1"]);
        m.espera(1.0, |m| m.p.l.estado.is_some_and(|e| e.parada_apertada));
        m.cabo.agora()
    };
    for solta_no_meio in [true, false] {
        let desde = aperta(&mut m);
        while m.cabo.agora() - desde < if solta_no_meio { 8.0 } else { 15.0 } {
            let falta = (15.0 - (m.cabo.agora() - desde)).ceil();
            assert_eq!(m.v().t_dica, format!("{APERTADA} Espere {falta} s para mexer na carga."));
            m.volta();
        }
        if solta_no_meio {
            m.cabo.diz(&["parada 0"]);
            m.anda(0.6);
            assert!(!m.v().t_dica.contains("Espere"), "{}", m.v().t_dica);
        }
    }
    assert_eq!(m.v().t_dica, format!("{APERTADA} Para seguir, solte."));

    // recém-ligada, a placa pede 10 s
    let mut m = Mesa::nova(false);
    m.comanda();
    aperta(&mut m);
    let pede = m.p.l.estado.map_or(0, |e| e.espera_s);
    assert!(pede > 0);
    assert_eq!(m.v().t_dica, format!("{APERTADA} Espere {pede} s."));
    m.espera(10.0, |m| m.p.l.estado.is_some_and(|e| e.espera_s == 0));
    assert!(m.v().t_dica.ends_with(" s para mexer na carga."), "{}", m.v().t_dica);
    m.p.simula(Rc::default());
    m.anda(0.1);
    assert_eq!(m.v().t_dica, "Na janela \"Placa simulada\", desmarque o botão de parada.");
}

/// Os passos do teste, como a placa os conta: do 5 ao 9 ela passa uma vez por canal, e a dica avisa, para a volta ao 5 não parecer defeito.
#[test]
fn os_passos_do_teste() {
    let mut m = Mesa::nova(false);
    m.comanda();
    m.espera(12.0, |m| m.v().vazias.liga);
    m.marca(Caixa::Vazias);
    m.clica(Gesto::Testa);
    m.espera(5.0, |m| m.fase() == Some(2));
    let mut passos = vec![];
    while m.fase() == Some(2) {
        let passo = m.p.l.estado.expect("há notícia").passo;
        let deve = match passo {
            4 => "Aperte e solte o botão de parada da placa.".to_string(),
            5.. => format!("Teste, passo {passo} de 9. Os passos 5 a 9 se repetem em cada canal."),
            _ => format!("Teste, passo {passo} de 9."),
        };
        assert_eq!(m.v().t_dica, deve);
        if passos.last() != Some(&passo) {
            passos.push(passo);
            m.cabo.diz(&[if passo == 4 { "parada 1" } else { "parada 0" }]);
        } else if passo == 4 {
            m.anda(0.5);
            m.cabo.diz(&["parada 0"]);
        }
        m.volta();
    }
    assert_eq!(m.disse("O teste de partida passou"), 1, "{passos:?}\n{}", m.registro());
    let voltou = passos.windows(2).filter(|x| x[1] < x[0]).count();
    assert_eq!((voltou, passos[0]), (2, 1), "{passos:?}");
}

/// Quando desarmar pode não ter desligado, ou a parada não funciona, a dica só manda tirar os 12 V: nem soltar, nem testar, nem reconhecer.
#[test]
fn antes_de_tudo_saem_os_12_v() {
    for comanda in [true, false] {
        let mut m = Mesa::testada(false);
        if !comanda {
            m.clica(Gesto::Comanda);
            m.anda(0.5);
        }
        for motivo in [28, 41, 42, 43, 44] {
            // a 2 é o teste de partida, que no passo 4 pede para soltar
            for fase in [7, 1, 2] {
                for apertada in [false, true] {
                    m.cabo.diz(&[if apertada { "parada 1" } else { "parada 0" }]);
                    m.finge(move |x| {
                        x.fase(fase);
                        x.motivo(motivo, 0);
                    });
                    m.anda(1.0);
                    let deve = match (motivo, apertada) {
                        (44, _) => "Tire os 12 V. Não use esta placa.",
                        (_, false) => "Aperte o botão de parada e tire os 12 V.",
                        (_, true) => "O botão de parada está apertado. Tire os 12 V da placa.",
                    };
                    for _ in 0..80 {
                        assert_eq!((&m.v().t_dica[..], &m.v().passo), (deve, &None), "{motivo} {fase}");
                        m.anda(0.2);
                    }
                }
            }
        }
        // a placa conta o último motivo também depois de armada, e aí quem fala é a fase
        m.finge(|x| {
            x.fase(4);
            x.motivo(41, 0);
        });
        m.cabo.diz(&["parada 0"]);
        m.anda(1.0);
        assert_eq!(m.v().t_dica, if comanda { "Clique em Iniciar." } else { "" });
    }
}

/// Com o botão de parada apertado, em qualquer outra fase a dica só diz isso.
#[test]
fn com_o_botao_apertado_nao_se_pede_mais_nada() {
    let mut m = Mesa::testada(false);
    m.cabo.diz(&["parada 1"]);
    for fase in [0, 3, 4, 5, 6, 9] {
        m.finge(move |x| x.fase(fase));
        m.anda(1.0);
        let deve = "O botão de parada está apertado.";
        assert_eq!((&m.v().t_dica[..], &m.v().passo), (deve, &None), "{fase}");
    }
}

/// Só olhando, a dica diz o que falta para dar ordens, e só destaca o que está aceso.
#[test]
fn sem_o_comando() {
    let mut m = Mesa::nova(false);
    m.cabo.portas.borrow_mut().clear();
    m.clica(Gesto::ListaPortas);
    assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None), "a lista já diz para ligar o adaptador");
    m.cabo.portas.borrow_mut().push("COM7".into());
    m.clica(Gesto::ListaPortas);
    assert_eq!(m.v().t_dica, "Para começar, escolha a porta na lista.");
    assert_eq!(m.v().passo, Some(Gesto::ListaPortas));
    m.abre();
    assert_eq!(m.v().t_dica, "", "sem notícia da placa, quem fala é a frase grande");
    m.anda(0.6);
    m.p.usa_chave(&format!("FES1:{}", "B".repeat(32)), "outra.txt").expect("a chave tem o formato certo");
    m.anda(0.6);
    assert_eq!(m.v().fase.texto, "OUTRA PLACA");
    assert_eq!(m.v().passo, Some(Gesto::Pede(Dialogo::Chave)));
    assert_eq!(m.v().t_dica, "Para dar ordens, escolha antes a chave desta placa.");
    m.p.usa_chave(&m.cabo.chave(), "chave.txt").expect("a chave da placa serve");
    m.anda(0.1);
    assert_eq!(m.v().passo, Some(Gesto::Comanda));

    m.finge(|x| x.quem(1));
    m.anda(0.3);
    assert_eq!((&m.v().t_dica[..], &m.v().passo), ("Quem dá as ordens agora é o celular.", &None));
    m.finge(|x| {
        x.quem(1);
        x.fase(5);
    });
    m.anda(0.3);
    assert!(m.p.energia());
    assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None), "com energia não é hora de tomar o comando");
}

/// Refazer o teste, e rodar uma sequência.
#[test]
fn depois_do_teste() {
    let mut m = Mesa::testada(false);
    assert_eq!(
        (&m.v().t_dica[..], &m.v().passo),
        ("Com a carga no lugar, marque as duas caixas ao lado de Armar.", &None)
    );
    m.marca(Caixa::Vazias);
    assert_eq!(m.v().t_dica, "Clique em Testar para refazer o teste.");
    assert_eq!(m.v().passo, Some(Gesto::Testa));
    m.marca(Caixa::Carga);
    m.marca(Caixa::Garra);
    assert_eq!((&m.v().t_dica[..], &m.v().passo), ("Clique em Armar.", &Some(Gesto::Arma)));
    m.sequencia("espera 2\ncorrente 1 2\n");
    assert_eq!((&m.v().t_dica[..], &m.v().passo), ("Clique em Armar e rodar.", &Some(Gesto::Arma)));
    m.clica(Gesto::Arma);
    m.espera(5.0, |m| m.fase() == Some(5));
    m.anda(0.5);
    assert_eq!((m.cabo.alvo(1), &m.v().t_dica[..]), (0, ""), "quem dá a corrente é a sequência");
    m.para();
}

/// Quem não apertou a parada a tempo refaz o teste. Quem apertou não: aí o botão pode estar quebrado.
#[test]
fn o_teste_que_acabou_sem_o_botao() {
    let mut m = Mesa::nova(false);
    m.comanda();
    m.espera(12.0, |m| m.v().vazias.liga);
    m.marca(Caixa::Vazias);
    m.clica(Gesto::Testa);
    m.espera(5.0, |m| m.fase() == Some(2));
    m.espera(90.0, |m| m.fase() == Some(1));
    m.espera(12.0, |m| m.v().vazias.liga);
    assert!(m.v().sobre.contains("Se você apertou e soltou, tire os 12 V"), "{}", m.v().sobre);
    assert_eq!(m.v().t_dica, "Falta o teste de partida. Se não deu tempo, marque as saídas vazias.");
    m.marca(Caixa::Vazias);
    assert_eq!(m.v().t_dica, "Falta o teste de partida. Se não deu tempo, clique em Testar.");
    assert_eq!(m.v().passo, Some(Gesto::Testa));
}

/// De PARAR TUDO até a placa contar que parou, a dica não pede nada. Largar o comando também manda parar.
#[test]
fn parando_a_dica_se_cala() {
    let calada = |m: &mut Mesa| {
        let (mut pedida, mut confirmada) = (0, 0);
        loop {
            match (m.p.l.parada.is_some(), m.p.l.velho()) {
                (true, _) => pedida += 1,
                (_, true) => confirmada += 1,
                _ => break,
            }
            assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None));
            m.volta();
        }
        assert!(pedida > 0 && confirmada > 0, "{pedida} e {confirmada}");
    };
    let mut m = Mesa::testada(false);
    m.demora(50);
    m.arma_e_inicia();
    assert_eq!(m.v().t_dica, "Arraste a alça do canal para dar corrente.");
    m.faz(Gesto::Parar);
    calada(&mut m);
    m.clica(Gesto::Comanda);
    calada(&mut m);
    assert_eq!(m.v().passo, Some(Gesto::Comanda));
}

/// Com corrente a dica some. Com a carga solta ela lembra que antes de mexer nela vem a parada.
#[test]
fn com_corrente_a_dica_some() {
    let mut m = Mesa::pulsa();
    assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None));
    m.demora(50);
    m.corrente(1, Ajuste::Zerar);
    let desce = |m: &Mesa| m.p.l.estado.is_some_and(|e| e.canais[0].pedida != 0);
    assert!(desce(&m));
    while desce(&m) {
        assert_eq!(m.v().t_dica, "");
        m.volta();
    }
    assert_eq!(m.v().t_dica, "Arraste a alça do canal para dar corrente.");
    m.demora(0);
    m.cabo.diz(&["ohms 1 0"]);
    m.arrasta(1, 1200);
    m.espera(5.0, |m| m.canal(1).aviso.texto == "carga solta: zerado");
    assert_eq!(m.v().t_dica, "Canal 1: carga solta. Aperte a parada e espere 15 s para mexer nela.");
    assert_eq!((&m.v().passo, m.v().placa), (&None, Some(NaPlaca::Aperta)));
    m.p.simula(Rc::default());
    m.anda(0.1);
    assert_eq!(m.v().t_dica, "Falta o resistor do canal 1. Marque antes o botão de parada.");
    m.cabo.diz(&["ohms 1 470"]);
    m.faz(Gesto::Parar);
    assert_eq!(m.v().passo, None, "parando não há próximo passo");
}

/// Em ciclo a corrente só sobe com o canal contraindo: levada a alça antes disso, a dica manda esperar, em vez de se calar. Num ensaio contínuo ela sobe logo.
#[test]
fn em_ciclo_a_corrente_espera_o_canal() {
    let ciclo = [(Campo::Duracao, "60"), (Campo::Repouso, "10"), (Campo::Inicio(2), "10")];
    for (campos, espera) in [(&ciclo[..], true), (&[(Campo::Repouso, "0")], false)] {
        let mut m = Mesa::pronta(false, campos);
        m.arrasta(2, 800);
        while m.canal(2).valor == "0,0 mA" {
            let deve = if espera && !m.estado(2).puxa {
                "A corrente sobe quando o canal contrair. Espere."
            } else {
                ""
            };
            assert_eq!(m.v().t_dica, deve);
            m.volta();
        }
        assert_eq!(m.v().t_dica, "");
        m.para();
    }

    // o canal 2 só começaria depois do fim, e no canal 1 o fim da sessão é o fim do ciclo, como em vários estudos
    let depois = [(Campo::Duracao, "8"), (Campo::Repouso, "10"), (Campo::Inicio(2), "10")];
    let junto = [
        (Campo::Duracao, "20"),
        (Campo::Subida, "1"),
        (Campo::Ligado, "3"),
        (Campo::Descida, "1"),
        (Campo::Repouso, "5"),
    ];
    for (canal, campos, anda) in [(2, &depois[..], 0.0), (1, &junto[..], 15.5)] {
        let mut m = Mesa::pronta(false, campos);
        m.anda(anda);
        m.arrasta(canal, 800);
        while m.fase() == Some(5) {
            assert_eq!(m.v().t_dica, "O ensaio acaba antes da próxima contração.");
            m.volta();
        }
    }
}

/// Armar só fica azul quando ele vai mesmo armar. Enquanto não, a dica e os campos marcados dizem o que falta.
#[test]
fn armar_so_fica_azul_quando_vai_armar() {
    const TEXTOS: [&str; 14] =
        ["", " ", "20", "300", "4", "0,5", "0", "0,55", "x", "1.5", "-3", "999", "1e9", "2,"];
    let mut sorteio = comum::Sorteio::novo(7);
    let mut m = Mesa::testada(false);
    let campos: Vec<Campo> = Campo::VALORES.into_iter().chain((1..=3).map(Campo::Inicio)).collect();
    let (mut armou, mut faltou) = (0, 0);
    for vez in 0..400 {
        // quase sempre poucos campos errados de cada vez
        m.digita(VALORES);
        for _ in 0..sorteio.ate(4) {
            m.digita(&[(sorteio.escolhe(&campos), sorteio.escolhe(&TEXTOS))]);
        }
        for canal in 1..=3 {
            m.clica(Gesto::Inclui(canal, sorteio.ate(3) != 0));
        }
        m.clica(Gesto::PorToque(sorteio.ate(2) != 0));
        m.confirma();
        let (azul, dica, pede) = (m.v().passo.is_some(), m.v().t_dica.clone(), m.v().pede.clone());
        assert_eq!(azul, dica == "Clique em Armar.", "{dica}");
        let linhas = m.p.registro().len();
        m.clica(Gesto::Arma);
        let dito = m.p.registro()[linhas][10..].to_string();
        // azul só quando a placa, que é quem sabe, arma mesmo
        assert_eq!(azul, m.ate(1.0, |m| m.v().b_inicia.liga), "{vez}: {dica}, e depois {dito}");
        if azul {
            armou += 1;
            assert_eq!(pede, []);
            m.para();
            m.espera(15.0, |m| m.v().carga.liga);
        } else {
            faltou += 1;
            // quem recusou, este PC ou a placa, deu o mesmo motivo
            assert_eq!(m.v().t_dica, dica, "{vez}: {dito}");
            assert!(!pede.is_empty() || dica == "Escolha ao menos um canal.", "{dica}");
            // o primeiro erro do registro está entre os campos marcados
            let que = |c: &Campo| match c {
                Campo::Inicio(canal) => format!("começo do canal {canal}"),
                _ => nucleo::programas::CAMPOS[c.lugar()].to_string(),
            };
            if dito.starts_with("Falta digitar") || dito.starts_with("Não entendi") {
                assert!(pede.iter().any(|c| dito.contains(&que(c))), "{pede:?} {dito}");
                assert!(dica.starts_with("Para armar, "), "{dica}");
            }
            // e corrigir só os marcados basta, um erro depois do outro
            for _ in 0..5 {
                let pede = m.v().pede.clone();
                let certos: Vec<_> = VALORES.iter().filter(|x| pede.contains(&x.0)).copied().collect();
                m.digita(&certos);
            }
            let depois = &m.v().t_dica;
            let sem_canal = depois == "Escolha ao menos um canal.";
            assert!(
                sem_canal || depois == "Com a carga no lugar, marque as duas caixas ao lado de Armar.",
                "{depois}"
            );
        }
    }
    assert!(armou > 50 && faltou > 150, "{armou} e {faltou}");
}

/// Os limites que a dica conhece são os da placa: com o último valor bom ela arma, e com o primeiro ruim recusa pelo mesmo motivo.
#[test]
fn os_limites_sao_os_da_placa() {
    use Campo::{Descida, Fase, Frequencia, Inicio, Intervalo, Ligado, Repouso, Subida};
    const ARMA: &str = "Clique em Armar.";
    let mut m = Mesa::testada(false);
    let mut tenta = |valores: Campos, deve: &str, pede: &[Campo]| {
        m.digita(VALORES);
        m.digita(valores);
        m.confirma();
        assert_eq!((&m.v().t_dica[..], &m.v().pede[..]), (deve, pede), "{valores:?}");
        let marca = m.cabo.quantas();
        m.clica(Gesto::Arma);
        let armou = m.ate(1.0, |m| m.v().b_inicia.liga);
        assert_eq!((armou, m.cabo.vezes(q::PROGRAMA, marca)), (deve == ARMA, 1), "{valores:?}");
        match armou {
            true => m.para(),
            false => assert_eq!(m.v().t_dica, deve, "{valores:?}"),
        }
    };
    let frequencia = "A frequência vai de 1 a 100 Hz.";
    let fase = "A fase vai de 120 a 500 µs.";
    let intervalo = "O intervalo vai de 80 a 200 µs.";
    let soma = "A soma dos tempos vai de 1 a 300 s.";
    let rampas = "A subida e a descida vão até 10 s.";
    let zero = "Ponha ao menos 0,1 s em Ligado firme.";
    let comeco = "O começo do canal 1 não pode passar do Repouso.";
    // sem rampas, e com o começo em zero
    let seco: Campos = &[(Subida, "0"), (Descida, "0"), (Inicio(2), "0")];
    for (junto, campo, bom, ruim, porque, pede) in [
        (&[][..], Frequencia, "1", "0", frequencia, &[Frequencia][..]),
        // as duas fases ocupam 10% do tempo, o máximo dela
        (&[(Fase, "500")], Frequencia, "100", "101", frequencia, &[Frequencia]),
        (&[], Fase, "120", "119", fase, &[Fase]),
        (&[], Fase, "500", "501", fase, &[Fase]),
        (&[], Intervalo, "80", "79", intervalo, &[Intervalo]),
        (&[], Intervalo, "200", "201", intervalo, &[Intervalo]),
        (&[seco, &[(Ligado, "0,5")]].concat(), Repouso, "0,5", "0,4", soma, &[Ligado, Repouso]),
        (&[], Ligado, "295", "295,1", soma, &[Ligado, Repouso]),
        (seco, Ligado, "0,1", "0", zero, &[Ligado]),
        (&[], Subida, "10", "10,1", rampas, &[Subida]),
        (&[], Descida, "10", "10,1", rampas, &[Descida]),
        (&[], Inicio(1), "4", "4,1", comeco, &[Repouso, Inicio(1)]),
    ] {
        tenta(&[junto, &[(campo, bom)]].concat(), ARMA, &[]);
        tenta(&[junto, &[(campo, ruim)]].concat(), porque, pede);
    }
}

/// O campo em que a pessoa está escrevendo não se marca, e muitos campos não enchem a linha de nomes.
#[test]
fn os_campos_que_faltam() {
    let mut m = Mesa::testada(false);
    m.digita(&[(Campo::Fase, ""), (Campo::Repouso, "")]);
    assert_eq!(m.v().pede, [Campo::Fase, Campo::Repouso]);
    m.p.escrevendo(Some(Campo::Fase));
    m.anda(0.02);
    assert_eq!(m.v().pede, [Campo::Repouso]);
    assert_eq!(m.v().t_dica, "Para armar, digite Fase e Repouso.");
    m.p.escrevendo(None);
    for (texto, deve) in [
        ("", "Para armar, digite os 11 valores que faltam no Ensaio."),
        ("1,55", "Para armar, corrija Frequência: tem de ser um número inteiro."),
        ("x", "Para armar, corrija Frequência: tem de ser um número inteiro."),
    ] {
        for canal in 1..=3 {
            m.clica(Gesto::Inclui(canal, true));
        }
        for campo in Campo::VALORES.into_iter().chain((1..=3).map(Campo::Inicio)) {
            m.digita(&[(campo, texto)]);
        }
        assert_eq!(m.v().t_dica, deve);
    }
    m.digita(VALORES);
    assert_eq!(m.v().pede, []);
    m.digita(&[(Campo::Inicio(3), "500"), (Campo::Repouso, "400"), (Campo::Frequencia, "300")]);
    assert_eq!(m.v().t_dica, "A frequência vai de 1 a 100 Hz.");
    assert_eq!(m.v().pede, [Campo::Frequencia, Campo::Ligado, Campo::Repouso, Campo::Inicio(3)]);
    m.digita(VALORES);
    m.digita(&[(Campo::Fase, ""), (Campo::Ligado, ""), (Campo::Inicio(3), "")]);
    assert_eq!(m.v().t_dica, "Para armar, digite Fase, Ligado firme e o começo do canal 3.");
    // 44 letras de nomes ainda cabem, e 45 não
    m.digita(VALORES);
    m.digita(&[(Campo::Fase, ""), (Campo::Duracao, ""), (Campo::Repouso, ""), (Campo::Inicio(1), "")]);
    assert_eq!(m.v().t_dica, "Para armar, digite Fase, Duração, Repouso e o começo do canal 1.");
    m.digita(VALORES);
    m.digita(&[(Campo::Intervalo, ""), (Campo::Ligado, ""), (Campo::Inicio(1), "")]);
    assert_eq!(m.v().t_dica, "Para armar, digite os 3 valores que faltam no Ensaio.");
    m.digita(VALORES);
    m.digita(&[(Campo::Inicio(3), "x")]);
    assert_eq!(m.v().t_dica, "Para armar, corrija o começo do canal 3: não é um número.");
    m.digita(&[(Campo::Inicio(3), "1,25")]);
    assert_eq!(m.v().t_dica, "Os tempos vão de 0,1 em 0,1 s: há um com casas demais.");
    assert_eq!(m.v().pede, [Campo::Inicio(3)]);
    // com uma sequência, os números são os dela
    m.digita(&[(Campo::Frequencia, "200")]);
    m.sequencia("corrente 1 2\nespera 1\n");
    assert_eq!(
        (&m.v().pede[..], &m.v().t_dica[..]),
        (&[][..], "Com a carga no lugar, marque as duas caixas ao lado de Armar.")
    );
    // o que a placa não aceita no arquivo a dica diz, antes e depois de ela recusar
    const COMECO: &str = "O começo do canal 2 não pode passar do Repouso.";
    m.sequencia("canais 1 2\nrepouso 0\ninicio 2 0,5\ncorrente 1 2\nespera 1\n");
    assert_eq!((&m.v().pede[..], &m.v().t_dica[..]), (&[][..], COMECO));
    m.confirma();
    m.clica(Gesto::Arma);
    m.anda(1.0);
    assert!(m.registro().contains("Um valor está fora do que a placa aceita."), "{}", m.registro());
    assert_eq!(m.v().t_dica, COMECO);
}

/// Só se marca o que há para corrigir: não o começo de um canal de fora, nem um valor que está bem no limite.
#[test]
fn o_que_esta_certo_nao_se_marca() {
    use Campo::{Descida, Duracao, Fase, Frequencia, Inicio, Ligado, Repouso, Subida};
    const NADA: &str = "Com a carga no lugar, marque as duas caixas ao lado de Armar.";
    const DURA: &str = "A duração do ensaio vai de 1 a 300 s.";
    let mut m = Mesa::testada(false);
    m.clica(Gesto::PorToque(true));
    for (valores, deve, pede) in [
        (&[(Fase, ""), (Inicio(3), "")][..], "Para armar, digite Fase.", &[Fase][..]),
        // por toque, 0,5 s ligado é o menos que se pode
        (
            &[(Subida, "0"), (Ligado, "0,5"), (Repouso, "1,25")],
            "Os tempos vão de 0,1 em 0,1 s: há um com casas demais.",
            &[Repouso],
        ),
        (&[(Duracao, "0")], DURA, &[Duracao]),
        (&[(Duracao, "1")], NADA, &[]),
        (&[(Duracao, "300")], NADA, &[]),
        (&[(Duracao, "301")], DURA, &[Duracao]),
        // com o repouso negativo, quem está errado é ele, e não o começo dos canais
        (&[(Repouso, "-1")], "Para armar, corrija Repouso: não pode ser negativo.", &[Repouso]),
        (&[(Descida, "-0,5")], "Para armar, corrija Descida: não pode ser negativo.", &[Descida]),
        (
            &[(Inicio(1), "-1")],
            "Para armar, corrija o começo do canal 1: não pode ser negativo.",
            &[Inicio(1)],
        ),
        (&[(Repouso, "0"), (Inicio(1), "0")], NADA, &[]),
        (&[(Frequencia, "-5")], "A frequência vai de 1 a 100 Hz.", &[Frequencia]),
        // por toque, a frase é a que diz o mínimo de verdade
        (
            &[(Subida, "0"), (Descida, "0"), (Ligado, "0")],
            "Por toque, ponha ao menos 0,5 s em Ligado firme.",
            &[Ligado],
        ),
    ] {
        m.digita(VALORES);
        m.digita(valores);
        assert_eq!((&m.v().t_dica[..], &m.v().pede[..]), (deve, pede), "{valores:?}");
    }
}

/// O que a placa não aceitou fica dito em cima dos botões até a pessoa fazer outra coisa. Trocar de janela não conta.
#[test]
fn a_ordem_recusada_diz_por_que() {
    let mut m = Mesa::nova(false);
    m.comanda();
    m.espera(12.0, |m| m.v().vazias.liga);
    m.cabo.filtra_volta(|x| match (x.tipo, x.dados.first()) {
        (q::RESPOSTA, Some(&q::TESTAR)) => Rumo::Vira([&[q::TESTAR, 9], &x.dados[2..]].concat()),
        // ela continua parada
        (q::ESTADO | q::AVISO, _) => Rumo::Vira([&[1], &x.dados[1..]].concat()),
        _ => Rumo::Passa,
    });
    m.marca(Caixa::Vazias);
    m.clica(Gesto::Testa);
    m.anda(1.0);
    assert_eq!(m.v().t_dica, "Falta o teste de partida. Espere um pouco e tente de novo.");
    m.marca(Caixa::Vazias);
    assert_eq!(m.v().t_dica, "Falta o teste de partida. Clique em Testar.");

    // a placa perdeu o teste: isso ela conta em toda notícia, e a dica diz o que fazer
    let mut m = Mesa::testada(false);
    m.confirma();
    let perdeu = Cell::new(false);
    m.cabo.filtra_volta(move |x| match (x.tipo, x.dados.first()) {
        (q::RESPOSTA, Some(&q::ARMAR)) => {
            perdeu.set(true);
            Rumo::Vira([&[q::ARMAR, 5], &x.dados[2..]].concat())
        }
        (q::ESTADO | q::AVISO, _) if perdeu.get() => {
            let mut dados = x.dados.clone();
            (dados[0], dados[4]) = (1, dados[4] & !1);
            Rumo::Vira(dados)
        }
        _ => Rumo::Passa,
    });
    m.clica(Gesto::Arma);
    m.anda(1.0);
    assert_eq!(m.v().t_dica, "Falta o teste de partida. Marque que as três saídas estão vazias.");

    // o programa que ficou na placa não é o que saiu daqui
    let mut m = Mesa::testada(false);
    m.confirma();
    m.cabo.filtra_volta(|x| match (x.tipo, x.dados.first()) {
        (q::RESPOSTA, Some(&q::PROGRAMA)) => Rumo::Vira([&x.dados[..6], &[0; 4]].concat()),
        _ => Rumo::Passa,
    });
    m.clica(Gesto::Arma);
    m.anda(1.0);
    assert_eq!(m.v().t_dica, "O programa não confere. Arme de novo.");

    let mut m = Mesa::testada(false);
    m.cabo.diz(&["defeito vin_mv 9000"]);
    m.confirma();
    m.clica(Gesto::Arma);
    m.anda(1.0);
    m.faz(Gesto::Frente(false));
    m.anda(5.0);
    m.faz(Gesto::Frente(true));
    assert_eq!(m.v().t_dica, "A fonte está fora de 10,5 a 13,5 V.");
    m.cabo.diz(&["defeito vin_mv 12000"]);
    for (campo, texto, deve) in [
        (Campo::Fase, "50", "A fase vai de 120 a 500 µs."),
        (Campo::Frequencia, "200", "A frequência vai de 1 a 100 Hz."),
        (Campo::Intervalo, "10", "O intervalo vai de 80 a 200 µs."),
    ] {
        m.digita(VALORES);
        m.digita(&[(campo, texto)]);
        m.confirma();
        m.clica(Gesto::Arma);
        m.anda(1.0);
        assert_eq!(m.v().t_dica, deve);
        assert_eq!((&m.v().pede[..], &m.v().passo), (&[campo][..], &None));
        m.digita(VALORES);
        assert_eq!(
            (&m.v().pede[..], &m.v().t_dica[..]),
            (&[][..], "Com a carga no lugar, marque as duas caixas ao lado de Armar.")
        );
    }
}

/// A notícia da placa falha por mais de 1 s, antes ou depois de ela recusar. Quando a notícia volta, a dica ainda diz por que não armou.
#[test]
fn a_recusa_espera_a_noticia() {
    let fonte = "A fonte está fora de 10,5 a 13,5 V.";
    let sem_fonte = |cabo: u64| {
        let mut m = Mesa::testada(false);
        m.cabo.diz(&["defeito vin_mv 9000"]);
        m.confirma();
        m.demora(cabo);
        m.anda(0.5);
        m
    };
    for falha_antes in [0.0, 0.2, 0.4, 0.6] {
        let mut m = sem_fonte(100);
        m.cabo.perde(&[q::ESTADO]);
        m.anda(falha_antes);
        m.clica(Gesto::Arma);
        m.espera(1.0, |m| m.disse("A fonte está fora") == 1);
        m.espera(1.5, |m| m.fase().is_none());
        m.cabo.perde(&[]);
        m.espera(1.0, |m| m.fase() == Some(1));
        m.anda(0.5);
        assert_eq!(m.v().t_dica, fonte, "sem notícia desde {falha_antes} s antes do clique");
    }

    let mut m = sem_fonte(0);
    m.clica(Gesto::Arma);
    m.anda(1.0);
    assert_eq!(m.v().t_dica, fonte);
    m.cabo.perde(&[q::ESTADO]);
    m.espera(2.0, |m| m.fase().is_none());
    m.cabo.perde(&[]);
    m.espera(1.0, |m| m.fase() == Some(1));
    assert_eq!(m.v().t_dica, fonte);
}

/// Armar são duas ordens num clique só. A placa cai em falha entre as duas e recusa a segunda: a dica cuida da falha, e não manda desligar os 12 V.
#[test]
fn a_falha_no_meio_do_armar() {
    let mut m = Mesa::testada(false);
    m.confirma();
    m.cabo.ida.set(300);
    let clicou = Rc::new(Cell::new(false));
    let falhou = clicou.clone();
    m.cabo.filtra_volta(move |x| match (x.tipo, x.dados.first()) {
        (q::RESPOSTA, Some(&q::ARMAR)) => Rumo::Vira([&[q::ARMAR, 4], &x.dados[2..]].concat()),
        (q::ESTADO | q::AVISO, _) if falhou.get() => Rumo::Vira([&[7, 20, 0], &x.dados[3..]].concat()),
        _ => Rumo::Passa,
    });
    m.clica(Gesto::Arma);
    clicou.set(true);
    m.espera(3.0, |m| m.disse("A placa está bloqueada por falha.") == 1);
    m.cabo.diz(&["parada 1"]);
    m.anda(17.0);
    assert_eq!(m.v().t_dica, "Esvazie as três saídas e clique em Reconhecer a falha.");
}

/// Armada, também: o porquê vem antes de qualquer convite a iniciar.
#[test]
fn armada_a_recusa_tambem_fica_dita() {
    let [inicia, aprende, prova] =
        [(q::INICIAR, Gesto::Inicia), (q::ENSINAR, Gesto::Aprende(0)), (q::ESCUTAR, Gesto::Prova(0))];
    let sem_ponto = "Clique em Iniciar. Para usar o esforço, clique antes em Aprender.";
    for (aprendidos, convite, ordens) in [
        (&[":1"][..], "Clique em Iniciar.", &[inicia.clone(), aprende.clone(), prova][..]),
        (&[], sem_ponto, &[inicia, aprende]),
    ] {
        for (ordem, gesto) in ordens {
            let mut m = Mesa::t3_armada(aprendidos, &[]);
            assert_eq!((&m.v().t_dica[..], &m.v().passo), (convite, &Some(Gesto::Inicia)));
            let ordem = *ordem;
            m.cabo.filtra_volta(move |x| match (x.tipo, x.dados.first()) {
                (q::RESPOSTA, Some(&t)) if t == ordem => Rumo::Vira([&[ordem, 2], &x.dados[2..]].concat()),
                // ela continua armada
                (q::ESTADO | q::AVISO, _) => Rumo::Vira([&[4], &x.dados[1..]].concat()),
                _ => Rumo::Passa,
            });
            m.clica(gesto.clone());
            m.anda(3.0);
            assert_eq!((&m.v().t_dica[..], &m.v().passo), ("A placa não aceita isso agora.", &None));
        }
    }
}

/// Do clique até a placa contar o que fez, ninguém é mandado clicar de novo, nem com o botão ainda aceso.
#[test]
fn cada_ordem_se_pede_uma_vez_so() {
    let manda = |m: &mut Mesa, gesto: Gesto, fase: u8, deve: &str| {
        m.clica(gesto);
        m.espera(3.0, |m| {
            let foi = m.fase() == Some(fase);
            assert!(foi || (&m.v().t_dica[..], &m.v().passo) == (deve, &None), "{fase}: {}", m.v().t_dica);
            foi
        });
    };
    for cabo in [0, 200] {
        let mut m = Mesa::nova(false);
        m.comanda();
        m.cabo.ida.set(cabo);
        m.espera(12.0, |m| m.v().vazias.liga);
        m.marca(Caixa::Vazias);
        manda(&mut m, Gesto::Testa, 2, "Falta o teste de partida.");

        let mut m = Mesa::testada(false);
        m.cabo.ida.set(cabo);
        m.confirma();
        manda(&mut m, Gesto::Arma, 4, "");
        m.espera(1.0, |m| m.v().b_inicia.liga);
        manda(&mut m, Gesto::Inicia, 5, "");
        m.para();

        // na simulada, refazer o teste: o resistor posto agora o estragaria
        let mut m = Mesa::testada(false);
        m.p.simula(Rc::new(Cell::new([false; 3])));
        m.cabo.ida.set(cabo);
        m.marca(Caixa::Vazias);
        manda(&mut m, Gesto::Testa, 2, "");
    }
}

/// Na placa simulada, testada: para armar o resistor fica, e só sai, seja ele qual for, se a pessoa for refazer o teste.
#[test]
fn para_refazer_o_teste_os_resistores_saem() {
    let mut m = Mesa::testada(false);
    let resistores = Rc::new(Cell::new([true, false, false]));
    m.p.simula(resistores.clone());
    let arma = "Com a carga no lugar, marque as duas caixas ao lado de Armar.";
    let testa = "Na janela \"Placa simulada\", desmarque os resistores para testar.";
    for (marcas, deve) in [
        ([false, false, false], arma),
        ([true, false, false], testa),
        ([true, true, false], testa),
        ([true, false, true], testa),
        ([true, true, true], "Clique em Armar."),
    ] {
        for (caixa, sim) in [Caixa::Vazias, Caixa::Carga, Caixa::Garra].into_iter().zip(marcas) {
            m.clica(Gesto::Marca(caixa, sim));
        }
        assert_eq!(m.v().t_dica, deve, "{marcas:?}");
    }
    m.clica(Gesto::Marca(Caixa::Carga, false));
    for ha in [[true, false, false], [false, true, false], [false, false, true]] {
        resistores.set(ha);
        m.volta();
        assert_eq!(m.v().t_dica, testa, "{ha:?}");
    }
    resistores.set([false; 3]);
    m.volta();
    assert_eq!(m.v().t_dica, "Clique em Testar para refazer o teste.");

    // e para armar entra só o que falta: os que já estão lá não saem
    m.clica(Gesto::Marca(Caixa::Vazias, false));
    m.clica(Gesto::Inclui(2, true));
    resistores.set([true, false, true]);
    m.volta();
    assert_eq!(m.v().t_dica, "Na janela \"Placa simulada\", marque o resistor do canal 2.");
    assert_eq!(m.v().placa, Some(NaPlaca::Carga([true; 3])));
}

/// Fazer força e relaxar também são coisas que as mãos fazem na placa simulada.
#[test]
fn o_que_o_musculo_faz_agora() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    assert_eq!(m.v().placa, None);
    m.clica(Gesto::Prova(0));
    m.espera(5.0, |m| m.v().placa == Some(NaPlaca::Relaxa));
    m.espera(8.0, |m| m.v().placa == Some(NaPlaca::Forca(1)));
    assert!(m.ordem().starts_with("Faça força"), "{}", m.ordem());
    m.cabo.diz(&["forca 1 120"]);
    m.espera(8.0, |m| m.v().placa.is_none());
    m.cabo.diz(&["forca 1 0"]);
    m.anda(1.0);
    m.clica(Gesto::Aprende(1));
    m.espera(12.0, |m| m.v().placa == Some(NaPlaca::Forca(2)));
    // entre um esforço e outro
    m.cabo.diz(&["forca 2 120"]);
    m.espera(8.0, |m| m.ordem().starts_with("Relaxe"));
    assert_eq!(m.v().placa, Some(NaPlaca::Relaxa));
    m.para();
    assert_eq!(m.v().placa, None);
}

/// Depois de um defeito nada do que estava na tela vale, nem o próximo passo.
#[test]
fn depois_de_um_defeito() {
    let mut m = Mesa::testada(false);
    m.digita(&[(Campo::Fase, "")]);
    m.marca(Caixa::Vazias);
    assert_eq!(m.v().passo, Some(Gesto::Testa));
    assert!(!m.v().pede.is_empty());
    m.p.quebrou("defeito de teste");
    let v = m.v();
    assert_eq!((&v.t_dica[..], &v.passo, v.placa, &v.pede[..]), ("", &None, None, &[][..]));
}

/// Com a corrente ligada, do clique que a placa não aceitou quem fala é o registro. E o que ela recusou numa fase não vem ao caso na outra.
#[test]
fn a_recusa_de_antes_nao_fica() {
    let mut m = Mesa::pronta(true, &[(Campo::Ligado, "2"), (Campo::Repouso, "3")]);
    m.cabo.filtra_volta(|x| match (x.tipo, x.dados.first()) {
        (q::RESPOSTA, Some(&q::DISPARAR)) => Rumo::Vira([&[q::DISPARAR, 17], &x.dados[2..]].concat()),
        _ => Rumo::Passa,
    });
    let antes = m.v().t_dica.clone();
    m.contrai(0);
    m.espera(1.0, |m| m.disse("Um canal ainda contrai") > 0);
    assert_eq!(m.v().t_dica, antes);
    m.cabo.diz(&["parada 1"]);
    m.espera(3.0, |m| m.fase() == Some(1));
    m.cabo.diz(&["parada 0"]);
    m.espera(15.0, |m| m.v().carga.liga);
    assert_eq!(m.v().t_dica, "Com a carga no lugar, marque as duas caixas ao lado de Armar.");
}

/// O clique cruza no cabo com a notícia da fase nova, e a recusa chega depois dela: também não fica. Nem a da parada apertada, depois de solta.
#[test]
fn a_recusa_que_chega_tarde_nao_fica() {
    let carga = "Com a carga no lugar, marque as duas caixas ao lado de Armar.";
    // o que a placa diz demora, e a pessoa clica com a tela de antes
    let clica = |m: &mut Mesa, fase: &str, gesto: Gesto, recusa: &str| {
        m.cabo.volta.set(300);
        m.espera(6.0, |m| m.cabo.e("fase") == fase);
        m.anda(0.25);
        m.clica(gesto);
        m.espera(1.0, |m| m.disse(recusa) == 1);
    };

    let mut m = Mesa::pulsa();
    m.cabo.diz(&["defeito apaga_saude 1 1"]);
    clica(&mut m, "7", Gesto::Corrente(1, Ajuste::Mais), "A placa está bloqueada por falha.");
    m.cabo.diz(&["parada 1"]);
    m.anda(17.0);
    assert_eq!(m.v().t_dica, "Esvazie as três saídas e clique em Reconhecer a falha.");

    let mut m = Mesa::pronta(true, &[(Campo::Duracao, "3")]);
    clica(&mut m, "1", Gesto::Contrai(Toque::Movimento(0)), "A placa não aceita isso agora.");
    m.anda(2.0);
    assert_eq!(m.v().t_dica, carga);

    let mut m = Mesa::testada(false);
    m.confirma();
    m.cabo.diz(&["parada 1"]);
    m.clica(Gesto::Arma);
    m.espera(1.0, |m| m.disse("O botão de parada está apertado.") == 1);
    m.cabo.diz(&["parada 0"]);
    m.anda(1.0);
    assert_eq!(m.v().t_dica, carga);
}
