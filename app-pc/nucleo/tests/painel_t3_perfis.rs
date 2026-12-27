//! Os perfis da T3: o ponto só muda pela mão da pessoa, e o arquivo só é gravado com a placa parada.

mod comum;
mod painel_mesa;

use comum::{Rumo, segura};
use nucleo::ligacao::{Modo, TEMPO};
use nucleo::painel::{Campo, Efeito, Gesto};
use nucleo::perfis::ARQUIVO;
use nucleo::quadro as q;
use painel_mesa::{Mesa, ponto};
use std::cell::Cell;
use std::fs::File;
use std::os::windows::fs::OpenOptionsExt;
use std::rc::Rc;

/// O ponto que a caixa mostra para o movimento, como "4,4 µV".
#[track_caller]
fn mostrado(m: &Mesa, i: usize) -> &str {
    let de = &m.movimento(i).de;
    de.split("ponto ").nth(1).unwrap_or_else(|| panic!("sem ponto: {de}"))
}

/// Os arquivos na pasta dos perfis.
fn na_pasta(m: &Mesa) -> Vec<String> {
    let pasta = std::fs::read_dir(m.pasta.caminho().join("perfis")).expect("a pasta existe");
    let mut nomes: Vec<_> =
        pasta.map(|x| x.expect("dá para ler").file_name().into_string().expect("é texto")).collect();
    nomes.sort();
    nomes
}

/// Da terceira vez seguida sem chegar ao ponto em diante.
const CONSELHO: &str = "Se preferir, use \"Mais fácil\", ou aprenda de novo.";

/// "Mais fácil" e "Mais difícil" mudam o ponto que vai na próxima escuta, param no limite, e o arquivo muda quando a sessão acaba. Depois de três vezes sem força bastante, a tela sugere. O ponto nunca muda sozinho.
#[test]
fn mais_facil_e_mais_dificil() {
    // o canal 3 tem ponto, e está fora do ensaio
    let mut m = Mesa::t3_em_sessao(&[":1", ":3"], &[]);
    assert_eq!([0, 1, 2].map(|i| m.acesos(i)[2..].to_vec()), [vec![true; 2], vec![false; 2], vec![false; 2]]);
    m.clica(Gesto::Facilita(0));
    assert!(m.efeitos.contains(&Efeito::FocoNoParar));
    assert_eq!(mostrado(&m, 0), "4,4 µV");
    assert_eq!(m.ponto_gravado(":1"), 50, "em sessão o disco espera");
    m.clica(Gesto::PeloEsforco(true));
    m.clica(Gesto::Tempo(3));
    assert!(m.efeitos.contains(&Efeito::FocoNoParar));
    assert_eq!(m.leitor().tempos.map(|t| t.sim), [true, false, false, false]);
    assert_eq!(m.perfis().escolhido().map(|p| p.janela), Some(5));

    m.cabo.diz(&["forca 1 25"]);
    for n in 1..=4 {
        m.espera(1.0, |m| m.v().b_toque[0].liga);
        m.contrai(0);
        m.anda(0.2);
        assert_eq!(m.acesos(0)[2..], [false; 2], "com a escuta aberta o ponto não muda");
        m.espera(9.0, |m| !m.pedido());
        let recado = m.recado();
        let resto =
            recado.strip_prefix("O tempo acabou. O sinal chegou a ").unwrap_or_else(|| panic!("{recado}"));
        assert!(
            resto.as_bytes()[..2].iter().all(u8::is_ascii_digit) && resto[2..].starts_with("% do ponto."),
            "{recado}"
        );
        let conselho = if n >= 3 { format!(" {CONSELHO}") } else { String::new() };
        assert_eq!(resto[2..], format!("% do ponto. Toque para tentar de novo.{conselho}"));
        assert_eq!(mostrado(&m, 0), "4,4 µV");
    }
    assert_eq!(m.escutas(), [[1, 0, 44, 0, 3]; 4]);
    m.clica(Gesto::Dificulta(0));
    assert_eq!(mostrado(&m, 0), "5,0 µV");
    assert!(!m.recado().contains("acabou"), "{}", m.recado());
    m.anda(0.8);
    m.contrai(0);
    m.espera(9.0, |m| !m.pedido());
    assert!(!m.recado().contains("Se preferir"), "ajustou: conta de novo");

    let limites = [(Gesto::Facilita(0), 2, "2,3 µV"), (Gesto::Dificulta(0), 3, "10,8 µV")];
    assert_eq!((ponto().menor(), ponto().maior()), (23, 108));
    for (g, k, fim) in limites {
        for _ in 0..40 {
            if !m.acesos(0)[k] {
                break;
            }
            m.clica(g.clone());
        }
        assert_eq!((mostrado(&m, 0), m.acesos(0)[k]), (fim, false));
    }
    m.para();
    m.anda(0.3);
    let p = m.perfis();
    let p = p.escolhido().expect("há um perfil");
    assert_eq!((p.pontos[":1"].gatilho, p.janela), (108, 3));
    m.clica(Gesto::Facilita(0));
    assert_eq!(
        format!("{}", m.ponto_gravado(":1")),
        mostrado(&m, 0).replace(',', "").replace(" µV", ""),
        "parada, grava na hora"
    );
    m.nada_da_pessoa();
}

