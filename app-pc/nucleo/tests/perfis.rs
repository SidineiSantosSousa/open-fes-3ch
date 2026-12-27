//! Perfis: o arquivo, duas janelas abertas, o arquivo estragado e o preso, e o ajuste do ponto.

mod comum;

use comum::{PONTO, Pasta, Sorteio, segura};
use indexmap::IndexMap;
use nucleo::ligacao::{Leitura, Sinal};
use nucleo::perfis::{self, ARQUIVO, Erro, JANELA, JANELAS, LETRAS, MAXIMO, Perfis, Ponto};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A pasta dos perfis de um teste. Ela ainda não existe: quem a cria é o primeiro perfil guardado.
struct Lugar {
    onde: PathBuf,
    de_fora: Pasta,
}

type Pontos = IndexMap<String, Ponto>;

impl Lugar {
    fn novo() -> Lugar {
        let de_fora = Pasta::nova();
        Lugar { onde: de_fora.caminho().join("FES-3-CH"), de_fora }
    }
    fn abre(&self) -> Perfis {
        Perfis::abre(self.onde.clone())
    }
    fn arquivo(&self) -> PathBuf {
        self.onde.join(ARQUIVO)
    }
    fn texto(&self) -> String {
        fs::read_to_string(self.arquivo()).expect("o arquivo existe")
    }
    fn escreve(&self, t: impl AsRef<[u8]>) {
        fs::create_dir_all(&self.onde).unwrap();
        fs::write(self.arquivo(), t).unwrap();
    }
    /// os arquivos da pasta
    fn tem(&self) -> Vec<String> {
        let nomes = fs::read_dir(&self.onde).expect("a pasta existe");
        let mut nomes: Vec<String> = nomes.map(|a| a.unwrap().file_name().into_string().unwrap()).collect();
        nomes.sort();
        nomes
    }
    /// O que uma janela aberta agora veria.
    fn guardado(&self) -> IndexMap<String, (u8, Pontos)> {
        let p = self.abre();
        assert!(!p.estragado && !p.preso);
        tudo(&p)
    }
}

fn tudo(p: &Perfis) -> IndexMap<String, (u8, Pontos)> {
    p.lista.iter().map(|x| (x.nome.clone(), (x.janela, x.pontos.clone()))).collect()
}
fn nomes(p: &Perfis) -> Vec<&str> {
    p.lista.iter().map(|x| x.nome.as_str()).collect()
}
fn escolhido(p: &Perfis) -> Option<&str> {
    p.escolhido().map(|x| x.nome.as_str())
}
fn pontos<const N: usize>(quais: [(&str, Ponto); N]) -> Pontos {
    quais.into_iter().map(|(c, x)| (c.to_string(), x)).collect()
}

/// Guarda um ponto no perfil escolhido.
fn aprende(p: &mut Perfis, qual: &str, ponto: Ponto) {
    let id = p.atual.expect("há um perfil escolhido");
    p.guarda(id, qual, ponto, false).unwrap();
}

/// Por que o nome não serve.
#[track_caller]
fn motivo(r: Result<(), Erro>) -> String {
    match r {
        Err(Erro::Nome(m)) => m,
        outro => panic!("devia recusar o nome: {outro:?}"),
    }
}

/// Tudo que muda vai para o arquivo na hora, e volta igual. Trocar, apagar e criar valem só para o perfil escolhido.
#[test]
fn o_que_muda_vai_para_o_arquivo() {
    let l = Lugar::novo();
    let mut p = l.abre();
    assert!(p.lista.is_empty() && p.atual.is_none() && !p.estragado && !p.preso && !p.falta);
    assert!(!l.onde.exists(), "só olhar não cria nada");
    p.cria("  Pessoa   A ", false).unwrap();
    let qual = perfis::chave("ramirez", &[1, 2]);
    assert_eq!((qual.as_str(), perfis::chave("", &[1]).as_str()), ("ramirez:1+2", ":1"));
    aprende(&mut p, &qual, PONTO);
    p.janela(20, false).unwrap();
    p.cria("Pessoa B", false).unwrap();
    aprende(&mut p, ":1", PONTO.dificil());
    p.escolhe(Some(0), false).unwrap();

    let mut q = l.abre();
    assert_eq!(escolhido(&q), Some("Pessoa A"));
    assert_eq!(tudo(&q), tudo(&p));
    let dela = Ponto { gatilho: 56, ..PONTO };
    let certo =
        [("Pessoa A", 20, pontos([("ramirez:1+2", PONTO)])), ("Pessoa B", JANELA, pontos([(":1", dela)]))];
    let lista: Vec<_> = q.lista.iter().map(|x| (x.nome.as_str(), x.janela, x.pontos.clone())).collect();
    assert_eq!(lista, certo);
    assert_eq!(l.tem(), [ARQUIVO], "nada fica ao lado");

    q.escolhe(None, false).unwrap();
    assert_eq!(l.abre().atual, None);
    q.escolhe(Some(0), false).unwrap();
    q.apaga(false).unwrap();
    let r = l.abre();
    assert_eq!((nomes(&r), r.atual), (vec!["Pessoa B"], None));
    assert!(!l.texto().contains("Pessoa A"));
}

