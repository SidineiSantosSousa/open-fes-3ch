//! A sequência de ensaio: o que o arquivo pode dizer, e como ela anda e acaba com a placa simulada do outro lado.

mod comum;

use comum::{Banca, Sorteio};
use nucleo::ligacao::{Programa, decimos, le_estado};
use nucleo::sequencia::{Passo, Sequencia, le};
use nucleo::{quadro as q, textos};
use std::fmt::Write;

const FIM: &str = "fim da sequência";

/// Arma o programa e começa a sequência, como quem clica em "Armar e rodar".
#[track_caller]
fn arma_e_roda(b: &mut Banca, p: &Programa, passos: &[Passo]) {
    assert!(b.arma(p), "{:?}", p.problema());
    b.d.seq = Some(Sequencia::nova(&b.l, b.t(), passos.to_vec()));
}
#[track_caller]
fn do_texto(texto: &str) -> Banca {
    let (p, passos) = le(texto).unwrap_or_else(|e| panic!("{e}\n{texto}"));
    let mut b = Banca::pronta(false);
    arma_e_roda(&mut b, &p, &passos);
    b
}
/// Já com 2 mA no canal 1.
#[track_caller]
fn com_corrente(texto: &str) -> Banca {
    let mut b = do_texto(texto);
    b.espera(5.0, |b| b.canal(1).pedida == 200);
    b
}
const CURTA: &str = "corrente 1 2\nespera 2\ncorrente 1 4\nespera 2\ncorrente 1 0";

/// Anda até a sequência acabar, no máximo este tempo, e devolve por que ela acabou.
fn ate_acabar(b: &mut Banca, s: f64) -> String {
    b.ate(s, |b| !b.fim_da_sequencia().is_empty());
    b.fim_da_sequencia().to_string()
}
/// De 2 em 2 mA até 20 mA no canal.
fn sobe(canal: usize) -> String {
    (2..=20).step_by(2).fold(String::new(), |t, ma| t + &format!("corrente {canal} {ma}\n"))
}
fn corrente(canal: usize, valores: &[i32]) -> Vec<Passo> {
    valores.iter().map(|&k| Passo::Corrente(canal, k)).collect()
}

// ---- por toque ----

#[test]
fn por_toque() {
    let texto = "modo toque\ncanais 1 2\nligado 2\nrepouso 1\nsubida 0.5\ndescida 0.5\ninicio 2 0.5\n\
        toque 1\ncorrente 1 2\ncorrente 1 4\nespera 1\ntoque 2\nespera 0.6\ncorrente 2 2\ntoque 1\nespera 1\nsolta\nespera 1\ntoque 1 2\nespera 3\n";
    let (p, passos) = le(texto).unwrap();
    assert_eq!((p.toque, p.inicio), (true, [0.0, 0.5, 0.0]));
    let toque = |c: &[usize]| Passo::Toque(c.to_vec());
    let dos_toques = [&passos[0], &passos[4], &passos[9], &passos[11]];
    assert_eq!(dos_toques, [&toque(&[1]), &toque(&[2]), &Passo::Solta, &toque(&[1, 2])]);

    let mut b = do_texto(texto);
    assert_eq!(ate_acabar(&mut b, 40.0), FIM);
    let toques: Vec<_> = b.cabo.mandou().into_iter().filter(|x| x.quadro.tipo == q::DISPARAR).collect();
    let quais: Vec<u8> = toques.iter().map(|x| x.quadro.dados[4]).collect();
    assert_eq!(quais, [1, 2, 1, 0, 3]);
    assert!(toques[2].ms - toques[0].ms >= 1200, "o descanso de 1 s vale também depois de soltar");
    b.anda(0.3);
    b.parada();
    b.limpa();

    // no descanso e no meio da rampa de descida
    for t in
        ["ligado 1\ntoque 1\ncorrente 1 2\nespera 3", "ligado 1\ndescida 4\ntoque 1\ncorrente 1 2\nespera 2"]
    {
        let mut b = do_texto(&format!("modo toque\n{t}\ncorrente 1 4\nespera 9"));
        let fim = ate_acabar(&mut b, 12.0);
        assert!(fim.contains("o canal 1 não estava contraindo"), "{t}: {fim}");
        assert_eq!(b.canal(1).ligado, t.contains("descida"), "desiste já na rampa, sem esperar o fim dela");
        b.anda(0.3);
        b.parada();
    }
}

/// A contração que acaba antes de a corrente chegar ao pedido acaba a sequência, e diz com quanto o canal ficou.
#[test]
fn contracao_curta() {
    let duas = |c: usize| format!("ligado 3\ntoque {c}\n{}espera 6\ntoque {c}\nespera 5", sobe(c));
    let casos = [
        (duas(1), 1, "20", 10.0..20.0),
        (duas(2), 2, "20", 10.0..20.0),
        (format!("ligado 3\ntoque 1\n{}solta\nespera 9", sobe(1)), 1, "20", 0.0..20.0),
        ("canais 1 2\nligado 4\ntoque 1\ncorrente 1 1,5\ntoque 2\nespera 1".into(), 1, "1,5", 0.0..1.5),
    ];
    for (t, canal, pedida, faixa) in casos {
        let mut b = do_texto(&format!("modo toque\nrepouso 2\ncanais 1 2\n{t}"));
        let fim = ate_acabar(&mut b, 60.0);
        let ficou = fim
            .strip_prefix(&format!("a contração acabou e o canal {canal} ficou em "))
            .and_then(|x| {
                x.strip_suffix(&format!(" mA, abaixo dos {pedida} mA pedidos. Cada 5 mA levam 1 s"))
            })
            .and_then(|x| x.replace(',', ".").parse::<f64>().ok());
        assert!(ficou.is_some_and(|x| faixa.contains(&x)), "{t}: {fim}");
        b.anda(0.3);
        b.parada();
    }
    let cabe = format!("ligado 6\ntoque 1\n{}espera 9\ntoque 1\nespera 5\ncorrente 1 12\nespera 9", sobe(1));
    let mut b = do_texto(&format!("modo toque\nrepouso 2\ncanais 1 2\n{cabe}"));
    assert_eq!(ate_acabar(&mut b, 60.0), FIM);
    b.anda(0.3);
    b.parada();
}

