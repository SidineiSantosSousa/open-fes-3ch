//! O ensaio à mão: confirmar, armar, iniciar, mexer na corrente e parar.

mod comum;
mod painel_mesa;

use nucleo::ligacao::Modo;
use nucleo::painel::{Ajuste, Caixa, Campo, Efeito, Gesto, VALE_S};
use nucleo::quadro as q;
use painel_mesa::Mesa;

#[test]
fn ensaio_a_mao() {
    let mut m = Mesa::pulsa();
    let v = m.v();
    assert!(!v.b_chave.liga && !v.b_sequencia.liga && !v.b_porta.liga && !v.campos[1].liga);
    m.faz(Gesto::Parar);
    m.anda(0.2);
    m.parada();
    assert!(!m.v().carga.sim, "cada Armar pede a confirmação de novo");
    m.anda(5.0);
    m.parada();
    assert!(!m.v().b_arma.liga);
}

#[test]
fn esc_para() {
    let mut m = Mesa::pulsa();
    // a tecla chega como gesto e continua embaixo: é um aperto só
    m.esc = true;
    m.faz(Gesto::Esc { repetida: false });
    m.anda(0.2);
    m.parada();
    m.anda(0.8);
    assert_eq!(m.disse("A placa confirmou a parada."), 1, "{}", m.registro());
}

#[test]
fn menos_ate_zero_apaga_o_botao() {
    let mut m = Mesa::pulsa();
    let mut maior = 500;
    for _ in 0..14 {
        if m.canal(1).menos {
            m.corrente(1, Ajuste::Menos);
            assert!(!m.efeitos.contains(&Efeito::FocoNoParar), "baixar não tira o teclado do botão");
        } else {
            // a tecla ainda presa num botão apagado não faz nada
            m.faz(Gesto::Corrente(1, Ajuste::Menos));
        }
        m.anda(0.1);
        let k = m.estado(1).pedida;
        assert!(k <= maior, "{k} depois de {maior}");
        maior = k;
    }
    m.anda(0.3);
    assert_eq!((maior, m.cabo.alvo(1)), (0, 0));
    assert!(!m.canal(1).menos);
    m.para();
}

#[test]
fn enter_preso_no_mais_para_tudo() {
    let mut m = Mesa::pulsa();
    m.anda(0.3);
    m.corrente(1, Ajuste::Mais);
    assert!(m.efeitos.contains(&Efeito::FocoNoParar), "a próxima repetição da tecla cai no PARAR TUDO");
    let mut maior = 0;
    for _ in 0..40 {
        m.faz(Gesto::Parar);
        m.anda(0.035);
        maior = maior.max(m.cabo.alvo(1));
    }
    assert!(maior <= 550, "{maior}");
    m.parada();
}

#[test]
fn a_confirmacao_nao_sobrevive() {
    let mut m = Mesa::testada(false);
    for uma in [Caixa::Garra, Caixa::Carga] {
        m.marca(uma);
        assert!(!m.v().b_arma.liga, "faltou a outra");
        m.clica(Gesto::Marca(uma, false));
    }
    m.marca(Caixa::Carga);
    m.marca(Caixa::Garra);
    assert!(m.v().b_arma.liga);
    m.clica(Gesto::Comanda);
    m.anda(2.0);
    m.clica(Gesto::Comanda);
    m.espera(5.0, |m| m.v().carga.liga);
    let v = m.v();
    assert!(!v.b_arma.liga && !v.carga.sim && !v.garra.sim);

    m.marca(Caixa::Vazias);
    m.marca(Caixa::Carga);
    m.marca(Caixa::Garra);
    m.clica(Gesto::Testa);
    let v = m.v();
    assert!(!v.vazias.sim && !v.carga.sim && !v.garra.sim);
    m.faz(Gesto::Parar);
    m.espera(15.0, |m| m.v().vazias.liga);
    assert!(!m.v().b_testa.liga);

    m.marca(Caixa::Vazias);
    assert!(m.v().b_testa.liga);
    m.anda(VALE_S + 1.0);
    assert!(!m.v().b_testa.liga && !m.v().vazias.sim, "marca velha não vale");
}

/// A placa que acabou de ligar pede para esperar, e com o botão de parada apertado também não se confirma nada: a marca de antes não vale depois.
#[test]
fn enquanto_a_placa_nao_deixa() {
    let marcas = |m: &Mesa| [m.v().vazias, m.v().carga, m.v().garra].map(|x| (x.liga, x.sim));
    let nada = [(false, false); 3];
    let mut m = Mesa::nova(false);
    m.comanda();
    assert!(m.v().t_dica.starts_with("Espere "), "{}", m.v().t_dica);
    assert_eq!(marcas(&m), nada);
    m.espera(15.0, |m| m.v().t_dica.starts_with("Falta o teste de partida."));
    assert_eq!(marcas(&m), [(true, false), (false, false), (false, false)]);

    m.faz_teste();
    m.espera(15.0, |m| m.v().carga.liga);
    m.marca(Caixa::Vazias);
    m.marca(Caixa::Carga);
    m.marca(Caixa::Garra);
    assert!(m.v().b_testa.liga && m.v().b_arma.liga);
    m.cabo.diz(&["parada 1"]);
    m.espera(1.0, |m| m.v().t_dica.starts_with("O botão de parada está apertado."));
    assert_eq!(marcas(&m), nada);
    m.cabo.diz(&["parada 0"]);
    m.espera(5.0, |m| m.v().carga.liga);
    assert_eq!(marcas(&m), [(true, false); 3]);
}