/// Byte por byte o que o programa anterior escrevia: quem já tem um arquivo não perde nada, e pode voltar atrás.
#[test]
fn o_arquivo_e_o_mesmo_de_sempre() {
    let certo = r#"{
 "formato": 1,
 "escolhido": "Posição A",
 "perfis": [
  {
   "nome": "Posição A",
   "janela": 20,
   "pontos": {
    "ramirez:1+2": {
     "canal": 0,
     "gatilho": 50,
     "repouso": 20,
     "esforco": 120,
     "quando": 7
    }
   }
  },
  {
   "nome": "Outra",
   "janela": 5,
   "pontos": {}
  }
 ]
}"#
    .replace('\n', "\r\n");
    let l = Lugar::novo();
    let mut p = l.abre();
    p.cria("Posição A", false).unwrap();
    aprende(&mut p, "ramirez:1+2", Ponto { quando: 7, ..PONTO });
    p.janela(20, false).unwrap();
    p.cria("Outra", false).unwrap();
    p.escolhe(Some(0), false).unwrap();
    assert_eq!(l.texto(), certo);

    l.escreve(&certo);
    let mut q = l.abre();
    assert_eq!((tudo(&q), escolhido(&q), q.estragado), (tudo(&p), Some("Posição A"), false));
    q.escolhe(None, false).unwrap();
    assert_eq!(l.texto(), certo.replace("\"escolhido\": \"Posição A\"", "\"escolhido\": null"));
}

/// O nome vai até 24 letras das que se veem. Maiúscula e minúscula são a mesma letra, e cabem 8 perfis.
#[test]
fn nomes_que_servem() {
    let l = Lugar::novo();
    let mut p = l.abre();
    p.cria("Pessoa B", false).unwrap();
    let antes = l.texto();
    let tamanho = format!("O nome do perfil vai até {LETRAS} letras.");
    let repetido = "Já há um perfil com esse nome.";
    let comprido = "x".repeat(LETRAS + 1);
    for (ruim, por_que) in [
        ("", "Escreva um nome para o perfil."),
        ("   ", "Escreva um nome para o perfil."),
        (&comprido, &tamanho),
        ("a\tb\x07", &tamanho),
        ("a\u{200b}b", &tamanho),
        ("pessoa b", repetido),
        (" PESSOA  B ", repetido),
    ] {
        assert_eq!(motivo(p.cria(ruim, false)), por_que, "{ruim:?}");
        assert_eq!((nomes(&p), escolhido(&p)), (vec!["Pessoa B"], Some("Pessoa B")));
    }
    assert_eq!(l.texto(), antes);
    // letra com acento conta uma vez só, e o tamanho é em letras, não em bytes
    for i in 2..=MAXIMO {
        p.cria(&format!("{}{i}", "é".repeat(LETRAS - 1)), false).unwrap();
        let (de_novo, igual) = (format!("{}{i}", "É".repeat(LETRAS - 1)), "Já há");
        assert!(motivo(p.cria(&de_novo, false)).starts_with(igual));
    }
    let cheio = format!("Já há {MAXIMO} perfis. Apague um para criar outro.");
    assert_eq!(motivo(p.cria("mais um", false)), cheio);
    assert_eq!(l.guardado().len(), MAXIMO);
    p.apaga(false).unwrap();
    p.cria("mais um", false).unwrap();
}

