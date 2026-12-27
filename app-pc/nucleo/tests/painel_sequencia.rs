//! Uma sequência de arquivo: roda só o que está na tela, um clique por vez, e qualquer mão na placa a encerra.

mod comum;
mod painel_mesa;

use comum::{Defeito, Rumo};
use nucleo::painel::{ARQUIVO_MAX, Ajuste, Campo, Dialogo, Efeito, Gesto, Toque};
use nucleo::quadro as q;
use nucleo::textos;
use painel_mesa::Mesa;

/// Arma e espera a sequência fazer isto na placa.
#[track_caller]
fn roda(m: &mut Mesa, ate: impl FnMut(&Mesa) -> bool) {
    m.confirma();
    m.clica(Gesto::Arma);
    m.espera(8.0, ate);
}

#[track_caller]
fn acabou(m: &mut Mesa, porque: &str) {
    m.espera(12.0, |m| !m.sequencia_viva());
    assert!(m.registro().contains(porque), "{}", m.registro());
    m.anda(0.3);
    m.parada();
}

#[test]
fn a_mesma_sequencia_duas_vezes() {
    let mut m = Mesa::testada(false);
    let texto = "canais 1 2\nduracao 60\ncorrente 1 2\nespera 1\ncorrente 1 4\ncorrente 2 1,5\nespera 3\n";
    m.escolhe_arquivo(Dialogo::Sequencia, m.pasta.escreve("dois-canais.txt", texto));
    let v = m.v();
    assert!(v.t_sequencia.contains("até 4,0 mA"), "{}", v.t_sequencia);
    assert!(v.inclui[1].sim && !v.campos[1].liga && !v.toque.liga);
    assert_eq!(m.cabo.e("fase"), "1", "abrir o arquivo não arma");
    for vez in [1, 2] {
        roda(&mut m, |m| m.p.l.estado.is_some_and(|e| e.canais[1].pedida == 150));
        if vez == 1 {
            acabou(&mut m, "fim da sequência");
        } else {
            m.corrente(1, Ajuste::Menos);
            assert!(m.v().sobre.contains("mexeu na corrente"), "{}", m.v().sobre);
        }
        m.anda(0.3);
        m.parada();
        m.anda(4.0);
        m.parada();
    }
}

/// Quem mede olha o osciloscópio, que pode estar noutra janela: a sequência vai até o fim, e a tela diz que o Esc não vale.
#[test]
fn a_sequencia_continua_com_a_janela_atras() {
    let mut m = Mesa::testada(false);
    m.sequencia("corrente 1 2\ncorrente 1 4\nespera 3\ncorrente 1 6\nespera 1\n");
    roda(&mut m, |m| m.cabo.alvo(1) == 400);
    m.faz(Gesto::Frente(false));
    m.anda(0.2);
    let nota = m.v().nota.clone();
    let comeco =
        "Esc não vale agora: esta janela não está na frente. A sequência continua. Clique em PARAR TUDO";
    assert!(nota.starts_with(comeco), "{nota}");
    m.espera(10.0, |m| m.cabo.alvo(1) == 600);
    acabou(&mut m, "fim da sequência");
    assert!(!m.registro().contains("saiu da frente"));
}

/// Um canal, "Todos" ou "Soltar" com a sequência viva: ela acaba com PARAR, e nada mais contrai.
#[test]
fn um_clique_por_toque_encerra() {
    let mut m = Mesa::testada(false);
    let comum = "modo toque\ncanais 1 2\nligado 3\nrepouso 0,5\nduracao 60\n";
    let casos = [
        (Toque::Movimento(1), format!("{comum}toque 1\nespera 30\n")),
        (Toque::Todos, format!("{comum}toque 1\nespera 30\n")),
        (Toque::Soltar, format!("{comum}toque 1 2\nespera 30\n")),
    ];
    for (toque, texto) in casos {
        if m.v().b_sequencia.texto == "Tirar a sequência" {
            m.clica(Gesto::Pede(Dialogo::Sequencia));
        }
        m.sequencia(&texto);
        roda(&mut m, |m| m.p.l.estado.is_some_and(|e| e.canais[0].ligado));
        let g = Gesto::Contrai(toque);
        m.espera(6.0, |m| painel_mesa::aceso(m.v(), &g));
        assert!(m.sequencia_viva(), "acabou antes do clique: {}", m.registro());
        m.clica(g);
        m.anda(0.4);
        assert!(!m.sequencia_viva());
        let ultima = m.registro();
        let depois = ultima.rsplit_once("Armar:").expect("armou").1;
        assert!(depois.contains("Sequência encerrada: a pessoa"), "{depois}");
        m.parada();
    }
}

