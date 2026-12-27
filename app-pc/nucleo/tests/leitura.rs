//! A placa T3: ela lê o músculo para aprender o ponto, provar sem choque e contrair pelo esforço.

mod comum;

use comum::{Banca, PONTO, Rumo, Sorteio, TUDO, por_toque};
use nucleo::ligacao::{
    APRENDEU, CANCELADA, CONTRAIU, ESCALA, LEITURA_N, Leitura, Lendo, MUDO, Modo, NAO_APRENDEU, NAO_RELAXOU,
    Programa, REDE, RESULTADO_S, TEMPO, le_leitura,
};
use nucleo::perfis::{self, Ponto};
use nucleo::{quadro as q, textos};
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

/// O tipo de leitura, a fase dela e o esforço que se faz.
type Quando = (Lendo, u8, u8);

const FASES: [Quando; 11] = [
    (Lendo::Aprende, 1, 0),
    (Lendo::Aprende, 4, 0),
    (Lendo::Aprende, 5, 1),
    (Lendo::Aprende, 4, 2),
    (Lendo::Aprende, 5, 3),
    (Lendo::Prova, 1, 0),
    (Lendo::Prova, 2, 0),
    (Lendo::Prova, 3, 0),
    (Lendo::Escuta, 1, 0),
    (Lendo::Escuta, 2, 0),
    (Lendo::Escuta, 3, 0),
];

/// No meio de cada tipo.
const NO_MEIO: [Quando; 3] = [(Lendo::Aprende, 4, 0), (Lendo::Prova, 3, 0), (Lendo::Escuta, 3, 0)];

/// Pronta para este tipo de leitura: a escuta é em sessão, as outras com a placa só armada.
#[track_caller]
fn para(tipo: Lendo) -> Banca {
    match tipo {
        Lendo::Escuta => em_sessao(),
        _ => armada(),
    }
}
#[track_caller]
fn armada() -> Banca {
    Banca::armada(true, &por_toque())
}
#[track_caller]
fn em_sessao() -> Banca {
    Banca::em_sessao(true, &por_toque())
}
fn fase(b: &Banca) -> Option<u8> {
    b.leitura().map(|x| x.fase)
}
/// O que a placa está fazendo, chegue ou não ao PC.
fn na_placa(b: &Banca) -> i64 {
    b.cabo.leitor("fase")
}
/// Como acabaram as leituras, na ordem.
fn fins(b: &Banca) -> Vec<Option<u8>> {
    b.d.fins.iter().map(|x| x.2).collect()
}
#[track_caller]
fn abre(b: &mut Banca, tipo: Lendo) {
    let abriu = match tipo {
        Lendo::Aprende => b.ensina(&[1, 2]),
        Lendo::Prova => b.prova(&[1, 2], &PONTO, 5),
        Lendo::Escuta => b.escuta(&[1, 2], &PONTO, 5),
    };
    assert!(abriu, "{tipo:?}\n{}", b.situacao());
}
/// Abre e espera chegar nesta fase. Força segura desde antes não deixa sair da fase 2.
#[track_caller]
fn ate(b: &mut Banca, (tipo, qual, vez): Quando) {
    b.cabo.diz(&[if qual == 2 { "forca 1 120" } else { "forca 1 0" }]);
    b.anda(0.4);
    abre(b, tipo);
    b.espera(45.0, |b| b.leitura().is_some_and(|x| (x.fase, x.vez) == (qual, vez)));
    assert_eq!(fins(b), []);
}
/// Uma contração por toque para pôr corrente no canal 1; depois espera o descanso.
#[track_caller]
fn com_corrente(b: &mut Banca, ma: i32) {
    assert!(b.toca(&[1]));
    b.espera(2.0, |b| b.canal(1).puxa);
    b.arrasta(1, ma * 100);
    b.espera(4.0, |b| b.cabo.alvo(1) == ma * 100);
    b.espera(12.0, |b| b.pode_escutar(&[1, 2]));
    b.anda(0.3);
}

/// Os nomes de uma lista do programa da placa, na ordem dos números deles.
fn lista<'a>(texto: &'a str, prefixo: &str) -> Vec<&'a str> {
    let listas = texto.split("enum {").skip(1).map(|x| x.split('}').next().unwrap_or(""));
    let nomes = |x: &'a str| x.split(',').map(str::trim).collect::<Vec<_>>();
    listas.map(nomes).find(|x| x[0].starts_with(prefixo)).expect("a lista está no arquivo")
}
/// O número de um "#define NOME 123u".
fn define(texto: &str, nome: &str) -> i64 {
    let linha = texto.lines().find(|l| l.split_whitespace().nth(1) == Some(nome)).expect(nome);
    let valor = linha.split_whitespace().nth(2).unwrap();
    valor.trim_end_matches('u').parse().unwrap()
}

/// A LEITURA lida aqui é a que a placa montou, e os números das fases, dos fins e dos resultados são os dela.
#[test]
fn a_leitura_e_a_da_placa() {
    let m = comum::do_projeto("firmware/t3/nucleo/musculo.h");
    let fases = ["LE_PARADO", "LE_PREPARA", "LE_RELAXA", "LE_ESCUTA", "LE_DESCANSO", "LE_ESFORCO"];
    assert_eq!(lista(&m, "LE_"), fases);
    assert_eq!(lista(&m, "Q_"), ["Q_NADA", "Q_BOM", "Q_FRACO", "Q_REDE", "Q_ESCALA", "Q_MUDO"]);
    let nossos = [
        ("FIM_CONTRAIU", CONTRAIU),
        ("FIM_TEMPO", TEMPO),
        ("FIM_NAO_RELAXOU", NAO_RELAXOU),
        ("FIM_REDE", REDE),
        ("FIM_ESCALA", ESCALA),
        ("FIM_MUDO", MUDO),
        ("FIM_CANCELADO", CANCELADA),
        ("FIM_APRENDEU", APRENDEU),
        ("FIM_NAO_APRENDEU", NAO_APRENDEU),
    ];
    let da_placa: Vec<_> = lista(&m, "FIM_").into_iter().zip(0..).skip(1).collect();
    assert_eq!(da_placa, nossos);
    let define = |nome| define(&m, nome);
    let faixa = (i64::from(perfis::PONTO_MIN), i64::from(perfis::PONTO_MAX));
    assert_eq!((define("GATILHO_MIN"), define("GATILHO_MAX")), faixa);
    let janelas = define("JANELA_MIN_S")..=define("JANELA_MAX_S");
    assert!(perfis::JANELAS.iter().all(|&s| janelas.contains(&s.into())));
    assert!(RESULTADO_S * 1000.0 > define("LEITURA_RESTO_MS") as f64);

    let mut b = armada();
    let e = b.estado();
    assert!(e.leitor && !e.lendo && e.por_toque);
    b.cabo.diz(&["obedece 1 120", "obedece 2 90"]);
    abre(&mut b, Lendo::Aprende);
    let mut vistas = 0;
    while b.d.fins.is_empty() {
        let n = b.cabo.chegaram(q::LEITURA);
        b.volta();
        if b.cabo.chegaram(q::LEITURA) == n {
            continue;
        }
        vistas += 1;
        let (r, x) = (b.cabo.leitura(), *b.leitura().unwrap());
        let nossa: [(&str, i64); 8] = [
            ("fase", x.fase.into()),
            ("fim", x.fim.into()),
            ("numero", x.numero.into()),
            ("quais", x.quais.into()),
            ("vez", x.vez.into()),
            ("gatilho", x.gatilho.into()),
            ("levou", x.levou_ds.into()),
            ("pico", x.pico.into()),
        ];
        for (nome, valor) in nossa {
            assert_eq!(r[nome], [valor], "{nome}");
        }
        assert!((i64::from(x.falta_ds) - r["falta"][0]).abs() <= 1);
        for (i, k) in x.canais.iter().enumerate() {
            let v = &r[&format!("canal{}", i + 1)];
            let aprendido = [k.qualidade.into(), k.repouso, k.esforco, k.gatilho].map(i64::from);
            assert_eq!(v[3..], aprendido);
            assert_eq!(k.nivel.is_none(), v[0] == 65535);
        }
    }
    assert!(vistas > 140);
    assert_eq!(b.leitura().unwrap().canais.map(|k| k.qualidade), [1, 1, 0]);
    b.limpa();
}

