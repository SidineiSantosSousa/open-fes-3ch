//! A placa T3: a caixa que aparece com ela, aprender e provar com a placa armada, e contrair pelo esforço em sessão.

mod comum;
mod painel_mesa;

use comum::{Folhinha, Rumo};
use nucleo::ligacao::{APRENDEU, Modo, NAO_APRENDEU};
use nucleo::numeros::uv;
use nucleo::painel::{Ajuste, Campo, Cor, Dialogo, Efeito, Gesto, Toque, VistaSinal};
use nucleo::quadro as q;
use nucleo::textos;
use painel_mesa::{Mesa, leitor_apagado};
use std::cell::Cell;
use std::rc::Rc;

const POR_TOQUE: &str = "Por toque: cada botão contrai uma vez";

/// "Faça força, esforço 1 de 3: 5 s" sem o tempo.
fn sem_tempo(ordem: &str) -> String {
    ordem.split(':').next().unwrap_or_default().to_string()
}

#[test]
fn com_a_t2_nada_da_t3_aparece() {
    let mut m = Mesa::pronta(true, &[(Campo::Ligado, "4"), (Campo::Repouso, "2")]);
    m.contrai(0);
    m.anda(2.0);
    m.solta();
    m.anda(3.0);
    m.clica(Gesto::Contrai(Toque::Todos));
    m.anda(1.0);
    m.para();
    assert!(m.v().leitor.is_none());
    assert_eq!((m.v().titulo.as_str(), m.v().t_toque.as_str()), (painel_mesa::TITULO, POR_TOQUE));
    assert!(!m.pasta.caminho().join("perfis").exists(), "não há perfil nem pasta deles");
    let tipos = m.cabo.tipos(0);
    assert!(!tipos.contains(&q::ESCUTAR) && !tipos.contains(&q::ENSINAR));
}

/// A caixa entra quando a placa se apresenta, antes de haver energia, e fica até a porta fechar.
#[test]
fn a_caixa_aparece_e_some() {
    let mut m = Mesa::nova(true);
    let perfis = m.pasta.caminho().join("perfis");
    assert!(m.v().leitor.is_none() && m.v().titulo.contains("Placa T2") && !perfis.exists());
    for _ in 0..2 {
        m.abre();
        m.espera(1.0, |m| m.v().leitor.is_some());
        assert!(!m.p.energia() && m.v().titulo.contains("Placa T3"));
        assert!(!perfis.exists(), "olhar não grava nada");
        m.anda(0.5);
        m.clica(Gesto::AbreOuFecha);
        assert!(m.v().leitor.is_none() && m.v().titulo.contains("Placa T2"));
        m.anda(0.3);
    }

    // placa já com energia, com o celular no comando: a caixa espera ela parar
    m.finge(|x| x.fase(5));
    m.abre();
    m.anda(1.0);
    assert!(m.p.energia() && m.v().leitor.is_none());
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.espera(1.0, |m| m.v().leitor.is_some());
    assert!(m.recado().contains("Crie ou escolha"));
    m.finge(|x| x.fase(5));
    m.anda(0.6);
    assert!(m.p.energia());
    assert_eq!(m.recado(), "", "o celular comanda: a caixa não pede nada");
    assert!(leitor_apagado(m.leitor()));
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.anda(0.6);
    m.clica(Gesto::AbreOuFecha);
}

/// Sem leituras novas, a placa pode continuar a ver a parada apertada: a tela diz o que isso quer dizer, no alto e no registro.
#[test]
fn a_placa_que_deixou_de_ler_as_tensoes() {
    let mut m = Mesa::nova(true);
    m.abre();
    m.anda(0.6);
    m.finge(|x| {
        x.fase(7);
        x.motivo(25, 255);
    });
    m.anda(0.3);
    let falha = "O programa da placa atrasou ou ficou sem ler as tensões.";
    let faz = "ou se a parada aparecer apertada sem estar, tire os 12 V e não use a placa.";
    assert!(m.v().sobre.contains(falha) && m.v().sobre.ends_with(faz), "{}", m.v().sobre);
    let registro = m.registro();
    assert!(registro.matches(falha).count() == 1 && registro.contains(faz), "{registro}");
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.clica(Gesto::AbreOuFecha);
}

