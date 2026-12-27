//! A barra de corrente e os botões ao lado dela: o que a pessoa escolhe, quando e quanto a placa recebe.

mod comum;

use comum::{Banca, Sorteio, no_ciclo, resposta};
use nucleo::ligacao::{Modo, Programa};
use nucleo::{quadro as q, textos};
use std::collections::HashMap;

const LIMITE: &str = "canal 1 chegou ao limite de tensão";

/// Canais 1 e 2 ligados quase o tempo todo.
fn continuo() -> Programa {
    Programa { ligado: 20.0, repouso: 0.0, ..no_ciclo() }
}
/// O mesmo, para um teste comprido.
fn longo() -> Programa {
    Programa { ligado: 60.0, repouso: 0.0, duracao: 290, ..no_ciclo() }
}
fn ativa(p: Programa) -> Banca {
    Banca::em_sessao(false, &p)
}
/// O destino do canal 1 acabou, e a placa ficou com esta corrente.
fn chegou(b: &Banca, valor: i32) -> bool {
    b.cabo.alvo(1) == valor && b.l.destino[0].is_none()
}
/// A mão no canal 1, passando por estes pontos.
#[track_caller]
fn mao(b: &mut Banca, pontos: &[i32]) {
    assert!(b.pega(1), "{}", b.situacao());
    for &p in pontos {
        assert!(b.leva(1, p), "{p}");
    }
}
/// A placa recusa a ordem que espera há mais tempo.
fn nega(b: &mut Banca, resultado: u8) {
    let conta = b.cabo.a_caminho()[0].conta;
    let extra = u32::from([10, 15].contains(&resultado));
    b.finge(q::RESPOSTA, &resposta(q::CORRENTE, resultado, conta, extra));
}

#[test]
fn sobe_aos_poucos() {
    let mut b = ativa(continuo());
    assert!(!b.leva(1, 2000), "sem pegar, nada");
    assert!(!b.pega(3), "canal fora do ensaio");
    let n = b.cabo.quantas();
    b.arrasta(1, 2000);
    let t = b.cabo.ms();
    assert_eq!((b.l.ponto(1), b.canal(1).pedida), (2000, 0));
    let (mut antes, mut subiu) = (0, vec![]);
    while b.cabo.alvo(1) < 2000 {
        b.volta();
        let a = b.cabo.alvo(1);
        assert!(a - antes <= if antes > 0 { 50 } else { 100 });
        if a > antes {
            subiu.push(b.cabo.ms());
        }
        antes = a;
        assert!(b.cabo.a_caminho().len() <= 1);
        assert!(b.cabo.ms() - t < 5000);
    }
    assert!(b.cabo.ms() - t >= 3800, "5 mA por segundo");
    assert!(subiu.windows(2).all(|x| x[1] - x[0] >= 80), "{subiu:?}");
    b.anda(0.3);
    assert_eq!((b.l.destino[0], b.canal(1).pedida, b.canal(1).agora), (None, 2000, 2000));
    assert_eq!(b.cabo.vezes(q::CORRENTE, n), 39);
    b.anda(3.0);
    assert_eq!(b.cabo.alvo(1), 2000);

    // para baixo na hora, no máximo uma ordem a cada 100 ms, e a última sempre
    assert!(b.pega(1));
    let n = b.cabo.quantas();
    for k in (500..=1950).rev().step_by(50) {
        assert!(b.leva(1, k));
        b.volta();
    }
    b.larga(1);
    b.espera(0.2, |b| b.cabo.alvo(1) == 500);
    assert!(b.cabo.vezes(q::CORRENTE, n) <= 8);
    b.anda(1.0);
    assert!(chegou(&b, 500));
    for (pede, fica) in [(40, 0), (60, 100), (330, 350), (320, 300), (9000, 5000), (-5, 0)] {
        mao(&mut b, &[pede]);
        assert_eq!(b.l.ponto(1), fica, "{pede}");
    }
    b.anda(0.3);
    assert_eq!(b.cabo.alvo(1), 0);
    assert_eq!(b.disse("sobe") + b.disse("maior"), 0);
    b.limpa();
}

#[test]
fn so_sobe_no_tempo_ligado() {
    let mut b = ativa(Programa { subida: 0.5, descida: 0.5, ..no_ciclo() });
    b.arrasta(1, 4000);
    let (mut antes, mut fora, t) = (b.cabo.alvo(1), 0, b.cabo.ms());
    while b.cabo.alvo(1) < 4000 {
        b.volta();
        fora = if b.cabo.bits(1) & 4 != 0 { 0 } else { fora + 20 };
        let a = b.cabo.alvo(1);
        assert!(a <= antes || fora <= 300, "{fora}");
        antes = a;
        assert!(b.cabo.ms() - t < 25_000);
    }
    assert!(b.cabo.ms() - t > 9000, "coube em uma contração só");
    b.limpa();
}