/// Arquivo que não dá para entender vale como vazio. Ele não é apagado: muda de nome quando se guarda outro.
#[test]
fn arquivo_estragado() {
    let l = Lugar::novo();
    let mut p = l.abre();
    p.cria("Pessoa A", false).unwrap();
    aprende(&mut p, ":1", PONTO);
    let bom = l.texto();
    let certo: Value = serde_json::from_str(&bom).unwrap();
    // muda ou tira um pedaço do arquivo certo
    let muda = |onde: &str, v: Value| {
        let mut d = certo.clone();
        *d.pointer_mut(onde).expect(onde) = v;
        d.to_string()
    };
    let tira = |onde: &str| {
        let (de, qual) = onde.rsplit_once('/').unwrap();
        let mut d = certo.clone();
        let tirou = d.pointer_mut(de).and_then(Value::as_object_mut).unwrap().shift_remove(qual);
        assert!(tirou.is_some(), "{onde}");
        d.to_string()
    };
    let dois = [&certo["perfis"][0]; 2];
    let mut ruins = vec![
        String::new(),
        "nada".into(),
        "[]".into(),
        "7".into(),
        "null".into(),
        "{}".into(),
        "[".repeat(100_000),
        "x".repeat((1 << 20) + 1),
        bom[..bom.len() - 9].into(),
        tira("/formato"),
        muda("/formato", json!(2)),
        muda("/formato", json!("1")),
        muda("/formato", json!(true)),
        muda("/perfis", json!(null)),
        muda("/perfis", json!({})),
        tira("/perfis"),
        tira("/escolhido"),
        muda("/perfis/0", json!(7)),
        muda("/perfis/0/nome", json!("")),
        muda("/perfis/0/nome", json!(5)),
        muda("/perfis/0/nome", json!("x".repeat(LETRAS + 1))),
        muda("/perfis/0/janela", json!(4)),
        muda("/perfis/0/janela", json!(5.0)),
        muda("/perfis/0/pontos", json!([])),
        muda("/perfis", json!(dois)),
    ];
    let ponto = "/perfis/0/pontos/:1/";
    for campo in ["canal", "gatilho", "repouso", "esforco", "quando"] {
        ruins.push(tira(&format!("{ponto}{campo}")));
    }
    for (campo, v) in [
        ("canal", json!(3)),
        ("canal", json!(-1)),
        ("canal", json!(true)),
        ("gatilho", json!(9)),
        ("gatilho", json!(20001)),
        ("gatilho", json!(50.5)),
        ("repouso", json!(0)),
        ("repouso", json!(119)),
        ("esforco", json!(10)),
        ("esforco", json!(65536)),
        ("esforco", json!(null)),
        ("quando", json!(-1)),
        ("quando", json!((1u64 << 32) + 1)),
        ("quando", json!("hoje")),
        ("quando", json!("NÃO É NÚMERO")),
    ] {
        ruins.push(muda(&format!("{ponto}{campo}"), v).replace("\"NÃO É NÚMERO\"", "NaN"));
    }

    for (i, t) in (1..).zip(&ruins) {
        let comeco: String = t.chars().take(80).collect();
        l.escreve(t);
        let mut p = l.abre();
        assert!(p.lista.is_empty() && p.atual.is_none() && p.estragado && !p.preso, "{comeco}");
        assert!(l.texto() == *t, "só ler não mexe nele: {comeco}");
        p.cria("Pessoa B", false).unwrap();
        assert!(!p.estragado);
        assert_eq!(l.guardado().into_keys().collect::<Vec<_>>(), ["Pessoa B"]);
        assert_eq!(l.tem().len(), i + 1);
        let guardado = l.onde.join(format!("perfis-estragado-{i}.json"));
        assert!(fs::read_to_string(guardado).unwrap() == *t, "{comeco}");
    }
    l.escreve(b"\xff\xfe\x00");
    assert!(l.abre().estragado);
}