// ---- aprender e provar ----

/// Um canal ou dois: a placa guia descanso e esforço e acaba sozinha. O ponto sai do canal em que o esforço mais se destaca do repouso, e nada contrai.
#[test]
fn aprender() {
    let casos = [
        (vec![1], [120, 0], 0),
        (vec![1, 2], [60, 120], 1),
        (vec![1, 2], [120, 60], 0),
        (vec![1, 2], [0, 90], 1),
    ];
    for (canais, forca, lido) in casos {
        let mut b = armada();
        b.cabo.diz(&[&format!("obedece 1 {}", forca[0]), &format!("obedece 2 {}", forca[1])]);
        let (n, t) = (b.cabo.pulsos(), b.cabo.ms());
        assert!(b.ensina(&canais));
        let mut passos = vec![];
        while b.d.fins.is_empty() {
            b.volta();
            if let Some(agora) = b.leitura().map(|x| (x.fase, x.vez))
                && passos.last() != Some(&agora)
            {
                passos.push(agora);
            }
            assert!(b.cabo.ms() - t < 46_000);
            if b.l.pedido.is_some() {
                let outra = b.pode_ler(&[1]) || b.ensina(&[1]) || b.prova(&[1], &PONTO, 5) || b.inicia();
                assert!(!outra, "uma leitura de cada vez");
                assert!(b.cabo.ms() - t < 700 || b.estado().lendo);
            }
        }
        assert_eq!(passos, [(1, 0), (4, 0), (5, 1), (4, 1), (5, 2), (4, 2), (5, 3), (0, 0)]);
        assert_eq!(b.d.fins, [(Lendo::Aprende, canais.clone(), Some(APRENDEU))]);
        let r = &b.cabo.leitura()[&format!("canal{}", lido + 1)];
        let p = perfis::aprendido(b.leitura().unwrap(), &canais, 7).unwrap();
        assert_eq!([p.repouso, p.esforco, p.gatilho].map(i64::from), r[4..]);
        assert_eq!((p.canal, p.quando), (lido, 7));

        assert_eq!(b.l.pedido, None);
        b.anda(4.0);
        assert_eq!((b.d.fins.len(), b.leitura()), (1, None), "repetida por 3 s, contada uma vez");
        assert_eq!((b.estado().fase, b.estado().lendo, b.cabo.pulsos()), (4, false, n));
        assert!(b.inicia());
        b.espera(1.0, |b| b.estado().fase == 5);
        b.limpa();
    }
}

#[test]
fn nao_aprender() {
    let casos = [
        ("obedece 1 0", 2, 32),
        ("ohms 1 0", 3, 6),
        ("rede 1 260", 3, 6),
        ("repouso 1 12000", 4, 6),
        ("leitor 1 0", 5, 6),
    ];
    for (prepara, qualidade, dura) in casos {
        let mut b = armada();
        b.cabo.diz(&[prepara]);
        let t = b.cabo.ms();
        assert!(b.ensina(&[1]));
        b.espera(46.0, |b| !b.d.fins.is_empty());
        assert!(b.cabo.ms() - t < 1000 * dura, "sem sinal que preste, não faz a pessoa ir até o fim");
        assert_eq!(b.d.fins, [(Lendo::Aprende, vec![1], Some(NAO_APRENDEU))], "{prepara}");
        let x = b.leitura().unwrap();
        assert_eq!((x.canais[0].qualidade, perfis::aprendido(x, &[1], 0)), (qualidade, None), "{prepara}");
        assert_eq!(b.estado().fase, 4);
        b.limpa();
    }
    let mut b = armada();
    b.cabo.diz(&["ohms 1 0", "obedece 2 120"]);
    assert!(b.ensina(&[1, 2]));
    b.espera(46.0, |b| !b.d.fins.is_empty());
    assert_eq!(b.d.fins, [(Lendo::Aprende, vec![1, 2], Some(APRENDEU))]);
    let p = perfis::aprendido(b.leitura().unwrap(), &[1, 2], 0).unwrap();
    assert_eq!(p.canal, 1, "um canal com fio solto não estraga o outro");
}

/// Sem choque, armada: diz se o esforço passa do ponto. Nada contrai, e o INICIAR espera.
#[test]
fn provar() {
    for (forca, fim) in [(120, CONTRAIU), (0, TEMPO), (30, TEMPO)] {
        let mut b = armada();
        let n = b.cabo.pulsos();
        assert!(!b.escuta(&[1], &PONTO, 5), "armada, só prova");
        ate(&mut b, (Lendo::Prova, 3, 0));
        assert!(!b.inicia());
        b.cabo.diz(&[&format!("forca 1 {forca}")]);
        b.espera(6.0, |b| !b.d.fins.is_empty());
        let x = b.leitura().unwrap();
        assert_eq!(b.d.fins, [(Lendo::Prova, vec![1, 2], Some(fim))]);
        assert_eq!((x.gatilho, x.pico >= 50), (50, forca == 120));
        assert!(forca != 30 || (26..50).contains(&x.pico), "{}", x.pico);
        b.anda(5.0);
        assert_eq!((b.d.fins.len(), b.cabo.pulsos(), b.estado().fase), (1, n, 4));
        assert!(!b.estado().canais.iter().any(|k| k.ligado || k.falta_s > 0));
        b.limpa();
    }
    // o maior nível visto fica, mesmo com a força já solta
    let mut b = armada();
    ate(&mut b, (Lendo::Prova, 3, 0));
    b.cabo.diz(&["forca 1 30"]);
    b.anda(1.0);
    b.cabo.diz(&["forca 1 0"]);
    b.anda(1.0);
    let agora = b.leitura().unwrap().canais[0].nivel.unwrap();
    let maior = b.l.pedido.as_ref().unwrap().maior;
    assert!((26..50).contains(&maior) && agora < 26, "{maior} {agora}");
}

// ---- pelo esforço ----

/// O esforço começa uma contração com a corrente que a pessoa já tinha, e só uma: a força que continua não traz outra.
#[test]
fn esforco_solta_uma_contracao() {
    let mut b = em_sessao();
    com_corrente(&mut b, 4);
    let n = b.cabo.pulsos();
    ate(&mut b, (Lendo::Escuta, 3, 0));
    assert_eq!(b.cabo.pulsos(), n);
    let outra = b.pronto(&[2]) || b.toca(&[2]) || b.escuta(&[2], &PONTO, 5) || b.pode_escutar(&[1, 2]);
    assert!(!outra, "os outros esperam");
    b.cabo.diz(&["forca 1 120"]);
    b.espera(2.0, |b| !b.d.fins.is_empty());
    assert_eq!(b.d.fins, [(Lendo::Escuta, vec![1, 2], Some(CONTRAIU))]);
    let outra = b.pronto(&[1]) || b.pode_escutar(&[1, 2]) || b.toca(&[1]);
    assert!(!outra, "antes de o ESTADO contar que está contraindo");
    b.espera(0.5, |b| b.canal(1).ligado && b.canal(2).ligado);
    b.espera(8.0, |b| !b.l.contraindo(1));
    let m = b.cabo.pulsos();
    assert!(m[0] > n[0] + 60);
    b.anda(20.0);
    assert_eq!((b.cabo.pulsos(), b.d.fins.len(), &b.l.pedido, b.cabo.alvo(1)), (m, 1, &None, 400));
    assert!(b.pode_escutar(&[1, 2]));
    assert_eq!(b.cabo.vezes(q::ESCUTAR, 0), 1);
    b.limpa();
}