/// A placa já zerou o canal e a tela ainda não sabe: arrastar para 2 mA não pode virar uma subida de zero a 2 mA.
#[test]
fn baixa_quando_a_carga_acaba_de_soltar() {
    let solta = |b: &Banca| b.cabo.bits(1) & 2 != 0;
    let mut b = ativa(longo());
    let mut cegas = 0;
    for k in 0..8 {
        b.cabo.diz(&["ohms 1 470"]);
        b.anda(0.3);
        b.arrasta(1, 1200);
        b.espera(9.0, |b| b.cabo.alvo(1) == 1200);
        b.anda(0.6 + 0.04 * f64::from(k));
        b.cabo.diz(&["ohms 1 0"]);
        b.espera(2.0, |b| solta(b));
        let n = b.d.avisos.len();
        if !b.canal(1).solto {
            cegas += 1;
            b.arrasta(1, 150 + 10 * (k % 6));
            b.volta();
            assert_eq!(b.cabo.alvo(1), 0, "{k}");
        }
        b.anda(1.0);
        assert_eq!(
            (b.cabo.alvo(1), solta(&b), b.canal(1).solto, b.l.destino[0]),
            (0, true, true, None),
            "{k}"
        );
        assert_eq!(b.d.avisos[n..], [""; 0], "{k}");
    }
    assert!(cegas > 3);
    b.limpa();

    // a notícia se perdeu no cabo, e a placa já respondeu a uma ordem do outro canal: a corrente cita o ESTADO que está na tela, e não essa resposta
    for pede in [150, 200] {
        let mut b = ativa(Programa { ligado: 60.0, ..continuo() });
        b.arrasta(1, 1200);
        b.espera(9.0, |b| b.cabo.alvo(1) == 1200);
        b.anda(0.6);
        b.cabo.perde(&[q::ESTADO]);
        b.cabo.diz(&["ohms 1 0"]);
        b.espera(0.6, |b| solta(b));
        // com o ESTADO que conta que soltou já perdido
        b.anda(0.26);
        assert!(b.corrente(2, 100));
        b.espera(0.1, |b| !b.l.esperando());
        let do_estado = b.cabo.ultima(q::ESTADO).unwrap().quadro.conta;
        assert!(b.cabo.da_placa() > do_estado);
        assert!(!b.canal(1).solto);
        b.arrasta(1, pede);
        b.anda(0.06);
        b.cabo.perde(&[]);
        b.anda(1.0);
        assert_eq!(
            (b.cabo.alvo(1), solta(&b), b.canal(1).solto, b.l.destino[0]),
            (0, true, true, None),
            "{pede}"
        );
        b.limpa();
    }

    // um ensaio que baixa o canal nesse instante acaba dizendo o que houve
    let mut b = ativa(Programa { ligado: 60.0, ..continuo() });
    b.arrasta(1, 1200);
    b.espera(9.0, |b| b.cabo.alvo(1) == 1200);
    b.anda(0.6);
    b.cabo.diz(&["ohms 1 0"]);
    b.espera(2.0, |b| solta(b));
    assert!(!b.canal(1).solto);
    b.d.ganchos.clear();
    assert!(b.corrente(1, 200));
    b.anda(0.06);
    assert_eq!((&b.d.ganchos[..], b.cabo.alvo(1)), (&[comum::Gancho::Avisou(0, 2)][..], 0));
}

/// Duas descidas seguidas, e a segunda ainda espera a vez quando a contração acaba.
/// A 2 pulsos por segundo o último pulso foi mais fraco, e a placa guarda menos que o ponto. Ele não vira subida na contração seguinte.
#[test]
fn descida_que_esperava_a_vez() {
    let mut viu = 0;
    for k in 0..12 {
        let mut b = ativa(Programa { toque: true, frequencia: 2, ligado: 2.0, repouso: 1.0, ..no_ciclo() });
        b.anda(0.04 * f64::from(k % 6));
        assert!(b.toca(&[1]));
        b.espera(0.4, |b| b.cabo.bits(1) & 4 != 0);
        let comecou = b.cabo.ms();
        b.espera(0.4, |b| b.canal(1).puxa);
        b.arrasta(1, 3000);
        let falta = 1930 + 20 * (k / 6) - (b.cabo.ms() - comecou) as i32;
        b.anda(f64::from(falta) / 1000.0);
        let v = b.canal(1).pedida;
        mao(&mut b, &[v - 50]);
        b.volta();
        assert!(b.leva(1, v - 100));
        b.larga(1);
        b.anda(0.8);
        let ficou = b.cabo.alvo(1);
        if ficou >= v - 100 {
            continue;
        }
        viu += 1;
        assert_eq!(b.l.destino[0], None, "{k}");
        b.espera(9.0, |b| b.pronto(&[1]));
        assert!(b.toca(&[1]));
        b.anda(1.8);
        assert!(b.cabo.alvo(1) <= ficou, "{k}");
        b.limpa();
    }
    assert!(viu > 8, "{viu}");
}

#[test]
fn dois_canais() {
    let mut b = ativa(continuo());
    let alvos = |b: &Banca| (b.cabo.alvo(1), b.cabo.alvo(2));
    b.arrasta(1, 1500);
    b.arrasta(2, 1000);
    b.anda(1.0);
    assert!((b.cabo.alvo(1) - b.cabo.alvo(2)).abs() <= 100);
    b.espera(6.0, |b| alvos(b) == (1500, 1000));
    // os botões do outro canal não perdem o clique por causa das ordens da barra
    b.arrasta(1, 4000);
    for k in 0..12 {
        b.anda(0.02 * f64::from(k % 6 + 1));
        assert!(b.pode(5));
        let v = b.canal(2).pedida;
        assert!(b.passo(2, Some(50)));
        b.espera(0.1, |b| b.canal(2).pedida == v + 50);
    }
    // resposta lenta: uma ordem por vez, um passo de cada canal
    for c in [1, 2] {
        b.passo(c, None);
    }
    b.anda(0.5);
    b.cabo.ida.set(60);
    b.cabo.volta.set(60);
    b.arrasta(1, 4000);
    b.arrasta(2, 4000);
    b.ate(4.0, |b| {
        assert!(b.cabo.a_caminho().len() <= 1);
        assert!((b.cabo.alvo(1) - b.cabo.alvo(2)).abs() <= 100);
        false
    });
    assert!(b.cabo.alvo(1) > 500);
    b.limpa();
}