/// O que ainda serve: um ponto fora dos limites volta para dentro, o escolhido que não existe é nenhum, e um arquivo grande cabe até 2^20 letras.
#[test]
fn arquivo_que_ainda_serve() {
    let l = Lugar::novo();
    let mut p = l.abre();
    p.cria("Pessoa A", false).unwrap();
    aprende(&mut p, ":1", PONTO);
    let bom = l.texto();
    let gatilho = |de: i32| {
        l.escreve(bom.replace("\"gatilho\": 50", &format!("\"gatilho\": {de}")));
        l.abre().lista[0].pontos[":1"].gatilho
    };
    assert_eq!(
        [50, 24, 23, 20, 10, 107, 108, 109, 20000].map(gatilho),
        [50, 24, 23, 23, 23, 107, 108, 108, 108]
    );
    for outro in ["\"Pessoa B\"", "null", "7", "\"pessoa a\""] {
        l.escreve(bom.replace("\"escolhido\": \"Pessoa A\"", &format!("\"escolhido\": {outro}")));
        let p = l.abre();
        assert_eq!((p.atual, p.estragado, nomes(&p)), (None, false, vec!["Pessoa A"]), "{outro}");
    }
    // a conta é de letras: com acento, o arquivo tem mais bytes
    let com_acento = bom.replace("Pessoa A", &"é".repeat(LETRAS));
    let enche = |ate: usize| com_acento.clone() + &" ".repeat(ate - com_acento.chars().count());
    l.escreve(enche(1 << 20));
    assert_eq!(l.guardado().len(), 1);
    l.escreve(enche((1 << 20) + 1));
    assert!(l.abre().estragado);
}

/// Um arquivo mexido ao acaso vale inteiro ou vale como vazio, e o que veio dele está sempre dentro dos limites.
#[test]
fn qualquer_arquivo() {
    let l = Lugar::novo();
    let mut p = l.abre();
    p.cria("Pessoa A", false).unwrap();
    aprende(&mut p, ":1", PONTO);
    aprende(&mut p, "ramirez:1+2", PONTO.facil());
    p.cria("Pessoa B", false).unwrap();
    let bom = l.texto().into_bytes();
    let pedacos: [&[u8]; 12] = [
        b"\"",
        b"0",
        b"-1",
        b"99999999999999999999",
        b"1e400",
        b"null",
        b"{",
        b"}",
        b",",
        b"\\u0000",
        b"\xc3",
        b"Pessoa A",
    ];
    let mut s = Sorteio::novo(77);
    let mut serviram = 0;
    for vez in 0..400 {
        let mut b = bom.clone();
        for _ in 0..1 + s.ate(3) {
            let (de, quantos) = (s.ate(b.len()), s.ate(4));
            let ate = (de + quantos).min(b.len());
            b.splice(de..ate, s.escolhe(&pedacos).iter().copied());
        }
        l.escreve(&b);
        let p = l.abre();
        assert!(!p.preso && (!p.estragado || p.lista.is_empty()), "{vez}");
        serviram += u32::from(!p.estragado);
        for x in &p.lista {
            assert!(JANELAS.contains(&x.janela) && (1..=LETRAS).contains(&x.nome.chars().count()));
            for ponto in x.pontos.values() {
                assert!(ponto.canal < 3 && (ponto.menor()..=ponto.maior()).contains(&ponto.gatilho));
            }
        }
        assert!(fs::read(l.arquivo()).unwrap() == b, "só ler não mexe nele");
    }
    assert!((5..395).contains(&serviram), "{serviram}");
}

/// Pasta que não dá para usar: o erro sobe para a tela dizer, e o que mudou vale até fechar.
#[test]
fn sem_onde_gravar() {
    let l = Lugar::novo();
    l.de_fora.escreve("FES-3-CH", "aqui há um arquivo com o nome da pasta");
    let mut p = l.abre();
    assert!(!p.estragado && !p.preso);
    assert!(matches!(p.cria("Pessoa A", false), Err(Erro::Disco(_))));
    assert_eq!(escolhido(&p), Some("Pessoa A"));
    let id = p.atual.unwrap();
    assert!(matches!(p.guarda(id, ":1", PONTO, false), Err(Erro::Disco(_))));
    assert!(matches!(p.janela(10, false), Err(Erro::Disco(_))));
    let x = p.escolhido().unwrap();
    assert_eq!((&x.pontos, x.janela), (&pontos([(":1", PONTO)]), 10));
}