/// Do perfil novo à contração pelo esforço, com dois canais no movimento e com o que a placa conta.
#[test]
fn aprende_e_usa() {
    let mut m = Mesa::t3_com(Some("ramirez"), &[], &[]);
    m.anda(0.1);
    assert_eq!([0, 1, 2].map(|i| m.acesos(i)), [[false; 4]; 3]);
    assert_eq!(m.recado(), "Para aprender ou provar: arme a placa.");
    m.clica(Gesto::PorToque(false));
    assert_eq!(m.recado(), "Para aprender ou provar: marque \"Por toque\" no ensaio e arme a placa.");
    m.clica(Gesto::PorToque(true));
    m.arma();
    let so_aprender = [true, false, false, false];
    let movimentos = [0, 1, 2].map(|i| (m.movimento(i).nome.texto.clone(), m.acesos(i)));
    let quer = [("Abrir", so_aprender), ("Pegar", so_aprender), ("", [false; 4])];
    assert_eq!(movimentos, quer.map(|(nome, acesos)| (nome.to_string(), acesos)));

    m.cabo.diz(&["obedece 1 120", "obedece 2 60"]);
    let n = m.cabo.pulsos();
    m.clica(Gesto::Aprende(0));
    let mut vistos: Vec<String> = vec![];
    for _ in 0..2400 {
        m.volta();
        assert!(!(m.v().b_inicia.liga && m.pedido()));
        let ordem = m.leitor().ordem.clone();
        if vistos.last() != Some(&ordem.texto) {
            let cor = if ordem.texto.contains("força") { Cor::Verde } else { Cor::Tinta };
            assert_eq!(ordem.cor, cor, "{}", ordem.texto);
            if ordem.texto == "Faça força, esforço 2 de 3: 3 s" {
                let sinal = &m.leitor().t_sinal;
                let numero = sinal.strip_suffix(" µV").expect("o sinal em µV");
                assert!(numero.len() == 4 && numero.starts_with('1') && numero.contains(','), "{sinal}");
                assert_eq!(m.v().fase.texto, "Armada, lendo o músculo");
            }
            vistos.push(ordem.texto);
        }
        if !m.pedido() {
            break;
        }
    }
    let mut quer = vec!["Espere".to_string()];
    quer.extend((1..=6).rev().map(|s| format!("Relaxe: {s} s")));
    for vez in 1..=3 {
        quer.extend((1..=5).rev().map(|s| format!("Faça força, esforço {vez} de 3: {s} s")));
        if vez < 3 {
            quer.extend((1..=5).rev().map(|s| format!("Relaxe: {s} s")));
        }
    }
    quer.push(String::new());
    assert_eq!(vistos, quer);
    let recado = m.recado();
    let vezes = recado
        .strip_prefix("Aprendi. O esforço deu ")
        .and_then(|r| r.strip_suffix(" vezes o repouso. Canal lido: 1."))
        .unwrap_or_else(|| panic!("{recado}"));
    assert!(["5,", "6,"].contains(&&vezes[..2]) && vezes.len() == 3, "{recado}");
    m.anda(0.8);

    let perfis = m.perfis();
    let pontos = &perfis.escolhido().expect("há um perfil").pontos;
    let p = pontos["ramirez:1+2"];
    assert_eq!((pontos.len(), p.canal), (1, 0));
    let mov = m.movimento(0);
    assert_eq!(mov.de, format!("lê o canal 1, ponto {}", uv(p.gatilho)));
    assert_eq!(mov.quando.texto, textos::aprendido(p.quando, &Folhinha(m.cabo.clone())));
    assert_eq!((m.acesos(0), m.cabo.pulsos()), ([true; 4], n));

    m.cabo.diz(&["obedece 1 0", "obedece 2 0", "forca 1 0", "forca 2 0"]);
    m.clica(Gesto::Inicia);
    m.espera(2.0, |m| m.fase() == Some(5));
    m.anda(0.3);
    assert!(!m.leitor().esforco.sim);
    m.clica(Gesto::PeloEsforco(true));
    m.anda(0.1);
    let botoes = &m.v().b_toque;
    assert_eq!([&botoes[0].texto[..], &botoes[1].texto[..]], ["Abrir", "Pegar: toque"]);
    let dica = "Pelo esforço: o botão espera a força. Onde diz \"toque\", contrai na hora.";
    assert_eq!(m.v().t_toque, dica);

    m.contrai(0);
    m.cabo.diz(&["forca 1 30"]);
    m.espera(3.0, |m| m.ordem() == "Faça força: 4 s");
    let sinal = &m.leitor().t_sinal;
    let do_ponto = sinal.strip_suffix("% do ponto").unwrap_or_else(|| panic!("{sinal}"));
    assert!(do_ponto.len() == 2 && do_ponto.parse::<u8>().is_ok(), "{sinal}");
    let visto = (&m.v().b_toque[0].texto[..], &m.v().fase.texto[..]);
    assert_eq!(visto, ("Faça força", "LIGADA, lendo o músculo"));
    assert_eq!(m.cabo.pulsos(), n);
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| !m.pedido());
    assert_eq!(m.recado(), "Esforço percebido. Pode soltar a força.");
    m.espera(1.0, |m| m.v().b_toque[0].texto == "Contraindo");
    m.espera(12.0, |m| m.v().b_toque[0].liga);
    assert_eq!((m.cabo.vezes(q::ESCUTAR, 0), m.cabo.vezes(q::DISPARAR, 0)), (1, 0));
    m.para();
    m.nada_da_pessoa();
}

/// Pelo esforço, um clique começa no máximo uma contração, mesmo com a força mantida. Quem não tem ponto contrai por toque, e o botão diz. "Todos" também é por toque.
#[test]
fn um_clique_uma_contracao() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[(Campo::Ligado, "2"), (Campo::Repouso, "2")]);
    let contas = |m: &Mesa| (m.cabo.vezes(q::ESCUTAR, 0), m.cabo.vezes(q::DISPARAR, 0));
    m.contrai(0);
    m.espera(1.0, |m| m.canal(1).mais);
    m.corrente(1, Ajuste::Mais);
    m.espera(8.0, |m| m.v().b_toque[0].liga);
    m.anda(0.3);
    assert_eq!(m.cabo.alvo(1), 100);
    m.clica(Gesto::PeloEsforco(true));
    assert!(m.v().t_toque.contains("\"Todos\" e onde diz \"toque\""), "{}", m.v().t_toque);

    let n = m.cabo.pulsos();
    m.contrai(0);
    m.anda(2.6);
    assert_eq!((m.lendo(), m.cabo.pulsos()), (3, n));
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| m.v().fase.texto == "COM PULSOS");
    m.anda(25.0);
    let depois = m.cabo.pulsos();
    assert!(depois[0] > n[0]);
    m.anda(15.0);
    assert_eq!((m.cabo.pulsos(), m.lendo(), contas(&m), m.cabo.alvo(1)), (depois, 0, (1, 1), 100));
    assert!(m.leitor().esforco.sim);

    let botoes = &m.v().b_toque;
    let textos = [&botoes[1].texto[..], &botoes[2].texto[..]];
    assert_eq!(textos, ["Canal 2: toque", "Canal 3"], "o canal 3 está fora do ensaio");
    let percebido = "Esforço percebido. Pode soltar a força.";
    assert_eq!(m.recado(), percebido);
    m.contrai(1);
    assert_ne!(m.recado(), percebido, "o clique seguinte apaga o recado");
    m.espera(0.6, |m| m.estado(2).ligado);
    assert!(!m.v().b_toque[0].liga, "com o outro contraindo a escuta não abre");
    m.espera(9.0, |m| m.v().b_todos.liga);
    m.clica(Gesto::Contrai(Toque::Todos));
    m.espera(0.6, |m| m.estado(1).ligado && m.estado(2).ligado);
    assert_eq!(contas(&m), (1, 3));

    m.espera(9.0, |m| m.v().b_toque[0].liga);
    m.clica(Gesto::PeloEsforco(false));
    m.contrai(0);
    m.espera(0.6, |m| m.estado(1).ligado);
    assert_eq!(contas(&m), (1, 4), "desmarcada, por toque");
    m.para();
    m.nada_da_pessoa();
}