/// Com a sessão ligada nada é gravado: um disco que demora prenderia a janela, e o PARAR TUDO junto. O que mudou vale na hora, e vai para o arquivo quando a sessão acaba, uma vez só.
#[test]
fn em_sessao_o_disco_espera() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    let arquivo = m.pasta.caminho().join("perfis").join(ARQUIVO);
    let le = || std::fs::read(&arquivo).expect("o arquivo existe");
    let antes = le();
    m.clica(Gesto::Facilita(0));
    m.clica(Gesto::Tempo(3));
    m.anda(1.5);
    assert_eq!((m.p.l.modo, m.fase()), (Modo::Comando, Some(5)));
    assert_eq!(le(), antes, "em sessão nada é gravado");
    m.faz(Gesto::Parar);
    let (mut agora, mut gravou) = (antes, vec![]);
    for _ in 0..30 {
        m.volta();
        let x = le();
        if x != agora {
            gravou.push(m.fase());
            agora = x;
        }
    }
    assert_eq!(gravou, [Some(1)], "uma vez só, com a placa parada");
    m.parada();
    let p = m.perfis();
    let p = p.escolhido().expect("há um perfil");
    assert_eq!((p.pontos[":1"].gatilho, p.janela), (44, 3));
}

/// Sem notícia no meio da sessão a placa pode continuar ligada: o disco espera até este PC perder o comando.
#[test]
fn sem_noticia_o_disco_espera() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    m.clica(Gesto::Facilita(0));
    m.cabo.corta.set(true);
    let mut mudas = 0;
    loop {
        m.volta();
        if m.p.l.modo == Modo::Olhando {
            break;
        }
        assert_eq!(m.ponto_gravado(":1"), 50, "volta {mudas}");
        mudas += u32::from(m.p.l.estado.is_none());
    }
    assert!(mudas > 10, "{mudas}");
    assert_eq!(m.ponto_gravado(":1"), 44);
    m.parada();
}