/// A contração que o esforço solta sai, do começo ao fim, com a corrente da hora do clique. O ponto da barra que ficou acima é esquecido, e com a escuta aberta a barra só baixa.
/// Para subir, a pessoa pega a barra durante a contração. Por toque, a subida continua como sempre.
#[test]
fn esforco_nao_muda_a_corrente() {
    let mut b = Banca::em_sessao(true, &Programa { ligado: 3.0, ..por_toque() });
    com_corrente(&mut b, 4);
    b.arrasta(1, 1500);
    b.arrasta(2, 900);
    b.anda(0.3);
    assert_eq!((b.l.ponto(1), b.l.ponto(2), b.l.subindo()), (1500, 900, true));
    let n = b.cabo.vezes(q::CORRENTE, 0);
    abre(&mut b, Lendo::Escuta);
    let pontos = (b.l.ponto(1), b.l.ponto(2), b.l.subindo());
    assert_eq!(pontos, (400, 0, false), "já no clique, sem esperar a placa");
    b.espera(3.0, |b| fase(b) == Some(3));
    assert_eq!((b.l.ponto(1), b.l.ponto(2), b.l.subindo()), pontos);
    assert!(!b.pode_escolher(1) && !b.l.pode_arrastar(2));
    assert!(b.pega(1) && b.leva(1, 1500));
    assert_eq!(b.l.ponto(1), 400, "com a escuta aberta, só para baixo");
    b.cabo.diz(&["forca 1 120"]);
    b.espera(2.0, |b| !b.d.fins.is_empty());
    b.cabo.diz(&["forca 1 0"]);
    let mut viu = 0;
    while viu == 0 || b.cabo.bits(1) & 4 != 0 {
        b.volta();
        viu += i32::from(b.cabo.bits(1) & 4 != 0);
        assert!(b.leva(1, 1500 + viu));
        let alvos = (b.cabo.alvo(1), b.cabo.alvo(2));
        assert_eq!(alvos, (400, 0), "a mão que já estava na barra não sobe a corrente quando a força vem");
        assert!(viu < 400);
    }
    assert!(viu > 190);
    assert_eq!(b.cabo.vezes(q::CORRENTE, 0), n);

    b.espera(12.0, |b| b.pode_escutar(&[1, 2]));
    b.larga(1);
    b.d.fins.clear();
    ate(&mut b, (Lendo::Escuta, 3, 0));
    b.arrasta(1, 300);
    b.anda(0.2);
    assert_eq!(b.cabo.alvo(1), 300, "baixar vale sempre");
    b.cabo.diz(&["forca 1 120"]);
    b.espera(2.0, |b| !b.d.fins.is_empty());
    b.espera(0.5, |b| b.canal(1).puxa);
    // pegando a barra na contração, sobe
    b.arrasta(1, 500);
    b.espera(2.0, |b| b.cabo.alvo(1) == 500);
    // por toque nada mudou
    b.espera(12.0, |b| b.pronto(&[1]));
    b.arrasta(1, 800);
    assert!(b.toca(&[1]));
    b.espera(3.0, |b| b.cabo.alvo(1) == 800);
    b.limpa();
}

/// O prazo acaba e nada contrai. O toque vale logo em seguida.
#[test]
fn janela_sem_esforco() {
    for janela in perfis::JANELAS {
        let mut b = em_sessao();
        let n = b.cabo.pulsos();
        assert!(b.escuta(&[1], &PONTO, janela));
        b.espera(3.0, |b| fase(b) == Some(3));
        let t = b.t();
        b.espera(21.0, |b| !b.d.fins.is_empty());
        assert!((b.t() - t - f64::from(janela)).abs() <= 0.3, "{janela}: {}", b.t() - t);
        assert_eq!((&b.d.fins[..], b.cabo.pulsos()), (&[(Lendo::Escuta, vec![1], Some(TEMPO))][..], n));
        assert!(b.toca(&[1]));
        b.espera(0.5, |b| b.l.contraindo(1));
        b.limpa();
    }
}

/// Músculo tenso, fio solto, sinal grande demais, leitor mudo: cada fim com o seu número, e nada contrai.
#[test]
fn janela_que_nao_serve() {
    let casos = [
        ("forca 1 120", "forca 1 120", NAO_RELAXOU),
        ("repouso 1 36", "repouso 1 48", TEMPO),
        ("forca 1 0", "rede 1 260", REDE),
        ("forca 1 0", "forca 1 12000", ESCALA),
        ("forca 1 0", "leitor 1 0", MUDO),
    ];
    for (antes, depois, fim) in casos {
        let mut b = em_sessao();
        let n = b.cabo.pulsos();
        b.cabo.diz(&[antes]);
        b.anda(0.5);
        assert!(b.escuta(&[1, 2], &PONTO, 5));
        b.anda(2.5);
        b.cabo.diz(&[depois]);
        b.espera(9.0, |b| !b.d.fins.is_empty());
        assert_eq!(b.d.fins, [(Lendo::Escuta, vec![1, 2], Some(fim))], "{depois}");
        assert_eq!(b.leitura().unwrap().pico >= 50, antes.contains("repouso"), "{depois}");
        b.anda(4.0);
        assert_eq!((b.d.fins.len(), b.cabo.pulsos(), b.estado().fase), (1, n, 5));
        b.limpa();
    }
}

// ---- cancelar ----

/// Largar o comando no meio de uma leitura tira o nível da tela na hora: ele é de uma sessão que acabou.
#[test]
fn largar_no_meio_de_uma_leitura() {
    for quando in NO_MEIO {
        let mut b = para(quando.0);
        ate(&mut b, quando);
        b.solta();
        assert_eq!((b.leitura(), &b.l.pedido), (None, &None), "{quando:?}");
        b.anda(0.1);
        b.parada();
        assert_eq!((b.leitura(), na_placa(&b)), (None, 0), "{quando:?}");
        b.limpa();
    }
}

#[test]
fn cancelar_em_cada_fase() {
    for quando in FASES {
        let (tipo, ..) = quando;
        let mut b = para(tipo);
        let n = b.cabo.pulsos();
        ate(&mut b, quando);
        assert!(b.cancela(), "{quando:?}");
        // em sessão cancelar é soltar, que vale sempre. Aprendendo e provando, basta um clique
        let (n_antes, em_sessao) = (b.cabo.quantas(), tipo == Lendo::Escuta);
        assert_eq!(b.cancela(), em_sessao, "{quando:?}");
        assert_eq!(b.cabo.quantas(), n_antes + usize::from(em_sessao));
        b.espera(0.2, |b| !b.d.fins.is_empty());
        assert_eq!(b.d.fins, [(tipo, vec![1, 2], Some(CANCELADA))], "{quando:?}");
        assert_eq!((na_placa(&b), &b.l.pedido), (0, &None), "{quando:?}");
        b.cabo.diz(&["forca 1 120"]);
        b.anda(5.0);
        let na_fase = if em_sessao { 5 } else { 4 };
        assert_eq!((b.d.fins.len(), b.cabo.pulsos(), b.estado().fase), (1, n, na_fase));
        assert!(!b.cancela());
        b.cabo.diz(&["forca 1 0"]);
        b.anda(0.5);
        abre(&mut b, tipo);
        b.espera(0.3, |b| na_placa(b) != 0);
        assert_eq!(b.disse("aceita"), 0);
        b.limpa();
    }
}

/// O cabo demora: o cancelamento sai logo atrás da ordem que abriu. Acaba sem recado, e a tela não fica presa.
#[test]
fn cancelar_antes_da_resposta() {
    for (tipo, ..) in NO_MEIO {
        for atraso in [0, 40, 200] {
            let mut b = para(tipo);
            b.cabo.ida.set(atraso);
            b.cabo.volta.set(atraso);
            abre(&mut b, tipo);
            assert!(b.cancela());
            b.anda(1.0);
            assert_eq!((&b.l.pedido, na_placa(&b), b.l.parada), (&None, 0, None), "{tipo:?} {atraso}");
            assert!(fins(&b).iter().all(|f| *f == Some(CANCELADA)), "{:?}", b.d.fins);
            b.anda(4.0);
            assert!(b.d.fins.len() <= 1);
            b.limpa();
        }
    }
}

