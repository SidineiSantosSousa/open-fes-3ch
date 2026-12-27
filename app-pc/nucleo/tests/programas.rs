//! Programas de estudos: os valores, as frases, os desenhos e o arquivo estragado.

mod comum;

use comum::{Banca, do_projeto};
use nucleo::ligacao::Programa;
use nucleo::programas::{self, Biblioteca, Estudo, Extremo, Traco};
use serde_json::{Value, json};

fn etapas(p: &Estudo) -> std::ops::Range<usize> {
    0..p.etapas.len().max(1)
}

/// Um estudo inventado, só com os valores que o caso quer.
fn inventado(valores: Value, resto: Value) -> Estudo {
    let mut d = json!({
        "codigo": "x", "grupo": "g", "nome": "Um Estudo", "fonte": "", "link": "", "para": "", "dose": "",
        "resultado": "", "onde": "", "valores": {"canais": [{"canal": 1}]},
        "eletrodos": {"precisao": "medida", "texto": "", "pontos": []},
    });
    let mut junta = |em: &str, mais: Value| {
        let Value::Object(mais) = mais else { panic!("{mais}") };
        d.pointer_mut(em).and_then(Value::as_object_mut).unwrap().extend(mais);
    };
    junta("/valores", valores);
    junta("", resto);
    serde_json::from_value(d).unwrap()
}

/// A placa aceita todos os programas, em todas as etapas e leituras da fase. O que o estudo não diz é completado aqui, só para o teste.
#[test]
fn a_placa_aceita_todos() {
    let mut b = Banca::pronta(false);
    let mut n = 0;
    for p in &Biblioteca::nossa().programas {
        for etapa in etapas(p) {
            let mut leituras: Vec<_> = programas::fases(p).into_iter().map(Some).collect();
            if leituras.is_empty() {
                leituras.push(None);
            }
            for fase in leituras {
                let quem = format!("{} {etapa} {fase:?}", p.codigo);
                let e = programas::ensaio(p, etapa, fase);
                let visto = programas::valores(p, etapa);
                let [hz, da_fase, intervalo, duracao, firme, repouso, sobe, desce] = e.campos;
                assert_eq!(da_fase, fase.map(|f| f as f64), "{quem}");
                let (subida, descida) = (sobe.unwrap_or(1.0), desce.unwrap_or(1.0));
                let sem_rampas = visto.ligado.map(|l| l - subida - descida);
                let mut inicio = [0.0; 3];
                for &(canal, comeca) in &e.canais {
                    inicio[canal - 1] = comeca;
                }
                let x = Programa {
                    frequencia: hz.unwrap_or(30.0) as i64,
                    fase: da_fase.unwrap_or(200.0) as i64,
                    intervalo: intervalo.unwrap() as i64,
                    duracao: duracao.unwrap_or(300.0) as i64,
                    ligado: firme.or(sem_rampas).unwrap_or(5.0),
                    repouso: repouso.unwrap_or(10.0),
                    subida,
                    descida,
                    canais: e.canais.iter().map(|(canal, _)| *canal).collect(),
                    toque: e.toque,
                    inicio,
                };
                assert_eq!(x.problema(), None, "{quem}");
                if let (Some(l), Some(_), Some(_)) = (visto.ligado, sobe, desce) {
                    let inteira = x.subida + x.ligado + x.descida;
                    assert!((inteira - l).abs() < 1e-7, "{quem}: {inteira} e {l}");
                }
                b.espera(20.0, |b| b.pode(1));
                assert!(b.arma(&x), "{quem}");
                assert!(b.ate(3.0, |b| b.pode(4)), "{quem}\n{}", b.situacao());
                b.para();
                b.espera(3.0, |b| b.l.parada.is_none() && b.estado().fase == 1);
                n += 1;
            }
            let frase = programas::pulsos(p, etapa);
            assert!(frase.ends_with('.') && !frase.starts_with([' ', '.']), "{frase}");
            assert!(!frase.contains("None") && !frase.contains("NaN"), "{frase}");
        }
    }
    assert!(n > 30, "{n}");
    b.limpa();
}