/// Três vezes seguidas sem chegar ao ponto, no mesmo movimento, e só então a tela sugere "Mais fácil". As do outro movimento não contam. Se em alguma delas o músculo já estava tenso, sugere só aprender de novo: com o ponto mais baixo, o repouso sozinho começaria a contração.
#[test]
fn o_conselho() {
    let mut m = Mesa::t3_em_sessao(&[":1", ":2"], &[]);
    m.clica(Gesto::PeloEsforco(true));
    // o sinal chegou ao ponto sem uma força nova, e a placa não soltou a contração: ela conta isso só pelo pico
    let alto = Rc::new(Cell::new(false));
    let visto = alto.clone();
    m.cabo.filtra_volta(move |x| {
        if x.tipo != q::LEITURA || x.dados[1] != TEMPO || !visto.get() {
            return Rumo::Passa;
        }
        let mut dados = x.dados.clone();
        dados[9..11].copy_from_slice(&50u16.to_le_bytes());
        Rumo::Vira(dados)
    });
    let vez = |m: &mut Mesa, i: usize, tenso: bool| {
        alto.set(tenso);
        m.cabo.diz(&["forca 1 0"]);
        m.anda(1.0);
        m.espera(1.0, |m| m.v().b_toque[i].liga);
        m.contrai(i);
        m.anda(2.5);
        m.cabo.diz(&["forca 1 25"]);
        m.espera(9.0, |m| !m.pedido());
        let quer = if tenso { "não o bastante" } else { "O sinal chegou a" };
        assert!(m.recado().contains(quer), "{}", m.recado());
        m.recado().to_string()
    };
    for i in [0, 1, 0, 1] {
        assert!(!vez(&mut m, i, false).contains("Se preferir"), "cada movimento tem a sua conta");
    }
    assert!(vez(&mut m, 0, false).ends_with(CONSELHO));
    assert!(vez(&mut m, 1, false).ends_with(CONSELHO));
    m.clica(Gesto::Facilita(0));
    m.clica(Gesto::Dificulta(0));
    let agora: f64 = mostrado(&m, 0).replace(',', ".").replace(" µV", "").parse().expect("é um número");
    assert!(agora >= 4.9, "{agora}");

    let so_aprenda = "Se preferir, aprenda de novo.";
    assert!(!vez(&mut m, 0, true).contains("Se preferir"));
    assert!(!vez(&mut m, 0, true).contains("Se preferir"));
    let r = vez(&mut m, 0, true);
    assert!(r.ends_with(so_aprenda), "{r}");
    let r = vez(&mut m, 0, false);
    assert!(r.ends_with(so_aprenda), "{r}");

    // a força que passa do ponto recomeça a conta
    m.cabo.diz(&["forca 1 0"]);
    m.anda(1.0);
    m.contrai(0);
    m.anda(2.6);
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| !m.pedido());
    assert!(m.recado().starts_with("Esforço percebido."), "{}", m.recado());
    m.cabo.diz(&["forca 1 0"]);
    m.espera(12.0, |m| m.v().b_toque[0].liga);
    assert!(!vez(&mut m, 0, false).contains("Se preferir"));
    assert!(!vez(&mut m, 0, false).contains("Se preferir"));
    // e trocar de perfil também
    m.para();
    m.clica(Gesto::EscolhePerfil(0));
    m.clica(Gesto::EscolhePerfil(1));
    m.arma_e_inicia();
    m.anda(0.3);
    m.clica(Gesto::PeloEsforco(true));
    assert!(!vez(&mut m, 0, false).contains("Se preferir"));
    assert!(!vez(&mut m, 0, false).contains("Se preferir"));
    // um perfil novo também não herda a conta, mesmo se outra janela já ensinou este movimento a ele
    m.para();
    m.novo_perfil("Pessoa B");
    let mut outra = m.perfis();
    let novo = outra.atual.expect("o novo fica escolhido");
    outra.guarda(novo, ":1", ponto(), false).expect("guarda");
    m.clica(Gesto::Tempo(3));
    assert_eq!(mostrado(&m, 0), "5,0 µV");
    m.arma_e_inicia();
    m.anda(0.3);
    m.clica(Gesto::PeloEsforco(true));
    assert!(!vez(&mut m, 0, false).contains("Se preferir"));
    m.para();
    m.nada_da_pessoa();
}

