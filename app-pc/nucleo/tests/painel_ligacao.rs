//! A porta, o cabo e quem comanda: o que a tela diz da placa, e o Esc que fechou uma escolha.

mod comum;
mod painel_mesa;

use comum::{Defeito, Rumo};
use nucleo::ligacao::{Canal, Modo};
use nucleo::painel::{ARQUIVO_MAX, Dialogo, Efeito, Gesto, Vista};
use nucleo::quadro as q;
use nucleo::textos;
use painel_mesa::Mesa;

/// Aberta e só olhando.
fn olhando() -> Mesa {
    let mut m = Mesa::nova(false);
    m.abre();
    m.anda(0.6);
    m
}

/// A porta que sobra na lista pode ser de outro aparelho: só abre a que a pessoa escolheu.
#[test]
fn a_porta_nao_vem_escolhida() {
    fn nada(m: &mut Mesa) {
        let (n, marca) = (m.cabo.abertas.borrow().len(), m.cabo.quantas());
        m.clica(Gesto::AbreOuFecha);
        m.anda(0.2);
        assert!(!m.cabo.aberta.get());
        assert_eq!((m.cabo.abertas.borrow().len(), m.cabo.quantas()), (n, marca));
        assert!(m.ultima().contains("Escolha na lista"), "{}", m.registro());
    }
    let mut m = Mesa::nova(false);
    let portas = &m.v().portas;
    assert_eq!((portas.itens[0].as_str(), portas.escolhido), ("Escolha a porta do adaptador", 0));
    nada(&mut m);
    m.escolhe_porta("COM7");
    m.cabo.portas.borrow_mut().push("COM9".into());
    m.clica(Gesto::ListaPortas);
    let portas = &m.v().portas;
    assert_eq!(portas.itens, ["Escolha a porta do adaptador", "COM3", "COM7", "COM9"]);
    assert_eq!(portas.itens[portas.escolhido], "COM7", "a escolha da pessoa fica");
    m.clica(Gesto::AbreOuFecha);
    assert_eq!(*m.cabo.abertas.borrow(), ["COM7"]);
    m.anda(0.5);
    m.cabo.ao_ler.set(Defeito::Erro);
    m.anda(0.1);
    assert!(!m.cabo.aberta.get());
    m.cabo.ao_ler.set(Defeito::Nenhum);

    *m.cabo.portas.borrow_mut() = vec!["COM3".into()];
    m.clica(Gesto::ListaPortas);
    nada(&mut m);
    m.cabo.portas.borrow_mut().clear();
    m.clica(Gesto::ListaPortas);
    assert_eq!(m.v().portas.itens, ["Nenhuma porta: ligue o adaptador"]);
    nada(&mut m);
    *m.cabo.portas.borrow_mut() = vec!["COM3".into(), "COM7".into()];
    m.clica(Gesto::ListaPortas);
    nada(&mut m);
}

#[test]
fn a_porta_que_nao_abre() {
    let mut m = Mesa::nova(false);
    *m.cabo.nao_abre.borrow_mut() = Some("A porta COM7 está em uso.".into());
    m.escolhe_porta("COM7");
    m.clica(Gesto::AbreOuFecha);
    assert!(!m.cabo.aberta.get());
    assert_eq!(m.ultima(), "A porta COM7 está em uso.");
    assert!(m.efeitos.contains(&Efeito::Som));
    assert_eq!(m.v().b_porta.texto, "Abrir a porta");
    m.anda(0.5);

    *m.cabo.nao_abre.borrow_mut() = None;
    m.clica(Gesto::AbreOuFecha);
    assert_eq!(m.ultima(), "Porta COM7 aberta. Confira se é a do cabo da J5.");
    assert!(!m.efeitos.contains(&Efeito::Som), "só o que deu errado faz som");
    assert_eq!(m.v().b_porta.texto, "Fechar a porta");
}