/// Há mais de 1 s sem notícia e a placa ainda lê: não dá para saber se um cancelamento chegaria. Cancelar para tudo, e quando a notícia volta nada contrai.
#[test]
fn cancelar_sem_noticia() {
    for quando in NO_MEIO {
        let (tipo, ..) = quando;
        let mut b = para(tipo);
        let n = b.cabo.pulsos();
        ate(&mut b, quando);
        b.cabo.perde(TUDO);
        b.espera(1.2, |b| b.l.estado.is_none());
        assert_ne!(na_placa(&b), 0, "a placa continua lendo");
        assert!(b.cancela(), "{tipo:?}");
        assert_eq!(b.disse("Sem notícia da placa, não deu para só cancelar. Mandei parar tudo."), 1);
        b.anda(0.1);
        b.parada();
        b.cabo.perde(&[]);
        b.cabo.diz(&["forca 1 120"]);
        b.anda(6.0);
        b.parada();
        assert_eq!((na_placa(&b), fins(&b), b.cabo.pulsos()), (0, vec![], n), "{tipo:?}");
        assert_eq!((&b.l.pedido, b.l.parada, b.l.modo), (&None, None, Modo::Comando), "{tipo:?}");
        b.limpa();
    }
    let mut b = em_sessao();
    ate(&mut b, (Lendo::Escuta, 2, 0));
    b.cabo.perde(&[q::DESAFIO, q::RECUSA, q::ESTADO, q::AVISO, q::LEITURA]);
    assert!(b.cancela());
    b.espera(1.3, |b| b.l.estado.is_none());
    let de_novo = (b.cancela(), b.l.parada, na_placa(&b));
    assert_eq!(de_novo, (false, None, 0), "o primeiro já chegou, e a placa respondeu: não precisa parar");
}

/// Entre a resposta ao Iniciar e o ESTADO que conta dele, a tela ainda diz "armada". Aprender e provar já não valem: a prova abriria dentro da sessão.
#[test]
fn ler_logo_depois_de_iniciar() {
    for cabo in [0, 60] {
        let mut b = armada();
        b.cabo.ida.set(cabo);
        b.cabo.volta.set(cabo);
        let n = b.cabo.chegaram(q::ESTADO);
        b.espera(1.0, |b| b.cabo.chegaram(q::ESTADO) != n);
        assert!(b.pode_ler(&[1]) && b.inicia());
        let mut viu = 0;
        while b.estado().fase != 5 {
            assert!(!b.pode_ler(&[1]) && !b.ensina(&[1]) && !b.prova(&[1], &PONTO, 5), "{cabo}");
            viu += u32::from(!b.l.esperando());
            b.volta();
            assert!(viu < 30);
        }
        assert!(viu > 0, "o ESTADO veio junto com a resposta: o teste não prova nada");
        assert_eq!(b.l.pedido, None);
        if cabo == 0 {
            continue;
        }
        // se uma prova estiver aberta em sessão, "Cancelar" manda a ordem que a placa aceita nessa fase
        b.cabo.mente(|d| d[0] = 4);
        b.espera(0.5, |b| b.pode_ler(&[1]));
        assert!(b.prova(&[1], &PONTO, 5));
        b.cabo.perde(&[]);
        b.anda(1.0);
        assert_eq!(b.estado().fase, 5);
        assert_ne!(na_placa(&b), 0);
        assert!(b.cancela());
        b.espera(0.5, |b| !b.d.fins.is_empty());
        assert_eq!(b.d.fins, [(Lendo::Prova, vec![1], Some(CANCELADA))]);
        assert_eq!((na_placa(&b), b.estado().fase), (0, 5));
        b.limpa();
    }
}

// ---- parar, quedas e o fim da sessão ----

#[test]
fn parar_em_cada_fase() {
    for quando in FASES {
        let mut b = para(quando.0);
        ate(&mut b, quando);
        let n = b.cabo.quantas();
        b.para();
        assert_eq!(b.l.pedido, None);
        b.anda(0.1);
        b.parada();
        assert_eq!((b.l.parada, na_placa(&b)), (None, 0), "{quando:?}");
        b.cabo.diz(&["forca 1 120"]);
        b.anda(8.0);
        b.parada();
        assert_eq!((fins(&b), b.estado().fase), (vec![], 1), "quem parou sabe que parou");
        assert!(b.cabo.tipos(n).iter().all(|t| [q::PARAR, q::VIVO].contains(t)), "{quando:?}");
        b.limpa();
    }
}

#[test]
fn queda_com_a_janela_aberta() {
    for quando in [(Lendo::Aprende, 5, 1), (Lendo::Prova, 3, 0), (Lendo::Escuta, 2, 0), (Lendo::Escuta, 3, 0)]
    {
        let mut b = para(quando.0);
        let n = b.cabo.pulsos();
        ate(&mut b, quando);
        b.cabo.corta.set(true);
        b.anda(1.1);
        assert_eq!(b.leitura(), None, "depois de 1 s não vale mais");
        b.anda(1.0);
        b.parada();
        assert_eq!((b.l.modo, &b.l.pedido, fins(&b), na_placa(&b)), (Modo::Olhando, &None, vec![], 0));
        b.cabo.diz(&["forca 1 120"]);
        b.cabo.corta.set(false);
        b.anda(8.0);
        // nada volta sozinho
        assert_eq!((b.l.modo, &b.l.pedido, b.leitura(), fins(&b)), (Modo::Olhando, &None, None, vec![]));
        assert_eq!((b.cabo.pulsos(), b.estado().fase, b.estado().leitor), (n, 1, true));
        b.parada();
    }
}

#[test]
fn sessao_que_acaba_com_a_janela_aberta() {
    // quem conta por que acabou é o ESTADO
    let calada = |b: &Banca| b.l.pedido.is_none() && fins(b).iter().all(|f| *f == Some(CANCELADA));
    let mut b = Banca::em_sessao(true, &Programa { duracao: 12, ..por_toque() });
    let n = b.cabo.pulsos();
    b.espera(9.0, |b| b.estado().resta_s < 6);
    assert!(b.escuta(&[1], &PONTO, 20));
    b.anda(3.0);
    assert_eq!(fase(&b), Some(3));
    b.espera(6.0, |b| b.estado().fase == 1);
    assert!(calada(&b), "{:?}", b.d.fins);
    assert_eq!(b.cabo.pulsos(), n);
    assert!(b.d.avisos.last().unwrap().contains("O tempo do ensaio terminou."));
    b.parada();
    b.limpa();

    let mut b = em_sessao();
    ate(&mut b, (Lendo::Escuta, 3, 0));
    b.cabo.diz(&["defeito apaga_saude 1 1"]);
    b.espera(1.0, |b| b.estado().fase == 7);
    assert!(calada(&b), "{:?}", b.d.fins);
    b.parada();
}

/// O botão da placa é apertado com a leitura aberta, e nenhuma LEITURA chega: o ESTADO basta. A leitura some da tela na hora, e não vira "não soube o resultado".
#[test]
fn placa_para_sem_leituras() {
    for quando in NO_MEIO {
        let mut b = para(quando.0);
        ate(&mut b, quando);
        b.cabo.perde(&[q::LEITURA]);
        b.cabo.diz(&["parada 1"]);
        b.espera(0.5, |b| b.estado().fase == 1);
        assert_eq!(b.l.pedido, None, "{quando:?}");
        b.cabo.diz(&["parada 0"]);
        b.anda(5.0);
        assert_eq!((fins(&b), &b.l.pedido, b.estado().fase), (vec![], &None, 1), "{quando:?}");
        b.parada();
    }
}