/// Duas janelas abertas no mesmo computador: quem grava lê antes o que a outra gravou, e só leva para o arquivo o que a pessoa mudou nela. O perfil continua com o mesmo `id`, porque a tela guarda de quem é uma leitura.
#[test]
fn duas_janelas_abertas() {
    let l = Lugar::novo();
    let (novo, outro) = (PONTO.dificil(), PONTO.facil());
    let mut a = l.abre();
    a.cria("Pessoa A", false).unwrap();
    aprende(&mut a, ":1", PONTO);
    let mut b = l.abre();
    let meu = b.atual;
    assert!(meu.is_some());
    aprende(&mut a, ":2", novo);
    b.janela(10, false).unwrap();
    let certo = pontos([(":1", PONTO), (":2", novo)]);
    assert_eq!(
        l.guardado()["Pessoa A"],
        (10, certo.clone()),
        "a mais velha não apaga o ponto que a outra aprendeu"
    );
    assert_eq!((b.atual, b.lista[0].id), (meu, meu.unwrap()));
    assert_eq!(b.escolhido().unwrap().pontos, certo, "e passa a mostrar");

    aprende(&mut a, ":1", novo);
    assert_eq!(a.escolhido().unwrap().janela, 10);
    aprende(&mut b, ":1", outro);
    assert_eq!(
        l.guardado()["Pessoa A"].1,
        pontos([(":1", outro), (":2", novo)]),
        "no mesmo movimento vale quem mexeu por último"
    );
    assert_eq!(a.escolhido().unwrap().pontos[":1"], novo);
    a.escolhe(Some(0), false).unwrap();
    assert_eq!(a.escolhido().unwrap().pontos[":1"], outro);

    // criar, repetir nome e chegar ao limite contam com o que a outra criou. Cada janela tem a sua escolha
    b.cria("Pessoa B", false).unwrap();
    assert_eq!(motivo(a.cria("pessoa b", false)), "Já há um perfil com esse nome.");
    assert_eq!((nomes(&a), escolhido(&a)), (vec!["Pessoa A", "Pessoa B"], Some("Pessoa A")));
    for i in 3..=MAXIMO {
        b.cria(&format!("Pessoa {i}"), false).unwrap();
    }
    assert!(motivo(a.cria("mais um", false)).starts_with("Já há 8 perfis"));
    assert_eq!(l.guardado().len(), MAXIMO);
}

/// Apagado numa janela, não volta pela outra. Se ela aprende depois disso, volta só o que ela aprendeu.
#[test]
fn apagado_nao_volta() {
    let l = Lugar::novo();
    let novo = PONTO.dificil();
    let mut a = l.abre();
    a.cria("Pessoa A", false).unwrap();
    aprende(&mut a, ":1", PONTO);
    a.cria("Pessoa B", false).unwrap();
    a.escolhe(Some(0), false).unwrap();
    let mut b = l.abre();
    a.apaga(false).unwrap();
    assert_eq!(escolhido(&b), Some("Pessoa A"));
    // só o tempo da janela não traz de volta quem foi apagado
    b.janela(20, false).unwrap();
    assert!(!l.guardado().contains_key("Pessoa A"));
    assert_eq!((nomes(&b), b.atual), (vec!["Pessoa B"], None));

    let mut c = l.abre();
    c.escolhe(Some(0), false).unwrap();
    assert_eq!(escolhido(&c), Some("Pessoa B"));
    aprende(&mut c, ":1", PONTO);
    let era = c.atual;
    b.escolhe(Some(0), false).unwrap();
    b.apaga(false).unwrap();
    aprende(&mut c, ":3", novo);
    let so_o_novo = pontos([(":3", novo)]);
    assert_eq!(l.guardado()["Pessoa B"], (JANELA, so_o_novo.clone()));
    assert_eq!((&c.escolhido().unwrap().pontos, c.atual), (&so_o_novo, era), "é o mesmo perfil");

    b.escolhe(None, false).unwrap();
    let i = nomes(&b).iter().position(|n| *n == "Pessoa B");
    b.escolhe(i, false).unwrap();
    b.apaga(false).unwrap();
    c.escolhe(None, false).unwrap();
    assert!(l.guardado().is_empty());
    assert_eq!(l.tem(), [ARQUIVO]);
}