/// O que entrou no programa na hora de compilar é o que está na pasta do projeto.
#[test]
fn sao_os_da_pasta_do_projeto() {
    let [programas, braco] = ["programas/programas.json", "programas/braco.json"].map(do_projeto);
    let (de_la, nossa) = (Biblioteca::le(&programas, &braco).unwrap(), Biblioteca::nossa());
    assert_eq!(de_la.programas, nossa.programas);
    assert_eq!(
        (&de_la.grupos, &de_la.precisao, &de_la.palavras, &de_la.braco),
        (&nossa.grupos, &nossa.precisao, &nossa.palavras, &nossa.braco)
    );
}

/// Cada estudo está num grupo só, e se acha pelo código.
#[test]
fn os_grupos() {
    let b = Biblioteca::nossa();
    let mut nos_grupos = 0;
    for g in &b.grupos {
        let dele = b.do_grupo(&g.codigo);
        assert!(!dele.is_empty() && dele.iter().all(|p| p.grupo == g.codigo));
        assert_eq!(b.grupo(&g.codigo), Some(g));
        nos_grupos += dele.len();
    }
    assert_eq!(nos_grupos, b.programas.len());
    for p in &b.programas {
        assert_eq!(b.estudo(&p.codigo), Some(p), "código repetido");
    }
    assert!(b.estudo("nada").is_none() && b.grupo("nada").is_none() && b.do_grupo("nada").is_empty());
}

