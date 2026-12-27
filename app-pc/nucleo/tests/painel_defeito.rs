//! Um erro dentro do programa: ele manda parar uma vez, se cala, mostra o defeito e deixa só o PARAR TUDO.

mod comum;
mod painel_mesa;

use comum::{Defeito, Rumo};
use nucleo::painel::{Ajuste, Barra, Campo, Dialogo, Efeito, Gesto, Meios, Painel, Vista, VistaSinal};
use nucleo::porta::{Fonte, Porta};
use nucleo::quadro as q;
use painel_mesa::{Mesa, TITULO, leitor_apagado, todos_os_gestos};

const X: Gesto = Gesto::Fecha { veto: true };

/// Tudo o que mexe na placa ou nos perfis está apagado. O que se escreve no ensaio continua como estava, e não serve para nada.
fn apagado(v: &Vista) -> bool {
    let botoes = [&v.b_porta, &v.b_chave, &v.b_comanda, &v.b_programa, &v.b_sequencia, &v.b_testa, &v.b_arma];
    let mais = [&v.b_inicia, &v.b_reconhece, &v.b_todos, &v.b_solta];
    let caixas = [&v.vazias, &v.carga, &v.garra];
    let canais = v.canais.iter().any(|c| c.zera || c.menos || c.mais || c.barra.pode);
    !botoes.iter().chain(&mais).any(|b| b.liga)
        && !caixas.into_iter().any(|m| m.liga)
        && !v.portas.liga
        && !canais
        && !v.b_toque.iter().any(|b| b.liga)
        && v.leitor.as_ref().is_none_or(leitor_apagado)
}

/// O defeito está na tela, calou tudo, e a placa parou.
#[track_caller]
fn calou(m: &mut Mesa, marca: usize) {
    assert!(m.p.defeito());
    let v = m.v();
    assert_eq!(v.parar, "DEFEITO: aperte o botão de parada da placa");
    assert_eq!(v.fase.texto, "DEFEITO NESTE PROGRAMA");
    assert_eq!(v.nota, "");
    assert!(apagado(v), "{v:#?}");
    m.sem_valores();
    assert!(m.registro().contains("DEFEITO NESTE PROGRAMA. Aperte o botão de parada da placa"));
    let tipos = m.cabo.tipos(marca);
    let paradas = tipos.iter().filter(|&&t| t == q::PARAR).count();
    assert_eq!((paradas, tipos.last()), (1, Some(&q::PARAR)), "manda parar uma vez e se cala: {tipos:?}");
    let depois = m.cabo.quantas();
    m.anda(2.0);
    assert_eq!(m.cabo.quantas(), depois, "nada mais sai deste programa");
    m.parada();
}

/// A porta quebra ao ler, ao escrever, ou o calendário quebra: a pessoa vê o defeito, a placa para, e o PARAR TUDO continua valendo.
#[test]
fn a_porta_que_entra_em_panico() {
    // cada um quebra numa coisa que a tela faz sozinha ou a pedido
    type Quebra = fn(&mut Mesa);
    let casos: [(&str, Quebra); 4] = [
        ("a porta quebrou ao ler", |m| m.cabo.ao_ler.set(Defeito::Panico)),
        ("a porta quebrou ao escrever", |m| m.cabo.ao_escrever.set(Defeito::Panico)),
        ("o calendário quebrou", |m| {
            // dentro de um gesto, na hora de escrever no registro
            m.leva(1, 3000);
            m.quebra_calendario.set(true);
            m.faz(Gesto::Frente(false));
        }),
        ("erro de teste", |m| {
            // de fora, com outra janela na frente
            m.faz(Gesto::Frente(false));
            assert!(m.v().nota.starts_with("Esc não vale agora"));
            m.p.quebrou("erro de teste");
        }),
    ];
    for (erro, quebra) in casos {
        let mut m = Mesa::pulsa();
        m.efeitos.clear();
        let marca = m.cabo.quantas();
        quebra(&mut m);
        m.espera(1.0, |m| m.p.defeito());
        let pediu = [Efeito::FocoNoParar, Efeito::Som].map(|e| m.efeitos.contains(&e));
        assert_eq!(pediu, [true; 2], "{erro}");
        let dito = |m: &Mesa| ["DEFEITO NESTE PROGRAMA", erro, "outro erro"].map(|t| m.disse(t));
        assert_eq!(dito(&m), [1, 1, 0], "{}", m.registro());
        if erro.ends_with("ao escrever") {
            // nem o PARAR saiu: a placa para sozinha, sem ouvir este PC
            m.cabo.ao_escrever.set(Defeito::Nenhum);
            assert!(m.cabo.tipos(marca).is_empty());
            m.cabo.passa(2000);
            m.parada();
            assert!(apagado(m.v()));
        } else {
            m.cabo.ao_ler.set(Defeito::Nenhum);
            m.quebra_calendario.set(false);
            calou(&mut m, marca);
        }
        // o PARAR TUDO ainda manda parar, e o aviso não some
        let marca = m.cabo.quantas();
        m.faz(Gesto::Parar);
        assert_eq!(m.cabo.tipos(marca), [q::PARAR], "{erro}");
        assert_eq!(m.v().parar, "DEFEITO: aperte o botão de parada da placa");
        assert!(!m.v().fase.texto.contains("PULSOS"));
        m.anda(0.5);
        // outro erro depois do primeiro não muda nada
        m.p.quebrou("outro erro");
        assert_eq!((m.cabo.quantas(), dito(&m)), (marca + 1, [1, 1, 0]), "{}", m.registro());
        assert!(m.faz(X), "com defeito o X fecha na hora");
    }
}