/// O mesmo botão, "Soltar" e desmarcar o modo fecham a escuta. Nos primeiros 0,7 s o botão não fecha: um clique duplo não abre e cancela.
#[test]
fn fechar_a_escuta() {
    let mut m = Mesa::t3_em_sessao(&[":1", ":2"], &[]);
    m.clica(Gesto::PeloEsforco(true));
    let n = m.cabo.pulsos();
    assert_eq!(m.v().b_toque.each_ref().map(|b| &b.texto[..]), ["Canal 1", "Canal 2", "Canal 3"]);
    assert_eq!(m.v().t_toque, "Pelo esforço: o botão espera a força. \"Todos\" contrai na hora.");
    let abre = Gesto::Contrai(Toque::Movimento(0));
    for fecha in [abre.clone(), Gesto::Contrai(Toque::Soltar), Gesto::PeloEsforco(false)] {
        m.contrai(0);
        let v = m.v();
        assert!(!v.b_toque[0].liga && v.b_solta.liga);
        assert!(!v.b_todos.liga && !v.b_toque[1].liga && !m.leitor().tempos[0].liga);
        let t = m.cabo.ms();
        m.espera(1.0, |m| m.v().b_toque[0].liga);
        assert!((640..=760).contains(&(m.cabo.ms() - t)), "{}", m.cabo.ms() - t);
        m.anda(1.5);
        assert_eq!((&m.v().b_toque[0].texto[..], m.lendo()), ("Faça força", 3));
        let outro = &m.v().b_toque[1];
        assert_eq!((&outro.texto[..], outro.liga), ("Canal 2", false));
        assert_ne!(m.leitor().sinal, VistaSinal::default());
        m.clica(fecha);
        assert_eq!(m.leitor().sinal, VistaSinal::default(), "largada, o sinal já não conta");
        m.cabo.diz(&["forca 1 120"]);
        m.anda(0.4);
        assert_eq!((m.lendo(), m.pedido(), m.ordem(), m.cabo.pulsos()), (0, false, "", n));
        assert!(!m.recado().contains("acabou"), "{}", m.recado());
        m.cabo.diz(&["forca 1 0"]);
        m.anda(0.6);
    }
    m.clica(Gesto::PeloEsforco(true));
    m.contrai(0);
    m.espera(9.0, |m| !m.pedido());
    assert!(!m.v().b_toque[0].liga, "o clique de fechar que chega depois do fim não abre outra");
    m.anda(0.8);
    assert!(m.v().b_toque[0].liga);
    assert!(m.recado().starts_with("O tempo acabou."), "{}", m.recado());
    m.clica(Gesto::PeloEsforco(false));
    assert!(!m.leitor().esforco.sim);
    assert!(!m.recado().contains("acabou"), "{}", m.recado());
    m.clica(Gesto::PeloEsforco(true));
    m.contrai(0);
    m.faz(abre);
    m.anda(1.0);
    assert!(m.pedido(), "segundo clique antes de 0,7 s");
    m.para();
    m.nada_da_pessoa();
}

/// Da placa armada até a contração, passando por todas as fases, a caixa inteira continua na tela e o PARAR TUDO vale o tempo todo.
#[test]
fn nada_some_enquanto_a_placa_le() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    let mostra = |m: &Mesa| m.leitor().movimentos.each_ref().map(|x| x.mostra);
    assert_eq!(mostra(&m), [true; 3]);
    let mut ordens = std::collections::BTreeSet::new();
    let mut segue = |m: &mut Mesa, s: f64, ate: &dyn Fn(&Mesa) -> bool| {
        m.espera(s, |m| {
            ordens.insert(sem_tempo(m.ordem()));
            assert_eq!(mostra(m), [true; 3]);
            assert!(m.v().parar.contains("PARAR TUDO"), "{}", m.v().parar);
            ate(m)
        });
    };
    let acabou = |m: &Mesa| !m.pedido();
    let pode_contrair = |m: &Mesa| m.v().b_toque[0].liga;
    m.cabo.diz(&["obedece 2 90"]);
    m.clica(Gesto::Aprende(1));
    segue(&mut m, 46.0, &acabou);
    m.cabo.diz(&["obedece 2 0", "forca 2 0"]);
    segue(&mut m, 1.0, &|m| m.acesos(0)[1]);
    m.clica(Gesto::Prova(0));
    segue(&mut m, 9.0, &acabou);
    m.clica(Gesto::Inicia);
    segue(&mut m, 2.0, &|m| m.fase() == Some(5));
    m.clica(Gesto::PeloEsforco(true));
    segue(&mut m, 1.0, &pode_contrair);
    m.contrai(0);
    segue(&mut m, 9.0, &acabou);
    segue(&mut m, 1.0, &pode_contrair);
    m.contrai(0);
    m.anda(2.6);
    m.cabo.diz(&["forca 1 120"]);
    segue(&mut m, 1.0, &acabou);
    segue(&mut m, 12.0, &pode_contrair);
    let quer = ["", "Espere", "Faça força", "Faça força, esforço 1 de 3", "Faça força, esforço 2 de 3"];
    let quer = quer.into_iter().chain(["Faça força, esforço 3 de 3", "Relaxe"]);
    assert_eq!(ordens, quer.map(str::to_string).collect());
    m.para();
    m.nada_da_pessoa();
}