// ---- cabo ruim e mensagens falsas ----

/// O fim vem repetido por 3 s: basta uma. Se nenhuma chegar, o ESTADO diz que acabou, e a tela diz que não soube o resultado. Uma vez só.
#[test]
fn leituras_perdidas() {
    for volta in [Some(0.5), Some(2.6), None] {
        for (tipo, fim) in [(Lendo::Prova, TEMPO), (Lendo::Escuta, TEMPO), (Lendo::Escuta, CONTRAIU)] {
            let quem = (volta, tipo, fim);
            let mut b = para(tipo);
            ate(&mut b, (tipo, 3, 0));
            b.cabo.perde(&[q::LEITURA]);
            if fim == CONTRAIU {
                b.cabo.diz(&["forca 1 120"]);
            }
            b.espera(6.0, |b| na_placa(b) == 0);
            let t = b.cabo.ms();
            if let Some(volta) = volta {
                b.anda(volta);
                assert_eq!(fins(&b), []);
                assert!(b.l.pedido.is_some());
                b.cabo.perde(&[]);
                b.anda(0.3);
            } else {
                b.espera(4.0, |b| !b.d.fins.is_empty());
                let levou = b.cabo.ms() - t;
                assert!((3001..3800).contains(&levou), "{levou}");
                b.cabo.perde(&[]);
            }
            assert_eq!(b.d.fins, [(tipo, vec![1, 2], volta.map(|_| fim))], "{quem:?}");
            b.anda(4.0);
            assert_eq!((b.d.fins.len(), &b.l.pedido), (1, &None), "{quem:?}");
            b.limpa();
        }
    }
    // quem cancelou não espera o resultado: acaba logo, e sem recado
    for quando in NO_MEIO {
        let mut b = para(quando.0);
        ate(&mut b, quando);
        b.cabo.perde(&[q::LEITURA]);
        assert!(b.cancela());
        b.espera(1.0, |b| b.l.pedido.is_none());
        b.anda(4.0);
        assert_eq!(fins(&b), [], "{quando:?}");
        b.limpa();
    }
    // outra leitura aberta antes de se saber da primeira: a primeira não rouba o resultado, nem o contrário
    let mut b = armada();
    ate(&mut b, (Lendo::Prova, 3, 0));
    b.cabo.perde(&[q::LEITURA]);
    b.cabo.diz(&["forca 1 120"]);
    b.espera(6.0, |b| na_placa(b) == 0);
    b.anda(0.5);
    assert!(!b.pode_ler(&[1]), "o resultado ainda pode chegar");
    b.espera(4.0, |b| !b.d.fins.is_empty());
    b.cabo.diz(&["forca 1 0"]);
    b.anda(0.4);
    abre(&mut b, Lendo::Prova);
    b.cabo.perde(&[]);
    b.espera(9.0, |b| b.d.fins.len() > 1);
    assert_eq!(fins(&b), [None, Some(TEMPO)]);
    b.limpa();
}

/// A próxima ordem deste tipo chega duas vezes à placa, e a resposta da primeira se perde no cabo: a que volta diz "repetida" (13).
fn repete(b: &Banca, tipo: u8) {
    let (mut mandou, mut perdeu) = (false, false);
    b.cabo.filtra_ida(move |x| match x.tipo == tipo && !mandou {
        true => {
            mandou = true;
            Rumo::Repete
        }
        false => Rumo::Passa,
    });
    b.cabo.filtra_volta(move |x| match x.tipo == q::RESPOSTA && x.dados[0] == tipo && !perdeu {
        true => {
            perdeu = true;
            Rumo::Some
        }
        false => Rumo::Passa,
    });
}

/// "Repetida" quer dizer que a primeira via já valeu. A leitura pode estar aberta, e quem conta é o ESTADO: a tela não esquece dela, e "Cancelar" fecha.
#[test]
fn abertura_repetida_no_cabo() {
    let resposta_13 = |b: &Banca| {
        let chegou = b.cabo.chegou();
        chegou.iter().any(|x| x.quadro.tipo == q::RESPOSTA && x.quadro.dados[1] == 13)
    };
    for quando in NO_MEIO {
        let (tipo, ..) = quando;
        for cancela in [true, false] {
            let mut b = para(tipo);
            repete(&b, if tipo == Lendo::Aprende { q::ENSINAR } else { q::ESCUTAR });
            ate(&mut b, quando);
            assert!(resposta_13(&b), "a ordem não se repetiu: o teste não prova nada");
            assert!(b.l.pedido.as_ref().is_some_and(|p| p.aceito), "{tipo:?}");
            assert_eq!(b.disse("repetida"), 0);
            if cancela {
                assert!(b.cancela());
                b.espera(0.3, |b| !b.d.fins.is_empty());
                assert_eq!(b.d.fins, [(tipo, vec![1, 2], Some(CANCELADA))]);
            } else {
                b.cabo.diz(&["obedece 1 120", "forca 1 120"]);
                b.espera(46.0, |b| !b.d.fins.is_empty());
                assert_eq!((b.d.fins.len(), b.d.fins[0].0), (1, tipo));
                assert!(fins(&b)[0].is_some_and(|f| [CONTRAIU, APRENDEU, NAO_APRENDEU].contains(&f)));
            }
            assert_eq!((na_placa(&b), &b.l.pedido), (0, &None));
            b.limpa();
        }
    }
    // a primeira via foi recusada: a tela diz que não soube, e deixa tentar de novo
    let mut b = em_sessao();
    repete(&b, q::ESCUTAR);
    assert!(b.escuta(&[1], &Ponto { gatilho: 5, ..PONTO }, 5));
    b.espera(4.0, |b| !b.d.fins.is_empty());
    assert_eq!((&b.d.fins[..], &b.l.pedido), (&[(Lendo::Escuta, vec![1], None)][..], &None));
    assert!(b.pode_escutar(&[1]));
}

/// Os dados de uma LEITURA inventada.
fn leitura_falsa(fase: u8, fim: u8, numero: u8) -> Vec<u8> {
    let mut dados = vec![fase, fim, numero, 1, 0, 30, 50, 0, 0, 20, 0];
    for _ in 0..3 {
        dados.extend([20, 0, 60, 0, 140, 0, 0, 0, 0, 0, 0, 0]);
    }
    assert_eq!(dados.len(), LEITURA_N);
    dados
}

/// Só vale a da sessão, com a assinatura certa e mais nova que tudo que já chegou. O fim da leitura anterior, repetido, não acaba a de agora.
#[test]
fn leitura_repetida_ou_falsa() {
    let mut b = armada();
    ate(&mut b, (Lendo::Prova, 3, 0));
    let certa = *b.leitura().unwrap();
    let n = certa.numero;
    b.cabo.corta.set(true);
    let (sessao, conta) = (b.cabo.sessao(), b.cabo.da_placa());
    let fim = leitura_falsa(0, CONTRAIU, n + 1);
    let nada = |b: &Banca, porque: &str| {
        assert_eq!((b.leitura(), fins(b)), (Some(&certa), vec![]), "{porque}");
    };
    b.finge_com(Some(&[b'x'; 16]), conta + 1, q::LEITURA, &fim);
    nada(&b, "outra chave");
    b.finge_com(Some(&sessao), conta, q::LEITURA, &fim);
    nada(&b, "contador repetido");
    b.finge_com(Some(&sessao), conta - 3, q::LEITURA, &fim);
    nada(&b, "contador velho");
    b.finge(q::LEITURA, &[&fim[..], &[0]].concat());
    nada(&b, "um byte a mais");
    b.finge(q::LEITURA, &fim[1..]);
    nada(&b, "um byte a menos");
    b.finge_com(None, b.cabo.da_placa() + 1, q::LEITURA, &fim);
    nada(&b, "sem assinatura");
    b.finge(q::LEITURA, &leitura_falsa(0, CONTRAIU, n));
    assert_eq!(fins(&b), [], "mesmo número: é o fim de antes");

    b.finge(q::LEITURA, &fim);
    assert_eq!(b.d.fins, [(Lendo::Prova, vec![1, 2], Some(CONTRAIU))]);
    for _ in 0..5 {
        b.finge(q::LEITURA, &fim);
    }
    assert_eq!(b.d.fins.len(), 1);
    assert!(b.pode_ler(&[1]));
    abre(&mut b, Lendo::Prova);
    b.finge(q::LEITURA, &fim);
    assert!(b.l.pedido.is_some(), "a placa ainda nem respondeu");
    b.responde(q::ESCUTAR, 1, 0);
    b.finge(q::LEITURA, &fim);
    assert_eq!((b.d.fins.len(), b.l.pedido.as_ref().unwrap().aceito), (1, true));
    b.finge(q::LEITURA, &leitura_falsa(1, CONTRAIU, n + 1));
    b.finge(q::LEITURA, &leitura_falsa(0, TEMPO, n + 2));
    assert_eq!(fins(&b), [Some(CONTRAIU), Some(TEMPO)]);

    let mut b = Banca::nova(true);
    b.anda(0.5);
    b.finge_com(None, 5, q::LEITURA, &fim);
    assert_eq!(b.leitura(), None, "sem comando não há leitura");
}