#[test]
fn ordem_recusada() {
    let sobe = || {
        let mut b = ativa(continuo());
        b.cabo.volta.set(60);
        b.arrasta(1, 3000);
        b.anda(0.5);
        b.espera(0.3, |b| b.l.esperando());
        b
    };
    for r in (0..=255).filter(|&r| textos::resultado(r).is_some()) {
        let mut b = sobe();
        let n = b.d.avisos.len();
        nega(&mut b, r);
        assert_eq!(b.l.destino[0], (r == 18).then_some(3000), "{r}");
        assert_eq!(b.d.avisos.len() - n, usize::from(![2, 4, 18].contains(&r)), "{r}");
        if [10, 15].contains(&r) {
            assert!(b.d.avisos.last().unwrap().contains(LIMITE));
        }
        b.limpa();
    }

    // no limite, sem largar: a mão que continua subindo não pede mais nada, mesmo antes de o ESTADO contar. Pegar de novo vale
    let mut b = sobe();
    mao(&mut b, &[3000]);
    nega(&mut b, 10);
    let tem = b.canal(1).pedida;
    assert!(b.leva(1, 3500));
    assert_eq!((b.l.ponto(1), b.canal(1).saturado), (tem, false));
    b.larga(1);
    mao(&mut b, &[3500]);
    assert_eq!(b.l.ponto(1), 3500);
    b.limpa();

    // a mão já está mais embaixo, e essa descida esperava a vez: ela sai na hora, qualquer que seja a recusa
    for r in [3, 10, 15, 18] {
        let mut b = sobe();
        mao(&mut b, &[200, 100]);
        assert_eq!(b.menor(1), 200);
        nega(&mut b, r);
        assert_eq!(b.menor(1), 100, "{r}");
        b.anda(0.5);
        assert!(chegou(&b, 100), "{r}: {}", b.situacao());
        b.limpa();
    }

    // a placa já tem menos do que esta descida pedia: a tela não volta para o valor de antes
    for r in [10, 15, 18] {
        let mut b = ativa(continuo());
        b.arrasta(1, 2000);
        b.espera(8.0, |b| chegou(b, 2000));
        b.cabo.volta.set(60);
        mao(&mut b, &[900]);
        assert_eq!(b.canal(1).pedida, 2000);
        nega(&mut b, r);
        assert_eq!(b.canal(1).pedida, 900, "{r}");
        b.limpa();
    }

    // por um botão a recusa aparece, menos quando a carga soltou: o ESTADO conta
    for (extra, conta) in [(0, 1), (2, 0)] {
        let mut b = ativa(continuo());
        assert!(b.corrente(1, 200));
        let n = b.d.avisos.len();
        b.responde(q::CORRENTE, 2, extra);
        assert_eq!(b.d.avisos.len() - n, conta, "{extra}");
    }
}

/// A mão baixa a barra perto da hora em que a placa chega ao limite de tensão, com um passo da subida ainda no cabo: a corrente vai para onde a mão foi.
#[test]
fn descida_no_limite() {
    let no_limite = |b: &Banca| b.cabo.bits(1) & 1 != 0;
    for atraso in [0, 40, 80] {
        let mut b = ativa(longo());
        b.cabo.diz(&["ohms 1 2400"]);
        b.cabo.ida.set(atraso);
        b.cabo.volta.set(atraso);
        let mut sabia = 0;
        for k in 0..9 {
            let quem = (atraso, k);
            mao(&mut b, &[4000]);
            b.espera(15.0, |b| no_limite(b));
            b.anda(0.04 * k as f64);
            sabia += usize::from(b.canal(1).saturado);
            assert!(b.leva(1, 900) && b.leva(1, 500), "{quem:?}");
            b.larga(1);
            b.anda(0.7);
            assert!(chegou(&b, 500) && !b.canal(1).saturado, "{quem:?}: {}", b.situacao());
            // o mesmo, sem largar: a mão que volta para cima não sobe mais nada
            mao(&mut b, &[4000]);
            b.espera(15.0, |b| no_limite(b));
            b.anda(0.04 * k as f64);
            assert!(b.leva(1, 500));
            b.anda(0.7);
            assert!(b.leva(1, 1200));
            b.anda(1.6);
            assert_eq!(b.cabo.alvo(1), 500, "{quem:?}");
            b.larga(1);
            assert_eq!(b.disse(LIMITE), 2 * k + 2, "um limite, uma linha");
        }
        assert!((1..9).contains(&sabia), "{sabia}");
        b.limpa();
    }

    // com a barra parada na mão: a tela mostra o que ficou, e dali em diante ela só baixa, até ser pega de novo
    let mut b = ativa(Programa { ligado: 60.0, ..continuo() });
    b.cabo.diz(&["ohms 1 2400"]);
    mao(&mut b, &[4000]);
    b.espera(15.0, |b| b.canal(1).saturado);
    b.anda(0.4);
    let v = b.cabo.alvo(1);
    assert_eq!(b.l.ponto(1), v);
    for (pede, fica) in [(4500, v), (800, 800), (3000, 800), (600, 600)] {
        assert!(b.leva(1, pede), "{pede}");
        b.anda(0.8);
        assert_eq!((b.cabo.alvo(1), b.l.ponto(1)), (fica, fica), "{pede}");
    }
    b.larga(1);
    b.arrasta(1, 1000);
    b.anda(1.5);
    assert_eq!((b.cabo.alvo(1), b.disse(LIMITE)), (1000, 1));

    let ate_o_limite = |b: &mut Banca, ponto| {
        b.larga(1);
        mao(b, &[ponto]);
        b.espera(15.0, |b| b.canal(1).saturado);
        b.anda(0.4);
    };
    // também com a corrente já no ponto quando o limite chega
    for ponto in [1550, 1600, 4000] {
        ate_o_limite(&mut b, ponto);
        for (pede, fica) in [(1000, 1000), (1400, 1000)] {
            assert!(b.leva(1, pede));
            b.anda(1.5);
            assert_eq!(b.cabo.alvo(1), fica, "{ponto} {pede}");
        }
        // pegar de novo, ainda no limite, vale para os dois lados
        ate_o_limite(&mut b, ponto);
        b.larga(1);
        assert!(b.pega(1));
        b.anda(0.5);
        for pede in [1000, 1400] {
            assert!(b.leva(1, pede));
            b.anda(1.5);
            assert_eq!(b.cabo.alvo(1), pede, "{ponto}");
        }
    }
    assert_eq!(b.disse(LIMITE), 7);
    b.limpa();
}

