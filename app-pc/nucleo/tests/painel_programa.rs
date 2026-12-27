//! O programa de um estudo no ensaio: os valores que ele traz, o ligado firme que ele deixa para as rampas, e um botão por movimento.

mod comum;
mod painel_mesa;

use nucleo::painel::{Ajuste, Campo, Dialogo, Efeito, Gesto};
use nucleo::programas::{self, Biblioteca};
use painel_mesa::Mesa;

/// Os nomes nos botões de contrair. Nada: o botão está escondido.
fn nomes(m: &Mesa) -> [Option<String>; 3] {
    let botao = |i: usize| {
        let b = &m.v().b_toque[i];
        b.mostra.then(|| b.texto.clone())
    };
    [botao(0), botao(1), botao(2)]
}

fn alguns(nomes: &[&str]) -> [Option<String>; 3] {
    std::array::from_fn(|i| nomes.get(i).filter(|n| !n.is_empty()).map(|n| n.to_string()))
}

const POR_CANAL: [&str; 3] = ["Canal 1", "Canal 2", "Canal 3"];

#[track_caller]
fn digita(m: &mut Mesa, campos: painel_mesa::Campos) {
    m.digita(campos);
    m.volta();
}

/// Os valores do estudo vão para o ensaio, e o título diz de onde vieram enquanto ninguém mexe neles.
#[test]
fn os_valores_do_estudo() {
    let mut m = Mesa::testada(false);
    m.estudo("stowe", 0, Some(150));
    let campos = m.v().campos.clone().map(|c| c.texto);
    assert_eq!(campos, ["40", "150", "80", "300", "6", "50", "2", "2"]);
    let (textos, marcas) = m.ensaio();
    assert_eq!(textos[8..], ["0", "30", "0"]);
    assert_eq!(marcas, [true, true, false, false]);
    assert_eq!(m.v().t_ensaio, "Extensores e flexores alternados");
    assert!(m.registro().contains("O intervalo de 80 µs é o menor da placa; o estudo não o informa."));

    let dele = |m: &Mesa| m.v().t_ensaio.contains("Extensores");
    digita(&mut m, &[(Campo::Duracao, "60")]);
    assert!(dele(&m), "a duração do ensaio é do PC");
    digita(&mut m, &[(Campo::Intervalo, "100")]);
    assert!(dele(&m), "o intervalo é da placa");
    digita(&mut m, &[(Campo::Intervalo, "80")]);
    for (texto, fica) in [("40,0", true), (" 40.0 ", true), ("41", false), ("4x", false), ("40", true)] {
        digita(&mut m, &[(Campo::Frequencia, texto)]);
        assert_eq!(dele(&m), fica, "{texto}");
    }
    digita(&mut m, &[(Campo::Repouso, "20")]);
    assert_eq!(m.v().t_ensaio, "Os valores não são mais os do estudo escolhido.");
    digita(&mut m, &[(Campo::Repouso, "50")]);
    assert!(dele(&m));
    for (muda, volta) in [
        (Gesto::PorToque(true), Gesto::PorToque(false)),
        (Gesto::Inclui(3, true), Gesto::Inclui(3, false)),
        (Gesto::Inclui(1, false), Gesto::Inclui(1, true)),
    ] {
        m.clica(muda.clone());
        assert!(!dele(&m), "{muda:?}");
        m.clica(volta);
        assert!(dele(&m), "{muda:?}, e de volta");
    }
    digita(&mut m, &[(Campo::Inicio(3), "9")]);
    assert!(dele(&m), "o canal 3 está fora do ensaio");

    digita(&mut m, &[(Campo::Frequencia, "40,0"), (Campo::Fase, "150,0")]);
    m.arma_e_inicia();
    assert!(m.registro().contains("Armar: 40 Hz, fase de 150 µs, 60 s, canais 1, 2."), "{}", m.registro());
    assert!(!m.v().b_programa.liga, "com energia não se abre nada por cima");
    m.faz(Gesto::Parar);
    m.anda(0.4);
    m.parada();
    digita(&mut m, &[(Campo::Frequencia, "40"), (Campo::Fase, "150")]);

    let n = m.cabo.e("armadas");
    digita(&mut m, &[(Campo::Frequencia, "40,5")]);
    m.confirma();
    m.clica(Gesto::Arma);
    assert_eq!(m.ultima(), "Não entendi \"40,5\" em Frequência (Hz).");
    m.anda(0.4);
    assert_eq!(m.cabo.e("armadas"), n);
    digita(&mut m, &[(Campo::Frequencia, "40")]);
}