/// Fio solto, esforço fraco, leitor mudo: a tela diz o porquê de cada canal, e o ponto de antes continua.
#[test]
fn nao_aprende() {
    let mut m = Mesa::t3_com(Some("leguillou"), &["leguillou:1+2"], &[]);
    m.arma();
    let aprende = |m: &mut Mesa| {
        m.clica(Gesto::Aprende(0));
        m.espera(46.0, |m| !m.pedido());
    };
    let casos: [(&[&str], &[&str], &str); 2] = [
        (
            &["ohms 1 0", "ohms 2 0"],
            &["ohms 1 470", "ohms 2 470"],
            "Não aprendi. Canais 1 e 2: interferência demais, ou eletrodo solto. Pare tudo, confira",
        ),
        (
            &["leitor 1 0", "obedece 2 5"],
            &["leitor 1 1"],
            "Não aprendi. Canal 1: o leitor não respondeu. Canal 2: o esforço foi fraco ou curto demais.",
        ),
    ];
    for (prepara, volta, quer) in casos {
        m.cabo.diz(prepara);
        aprende(&mut m);
        assert!(m.recado().starts_with(quer), "{}", m.recado());
        assert_eq!(m.ponto_gravado("leguillou:1+2"), 50);
        assert_eq!(m.movimento(0).de, "lê o canal 1, ponto 5,0 µV");
        assert!(m.v().b_inicia.liga);
        m.cabo.diz(volta);
        m.anda(4.0);
    }
    // quem diz se aprendeu é a placa, mesmo com os números de um canal bons
    m.cabo.diz(&["obedece 1 500", "obedece 2 0"]);
    m.cabo.filtra_volta(|x| {
        if x.tipo != q::LEITURA || x.dados[1] != APRENDEU {
            return Rumo::Passa;
        }
        let mut dados = x.dados.clone();
        dados[1] = NAO_APRENDEU;
        Rumo::Vira(dados)
    });
    aprende(&mut m);
    let quer = "Não aprendi. Canal 1: o ponto ficou fora do que a placa aceita. Canal 2:";
    assert!(m.recado().starts_with(quer), "{}", m.recado());
    assert_eq!(m.ponto_gravado("leguillou:1+2"), 50);
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.anda(4.0);

    // a barra do sinal acompanha a força, por maior que seja
    let mut tetos = vec![];
    m.clica(Gesto::Aprende(0));
    m.espera(46.0, |m| {
        let sinal = m.leitor().sinal;
        if let (Some(nivel), Some(teto)) = (sinal.nivel, sinal.teto) {
            assert!(nivel <= teto && sinal.ponto.is_none(), "{sinal:?}");
            tetos.push(teto);
        }
        !m.pedido()
    });
    let (primeiro, ultimo) = (tetos[0], tetos[tetos.len() - 1]);
    assert!(primeiro == 200.0 && ultimo > 500.0, "{primeiro} {ultimo}");
    let diferente = "Bem diferente da última vez. Confira se os eletrodos estão no mesmo lugar.";
    assert!(m.recado().ends_with(diferente), "{}", m.recado());
    m.para();
    assert!(m.recado().contains("Bem diferente"), "parar não apaga o recado");
    assert!(m.ponto_gravado("leguillou:1+2") > 70, "o novo fica");
    m.arma();
    assert!(m.recado().starts_with("Clique em \"Aprender\""), "armar apaga: {}", m.recado());
    m.para();
    m.nada_da_pessoa();
}

/// Aprendendo e provando: "Cancelar" fica no lugar do botão que abriu, e PARAR TUDO e Esc valem em qualquer fase.
#[test]
fn cancelar_e_parar_em_cada_fase() {
    #[track_caller]
    fn passo(m: &mut Mesa, k: usize, ordem: &str) {
        m.clica([Gesto::Aprende(0), Gesto::Prova(0)][k].clone());
        m.espera(20.0, |m| m.ordem().starts_with(ordem) && m.acesos(0)[k]);
    }
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    for (k, ordem) in [(0, "Relaxe"), (0, "Faça força, esforço 1"), (0, "Relaxe"), (1, "Faça força")] {
        passo(&mut m, k, ordem);
        let mov = m.movimento(0);
        let textos = [&mov.aprende.texto[..], &mov.prova.texto[..]];
        assert_eq!(textos, [["Cancelar", "Provar"], ["Aprender", "Cancelar"]][k]);
        assert_eq!([0, 1, 2].map(|i| m.acesos(i)), [[k == 0, k == 1, false, false], [false; 4], [false; 4]]);
        let l = m.leitor();
        assert!(!m.v().b_inicia.liga && !l.perfis.liga && !l.b_novo.liga && !l.b_apaga.liga);
        assert!(!l.tempos.iter().any(|t| t.liga));
        m.clica([Gesto::Aprende(0), Gesto::Prova(0)][k].clone());
        m.anda(0.3);
        assert_eq!((m.lendo(), m.pedido(), m.ordem()), (0, false, ""));
        assert!(!m.acesos(0)[k], "um clique que chegou tarde não abre outra");
        m.anda(0.6);
        assert!(m.v().b_inicia.liga && m.acesos(0)[0] && m.acesos(0)[1]);
        let antes_do_convite = m.recado().split("Clique em \"Aprender\"").next().unwrap_or_default();
        assert!(!antes_do_convite.contains("prend"), "{}", m.recado());
    }
    let casos = [
        (0, "Espere", Gesto::Parar),
        (0, "Faça força", Gesto::Esc { repetida: false }),
        (1, "Relaxe", Gesto::Esc { repetida: false }),
        (1, "Faça força", Gesto::Parar),
    ];
    for (k, ordem, para) in casos {
        if (k, ordem) == (1, "Relaxe") {
            // com o músculo já tenso ela não sai do "Relaxe"
            m.cabo.diz(&["forca 1 120"]);
            m.anda(0.4);
        }
        if ordem == "Espere" {
            m.clica(Gesto::Aprende(0));
            assert_eq!(m.ordem(), "Espere");
        } else {
            passo(&mut m, k, ordem);
        }
        m.faz(para);
        m.anda(0.3);
        m.parada();
        assert_eq!((m.lendo(), m.pedido(), m.ordem()), (0, false, ""));
        assert_eq!(m.leitor().sinal, VistaSinal::default());
        m.cabo.diz(&["forca 1 0"]);
        assert!(!m.pode_ler());
        m.anda(8.0);
        m.parada();
        m.arma();
    }
    m.para();
    m.nada_da_pessoa();
}