/// Um gesto que dá erro também é contido.
#[test]
fn um_panico_dentro_do_gesto() {
    let mut m = Mesa::pulsa();
    m.cabo.ao_escrever.set(Defeito::Panico);
    m.clica(Gesto::Corrente(1, Ajuste::Menos));
    assert!(m.p.defeito());
    assert!(apagado(m.v()));
    m.cabo.ao_escrever.set(Defeito::Nenhum);
    m.cabo.passa(2000);
    m.parada();
}

/// Com a alça na mão: ela sai da mão, e nem movimento nem outro aperto fazem nada.
#[test]
fn no_meio_do_arrasto() {
    let mut m = Mesa::pronta(false, &[]);
    m.leva(1, 3000);
    m.anda(0.5);
    let marca = m.cabo.quantas();
    m.p.quebrou("erro de teste");
    assert_eq!(m.canal(1).barra, Barra::default());
    calou(&mut m, marca);
    assert!(!m.faz(Gesto::Leva(1, 3500)));
    assert!(!m.faz(Gesto::Pega(1)));
    assert!(!m.faz(Gesto::Leva(1, 900)));
}

/// Um erro na leitura do músculo cala o programa como qualquer outro: aprendendo, escutando e no fim de um aprendizado.
#[test]
fn na_leitura_do_musculo() {
    for quando in ["aprendendo", "escutando", "no fim"] {
        let mut m = Mesa::t3(&[":1"], &[(Campo::Duracao, "300")]);
        if quando == "escutando" {
            m.arma_e_inicia();
            m.anda(0.3);
            m.clica(Gesto::PeloEsforco(true));
        } else {
            m.arma();
        }
        m.cabo.diz(&["obedece 1 90"]);
        m.clica(if quando == "escutando" {
            Gesto::Contrai(nucleo::painel::Toque::Movimento(0))
        } else {
            Gesto::Aprende(0)
        });
        m.anda(2.0);
        let marca = m.cabo.quantas();
        if quando == "no fim" {
            // o ponto novo leva a hora: ela quebra quando a placa conta que aprendeu
            let quebra = m.quebra_calendario.clone();
            m.cabo.filtra_volta(move |x| {
                if x.tipo == q::LEITURA && x.dados[1] == nucleo::ligacao::APRENDEU {
                    quebra.set(true);
                }
                Rumo::Passa
            });
            m.espera(40.0, |m| m.p.defeito());
        } else {
            m.cabo.ao_ler.set(Defeito::Panico);
            m.volta();
            m.cabo.ao_ler.set(Defeito::Nenhum);
        }
        m.quebra_calendario.set(false);
        let l = m.leitor();
        assert_eq!(
            (l.ordem.texto.as_str(), l.recado.texto.as_str(), l.sinal),
            ("", "", VistaSinal::default())
        );
        calou(&mut m, marca);
        assert_eq!(m.cabo.leitor("fase"), 0);
    }
}

/// Calado, seja qual for o gesto e onde o defeito tenha pego: só o PARAR TUDO, o Esc e o X ainda mandam alguma coisa, e o que mandam é parar.
#[test]
fn depois_dele_so_sai_parar() {
    let com_a_barra = || {
        let mut m = Mesa::pronta(false, &[]);
        m.leva(1, 3000);
        m.anda(0.5);
        m
    };
    let com_a_escuta = || {
        let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
        m.clica(Gesto::PeloEsforco(true));
        m.contrai(0);
        m.anda(1.0);
        m
    };
    let com_a_sequencia = || {
        let mut m = Mesa::testada(false);
        m.sequencia("corrente 1 2\nespera 50\n");
        m.confirma();
        m.clica(Gesto::Arma);
        m.anda(1.0);
        m
    };
    let armada = || {
        let mut m = Mesa::testada(false);
        m.arma();
        m
    };
    let parada = || Mesa::testada(true);
    let casos: [(&str, &dyn Fn() -> Mesa); 5] = [
        ("com a barra na mão", &com_a_barra),
        ("com a escuta aberta", &com_a_escuta),
        ("com a sequência", &com_a_sequencia),
        ("armada", &armada),
        ("parada", &parada),
    ];
    for (onde, monta) in casos {
        for ao_escrever in [false, true] {
            let mut m = monta();
            if ao_escrever {
                // nem o PARAR do defeito sai
                m.cabo.ao_escrever.set(Defeito::Panico);
                m.espera(1.0, |m| m.p.defeito());
                m.cabo.ao_escrever.set(Defeito::Nenhum);
            } else {
                m.p.quebrou("erro de teste");
            }
            for g in todos_os_gestos() {
                let marca = m.cabo.quantas();
                let para = matches!(g, Gesto::Parar | Gesto::Esc { .. });
                m.faz(g.clone());
                m.volta();
                let tipos = m.cabo.tipos(marca);
                assert!(tipos.iter().all(|&t| para && t == q::PARAR), "{onde}, {g:?}: {tipos:?}");
                assert!(m.p.defeito() && apagado(m.v()), "{onde}, {g:?}");
            }
            m.cabo.passa(2000);
            m.parada();
            assert!(m.faz(X), "{onde}: o X fecha");
        }
    }
}