/// No limite de tensão a mão baixa e volta um pouco para cima sem soltar, antes de a tela saber: a corrente fica embaixo, e o registro ganha uma linha. Pegando de novo, sobe.
#[test]
fn no_limite_a_mao_que_volta() {
    for (ida, volta) in [(0, 0), (10, 10), (20, 20), (60, 60)] {
        let mut b = ativa(longo());
        b.cabo.diz(&["ohms 1 2400"]);
        b.cabo.ida.set(ida);
        b.cabo.volta.set(volta);
        let mut cegas = 0;
        for k in 0..9 {
            let quem = (ida, k);
            let n = b.d.avisos.len();
            mao(&mut b, &[4000]);
            b.espera(15.0, |b| b.cabo.bits(1) & 1 != 0);
            b.anda(0.04 * f64::from(k % 3));
            cegas += usize::from(!b.canal(1).saturado);
            assert!(b.leva(1, 500));
            b.anda(0.02 * f64::from(k / 3));
            assert!(b.leva(1, 1200));
            b.ate(1.5, |b| {
                let sobrou = b.l.destino[0].is_some_and(|d| d > b.menor(1));
                assert!(
                    b.pode_escolher(1) || !sobrou,
                    "{quem:?}: a tela já sabe do limite, e sobrou um ponto de subida"
                );
                false
            });
            assert!(chegou(&b, 500), "{quem:?}: {}", b.situacao());
            assert_eq!((b.l.ponto(1), b.l.presa(1)), (500, true), "{quem:?}");
            let disse = &b.d.avisos[n..];
            assert!(disse.len() == 1 && disse[0].contains(LIMITE), "{quem:?}: {disse:?}");
            b.larga(1);
            assert!(!b.l.presa(1));
            b.arrasta(1, 900);
            b.espera(1.5, |b| b.cabo.alvo(1) == 900);
        }
        assert!(cegas > 3, "{ida}");
        b.limpa();
    }

    // o ensaio acaba com a barra ainda na mão: daí em diante soltar e pegar de novo não faz subir
    let mut b = ativa(Programa { descida: 3.0, duracao: 12, ..continuo() });
    b.cabo.diz(&["ohms 1 2400"]);
    mao(&mut b, &[4000]);
    b.espera(9.0, |b| b.cabo.bits(1) & 1 != 0);
    assert!(b.leva(1, 500));
    b.anda(0.6);
    assert!(b.l.presa(1));
    b.espera(9.0, |b| b.estado().fase == 6);
    assert!(b.l.pode_arrastar(1) && !b.l.presa(1));
    b.larga(1);
    b.limpa();
}

/// Durante a contração a mão baixa bastante e, antes de a placa responder, volta um pouco: a corrente termina onde a mão parou.
#[test]
fn desce_e_volta_um_pouco() {
    for cabo in [20, 60] {
        let mut b = ativa(longo());
        b.cabo.ida.set(cabo);
        b.cabo.volta.set(cabo);
        for k in 0..6 {
            b.arrasta(1, 2000);
            b.espera(9.0, |b| chegou(b, 2000));
            mao(&mut b, &[1000]);
            b.anda(0.02 * f64::from(k % 3));
            assert!(b.leva(1, 1400));
            assert_eq!(b.l.ponto(1), 1400);
            if k % 2 == 1 {
                b.larga(1);
            }
            b.anda(2.0);
            assert_eq!((b.cabo.alvo(1), b.l.ponto(1)), (1400, 1400), "{cabo} {k}");
            b.larga(1);
        }
        b.limpa();
    }
}

/// "−" ou "+" logo depois de a placa chegar ao limite, antes de a tela saber: o registro fala do limite, uma vez, e nunca de uma subida que a pessoa não pediu.
#[test]
fn botao_perto_do_limite() {
    let mut cegas = 0;
    for frequencia in [5, 10, 20] {
        for quanto in [-50, 50] {
            let mut b = ativa(Programa { frequencia, ..longo() });
            b.cabo.diz(&["ohms 1 2400"]);
            b.arrasta(1, 4500);
            b.espera(20.0, |b| b.cabo.bits(1) & 1 != 0);
            b.desiste(1);
            b.volta();
            let n = b.d.avisos.len();
            let cega = !b.canal(1).saturado;
            let foi = b.passo(1, Some(quanto));
            cegas += usize::from(cega && foi);
            b.anda(0.6);
            let disse = &b.d.avisos[n..];
            assert_eq!(disse.len(), usize::from(cega), "{frequencia} {quanto}: {disse:?}");
            assert!(disse.iter().all(|a| a.contains(LIMITE)), "{disse:?}");
            b.limpa();
        }
    }
    assert!(cegas > 3);

    // cabo lento e vários cliques: o ESTADO que conta o limite passa na frente da recusa do "+"
    let mut recusas = 0;
    for (frequencia, volta) in [(5, 60), (10, 60), (20, 60), (10, 0)] {
        let mut b = ativa(Programa { frequencia, ..longo() });
        b.cabo.diz(&["ohms 1 2400"]);
        b.cabo.volta.set(volta);
        for k in 0..6 {
            b.arrasta(1, 1000);
            b.espera(9.0, |b| chegou(b, 1000) && !b.canal(1).saturado);
            let (n, antes) = (b.d.avisos.len(), b.cabo.chegou().len());
            let fim = b.cabo.ms() + 30_000;
            while !b.canal(1).saturado && b.cabo.ms() < fim {
                b.passo(1, Some(50));
                b.anda(0.1 + 0.02 * f64::from(k));
            }
            b.anda(0.6);
            let chegou = b.cabo.chegou();
            let respostas = chegou[antes..].iter().filter(|x| x.quadro.tipo == q::RESPOSTA);
            recusas += respostas.filter(|x| [10, 15].contains(&x.quadro.dados[1])).count();
            let disse = &b.d.avisos[n..];
            assert!(disse.len() == 1 && disse[0].contains(LIMITE), "{frequencia} {volta} {k}: {disse:?}");
        }
        b.limpa();
    }
    assert!(recusas > 6, "{recusas}");

    // "Soltar" no meio da subida, e logo "−": a placa já tinha guardado menos, e ninguém errou
    for espera in [0.3, 0.6, 0.9, 1.2] {
        let mut b = ativa(Programa { toque: true, subida: 2.0, ligado: 3.0, repouso: 1.0, ..no_ciclo() });
        assert!(b.toca(&[1]));
        b.espera(3.0, |b| b.canal(1).puxa);
        b.arrasta(1, 1500);
        b.anda(espera);
        let n = b.d.avisos.len();
        assert!(b.toca(&[]));
        b.anda(0.04);
        assert!(b.passo(1, Some(-50)));
        b.anda(0.6);
        assert_eq!(b.d.avisos[n..], [""; 0], "{espera}");
        b.limpa();
    }
}