/// Soltar no meio da subida, por último: a placa guarda menos do que foi pedido, mas tudo o que estava escrito foi feito.
#[test]
fn soltar_por_ultimo() {
    let mut b = do_texto("modo toque\nligado 3\nrepouso 1\ntoque 1\ncorrente 1 2\nsolta");
    b.espera(8.0, |b| b.cabo.vezes(q::DISPARAR, 0) == 2);
    // a resposta e o ESTADO chegam na mesma volta
    b.trava(300);
    assert!(b.canal(1).pedida < 200, "{:?}", b.canal(1));
    assert_eq!(ate_acabar(&mut b, 1.0), FIM);
}

/// O toque por último ainda pode ser recusado: a sequência não acaba antes da resposta.
#[test]
fn tocar_por_ultimo() {
    let mut b = do_texto("modo toque\ntoque 1");
    b.cabo.volta.set(60);
    b.espera(5.0, |b| b.cabo.vezes(q::DISPARAR, 0) == 1);
    b.volta();
    assert_eq!(b.fim_da_sequencia(), "");
    b.responde(q::DISPARAR, 11, 0);
    assert_eq!(b.fim_da_sequencia(), "a placa recusou uma ordem");
}

// ---- como ela acaba ----

#[test]
fn ordem_recusada() {
    let mut b = Banca::pronta(false);
    let passos = [corrente(1, &[200, 900]), vec![Passo::Espera(100.0)]].concat();
    arma_e_roda(&mut b, &Programa::default(), &passos);
    assert_eq!(ate_acabar(&mut b, 5.0), "a placa recusou uma ordem");
    assert_eq!(b.disse(textos::resultado(15).unwrap()), 1);
    b.anda(0.2);
    b.parada();
}

/// A placa diz que aceitou, e o ESTADO continua com a corrente de antes.
#[test]
fn a_corrente_nao_ficou() {
    let mut b = Banca::pronta(false);
    b.cabo.perde_ordens(&[q::CORRENTE]);
    let passos = [Passo::Espera(0.1), Passo::Corrente(1, 200), Passo::Espera(100.0)];
    arma_e_roda(&mut b, &Programa::default(), &passos);
    b.espera(6.0, |b| b.cabo.vezes(q::CORRENTE, 0) > 0);
    let de_antes = b.cabo.ultima(q::ESTADO).unwrap().quadro.dados;
    b.responde(q::CORRENTE, 0, 0);
    b.finge(q::ESTADO, &de_antes);
    let pediu = b.t();
    assert_eq!(ate_acabar(&mut b, 3.0), "a corrente pedida não ficou");
    assert!((0.9..1.2).contains(&(b.t() - pediu)), "espera 1 s por ela");
    b.anda(0.2);
    b.parada();
}

#[test]
fn nunca_arma() {
    let mut b = Banca::pronta(false);
    let n = b.cabo.e("armadas");
    b.d.seq = Some(Sequencia::nova(&b.l, b.t(), vec![Passo::Espera(1.0)]));
    let desde = b.t();
    assert_eq!(ate_acabar(&mut b, 6.0), "a placa não armou");
    assert!(b.t() - desde > 5.0);
    assert_eq!(b.cabo.e("armadas"), n);

    // armada sem começar: para este PC ela ainda está armando
    b.descansa();
    b.cabo.mente(|d| d[0] = if d[0] == 4 { 3 } else { d[0] });
    arma_e_roda(&mut b, &Programa::default(), &[Passo::Espera(1.0)]);
    let desde = b.t();
    assert_eq!(ate_acabar(&mut b, 8.0), "a placa não armou");
    assert!(b.t() - desde > 5.0);
    assert_ne!(b.cabo.e("armadas"), n);
    b.anda(0.2);
    b.parada();
}

/// Os prazos são exatos: 5 s para armar, e 1 s, depois do Iniciar, para a placa mostrar que começou.
#[test]
fn quanto_espera_a_placa() {
    let mut b = Banca::pronta(false);
    b.d.seq = Some(Sequencia::nova(&b.l, b.t(), vec![Passo::Espera(1.0)]));
    let desde = b.t();
    // fora do passo de 20 ms das voltas
    b.cabo.passa(10);
    ate_acabar(&mut b, 6.0);
    let levou = b.t() - desde;
    assert!((5.0..5.02).contains(&levou), "{levou}");

    b.descansa();
    b.cabo.mente(|d| d[0] = if d[0] == 5 { 4 } else { d[0] });
    let n = b.cabo.quantas();
    arma_e_roda(&mut b, &Programa::default(), &[Passo::Espera(3.0)]);
    assert!(b.ate(6.0, |b| b.cabo.vezes(q::INICIAR, n) > 0));
    let desde = b.t();
    ate_acabar(&mut b, 6.0);
    let levou = b.t() - desde;
    assert!((0.99..1.01).contains(&levou), "{levou} {}", b.fim_da_sequencia());
}