/// O arquivo sumiu, ou outro programa o estragou, com esta janela aberta: o que ela sabe não se perde.
#[test]
fn some_ou_estraga_com_a_janela_aberta() {
    let l = Lugar::novo();
    let mut p = l.abre();
    for i in 1..=3 {
        p.cria(&format!("Pessoa {i}"), false).unwrap();
        aprende(&mut p, ":1", PONTO.vezes(f64::from(i)));
    }
    let antes = l.guardado();
    fs::remove_file(l.arquivo()).unwrap();
    p.atualiza();
    assert_eq!((tudo(&p), p.estragado, p.preso), (antes.clone(), false, false));
    p.escolhe(Some(0), false).unwrap();
    assert_eq!(l.guardado(), antes);

    l.escreve("nada");
    p.atualiza();
    assert_eq!((tudo(&p), p.estragado), (antes.clone(), true));
    p.escolhe(Some(1), false).unwrap();
    assert!(!p.estragado);
    assert_eq!(l.guardado(), antes);
    assert_eq!(l.tem(), ["perfis-estragado-1.json", ARQUIVO]);

    // some, e outra janela começa um arquivo sem os daqui: não é o mesmo que apagar
    fs::remove_file(l.arquivo()).unwrap();
    p.atualiza();
    let mut outra = l.abre();
    outra.cria("Pessoa B", false).unwrap();
    p.atualiza();
    assert_eq!(nomes(&p), ["Pessoa B", "Pessoa 1", "Pessoa 2", "Pessoa 3"]);
    p.escolhe(Some(1), false).unwrap();
    outra.atualiza();
    assert_eq!((nomes(&outra), l.guardado()), (nomes(&p), tudo(&p)));
}

/// Arquivo bom, mas preso por outro programa na hora de abrir: não é o mesmo que estragado. Ele não muda de nome, ninguém escreve por cima, e quando soltam tudo aparece.
#[test]
fn arquivo_preso() {
    let l = Lugar::novo();
    let mut a = l.abre();
    a.cria("Pessoa A", false).unwrap();
    aprende(&mut a, ":1", PONTO);
    let bom = l.texto();
    let preso = segura(&l.arquivo());
    let mut b = l.abre();
    assert!(b.lista.is_empty() && b.atual.is_none() && !b.estragado && b.preso);
    assert!(matches!(b.cria("Pessoa B", false), Err(Erro::Disco(_))));
    assert_eq!((l.tem(), nomes(&b)), (vec![ARQUIVO.to_string()], vec!["Pessoa B"]), "vale até fechar");
    drop(preso);
    assert_eq!(l.texto(), bom);
    b.janela(10, false).unwrap();
    assert!(!b.preso);
    let certo =
        [("Pessoa A".to_string(), (JANELA, pontos([(":1", PONTO)]))), ("Pessoa B".into(), (10, pontos([])))];
    assert_eq!(l.guardado(), certo.into());
    assert_eq!((l.tem(), escolhido(&b)), (vec![ARQUIVO.to_string()], Some("Pessoa B")));
}

/// Preso só por um instante, como um antivírus faz: insiste, e ninguém fica sabendo. Preso de vez, a janela não fica parada esperando.
#[test]
fn preso_por_um_instante() {
    let l = Lugar::novo();
    let mut a = l.abre();
    a.cria("Pessoa A", false).unwrap();
    a.cria("Pessoa B", false).unwrap();
    // vale uma de cinco: com o computador ocupado, quem solta pode acordar tarde
    let ninguem_soube = (0..5).any(|_| {
        let preso = segura(&l.arquivo());
        let solta = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            drop(preso);
        });
        let c = l.abre();
        solta.join().unwrap();
        !c.preso && c.lista.len() == 2
    });
    assert!(ninguem_soube);

    let _preso = segura(&l.arquivo());
    let demora = || {
        let t = Instant::now();
        assert!(l.abre().preso);
        t.elapsed()
    };
    // são 0,2 s. A folga é para o computador ocupado
    let menor = (0..5).map(|_| demora()).min().unwrap();
    assert!((Duration::from_millis(100)..Duration::from_millis(1500)).contains(&menor), "{menor:?}");
}