/// Do clique em Iniciar em diante, "Aprender" e "Provar" ficam apagados, mesmo enquanto a tela ainda diz "Armada": uma prova abriria dentro da sessão.
#[test]
fn iniciar_e_provar() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    let ultimo = |m: &Mesa| m.cabo.ultima(q::ESTADO).map(|x| x.ms);
    let de = ultimo(&m);
    m.espera(1.0, |m| ultimo(m) != de);
    assert!(m.acesos(0)[1]);
    m.clica(Gesto::Inicia);
    let mut voltas = 0;
    while m.fase() != Some(5) {
        assert!(!m.pode_ler(), "volta {voltas}");
        m.volta();
        voltas += 1;
        assert!(voltas < 30);
    }
    assert!(voltas > 3, "o ESTADO veio logo: o teste não prova nada");
    m.para();
}

/// O canal 1 contrai por toque, com começo atrasado e só 0,5 s: do clique até ele acabar, o botão do canal 2, que é pelo esforço, não acende nem por um instante.
#[test]
fn a_escuta_espera_o_outro_canal() {
    let campos = [
        (Campo::Ligado, "0,5"),
        (Campo::Subida, "0"),
        (Campo::Descida, "0"),
        (Campo::Inicio(1), "0,8"),
        (Campo::Inicio(2), "0"),
    ];
    let mut m = Mesa::t3_em_sessao(&[":2"], &campos);
    m.clica(Gesto::PeloEsforco(true));
    m.anda(0.8);
    for espera in [0.0, 0.1, 0.2] {
        m.espera(9.0, |m| m.v().b_toque[0].liga && m.v().b_toque[1].liga);
        m.anda(espera);
        m.contrai(0);
        let (t, mut viu, mut ligado) = (m.cabo.ms(), false, false);
        while ligado || !viu {
            m.volta();
            viu |= ligado;
            ligado = m.puxando()[0];
            let passou = m.cabo.ms() - t;
            assert!(!(m.v().b_toque[1].liga && (ligado || !viu)), "aceso {passou} ms depois do clique");
            assert!(passou < 3000);
        }
        m.espera(1.6, |m| m.v().b_toque[1].liga);
    }
    m.contrai(1);
    m.espera(3.0, |m| m.lendo() == 3);
    assert_eq!(m.cabo.e("infracoes"), "0", "{}", m.cabo.e("primeira"));
    m.para();
}

/// O ponto da barra estava acima da corrente. O clique pelo esforço esquece dele, o registro diz, e a contração sai com a corrente que a tela já mostrava. Por toque a corrente vai até o ponto, como sempre.
#[test]
fn o_esforco_nao_sobe_a_corrente() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[(Campo::Ligado, "3"), (Campo::Repouso, "2")]);
    m.contrai(0);
    for _ in 0..4 {
        m.espera(2.0, |m| m.canal(1).mais);
        m.corrente(1, Ajuste::Mais);
    }
    m.espera(12.0, |m| m.v().b_toque[0].liga);
    m.anda(0.3);
    assert_eq!(m.cabo.alvo(1), 250);
    m.clica(Gesto::PeloEsforco(true));
    m.contrai(0);
    m.anda(0.8);
    m.solta();
    m.anda(1.0);
    assert_eq!(m.disse("parou de subir"), 0, "nada subia: não diz nada");
    m.arrasta(1, 1500);
    m.anda(0.2);
    assert!(m.alca(1).contains("até"));

    let n = m.cabo.vezes(q::CORRENTE, 0);
    m.contrai(0);
    assert!(
        m.ultima().contains("A corrente parou de subir: o esforço não muda a corrente."),
        "{}",
        m.ultima()
    );
    assert_eq!(m.alca(1), "2,5 mA");
    m.anda(2.6);
    // com a escuta aberta a barra só baixa
    m.faz(Gesto::Pega(1));
    m.faz(Gesto::Leva(1, 1500));
    m.volta();
    m.faz(Gesto::Larga(1));
    m.volta();
    assert_eq!(m.alca(1), "2,5 mA");
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| !m.pedido());
    m.cabo.diz(&["forca 1 0"]);
    let mut viu = 0;
    for _ in 0..250 {
        m.volta();
        viu += u32::from(m.estado(1).ligado);
        assert_eq!(m.cabo.alvo(1), 250);
    }
    assert!(viu > 150, "{viu}");
    assert_eq!(m.cabo.vezes(q::CORRENTE, 0), n);

    m.espera(9.0, |m| m.v().b_toque[0].liga);
    m.clica(Gesto::PeloEsforco(false));
    m.arrasta(1, 700);
    let p = m.p.l.ponto(1);
    assert!(p > 600, "{p}");
    m.contrai(0);
    m.espera(4.0, |m| m.cabo.alvo(1) == p);
    m.para();
}

