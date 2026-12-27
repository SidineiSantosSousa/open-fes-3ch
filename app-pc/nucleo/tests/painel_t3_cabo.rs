//! A leitura do músculo quando algo a interrompe: a parada, o cabo, uma notícia que não chega, outra placa no lugar.

mod comum;
mod painel_mesa;

use comum::{Defeito, Rumo};
use nucleo::ligacao::Modo;
use nucleo::painel::{Ajuste, Campo, Gesto, Toque, VistaSinal};
use nucleo::quadro as q;
use nucleo::textos;
use painel_mesa::Mesa;

const SEM_CANCELAR: &str = "Sem notícia da placa, não deu para só cancelar. Mandei parar tudo.";

/// Marca o esforço, clica no movimento 0 e espera a placa pedir a força.
#[track_caller]
fn escuta(m: &mut Mesa) {
    assert!(!m.leitor().esforco.sim, "desmarcada a cada sessão");
    m.clica(Gesto::PeloEsforco(true));
    m.contrai(0);
    m.anda(2.6);
    assert_eq!(m.lendo(), 3);
}

fn sem_noticia(m: &Mesa) -> bool {
    m.p.l.estado.is_none()
}

/// Parada, falha, fim do ensaio, queda, comando largado: o modo volta a ser por toque, a escuta aberta some, e nada recomeça na sessão seguinte.
#[test]
fn o_modo_volta_ao_toque() {
    #[track_caller]
    fn abre(m: &mut Mesa) {
        if m.fase() != Some(5) {
            m.arma_e_inicia();
            m.anda(0.3);
        }
        escuta(m);
    }
    #[track_caller]
    fn acabou(m: &mut Mesa, quem: &str) {
        let l = m.leitor();
        assert!(!l.esforco.sim && !l.esforco.liga, "{quem}");
        assert_eq!((m.pedido(), m.lendo()), (false, 0), "{quem}");
        m.cabo.diz(&["forca 1 120"]);
        m.anda(5.0);
        m.parada();
        m.cabo.diz(&["forca 1 0"]);
    }
    let mut m = Mesa::t3_em_sessao(&[":1"], &[(Campo::Duracao, "20")]);
    abre(&mut m);
    m.para();
    acabou(&mut m, "parada");

    abre(&mut m);
    m.cabo.diz(&["parada 1"]);
    m.anda(0.3);
    m.cabo.diz(&["parada 0"]);
    acabou(&mut m, "botão da placa");

    abre(&mut m);
    m.espera(25.0, |m| m.fase() == Some(1));
    acabou(&mut m, "fim do ensaio");

    abre(&mut m);
    m.cabo.corta.set(true);
    m.anda(1.2);
    assert!(m.leitor().esforco.sim, "notícia atrasada, mesma sessão");
    m.anda(1.0);
    m.cabo.corta.set(false);
    m.anda(0.5);
    assert_eq!(m.p.l.modo, Modo::Olhando);
    acabou(&mut m, "queda");

    m.comanda_de_novo();
    abre(&mut m);
    m.clica(Gesto::Comanda);
    m.anda(0.5);
    acabou(&mut m, "comando largado");

    m.comanda_de_novo();
    abre(&mut m);
    m.cabo.diz(&["defeito apaga_saude 1 1"]);
    m.espera(1.0, |m| m.fase() == Some(7));
    acabou(&mut m, "falha");
    m.nada_da_pessoa();
}

/// Pouco mais de 1 s sem ouvir a placa, que continua ouvindo este PC: a escuta é a mesma, e a tela volta a mostrar. O modo não troca sozinho: o clique seguinte continua esperando a força.
#[test]
fn a_noticia_atrasada() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    m.clica(Gesto::PeloEsforco(true));
    m.contrai(0);
    m.anda(1.7);
    m.cabo.filtra_volta(|_| Rumo::Some);
    m.espera(1.2, sem_noticia);
    let botao = |m: &Mesa| m.v().b_toque[0].texto.clone();
    let visto = (m.ordem(), &m.leitor().t_sinal[..], &m.v().fase.texto[..], &botao(&m)[..]);
    assert_eq!(visto, ("Espere", "", "SEM NOTÍCIA DA PLACA", "Espere"));
    assert!(m.leitor().esforco.sim);
    m.cabo.filtra_volta(|_| Rumo::Passa);
    m.espera(0.3, |m| !sem_noticia(m));
    m.anda(0.2);
    assert_eq!((m.p.l.modo, m.leitor().esforco.sim, &botao(&m)[..]), (Modo::Comando, true, "Faça força"));
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| !m.pedido());
    assert!(m.recado().contains("Esforço percebido"), "{}", m.recado());
    m.para();
    m.nada_da_pessoa();
}