/// Os valores de uma etapa, o que vai para os campos do ensaio e a frase, em estudos que juntos usam todas as formas do arquivo.
#[test]
fn os_valores_de_cada_estudo() {
    const N: Option<f64> = None;
    let s = Some::<f64>;
    let ensaio = |codigo: &str, etapa| {
        let p = Biblioteca::nossa().estudo(codigo).expect(codigo);
        let e = programas::ensaio(p, etapa, None);
        (
            programas::nome(p, etapa),
            (e.campos, e.canais, e.toque),
            programas::fases(p),
            programas::extremos(p, etapa),
            programas::pulsos(p, etapa),
        )
    };
    let casos = [
        (
            ("knutson16", 1),
            "Abrir a mão, em duas etapas, depois de 4 semanas",
            ([s(35.0), N, s(80.0), s(300.0), N, s(10.0), s(1.0), N], vec![(1, 0.0)], false),
            vec![],
            vec![(Extremo::Campo(1), 0.0, 250.0), (Extremo::Inteira, 8.0, 8.0)],
            "35 Hz; de 0 a 250 µs, sem dizer se é por fase; 8 s em cada contração; 1 s de subida; 10 s de descanso; 60 min por sessão. O estudo não diz a descida.",
        ),
        (
            ("knutson26", 0),
            "Abrir a mão, em três etapas, semanas 1 e 2",
            ([s(35.0), N, s(80.0), s(300.0), N, s(14.0), N, N], vec![(1, 0.0)], false),
            vec![],
            vec![(Extremo::Inteira, 6.0, 6.0)],
            "35 Hz; 6 s em cada contração; 14 s de descanso; 29 min por sessão (o estudo fazia dois períodos de 29 min por sessão, com 3 min de pausa). O estudo não diz a duração do pulso, a subida e a descida.",
        ),
        (
            ("ramirez", 0),
            "Abrir e pegar, com objetos",
            ([s(30.0), N, s(80.0), s(300.0), N, N, s(1.0), s(1.0)], vec![(1, 0.0), (2, 0.5), (3, 0.0)], true),
            vec![],
            vec![(Extremo::Campo(1), 150.0, 500.0), (Extremo::Inteira, 4.0, 5.0)],
            "30 Hz; de 300 a 500 µs, sem dizer se é por fase; de 4 a 5 s em cada contração, contando 1 s de subida e 1 s de descida; 60 min por sessão. O canal 2 começa 0,5 s depois. Cada contração espera um toque. O estudo não diz o descanso.",
        ),
        (
            ("stowe", 0),
            "Extensores e flexores alternados",
            (
                [s(40.0), N, s(80.0), s(300.0), s(6.0), s(50.0), s(2.0), s(2.0)],
                vec![(1, 0.0), (2, 30.0)],
                false,
            ),
            vec![150, 300],
            vec![],
            "40 Hz; 300 µs, sem dizer se é por fase; 10 s em cada contração, contando 2 s de subida e 2 s de descida; 50 s de descanso; 30 min por sessão. O canal 2 começa 30 s depois.",
        ),
        (
            ("nussbaum", 0),
            "Estender punho e dedos, guia de revisão",
            ([N, N, s(80.0), s(300.0), N, N, N, N], vec![(1, 0.0)], false),
            vec![150],
            vec![
                (Extremo::Campo(0), 30.0, 40.0),
                (Extremo::Campo(5), 30.0, 60.0),
                (Extremo::Inteira, 10.0, 10.0),
            ],
            "de 30 a 40 Hz; 300 µs (a revisão aceita 200 ou 300 µs e conta o pulso inteiro, com as duas fases); 10 s em cada contração; de 30 a 60 s de descanso; 30 min por sessão. O estudo não diz a subida e a descida.",
        ),
        (
            ("leguillou", 0),
            "Abrir para pegar e soltar",
            ([s(25.0), N, s(80.0), N, N, N, N, N], vec![(1, 0.0), (2, 0.0)], true),
            vec![200],
            vec![(Extremo::Campo(5), 0.5, 2.0), (Extremo::Inteira, 60.0, 60.0)],
            "25 Hz; 200 µs por fase; 60 s em cada contração (o estudo deixava no máximo 60 s; a pessoa desligava antes, com o mesmo comando); de 0,5 a 2 s de descanso (era a espera mínima entre dois comandos). Cada contração espera um toque. O estudo não diz a subida, a descida e o tempo de sessão.",
        ),
        (
            ("zhou", 1),
            "Punho e depois mão, mão",
            ([s(50.0), N, s(80.0), s(300.0), s(3.0), s(5.0), s(1.0), s(1.0)], vec![(2, 0.0)], false),
            vec![250, 500],
            vec![],
            "50 Hz; 500 µs, sem dizer se é por fase; 5 s em cada contração, contando 1 s de subida e 1 s de descida; 5 s de descanso; 10 min por sessão.",
        ),
    ];
    for ((codigo, etapa), nome, campos, fases, extremos, pulsos) in casos {
        assert_eq!(ensaio(codigo, etapa), (nome.into(), campos, fases, extremos, pulsos.into()), "{codigo}");
    }
    let movimentos = |codigo| programas::movimentos(Biblioteca::nossa().estudo(codigo).unwrap());
    assert_eq!(movimentos("ramirez"), [("Abrir".into(), vec![1, 2]), ("Pegar".into(), vec![3])]);
    assert_eq!(movimentos("cauraugh"), [("Abrir".into(), vec![1])]);
    assert_eq!(movimentos("leguillou"), [("Abrir".into(), vec![1, 2])]);
    assert_eq!(movimentos("stowe"), []);
}