/// A contração foi solta no meio da subida, e a placa guardou menos do que a tela ainda mostra. Quem baixa a barra nesse instante não quer subir: nem na contração seguinte, nem com a mão ainda nela.
#[test]
fn ponto_de_baixar_nao_sobe() {
    for na_mao in [false, true] {
        let mut viu = 0;
        for cabo in [0, 40] {
            let p = Programa { toque: true, subida: 3.0, ligado: 5.0, descida: 0.5, repouso: 1.0, ..longo() };
            let mut b = ativa(p);
            b.cabo.ida.set(cabo);
            b.cabo.volta.set(cabo);
            for k in 0..10 {
                b.espera(9.0, |b| b.pronto(&[1]));
                b.passo(1, None);
                b.anda(0.4);
                assert!(b.toca(&[1]));
                b.espera(1.0, |b| b.canal(1).puxa);
                b.arrasta(1, 3000);
                b.anda(1.5 + 0.04 * f64::from(k));
                let pediu = b.canal(1).pedida;
                assert!(b.toca(&[]));
                b.anda(0.04);
                if b.canal(1).pedida != pediu || pediu < 400 {
                    continue;
                }
                let ponto = pediu - 200;
                mao(&mut b, &[ponto]);
                if !na_mao {
                    b.larga(1);
                }
                b.anda(1.0);
                let mut ficou = b.cabo.alvo(1);
                if ficou >= ponto {
                    b.larga(1);
                    continue;
                }
                viu += 1;
                let quem = (cabo, k, ponto);
                assert_eq!((b.l.ponto(1), b.l.destino[0]), (ficou, None), "{quem:?}");
                if na_mao {
                    assert!(b.leva(1, ponto + 100));
                    assert!(b.l.ponto(1) <= ficou);
                    b.larga(1);
                    b.anda(0.4);
                    ficou = b.cabo.alvo(1);
                }
                b.espera(9.0, |b| b.pronto(&[1]));
                assert!(b.toca(&[1]));
                b.anda(4.0);
                assert!(b.cabo.alvo(1) <= ficou, "{quem:?}");
            }
            b.limpa();
        }
        assert!(viu > 4, "{na_mao} {viu}");
    }
}

#[test]
fn botoes_desfazem_a_barra() {
    let mut b = ativa(continuo());
    for quanto in [Some(-50), None] {
        b.arrasta(1, 3000);
        b.espera(3.0, |b| b.cabo.alvo(1) >= 800);
        let v = b.menor(1);
        assert!(b.passo(1, quanto));
        assert!(!b.leva(1, 3000));
        b.anda(3.0);
        assert_eq!(b.cabo.alvo(1), quanto.map_or(0, |q| v + q));
    }
    b.arrasta(1, 1000);
    b.anda(0.3);
    assert!(b.passo(1, Some(50)) && b.passo(1, Some(50)));
    assert_eq!(b.l.ponto(1), 1100);
    b.anda(4.0);
    assert_eq!(b.cabo.alvo(1), 1100);
    b.arrasta(1, 5000);
    assert!(b.passo(1, Some(50)));
    assert_eq!(b.l.ponto(1), 5000);
    assert!(b.corrente(1, 300), "uma ordem direta também");
    b.anda(2.0);
    assert_eq!(b.cabo.alvo(1), 300);

    // o mouse foi tomado: nada mais sobe, e a descida que faltava sai
    b.arrasta(1, 3000);
    b.anda(1.0);
    b.desiste(1);
    b.anda(0.1);
    let v = b.cabo.alvo(1);
    b.anda(2.0);
    assert_eq!(b.cabo.alvo(1), v);
    mao(&mut b, &[400, 200]);
    b.desiste(1);
    b.anda(0.1);
    assert!(chegou(&b, 200));

    // com ordens a caminho, vale a menor: um passo da subida que já saiu não fica, e o dedo que voltou um pouco para cima não sobe a corrente depois de largar
    let casos =
        [(1000, [2000, 1000], 1000), (0, [2000, 0], 0), (2000, [500, 600], 500), (2000, [500, 1900], 500)];
    for (de, leva, fica) in casos {
        let mut b = ativa(continuo());
        if de > 0 {
            b.arrasta(1, de);
        }
        b.espera(8.0, |b| chegou(b, de) && !b.l.esperando());
        b.anda(0.3);
        b.cabo.ida.set(40);
        b.cabo.volta.set(40);
        let antes = b.cabo.ms();
        assert!(b.pega(1));
        for v in leva {
            assert!(b.leva(1, v));
            b.volta();
        }
        assert_eq!(b.correntes_a_caminho(1).len(), 1, "{leva:?}");
        b.desiste(1);
        let mut maior = 0;
        b.ate(1.0, |b| {
            if b.cabo.ms() - antes > 200 {
                maior = maior.max(b.cabo.alvo(1));
            }
            false
        });
        assert!(chegou(&b, fica) && maior == fica, "{leva:?}: {maior} {}", b.situacao());
        b.limpa();
    }
}