#[test]
fn a_barra_encerra() {
    let mut m = Mesa::testada(false);
    m.sequencia("ligado 60\nrepouso 0\ncorrente 1 2\ncorrente 1 4\nespera 50\n");
    roda(&mut m, |m| m.p.l.estado.is_some_and(|e| e.canais[0].pedida == 400));
    m.anda(0.1);
    m.faz(Gesto::Pega(1));
    for k in 1..=5 {
        m.faz(Gesto::Leva(1, 400 + 520 * k));
        m.volta();
    }
    m.faz(Gesto::Larga(1));
    assert!(m.registro().contains("mexeu na corrente"), "{}", m.registro());
    m.anda(0.4);
    m.parada();
    assert_eq!(m.p.l.destino, [None; 3]);
}

/// A resposta da placa a uma ordem de corrente já basta para acabar a sequência, sem esperar o ESTADO que conta o mesmo.
#[test]
fn a_resposta_da_placa_encerra() {
    // o resultado da ordem, o aviso que vem com ele, e o que o registro diz
    let casos = [
        (9, 0, "a placa recusou uma ordem"),
        (0, 1, "um canal chegou ao limite de tensão"),
        (0, 2, "a carga de um canal está solta"),
    ];
    let mut m = Mesa::testada(false);
    for (resultado, aviso, porque) in casos {
        m.sequencia("corrente 1 2\nespera 1\ncorrente 1 3\nespera 50\n");
        roda(&mut m, |m| m.cabo.alvo(1) == 200);
        let (vezes, mut respondeu) = (m.disse(porque), false);
        m.cabo.filtra_volta(move |x| match x.tipo {
            q::RESPOSTA if x.dados[0] == q::CORRENTE => {
                respondeu = true;
                let mut dados = x.dados.clone();
                (dados[1], dados[6]) = (resultado, aviso);
                Rumo::Vira(dados)
            }
            q::ESTADO | q::AVISO if respondeu => Rumo::Some,
            _ => Rumo::Passa,
        });
        let marca = m.cabo.quantas();
        m.espera(5.0, |m| m.cabo.vezes(q::CORRENTE, marca) > 0);
        m.espera(0.1, |m| m.cabo.vezes(q::PARAR, marca) > 0);
        m.volta();
        let dito = format!("Sequência encerrada: {porque}. ");
        assert_eq!((m.disse(&dito), m.disse(porque)), (1, vezes + 1), "{}", m.registro());
        assert_eq!(m.disse(textos::LIMITE), 0, "quem conta é só a sequência");
        m.cabo.filtra_volta(|_| Rumo::Passa);
        m.anda(0.5);
        m.parada();
        assert_eq!(m.disse(&dito), 1, "diz uma vez só");
    }
}

/// O cabo cai com a sequência rodando, e bem na ordem de armar: ela não fica à espera, e com a porta aberta de novo nada continua.
#[test]
fn o_cabo_cai() {
    let mut m = Mesa::testada(false);
    m.sequencia("corrente 1 2\nespera 50\n");
    roda(&mut m, |m| m.cabo.alvo(1) == 200);
    m.cabo.ao_ler.set(Defeito::Erro);
    m.anda(0.1);
    assert_eq!(m.disse("Sequência encerrada: o cabo caiu."), 1, "{}", m.registro());
    assert!(m.v().sobre.starts_with("Só para bancada"), "{}", m.v().sobre);
    m.cabo.ao_ler.set(Defeito::Nenhum);
    m.cabo.passa(2000);
    m.parada();

    // o PARAR que o cabo não levou sai assim que a porta abre
    let marca = m.cabo.quantas();
    m.abre();
    m.anda(0.5);
    assert!(m.cabo.vezes(q::PARAR, marca) > 0 && m.v().b_sequencia.liga);
    m.comanda_de_novo();
    m.confirma();
    let armadas = m.cabo.e("armadas");
    m.cabo.ao_escrever.set(Defeito::Erro);
    m.clica(Gesto::Arma);
    assert!(!m.cabo.aberta.get());
    m.cabo.ao_escrever.set(Defeito::Nenhum);
    m.anda(0.1);
    assert!(m.v().b_sequencia.liga && !m.sequencia_viva());
    m.abre();
    m.anda(3.0);
    assert_eq!(m.cabo.e("armadas"), armadas);
    m.parada();
}