/// As formas que nenhum estudo de hoje usa, mas o arquivo aceita.
#[test]
fn valores_que_ninguem_usa_ainda() {
    let diz = |p: &Estudo, etapa| programas::pulsos(p, etapa);
    let p = inventado(json!({"hz": 12.5, "descida": 2, "ligado": 6, "minutos": 0.3}), json!({}));
    assert_eq!(
        diz(&p, 0),
        "12,5 Hz; 6 s em cada contração; 2 s de descida; 0,3 min por sessão. O estudo não diz a duração do pulso, a subida e o descanso."
    );
    assert_eq!(programas::extremos(&p, 0), [(Extremo::Inteira, 6.0, 6.0)]);

    let p = inventado(
        json!({}),
        json!({
            "faixas": {"subida": [1, 2], "descida": [2, 3], "ligado": [5, 9], "hz": [10, 12]},
            "notas": {"ligado": "Uma nota.", "hz": "Ébrio Texto.", "minutos": "Não aparece."},
        }),
    );
    assert_eq!(
        diz(&p, 0),
        "de 10 a 12 Hz (ébrio Texto); de 5 a 9 s em cada contração (uma nota); de 1 a 2 s de subida; de 2 a 3 s de descida. O estudo não diz a duração do pulso, o descanso e o tempo de sessão."
    );
    assert_eq!(
        programas::extremos(&p, 0),
        [
            (Extremo::Campo(0), 10.0, 12.0),
            (Extremo::Campo(6), 1.0, 2.0),
            (Extremo::Campo(7), 2.0, 3.0),
            (Extremo::Inteira, 5.0, 9.0)
        ]
    );

    // com a leitura da fase dita, a faixa dela não cai pela metade
    let p = inventado(
        json!({"hz": 30, "toque": true, "canais": [{"canal": 2, "inicio": 0.5}, {"canal": 3, "inicio": 2}]}),
        json!({"por_fase": false, "fase_us": 301, "faixas": {"fase_us": [100, 200]}}),
    );
    assert_eq!(
        diz(&p, 0),
        "30 Hz; 301 µs. O canal 2 começa 0,5 s depois. O canal 3 começa 2 s depois. Cada contração espera um toque. O estudo não diz o tempo de cada contração, a subida, a descida, o descanso e o tempo de sessão."
    );
    assert_eq!(programas::extremos(&p, 0), [(Extremo::Campo(1), 100.0, 200.0)]);

    // cada valor da etapa passa por cima do que vale para todas
    let p = inventado(
        json!({"hz": 1, "fase_us": 2, "ligado": 3, "repouso": 4, "subida": 5, "descida": 6, "minutos": 7, "toque": true}),
        json!({"etapas": [{"nome": "Outra", "muda": {
            "hz": 11, "fase_us": 12, "ligado": 13, "repouso": 14, "subida": 15, "descida": 16, "minutos": 17, "toque": false,
        }}]}),
    );
    let v = programas::valores(&p, 0);
    assert_eq!(
        [v.hz, v.fase_us, v.ligado, v.repouso, v.subida, v.descida, v.minutos],
        [11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0].map(Some)
    );
    assert_eq!(v.toque, Some(false));

    let p = inventado(
        json!({"hz": 30, "minutos": 5, "toque": true, "fase_us": 200}),
        json!({"etapas": [
            {"nome": "COMEÇO Ágil", "muda": {"toque": false, "minutos": 4.999, "canais": [{"canal": 2, "inicio": 1.5}]}},
            {"nome": "Fim", "muda": {"hz": 35, "repouso": 0, "fase_us": 250, "ligado": 9, "subida": 1, "descida": 2}},
        ]}),
    );
    assert_eq!([0, 1].map(|i| programas::nome(&p, i)), ["Um Estudo, começo ágil", "Um Estudo, fim"]);
    assert_eq!(
        diz(&p, 0),
        "30 Hz; 200 µs, sem dizer se é por fase; 4,999 min por sessão. O canal 2 começa 1,5 s depois. O estudo não diz o tempo de cada contração, a subida, a descida e o descanso."
    );
    assert_eq!(
        diz(&p, 1),
        "35 Hz; 250 µs, sem dizer se é por fase; 9 s em cada contração, contando 1 s de subida e 2 s de descida; 0 s de descanso; 5 min por sessão. Cada contração espera um toque."
    );
    let [e, f] = [0, 1].map(|i| programas::ensaio(&p, i, Some(123)));
    assert_eq!((e.canais, e.toque), (vec![(2, 1.5)], false));
    assert_eq!((f.canais, f.toque), (vec![(1, 0.0)], true));
    let certo = [35.0, 123.0, 80.0, 300.0, 6.0, 0.0, 1.0, 2.0].map(Some);
    assert_eq!(f.campos, certo);
}