#[test]
fn desistir_da_lista_nao_muda_nada() {
    let mut m = Mesa::nova(false);
    m.estudo("stowe", 0, Some(150));
    let antes = m.ensaio();
    m.clica(Gesto::Pede(Dialogo::Programas));
    m.faz(Gesto::Estudo(None));
    assert_eq!((m.p.dialogo(), m.ensaio()), (None, antes));
    assert_eq!(m.p.estudo(), Some("stowe"));
}

/// Um estudo que não diz as rampas: os campos vêm vazios, e o ligado firme sai sozinho do que elas deixam.
#[test]
fn o_que_o_estudo_nao_diz_a_pessoa_digita() {
    let mut m = Mesa::testada(false);
    m.estudo("wilson", 1, Some(300));
    let campo = |m: &Mesa, c| m.escrito(c).to_string();
    let vistos =
        [Campo::Frequencia, Campo::Fase, Campo::Ligado, Campo::Repouso, Campo::Subida].map(|c| campo(&m, c));
    assert_eq!(vistos, ["", "300", "", "15", ""]);
    let falta = "Falta digitar: Frequência (Hz), Subida (s) e Descida (s). O ligado firme sai sozinho: é o que as rampas deixam dos 5 s.";
    assert!(m.registro().contains(falta), "{}", m.registro());
    let n = m.cabo.e("armadas");
    m.confirma();
    m.clica(Gesto::Arma);
    assert_eq!(m.ultima(), "Falta digitar Frequência (Hz).");
    m.anda(0.4);
    assert_eq!(m.cabo.e("armadas"), n);
    digita(&mut m, &[(Campo::Frequencia, "30"), (Campo::Subida, "1"), (Campo::Descida, "1")]);
    assert_eq!(campo(&m, Campo::Ligado), "3");
    assert!(
        m.v().t_ensaio.contains("Extensão com descanso decrescente, descanso 15 s"),
        "{}",
        m.v().t_ensaio
    );
    m.arma_e_inicia();
    m.faz(Gesto::Parar);
    m.anda(0.4);
    m.parada();
}

/// O estudo diz a contração inteira e não as rampas: o ligado firme é o que elas deixam. Quem escreve outro valor fica com ele, mas o ensaio perde o nome do estudo.
#[test]
fn o_ligado_firme_sozinho() {
    let mut m = Mesa::nova(false);
    assert_eq!(m.v().t_ensaio, "Digite os valores, ou copie os de um estudo.");
    let firme = |m: &Mesa| (m.escrito(Campo::Ligado).to_string(), !m.v().t_ensaio.contains("não são mais"));

    m.estudo("huang", 0, Some(200));
    let casos: &[(painel_mesa::Campos, &str, bool)] = &[
        (&[], "", true),
        (&[(Campo::Subida, "1")], "", true),
        (&[(Campo::Descida, "1")], "8", true),
        (&[(Campo::Descida, "2,5")], "6,5", true),
        (&[(Campo::Descida, "x")], "", true),
        (&[(Campo::Descida, "0")], "9", true),
        (&[(Campo::Subida, "6"), (Campo::Descida, "5")], "", true),
        (&[(Campo::Subida, "1"), (Campo::Descida, "1")], "8", true),
        (&[(Campo::Ligado, "10")], "10", false),
        (&[(Campo::Subida, "2")], "10", false),
        (&[(Campo::Ligado, "7")], "7", true),
        (&[(Campo::Subida, "1")], "7", false),
        (&[(Campo::Ligado, "")], "8", true),
    ];
    for (campos, ligado, dele) in casos {
        digita(&mut m, campos);
        assert_eq!(firme(&m), (ligado.to_string(), *dele), "{campos:?}");
    }
    m.p.escrevendo(Some(Campo::Ligado));
    digita(&mut m, &[(Campo::Ligado, "")]);
    assert_eq!(firme(&m).0, "", "não escreve por cima de quem apagou para digitar");
    m.p.escrevendo(None);
    m.volta();
    assert_eq!(firme(&m).0, "8");

    // o estudo dá a contração entre dois extremos
    m.estudo("ramirez", 0, None);
    assert!(m.registro().contains("O ligado firme é sem as rampas: de 2 a 3 s."), "{}", m.registro());
    let casos: &[(painel_mesa::Campos, &str, bool)] = &[
        (&[], "", true),
        (&[(Campo::Ligado, "4")], "4", false),
        (&[(Campo::Ligado, "3")], "3", true),
        (&[(Campo::Ligado, "2")], "2", true),
        (&[(Campo::Ligado, "1")], "1", false),
        (&[(Campo::Ligado, "2"), (Campo::Fase, "149")], "2", false),
        (&[(Campo::Fase, "150")], "2", true),
        (&[(Campo::Fase, "500")], "2", true),
    ];
    for (campos, ligado, dele) in casos {
        digita(&mut m, campos);
        assert_eq!(firme(&m), (ligado.to_string(), *dele), "{campos:?}");
    }

    m.estudo("nussbaum", 0, Some(150));
    for (hz, dele) in [("29", false), ("30", true), ("40", true), ("41", false)] {
        digita(&mut m, &[(Campo::Frequencia, hz)]);
        assert_eq!(firme(&m).1, dele, "{hz}");
    }
}