/// O mesmo texto abre igual, seja qual for o programa que o salvou. O que não é texto em UTF-8, ou é grande demais, não entra.
#[test]
fn como_o_arquivo_foi_salvo() {
    let mut m = Mesa::nova(false);
    let passos = "corrente 1 1\nespera 1\n#";
    let cheio = format!("{passos}{}", " ".repeat(ARQUIVO_MAX as usize - passos.len()));
    let abrem = [
        ("windows.txt", "\u{feff}corrente 1 1\r\nespera 1\r\n".to_string()),
        ("antigo.txt", "corrente 1 1\respera 1\r".to_string()),
        ("cheio.txt", cheio.clone()),
    ];
    for (nome, texto) in abrem {
        m.escolhe_arquivo(Dialogo::Sequencia, m.pasta.escreve(nome, texto));
        assert_eq!(m.v().t_sequencia, format!("2 passos, até 1,0 mA pedidos, 1 s de espera: {nome}"));
        assert!(!m.efeitos.contains(&Efeito::Som));
        m.clica(Gesto::Pede(Dialogo::Sequencia));
    }
    let nao_abrem = [
        ("grande.txt", format!("{cheio} ").into_bytes(), "o arquivo é grande demais."),
        (
            "outro.txt",
            b"corrente 1 1 # posi\xE7\xE3o\n".to_vec(),
            "o texto não está em UTF-8. Salve de novo com essa codificação.",
        ),
    ];
    for (nome, texto, diz) in nao_abrem {
        m.escolhe_arquivo(Dialogo::Sequencia, m.pasta.escreve(nome, texto));
        assert_eq!(m.ultima(), format!("Não consegui ler {nome}: {diz}"));
        assert!(m.efeitos.contains(&Efeito::Som));
        assert_eq!(m.v().b_sequencia.texto, "Abrir sequência...");
    }
}

#[test]
fn com_a_sequencia_viva_o_resto_se_apaga() {
    let mut m = Mesa::testada(false);
    m.sequencia("corrente 1 2\nespera 50\n");
    m.confirma();
    m.clica(Gesto::Arma);
    let primeiro =
        |m: &Mesa| m.v().sobre.contains("esperando a placa armar") || m.v().sobre.contains("passo 1 de");
    let mut voltas = 0;
    while primeiro(&m) {
        m.volta();
        voltas += 1;
        assert!(m.sequencia_viva(), "{}", m.registro());
        let v = m.v();
        assert!(!v.b_sequencia.liga && !v.b_arma.liga && !v.b_testa.liga && !v.carga.liga && !v.b_chave.liga);
        assert!(voltas < 500);
    }
    m.para();
}

#[test]
fn sequencia_por_toque() {
    let mut m = Mesa::testada(false);
    let texto = "modo toque\ncanais 1 2\ninicio 2 0,5\nligado 5\nrepouso 1\nsubida 1\ndescida 1\nduracao 60\n\
        toque 1 2\nespera 1\ncorrente 1 2\nespera 9\n";
    m.sequencia(texto);
    assert!(m.v().toque.sim);
    let inicio = [Campo::Inicio(1), Campo::Inicio(2), Campo::Inicio(3)].map(|c| m.escrito(c).to_string());
    assert_eq!(inicio, ["0", "0,5", "0"]);
    roda(&mut m, |m| m.p.l.estado.is_some_and(|e| e.canais[0].pedida == 200));
    acabou(&mut m, "fim da sequência");
}