/// A duração impressa no artigo pode ser a do pulso inteiro ou a de cada fase. A placa faz de 120 a 500 µs por fase.
#[test]
fn as_leituras_da_fase() {
    // sem dizer se é por fase, por fase, e o pulso inteiro
    let casos: [(i64, [&[i64]; 3]); 11] = [
        (119, [&[], &[], &[]]),
        (120, [&[120], &[120], &[]]),
        (200, [&[200], &[200], &[]]),
        (239, [&[239], &[239], &[]]),
        (240, [&[120, 240], &[240], &[120]]),
        (241, [&[120, 241], &[241], &[120]]),
        (500, [&[250, 500], &[500], &[250]]),
        (501, [&[250], &[], &[250]]),
        (1000, [&[500], &[], &[500]]),
        (1001, [&[500], &[], &[500]]),
        (1002, [&[], &[], &[]]),
    ];
    for (us, certo) in casos {
        let resto = [
            json!({"fase_us": us}),
            json!({"fase_us": us, "por_fase": true}),
            json!({"fase_us": us, "por_fase": false}),
        ];
        let leituras = resto.map(|resto| programas::fases(&inventado(json!({}), resto)));
        assert_eq!(leituras, certo, "{us}");
    }
    assert!(programas::fases(&inventado(json!({}), json!({}))).is_empty());
}

/// No arquivo "ligado" conta as rampas; no ensaio ele é só a parte firme. A duração vai em segundos, até o que a placa deixa.
#[test]
fn da_sessao_do_estudo_para_o_ensaio() {
    for (minutos, segundos) in [
        (0.025, 2.0),
        (0.075, 4.0),
        (0.125, 8.0),
        (0.3, 18.0),
        (4.99, 299.0),
        (5.0, 300.0),
        (5.01, 300.0),
        (60.0, 300.0),
    ] {
        let e = programas::ensaio(&inventado(json!({"minutos": minutos}), json!({})), 0, None);
        assert_eq!(e.campos[3], Some(segundos), "{minutos} min");
    }
    for (ligado, subida, descida, firme) in [
        (10.1, 1.5, 0.7, 7.9),
        (5.0, 1.0, 1.0, 3.0),
        (4.35, 0.1, 0.2, 4.0),
        (0.3, 0.1, 0.1, 0.1),
        (1.0, 2.0, 2.0, -3.0),
    ] {
        let valores = json!({"ligado": ligado, "subida": subida, "descida": descida});
        let e = programas::ensaio(&inventado(valores, json!({})), 0, None);
        assert_eq!(e.campos[4], Some(firme), "{ligado} {subida} {descida}");
    }
}

/// O termo que a pessoa pode não conhecer, se aparece numa ficha, está explicado em "palavras".
#[test]
fn palavras_explicadas() {
    let b = Biblioteca::nossa();
    let fichas = format!("{:?} hz µs", b.programas).to_lowercase();
    let palavras = b.palavras.to_lowercase();
    for t in [
        "extensores",
        "flexores",
        "preensão",
        "destreza",
        "nota geral",
        "isquêmico",
        "ponto motor",
        "falso",
        "hz",
        "µs",
        "subida",
    ] {
        assert!(palavras.contains(t) || !fichas.contains(t), "{t}");
    }
}