/// Em sessão nada é gravado: a mudança vale na hora e fica marcada, e vai toda de uma vez quando a tela manda.
#[test]
fn em_sessao_espera_a_vez() {
    let l = Lugar::novo();
    let mut p = l.abre();
    p.cria("Pessoa A", false).unwrap();
    aprende(&mut p, ":1", PONTO);
    assert!(!p.falta);
    let antes = l.texto();
    let id = p.atual.unwrap();
    p.guarda(id, ":1", PONTO.facil(), true).unwrap();
    p.janela(3, true).unwrap();
    let x = p.escolhido().unwrap();
    assert_eq!((x.pontos[":1"].gatilho, x.janela, p.falta), (44, 3, true));
    assert_eq!(l.texto(), antes);
    p.grava(true).unwrap();
    assert_eq!((l.texto(), p.falta), (antes, true), "ainda em sessão");
    p.grava(false).unwrap();
    assert!(!p.falta);
    let q = l.abre();
    let x = q.escolhido().unwrap();
    assert_eq!((x.pontos[":1"].gatilho, x.janela), (44, 3));

    // criar, escolher e apagar também esperam
    let antes = l.texto();
    p.cria("Pessoa B", true).unwrap();
    p.escolhe(Some(0), true).unwrap();
    p.apaga(true).unwrap();
    assert_eq!((nomes(&p), p.falta, l.texto()), (vec!["Pessoa B"], true, antes));
    p.grava(false).unwrap();
    assert_eq!(l.guardado().into_keys().collect::<Vec<_>>(), ["Pessoa B"]);
}

/// Duas ou três janelas mexendo ao acaso no mesmo arquivo: quem grava deixa no arquivo exatamente o que mostra, um perfil não troca de `id`, e nada fica ao lado.
#[test]
fn janelas_ao_acaso() {
    let l = Lugar::novo();
    let mut s = Sorteio::novo(5);
    let mut janelas: Vec<Perfis> = (0..3).map(|_| l.abre()).collect();
    let movimentos = [":1", ":2", "ramirez:1+2"];
    let mut cheias = 0;
    for vez in 0..500 {
        let p = &mut janelas[s.ate(3)];
        let quem_era: IndexMap<String, u64> = p.lista.iter().map(|x| (x.nome.clone(), x.id)).collect();
        let (n, oferta) = (p.lista.len(), s.ate(12));
        let gravou = match oferta {
            0..=3 => p.cria(&format!("Pessoa {}", s.ate(12)), false).is_ok(),
            4 => p.apaga(false).is_ok(),
            5 | 6 if n > 0 => p.escolhe(Some(s.ate(n)), false).is_ok(),
            7 => p.janela(s.escolhe(&JANELAS), false).is_ok(),
            8..=10 if p.atual.is_some() => {
                let ponto = PONTO.vezes(1.0 + s.fracao());
                p.guarda(p.atual.unwrap(), s.escolhe(&movimentos), ponto, false).is_ok()
            }
            _ => {
                p.atualiza();
                false
            }
        };
        cheias += u32::from(p.lista.len() == MAXIMO);
        assert!(p.lista.len() <= MAXIMO && !p.estragado && !p.preso, "{vez}");
        assert!(p.atual.is_none() || p.escolhido().is_some(), "{vez}");
        if gravou {
            assert_eq!(l.guardado(), tudo(p), "{vez}");
            assert_eq!(escolhido(&l.abre()), escolhido(p), "{vez}");
        }
        for x in &p.lista {
            // apagado noutra janela e criado de novo nesta, com o mesmo nome: é outro
            let criado = oferta <= 3 && gravou && p.atual == Some(x.id);
            let mesmo = quem_era.get(&x.nome).is_none_or(|id| *id == x.id);
            assert!(mesmo || criado, "{vez}");
        }

        let mut ids: Vec<u64> = p.lista.iter().map(|x| x.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), p.lista.len(), "{vez}");
    }
    assert!(cheias > 10, "{cheias}");
    assert_eq!(l.tem(), [ARQUIVO]);
}