/// Arquivo corrigido depois de aberto mostra os valores novos e pede a confirmação de novo.
#[test]
fn a_sequencia_mudou_no_disco() {
    let mut m = Mesa::testada(false);
    let caminho = m.sequencia("corrente 1 2\ncorrente 1 4\nespera 2\n");
    assert!(m.v().t_sequencia.contains("3 passos, até 4,0 mA pedidos, 2 s"), "{}", m.v().t_sequencia);
    let n = m.cabo.e("armadas");
    #[track_caller]
    fn recusa(m: &mut Mesa, n: &str, aviso: &str) {
        m.confirma();
        m.clica(Gesto::Arma);
        m.anda(0.5);
        assert_eq!((m.cabo.e("armadas"), m.cabo.e("ilhas")), (n.to_string(), "0".into()));
        assert!(!m.sequencia_viva());
        assert!(m.ultima().contains(aviso), "{}", m.registro());
        let v = m.v();
        assert!(!v.b_arma.liga && !v.carga.sim && !v.garra.sim);
    }
    m.pasta.escreve("ensaio.txt", "corrente 1 1\nespera 2,5\n");
    recusa(&mut m, &n, "mudou depois de aberto");
    assert!(m.v().t_sequencia.contains("2 passos, até 1,0 mA pedidos, 2,5 s"), "{}", m.v().t_sequencia);
    m.pasta.escreve("ensaio.txt", "corente 1 2\n");
    recusa(&mut m, &n, "não conheço \"corente\"");
    std::fs::remove_file(&caminho).expect("o arquivo sai");
    recusa(&mut m, &n, "não consegui reler");
    assert!(m.v().t_sequencia.contains("até 1,0 mA"));

    // salvo de novo por outro programa, o texto é o mesmo
    m.pasta.escreve("ensaio.txt", "\u{feff}corrente 1 1\r\nespera 2,5\r\n");
    m.confirma();
    m.clica(Gesto::Arma);
    let mut maior = 0;
    m.espera(12.0, |m| {
        maior = maior.max(m.cabo.alvo(1));
        !m.sequencia_viva()
    });
    assert_eq!(maior, 100, "roda os valores que estão na tela");
    acabou(&mut m, "fim da sequência");
}

/// O resumo da sequência põe os números antes do nome do arquivo, que pode ser comprido. Sem porta aberta também se abre.
#[test]
fn o_resumo_da_sequencia() {
    let mut m = Mesa::nova(false);
    let passos: String = (2..=20).step_by(2).map(|k| format!("corrente 1 {k}\n")).collect();
    let texto = format!("duracao 300\n{passos}{}", "espera 110\n".repeat(2));
    let longo = format!("{}.txt", "M".repeat(60));
    let nomes = [
        ("a.txt", "a.txt"),
        // até 24 letras ele vai inteiro
        ("ensaio-do-canal-2-ab.txt", "ensaio-do-canal-2-ab.txt"),
        ("ensaio-do-canal-2-abc.txt", "ensaio-do-ca…l-2-abc.txt"),
        (&longo, "MMMMMMMMMMMM…MMMMMMM.txt"),
        ("um nome com muitos espaços no meio dele.txt", "um nome com …io dele.txt"),
    ];
    for (nome, visto) in nomes {
        m.escolhe_arquivo(Dialogo::Sequencia, m.pasta.escreve(nome, &texto));
        assert_eq!(m.v().t_sequencia, format!("12 passos, até 20,0 mA pedidos, 220 s de espera: {visto}"));
        assert_eq!(m.v().b_arma.texto, "Armar e rodar");
        assert_eq!(m.v().t_ensaio, "Os valores são os da sequência.");
        m.clica(Gesto::Pede(Dialogo::Sequencia));
        assert_eq!(m.v().t_sequencia, "Sem sequência: a corrente é ajustada à mão.");
        assert_eq!(m.v().b_arma.texto, "Armar");
    }
    // com erro, a sequência não entra, e o registro diz a linha
    m.escolhe_arquivo(Dialogo::Sequencia, m.pasta.escreve("errada.txt", "corrente 1 1\nespera x\n"));
    assert!(m.ultima().starts_with("errada.txt: Linha 2:"), "{}", m.ultima());
    assert!(m.efeitos.contains(&Efeito::Som));
    assert_eq!(m.v().t_sequencia, "Sem sequência: a corrente é ajustada à mão.");
}