/// A última descida ainda esperava a vez: "−" conta a partir dela, "Soltar" a manda antes, e de zero "+" pede 1 mA.
#[test]
fn descida_que_faltava() {
    // os ESTADO param de chegar: a descida sai antes de a tela ficar sem notícia
    for c in [1, 2] {
        let mut b = ativa(continuo());
        b.arrasta(c, 1500);
        b.espera(6.0, |b| b.cabo.alvo(c) == 1500);
        b.anda(0.5);
        b.cabo.perde(&[q::ESTADO]);
        b.espera(1.2, |b| b.l.sem_noticia(b.t() + 0.05));
        assert!(b.pega(c) && b.leva(c, 900) && b.leva(c, 300));
        b.espera(0.09, |b| b.l.estado.is_none());
        b.anda(0.1);
        assert_eq!(b.cabo.alvo(c), 300);
    }

    let mut b = ativa(continuo());
    b.arrasta(1, 2000);
    b.espera(6.0, |b| chegou(b, 2000));
    mao(&mut b, &[1500, 500]);
    assert!(b.passo(1, Some(-50)));
    b.anda(0.5);
    assert!(chegou(&b, 450));
    b.arrasta(1, 0);
    assert!(b.passo(1, Some(50)));
    assert_eq!(b.l.ponto(1), 100);
    b.anda(1.5);
    assert_eq!(b.cabo.alvo(1), 100);
    b.limpa();

    // desceu, voltou um pouco com a ordem ainda a caminho, e o Windows tomou o mouse: fica a descida, e nada sobe
    let mut b = ativa(continuo());
    b.arrasta(1, 2000);
    b.espera(6.0, |b| chegou(b, 2000));
    b.cabo.ida.set(200);
    b.cabo.volta.set(200);
    b.anda(1.0);
    mao(&mut b, &[800, 1000]);
    b.desiste(1);
    b.anda(1.5);
    assert!(chegou(&b, 800));
    b.limpa();

    let mut b = ativa(Programa { ligado: 6.0, repouso: 2.0, toque: true, ..no_ciclo() });
    assert!(b.toca(&[1]));
    b.arrasta(1, 1000);
    b.espera(5.0, |b| chegou(b, 1000));
    mao(&mut b, &[800, 300]);
    assert!(b.toca(&[]));
    b.anda(1.0);
    assert!(chegou(&b, 300) && !b.l.contraindo(1));
    b.limpa();
}

/// As respostas chegam e os ESTADO não: a tela não sabe se o canal puxa, e nada mais sobe. Uma falha curta só faz esperar.
#[test]
fn sem_estado_nao_sobe() {
    for (falha, volta) in [(0.7, true), (3.0, false)] {
        let mut b = ativa(continuo());
        b.arrasta(1, 4000);
        b.anda(1.0);
        b.cabo.perde(&[q::ESTADO]);
        b.anda(0.65);
        let v = b.cabo.alvo(1);
        assert!(v > 500);
        b.anda(falha - 0.65);
        assert!(b.cabo.alvo(1) <= v);
        b.cabo.perde(&[]);
        b.anda(3.0);
        assert_eq!(b.cabo.alvo(1) > v + 500, volta, "{falha}");
        assert_eq!(b.l.destino[0], volta.then_some(4000));
    }
}

/// Só o ESTADO se perde, e a RESPOSTA de cada degrau continua chegando: com o último ESTADO há mais de 0,6 s, nenhum degrau sai.
#[test]
fn a_subida_para_0_6_s_depois_do_ultimo_estado() {
    let mut ultimos = vec![];
    // o ESTADO vem a cada 250 ms: ele falta em pontos diferentes entre um e outro
    for k in 0..18 {
        let mut b = ativa(continuo());
        b.arrasta(1, 4000);
        b.anda(0.5 + 0.02 * f64::from(k));
        b.cabo.perde(&[q::ESTADO]);
        let (n, visto) = (b.cabo.quantas(), b.cabo.ultima(q::ESTADO).expect("já veio algum").ms);
        b.anda(1.5);
        let mandou = b.cabo.mandou();
        let ultimo = mandou[n..].iter().rfind(|x| x.quadro.tipo == q::CORRENTE);
        ultimos.extend(ultimo.map(|x| x.ms - visto));
    }
    assert!(ultimos.len() == 18 && ultimos.iter().all(|ms| (400..=600).contains(ms)), "{ultimos:?}");
}

/// A janela sai da frente com duas barras na mão e uma descida por mandar em cada: elas saem na ordem dos canais.
#[test]
fn ao_sair_da_frente_os_canais_descem_em_ordem() {
    let mut b = ativa(continuo());
    for c in [1, 2] {
        b.arrasta(c, 800);
        b.espera(5.0, |b| b.cabo.alvo(c) == 800);
    }
    b.anda(0.5);
    for c in [2, 1] {
        assert!(b.pega(c) && b.leva(c, 700) && b.leva(c, 600));
    }
    let n = b.cabo.quantas();
    b.sai();
    let mandou = b.cabo.mandou();
    let ordens = mandou[n..].iter().filter(|x| x.quadro.tipo == q::CORRENTE);
    assert_eq!(ordens.map(|x| x.quadro.dados[4]).collect::<Vec<_>>(), [0, 1]);
}