/// Criar, escolher e apagar perfil na própria caixa, sem janela por cima. Apagar pede dois cliques separados.
#[test]
fn perfis_na_tela() {
    let mut m = Mesa::nova(true);
    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    m.anda(0.3);
    let escolhido = |m: &Mesa| {
        let l = m.leitor();
        l.perfis.itens[l.perfis.escolhido].clone()
    };
    let l = m.leitor();
    assert_eq!(
        (escolhido(&m).as_str(), l.perfis.liga, l.b_apaga.liga),
        ("Nenhum perfil ainda", false, false)
    );
    assert!(m.recado().contains("Crie ou escolha"));

    m.clica(Gesto::NovoPerfil);
    assert_eq!(m.efeitos, [Efeito::FocoNoNome]);
    m.clica(Gesto::GuardaPerfil);
    assert_eq!((m.recado(), m.leitor().nomeando), ("Escreva um nome para o perfil.", true));
    assert!(m.efeitos.contains(&Efeito::FocoNoNome), "o teclado volta para o campo");
    m.clica(Gesto::DesistePerfil);
    assert!(!m.leitor().nomeando && m.leitor().perfis.itens.len() == 1);
    m.novo_perfil("Pessoa A");
    m.clica(Gesto::NovoPerfil);
    m.clica(Gesto::NomePerfil("pessoa a".into()));
    m.clica(Gesto::GuardaPerfil);
    assert_eq!(m.recado(), "Já há um perfil com esse nome.");
    let marca = m.cabo.quantas();
    m.faz(Gesto::Esc { repetida: false });
    assert!(!m.leitor().nomeando, "Esc para tudo, e desiste do nome");
    assert!(m.cabo.tipos(marca).contains(&q::PARAR));

    for i in 2..=8 {
        m.novo_perfil(&format!("Pessoa {i}"));
    }
    m.clica(Gesto::NovoPerfil);
    let cheio = "Já há 8 perfis. Apague um para criar outro.";
    assert_eq!((m.recado(), m.leitor().nomeando), (cheio, false));
    m.anda(0.3);
    m.clica(Gesto::AbreOuFecha);
    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    assert_ne!(m.recado(), cheio, "a porta fechada leva o recado");
    m.anda(0.3);
    m.clica(Gesto::NovoPerfil);
    assert_eq!(m.recado(), cheio);
    m.clica(Gesto::EscolhePerfil(1));
    assert_ne!(m.recado(), cheio);
    let gravado = m.perfis().escolhido().map(|p| p.nome.clone());
    assert_eq!((escolhido(&m).as_str(), gravado.as_deref()), ("Pessoa A", Some("Pessoa A")));
    m.clica(Gesto::EscolhePerfil(0));
    let l = m.leitor();
    assert_eq!(l.perfis.escolhido, 0);
    assert!(!l.b_apaga.liga && !l.tempos[1].liga && l.tempos[1].sim);
    m.clica(Gesto::EscolhePerfil(1));

    let quantos = |m: &Mesa| m.leitor().perfis.itens.len() - 1;
    m.clica(Gesto::ApagaPerfil);
    assert_eq!(m.leitor().b_apaga.texto, "Apagar mesmo?");
    m.clica(Gesto::ApagaPerfil);
    m.anda(0.5);
    m.clica(Gesto::ApagaPerfil);
    assert_eq!(quantos(&m), 8, "cliques seguidos");
    m.anda(5.1);
    assert_eq!(m.leitor().b_apaga.texto, "Apagar");
    m.clica(Gesto::ApagaPerfil);
    m.anda(0.8);
    m.clica(Gesto::EscolhePerfil(2));
    assert_eq!(m.leitor().b_apaga.texto, "Apagar", "a certeza era do outro perfil");
    m.clica(Gesto::ApagaPerfil);
    assert_eq!(quantos(&m), 8);
    m.clica(Gesto::EscolhePerfil(1));
    m.clica(Gesto::ApagaPerfil);
    assert_eq!(quantos(&m), 8);
    m.anda(0.8);
    m.clica(Gesto::ApagaPerfil);
    assert_eq!((quantos(&m), escolhido(&m).as_str()), (7, "Escolha um perfil"));
    assert_eq!(m.leitor().b_apaga.texto, "Apagar");
    assert!(!m.perfis().lista.iter().any(|p| p.nome == "Pessoa A"));

    m.clica(Gesto::EscolhePerfil(1));
    for _ in 0..45 {
        m.clica(Gesto::ApagaPerfil);
        m.anda(0.04);
    }
    assert_eq!(quantos(&m), 7, "Enter preso não apaga");
    assert_eq!(m.disse("Pessoa"), 0);
}