/// Mais de 1 s sem ouvir a placa, que ainda escuta: não dá para saber se um cancelamento chegaria. Desmarcar o modo, ou clicar outra vez no botão, para tudo, e com a notícia de volta a força não contrai nada.
#[test]
fn cancelar_sem_noticia() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    let n = m.cabo.pulsos();
    for fecha in [Gesto::PeloEsforco(false), Gesto::Contrai(Toque::Movimento(0))] {
        if m.fase() != Some(5) {
            m.arma_e_inicia();
            m.anda(0.3);
        }
        escuta(&mut m);
        m.cabo.filtra_volta(|_| Rumo::Some);
        m.espera(1.2, sem_noticia);
        assert_eq!(m.lendo(), 3, "a placa continua escutando");
        let marca = m.cabo.quantas();
        m.clica(fecha);
        assert!(m.cabo.tipos(marca).contains(&q::PARAR));
        assert_eq!(m.ultima(), SEM_CANCELAR);
        m.anda(0.1);
        m.cabo.filtra_volta(|_| Rumo::Passa);
        m.cabo.diz(&["forca 1 120"]);
        m.anda(5.0);
        m.parada();
        let visto = (m.cabo.pulsos(), m.lendo(), m.leitor().esforco.sim, m.p.l.modo);
        assert_eq!(visto, (n, 0, false, Modo::Comando));
        m.cabo.diz(&["forca 1 0"]);
    }
    m.nada_da_pessoa();
}

/// A placa diz que está lendo, e esta tela não sabe de leitura nenhuma: "Soltar" fica aceso, e fecha.
#[test]
fn soltar_o_que_a_tela_perdeu() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    escuta(&mut m);
    m.p.l.pedido = None;
    m.anda(0.3);
    let visto = (m.lendo(), &m.v().fase.texto[..], m.v().b_solta.liga);
    assert_eq!(visto, (3, "LIGADA, lendo o músculo", true));
    m.solta();
    m.anda(0.4);
    assert_eq!((m.lendo(), m.v().b_solta.liga), (0, false));
    m.para();
}

/// O cabo cai com a escuta aberta: a placa para sozinha, a caixa sai, e com a porta aberta de novo nada volta.
#[test]
fn o_cabo_cai_com_a_escuta_aberta() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    escuta(&mut m);
    m.cabo.ao_ler.set(Defeito::Erro);
    m.anda(0.1);
    assert!(m.v().parar.contains("Sem cabo") && m.v().leitor.is_none());
    m.cabo.ao_ler.set(Defeito::Nenhum);
    m.abre();
    m.anda(0.4);
    assert!(m.p.energia() && m.v().leitor.is_none(), "com energia a caixa não entra");
    m.cabo.diz(&["forca 1 120"]);
    m.espera(4.0, |m| m.v().leitor.is_some());
    m.parada();
    let l = m.leitor();
    assert!(!l.esforco.sim && !m.pedido());
    assert_eq!(l.perfis.itens[l.perfis.escolhido], "Pessoa A");
    assert_eq!(m.recado(), "Para aprender ou provar: arme a placa.");
    m.anda(5.0);
    m.parada();
    m.nada_da_pessoa();
}

/// A placa já lê, mas a resposta dela à ordem se perdeu: a tela só manda esperar, e sem a resposta este PC para tudo.
#[test]
fn a_resposta_da_leitura_se_perde() {
    let mut m = Mesa::t3_armada(&[":1"], &[]);
    m.cabo.perde(&[q::RESPOSTA]);
    m.clica(Gesto::Prova(0));
    let mut chegaram = 0;
    m.espera(2.0, |m| {
        if m.pedido() && m.p.l.leitura(m.cabo.agora()).is_some_and(|x| x.fase != 0) {
            assert_eq!(m.ordem(), "Espere");
            chegaram += 1;
        }
        !m.pedido()
    });
    assert!(chegaram > 0, "nenhuma LEITURA chegou");
    assert_eq!(m.disse("A placa não respondeu a uma ordem. Mandei parar."), 1);
    m.cabo.perde(&[]);
    m.anda(0.5);
    m.parada();
}

/// As LEITURAs do fim não chegaram: a tela diz que não sabe, uma vez, e deixa tentar de novo.
#[test]
fn o_resultado_perdido() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    escuta(&mut m);
    m.cabo.perde(&[q::LEITURA]);
    m.anda(5.0);
    assert_eq!((m.ordem(), m.leitor().sinal), ("Espere", VistaSinal::default()));
    m.anda(4.0);
    assert_eq!((m.recado(), m.ordem()), (textos::NAO_SOUBE, ""));
    m.cabo.perde(&[]);
    assert!(m.v().b_toque[0].liga);
    m.contrai(0);
    m.anda(1.5);
    assert_eq!(m.recado(), "");
    assert!(m.ordem().starts_with("Faça força"), "{}", m.ordem());
    m.para();
    m.nada_da_pessoa();
}