#[test]
fn o_cabo_cai() {
    let mut m = Mesa::pulsa();
    m.cabo.ao_ler.set(Defeito::Erro);
    m.anda(0.1);
    assert!(m.v().parar.contains("Sem cabo"));
    assert!(m.registro().contains("botão de parada"));
    assert!(m.efeitos.contains(&Efeito::Som));
    m.cabo.passa(1700);
    m.parada();
    m.cabo.ao_ler.set(Defeito::Nenhum);
    m.anda(3.0);
    assert!(!m.cabo.aberta.get(), "a porta não se abre sozinha");
    m.parada();
    let marca = m.cabo.quantas();
    m.clica(Gesto::AbreOuFecha);
    m.anda(1.0);
    assert_eq!((m.p.l.modo, &m.v().t_quem[..]), (Modo::Olhando, "Só olhando."));
    assert_eq!(m.cabo.vezes(q::OLA, marca), 0, "o comando não volta sozinho");
}

#[test]
fn a_placa_calada_para_sozinha() {
    let mut m = Mesa::pulsa();
    m.cabo.corta.set(true);
    m.faz(Gesto::Parar);
    m.anda(1.2);
    assert!(m.v().parar.contains("NÃO CONFIRMADA"), "{}", m.v().parar);
    m.anda(1.0);
    m.parada();
}

/// Com o cabo mudo não dá para saber se há energia: a tela conta como se houvesse, até este PC perder o comando.
#[test]
fn sem_noticia_pode_haver_energia() {
    let mut m = Mesa::pulsa();
    m.cabo.corta.set(true);
    m.espera(1.5, |m| m.p.l.estado.is_none());
    assert_eq!(m.p.l.modo, Modo::Comando);
    let v = m.v();
    assert_eq!(v.fase.texto, "SEM NOTÍCIA DA PLACA");
    assert!(v.parar.contains("use o botão da placa"), "{}", v.parar);
    assert!(m.p.energia() && v.por_cima);
    assert!(!v.b_porta.liga && !v.b_sequencia.liga && !v.b_programa.liga && !v.campos[0].liga);
    m.sem_valores();
    m.espera(1.5, |m| m.p.l.modo == Modo::Olhando);
    assert!(!m.p.energia() && !m.v().por_cima);
    m.parada();
}

/// Com um PARAR ainda sem confirmação nada se abre e nada se edita, mesmo que a última notícia seja de placa parada: ela pode estar ligada por outro.
#[test]
fn com_a_parada_por_confirmar_nada_se_abre() {
    let mut m = olhando();
    m.cabo.corta.set(true);
    m.faz(Gesto::Parar);
    m.anda(0.1);
    let edita = |v: &Vista| {
        let campos = v.campos.iter().chain(&v.inicio).any(|c| c.liga);
        campos || v.inclui.iter().chain([&v.toque]).any(|m| m.liga)
    };
    let abre = |v: &Vista| v.b_chave.liga || v.b_sequencia.liga || v.b_programa.liga;
    assert!(m.p.l.parada.is_some() && !m.p.energia());
    assert!(!edita(m.v()) && !abre(m.v()) && !m.v().b_porta.liga);
    m.espera(1.5, |m| m.v().parar.contains("NÃO CONFIRMADA"));
    assert!(m.v().b_porta.liga, "a pessoa ainda pode fechar a porta");
    assert!(!edita(m.v()) && !abre(m.v()));
    m.cabo.corta.set(false);
    m.espera(1.0, |m| edita(m.v()) && abre(m.v()));
}

/// Confirmada a parada, os valores na tela ainda são de antes: continua "Parando...", sem "+" nem "−", até chegar um ESTADO.
#[test]
fn parando_ate_o_estado_novo() {
    let mut m = Mesa::pulsa();
    let ultimo = |m: &Mesa| m.cabo.ultima(q::ESTADO).map(|x| x.ms);
    let de = ultimo(&m);
    m.espera(0.5, |m| ultimo(m) != de);
    m.faz(Gesto::Parar);
    m.espera(0.1, |m| m.p.l.parada.is_none());
    assert!(m.p.l.velho());
    let v = m.v();
    assert_eq!(v.parar, "Parando...");
    let c = &v.canais[0];
    assert!(!c.zera && !c.menos && !c.mais && !c.barra.pode);
    m.anda(0.3);
    assert!(m.v().parar.contains("PARAR TUDO"));
    assert!(!m.v().fase.texto.contains("PULSOS"));
    m.parada();
}