/// Provar, com a placa armada: o recado diz se passou do ponto, e nada contrai. Com ponto e tempo do perfil.
#[test]
fn provar_nao_contrai() {
    let mut m = Mesa::t3_armada(&[":2"], &[]);
    let n = m.cabo.pulsos();
    m.clica(Gesto::Tempo(10));
    let casos = [
        ("forca 1 120", "Passou do ponto. Com a sessão ligada, isso começaria a contração."),
        ("forca 1 0", "O tempo acabou. O sinal chegou a"),
    ];
    for (forca, quer) in casos {
        m.cabo.diz(&["forca 1 0"]);
        m.anda(0.4);
        m.clica(Gesto::Prova(1));
        assert!(m.efeitos.contains(&Efeito::FocoNoParar));
        m.anda(1.5);
        assert!(m.ordem().contains("Faça força: 10 s"), "{}", m.ordem());
        m.cabo.diz(&[forca]);
        m.espera(12.0, |m| !m.pedido());
        assert!(m.recado().contains(quer), "{}", m.recado());
        m.anda(4.0);
    }
    assert_eq!(m.escutas(), [[0, 0, 50, 0, 10], [0, 0, 50, 0, 10]]);
    assert_eq!((m.cabo.pulsos(), m.fase()), (n, Some(4)));
    m.clica(Gesto::Inicia);
    assert!(!m.recado().contains("acabou"), "iniciar apaga: {}", m.recado());
    m.para();
    m.nada_da_pessoa();
}

/// A força em relação ao ponto: em por cento, e em vezes quando passa muito. Sem sinal, a tela não inventa.
#[test]
fn a_forca_em_relacao_ao_ponto() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    const SEM_SINAL: u16 = 0xFFFF;
    let nivel = Rc::new(Cell::new(SEM_SINAL));
    let o_do_canal_1 = nivel.clone();
    m.cabo.filtra_volta(move |x| {
        if x.tipo != q::LEITURA {
            return Rumo::Passa;
        }
        let mut dados = x.dados.clone();
        dados[11..13].copy_from_slice(&o_do_canal_1.get().to_le_bytes());
        Rumo::Vira(dados)
    });
    m.clica(Gesto::Prova(0));
    m.espera(3.0, |m| m.ordem().starts_with("Faça força"));
    let casos = [
        (SEM_SINAL, ""),
        (0, "0% do ponto"),
        (49, "98% do ponto"),
        (499, "998% do ponto"),
        (500, "10 vezes o ponto"),
        (1234, "24 vezes o ponto"),
    ];
    for (n, texto) in casos {
        nivel.set(n);
        m.anda(0.3);
        let sinal =
            VistaSinal { nivel: (n != SEM_SINAL).then_some(n.into()), ponto: Some(50.0), teto: Some(100.0) };
        assert_eq!((&m.leitor().t_sinal[..], m.leitor().sinal), (texto, sinal));
    }
    m.para();
}

/// A porcentagem do ponto é cortada, e não arredondada: 50 de 56 são 89%.
#[test]
fn a_porcentagem_do_ponto_e_cortada() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    m.clica(Gesto::Dificulta(0));
    m.cabo.filtra_volta(|x| {
        if x.tipo != q::LEITURA {
            return Rumo::Passa;
        }
        let mut dados = x.dados.clone();
        dados[11..13].copy_from_slice(&50u16.to_le_bytes());
        Rumo::Vira(dados)
    });
    m.clica(Gesto::Prova(0));
    m.espera(3.0, |m| m.ordem().starts_with("Faça força"));
    m.anda(0.3);
    assert_eq!((m.leitor().sinal.ponto, &m.leitor().t_sinal[..]), (Some(56.0), "89% do ponto"));
}

/// O ponto aprendido noutro dia continua valendo, e a tela pede para aprender de novo.
#[test]
fn o_ponto_de_outro_dia() {
    let mut m = Mesa::nova(true);
    m.outra_janela_guarda("Pessoa A", &[":1"]);
    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    let quando = |m: &Mesa| m.movimento(0).quando.clone();
    let hoje = quando(&m);
    assert_eq!((&hoje.texto[..], hoje.cor), ("Aprendido hoje, 09:00", Cor::Clara));
    m.cabo.adiante_s.set(24 * 3600);
    m.volta();
    let ontem = quando(&m);
    let texto = "Aprendido em 25/12. O sinal muda de um dia para o outro: aprenda de novo antes de usar.";
    assert_eq!((&ontem.texto[..], ontem.cor), (texto, Cor::Ambar));
    assert!(m.acesos(0)[2] && m.acesos(0)[3]);
}