/// Parar, largar o comando, cabo mudo, PC que dormiu, botão da placa e fim do ensaio: nada sobe quando tudo volta.
#[test]
fn nao_sobra_para_depois() {
    let mudo = |b: &mut Banca| {
        b.cabo.corta.set(true);
        b.anda(1.1);
        assert_eq!(b.l.estado, None);
        b.cabo.corta.set(false);
    };
    let botao = |b: &mut Banca| {
        b.cabo.diz(&["parada 1"]);
        b.anda(0.5);
        b.cabo.diz(&["parada 0"]);
    };
    type Causa<'a> = (&'a str, &'a dyn Fn(&mut Banca));
    let causas: [Causa; 6] = [
        ("para", &Banca::para),
        ("larga", &Banca::solta),
        ("mudo", &mudo),
        ("dormiu", &|b| b.trava(1200)),
        ("dormiu muito", &|b| b.trava(2500)),
        ("botao", &botao),
    ];
    for (nome, causa) in causas {
        let mut b = ativa(continuo());
        b.arrasta(1, 4000);
        assert!(b.pega(2) && b.leva(2, 4000));
        b.anda(1.0);
        causa(&mut b);
        assert_eq!(b.l.destino, [None; 3], "{nome}");
        assert!(!b.leva(2, 4000), "{nome}");
        let a = b.cabo.alvo(1);
        b.anda(3.0);
        assert!(b.cabo.alvo(1) <= a, "{nome}");
        if ["mudo", "dormiu"].contains(&nome) && b.estado().em_sessao() {
            b.para();
        }
        b.anda(2.0);
        b.parada();
        if b.l.modo != Modo::Comando {
            b.comanda();
            b.espera(5.0, |b| b.l.modo == Modo::Comando && b.l.estado.is_some());
        }
        b.ensaia(&continuo());
        b.anda(4.0);
        assert_eq!((b.cabo.alvo(1), b.cabo.alvo(2)), (0, 0), "{nome}");
        assert!(!b.leva(2, 4000), "{nome}");
    }

    let mut b = ativa(no_ciclo());
    b.espera(6.0, |b| !b.canal(1).ligado);
    b.anda(0.3);
    b.arrasta(1, 4000);
    b.anda(0.3);
    assert_eq!((b.l.ponto(1), b.l.esperando()), (4000, false));
    b.cabo.corta.set(true);
    b.espera(1.1, |b| b.l.estado.is_none());
    b.cabo.corta.set(false);
    assert_eq!(b.l.destino[0], None, "calou no repouso, sem ordem a caminho");
    b.espera(0.4, |b| b.l.estado.is_some());
    assert!(b.estado().em_sessao());
    b.anda(8.0);
    assert_eq!(b.cabo.alvo(1), 0);
    b.limpa();

    let mut b = ativa(Programa { descida: 3.0, duracao: 4, ..continuo() });
    mao(&mut b, &[5000]);
    b.espera(6.0, |b| b.estado().fase == 6);
    assert_eq!(b.l.destino[0], None);
    assert!(!b.pode_escolher(1));
    let v = b.canal(1).pedida;
    mao(&mut b, &[5000]);
    assert_eq!(b.l.ponto(1), v, "na rampa final, só para baixo");
    assert!(b.leva(1, 200));
    b.espera(0.1, |b| b.cabo.alvo(1) == 200);
    b.limpa();
}

/// A carga já estava solta quando a pessoa escolheu o ponto: ele espera a próxima contração, e a placa tenta de novo.
#[test]
fn ponto_escolhido_com_a_carga_ja_solta() {
    let mut b = ativa(no_ciclo());
    b.cabo.diz(&["ohms 1 0"]);
    b.arrasta(1, 1000);
    b.espera(3.0, |b| b.canal(1).solto && b.l.destino[0].is_none());
    b.espera(5.0, |b| !b.canal(1).puxa && b.canal(1).falta_s >= 3);
    b.arrasta(1, 1000);
    b.anda(1.0);
    assert!(b.canal(1).solto && b.cabo.alvo(1) == 0);
    assert_eq!(b.l.destino[0], Some(1000), "não é a carga que soltou agora");
    b.cabo.diz(&["ohms 1 470"]);
    b.espera(6.0, |b| chegou(b, 1000));
    b.limpa();
}

#[test]
fn com_carga_solta() {
    let solta = |b: &Banca| b.cabo.bits(1) & 2 != 0;
    let mut b = ativa(continuo());
    b.cabo.diz(&["ohms 1 0"]);
    for k in 0..5 {
        b.anda(0.03 * f64::from(k));
        b.arrasta(1, 3000);
        b.espera(0.5, |b| !solta(b));
        b.espera(4.0, |b| solta(b));
        b.anda(0.4);
        assert_eq!(b.l.destino[0], None, "{k}");
        b.anda(2.0);
        assert_eq!(b.cabo.alvo(1), 0);
        assert!(b.canal(1).solto);
    }
    b.cabo.diz(&["ohms 1 470", "ohms 2 2400"]);
    b.arrasta(2, 4000);
    b.espera(15.0, |b| b.canal(2).saturado);
    assert_eq!(b.l.destino[1], None);
    let v = b.cabo.alvo(2);
    assert!((1200..=1550).contains(&v), "{v}");
    b.anda(2.0);
    assert_eq!(b.cabo.alvo(2), v);
    assert!(b.pega(2) && b.leva(2, 4000));
    assert_eq!(b.l.ponto(2), v, "no limite, só para baixo");
    assert!(b.leva(2, 1000));
    b.espera(0.6, |b| b.pode_escolher(2));
    let do_limite = |a: &&String| ["limite", "maior", "aceita isso"].iter().any(|x| a.contains(x));
    let disse: Vec<&String> = b.d.avisos.iter().filter(do_limite).collect();
    assert!(disse.len() == 1 && disse[0].contains("canal 2 chegou ao limite de tensão"), "{disse:?}");
    b.limpa();
}

#[test]
fn por_toque_espera_o_clique() {
    let mut b = ativa(Programa { repouso: 2.0, subida: 1.0, descida: 1.0, toque: true, ..no_ciclo() });
    assert!(!b.passo(1, Some(50)));
    b.arrasta(1, 500);
    b.anda(3.0);
    assert_eq!((b.cabo.alvo(1), b.l.ponto(1)), (0, 500), "espera o clique");
    assert!(b.toca(&[1]));
    b.espera(2.5, |b| b.cabo.alvo(1) == 500);
    b.espera(12.0, |b| b.pronto(&[1]));
    b.arrasta(1, 4500);
    assert!(b.toca(&[1]));
    b.anda(6.5);
    let v = b.cabo.alvo(1);
    assert!((1501..3500).contains(&v), "{v}");
    b.anda(1.5);
    assert_eq!((b.cabo.alvo(1), b.l.ponto(1)), (v, 4500));
    b.espera(5.0, |b| b.pronto(&[1]));
    assert!(b.toca(&[1]));
    b.espera(3.0, |b| b.cabo.alvo(1) > v + 300);
    b.espera(12.0, |b| b.pronto(&[1]));
    let v = b.cabo.alvo(1);
    b.arrasta(1, 4900);
    b.anda(119.0);
    assert_eq!(b.l.ponto(1), 4900);
    b.anda(1.5);
    assert_eq!(b.l.destino[0], None, "escolha velha");
    assert!(b.toca(&[1]));
    b.anda(3.0);
    assert_eq!(b.cabo.alvo(1), v);
    assert_eq!(b.disse("contração"), 0);
    b.limpa();
}