/// Um toque curto na parada enquanto arma pode não aparecer em nenhum ESTADO: a sequência tem de acabar assim mesmo, sem esperar outro Armar.
#[test]
fn toque_na_parada_ao_armar() {
    let mut b = Banca::pronta(false);
    let mut escondidos = 0;
    for quando in (0..520).step_by(40) {
        b.d.seq = None;
        b.espera(12.0, |b| b.pode(1) && b.estado().espera_s == 0 && !b.estado().parada_apertada);
        arma_e_roda(&mut b, &Programa::default(), &[Passo::Corrente(1, 200), Passo::Espera(50.0)]);
        let antes = b.cabo.chegou().len();
        b.anda(f64::from(quando) / 1000.0);
        b.cabo.diz(&["parada 1"]);
        b.anda(0.1);
        b.cabo.diz(&["parada 0"]);
        b.anda(0.3);
        assert_ne!(b.fim_da_sequencia(), "", "{quando}");
        let mostrou = b.cabo.chegou()[antes..].iter().any(|x| {
            [q::ESTADO, q::AVISO].contains(&x.quadro.tipo)
                && le_estado(&x.quadro.dados[..42]).is_some_and(|e| e.parada_apertada)
        });
        escondidos += u32::from(!mostrou);
        let n = b.cabo.quantas();
        b.anda(0.3);
        assert_eq!(b.cabo.vezes(q::INICIAR, n), 0);
        b.parada();
    }
    assert!(escondidos > 0, "nenhum toque ficou escondido: o teste não prova nada");
}

/// A carga se solta pouco antes de um passo que baixa: a ordem apaga o aviso na placa, e a sequência tem de saber dele mesmo assim.
#[test]
fn aviso_apagado_pela_ordem() {
    let mut b = Banca::pronta(false);
    let passos = [
        corrente(1, &[200, 400, 600, 800]),
        vec![Passo::Espera(3.0), Passo::Corrente(1, 200), Passo::Espera(60.0)],
    ]
    .concat();
    let mut apagou = 0;
    for falta in (200..1000).step_by(50) {
        b.d.seq = None;
        b.cabo.diz(&["ohms 1 470"]);
        b.descansa();
        arma_e_roda(&mut b, &Programa::default(), &passos);
        b.d.ganchos.clear();
        // "faltam 1 s" começa a aparecer com 1,5 s de espera
        b.espera(9.0, |b| b.d.seq.as_ref().unwrap().texto(b.t()).contains("faltam 1 s"));
        b.anda(1.48 - f64::from(falta) / 1000.0);
        b.cabo.diz(&["ohms 1 0"]);
        b.anda(f64::from(falta) / 1000.0 + 0.6);
        apagou += b.d.ganchos.len();
        let fim = b.fim_da_sequencia();
        if fim.is_empty() {
            assert!(b.canal(1).pedida >= 200 && !b.canal(1).saturado);
            b.para();
        } else {
            assert!(fim.contains("solta") || fim.contains("limite"), "{fim}");
        }
        b.anda(0.2);
        b.parada();
    }
    assert!(apagou > 0, "nenhum caso caiu na janela: o teste não prova nada");
}

/// Se o tempo do ensaio acaba antes, por um cabo lento, a frase diz isso, e não que a placa parou por outra coisa.
#[test]
fn sem_tempo() {
    let (p, passos) = le("duracao 20\ncorrente 1 2\nespera 15").unwrap();
    let mut b = Banca::pronta(false);
    arma_e_roda(&mut b, &Programa { duracao: 5, ..p }, &passos);
    assert_eq!(ate_acabar(&mut b, 12.0), "a duração do ensaio acabou no passo 2 de 2");
    b.anda(0.3);
    b.parada();
}

#[test]
fn inteira() {
    let mut b = com_corrente(CURTA);
    let n = b.cabo.e("armadas");
    assert_eq!(ate_acabar(&mut b, 10.0), FIM);
    b.anda(0.3);
    b.parada();
    b.anda(10.0);
    b.parada();
    assert_eq!((b.cabo.e("armadas"), b.cabo.e("motivo")), (n, "8".into()));
    b.limpa();
}