/// Ela prova que a placa está viva. Mas os valores da tela são os do ESTADO, e saem dela em 1 s, e o sinal de vida que só tem LEITURA para citar a placa não aceita: ela para sozinha.
#[test]
fn leitura_nao_renova_o_estado() {
    for volta in [true, false] {
        let mut b = em_sessao();
        ate(&mut b, (Lendo::Escuta, 2, 0));
        b.cabo.perde(&[q::ESTADO]);
        b.espera(1.2, |b| b.l.estado.is_none());
        assert!(b.leitura().is_some() && b.sem_noticia());
        assert_eq!((b.l.modo, b.cabo.e("fase")), (Modo::Comando, "5".into()));
        assert!(!b.pode_escutar(&[1]) && !b.pronto(&[1]) && !b.toca(&[1]) && !b.corrente(1, 0));
        if volta {
            b.cabo.perde(&[]);
            b.espera(0.3, |b| b.l.estado.is_some());
            assert_eq!((b.estado().fase, b.estado().lendo, b.l.modo), (5, true, Modo::Comando));
            b.para();
            b.anda(0.1);
        } else {
            b.anda(0.8);
            assert_eq!(b.cabo.e("motivo"), "9");
            b.anda(5.0);
            assert_eq!((b.l.modo, &b.l.pedido), (Modo::Olhando, &None));
        }
        b.parada();
    }
}

/// Toda ordem cita o último ESTADO ou RESPOSTA, e a de corrente o último ESTADO. A LEITURA só conta para recusar mensagem velha.
#[test]
fn ordem_nunca_cita_leitura() {
    let mut b = em_sessao();
    com_corrente(&mut b, 4);
    b.anda(0.6);
    let n = b.cabo.quantas();
    for _ in 0..4 {
        b.espera(12.0, |b| b.pode_escutar(&[1, 2]));
        abre(&mut b, Lendo::Escuta);
        b.anda(1.3);
        assert!(b.passo(1, Some(-50)));
        b.anda(1.23);
        assert!(b.passo(1, Some(-50)));
        b.anda(0.53);
        assert!(b.cancela());
        b.anda(0.4);
    }
    b.para();
    b.anda(0.2);

    let chegou = b.cabo.chegou();
    let mut depois_de_leitura = 0;
    for ordem in &b.cabo.mandou()[n..] {
        // a maior destes tipos que já tinha chegado. Na mesma volta, a ordem pode ter saído antes dela
        let maior = |tipos: &[u8], ate: u64| {
            let vale = |x: &&comum::Passou| x.ms <= ate && tipos.contains(&x.quadro.tipo);
            chegou.iter().filter(vale).map(|x| x.quadro.conta).max().unwrap_or(0)
        };
        let tipos: &[u8] = match ordem.quadro.tipo {
            q::PARAR => continue,
            q::CORRENTE => &[q::ESTADO],
            _ => &[q::ESTADO, q::RESPOSTA],
        };
        let cita = u32::from_le_bytes(ordem.quadro.dados[..4].try_into().unwrap());
        let citada = chegou.iter().find(|x| x.quadro.conta == cita && x.quadro.tipo != q::AVISO);
        let citada = citada.expect("a ordem cita uma mensagem que chegou");

        assert!(tipos.contains(&citada.quadro.tipo), "{ordem:?} cita {citada:?}");
        assert!((maior(tipos, ordem.ms - 1)..=maior(tipos, ordem.ms)).contains(&cita), "{ordem:?}");
        depois_de_leitura +=
            u32::from(maior(&[q::LEITURA], ordem.ms) > maior(&[q::ESTADO, q::RESPOSTA], ordem.ms));
    }
    assert!(b.cabo.chegaram(q::LEITURA) > 60);
    assert!(depois_de_leitura > 8, "{depois_de_leitura} ordens saíram logo depois de uma LEITURA");
    assert_eq!(b.disse("tarde") + b.disse("repetida"), 0);
    b.limpa();
}

// ---- a escuta, a corrente e os outros canais ----

/// O clique pelo esforço passa pelo caminho do contrair: a descida que falta sai antes, e a janela só abre com ela confirmada. Perdida no cabo, tudo para e a janela não abre.
#[test]
fn escutar_espera_a_corrente() {
    let cheia = |atraso| {
        let mut b = em_sessao();
        com_corrente(&mut b, 10);
        b.cabo.ida.set(atraso);
        b.cabo.volta.set(atraso);
        b
    };
    for atraso in [0, 60, 200] {
        let mut b = cheia(atraso);
        assert!(b.pega(1) && b.leva(1, 700) && b.leva(1, 300));
        b.larga(1);
        let n = b.cabo.quantas();
        let saiu = |b: &Banca| -> Vec<u8> { b.cabo.tipos(n).into_iter().filter(|&t| t != q::VIVO).collect() };
        abre(&mut b, Lendo::Escuta);
        assert_eq!(saiu(&b), [q::CORRENTE]);
        assert!(b.l.toque_espera() && b.l.vai_escutar() && b.l.pedido.is_none());
        b.espera(1.5, |b| fase(b).is_some_and(|f| f != 0));
        assert_eq!((saiu(&b), b.cabo.alvo(1)), (vec![q::CORRENTE, q::ESCUTAR], 300));
        b.espera(3.0, |b| fase(b) == Some(3));
        b.cabo.diz(&["forca 1 120"]);
        let m = b.cabo.pulsos()[0];
        b.espera(3.0, |b| !b.d.fins.is_empty());
        b.anda(1.0);
        assert!(b.cabo.pulsos()[0] > m);
        assert_eq!(b.cabo.alvo(1), 300, "a contração sai com a corrente nova");
        b.limpa();
    }

    let mut b = cheia(0);
    b.cabo.corta.set(true);
    b.arrasta(1, 300);
    abre(&mut b, Lendo::Escuta);
    b.cabo.corta.set(false);
    b.anda(1.4);
    assert_eq!(b.disse("A placa não respondeu a uma ordem. Mandei parar."), 1);
    b.anda(1.0);
    b.parada();
    assert_eq!((&b.l.pedido, fins(&b), b.cabo.vezes(q::ESCUTAR, 0)), (&None, vec![], 0));

    type Causa<'a> = &'a dyn Fn(&mut Banca) -> bool;
    let para = |b: &mut Banca| {
        b.para();
        true
    };
    let causas: [Causa; 4] = [&|b| b.toca(&[]), &Banca::cancela, &para, &Banca::sai];
    for (n, acaba) in causas.into_iter().enumerate() {
        let mut b = cheia(60);
        b.arrasta(1, 300);
        abre(&mut b, Lendo::Escuta);
        b.anda(0.04);
        assert!(b.l.toque_espera());
        assert!(acaba(&mut b), "{n}");
        b.anda(2.0);
        assert_eq!((&b.l.pedido, b.l.toque_espera(), fins(&b)), (&None, false, vec![]), "{n}");
        assert_eq!((b.cabo.vezes(q::ESCUTAR, 0), na_placa(&b)), (0, 0), "{n}");
        b.limpa();
    }
}