/// Só olhando a tela não sabe se um canal descansa ou ainda vai começar: com corrente guardada, não diz corrente em zero nem que ninguém contrai.
#[test]
fn o_titulo_so_olhando() {
    let mut m = olhando();
    let guardada = |falta_s| Canal { pedida: 1300, saude: true, falta_s, ..Canal::default() };
    let contrai = Canal { ligado: true, saude: true, puxa: true, falta_s: 8, ..Canal::default() };
    let espera = Canal { saude: true, falta_s: 8, ..Canal::default() };
    let casos = [
        (guardada(13), contrai, "COM PULSOS"),
        (guardada(0), contrai, "LIGADA, corrente em zero"),
        (guardada(0), espera, "LIGADA, nenhum canal contraindo"),
    ];
    for (a, b, quer) in casos {
        m.finge(move |x| {
            x.fase(5);
            x.por_toque();
            x.canal(1, a);
            x.canal(2, b);
        });
        m.anda(0.5);
        assert_eq!(m.v().fase.texto, quer);
    }
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.anda(0.5);
    m.clica(Gesto::AbreOuFecha);
    m.anda(0.1);
}

/// Cada motivo de parada, com quem comanda e o que fazer.
#[test]
fn por_que_a_placa_parou() {
    let mut m = olhando();
    let motivos = (0..=9).chain(20..=29).chain(41..=55u8);
    for n in motivos {
        for quem in 0..3u8 {
            m.finge(move |x| {
                x.fase(if n >= 20 { 7 } else { 1 });
                x.motivo(n, 1);
                x.quem(quem);
            });
            m.anda(0.3);
            let sobre = &m.v().sobre;
            let partes = [
                textos::QUEM[usize::from(quem)],
                &textos::motivo(n, 1, false),
                textos::o_que_fazer(n, false),
            ];
            for parte in partes {
                assert!(sobre.contains(parte), "{n}, {quem}: {sobre}");
            }
            assert!(!sobre.contains("  ") && !sobre.contains('\n'), "{sobre}");
            let falha = n >= 20;
            assert_eq!(m.v().fase.texto == "FALHA", falha, "{n}");
        }
    }
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.clica(Gesto::AbreOuFecha);
}

#[test]
fn falha_com_a_placa_parada() {
    let mut m = Mesa::testada(false);
    m.cabo.diz(&["defeito q1_curto 1", "defeito q2_curto 1", "defeito q3_curto 1"]);
    m.espera(3.0, |m| m.fase() == Some(7));
    assert!(m.registro().contains("FALHA."), "{}", m.registro());
}

/// Reconhecida a falha, a placa volta ao começo: pede para esperar e para fazer o teste de partida de novo.
#[test]
fn reconhecer_a_falha() {
    let mut m = Mesa::pulsa();
    m.cabo.diz(&["defeito apaga_saude 1 1"]);
    m.espera(1.0, |m| m.fase() == Some(7));
    assert!(m.registro().contains("FALHA."), "{}", m.registro());
    m.clica(Gesto::Reconhece);
    m.espera(15.0, |m| m.v().t_dica.starts_with("Falta o teste de partida."));
    let v = m.v();
    assert!(v.vazias.liga && !v.carga.liga && !v.b_reconhece.liga);
    m.parada();
}