/// O teclado vai para o PARAR TUDO depois de cada clique com energia: um Enter preso não abre outra leitura, para tudo. Esc vale também com o nome do perfil aberto.
#[test]
fn o_teclado_vai_para_o_parar() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    let vai = |m: &Mesa| m.efeitos.contains(&Efeito::FocoNoParar);
    m.anda(0.3);
    m.clica(Gesto::Aprende(0));
    assert!(vai(&m));
    let botao = &m.movimento(0).aprende;
    assert_eq!((&botao.texto[..], botao.liga), ("Cancelar", false), "apagado para o clique duplo");
    // a tecla presa, se a janela a deixasse chegar no mesmo botão
    for _ in 0..12 {
        m.faz(Gesto::Aprende(0));
        m.anda(0.04);
    }
    assert!(m.pedido(), "nem fecha a que abriu");
    m.para();
    assert_eq!(m.cabo.vezes(q::ENSINAR, 0), 1);
    m.clica(Gesto::Tempo(5));
    assert!(!vai(&m), "parada, o teclado fica onde está");

    m.arma_e_inicia();
    m.anda(0.3);
    m.clica(Gesto::PeloEsforco(true));
    assert!(vai(&m) && m.leitor().esforco.sim);
    m.clica(Gesto::Tempo(10));
    assert!(vai(&m) && m.leitor().tempos[2].sim);
    m.clica(Gesto::Facilita(0));
    assert!(vai(&m));
    m.clica(Gesto::Dificulta(0));
    assert!(vai(&m));
    for _ in 0..30 {
        m.faz(Gesto::Contrai(Toque::Movimento(0)));
        m.volta();
    }
    assert!(m.pedido(), "nem fecha a que abriu");
    assert_eq!((m.cabo.vezes(q::ESCUTAR, 0), m.cabo.vezes(q::DISPARAR, 0)), (1, 0));
    assert!(!m.v().portas.liga && !m.leitor().perfis.liga, "com energia nenhuma lista se abre");
    m.faz(Gesto::Esc { repetida: false });
    m.anda(0.3);
    m.parada();

    m.clica(Gesto::NovoPerfil);
    assert_eq!(m.efeitos, [Efeito::FocoNoNome]);
    let marca = m.cabo.quantas();
    m.faz(Gesto::Esc { repetida: false });
    assert!(m.cabo.tipos(marca).contains(&q::PARAR));
    assert!(vai(&m) && !m.leitor().nomeando);
}

/// Com uma sequência a caixa fica apagada, e a sequência corre como sempre.
#[test]
fn com_uma_sequencia() {
    let mut m = Mesa::t3(&[":1"], &[]);
    let texto = "modo toque\ncanais 1 2\nligado 5\nrepouso 1\nsubida 1\ndescida 1\nduracao 60\ntoque 1 2\nespera 1\n\
        corrente 1 2\nespera 9\n";
    m.sequencia(texto);
    assert_eq!(m.recado(), "Para aprender ou provar: tire a sequência e arme a placa.");
    m.confirma();
    m.clica(Gesto::Arma);
    m.espera(30.0, |m| {
        let l = m.leitor();
        let aceso = l.esforco.liga || l.perfis.liga || l.b_novo.liga || l.b_apaga.liga || m.pode_ler();
        let viva = m.sequencia_viva();
        assert!(!viva || !aceso && m.recado().is_empty(), "{}", m.recado());
        !viva
    });
    assert!(m.registro().contains("fim da sequência"), "{}", m.registro());
    m.anda(0.3);
    m.parada();
}

/// A dica, na T3. Armada, ela lembra de aprender antes, se o perfil ainda não sabe nada deste ensaio. Pelo esforço quem fala é a caixa, até o canal contrair: aí, com a corrente em zero, a dica pede a alça.
#[test]
fn a_dica_na_t3() {
    const INICIA: &str = "Clique em Iniciar.";
    const APRENDA: &str = "Clique em Iniciar. Para usar o esforço, clique antes em Aprender.";
    let armada = |m: &mut Mesa, deve: &str| {
        m.arma();
        assert_eq!((&m.v().t_dica[..], &m.v().passo), (deve, &Some(Gesto::Inicia)), "{}", m.recado());
        m.para();
    };
    // o canal 3 está fora do ensaio: o ponto dele não serve
    for (aprendidos, deve) in [(&[][..], APRENDA), (&[":3"], APRENDA), (&[":1"], INICIA)] {
        armada(&mut Mesa::t3(aprendidos, &[]), deve);
    }
    let mut m = Mesa::t3(&[], &[]);
    m.clica(Gesto::PorToque(false));
    armada(&mut m, INICIA);
    m.clica(Gesto::PorToque(true));
    m.clica(Gesto::EscolhePerfil(0));
    armada(&mut m, INICIA);

    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    m.clica(Gesto::PeloEsforco(true));
    assert_eq!(m.v().t_dica, "");
    m.contrai(0);
    m.anda(2.6);
    assert_eq!((m.lendo(), &m.v().t_dica[..]), (3, ""));
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| m.canal(1).mais);
    assert_eq!((m.cabo.alvo(1), &m.v().t_dica[..]), (0, "Arraste a alça do canal 1 para dar corrente."));
    m.corrente(1, Ajuste::Mais);
    m.anda(0.3);
    assert_eq!((m.cabo.alvo(1), &m.v().t_dica[..]), (100, ""));
    m.para();

    // a contração acabou com a corrente em zero, e a caixa só conta que percebeu o esforço: a dica diz onde clicar de novo, com a alça já levada ou não. É no mesmo movimento, mesmo com outro aprendido e já descansado
    for leva in [false, true] {
        let mut m = Mesa::t3_em_sessao(&[":1", ":2"], &[]);
        m.clica(Gesto::PeloEsforco(true));
        m.contrai(0);
        m.espera(6.0, |m| m.lendo() == 3);
        m.cabo.diz(&["forca 1 120"]);
        m.espera(1.0, |m| m.canal(1).mais);
        // a alça de quem não contrai não serve
        for _ in 0..2 {
            assert_eq!(m.v().t_dica, "Arraste a alça do canal 1 para dar corrente.");
            m.arrasta(2, 800);
        }
        m.cabo.diz(&["forca 1 0"]);
        m.espera(8.0, |m| !m.canal(1).mais);
        if leva {
            m.arrasta(1, 800);
        }
        m.espera(2.0, |m| m.v().t_dica.starts_with("Espere "));
        assert_eq!((m.v().b_toque[0].liga, m.recado()), (false, "Esforço percebido. Pode soltar a força."));
        m.espera(6.0, |m| !m.v().t_dica.starts_with("Espere "));
        assert_eq!(m.v().t_dica, "Agora clique em \"Canal 1\", embaixo das barras.");
        assert_eq!(m.v().passo, Some(Gesto::Contrai(Toque::Movimento(0))));
        m.contrai(0);
        assert_eq!(m.v().t_dica, "");
        m.para();
    }

    // acabou de outro jeito, e a caixa já diz o que fazer: a dica não manda clicar por cima
    for acaba in ["forca 1 0", "rede 1 260", "leitor 1 0"] {
        let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
        m.clica(Gesto::PeloEsforco(true));
        m.contrai(0);
        m.espera(6.0, |m| m.lendo() == 3);
        m.cabo.diz(&[acaba]);
        m.espera(12.0, |m| !m.recado().is_empty());
        for _ in 0..50 {
            m.volta();
            assert_eq!((&m.v().t_dica[..], &m.v().passo), ("", &None), "{acaba}: {}", m.recado());
        }
        m.para();
    }

    // desmarcada no meio da escuta, ela ainda está aberta até a placa contar que fechou, e o botão demora mais um pouco
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    let calada = |m: &mut Mesa, ate: fn(&Mesa) -> bool| {
        assert!(!ate(m));
        while !ate(m) {
            assert_eq!(m.v().t_dica, "");
            m.volta();
        }
    };
    m.clica(Gesto::PeloEsforco(true));
    m.contrai(0);
    m.espera(5.0, |m| m.lendo() == 3);
    m.demora(50);
    m.clica(Gesto::PeloEsforco(false));
    calada(&mut m, |m| m.p.l.pedido.is_none());
    assert_eq!(m.v().t_dica, "Arraste a alça do canal. Depois, clique no botão que o contrai.");
    m.arrasta(1, 800);
    calada(&mut m, |m| m.v().b_toque[0].liga);
    assert_eq!(m.v().t_dica, "Agora clique em \"Canal 1\", embaixo das barras.");
    m.para();
}