/// Com alguém contraindo, ou que ainda vai contrair, a janela não abre: o pulso dele sairia com o leitor aberto.
#[test]
fn escutar_com_outro_canal() {
    let mut b = Banca::em_sessao(true, &Programa { inicio: [0.0, 3.0, 0.0], ..por_toque() });
    assert!(b.toca(&[2]));
    b.espera(0.5, |b| b.l.contraindo(2));
    assert!(!b.canal(2).ligado);
    assert!(b.pronto(&[1]));
    assert!(!b.pode_escutar(&[1]) && !b.escuta(&[1], &PONTO, 5));
    b.espera(4.0, |b| b.canal(2).ligado);
    assert!(!b.escuta(&[1], &PONTO, 5));
    b.espera(9.0, |b| b.pode_escutar(&[1]));
    assert!(b.canal(2).falta_s > 0, "o outro ainda descansa: não atrapalha");
    assert!(b.escuta(&[1], &PONTO, 5));
    b.espera(3.0, |b| fase(b) == Some(3));
    b.limpa();
}

/// Contração de meio segundo, sem rampas.
fn curta() -> Programa {
    Programa { ligado: 0.5, subida: 0.0, descida: 0.0, ..por_toque() }
}

/// Do clique no canal 1 até ele acabar de contrair, a escuta do canal 2 não abre em volta nenhuma: nem antes do primeiro ESTADO, nem com começo atrasado, nem numa contração de menos de 1 s, que o falta_s em segundos inteiros quase esconde.
/// Vale para a contração do clique e para a do esforço. Depois ela abre.
#[test]
fn escutar_espera_o_outro_acabar() {
    let outro = Ponto { canal: 1, ..PONTO };
    let programas = [
        Programa { inicio: [0.8, 0.0, 0.0], ..curta() },
        Programa { inicio: [1.0, 0.0, 0.0], ..por_toque() },
        Programa { ligado: 1.0, repouso: 2.0, inicio: [0.5, 0.0, 0.0], ..por_toque() },
        Programa { repouso: 1.0, inicio: [1.0, 0.0, 0.0], ..curta() },
        curta(),
    ];
    for (i, p) in programas.into_iter().enumerate() {
        let mut b = Banca::em_sessao(true, &p);
        let inteira = (1000.0 * (p.subida + p.ligado + p.descida)) as u64;
        let atraso = 60 * (i as u64 % 2);
        b.cabo.ida.set(atraso);
        b.cabo.volta.set(atraso);
        for pelo_esforco in [false, true] {
            b.espera(9.0, |b| b.pode_escutar(&[1]));
            b.anda(0.07 * i as f64);
            let quem = (i, pelo_esforco);
            let n = b.d.fins.len();
            if pelo_esforco {
                assert!(b.escuta(&[1], &PONTO, 5));
                b.espera(3.0, |b| fase(b) == Some(3));
                b.cabo.diz(&["forca 1 120"]);
                b.espera(2.0, |b| b.d.fins.len() > n);
                assert_eq!(fins(&b).last(), Some(&Some(CONTRAIU)));
                b.cabo.diz(&["forca 1 0"]);
            } else {
                assert!(b.toca(&[1]));
            }
            let (t, mut comecou) = (b.cabo.ms(), None);
            while comecou.is_none_or(|c| b.cabo.ms() - c < inteira - 20) {
                assert!(!b.escuta(&[2], &outro, 3), "{quem:?} {} ms {:?}", b.cabo.ms() - t, b.canal(1));
                b.volta();
                if comecou.is_none() && b.cabo.bits(1) & 4 != 0 {
                    comecou = Some(b.cabo.ms());
                }
                assert!(b.cabo.ms() - t < 9000);
            }
            b.espera(1.6, |b| b.pode_escutar(&[2]));
            assert_eq!(b.l.pedido, None);
        }
        b.limpa();
    }
    // com um descanso comprido, falta_s para em 255
    let mut b = Banca::em_sessao(true, &Programa { repouso: 280.0, inicio: [2.0, 0.0, 0.0], ..por_toque() });
    assert!(b.toca(&[1]));
    b.ate(7.9, |b| {
        assert!(!b.escuta(&[2], &outro, 3), "{:?}", b.canal(1));
        false
    });
    b.limpa();
}

/// O que a placa recusa aparece no registro, e a tela volta a deixar pedir.
#[test]
fn leitor_recusado() {
    let disse = |r| vec![textos::resultado(r).unwrap().to_string()];
    let mut b = em_sessao();
    let casos = [(Ponto { gatilho: 5, ..PONTO }, 5, 3), (PONTO, 2, 3), (Ponto { canal: 2, ..PONTO }, 5, 11)];
    for (ponto, janela, r) in casos {
        b.d.avisos.clear();
        assert!(b.escuta(&[1], &ponto, janela));
        b.anda(0.1);
        assert_eq!((&b.d.avisos, &b.l.pedido, fins(&b)), (&disse(r), &None, vec![]));
    }
    // o toque em outro canal não fecha a janela
    ate(&mut b, (Lendo::Escuta, 3, 0));
    b.d.avisos.clear();
    b.l.pedido = None;
    assert!(b.toca(&[2]));
    b.anda(0.1);
    assert_eq!((&b.d.avisos, fase(&b)), (&disse(2), Some(3)));
    b.limpa();

    let mut b = armada();
    let n = b.cabo.vezes(q::ENSINAR, 0) + b.cabo.vezes(q::ESCUTAR, 0);
    assert!(!b.ensina(&[3]) && !b.prova(&[3], &PONTO, 5));
    assert!(!b.prova(&[1], &Ponto { canal: 2, ..PONTO }, 5), "o canal lido também tem de estar no ensaio");
    assert_eq!(b.cabo.vezes(q::ENSINAR, 0) + b.cabo.vezes(q::ESCUTAR, 0), n);
    ate(&mut b, (Lendo::Aprende, 4, 0));
    b.d.avisos.clear();
    b.l.pedido = None;
    assert!(b.inicia());
    b.anda(0.1);
    assert_eq!((&b.d.avisos, b.estado().fase, fase(&b)), (&disse(2), 4, Some(4)));

    let mut b = Banca::armada(true, &Programa::default());
    assert!(!b.pode_ler(&[1]) && !b.ensina(&[1]), "só por toque");
}

/// Com a placa T2 nada disso existe: o bit fica apagado, nenhuma ordem nova sai, e ela recusaria.
#[test]
fn t2_nao_le() {
    let mut b = Banca::em_sessao(false, &por_toque());
    assert!(!b.estado().leitor && !b.estado().lendo);
    assert!(b.pronto(&[1]));
    let n = b.cabo.quantas();
    assert!(!b.pode_escutar(&[1]) && !b.escuta(&[1], &PONTO, 5) && !b.pode_ler(&[1]));
    assert!(!b.ensina(&[1]) && !b.prova(&[1], &PONTO, 5) && !b.cancela());
    assert_eq!(b.cabo.quantas(), n);
    b.cabo.mente(|d| (d[0], d[4]) = (4, d[4] | 32));
    b.espera(0.5, |b| b.pode_ler(&[1]));
    b.d.avisos.clear();
    assert!(b.ensina(&[1]));
    b.anda(0.2);
    assert_eq!((&b.d.avisos[..], b.leitura()), (&[textos::resultado(14).unwrap().to_string()][..], None));
    b.limpa();
}

