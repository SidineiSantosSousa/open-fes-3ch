//! A ligação e a sequência novas contra as gravações das antigas: os mesmos bytes, na mesma hora, com as mesmas ordens, têm de dar os mesmos envios, os mesmos avisos, na mesma ordem, e o mesmo retrato depois de cada passo.
//!
//! Linhas de uma gravação:
//! - `{"liga": número, "t": ms, "sorteia": [hex, ...], "v": {retrato}}`: nasceu uma ligação;
//! - `{"d": ms desde o passo anterior, "f": nome, "a": [argumentos], "r": resultado, "e": [o que saiu e o que ela contou], "v": {o que mudou no retrato}}`;
//! - `{"x": voltas, "d": ms de cada uma, "f": [nomes]}`: voltas sem bytes em que nada mudou;
//! - `{"corta": motivo}`: dali em diante o teste antigo mexeu por dentro, e não há o que repetir.

mod gravado;

use gravado::*;
use nucleo::ligacao::{Dono, Envio, Leitura, Lendo, Ligacao, Modo, Pedido, Programa};
use nucleo::perfis::Ponto;
use nucleo::sequencia::{Passo, Sequencia};
use nucleo::textos;
use serde_json::{Map, Value, json};
use std::collections::VecDeque;

/// Grupos de canais a que se pergunta se um clique vale.
const COMBINA: [&[usize]; 8] = [&[], &[1], &[2], &[3], &[1, 2], &[1, 3], &[2, 3], &[1, 2, 3]];

/// Quem usa a ligação: responde o que o cabo e o sorteio responderam na gravação, e anota tudo o que ouve.
#[derive(Default)]
struct Mundo {
    ms: i64,
    sorteios: VecDeque<Vec<u8>>,
    /// a cada envio deste passo, se a porta caiu
    caiu: VecDeque<bool>,
    ouviu: Vec<Value>,
    seq: Option<Sequencia>,
}

impl Mundo {
    /// Os três avisos que a sequência ouve. Só fora do tique dela, que tem o próprio ouvinte.
    fn conta(&mut self, dito: Value, acaba: impl FnOnce(&mut Sequencia) -> bool) -> bool {
        let acabou = self.seq.as_mut().is_some_and(acaba);
        let mut dito = dito;
        dito.as_array_mut().unwrap().push(acabou.into());
        self.ouviu.push(dito);
        acabou
    }
}

impl Dono for Mundo {
    fn agora(&self) -> f64 {
        self.ms as f64 / 1000.0
    }
    fn sorteia(&mut self, n: usize) -> Vec<u8> {
        // sorteio a mais também é diferença: aparece no que ela contou
        let b = self.sorteios.pop_front().unwrap_or_else(|| vec![0; n]);
        self.ouviu.push(json!(["sorteia", hex(&b)]));
        b
    }
    fn envia(&mut self, b: &[u8]) -> Envio {
        let caiu = self.caiu.pop_front().unwrap_or(false);
        self.ouviu.push(json!(["envia", escreve(b), i32::from(caiu)]));
        match caiu {
            true => Envio::Caiu { acabou: self.seq.as_mut().is_some_and(Sequencia::caiu) },
            false => Envio::Foi,
        }
    }
    fn avisa(&mut self, texto: &str, grave: bool) {
        self.ouviu.push(json!(["avisa", texto, grave]));
    }
    fn negada(&mut self, tipo: u8, resultado: u8) -> bool {
        self.conta(json!(["negada", tipo, resultado]), Sequencia::negada)
    }
    fn limitou(&mut self, canal: usize) -> bool {
        self.conta(json!(["limitou", canal]), Sequencia::limitou)
    }
    fn avisou(&mut self, canal: usize, bits: u32) -> bool {
        self.conta(json!(["avisou", canal, bits]), |s| s.avisou(bits))
    }
    fn acabou(&mut self, pedido: &Pedido, leitura: Option<&Leitura>) {
        self.ouviu.push(json!(["acabou", d_pedido(pedido), leitura.map(d_leitura)]));
    }
}

// ---- o retrato, com os nomes da gravação ----