/// O que falta para usar a leitura, em cada situação.
#[test]
fn o_que_falta() {
    let mut m = Mesa::nova(true);
    m.comanda();
    assert_eq!(m.recado(), "Crie ou escolha um perfil: é nele que fica o que a placa aprender.");
    m.novo_perfil("Pessoa A");
    let comum = "canais 1\nduracao 60\n";
    m.sequencia(&format!("{comum}corrente 1 1\nespera 1\n"));
    let faz = "Para aprender ou provar:";
    let marque = "marque \"Por toque\" no ensaio e arme a placa.";
    assert_eq!(m.recado(), format!("{faz} tire a sequência, {marque}"));
    m.clica(Gesto::Pede(Dialogo::Sequencia));
    assert_eq!(m.recado(), format!("{faz} {marque}"));

    m.faz_teste();
    m.arma();
    let so_por_toque =
        "Só em ensaio por toque a placa lê o músculo. Pare, marque \"Por toque\" no ensaio e arme de novo.";
    assert_eq!(m.recado(), so_por_toque);
    m.clica(Gesto::Inicia);
    m.espera(2.0, |m| m.fase() == Some(5));
    assert_eq!(m.recado(), so_por_toque);
    m.para();

    m.clica(Gesto::PorToque(true));
    assert_eq!(m.recado(), format!("{faz} arme a placa."));
    m.arma();
    let clique = "Clique em \"Aprender\" no movimento. Nada contrai enquanto a placa aprende.";
    assert_eq!(m.recado(), clique);
    m.clica(Gesto::Inicia);
    m.espera(2.0, |m| m.fase() == Some(5));
    m.anda(0.1);
    let nada = "Nada aprendido neste perfil para este ensaio: os botões contraem por toque. Para aprender, pare e arme de novo.";
    assert_eq!(m.recado(), nada);
    m.para();

    m.clica(Gesto::EscolhePerfil(0));
    m.arma();
    let sem_perfil =
        "Nenhum perfil escolhido. Para aprender, pare tudo, crie ou escolha um perfil e arme de novo.";
    assert_eq!(m.recado(), sem_perfil);
    m.para();

    let mut m = Mesa::t3_armada(&[":1"], &[]);
    let provar = "\"Provar\" mostra se o esforço passa do ponto, também sem contrair.";
    assert_eq!(m.recado(), format!("{clique} {provar}"));
    m.clica(Gesto::Inicia);
    m.espera(2.0, |m| m.fase() == Some(5));
    m.anda(0.1);
    assert_eq!(m.recado(), "Marque \"Contrair pelo esforço\" para o botão do movimento esperar a força.");
    m.clica(Gesto::PeloEsforco(true));
    assert_eq!(m.recado(), "Clique no movimento, relaxe e espere \"Faça força\".");
    m.faz(Gesto::Parar);
    assert_eq!(m.recado(), "", "parando, nada a pedir");
    m.anda(0.5);
    // largado o comando, é outro quem pode ligar a placa
    m.clica(Gesto::Comanda);
    m.espera(2.0, |m| m.p.l.modo == Modo::Olhando);
    m.finge(|x| x.fase(5));
    m.anda(0.6);
    assert_eq!(m.recado(), "");
    m.cabo.filtra_volta(|_| Rumo::Passa);
}