/// O que a pessoa ainda escreve e marca no ensaio continua aparecendo, como em qualquer campo de texto, e não vai para lugar nenhum.
#[test]
fn o_que_se_escreve_depois_dele() {
    let mut m = Mesa::testada(true);
    m.clica(Gesto::NovoPerfil);
    m.clica(Gesto::NomePerfil("Pessoa A".into()));
    m.p.quebrou("erro de teste");
    let marca = m.cabo.quantas();
    m.digita(&[(Campo::Frequencia, "41"), (Campo::Descida, "x"), (Campo::Inicio(3), "0,5")]);
    m.clica(Gesto::Inclui(2, true));
    m.clica(Gesto::PorToque(true));
    let visto = [Campo::Frequencia, Campo::Descida, Campo::Inicio(3)].map(|c| m.escrito(c));
    assert_eq!(visto, ["41", "x", "0,5"]);
    assert_eq!(m.ensaio().1, [true, true, false, true]);
    assert_eq!(m.cabo.quantas(), marca);
    assert!(apagado(m.v()));
    let l = m.leitor();
    assert_eq!((l.nomeando, l.nome.texto.as_str()), (true, "Pessoa A"));
    m.faz(Gesto::Parar);
    let l = m.leitor();
    assert_eq!((l.nomeando, l.nome.texto.as_str()), (false, ""), "o PARAR TUDO desiste do nome");
}

/// Portas que quebram ao se fechar.
struct Emperrada(Box<dyn Fonte>);
struct PortaEmperrada(Box<dyn Porta>);

impl Fonte for Emperrada {
    fn portas(&self) -> Vec<String> {
        self.0.portas()
    }
    fn abre(&self, nome: &str) -> Result<Box<dyn Porta>, String> {
        let porta = self.0.abre(nome)?;
        Ok(Box::new(PortaEmperrada(porta)))
    }
}
impl Porta for PortaEmperrada {
    fn le(&mut self) -> Result<Vec<u8>, String> {
        self.0.le()
    }
    fn escreve(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.escreve(b)
    }
}
impl Drop for PortaEmperrada {
    fn drop(&mut self) {
        panic!("a porta quebrou ao fechar, porque o teste mandou");
    }
}

/// Mesmo assim a porta fica fechada, e a janela não fica presa: o X fecha na primeira vez.
#[test]
fn a_porta_que_quebra_ao_fechar() {
    let aberta = || {
        let mut m = Mesa::nova(false);
        let meios = m.cabo.meios(m.pasta.caminho());
        let fonte = Box::new(Emperrada(meios.fonte));
        m.p = Painel::novo(Meios { fonte, ..meios }, TITULO);
        m.abre();
        m.anda(0.6);
        m
    };
    let mut m = aberta();
    m.clica(Gesto::AbreOuFecha);
    assert!(m.p.defeito() && !m.cabo.aberta.get());
    assert!(m.faz(X));

    let mut m = aberta();
    assert!(m.faz(X) && m.p.defeito());
}

/// Quem ainda tem a escolha de arquivo aberta quando o defeito chega não traz nada de volta.
#[test]
fn com_uma_escolha_aberta() {
    let mut m = Mesa::testada(false);
    m.clica(Gesto::Pede(Dialogo::Sequencia));
    let caminho = m.pasta.escreve("ensaio.txt", "duracao 90\ncorrente 1 1\nespera 1\n");
    m.p.quebrou("erro de teste");
    let antes = (m.p.registro().len(), m.ensaio());
    m.faz(Gesto::Arquivo(Some(caminho)));
    assert_eq!((m.p.registro().len(), m.ensaio()), antes);
    assert!(m.v().t_sequencia.starts_with("Sem sequência"), "{}", m.v().t_sequencia);
    assert!(m.p.defeito() && apagado(m.v()));
}