/// Uma hora do ensaio, em milésimos. As duas pontas contam em milésimos inteiros divididos por 1000.
fn hora(s: f64) -> Value {
    let ms = (s * 1000.0).round();
    if ms / 1000.0 == s { json!(ms as i64) } else { json!(format!("{s:?} s")) }
}
fn escrito(x: f64) -> Value {
    json!(format!("{x:?}"))
}
fn d_ponto(p: &Ponto) -> Value {
    json!([p.canal, p.gatilho, p.repouso, p.esforco, p.quando])
}
fn d_pedido(p: &Pedido) -> Value {
    let tipo = match p.tipo {
        Lendo::Aprende => "aprende",
        Lendo::Prova => "prova",
        Lendo::Escuta => "escuta",
    };
    let (ponto, apagou) = (p.ponto.as_ref().map(d_ponto), p.apagou.map(hora));
    json!([tipo, p.canais, ponto, p.aceito, p.largou, apagou, p.maior])
}
fn d_leitura(x: &Leitura) -> Value {
    let canais: Vec<Value> = x
        .canais
        .iter()
        .map(|k| json!([k.nivel, k.rede, k.parada, k.qualidade, k.repouso, k.esforco, k.gatilho]))
        .collect();
    json!([x.fase, x.fim, x.numero, x.quais, x.vez, x.falta_ds, x.gatilho, x.levou_ds, x.pico, canais])
}
fn d_programa(p: &Programa) -> Value {
    let (ligado, repouso) = (escrito(p.ligado), escrito(p.repouso));
    let (subida, descida) = (escrito(p.subida), escrito(p.descida));
    json!([
        p.frequencia,
        p.fase,
        p.intervalo,
        ligado,
        repouso,
        subida,
        descida,
        p.duracao,
        p.canais,
        p.toque,
        p.inicio.map(escrito)
    ])
}

const DO_ESTADO: [&str; 21] = [
    "fase",
    "motivo",
    "canal",
    "passo",
    "testada",
    "programada",
    "parada_apertada",
    "pareando",
    "espera_s",
    "resta_s",
    "entrada_mv",
    "par_mv",
    "sai_mv",
    "pulados",
    "recusados",
    "correcao_mv",
    "por_toque",
    "leitor",
    "lendo",
    "energizada",
    "em_sessao",
];
const DO_CANAL: [&str; 8] = ["pedida", "agora", "saturado", "solto", "ligado", "saude", "puxa", "falta_s"];
const DA_LEITURA: [&str; 9] =
    ["fase", "fim", "numero", "quais", "vez", "falta_ds", "gatilho", "levou_ds", "pico"];
const DO_SINAL: [&str; 7] = ["nivel", "rede", "parada", "qualidade", "repouso", "esforco", "gatilho"];