#[test]
fn com_ordem_a_caminho_largar_ainda_para() {
    let mut m = Mesa::testada(false);
    m.marca(Caixa::Carga);
    m.marca(Caixa::Garra);
    m.clica(Gesto::Arma);
    let v = m.v();
    assert!(!v.b_sequencia.liga && !v.b_porta.liga && !v.b_chave.liga);
    m.clica(Gesto::Comanda);
    m.anda(0.08);
    m.parada();
    m.anda(3.0);
    m.parada();
    assert_eq!(m.p.l.modo, Modo::Olhando);
}

#[test]
fn ligada_sem_corrente() {
    let mut m = Mesa::testada(false);
    m.digita(&[(Campo::Duracao, "125")]);
    m.arma_e_inicia();
    let resta = |m: &Mesa| m.v().sobre.strip_prefix("Este PC está no comando. ").map(str::to_string);
    let comeco = resta(&m).expect("diz quem comanda");
    assert!(comeco.starts_with("Restam 2:0"), "{comeco}");
    m.espera(2.0, |m| m.canal(1).mais);
    m.corrente(1, Ajuste::Mais);
    m.anda(3.0);
    assert_eq!(m.v().fase.texto, "COM PULSOS");
    let depois = resta(&m).expect("diz quem comanda");
    assert!(depois < comeco && depois.starts_with("Restam 2:0"), "{comeco} {depois}");
    m.corrente(1, Ajuste::Zerar);
    m.anda(0.4);
    assert_eq!(m.v().fase.texto, "LIGADA, corrente em zero");
    m.para();
    assert!(!m.v().sobre.contains("Restam"), "{}", m.v().sobre);
}

/// O tempo acaba no meio de uma contração, e a placa ainda desce a rampa: daí em diante a corrente só baixa.
#[test]
fn o_tempo_acaba() {
    let mut m = Mesa::testada(false);
    m.digita(&[(Campo::Duracao, "4"), (Campo::Ligado, "10"), (Campo::Descida, "2")]);
    m.arma_e_inicia();
    m.espera(2.0, |m| m.canal(1).mais);
    m.corrente(1, Ajuste::Mais);
    m.espera(5.0, |m| m.fase() == Some(6));
    let (v, c) = (m.v(), m.canal(1));
    assert_eq!((&v.fase.texto[..], &c.valor[..]), ("Terminando", "1,0 mA"));
    assert!(!c.mais && c.menos && c.zera && m.p.energia());
    m.espera(2.5, |m| !m.p.energia());
    m.parada();
    assert_eq!(m.disse("O tempo do ensaio terminou."), 1);
    assert!(!m.v().b_inicia.liga && !m.v().carga.sim, "outra vez, só confirmando de novo");
}

/// Um campo errado não arma, e o registro diz qual é o erro. O que este PC já sabe que está errado nem vai para a placa.
#[test]
fn campos_errados_nao_armam() {
    let mut m = Mesa::testada(false);
    let n = m.cabo.e("armadas");
    let nao_entendi = |t: &str, onde: &str| (0, format!("Não entendi \"{t}\" em {onde}."));
    let daqui = |texto: &str| (0, texto.to_string());
    let da_placa = |onde: &str| (1, format!("Um valor está fora do que a placa aceita. {onde}, canal 1"));
    let nao_cabe = "Há um número que não cabe na mensagem para a placa.";
    let casas = "Os tempos vão de 0,1 em 0,1 s: há um com casas demais.";
    let casos = [
        (Campo::Frequencia, "x", nao_entendi("x", "Frequência (Hz)")),
        (Campo::Frequencia, "1e9", daqui(nao_cabe)),
        (Campo::Fase, "119", da_placa("duração da fase (120 a 500 µs)")),
        (Campo::Ligado, "nan", nao_entendi("nan", "Ligado firme (s)")),
        (Campo::Ligado, "1e400", nao_entendi("1e400", "Ligado firme (s)")),
        (Campo::Duracao, "301", daqui("A duração do ensaio vai de 1 a 300 s.")),
        (Campo::Duracao, "60,5", nao_entendi("60,5", "Duração (s)")),
        (Campo::Fase, "", daqui("Falta digitar Fase (µs).")),
        (Campo::Inicio(1), "x", nao_entendi("x", "começo do canal 1")),
        (Campo::Inicio(1), "21", da_placa("tempos: rampas até 10 s, e tudo tem de caber no ciclo")),
        (Campo::Inicio(1), "-1", daqui(nao_cabe)),
        (Campo::Inicio(1), "0,25", daqui(casas)),
        (Campo::Subida, "0,04", daqui(casas)),
        (Campo::Ligado, "1,25", daqui(casas)),
    ];
    for (campo, valor, (foi, diz)) in casos {
        let certo = m.escrito(campo).to_string();
        m.digita(&[(campo, valor)]);
        m.anda(0.2);
        let (marca, linhas) = (m.cabo.quantas(), m.p.registro().len());
        m.marca(Caixa::Carga);
        assert!(!m.v().b_arma.liga);
        m.marca(Caixa::Garra);
        m.clica(Gesto::Arma);
        assert_eq!(m.efeitos.contains(&Efeito::Som), foi == 0);
        m.anda(0.5);
        assert_eq!(m.ultima(), diz, "{campo:?} {valor}");
        assert_eq!(m.p.registro().len(), linhas + 1 + foi, "{}", m.registro());
        assert_eq!(m.cabo.vezes(q::PROGRAMA, marca), foi, "{campo:?} {valor}");
        assert_eq!((m.cabo.e("armadas"), m.fase()), (n.clone(), Some(1)), "{campo:?} {valor}");
        m.digita(&[(campo, &certo)]);
    }
    // com tudo certo, arma. O começo de um canal que está fora não importa
    m.digita(&[(Campo::Inicio(3), "x")]);
    m.arma();
}