/// A dica não pede o ligado firme que vai se preencher sozinho: quem o escrevesse sairia do estudo.
#[test]
fn o_ligado_firme_sozinho_nao_se_pede() {
    use Campo::{Descida, Frequencia, Ligado, Subida};
    let mut m = Mesa::testada(false);
    m.estudo("wilson", 1, Some(300));
    let passos: &[(painel_mesa::Campos, &str, &[Campo])] = &[
        (&[], "Para armar, digite Frequência, Subida e Descida.", &[Frequencia, Subida, Descida]),
        (&[(Frequencia, "30")], "Para armar, digite Subida e Descida.", &[Subida, Descida]),
        (&[(Subida, "x")], "Para armar, digite Descida.", &[Subida, Descida]),
        (&[(Descida, "1")], "Para armar, corrija Subida: não é um número.", &[Subida]),
        (&[(Subida, "-4")], "Para armar, corrija Subida: não pode ser negativo.", &[Subida]),
        // as rampas tomaram os 5 s: agora não sobra nada para ele
        (&[(Subida, "4")], "Para armar, digite Ligado firme.", &[Ligado]),
        (&[(Subida, "1")], "Com a carga no lugar, marque as duas caixas ao lado de Armar.", &[]),
    ];
    for (campos, deve, pede) in passos {
        digita(&mut m, campos);
        assert_eq!((&m.v().t_dica[..], &m.v().pede[..]), (*deve, *pede), "{campos:?}");
    }
    // o que a pessoa escreveu ali é dela, e se confere como os outros
    digita(&mut m, &[(Subida, ""), (Ligado, "y")]);
    assert_eq!(m.v().t_dica, "Para armar, digite Subida.");
    assert_eq!(m.v().pede, [Ligado, Subida]);
}

/// Todos os programas, em todas as etapas e durações de pulso: o título é o do estudo, o ensaio não o contradiz, e a dica pede o mesmo que o registro.
#[test]
fn todos_os_programas_dao_o_nome_deles() {
    let mut m = Mesa::testada(false);
    let b = Biblioteca::nossa();
    for p in &b.programas {
        for etapa in 0..p.etapas.len().max(1) {
            let fases = programas::fases(p);
            let opcoes = fases.iter().map(|f| Some(*f)).chain(fases.is_empty().then_some(None));
            for fase in opcoes {
                m.estudo(&p.codigo, etapa, fase);
                m.volta();
                assert_eq!(m.v().t_ensaio, programas::nome(p, etapa), "{} {etapa} {fase:?}", p.codigo);
                assert_eq!(m.p.estudo(), Some(p.codigo.as_str()));
                let dito = m.ultima();
                let falta = dito.split_once("Falta digitar: ").map_or("", |x| x.1);
                let falta = falta.split_once(". ").map_or("", |x| x.0);
                let pede: Vec<&str> = m.v().pede.iter().map(|c| programas::CAMPOS[c.lugar()]).collect();
                assert_eq!(programas::lista(&pede), falta, "{} {etapa} {fase:?}", p.codigo);
            }
        }
    }
}

