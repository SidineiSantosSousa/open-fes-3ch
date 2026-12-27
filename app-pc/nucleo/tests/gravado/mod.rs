//! O que os dois repetidores usam: onde estão as gravações, como se lê uma e como se comparam os valores.
//!
//! Uma gravação é o que o programa antigo, em Python, fez num teste: uma linha de JSON por passo. O repetidor faz o mesmo no programa novo e exige o mesmo em tudo.
//! As desta pasta rodam sempre. Um conjunto maior, com a mesma arrumação, vem da pasta escrita na variável `GRAVADO`.

pub use nucleo::viva::{de_hex, hex};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

/// Quantas gravações andam ao mesmo tempo.
const JUNTAS: usize = 4;
/// Quantas diferenças aparecem no relato.
const MOSTRA: usize = 40;

/// Os textos que o programa novo mudou de propósito: como o antigo dizia, e como se diz agora.
const MUDOU: [(&str, &str); 3] = [
    (
        "O canal ainda está no descanso entre duas contrações.",
        "Um canal ainda contrai, descansa ou vai começar. Espere e clique de novo.",
    ),
    ("o esforço ficou parecido com o repouso", "o esforço foi fraco ou curto demais"),
    ("isso soltaria a contração", "isso começaria a contração"),
];

/// O motivo 25, que na T3 agora diz também outra causa: como se diz agora, e como o antigo dizia nas duas placas.
const NA_T3: [(&str, &str); 2] = [
    ("O programa da placa atrasou ou ficou sem ler as tensões.", "O programa da placa atrasou."),
    (
        "Se repetir, ou se a parada aparecer apertada sem estar, tire os 12 V e não use a placa.",
        "Se repetir, não use a placa.",
    ),
];

/// Quanto foi comparado.
#[derive(Clone, Copy, Debug, Default)]
pub struct Conta {
    pub gravacoes: u64,
    /// ligações ou painéis que nasceram nelas
    pub nascidos: u64,
    pub passos: u64,
    pub campos: u64,
}

impl Conta {
    pub fn soma(&mut self, outra: Conta) {
        self.gravacoes += outra.gravacoes;
        self.nascidos += outra.nascidos;
        self.passos += outra.passos;
        self.campos += outra.campos;
    }
}

/// Os arquivos de `tipo` ("ligacao" ou "painel"): os daqui e os do conjunto maior.
fn arquivos(tipo: &str) -> Vec<PathBuf> {
    let daqui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/gravado");
    let maior = std::env::var_os("GRAVADO").map(PathBuf::from);
    let mut todos = vec![];
    for pasta in [Some(daqui), maior].into_iter().flatten() {
        let pasta = pasta.join(tipo);
        let itens = fs::read_dir(&pasta).unwrap_or_else(|e| panic!("{}: {e}", pasta.display()));
        todos
            .extend(itens.map(|x| x.unwrap().path()).filter(|x| x.extension().is_some_and(|e| e == "jsonl")));
    }
    // `SO` deixa rodar só as que têm este pedaço no nome
    if let Ok(so) = std::env::var("SO") {
        todos.retain(|x| x.to_string_lossy().contains(&so));
    }
    todos.sort();
    todos
}

/// Repete todas as gravações. `repete` recebe o nome do teste e as linhas, e devolve quanto comparou ou a primeira diferença.
pub fn repete_todas(tipo: &str, repete: impl Fn(&str, &[Value], &mut Conta) -> Result<(), String> + Sync) {
    let fila = Mutex::new(arquivos(tipo).into_iter());
    let total = Mutex::new((Conta::default(), vec![]));
    std::thread::scope(|s| {
        for _ in 0..JUNTAS {
            s.spawn(|| {
                loop {
                    let Some(caminho) = fila.lock().unwrap().next() else {
                        break;
                    };
                    let nome = caminho.file_stem().unwrap().to_string_lossy().into_owned();
                    let texto = fs::read_to_string(&caminho).unwrap();
                    let texto = MUDOU.iter().fold(texto, |t, (era, agora)| t.replace(era, agora));
                    let linhas: Vec<Value> =
                        texto.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
                    let mut conta = Conta { gravacoes: 1, ..Conta::default() };
                    let deu = repete(&nome, &linhas, &mut conta);
                    let mut total = total.lock().unwrap();
                    total.0.soma(conta);
                    if let Err(diferenca) = deu {
                        total.1.push(format!("{nome}, {diferenca}"));
                    }
                }
            });
        }
    });
    let (conta, mut ruins) = total.into_inner().unwrap();
    println!(
        "{tipo}: {} gravações, com {} começos, {} passos, {} campos comparados, {} gravações com diferença",
        conta.gravacoes,
        conta.nascidos,
        conta.passos,
        conta.campos,
        ruins.len()
    );
    ruins.sort();
    assert!(conta.gravacoes > 0, "nenhuma gravação de {tipo}");
    let quantas = ruins.len();
    ruins.truncate(MOSTRA);
    assert!(ruins.is_empty(), "{quantas} gravações com diferença:\n{}", ruins.join("\n"));
}

/// Os dois dizem o mesmo, fora o que mudou de propósito só na T3.
fn iguais(antigo: &Value, novo: &Value) -> bool {
    let como_era = |novo: &str| NA_T3.iter().fold(novo.to_string(), |t, (agora, era)| t.replace(agora, era));
    antigo == novo || antigo.as_str().zip(novo.as_str()).is_some_and(|(a, b)| a == como_era(b))
}

/// O primeiro lugar em que os dois são diferentes, ou nada. Conta cada valor comparado.
pub fn diferenca(onde: &str, antigo: &Value, novo: &Value, campos: &mut u64) -> Option<String> {
    match (antigo, novo) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a
            .iter()
            .zip(b)
            .enumerate()
            .find_map(|(i, (a, b))| diferenca(&format!("{onde}[{i}]"), a, b, campos)),
        (Value::Object(a), Value::Object(b)) if a.len() == b.len() && a.keys().all(|k| b.contains_key(k)) => {
            a.iter().find_map(|(k, a)| diferenca(&format!("{onde}.{k}"), a, &b[k], campos))
        }
        _ => {
            *campos += 1;
            (!iguais(antigo, novo)).then(|| format!("{onde}: o antigo {antigo}, o novo {novo}"))
        }
    }
}

/// O texto de um valor que tem de ser texto.
pub fn texto(x: &Value) -> &str {
    x.as_str().unwrap_or_else(|| panic!("esperava um texto: {x}"))
}
pub fn inteiro(x: &Value) -> i64 {
    x.as_i64().unwrap_or_else(|| panic!("esperava um número inteiro: {x}"))
}
pub fn itens(x: &Value) -> &[Value] {
    x.as_array().unwrap_or_else(|| panic!("esperava uma lista: {x}"))
}

/// Bytes do cabo: texto, ou `{"hex": ...}` quando não são.
pub fn bytes(x: &Value) -> Vec<u8> {
    match x {
        Value::Object(o) => de_hex(texto(&o["hex"])),
        _ => texto(x).as_bytes().to_vec(),
    }
}
/// O contrário de `bytes`.
pub fn escreve(b: &[u8]) -> Value {
    match std::str::from_utf8(b) {
        Ok(t) if t.chars().all(|c| matches!(c, '\n' | '\r' | ' '..='~')) => t.into(),
        _ => serde_json::json!({ "hex": hex(b) }),
    }
}
/// Uma chave de aparelho vem em pedaços: inteira, ela não fica em arquivo nenhum.
pub fn junta(x: &Value) -> String {
    itens(x).iter().map(texto).collect()
}