/// Com outra janela na frente a leitura aberta continua, porque o gerador ou a placa simulada podem estar nela, e a nota diz. O clique que ainda esperava a corrente não vale mais.
#[test]
fn com_a_janela_atras() {
    let mut m = Mesa::t3_em_sessao(&[":1"], &[]);
    escuta(&mut m);
    m.faz(Gesto::Frente(false));
    m.anda(0.1);
    assert!(m.v().nota.contains("A leitura continua. Clique em PARAR TUDO"), "{}", m.v().nota);
    m.cabo.diz(&["forca 1 120"]);
    m.espera(1.0, |m| !m.pedido());
    assert!(m.recado().contains("Esforço percebido"), "{}", m.recado());
    m.faz(Gesto::Frente(true));

    m.espera(1.0, |m| m.canal(1).mais);
    m.corrente(1, Ajuste::Mais);
    m.anda(0.3);
    m.corrente(1, Ajuste::Mais);
    m.cabo.diz(&["forca 1 0"]);
    m.espera(12.0, |m| m.v().b_toque[0].liga);
    m.anda(0.4);
    let n = m.cabo.vezes(q::ESCUTAR, 0);
    m.demora(60);
    m.corrente(1, Ajuste::Menos);
    m.contrai(0);
    assert!(m.p.l.vai_escutar(), "a escuta espera a corrente que desce");
    assert_eq!(m.ordem(), "Espere");
    m.faz(Gesto::Frente(false));
    m.anda(1.0);
    m.faz(Gesto::Frente(true));
    assert_eq!((m.cabo.vezes(q::ESCUTAR, 0), m.lendo(), m.ordem()), (n, 0, ""));
    assert!(m.registro().contains("A contração não saiu: esta janela saiu da frente."));
    m.para();
    m.nada_da_pessoa();
}

/// Uma T2 no lugar da T3, sem fechar o programa: a caixa sai com a porta, o modo pelo esforço não fica escondido, e o botão contrai por toque como sempre. Trocada sem fechar a porta, a caixa fica, apagada, e diz por quê.
#[test]
fn trocada_por_uma_t2() {
    #[track_caller]
    fn usa(m: &mut Mesa, vez: usize) {
        m.clica(Gesto::Comanda);
        m.pareia();
        m.faz_teste();
        // no canal 2 nada foi aprendido, e a dica não fala do que esta placa não tem
        m.clica(Gesto::Inclui(1, false));
        m.arma();
        assert_eq!(m.v().t_dica, "Clique em Iniciar.");
        m.para();
        m.clica(Gesto::Inclui(1, true));
        m.arma_e_inicia();
        m.anda(0.3);
        assert!(m.v().leitor.as_ref().is_none_or(|l| !l.esforco.liga && !m.pode_ler()));
        m.contrai(0);
        m.espera(1.0, |m| m.v().b_toque[0].texto == "Contraindo");
        assert_eq!((m.cabo.vezes(q::DISPARAR, 0), m.cabo.vezes(q::ESCUTAR, 0)), (vez, 0));
        assert_eq!(m.v().t_toque, "Por toque: cada botão contrai uma vez");
        assert_eq!(m.v().b_toque[1].texto, "Canal 2");
    }
    let mut m = Mesa::nova(true);
    m.outra_janela_guarda("Pessoa A", &[":1"]);
    m.comanda();
    m.faz_teste();
    m.clica(Gesto::Inclui(2, true));
    m.clica(Gesto::PorToque(true));
    m.digita(&[(Campo::Ligado, "4"), (Campo::Repouso, "4"), (Campo::Subida, "1"), (Campo::Descida, "1")]);
    m.arma_e_inicia();
    m.anda(0.3);
    m.clica(Gesto::PeloEsforco(true));

    m.cabo.troca_placa(false);
    m.anda(3.0);
    assert_eq!((m.p.l.modo, m.leitor().esforco.sim), (Modo::Olhando, false));
    assert_eq!(m.recado(), "A placa que está neste cabo não lê o músculo.");
    m.p.usa_chave(&m.cabo.chave(), "chave-teste.txt").expect("a chave da T2 serve");
    m.volta();
    usa(&mut m, 1);

    // o cabo cai com energia, e a porta abre de novo depois que a placa parou sozinha
    m.cabo.ao_ler.set(Defeito::Erro);
    m.anda(0.1);
    m.cabo.ao_ler.set(Defeito::Nenhum);
    m.cabo.passa(3000);
    m.abre();
    m.anda(0.5);
    assert!(m.v().leitor.is_none() && m.v().titulo.contains("Placa T2"), "{}", m.v().titulo);
    usa(&mut m, 2);
    m.para();
}