#[test]
fn ordem_perdida_para_tudo() {
    let mut b = ativa(continuo());
    b.arrasta(1, 3000);
    b.anda(0.5);
    let n = b.l.pedidas;
    b.espera(0.3, |b| !b.l.esperando());
    b.cabo.corta.set(true);
    b.espera(0.3, |b| b.l.esperando());
    b.cabo.corta.set(false);
    b.anda(1.2);
    assert_eq!(b.l.pedidas, n + 1, "ordem sem resposta: para tudo");
    assert_eq!(b.l.destino[0], None);
    b.anda(1.0);
    b.parada();
}

/// O que cada canal pode ter na placa, segundo a mão da pessoa.
struct Mao {
    /// a corrente que ela escolheu e ainda vale
    vale: [i32; 2],
    /// até quando uma subida de antes ainda pode chegar à placa, em ms
    ate: [u64; 2],
}

impl Mao {
    fn corta(&mut self, b: &Banca, i: usize) {
        self.ate[i] = b.cabo.ms() + b.cabo.ida.get() + 60;
        self.vale[i] = if b.ouve() { b.menor(i + 1) } else { 0 };
    }
}

/// Mãos ao acaso na barra e nos botões. Na placa, a corrente só pode subir até o que a pessoa escolheu e ainda vale, um passo por vez.
#[test]
fn ao_acaso() {
    let mut contas: HashMap<&str, u32> = HashMap::new();
    for semente in 0..8 {
        let mut r = Sorteio::novo(semente);
        let por_toque = semente % 2 == 1;
        let mut b = ativa(Programa {
            toque: por_toque,
            ligado: 3.0,
            repouso: 1.0,
            subida: 0.5,
            descida: 0.5,
            duracao: 290,
            ..no_ciclo()
        });
        let (ida, volta) = r.escolhe(&[(0, 0), (20, 40), (60, 60), (200, 200)]);
        b.cabo.ida.set(ida);
        b.cabo.volta.set(volta);
        let mut quer = Mao { vale: [0; 2], ate: [0; 2] };
        let (mut antes, mut aceso, mut na_mao) = ([0; 2], [0; 2], None);
        for n in 0..700 {
            let (i, x) = (r.ate(2), r.fracao());
            let c = i + 1;
            let toque = b.l.estado.is_some_and(|e| e.por_toque);
            let mut fez = None;
            match na_mao {
                None if x < 0.10 && b.pega(c) => (na_mao, fez) = (Some(i), Some("pega")),
                Some(m) if x < 0.45 => {
                    if b.leva(m + 1, r.ate(5200) as i32) {
                        let ponto = b.l.ponto(m + 1);
                        if ponto < quer.vale[m] {
                            quer.corta(&b, m);
                        }
                        quer.vale[m] = ponto.max(b.menor(m + 1));
                        fez = Some("leva");
                    } else {
                        na_mao = None;
                    }
                }
                Some(m) if x < 0.60 => {
                    b.larga(m + 1);
                    (na_mao, fez) = (None, Some("larga"));
                }
                Some(m) if x < 0.63 => {
                    b.desiste(m + 1);
                    quer.corta(&b, m);
                    (na_mao, fez) = (None, Some("desiste"));
                }
                _ if x < 0.66 && b.passo(c, Some(50)) => {
                    quer.vale[i] = quer.vale[i].max(b.l.ponto(c)).max(b.menor(c) + 50).max(100);
                    fez = Some("mais");
                }
                _ if x < 0.69 && b.passo(c, Some(-50)) => {
                    quer.corta(&b, i);
                    fez = Some("menos");
                }
                _ if x < 0.71 && b.passo(c, None) => {
                    quer.corta(&b, i);
                    fez = Some("zera");
                }
                _ if x < 0.80 && toque && b.toca(&[c]) => fez = Some("toca"),
                _ if x < 0.81 && toque && b.toca(&[]) => fez = Some("solta"),
                _ if x < 0.817 => {
                    b.cabo.diz(&[&format!("ohms {c} 0")]);
                    fez = Some("abre");
                }
                _ if x < 0.84 => {
                    b.cabo.diz(&[&format!("ohms {c} {}", r.escolhe(&[300, 470, 2000, 4000]))]);
                    fez = Some("fecha");
                }
                _ => {}
            }
            if let Some(o) = fez {
                *contas.entry(o).or_default() += 1;
            }
            for _ in 0..1 + r.ate(7) {
                b.volta();
                let agora = b.cabo.ms();
                for j in 0..2 {
                    let a = b.cabo.alvo(j + 1);
                    if b.cabo.bits(j + 1) & 4 != 0 {
                        aceso[j] = agora;
                    }
                    if a > antes[j] {
                        let quem = (semente, n, j, a, antes[j], quer.vale[j]);
                        *contas.entry("subiu").or_default() += 1;
                        assert!(a - antes[j] <= 100, "{quem:?}");
                        assert!(a <= quer.vale[j] || agora <= quer.ate[j], "{quem:?}");
                        assert!(!por_toque || agora - aceso[j] <= 20, "{quem:?}: por toque, só contraindo");
                    }
                    antes[j] = a;
                }
            }
            if !b.l.estado.is_some_and(|e| e.em_sessao()) {
                break;
            }
        }
        assert_eq!(b.disse("não respondeu"), 0, "{semente}");
        b.limpa();
    }
    let feitas = ["pega", "leva", "larga", "desiste", "mais", "menos", "zera", "toca", "abre", "fecha"];
    assert!(feitas.iter().all(|o| contas.get(o).is_some_and(|&n| n > 8)), "{contas:?}");
    assert!(contas["subiu"] > 300, "{contas:?}");
}