/// A chave vem de um arquivo, e a tela mostra o nome dele. O arquivo que não serve deixa valendo a chave que já estava.
#[test]
fn a_chave_vem_de_um_arquivo() {
    let mut m = olhando();
    assert_eq!(m.v().t_chave, "Sem chave: dá para olhar e parar.");
    // como o Bloco de Notas salva
    let texto = format!("\u{feff}{}\r\n", m.cabo.chave());
    m.escolhe_arquivo(Dialogo::Chave, m.pasta.escreve("chave-da-bancada.txt", texto));
    let lida = "Chave lida. Ela fica só na memória deste programa, até fechar a janela.";
    assert_eq!((&m.v().t_chave[..], m.ultima()), ("chave-da-bancada.txt", lida));
    assert!(!m.efeitos.contains(&Efeito::Som) && m.v().b_comanda.liga);

    let casos = [
        ("outra.txt", b"canais 1\n".to_vec(), "Este arquivo não tem uma chave de aparelho (FES1:...)."),
        (
            "foto.txt",
            vec![0xFF, 0xD8],
            "Não consegui ler foto.txt: o texto não está em UTF-8. Salve de novo com essa codificação.",
        ),
        (
            "grande.txt",
            vec![b' '; ARQUIVO_MAX as usize + 1],
            "Não consegui ler grande.txt: o arquivo é grande demais.",
        ),
    ];
    for (nome, texto, diz) in casos {
        m.escolhe_arquivo(Dialogo::Chave, m.pasta.escreve(nome, texto));
        assert_eq!((&m.v().t_chave[..], m.ultima()), ("chave-da-bancada.txt", diz));
        assert!(m.efeitos.contains(&Efeito::Som) && m.v().b_comanda.liga);
    }
    m.escolhe_arquivo(Dialogo::Chave, m.pasta.caminho().join("sumiu.txt"));
    assert!(m.ultima().starts_with("Não consegui ler sumiu.txt: "), "{}", m.ultima());
    assert_eq!(m.disse(&m.cabo.chave()), 0, "a chave não vai para o registro");

    m.clica(Gesto::Comanda);
    m.pareia();
}

#[test]
fn a_chave_de_outra_placa() {
    let mut m = olhando();
    let outra = format!("FES1:{}", "B".repeat(32));
    m.p.usa_chave(&outra, "chave-teste.txt").expect("a chave tem o formato certo");
    m.anda(0.6);
    assert_eq!(m.v().fase.texto, "OUTRA PLACA");
    assert!(!m.v().b_comanda.liga);
    m.finge(|x| x.fase(5));
    m.anda(0.3);
    assert_eq!(m.v().fase.texto, "OUTRA PLACA, COM ENERGIA");
    assert!(m.v().sobre.contains("PARAR TUDO vale para ela."));
}

/// Com o celular no comando e a placa ainda parada, não se abre arquivo: ele pode ligar a qualquer hora.
#[test]
fn o_celular_no_comando() {
    let mut m = olhando();
    assert!(m.v().b_chave.liga && m.v().b_sequencia.liga);
    m.finge(|x| x.quem(1));
    m.anda(0.3);
    assert!(!m.v().b_chave.liga && !m.v().b_sequencia.liga && !m.v().b_programa.liga);
    // com a porta fechada já não importa quem comandava
    m.clica(Gesto::AbreOuFecha);
    assert!(m.v().b_chave.liga && m.v().b_sequencia.liga && m.v().b_programa.liga);
}

/// O pedido de comando que a placa ainda não aceitou: o mesmo botão desiste dele, e nada mais é pedido.
#[test]
fn desistir_do_comando() {
    let mut m = olhando();
    m.p.usa_chave(&m.cabo.chave(), "chave-teste.txt").expect("a chave da placa serve");
    m.anda(0.1);
    let botao = |m: &Mesa| (m.v().b_comanda.texto.clone(), m.v().t_quem.clone());
    assert_eq!(botao(&m), ("Comandar por este PC".into(), "Só olhando.".into()));
    m.clica(Gesto::Comanda);
    m.anda(1.5);
    assert_eq!(botao(&m), ("Desistir".into(), "Pedindo o comando...".into()));
    assert!(m.v().t_recusa.contains("PAREAR"));
    m.clica(Gesto::Comanda);
    m.espera(2.0, |m| m.v().b_comanda.liga);
    let marca = m.cabo.quantas();
    assert_eq!(botao(&m), ("Comandar por este PC".into(), "Só olhando.".into()));
    assert_eq!(m.v().t_recusa, "");
    m.anda(3.0);
    assert_eq!(m.cabo.vezes(q::OLA, marca), 0, "não pede de novo sozinho");
    assert_eq!(m.p.l.modo, Modo::Olhando);

    // fechar a porta também desiste
    m.clica(Gesto::Comanda);
    m.anda(0.5);
    m.clica(Gesto::AbreOuFecha);
    assert_eq!(botao(&m), ("Comandar por este PC".into(), String::new()));
    let marca = m.cabo.quantas();
    m.clica(Gesto::AbreOuFecha);
    m.anda(1.0);
    assert_eq!(botao(&m), ("Comandar por este PC".into(), "Só olhando.".into()));
    assert_eq!(m.cabo.vezes(q::OLA, marca), 0);
}