/// Cliques, esforço, barra, cabo ruim e paradas ao acaso, com um canal que lê, outro por toque, começos atrasados e contrações de menos de 1 s.
/// Logo depois de um toque vem muitas vezes um clique pelo esforço: é aí que a escuta poderia abrir com o outro canal ainda por contrair.
/// Cada canal só contrai depois de um clique dele, no máximo uma vez por clique, nenhum pulso sai com o leitor aberto, e na contração do esforço a corrente só sobe pela mão.
#[test]
fn ao_acaso() {
    let normal = || Programa { ligado: 2.0, subida: 0.5, descida: 0.5, repouso: 1.0, ..por_toque() };
    let programas = [
        normal(),
        normal(),
        Programa { repouso: 2.0, inicio: [0.0, 0.8, 0.0], ..curta() },
        Programa { repouso: 2.0, inicio: [0.8, 0.0, 0.0], ..curta() },
        Programa { inicio: [1.0, 0.0, 0.0], ..normal() },
        Programa { repouso: 2.0, inicio: [0.0, 1.5, 0.0], ..normal() },
        Programa { repouso: 1.0, inicio: [0.0, 1.0, 0.0], ..curta() },
        Programa { repouso: 1.5, inicio: [0.4, 0.0, 0.0], ..normal() },
    ];
    let mut contas: HashMap<String, u32> = HashMap::new();
    for (semente, p) in programas.into_iter().enumerate() {
        let mut r = Sorteio::novo(semente as u64);
        let mut b = Banca::em_sessao(true, &Programa { duracao: 290, ..p });
        // sem corrente não há pulso, e um pulso na hora errada não apareceria
        for c in [1, 2] {
            b.espera(9.0, |b| b.pronto(&[c]));
            assert!(b.toca(&[c]));
            b.espera(3.0, |b| b.canal(c).puxa);
            assert!(b.corrente(c, 200));
        }
        b.espera(9.0, |b| b.pronto(&[1, 2]));
        let (ida, volta) = r.escolhe(&[(0, 0), (20, 40), (100, 100)]);
        b.cabo.ida.set(ida);
        b.cabo.volta.set(volta);
        // quanto das LEITURAs se perde
        let perde = Rc::new(Cell::new(0.0));
        let (perdidas, mut do_cabo) = (perde.clone(), Sorteio::novo(100 + semente as u64));
        b.cabo.filtra_volta(move |x| match x.tipo == q::LEITURA && do_cabo.fracao() < perdidas.get() {
            true => Rumo::Some,
            false => Rumo::Passa,
        });
        let (mut cliques, mut contra, mut ligado) = ([0; 2], [0; 2], [false; 2]);
        let (mut antes, mut mao) = ([b.cabo.alvo(1), b.cabo.alvo(2)], [false; 2]);
        let (mut esforco, mut tocou) = (false, false);
        for n in 0..200 {
            let x = r.fracao() * if tocou && r.fracao() < 0.6 { 0.15 } else { 1.0 };
            let c = 1 + r.ate(2);
            let mut fez = None;
            let mut quais: &[usize] = &[];
            if x < 0.27 {
                quais = if x < 0.15 { &[1] } else { &[1, 2] };
                fez = b.escuta(quais, &PONTO, r.escolhe(&[3, 5])).then_some("escuta");
            } else if x < 0.37 {
                quais = r.escolhe(&[&[1][..], &[2], &[2], &[1, 2]]);
                fez = b.toca(quais).then_some("toca");
            } else if x < 0.39 {
                fez = b.cancela().then_some("cancela");
            } else if x < 0.41 {
                fez = b.toca(&[]).then_some("solta");
            } else if x < 0.45 {
                fez = b.passo(c, Some(r.escolhe(&[-50, 50]))).then_some("corrente");
                mao[c - 1] |= fez.is_some();
            } else if x < 0.49 {
                if b.pega(c) {
                    b.leva(c, r.ate(2500) as i32);
                    b.larga(c);
                    fez = Some("barra");
                    mao[c - 1] |= b.l.pedido.is_none() && !b.l.vai_escutar();
                }
            } else if x < 0.62 {
                b.cabo.diz(&[&format!("forca 1 {}", r.escolhe(&[0, 0, 30, 120, 200]))]);
            } else if x < 0.64 {
                perde.set(r.escolhe(&[0.0, 0.0, 0.5, 1.0]));
            } else if x < 0.65 {
                b.cabo.diz(&[&format!("rede 1 {}", r.escolhe(&[60, 60, 260]))]);
            }
            if let Some(o) = fez {
                *contas.entry(o.into()).or_default() += 1;
                if ["escuta", "toca"].contains(&o) {
                    esforco = o == "escuta";
                    if esforco {
                        mao = [false; 2];
                    }
                    quais.iter().for_each(|c| cliques[c - 1] += 1);
                }
            }
            tocou = fez == Some("toca");
            for _ in 0..if tocou { 1 + r.ate(13) } else { 2 + r.ate(28) } {
                b.volta();
                for i in 0..2 {
                    let quem = (semente, n, i);
                    let agora = b.cabo.bits(i + 1) & 4 != 0;
                    contra[i] += u32::from(agora && !ligado[i]);
                    ligado[i] = agora;
                    assert!(contra[i] <= cliques[i], "{quem:?}: contraiu sem um clique");
                    assert!(!agora || na_placa(&b) == 0, "{quem:?}: contrai com o leitor aberto");
                    let alvo = b.cabo.alvo(i + 1);
                    assert!(
                        !esforco || alvo <= antes[i] || mao[i],
                        "{quem:?}: subiu de {} para {alvo}",
                        antes[i]
                    );
                    antes[i] = alvo;
                }
            }
            if !b.l.estado.is_some_and(|e| e.em_sessao()) {
                break;
            }
        }
        for f in fins(&b).into_iter().flatten() {
            *contas.entry(format!("fim {f}")).or_default() += 1;
        }
        b.para();
        b.anda(0.5);
        assert_eq!(b.l.pedido, None);
        let recusas = b.disse("não respondeu") + b.disse("aceita isso") + b.disse("no descanso");
        assert_eq!(recusas, 0, "a placa recusou um clique que a tela ofereceu: {:?}", b.d.avisos);
        b.limpa();
    }
    let feitas = ["escuta", "toca", "cancela", "solta", "barra", "fim 1", "fim 2", "fim 7"];
    assert!(feitas.iter().all(|o| contas.get(*o).is_some_and(|&n| n > 4)), "{contas:?}");
}

// ---- com quaisquer bytes ----

/// Só o tamanho certo é uma LEITURA, e cada campo sai do lugar dele, com qualquer valor.
#[test]
fn qualquer_leitura() {
    let mut r = Sorteio::novo(3);
    for n in (0..200).filter(|&n| n != LEITURA_N) {
        assert_eq!(le_leitura(&r.bytes(n)), None, "{n}");
    }
    for _ in 0..20_000 {
        let d = r.bytes(LEITURA_N);
        let dois = |i: usize| i32::from(d[i]) + 256 * i32::from(d[i + 1]);
        let x: Leitura = le_leitura(&d).unwrap();
        assert_eq!([x.fase, x.fim, x.numero, x.quais, x.vez], d[..5]);
        assert_eq!([x.falta_ds, x.gatilho, x.levou_ds, x.pico], [d[5].into(), dois(6), d[8].into(), dois(9)]);
        for (i, k) in x.canais.iter().enumerate() {
            let c = 11 + 12 * i;
            assert_eq!(k.nivel, (dois(c) != 0xFFFF).then_some(dois(c)));
            assert_eq!((k.rede, k.parada, k.qualidade), (dois(c + 2), d[c + 4].into(), d[c + 5]));
            assert_eq!((k.repouso, k.esforco, k.gatilho), (dois(c + 6), dois(c + 8), dois(c + 10)));
        }
    }
    let mut d = r.bytes(LEITURA_N);
    d[11..13].fill(0xFF);
    assert_eq!(le_leitura(&d).unwrap().canais[0].nivel, None, "ainda não dá para dizer");
}