/// O segundo clique em Apagar só vale 0,7 s depois do primeiro. Antes disso, a conta recomeça nele.
#[test]
fn apagar_nao_aceita_um_clique_duplo_lento() {
    let mut m = Mesa::nova(true);
    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    m.novo_perfil("Pessoa A");
    m.anda(1.0);
    m.clica(Gesto::ApagaPerfil);
    for (ms, sobram) in [(690, 2), (690, 2), (710, 1)] {
        m.cabo.passa(ms);
        m.clica(Gesto::ApagaPerfil);
        assert_eq!(m.leitor().perfis.itens.len(), sobram);
    }
}

/// Não dá para gravar, ou o arquivo está estragado: a tela avisa sem dizer nome nem lugar, e continua.
#[test]
fn sem_arquivo() {
    let mut m = Mesa::nova(true);
    let pasta = m.pasta.caminho().join("perfis");
    std::fs::create_dir(&pasta).expect("a pasta se cria");
    let arquivo = pasta.join(ARQUIVO);
    std::fs::write(&arquivo, "{\"formato\": 1, \"perfis\": [{\"nome\": \"Pessoa Z\"").expect("grava");
    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    assert_eq!(m.disse("Não consegui entender o arquivo de perfis"), 1);
    m.novo_perfil("Pessoa A");
    let dois = ["perfis-estragado-1.json", ARQUIVO];
    assert_eq!(na_pasta(&m), dois);

    // outro programa lê o arquivo e não deixa ninguém trocá-lo
    let preso = File::options().read(true).share_mode(1).open(&arquivo).expect("dá para ler");
    m.novo_perfil("Pessoa B");
    let ultima = m.ultima().to_string();
    assert!(ultima.contains("Não consegui guardar os perfis neste computador."), "{ultima}");
    assert!(!m.p.defeito());
    for trecho in ["Pessoa", "negado", ARQUIVO] {
        assert_eq!(m.disse(trecho), 0, "{trecho}\n{}", m.registro());
    }
    drop(preso);
    let nomes: Vec<_> = m.perfis().lista.iter().map(|p| p.nome.clone()).collect();
    assert_eq!(nomes, ["Pessoa A"]);
    assert_eq!(na_pasta(&m), dois);
}

/// Outro programa segura o arquivo quando a caixa aparece: a tela diz, não chama de estragado e não mexe nele. Com a porta aberta de novo os perfis aparecem, já com o que outra janela deste programa aprendeu nesse tempo.
#[test]
fn perfis_de_outra_janela() {
    let mut m = Mesa::nova(true);
    let mut outra = m.perfis();
    outra.cria("Pessoa A", false).expect("cria");
    let id = outra.atual.expect("o novo fica escolhido");
    outra.guarda(id, ":1", ponto(), false).expect("guarda");
    let preso = segura(&m.pasta.caminho().join("perfis").join(ARQUIVO));
    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    assert_eq!(m.leitor().perfis.itens.len(), 1);
    assert_eq!(m.disse("Não consegui abrir o arquivo de perfis"), 1);
    for trecho in ["entender", "Pessoa", ARQUIVO] {
        assert_eq!(m.disse(trecho), 0, "{trecho}\n{}", m.registro());
    }
    m.clica(Gesto::AbreOuFecha);
    drop(preso);

    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    assert_eq!(m.leitor().perfis.itens[1..], ["Pessoa A"]);
    assert_eq!((m.leitor().perfis.escolhido, na_pasta(&m)), (0, vec![ARQUIVO.to_string()]));
    m.clica(Gesto::EscolhePerfil(1));
    assert_eq!(mostrado(&m, 0), "5,0 µV");
    m.clica(Gesto::AbreOuFecha);
    outra.guarda(id, ":1", ponto().dificil(), false).expect("guarda");
    outra.guarda(id, ":2", ponto(), false).expect("guarda");

    m.abre();
    m.espera(1.0, |m| m.v().leitor.is_some());
    m.anda(0.1);
    assert_eq!((mostrado(&m, 0), mostrado(&m, 1)), ("5,6 µV", "5,0 µV"));
    assert_eq!(m.disse("Não consegui abrir"), 1);
    m.clica(Gesto::AbreOuFecha);
}