/// O celular liga a placa com a escolha de arquivo aberta: ela se fecha, e o que a pessoa escolheu nessa hora não vale.
#[test]
fn a_escolha_de_arquivo_com_energia() {
    let mut m = olhando();
    let chave = m.pasta.escreve("chave.txt", m.cabo.chave());
    m.clica(Gesto::Pede(Dialogo::Chave));
    assert_eq!(m.efeitos, [Efeito::Abre(Dialogo::Chave)]);
    // a escolha fica na frente desta janela
    m.faz(Gesto::Frente(false));
    assert_eq!(m.v().nota, "", "sem energia não há o que parar");
    let antes = m.v().t_chave.clone();
    m.finge(|x| x.fase(5));
    m.espera(2.0, |m| m.efeitos.contains(&Efeito::FechaDialogo));
    let nota = "Há uma escolha aberta por cima desta janela: para parar, use o botão da placa.";
    assert_eq!(m.v().nota, nota);
    m.faz(Gesto::Frente(true));
    assert_eq!(m.v().nota, "");
    m.faz(Gesto::Arquivo(Some(chave)));
    assert_eq!((m.p.dialogo(), m.v().t_chave.clone()), (None, antes));
    m.anda(0.3);
    assert!(!m.v().b_chave.liga && !m.v().b_sequencia.liga);
    m.faz(Gesto::Parar);
    assert!(m.cabo.tipos(0).contains(&q::PARAR), "o PARAR TUDO volta a valer");
}

/// O registro diz, com um som, e dá para tentar de novo.
#[test]
fn a_escolha_de_arquivo_que_nao_abriu() {
    let mut m = olhando();
    m.clica(Gesto::Pede(Dialogo::Chave));
    m.faz(Gesto::NaoAbriu);
    assert_eq!(m.ultima(), "Não consegui abrir a escolha de arquivo. Tente de novo.");
    assert_eq!((&m.efeitos[..], m.p.dialogo()), (&[Efeito::Som][..], None));
    m.clica(Gesto::Pede(Dialogo::Chave));
    assert_eq!(m.efeitos, [Efeito::Abre(Dialogo::Chave)]);
}

/// O Esc que desistiu do arquivo ainda está embaixo quando a janela volta: não é um PARAR TUDO. O aperto seguinte é.
#[test]
fn o_esc_que_fechou_a_escolha() {
    let mut m = olhando();
    let desiste = |m: &mut Mesa| {
        m.clica(Gesto::Pede(Dialogo::Chave));
        m.esc = true;
        m.faz(Gesto::Arquivo(None));
    };
    let parou = |m: &Mesa, marca: usize| m.cabo.tipos(marca).contains(&q::PARAR);
    let marca = m.cabo.quantas();
    desiste(&mut m);
    m.anda(0.2);
    assert!(!parou(&m, marca));
    m.esc = false;
    m.anda(0.04);
    m.esc = true;
    m.anda(0.04);
    assert!(parou(&m, marca), "o aperto seguinte para");

    // apertado com outra janela na frente, chega aqui já como repetição: este aperto ninguém tratou
    m.esc = false;
    m.anda(1.0);
    let marca = m.cabo.quantas();
    m.faz(Gesto::Esc { repetida: true });
    assert!(parou(&m, marca));

    // segurado: o Windows repete a tecla para a janela
    m.esc = false;
    m.anda(1.0);
    desiste(&mut m);
    let marca = m.cabo.quantas();
    for _ in 0..12 {
        m.faz(Gesto::Esc { repetida: true });
        m.anda(0.04);
    }
    assert!(!parou(&m, marca));
    m.finge(|x| x.fase(5));
    m.anda(0.4);
    assert!(m.p.energia());
    assert!(!parou(&m, marca));
    m.faz(Gesto::Esc { repetida: true });
    assert!(parou(&m, marca), "com energia, até a repetição para");
}