fn retrato(l: &Ligacao, seq: Option<&Sequencia>, t: f64) -> Map<String, Value> {
    let mut r = Map::new();
    let mut poe = |nome: &str, valor: Value| {
        r.insert(nome.into(), valor);
    };
    let modo = match l.modo {
        Modo::Olhando => "olhando",
        Modo::Chamando => "chamando",
        Modo::Comando => "comando",
    };
    poe("modo", modo.into());
    poe("recusa", json!(l.recusa.map_or("", textos::recusa)));
    poe("quem", json!(l.quem));
    poe("placa", json!(l.placa.map(|x| hex(&x))));
    poe("canais", json!(l.canais));
    poe("programa", json!(l.programa.as_ref().map(d_programa)));
    poe("armar", json!(l.armar));
    poe("parada", json!(l.parada.map(hora)));
    poe("pedidas", json!(l.pedidas));
    poe("destino", json!(l.destino));
    poe("pedido", json!(l.pedido.as_ref().map(d_pedido)));

    let e = l.estado.as_ref();
    let valores = e.map(|e| {
        json!([
            e.fase,
            e.motivo,
            e.canal,
            e.passo,
            e.testada,
            e.programada,
            e.parada_apertada,
            e.pareando,
            e.espera_s,
            e.resta_s,
            e.entrada_mv,
            e.par_mv,
            e.sai_mv,
            e.pulados,
            e.recusados,
            e.correcao_mv,
            e.por_toque,
            e.leitor,
            e.lendo,
            e.energizada(),
            e.em_sessao()
        ])
    });
    for (i, nome) in DO_ESTADO.iter().enumerate() {
        poe(&format!("e.{nome}"), valores.as_ref().map_or(Value::Null, |v| v[i].clone()));
    }
    for c in 0..3 {
        let valores = e.map(|e| {
            let k = e.canais[c];
            json!([k.pedida, k.agora, k.saturado, k.solto, k.ligado, k.saude, k.puxa, k.falta_s])
        });
        for (i, nome) in DO_CANAL.iter().enumerate() {
            poe(&format!("e{}.{nome}", c + 1), valores.as_ref().map_or(Value::Null, |v| v[i].clone()));
        }
    }
    let x = l.leitura(t).map(d_leitura);
    for (i, nome) in DA_LEITURA.iter().enumerate() {
        poe(&format!("x.{nome}"), x.as_ref().map_or(Value::Null, |x| x[i].clone()));
    }
    for c in 0..3 {
        for (i, nome) in DO_SINAL.iter().enumerate() {
            poe(&format!("x{}.{nome}", c + 1), x.as_ref().map_or(Value::Null, |x| x[9][c][i].clone()));
        }
    }

    poe("sem_noticia", json!(l.sem_noticia(t)));
    poe("parada_atrasada", json!(l.parada_atrasada(t)));
    poe("velho", json!(l.velho()));
    poe("outra_placa", json!(l.outra_placa()));
    poe("esperando", json!(l.esperando()));
    poe("ocupada", json!(l.ocupada()));
    poe("tem_chave", json!(l.tem_chave()));
    poe("subindo", json!(l.subindo()));
    poe("toque_espera", json!(l.toque_espera()));
    poe("vai_escutar", json!(l.vai_escutar()));
    poe("escutando", json!(l.escutando()));
    poe("pode", json!([l.pode(t, 1), l.pode(t, 4), l.pode(t, 7), l.pode(t, 5) || l.pode(t, 6)]));
    poe("arrastar", json!([1, 2, 3].map(|c| l.pode_arrastar(c))));
    poe("ponto", json!([1, 2, 3].map(|c| l.ponto(c))));
    poe("presa", json!([1, 2, 3].map(|c| l.presa(c))));
    poe("contraindo", json!([1, 2, 3].map(|c| l.contraindo(c))));
    poe("pronto", json!(COMBINA.map(|c| l.pronto(t, c))));
    poe("ler", json!(COMBINA.map(|c| l.pode_ler(t, c))));
    poe("escutar", json!(COMBINA.map(|c| l.pode_escutar(t, c))));
    poe("seq", json!(seq.map(|s| json!([s.n, s.fim, s.texto(t)]))));
    r
}

// ---- os argumentos ----

/// Um número com casas vem escrito, para não perder nenhuma.
fn real(x: &Value) -> f64 {
    texto(x).parse().unwrap_or_else(|_| panic!("esperava um número: {x}"))
}
fn sim(x: &Value) -> bool {
    x.as_bool().unwrap_or_else(|| panic!("esperava sim ou não: {x}"))
}
fn canal(x: &Value) -> usize {
    inteiro(x) as usize
}
fn canais(x: &Value) -> Vec<usize> {
    itens(x).iter().map(canal).collect()
}
fn ponto(x: &Value) -> Ponto {
    let n = |i: usize| inteiro(&x[i]);
    Ponto {
        canal: n(0) as usize,
        gatilho: n(1) as i32,
        repouso: n(2) as i32,
        esforco: n(3) as i32,
        quando: n(4),
    }
}
fn programa(x: &Value) -> Programa {
    Programa {
        frequencia: inteiro(&x[0]),
        fase: inteiro(&x[1]),
        intervalo: inteiro(&x[2]),
        ligado: real(&x[3]),
        repouso: real(&x[4]),
        subida: real(&x[5]),
        descida: real(&x[6]),
        duracao: inteiro(&x[7]),
        canais: canais(&x[8]),
        toque: sim(&x[9]),
        inicio: [0, 1, 2].map(|i| real(&x[10][i])),
    }
}
fn passo(x: &Value) -> Passo {
    let resto = &itens(x)[1..];
    match texto(&x[0]) {
        "corrente" => Passo::Corrente(canal(&resto[0]), inteiro(&resto[1]) as i32),
        "espera" => Passo::Espera(real(&resto[0])),
        "toque" => Passo::Toque(resto.iter().map(canal).collect()),
        "solta" => Passo::Solta,
        outro => panic!("passo {outro}"),
    }
}