/// Com energia o perfil não troca: os pontos são os de quem a pessoa escolheu antes, e uma lista aberta não fica entre a mão e o PARAR TUDO. Cada perfil tem os seus, por programa e por canais.
#[test]
fn o_perfil_trancado() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    let trancado = |m: &Mesa| {
        let l = m.leitor();
        !(l.perfis.liga
            || l.b_novo.liga
            || l.b_apaga.liga
            || l.nome.liga
            || l.b_guarda.liga
            || l.b_desiste.liga)
    };
    assert!(trancado(&m) && m.leitor().tempos[0].liga);
    m.para();
    m.novo_perfil("Pessoa B");
    assert_eq!([0, 1, 2].map(|i| m.movimento(i).de.clone()), [""; 3]);
    m.arma();
    assert!(trancado(&m));

    m.para();
    m.clica(Gesto::NovoPerfil);
    assert_eq!(m.efeitos, [Efeito::FocoNoNome]);
    m.confirma();
    m.clica(Gesto::Arma);
    m.espera(3.0, |m| m.v().b_inicia.liga);
    assert!(!m.leitor().nomeando, "a energia fecha o campo do nome");
    m.clica(Gesto::Inicia);
    m.anda(0.5);
    assert!(!m.leitor().esforco.liga, "nada aprendido neste perfil");
    assert!(m.recado().contains("contraem por toque"), "{}", m.recado());
    m.para();
    m.clica(Gesto::EscolhePerfil(1));
    assert_eq!(mostrado(&m, 0), "5,0 µV");

    m.estudo("cauraugh", 0, None);
    let mov = m.movimento(0);
    assert_eq!((&mov.nome.texto[..], &mov.de[..]), ("Abrir", ""), "outro programa, outros eletrodos");
    assert!(!m.movimento(1).mostra);
    m.clica(Gesto::EscolhePerfil(0));
    m.espera(15.0, |m| m.v().carga.liga);
    m.marca(nucleo::painel::Caixa::Carga);
    m.marca(nucleo::painel::Caixa::Garra);
    m.digita(&[
        (Campo::Subida, "1"),
        (Campo::Descida, "1"),
        (Campo::Ligado, "1"),
        (Campo::Fase, "200"),
        (Campo::Duracao, "60"),
    ]);
    m.clica(Gesto::Arma);
    m.espera(3.0, |m| m.v().b_inicia.liga);
    assert!(m.recado().contains("Nenhum perfil escolhido."), "{}", m.recado());
    assert_eq!([0, 1, 2].map(|i| m.acesos(i)), [[false; 4]; 3]);
    m.para();

    m.clica(Gesto::EscolhePerfil(2));
    m.clica(Gesto::Inclui(1, false));
    m.clica(Gesto::Inclui(3, true));
    let linhas = [0, 1, 2].map(|i| (m.movimento(i).nome.texto.clone(), m.movimento(i).quando.texto.clone()));
    let quer = [
        ("Canal 1", "Fora do ensaio."),
        ("Canal 2", "Fora do ensaio."),
        ("Canal 3", "Ainda não aprendido: contrai só por toque."),
    ];
    assert_eq!(linhas, quer.map(|(nome, quando)| (nome.to_string(), quando.to_string())));
    m.nada_da_pessoa();
}