/// "Mais fácil" e "Mais difícil" andam de 12,5% em 12,5%, entre 1,15 vez o repouso e 0,9 vez o esforço e no que a placa aceita, e o botão apaga no limite.
#[test]
fn mais_facil_e_mais_dificil() {
    for (repouso, esforco) in
        [(20, 120), (10, 15), (7, 15), (9, 14), (100, 151), (3, 400), (4000, 24000), (15000, 30000)]
    {
        let g = f64::from(repouso * esforco).sqrt() as i32;
        let cru = Ponto { canal: 0, gatilho: g, repouso, esforco, quando: 0 };
        let p = cru.vezes(1.0);
        assert_eq!(p.gatilho, g.min(20000), "o ponto da placa já cai dentro dos limites");
        let menor = (0..).find(|n| n * 100 >= 115 * repouso).unwrap();
        assert_eq!((p.menor(), p.maior()), (menor.max(10), (9 * esforco / 10).min(20000)));

        type Passo = fn(&Ponto) -> Ponto;
        type Pode = fn(&Ponto) -> bool;
        let sentidos: [(Passo, Pode, i32, f64); 2] = [
            (Ponto::facil, Ponto::pode_facil, p.menor(), 0.875),
            (Ponto::dificil, Ponto::pode_dificil, p.maior(), 1.125),
        ];
        for (passo, pode, fim, quanto) in sentidos {
            let (mut x, mut n) = (p, 0);
            while pode(&x) {
                let y = passo(&x);
                let (de, para) = (f64::from(x.gatilho), f64::from(y.gatilho));
                assert!((quanto < 1.0) == (para < de) && para != de, "{x:?} {y:?}");
                assert!(y.gatilho == fim || (para / de - quanto).abs() < 0.06, "{x:?} {y:?}");
                x = y;
                n += 1;
                assert!(n < 60);
            }
            assert_eq!((x.gatilho, passo(&x)), (fim, x));
            assert_eq!(x, Ponto { gatilho: fim, ..cru });
        }
    }
    assert_eq!((PONTO.facil().gatilho, PONTO.dificil().gatilho), (44, 56), "43,75 e 56,25");
}

/// O ponto que fica é o do canal que a placa aceitou com o maior esforço em relação ao repouso.
#[test]
fn o_ponto_que_sai_de_um_aprendizado() {
    let sinal = |qualidade, repouso, esforco, gatilho| Sinal {
        nivel: None,
        rede: 0,
        parada: 0,
        qualidade,
        repouso,
        esforco,
        gatilho,
    };
    let aprendido = |canais: [Sinal; 3], quais: &[usize], quando| {
        let leitura = Leitura {
            fase: 0,
            fim: 8,
            numero: 1,
            quais: 0,
            vez: 0,
            falta_ds: 0,
            gatilho: 0,
            levou_ds: 0,
            pico: 0,
            canais,
        };
        perfis::aprendido(&leitura, quais, quando)
    };
    let nada = sinal(0, 0, 0, 0);
    let bom = sinal(1, 20, 60, 34);
    assert_eq!(
        aprendido([bom, sinal(1, 30, 120, 60), sinal(1, 10, 900, 94)], &[1, 2], 5),
        Some(Ponto { canal: 1, gatilho: 60, repouso: 30, esforco: 120, quando: 5 }),
        "o canal 3 não é deste movimento"
    );
    let empate = aprendido([bom, bom, nada], &[1, 2], 5);
    assert_eq!(empate.map(|p| p.canal), Some(0), "entre dois iguais, o primeiro");
    let recusados = [0, 2, 3].map(|q| sinal(q, 20, 60, 34));
    assert_eq!(aprendido(recusados, &[1, 2, 3], 0), None);
    let sem_vao = [sinal(1, 0, 60, 10), sinal(1, 20000, 30001, 20000), nada];
    assert_eq!(aprendido(sem_vao, &[1, 2], 0), None);
}

/// O repouso ou o esforço mudou mais de 2 vezes. O ponto e o canal não contam.
#[test]
fn ponto_bem_diferente() {
    let casos = [
        (PONTO, false),
        (Ponto { repouso: 40, ..PONTO }, false),
        (Ponto { repouso: 41, ..PONTO }, true),
        (Ponto { repouso: 10, ..PONTO }, false),
        (Ponto { repouso: 9, ..PONTO }, true),
        (Ponto { esforco: 240, ..PONTO }, false),
        (Ponto { esforco: 241, ..PONTO }, true),
        (Ponto { esforco: 60, ..PONTO }, false),
        (Ponto { esforco: 59, ..PONTO }, true),
        (Ponto { gatilho: 500, canal: 1, ..PONTO }, false),
    ];
    for (outro, certo) in casos {
        assert_eq!(PONTO.bem_diferente(&outro), certo, "{outro:?}");
        assert_eq!(outro.bem_diferente(&PONTO), certo, "{outro:?}");
    }
}