/// Faz no novo o que a linha diz que se fez no antigo, e devolve o que ele respondeu.
fn faz(l: &mut Ligacao, m: &mut Mundo, nome: &str, a: &[Value]) -> Value {
    match nome {
        "usa_chave" => match l.usa_chave(m, &junta(&a[0])) {
            Ok(()) => Value::Null,
            Err(e) => json!({ "erro": e }),
        },
        "comanda" => l.comanda(m).into(),
        "solta" => {
            l.solta(m);
            Value::Null
        }
        "para" => {
            l.para(m);
            Value::Null
        }
        "testa" => l.testa(m).into(),
        "reconhece" => l.reconhece(m).into(),
        "inicia" => l.inicia(m).into(),
        "arma" => l.arma(m, &programa(&a[0])).into(),
        "corrente" => l.corrente(m, canal(&a[0]), inteiro(&a[1]) as i32).into(),
        "passo" => l.passo(m, canal(&a[0]), a[1].as_i64().map(|x| x as i32)).into(),
        "pega" => l.pega(canal(&a[0])).into(),
        "leva" => l.leva(m, canal(&a[0]), inteiro(&a[1]) as i32).into(),
        "larga" => {
            l.larga(canal(&a[0]));
            Value::Null
        }
        "desiste" => {
            l.desiste(m, canal(&a[0]));
            Value::Null
        }
        "sai" => l.sai(m).into(),
        "toca" => l.toca(m, &canais(&a[0])).into(),
        "ensina" => l.ensina(m, &canais(&a[0])).into(),
        "prova" => l.prova(m, &canais(&a[0]), &ponto(&a[1]), inteiro(&a[2]) as u8).into(),
        "escuta" => l.escuta(m, &canais(&a[0]), &ponto(&a[1]), inteiro(&a[2]) as u8).into(),
        "cancela" => l.cancela(m).into(),
        "fecha" => {
            l.fecha();
            Value::Null
        }
        "tique" => {
            l.tique(m);
            Value::Null
        }
        "recebe" => {
            l.recebe(m, &a.first().map(bytes).unwrap_or_default());
            Value::Null
        }
        "cabo_caiu" => {
            let acabou = m.seq.as_mut().is_some_and(Sequencia::caiu);
            l.cabo_caiu(m, acabou);
            Value::Null
        }
        "sequencia" => {
            let passos = itens(&a[0]).iter().map(passo).collect();
            m.seq = Some(Sequencia::nova(l, m.agora(), passos));
            Value::Null
        }
        "seq.tique" => {
            let mut seq = m.seq.take().expect("sem sequência");
            seq.tique(l, m);
            m.seq = Some(seq);
            Value::Null
        }
        "seq.acaba" => {
            let acabou = m.seq.as_mut().expect("sem sequência").acaba(texto(&a[0]));
            if acabou {
                l.para(m);
            }
            acabou.into()
        }
        outro => panic!("não sei fazer {outro}"),
    }
}

/// O retrato antigo de agora, e a comparação com o novo.
struct Confere {
    antigo: Map<String, Value>,
}

impl Confere {
    fn muda(&mut self, linha: &Value) {
        if let Some(Value::Object(v)) = linha.get("v") {
            for (k, x) in v {
                self.antigo.insert(k.clone(), x.clone());
            }
        }
    }
    fn igual(&self, l: &Ligacao, m: &Mundo, conta: &mut Conta) -> Result<(), String> {
        let novo = retrato(l, m.seq.as_ref(), m.agora());
        if self.antigo.len() != novo.len() {
            return Err(format!("o retrato tem {} campos, e o novo {}", self.antigo.len(), novo.len()));
        }
        for (nome, antigo) in &self.antigo {
            let novo = novo.get(nome).ok_or_else(|| format!("falta {nome} no retrato novo"))?;
            if let Some(d) = diferenca(nome, antigo, novo, &mut conta.campos) {
                return Err(d);
            }
        }
        Ok(())
    }
}