#[test]
fn os_tracos_do_desenho() {
    for ruim in [
        "10 20 30",
        "M 1",
        "M 1 2 C 1 2 3 4 5",
        "M 1 2 Q 1 2 3",
        "M 1 2 L 3 4",
        "M 1 2 C 1 2 3 4 5 x",
        "",
        "M 1 2 C",
        "M 1 2 Z 3",
        "M 1 2 m 3 4",
        " M 1 2",
    ] {
        assert!(programas::traco(ruim).is_err(), "{ruim}");
    }
    let erro = programas::traco("M 1 2 L 3 4 5 6 7 8 9 10 11").unwrap_err();
    assert_eq!(erro, "não sei desenhar \"M 1 2 L 3 4 5 6 7 8 \"");
    let certo = [
        Traco::Vai(1.0, -2.5),
        Traco::Curva([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
        Traco::Curva([7.0, 8.0, 9.0, 10.0, 11.0, 12.0]),
        Traco::Arco([1.0, 2.0, 3.0, 4.0]),
        Traco::Fecha,
    ];
    for t in
        ["M 1 -2.5 C 1 2 3 4 5 6 7 8 9 10 11 12 Q 1 2 3 4 Z", "M1-2.5C1,2,3 4,5 6 7 8 9 10 11 12Q1 2 3 4Z"]
    {
        assert_eq!(programas::traco(t).unwrap(), certo);
    }
    assert_eq!(programas::traco("M-.6 56").unwrap(), [Traco::Vai(-0.6, 56.0)]);
}

#[test]
fn lista_em_palavras() {
    let casos: [(&[&str], &str); 4] =
        [(&[], ""), (&["a"], "a"), (&["a", "b"], "a e b"), (&["a", "b", "c"], "a, b e c")];
    for (xs, certo) in casos {
        assert_eq!(programas::lista(xs), certo);
    }
}

/// Falta um campo, ou ele veio errado: o arquivo não passa. Assim ele nunca entra no programa sem ninguém ver.
#[test]
fn arquivo_estragado() {
    let [programas, braco] = ["programas/programas.json", "programas/braco.json"]
        .map(|c| serde_json::from_str::<Value>(&do_projeto(c)).unwrap());
    let le = |p: &Value, b: &Value| Biblioteca::le(&p.to_string(), &b.to_string());
    assert!(le(&programas, &braco).is_ok(), "o arquivo certo passa");

    let lugar = |codigo: &str| {
        let todos = programas["programas"].as_array().unwrap();
        let i = todos.iter().position(|p| p["codigo"] == codigo).expect(codigo);
        format!("/programas/{i}")
    };
    // muda um valor que existe, ou põe um que não existia
    let poe = |d: &Value, onde: &str, v: Value| {
        let mut d = d.clone();
        let (de, qual) = onde.rsplit_once('/').unwrap();
        match d.pointer_mut(de).expect(onde) {
            Value::Object(x) => drop(x.insert(qual.into(), v)),
            Value::Array(x) => x[qual.parse::<usize>().unwrap()] = v,
            x => panic!("{onde}: {x}"),
        }
        d
    };
    let tira = |d: &Value, onde: &str| {
        let mut d = d.clone();
        let (de, qual) = onde.rsplit_once('/').unwrap();
        let de = d.pointer_mut(de).and_then(Value::as_object_mut).expect(onde);
        assert!(de.shift_remove(qual).is_some(), "{onde}");
        d
    };

    let mut tirados: Vec<String> =
        ["grupos", "precisao", "palavras", "programas", "formato"].map(|k| format!("/{k}")).into();
    let campos = [
        "codigo",
        "nome",
        "para",
        "dose",
        "resultado",
        "onde",
        "fonte",
        "link",
        "grupo",
        "valores",
        "eletrodos",
        "valores/canais",
        "eletrodos/precisao",
        "eletrodos/texto",
        "eletrodos/pontos",
        "eletrodos/pontos/0/canal",
        "eletrodos/pontos/0/face",
        "eletrodos/pontos/0/x",
        "eletrodos/pontos/0/lugar",
    ];
    tirados.extend(campos.map(|k| format!("{}/{k}", lugar("cauraugh"))));
    tirados.extend(["nome", "muda"].map(|k| format!("{}/etapas/1/{k}", lugar("knutson16"))));
    for onde in &tirados {
        assert!(le(&tira(&programas, onde), &braco).is_err(), "sem {onde}");
    }
    for onde in ["/caixa", "/contorno", "/dorso", "/palma", "/marcos"] {
        assert!(le(&programas, &tira(&braco, onde)).is_err(), "sem {onde}");
    }

    for (codigo, onde, v) in [
        ("kimberley", "valores/hz", json!("x")),
        ("kimberley", "valores/canais", json!([])),
        ("kimberley", "valores/canais/0/canal", json!(4)),
        ("kimberley", "valores/canais/0/canal", json!(0)),
        ("kimberley", "grupo", json!("nada")),
        ("stowe", "dose", json!(null)),
        ("stowe", "eletrodos/pontos/0/canal", json!(4)),
        ("stowe", "eletrodos/pontos/0/canal", json!(0)),
        ("stowe", "eletrodos/pontos/0/face", json!("lado")),
        ("stowe", "eletrodos/pontos", json!([])),
        ("stowe", "eletrodos/precisao", json!("nada")),
        ("cauraugh", "valores/toque", json!("sim")),
        ("cauraugh", "valores/toque", json!(1)),
        ("nussbaum", "faixas/hz", json!([30, 35, 40])),
        ("nussbaum", "faixas/hz", json!([30])),
        ("stowe", "valores/canais/1/inicio", json!(null)),
        ("stowe", "valores/canais/1/inicio", json!("")),
        ("stowe", "valores/canais/1/inicio", json!(true)),
        ("stowe", "valores/canais/1/botao", json!("1")),
        ("ramirez", "movimentos", json!(["Abrir", null])),
        ("ramirez", "movimentos", json!(["Abrir", 7])),
        ("stowe", "valores/hz", json!(true)),
        ("stowe", "por_fase", json!("sim")),
        ("stowe", "fase_us", json!("300")),
        ("stowe", "codigo", json!(["stowe"])),
        ("stowe", "eletrodos/linha", json!(["nada", "olécrano"])),
        ("stowe", "eletrodos/linha", json!(["olécrano", "nada"])),
        ("stowe", "eletrodos/linha", json!(["olécrano"])),
        // na segunda etapa também
        ("knutson16", "etapas/1/muda/canais", json!([])),
        ("knutson16", "etapas/1/muda/canais", json!([{"canal": 5}])),
        // um nome escrito errado não passa calado
        ("stowe", "valores/repuoso", json!(5)),
        ("stowe", "obsevacao", json!("x")),
    ] {
        let d = poe(&programas, &format!("{}/{onde}", lugar(codigo)), v.clone());
        assert!(le(&d, &braco).is_err(), "{codigo} {onde} = {v}");
    }
    let linha = json!(["olécrano", "meio do punho"]);
    let certo = poe(&programas, &format!("{}/eletrodos/linha", lugar("stowe")), linha);
    assert!(le(&certo, &braco).is_ok());

    let onde_errou = |d: &Value| le(d, &braco).err().unwrap();
    assert_eq!(
        onde_errou(&poe(&programas, "/formato", json!(2))),
        "programas.json é de uma versão que este programa não conhece."
    );
    assert_eq!(onde_errou(&poe(&programas, "/programas", json!([]))), "nenhum programa");
    let sem_grupo = poe(&programas, &format!("{}/grupo", lugar("stowe")), json!("nada"));
    assert_eq!(onde_errou(&sem_grupo), "O arquivo está incompleto em \"stowe\": grupo.");

    // o contorno sem um número, e um traço que ninguém sabe desenhar
    let contorno = braco["contorno"].as_str().unwrap();
    let (comeco, fim) = contorno.rsplit_once(' ').unwrap();
    let (comeco, _) = comeco.rsplit_once(' ').unwrap();
    let cortado = format!("{comeco} {fim}");
    assert!(le(&programas, &poe(&braco, "/contorno", json!(cortado))).is_err());
    for lado in ["dorso", "palma"] {
        let mut torto = braco.clone();
        torto[lado].as_array_mut().unwrap().push(json!("M 1 2 L 3 4"));
        let erro = le(&programas, &torto).err().unwrap();
        assert_eq!(erro, "braco.json: não sei desenhar \"M 1 2 L 3 4\"");
    }

    for t in ["", "[]", "7", "{\"formato\":1}", "null", "{"] {
        let erro = Biblioteca::le(t, &braco.to_string()).err().expect(t);
        assert!(erro.starts_with("programas.json: "), "{t}: {erro}");
        let erro = Biblioteca::le(&programas.to_string(), t).err().expect(t);
        assert!(erro.starts_with("braco.json: "), "{t}: {erro}");
    }
}