/// Programa com movimentos: cada botão contrai os canais do movimento dele, e um movimento solta o outro.
#[test]
fn um_botao_por_movimento() {
    let mut m = Mesa::testada(false);
    assert_eq!(nomes(&m), alguns(&POR_CANAL));
    m.estudo("ramirez", 0, None);
    assert_eq!(nomes(&m), alguns(&["Abrir", "Pegar"]));
    let inicio = [1, 2, 3].map(|n| m.escrito(Campo::Inicio(n)).to_string());
    assert_eq!(inicio, ["0", "0,5", "0"]);
    digita(&mut m, &[(Campo::Fase, "300"), (Campo::Ligado, "4"), (Campo::Repouso, "2")]);
    m.arma_e_inicia();
    m.anda(0.3);
    assert!(!m.v().b_todos.liga, "abrir e pegar ao mesmo tempo não é movimento");
    assert!(m.v().b_toque[0].liga && m.v().b_toque[1].liga);

    let ligados = |m: &Mesa| [1, 2, 3].map(|n| m.estado(n).ligado);
    m.contrai(0);
    m.espera(1.5, |m| ligados(m) == [true, true, false]);
    assert_eq!(nomes(&m), alguns(&["Contraindo", "Pegar"]));
    assert!(!m.v().b_toque[0].liga);
    m.espera(1.0, |m| m.canal(1).mais && m.canal(2).mais);
    assert!(!m.canal(3).mais);
    m.corrente(1, Ajuste::Mais);
    m.anda(0.2);
    m.contrai(1);
    m.espera(3.0, |m| ligados(m) == [false, false, true]);
    let [abrir, pegar, _] = nomes(&m);
    assert!(["Abrir: 1 s", "Abrir: 2 s"].contains(&&abrir.expect("o botão está à vista")[..]));
    assert_eq!(pegar.as_deref(), Some("Contraindo"));
    m.faz(Gesto::Parar);
    m.anda(0.4);
    m.parada();
    let v = m.v();
    assert!(!v.b_toque.iter().any(|b| b.liga) && !v.b_todos.liga && !v.b_solta.liga);
}

/// Os botões são os do programa só enquanto os canais forem os dele e não houver uma sequência.
#[test]
fn quando_os_botoes_voltam_a_ser_por_canal() {
    let mut m = Mesa::nova(false);
    m.estudo("ramirez", 0, None);
    m.clica(Gesto::Inclui(2, false));
    m.volta();
    assert_eq!(nomes(&m), alguns(&POR_CANAL), "mudou os canais: um botão por canal");
    m.clica(Gesto::Inclui(2, true));
    m.volta();
    assert_eq!(nomes(&m), alguns(&["Abrir", "Pegar"]));
    m.sequencia("modo toque\ncanais 1 2\nligado 5\nrepouso 1\nduracao 60\ntoque 1\nespera 1\n");
    m.volta();
    assert_eq!(nomes(&m), alguns(&POR_CANAL), "na sequência quem manda é o arquivo");
    m.clica(Gesto::Pede(Dialogo::Sequencia));
    m.volta();
    assert_eq!(
        nomes(&m),
        alguns(&POR_CANAL),
        "tirada a sequência, os valores são os dela, e não os do estudo de antes"
    );
    assert_eq!(m.v().t_ensaio, "Digite os valores, ou copie os de um estudo.");
    assert_eq!(m.p.estudo(), None);
    for (codigo, quer) in [("leguillou", ["Abrir"].as_slice()), ("stowe", &POR_CANAL)] {
        m.estudo(codigo, 0, None);
        m.volta();
        assert_eq!(nomes(&m), alguns(quer), "{codigo}");
    }
}

/// O celular liga a placa com a lista de programas aberta: ela se fecha, e o que a pessoa escolheu nessa hora não vale.
#[test]
fn a_lista_de_programas_com_energia() {
    let mut m = Mesa::nova(false);
    m.abre();
    m.anda(0.6);
    let antes = m.ensaio();
    m.clica(Gesto::Pede(Dialogo::Programas));
    m.finge(|x| x.fase(5));
    m.espera(2.0, |m| m.efeitos.contains(&Efeito::FechaDialogo));
    let escolhido = nucleo::fichas::Escolhido { codigo: "stowe".into(), etapa: 0, fase: Some(150) };
    m.faz(Gesto::Estudo(Some(escolhido)));
    assert_eq!((m.p.dialogo(), m.ensaio(), m.p.defeito()), (None, antes, false));
    m.anda(0.3);
    assert!(!m.v().b_programa.liga && !m.v().b_sequencia.liga);
}