/// Um passo: prepara o que o mundo vai responder, faz, e compara o resultado, o que se ouviu e o retrato.
fn anda(
    l: &mut Ligacao,
    m: &mut Mundo,
    nome: &str,
    linha: &Value,
    confere: &mut Confere,
    conta: &mut Conta,
) -> Result<(), String> {
    let mut ouviu = linha.get("e").cloned().unwrap_or(json!([]));
    // o último dado de "acabou" não servia para nada, e o programa novo não o manda
    for x in ouviu.as_array_mut().into_iter().flatten().filter(|x| x[0] == "acabou") {
        x.as_array_mut().expect("cada aviso é uma lista").pop();
    }
    m.ouviu.clear();
    m.sorteios.clear();
    m.caiu.clear();
    for x in itens(&ouviu) {
        match texto(&x[0]) {
            "sorteia" => m.sorteios.push_back(de_hex(texto(&x[1]))),
            "envia" => m.caiu.push_back(x[2] == 1),
            _ => {}
        }
    }
    let r = faz(l, m, nome, linha.get("a").map_or(&[], |a| itens(a)));
    conta.passos += 1;
    let novo = Value::Array(std::mem::take(&mut m.ouviu));
    if let Some(d) = diferenca("o que ela disse", &ouviu, &novo, &mut conta.campos) {
        return Err(d);
    }
    if let Some(d) =
        diferenca("o que devolveu", linha.get("r").unwrap_or(&Value::Null), &r, &mut conta.campos)
    {
        return Err(d);
    }
    confere.muda(linha);
    confere.igual(l, m, conta)
}

fn repete(_: &str, linhas: &[Value], conta: &mut Conta) -> Result<(), String> {
    let mut agora: Option<(Ligacao, Mundo, Confere)> = None;
    for (n, linha) in linhas.iter().enumerate() {
        let aqui =
            |quando: i64, nome: &str, d: String| format!("linha {}, aos {quando} ms, {nome}: {d}", n + 1);
        if linha.get("liga").is_some() && linha.get("t").is_some() {
            let mut m = Mundo { ms: inteiro(&linha["t"]), ..Mundo::default() };
            m.sorteios = itens(&linha["sorteia"]).iter().map(|x| de_hex(texto(x))).collect();
            let l = Ligacao::nova(&mut m);
            let sorteou = Value::Array(m.ouviu.drain(..).map(|x| x[1].clone()).collect());
            let mut confere = Confere { antigo: Map::new() };
            confere.muda(linha);
            conta.nascidos += 1;
            diferenca("sorteia", &linha["sorteia"], &sorteou, &mut conta.campos)
                .map_or(Ok(()), Err)
                .and_then(|()| confere.igual(&l, &m, conta))
                .map_err(|d| aqui(m.ms, "ao nascer", d))?;
            agora = Some((l, m, confere));
            continue;
        }
        let Some((l, m, confere)) = &mut agora else {
            return Err(format!("linha {}: sem ligação", n + 1));
        };
        if linha.get("corta").is_some() {
            agora = None;
            continue;
        }
        let d = linha.get("d").map_or(0, inteiro);
        if let Some(voltas) = linha.get("x") {
            for _ in 0..inteiro(voltas) {
                m.ms += d;
                for nome in itens(&linha["f"]) {
                    let nome = texto(nome);
                    anda(l, m, nome, &Value::Null, confere, conta).map_err(|d| aqui(m.ms, nome, d))?;
                }
            }
            continue;
        }
        m.ms += d;
        let nome = texto(&linha["f"]);
        anda(l, m, nome, linha, confere, conta).map_err(|d| aqui(m.ms, nome, d))?;
    }
    Ok(())
}

#[test]
fn a_ligacao_responde_como_a_antiga() {
    repete_todas("ligacao", repete);
}