#[test]
fn acaba_com_qualquer_parada() {
    type Causa<'a> = (&'a dyn Fn(&mut Banca), f64, [&'a str; 2]);
    let causas: [Causa; 4] = [
        (&|b| b.cabo.diz(&["parada 1"]), 0.6, ["botão", "parou"]),
        (&Banca::para, 0.1, ["parada pedida"; 2]),
        (&|b| b.cabo.diz(&["defeito apaga_saude 1 1"]), 0.6, ["parou"; 2]),
        (&|b| b.cabo.corta.set(true), 2.2, ["comando", "pedida"]),
    ];
    for (causa, prazo, diz) in causas {
        let mut b = com_corrente(CURTA);
        let n = b.cabo.e("armadas");
        causa(&mut b);
        b.anda(prazo);
        let fim = b.fim_da_sequencia();
        assert!(diz.iter().any(|x| fim.contains(x)), "{diz:?}: {fim}");
        b.cabo.diz(&["parada 0"]);
        b.cabo.corta.set(false);
        b.anda(8.0);
        b.parada();
        assert_eq!(b.cabo.e("armadas"), n, "recomeçou");
    }
}

#[test]
fn carga_solta() {
    // cada aviso acaba a sequência por si
    for (bit, diz) in [(2, "a carga de um canal está solta"), (1, "um canal chegou ao limite de tensão")] {
        let mut b = com_corrente(CURTA);
        let mut dados = comum::estado_em(5);
        dados[22] = 200;
        dados[26] = bit;
        b.finge(q::ESTADO, &dados);
        b.volta_da_sequencia();
        assert_eq!(b.fim_da_sequencia(), diz);

        // armando, ele ainda é do ensaio anterior. Se continuar com a sessão ligada, vale, mesmo sem ser novidade
        let mut b = do_texto(CURTA);
        for (fase, certo) in [(3, ""), (5, diz)] {
            let mut dados = comum::estado_em(fase);
            dados[26] = bit;
            b.finge(q::ESTADO, &dados);
            b.volta_da_sequencia();
            assert_eq!(b.fim_da_sequencia(), certo, "fase {fase}, aviso {bit}");
        }
    }

    let mut b = com_corrente("corrente 1 2\nespera 1\ncorrente 1 4\ncorrente 1 6\ncorrente 1 8\nespera 200");
    b.anda(4.0);
    assert_eq!(b.fim_da_sequencia(), "");
    b.cabo.diz(&["ohms 1 0"]);
    let fim = ate_acabar(&mut b, 15.0);
    assert!(fim.contains("solta") || fim.contains("limite"), "{fim}");
    b.anda(0.3);
    b.parada();
}

/// A resposta de uma ordem conta o limite de tensão, ou a carga solta, antes do ESTADO: a sequência acaba dizendo isso, sem conselho sobre a barra. Uma descida recusada também diz por quê.
#[test]
fn no_limite() {
    let responde = |resultado, extra| {
        let mut b = com_corrente("corrente 1 2\ncorrente 1 4\nespera 1\ncorrente 1 3\nespera 9");
        b.cabo.volta.set(60);
        b.espera(4.0, |b| b.d.seq.as_ref().unwrap().n == 3 && b.l.esperando());
        let n = b.d.avisos.len();
        b.responde(q::CORRENTE, resultado, extra);
        (b.fim_da_sequencia().to_string(), b.d.avisos.split_off(n))
    };
    for r in [0, 10, 15] {
        assert_eq!(responde(r, 1), ("um canal chegou ao limite de tensão".into(), vec![]), "{r}");
    }
    for r in [15, 18] {
        let diz = textos::resultado(r).unwrap().to_string();
        assert_eq!(responde(r, 0), ("a placa recusou uma ordem".into(), vec![diz]));
    }
    // aceita, ou recusada porque a carga soltou antes de este PC saber
    for r in [0, 2] {
        assert_eq!(responde(r, 2), ("a carga de um canal está solta".into(), vec![]), "{r}");
    }
}

#[test]
fn recusada_ou_parada_ao_armar() {
    let mut b = Banca::pronta(false);
    let (p, passos) = le("espera 1").unwrap();
    b.cabo.diz(&["parada 1"]);
    b.anda(0.5);
    b.arma(&p);
    b.d.seq = Some(Sequencia::nova(&b.l, b.t(), passos.clone()));
    b.anda(1.0);
    assert_eq!(b.fim_da_sequencia(), "o botão de parada foi apertado");
    b.cabo.diz(&["parada 0"]);
    b.anda(5.0);
    b.parada();
    b.d.seq = None;
    b.arma(&p);
    b.d.seq = Some(Sequencia::nova(&b.l, b.t(), passos));
    b.para();
    b.anda(5.0);
    b.parada();
    assert_eq!(b.fim_da_sequencia(), "parada pedida");
}

/// A porta dá erro na mão da sequência, ou fora do tique dela: acaba do mesmo jeito, uma vez. Com o cabo de volta, o PARAR TUDO dela ainda sai.
#[test]
fn o_cabo_cai() {
    for fora in [false, true] {
        let mut b = com_corrente(CURTA);
        b.cabo.ao_escrever.set(comum::Defeito::Erro);
        if !fora {
            b.d.seq = Some(Sequencia::nova(&b.l, b.t(), vec![]));
            b.volta_da_sequencia();
        }
        b.anda(1.0);
        let fim = if fora { "o cabo caiu" } else { "a placa parou" };
        assert_eq!(b.fim_da_sequencia(), fim);
        assert_eq!(b.l.modo, nucleo::ligacao::Modo::Olhando);
        let n = b.cabo.quantas();
        b.cabo.ao_escrever.set(comum::Defeito::Nenhum);
        b.anda(0.5);
        assert!(b.cabo.vezes(q::PARAR, n) > 0, "{fim}");
    }
}

// ---- o que ela diz enquanto anda ----

#[test]
fn espera_a_corrente_chegar() {
    // sobe 20 mA em 4 s; baixar vale na hora, mas não apressa quem ainda sobe; quem demora mais manda
    let casos = [
        (format!("{}espera 2", sobe(1)), 1, 2000, 2.0),
        (format!("{}espera 1\ncorrente 1 4\ncorrente 1 6\nespera 3", sobe(1)), 1, 600, 3.0),
        (format!("{}corrente 1 18\nespera 2", sobe(1)), 1, 1800, 2.0),
        (format!("canais 1 2\n{}corrente 2 2\nespera 2", sobe(1)), 1, 2000, 2.0),
        (format!("canais 1 2\ncorrente 1 2\n{}espera 2", sobe(2)), 2, 2000, 2.0),
    ];
    for (texto, c, alvo, quer) in casos {
        let mut b = do_texto(&format!("ligado 60\n{texto}"));
        let (mut frases, mut certas) = (vec![], 0);
        b.ate(30.0, |b| {
            frases.push(b.d.seq.as_ref().unwrap().texto(b.t()));
            certas = if b.canal(c).agora == alvo { certas + 1 } else { 0 };
            !b.fim_da_sequencia().is_empty()
        });
        assert_eq!(b.fim_da_sequencia(), FIM);
        let ficou = f64::from(certas) * 0.02;
        assert!((ficou - quer).abs() <= 0.5, "{texto}: {ficou}");
        assert!(frases.iter().any(|f| f.contains("ainda está subindo")));
        assert!(frases.iter().any(|f| f.contains("faltam 1 s")));
        b.anda(0.3);
        b.parada();
    }
}

#[test]
fn a_frase_de_cada_passo() {
    let texto = "modo toque\ncanais 1 2\nligado 3\nrepouso 1\ntoque 2 1\ncorrente 1 1,5\nespera 0,5\ncorrente 1 0\nsolta\ntoque 2\nespera 2";
    let mut b = do_texto(texto);
    let mut frases: Vec<String> = vec![];
    b.ate(30.0, |b| {
        let agora = b.d.seq.as_ref().unwrap().texto(b.t());
        if frases.last() != Some(&agora) {
            frases.push(agora);
        }
        !b.fim_da_sequencia().is_empty()
    });
    let certas = [
        "Sequência: esperando a placa armar.",
        "Sequência, passo 1 de 7: toque, canal 1 e 2",
        "Sequência, passo 2 de 7: canal 1, 1.5 mA pedidos",
        "Sequência, passo 3 de 7: espera de 0.5 s, a corrente ainda está subindo",
        "Sequência, passo 3 de 7: espera de 0.5 s, faltam 0 s",
        "Sequência, passo 4 de 7: canal 1, 0 mA pedidos",
        "Sequência, passo 5 de 7: soltar",
        "Sequência, passo 6 de 7: toque, canal 2",
        "Sequência, passo 7 de 7: espera de 2 s, faltam 2 s",
        "Sequência, passo 7 de 7: espera de 2 s, faltam 1 s",
        "Sequência, passo 7 de 7: espera de 2 s, faltam 0 s",
        "Sequência encerrada: fim da sequência.",
    ];
    assert_eq!(frases, certas);
}

// ---- a leitura do arquivo ----

#[test]
fn le_o_que_vale() {
    let texto = "\u{feff}# teste\nfrequencia 30\ncanais 1 3\nligado 2,5\nduracao 60\ncorrente 1 2\nespera 1.5\ncorrente 1 4 # mais\ncorrente 1 0\ncorrente 1 2\n";
    let (p, passos) = le(texto).unwrap();
    let quer =
        Programa { frequencia: 30, canais: vec![1, 3], ligado: 2.5, duracao: 60, ..Programa::default() };
    assert_eq!(p, quer);
    let certos = [corrente(1, &[200]), vec![Passo::Espera(1.5)], corrente(1, &[400, 0, 200])].concat();
    assert_eq!(passos, certos);

    let texto = "MODO toque\r\ncanais 3 2 3\rfase 300\nintervalo 100\nrepouso 2\nsubida 0,5\ndescida 1\n\n  inicio 3 0.4\ntoque 3 2 3\nCorrente 3 1,55\nsolta";
    let (p, passos) = le(texto).unwrap();
    let quer = Programa {
        fase: 300,
        intervalo: 100,
        repouso: 2.0,
        subida: 0.5,
        descida: 1.0,
        canais: vec![2, 3],
        toque: true,
        inicio: [0.0, 0.0, 0.4],
        ..Programa::default()
    };
    assert_eq!(p, quer);
    assert_eq!(passos, [Passo::Toque(vec![2, 3]), Passo::Corrente(3, 155), Passo::Solta]);
    let modo = |t: &str| le(&format!("modo toque\n{t}\nespera 1")).unwrap().0.toque;
    assert!(modo("") && !modo("modo ciclo"));
}

#[test]
fn diz_o_que_nao_vale() {
    let muitas = (2..=52).step_by(2).fold(String::new(), |t, ma| t + &format!("corrente 1 {ma}\n"));
    let baixa_logo = |c| format!("canais 1 2\nduracao 10\n{}espera 7\ncorrente {c} 0", sobe(c));
    let toques = format!("modo toque\nligado 4\nrepouso 6\nduracao 60\n{}", "toque 1\nespera 1\n".repeat(10));
    let casos = [
        ("", "Falta ao menos um passo"),
        ("canais 1", "Falta"),
        ("armar", "Linha 1: não conheço \"armar\"."),
        ("testar\nespera 1", "não conheço"),
        ("reconhecer", "não conheço"),
        ("calibrar 10", "não conheço"),
        ("repete 5", "não conheço"),
        (
            "corrente 1 2.5",
            "Linha 1: a placa sobe até 2 mA por ordem, e o canal 1 está em 0 mA: escreva um passo no meio.",
        ),
        ("corrente 1 1,5\ncorrente 1 3,55", "está em 1.5 mA"),
        ("corrente 2 1", "o canal 2 não está na linha \"canais\""),
        ("corrente 1 2\ncorrente 1 0\ncorrente 1 4", "Linha 3: a placa sobe até 2 mA"),
        ("espera", "Linha 1: não entendi \"espera\"."),
        ("espera 1 2", "não entendi"),
        ("espera -1", "não entendi"),
        ("espera nan", "não entendi"),
        ("espera inf", "não entendi"),
        ("corrente 1 0_2", "não entendi"),
        ("corrente 1 +1", "não entendi"),
        ("espera 1e1", "não entendi"),
        ("espera 1.", "não entendi"),
        ("espera .5", "não entendi"),
        ("espera 0.0001", "não entendi"),
        ("espera 100000", "não entendi"),
        ("espera ١", "não entendi"),
        (&muitas, "a placa aceita até 50 mA"),
        ("  corrente 1 x # oito ", "não entendi \"corrente 1 x # oito\""),
        ("corrente 1", "não entendi"),
        ("espera 1\nfrequencia 20", "Linha 2: o programa vem antes do primeiro passo."),
        ("espera 1\ncanais 1", "o programa vem antes"),
        ("espera 1\nligado 1", "o programa vem antes"),
        ("espera 1\ninicio 1 1", "o programa vem antes"),
        ("espera 1\nesperar 20", "não conheço \"esperar\""),
        ("espera 1\ncorente 1 2", "não conheço \"corente\""),
        ("espera 1\ncorrente1 2", "não conheço \"corrente1\""),
        ("freqencia vinte", "não conheço"),
        ("frequencia 20.5\nespera 1", "\"frequencia\" é um número inteiro"),
        ("ligado 0,25\nespera 1", "os tempos do programa vão de 0,1 em 0,1 s"),
        ("inicio 1 0,05\nespera 1", "os tempos do programa vão de 0,1 em 0,1 s"),
        ("duracao 301\nespera 1", "300"),
        ("duracao 10\nespera 11", "somam 11,0 s"),
        ("duracao 10\nespera 10", "a duração tem de ser de 11 s ou mais, e está em 10 s."),
        ("duracao 10\ncorrente 1 1,2\nespera 10", "somam 10,3 s"),
        ("duracao 300\nespera 300", " O máximo é 300 s: tire alguma espera."),
        ("corrente 1 0,5", "abaixo de 1 mA"),
        (&baixa_logo(1), "somam 11,0 s"),
        (&baixa_logo(2), "somam 11,0 s"),
        (&toques, "somam 91,0 s"),
        (
            "modo toque\ncanais 1 2\nligado 6\nrepouso 4\ninicio 2 3\nduracao 9\ntoque 2\ncorrente 2 2\nespera 5",
            "somam 8,4 s",
        ),
        ("canais 4\nespera 1", "canais: 1, 2 ou 3"),
        ("canais 1.5\nespera 1", "canais: 1, 2 ou 3"),
        ("canais\nespera 1", "canais: 1, 2 ou 3"),
        ("corrente 1.5 1", "canal: 1, 2 ou 3"),
        ("toque 1", "só no modo toque: escreva \"modo toque\" antes dos passos"),
        ("solta", "só no modo toque"),
        ("modo rapido\nespera 1", "modo: toque ou ciclo"),
        ("modo\nespera 1", "modo: toque ou ciclo"),
        ("espera 1\nmodo toque", "antes"),
        ("modo toque\ntoque 2", "toque: os canais que contraem, entre os da linha \"canais\""),
        ("modo toque\ntoque", "canais"),
        ("modo toque\nsolta 1", "\"solta\" vale para todos os canais e vem sozinho"),
        ("modo toque\ncorrente 1 2", "escreva antes \"toque 1\""),
        ("inicio 4 1\nespera 1", "canal: 1, 2 ou 3"),
        ("inicio 1\nespera 1", "não entendi"),
    ];
    for (texto, diz) in casos {
        let erro = le(texto).expect_err(texto);
        assert!(erro.contains(diz), "{texto}: {erro}");
    }
}

/// A folga que a leitura conta: cada passo espera a resposta da placa, e cada toque, o ESTADO que conta o fim do descanso.
fn folga(passos: &[Passo]) -> f64 {
    passos.iter().map(|x| if matches!(x, Passo::Toque(_)) { 0.3 } else { 0.1 }).sum()
}

/// Roda com a menor duração que a leitura aceita. Devolve essa duração, quanto a sequência gastou e a folga.
#[track_caller]
fn cabe(texto: &str) -> (i32, f64, f64) {
    let le_com = |d: i32| match le(&format!("duracao {d}\n{texto}")) {
        Ok(lida) => Some(lida),
        Err(e) if e.contains("somam") => None,
        Err(e) => panic!("{e}\n{texto}"),
    };
    let (d, (p, passos)) = (1..=300).find_map(|d| Some((d, le_com(d)?))).expect("cabe em 300 s");
    let mut b = Banca::pronta(false);
    arma_e_roda(&mut b, &p, &passos);
    b.espera(f64::from(d) + 5.0, |b| b.l.estado.is_some_and(|e| e.fase == 5));
    let comecou = b.t();
    assert_eq!(ate_acabar(&mut b, f64::from(d) + 5.0), FIM, "{d}\n{texto}");
    let gasto = b.t() - comecou;
    b.anda(0.3);
    b.parada();
    (d, gasto, folga(&passos))
}

/// A menor duração que a leitura aceita basta para a sequência chegar ao fim, e não passa do que ela gasta por mais que a folga.
#[test]
fn cabe_na_duracao() {
    let cedo = "modo toque\nsubida 10\nligado 5\ndescida 10\nrepouso 3\n";
    // o número é a menor duração que a conta aceita
    let casos: [(i32, &str); 19] = [
        (11, "espera 10"),
        (2, "corrente 1 2\nespera 0.1\n"),
        (7, &(sobe(1) + "espera 1")),
        (19, &format!("modo toque\nligado 1\nrepouso 3\n{}", "toque 1\nespera 0.2\n".repeat(5))),
        (
            17,
            "modo toque\ncanais 1 2\nligado 3\nrepouso 5\ninicio 2 3\ntoque 2\ncorrente 2 2\nespera 1\ntoque 2\nespera 4\nsolta\ntoque 1 2\nespera 1",
        ),
        (
            25,
            &format!(
                "modo toque\nligado 2\ndescida 1\nrepouso 0.5\ntoque 1\ncorrente 1 2\nespera 0.5\nsolta\n{}toque 1\nespera 0.5",
                "toque 1\nespera 0.5\nsolta\n".repeat(8)
            ),
        ),
        (
            13,
            "modo toque\nligado 3\ndescida 8\nrepouso 1\ntoque 1\ncorrente 1 2\nespera 1\nsolta\ntoque 1\nespera 1",
        ),
        // a rampa de descida vem inteira depois de cada solta
        (
            8,
            "modo toque\ncanais 1 2\nligado 2\ndescida 3\nrepouso 1\ntoque 1\ncorrente 1 2\nespera 0.5\ntoque 2\nespera 0.5\ntoque 1\nespera 0.5",
        ),
        // solta no meio da rampa de subida, ou antes de começar: a de descida é mais curta, ou não vem
        (14, &format!("{cedo}{}", "toque 1\nespera 1\nsolta\n".repeat(3))),
        (128, &format!("{cedo}{}", "toque 1\nespera 1\nsolta\n".repeat(22))),
        (
            5,
            "modo toque\ncanais 1 2\nligado 2\ndescida 8\nrepouso 6\ninicio 2 5\ntoque 2\nespera 1\nsolta\ntoque 2\nespera 1",
        ),
        // solta com o canal já descansando: o descanso não começa outra vez
        (13, "modo toque\nligado 1\nrepouso 10\ntoque 1\ncorrente 1 2\nespera 8\nsolta\ntoque 1\nespera 0.5"),
        // dois canais e tempos variados
        (
            12,
            "modo toque\ncanais 1 2\nligado 4\nsubida 0.5\ndescida 1\nrepouso 2\ninicio 2 0\ntoque 1 2\ncorrente 1 2\ncorrente 2 2\nespera 0.3\ntoque 1 2\ncorrente 1 4\ncorrente 2 3\nespera 1.5",
        ),
        (
            25,
            "modo toque\ncanais 1 2\nligado 4\nsubida 0.5\ndescida 4\nrepouso 2\ninicio 2 0.5\ntoque 1 2\ncorrente 1 2\ncorrente 2 1\nespera 0.3\ntoque 1\ncorrente 1 4\nespera 1.5\ntoque 1 2\ncorrente 1 5\ncorrente 2 2\nespera 1\nsolta",
        ),
        (
            17,
            "modo toque\ncanais 1 2\nligado 4\nsubida 0.5\ndescida 1\nrepouso 1\ninicio 2 0\ntoque 1 2\ncorrente 1 1\ncorrente 2 2\nespera 1.5\ntoque 2\ncorrente 2 4\nespera 1.5\ntoque 2\ncorrente 2 1\nespera 1.5",
        ),
        (
            29,
            "modo toque\ncanais 1 2\nligado 4\nsubida 3\ndescida 0.5\nrepouso 3\ninicio 2 0\ntoque 1\ncorrente 1 1\nespera 1.5\ntoque 1\ncorrente 1 1\nespera 1\nsolta\ntoque 1 2\ncorrente 1 2\ncorrente 2 1\nespera 1.5\ntoque 2\ncorrente 2 3\nespera 0.3\nsolta",
        ),
        (
            26,
            "modo toque\ncanais 1 2\nligado 4\nsubida 0.5\ndescida 1\nrepouso 3\ninicio 2 0.5\ntoque 2\ncorrente 2 0\nespera 1.5\ntoque 2\ncorrente 2 2\nespera 1\nsolta\ntoque 2\ncorrente 2 1\nespera 1.5\ntoque 1 2\ncorrente 1 0\ncorrente 2 1\nespera 0.3",
        ),
        (
            11,
            "modo toque\ncanais 1 2\nligado 4\nsubida 0.5\ndescida 0\nrepouso 2\ninicio 2 0.5\ntoque 2\ncorrente 2 2\nespera 1\ntoque 2\ncorrente 2 3\nespera 1.5",
        ),
        (
            33,
            "modo toque\ncanais 1 2\nligado 4\nsubida 0.5\ndescida 4\nrepouso 1\ninicio 2 0\ntoque 1\ncorrente 1 2\nespera 0.3\ntoque 1\ncorrente 1 4\nespera 1\ntoque 1\ncorrente 1 1\nespera 1\ntoque 1\ncorrente 1 2\nespera 1.5",
        ),
    ];
    for (minima, t) in casos {
        let (d, gasto, folga) = cabe(t);
        assert_eq!(d, minima, "{t}");
        assert!(gasto > f64::from(d) - 1.6 - 2.0 * folga, "{d} {gasto} {folga}\n{t}");
    }
    // solta logo depois de vários passos, com a descida bem mais longa do que a subida: cada décimo que a placa leva para responder vale 1 s a mais de descida, e a conta é pelo pior caso
    let vinte = "corrente 1 2\n".repeat(20);
    let (d, ..) = cabe(&format!(
        "modo toque\nsubida 1\nligado 5\ndescida 10\nrepouso 3\ntoque 1\ncorrente 1 2\nespera 2\nsolta\ntoque 1\n{vinte}solta\ntoque 1\nespera 1"
    ));
    assert_eq!(d, 34);
}

#[test]
fn cabe_na_duracao_ao_acaso() {
    let mut r = Sorteio::novo(8);
    for _ in 0..16 {
        let (subida, descida) = (r.escolhe(&[0.5, 0.5, 3.0]), r.escolhe(&[0.0, 0.5, 1.0, 4.0]));
        let (repouso, inicio) = (r.escolhe(&[1, 2, 3]), r.escolhe(&[0.0, 0.5, 1.0]));
        let mut t = format!(
            "modo toque\ncanais 1 2\nligado 4\nsubida {subida}\ndescida {descida}\nrepouso {repouso}\ninicio 2 {inicio}\n"
        );
        let mut ja = [0, 0];
        for _ in 0..2 + r.ate(3) {
            let quem: &[usize] = r.escolhe(&[&[1][..], &[2], &[1, 2]]);
            t += "toque";
            quem.iter().for_each(|c| write!(t, " {c}").unwrap());
            t += "\n";
            for &c in quem {
                let agora = ja[c - 1];
                ja[c - 1] = r.escolhe(&[agora + 2, agora + 1, agora.min(1)]);
                writeln!(t, "corrente {c} {}", ja[c - 1]).unwrap();
            }
            // na rampa de subida, soltar deixa a corrente abaixo do pedido: isso é de `contracao_curta`
            let espera = if subida < 1.0 { r.escolhe(&[0.3, 1.0, 1.5]) } else { r.escolhe(&[3.2, 4.0]) };
            writeln!(t, "espera {espera}").unwrap();
            t += r.escolhe(&["", "", "solta\n"]);
        }
        cabe(&t);
    }
}

// ---- com qualquer texto ----

/// O que passa pela leitura sempre é um programa que a placa aceita, com passos que cabem nele.
#[track_caller]
fn confere(texto: &str) -> bool {
    let Ok((p, passos)) = le(texto) else { return false };
    assert_eq!(p.problema(), None, "{texto}");
    assert!(!passos.is_empty(), "{texto}");
    let esperas: f64 = passos.iter().map(|x| if let Passo::Espera(s) = x { *s } else { 0.0 }).sum();
    assert!(esperas + folga(&passos) <= p.duracao as f64, "{texto}");
    assert!(p.duracao <= 300 && decimos(p.ligado), "{texto}");
    let (mut ja, mut tocou) = ([0; 3], [false; 3]);
    for passo in passos {
        match passo {
            Passo::Corrente(c, k) => {
                assert!(p.canais.contains(&c) && (k == 0 || (100..=5000).contains(&k)), "{texto}");
                assert!(k <= ja[c - 1] + 200, "{texto}");
                assert!(!p.toque || k <= ja[c - 1] || tocou[c - 1], "{texto}");
                ja[c - 1] = k;
            }
            Passo::Toque(canais) => {
                assert!(p.toque && !canais.is_empty(), "{texto}");
                assert!(canais.iter().all(|c| p.canais.contains(c)), "{texto}");
                canais.iter().for_each(|c| tocou[c - 1] = true);
            }
            Passo::Solta => assert!(p.toque, "{texto}"),
            Passo::Espera(s) => assert!(s >= 0.0, "{texto}"),
        }
    }
    true
}

/// Arquivos feitos de linhas que existem, em ordem e quantidade ao acaso, às vezes com uma palavra ou um número fora do lugar.
#[test]
fn qualquer_arquivo() {
    let programa = [
        "modo toque",
        "MODO toque",
        "modo ciclo",
        "canais 1 2 3",
        "canais 2 1",
        "ligado 2",
        "repouso 1,5",
        "subida 0.5",
        "descida 1",
        "inicio 1 0.5",
        "frequencia 35",
        "fase 300",
        "intervalo 100",
        "duracao 60",
        "duracao 5",
    ];
    let passos = [
        "corrente 1 1",
        "corrente 1 2",
        "corrente 1 3,5",
        "corrente 1 0",
        "corrente 2 2",
        "corrente 3 1.255",
        "espera 1",
        "espera 0.3",
        "espera 20",
        "toque 1",
        "toque 2 1",
        "Toque 1 2 3",
        "solta",
    ];
    let palavras =
        ["espera", "corrente", "toque", "armar", "ligado", "canais", "inicio", "ciclo", "\u{a0}", ""];
    let numeros = ["0", "4", "0.05", "2,5555", "51", "99999", "100000", "-1", "nan", "inf", "1e9", ".", "²"];
    let mut r = Sorteio::novo(11);
    let (mut valem, mut nao_valem) = (0, 0);
    for _ in 0..40_000 {
        let mut linhas: Vec<String> = vec![];
        for _ in 0..r.ate(5) {
            linhas.push(r.escolhe(&programa).into());
        }
        for _ in 0..1 + r.ate(7) {
            linhas.push(r.escolhe(&passos).into());
        }
        if r.ate(4) == 0 {
            let i = r.ate(linhas.len());
            linhas[i] = match r.ate(3) {
                0 => format!("{} {}", linhas[i], r.escolhe(&numeros)),
                1 => format!("{} {}", r.escolhe(&palavras), r.escolhe(&numeros)),
                _ => r.escolhe(&palavras).into(),
            };
        }
        let mut texto = String::from(r.escolhe(&["", "", "", "\u{feff}"]));
        for linha in linhas {
            texto += &linha.replace(' ', r.escolhe(&[" ", " ", "\t", "  ", "\u{1f}"]));
            texto += r.escolhe(&["\n", "\n", "\r\n", "\r", "\u{85}", "\u{2028}", " # nota, 1\n"]);
        }
        match confere(&texto) {
            true => valem += 1,
            false => nao_valem += 1,
        }
    }
    assert!(valem > 3000 && nao_valem > 3000, "{valem} {nao_valem}: o teste não prova nada");
}

/// Qualquer texto dá uma resposta ou uma frase, e nunca quebra o programa.
#[test]
fn qualquer_texto() {
    let mut r = Sorteio::novo(12);
    let bom = "\u{feff}modo toque\ncanais 1 2\nligado 2,5\ninicio 2 0.5\ntoque 1\ncorrente 1 2\nespera 1.5\nsolta\n";
    assert!(confere(bom));
    let mut valem = 0;
    for _ in 0..40_000 {
        let bytes = match r.ate(3) {
            0 => {
                let n = r.ate(60);
                r.bytes(n)
            }
            // caracteres de todo o Unicode
            1 => {
                let sorteia = |_| char::from_u32(r.numero() as u32 % 0x11_0000).unwrap_or('\u{fffd}');
                (0..20).map(sorteia).collect::<String>().into_bytes()
            }
            // o arquivo bom com alguns bytes trocados
            _ => {
                let mut b = bom.as_bytes().to_vec();
                for _ in 0..1 + r.ate(4) {
                    let i = r.ate(b.len());
                    b[i] = r.escolhe(&[b'0', b'9', b'.', b' ', b'\n', b'#', b'-', 0, 0xff]);
                }
                b
            }
        };
        let texto = String::from_utf8_lossy(&bytes);
        valem += u32::from(confere(&texto));
        if let Err(e) = le(&texto) {
            assert!(e.ends_with('.') && !e.contains('\n'), "{e}");
        }
    }
    assert!(valem > 100, "{valem}");
    // linhas e números sem fim
    assert!(!confere(&"corrente 1 2\ncorrente 1 0\n".repeat(50_000)));
    assert!(!confere(&"9".repeat(1_000_000)));
    assert!(!confere(&format!("espera {}", "9".repeat(1_000_000))));
    assert!(!confere(&"\u{feff}".repeat(100_000)));
}
