//! Programas tirados de estudos, os mesmos do aplicativo. Sem tela.
//! No PC eles servem só para repetir a forma dos pulsos numa carga artificial.
//!
//! Os dois arquivos de ../programas entram no programa na hora de compilar: ele não procura nada no disco.

use crate::ligacao;
use crate::numeros::{arredonda, arredonda1, virg};
use indexmap::IndexMap;
use serde::Deserialize;
use std::sync::LazyLock;

const PROGRAMAS: &str = include_str!("../../../programas/programas.json");
const BRACO: &str = include_str!("../../../programas/braco.json");

/// o que a placa aceita, em µs
pub const FASE: (i64, i64) = (120, 500);
/// o menor da placa: os estudos não dizem o intervalo entre as duas fases
pub(crate) const INTERVALO: i64 = 80;

/// Os campos do ensaio, na ordem da tela.
pub const CAMPOS: [&str; 8] = [
    "Frequência (Hz)",
    "Fase (µs)",
    "Intervalo (µs)",
    "Duração (s)",
    "Ligado firme (s)",
    "Repouso (s)",
    "Subida (s)",
    "Descida (s)",
];

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Canal {
    /// de 1 a 3
    pub canal: usize,
    #[serde(default)]
    pub inicio: f64,
    /// por toque: em qual dos movimentos ele entra
    #[serde(default)]
    pub botao: usize,
}

/// O que o artigo diz. O que ele não diz fica de fora.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Valores {
    pub hz: Option<f64>,
    pub fase_us: Option<f64>,
    pub ligado: Option<f64>,
    pub repouso: Option<f64>,
    pub subida: Option<f64>,
    pub descida: Option<f64>,
    pub minutos: Option<f64>,
    pub toque: Option<bool>,
    pub canais: Option<Vec<Canal>>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Etapa {
    pub nome: String,
    pub muda: Valores,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Face {
    Dorso,
    Palma,
}

/// Um eletrodo no desenho. Medidas em milímetros.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eletrodo {
    pub canal: usize,
    pub face: Face,
    pub x: f64,
    pub y: f64,
    /// altura
    pub mm: Option<f64>,
    /// largura, quando não é igual à altura
    pub largo: Option<f64>,
    #[serde(default)]
    pub redondo: bool,
    pub lugar: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eletrodos {
    /// medida, marcos, figura, musculo ou outra
    pub precisao: String,
    pub texto: String,
    pub fonte: Option<String>,
    pub tamanho: Option<String>,
    pub pontos: Vec<Eletrodo>,
    /// dois marcos do braço, para a linha tracejada
    pub linha: Option<[String; 2]>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Estudo {
    pub codigo: String,
    pub grupo: String,
    pub nome: String,
    pub fonte: String,
    pub link: String,
    pub para: String,
    pub dose: String,
    pub resultado: String,
    pub observacao: Option<String>,
    pub onde: String,
    #[serde(default)]
    pub faixas: IndexMap<String, (f64, f64)>,
    #[serde(default)]
    pub notas: IndexMap<String, String>,
    pub valores: Valores,
    #[serde(default)]
    pub etapas: Vec<Etapa>,
    #[serde(default)]
    pub movimentos: Vec<String>,
    pub eletrodos: Eletrodos,
    /// a duração impressa no artigo
    pub fase_us: Option<i64>,
    /// ela é de cada fase? Nada: o artigo não diz
    pub por_fase: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grupo {
    pub codigo: String,
    pub nome: String,
    pub resumo: Option<String>,
}

/// O desenho do braço, em milímetros.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Braco {
    /// x menor, y menor, x maior, y maior
    pub caixa: [f64; 4],
    pub contorno: String,
    pub dorso: Vec<String>,
    pub palma: Vec<String>,
    pub marcos: IndexMap<String, [f64; 2]>,
}

pub struct Biblioteca {
    pub grupos: Vec<Grupo>,
    pub precisao: IndexMap<String, String>,
    pub palavras: String,
    pub programas: Vec<Estudo>,
    pub braco: Braco,
}

#[derive(Deserialize)]
struct Arquivo {
    formato: i64,
    grupos: Vec<Grupo>,
    precisao: IndexMap<String, String>,
    palavras: String,
    programas: Vec<Estudo>,
}

impl Biblioteca {
    /// A que veio dentro do programa.
    pub fn nossa() -> &'static Biblioteca {
        static NOSSA: LazyLock<Biblioteca> = LazyLock::new(|| {
            Biblioteca::le(PROGRAMAS, BRACO)
                .expect("os programas que vieram dentro deste estão certos: há um teste disso")
        });
        &NOSSA
    }

    /// Lê e confere tudo o que a lista e o ensaio usam.
    pub fn le(programas: &str, braco: &str) -> Result<Biblioteca, String> {
        let a: Arquivo = serde_json::from_str(programas).map_err(|e| format!("programas.json: {e}"))?;
        if a.formato != 1 {
            return Err("programas.json é de uma versão que este programa não conhece.".into());
        }
        let braco = serde_json::from_str(braco).map_err(|e| format!("braco.json: {e}"))?;
        let Arquivo { grupos, precisao, palavras, programas, .. } = a;
        let b = Biblioteca { grupos, precisao, palavras, programas, braco };
        b.confere()?;
        Ok(b)
    }

    fn confere(&self) -> Result<(), String> {
        let b = &self.braco;
        for d in std::iter::once(&b.contorno).chain(&b.dorso).chain(&b.palma) {
            traco(d).map_err(|e| format!("braco.json: {e}"))?;
        }
        if self.programas.is_empty() {
            return Err("nenhum programa".into());
        }
        for p in &self.programas {
            let erro = |o_que: &str| Err(format!("O arquivo está incompleto em \"{}\": {o_que}.", p.codigo));
            let e = &p.eletrodos;
            if self.grupo(&p.grupo).is_none() {
                return erro("grupo");
            }
            if !self.precisao.contains_key(&e.precisao) {
                return erro("precisão");
            }
            if e.pontos.is_empty() || e.pontos.iter().any(|x| !(1..=3).contains(&x.canal)) {
                return erro("eletrodo sem lugar no desenho");
            }
            if e.linha.iter().flatten().any(|m| !b.marcos.contains_key(m)) {
                return erro("marco do braço");
            }
            for etapa in 0..p.etapas.len().max(1) {
                let canais = ensaio(p, etapa, None).canais;
                if canais.is_empty() || canais.iter().any(|(c, _)| !(1..=3).contains(c)) {
                    return erro("sem canais");
                }
            }
        }
        Ok(())
    }

    pub fn grupo(&self, codigo: &str) -> Option<&Grupo> {
        self.grupos.iter().find(|g| g.codigo == codigo)
    }
    pub fn do_grupo(&self, codigo: &str) -> Vec<&Estudo> {
        self.programas.iter().filter(|p| p.grupo == codigo).collect()
    }
    pub fn estudo(&self, codigo: &str) -> Option<&Estudo> {
        self.programas.iter().find(|p| p.codigo == codigo)
    }
}

/// Um pedaço de um caminho de SVG, em coordenadas absolutas.
#[derive(Clone, Debug, PartialEq)]
pub enum Traco {
    Vai(f64, f64),
    /// dois pontos de controle e o fim
    Curva([f64; 6]),
    /// um ponto de controle e o fim
    Arco([f64; 4]),
    Fecha,
}

/// Um caminho de SVG com M, C, Q e Z, em coordenadas absolutas.
pub fn traco(d: &str) -> Result<Vec<Traco>, String> {
    let nao_sei = || format!("não sei desenhar \"{}\"", d.chars().take(20).collect::<String>());
    if !d.starts_with('M') {
        return Err(nao_sei());
    }
    let mut tracos = vec![];
    for (i, letra) in d.match_indices(['M', 'C', 'Q', 'Z']) {
        let resto = &d[i + 1..];
        let resto = &resto[..resto.find(['M', 'C', 'Q', 'Z']).unwrap_or(resto.len())];
        let separado = resto.replace('-', " -");
        let numeros = separado.split([' ', ',']).filter(|x| !x.is_empty()).map(str::parse);
        let v: Vec<f64> = numeros.collect::<Result<_, _>>().map_err(|_| nao_sei())?;
        match (letra, v.as_slice()) {
            ("M", &[x, y]) => tracos.push(Traco::Vai(x, y)),
            ("Q", &[a, b, x, y]) => tracos.push(Traco::Arco([a, b, x, y])),
            ("Z", []) => tracos.push(Traco::Fecha),
            ("C", v) => match v.as_chunks() {
                (curvas @ [_, ..], []) => tracos.extend(curvas.iter().copied().map(Traco::Curva)),
                _ => return Err(nao_sei()),
            },
            _ => return Err(nao_sei()),
        }
    }
    Ok(tracos)
}

/// "a, b e c"
pub fn lista<T: AsRef<str>>(xs: &[T]) -> String {
    match xs {
        [] => String::new(),
        [so] => so.as_ref().into(),
        [comeco @ .., ultimo] => {
            let comeco: Vec<&str> = comeco.iter().map(AsRef::as_ref).collect();
            format!("{} e {}", comeco.join(", "), ultimo.as_ref())
        }
    }
}

pub fn nome(p: &Estudo, etapa: usize) -> String {
    match p.etapas.get(etapa) {
        Some(e) => format!("{}, {}", p.nome, e.nome.to_lowercase()),
        None => p.nome.clone(),
    }
}

/// Os valores do estudo nesta etapa.
pub fn valores(p: &Estudo, etapa: usize) -> Valores {
    let v = p.valores.clone();
    let Some(Etapa { muda, .. }) = p.etapas.get(etapa) else { return v };
    Valores {
        hz: muda.hz.or(v.hz),
        fase_us: muda.fase_us.or(v.fase_us),
        ligado: muda.ligado.or(v.ligado),
        repouso: muda.repouso.or(v.repouso),
        subida: muda.subida.or(v.subida),
        descida: muda.descida.or(v.descida),
        minutos: muda.minutos.or(v.minutos),
        toque: muda.toque.or(v.toque),
        canais: muda.canais.clone().or(v.canais),
    }
}

/// Por toque: o nome e os canais de cada botão, como no aplicativo.
pub fn movimentos(p: &Estudo) -> Vec<(String, Vec<usize>)> {
    let canais = valores(p, 0).canais.unwrap_or_default();
    let do_botao = |i| canais.iter().filter(|c| c.botao == i).map(|c| c.canal).collect();
    p.movimentos.iter().enumerate().map(|(i, m)| (m.clone(), do_botao(i))).collect()
}

/// Leituras possíveis da duração impressa no artigo, em µs por fase, da menor carga para a maior. Só uma, se ele diz o que ela conta. Vazia: a pessoa digita.
pub fn fases(p: &Estudo) -> Vec<i64> {
    let leituras = match (p.fase_us, p.por_fase) {
        (None, _) => vec![],
        (Some(f), None) => vec![f / 2, f],
        (Some(f), Some(true)) => vec![f],
        (Some(f), Some(false)) => vec![f / 2],
    };
    leituras.into_iter().filter(|f| (FASE.0..=FASE.1).contains(f)).collect()
}

/// O que vai para o ensaio. Nada num campo: o estudo não diz, e a pessoa digita.
#[derive(Clone, Debug, PartialEq)]
pub struct Ensaio {
    /// na ordem de `CAMPOS`. "Ligado firme" é só a parte sem rampas; no arquivo dos programas "ligado" conta as rampas
    pub campos: [Option<f64>; 8],
    /// canal de 1 a 3 e quando ele começa
    pub canais: Vec<(usize, f64)>,
    pub toque: bool,
}

pub fn ensaio(p: &Estudo, etapa: usize, fase: Option<i64>) -> Ensaio {
    let v = valores(p, etapa);
    let firme = match (v.ligado, v.subida, v.descida) {
        (Some(l), Some(s), Some(d)) => Some(arredonda1(l - s - d)),
        _ => None,
    };
    let duracao = v.minutos.map(|m| arredonda(m * 60.0).min(ligacao::DURACAO_MAX) as f64);
    let canais: IndexMap<_, _> = v.canais.iter().flatten().map(|c| (c.canal, c.inicio)).collect();
    Ensaio {
        campos: [
            v.hz,
            fase.map(|f| f as f64),
            Some(INTERVALO as f64),
            duracao,
            firme,
            v.repouso,
            v.subida,
            v.descida,
        ],
        canais: canais.into_iter().collect(),
        toque: v.toque.unwrap_or(false),
    }
}

/// O que um extremo do estudo limita na tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extremo {
    /// um campo, pelo lugar dele em `CAMPOS`
    Campo(usize),
    /// a contração inteira: subida, ligado firme e descida
    Inteira,
}

/// O menor e o maior valor do estudo quando ele não dá um só.
pub fn extremos(p: &Estudo, etapa: usize) -> Vec<(Extremo, f64, f64)> {
    let v = valores(p, etapa);
    let faixa = |k: &str| p.faixas.get(k).copied();
    let mut r = vec![];
    for (k, campo) in [("hz", 0), ("fase_us", 1), ("repouso", 5), ("subida", 6), ("descida", 7)] {
        if let Some((mut a, b)) = faixa(k) {
            // sem dizer se é por fase, pode ser o pulso inteiro
            if k == "fase_us" && p.por_fase.is_none() {
                a /= 2.0;
            }
            r.push((Extremo::Campo(campo), a, b));
        }
    }
    let sem_rampas = v.subida.is_none() || v.descida.is_none();
    if let Some((a, b)) = faixa("ligado").or(v.ligado.filter(|_| sem_rampas).map(|l| (l, l))) {
        r.push((Extremo::Inteira, a, b));
    }
    r
}

/// Os valores do estudo em palavras, e o que ele não diz.
pub fn pulsos(p: &Estudo, etapa: usize) -> String {
    let v = valores(p, etapa);
    // um valor só, ou os dois extremos. Nada: o estudo não diz
    let numero = |k: &str, x: Option<f64>| match (x, p.faixas.get(k)) {
        (Some(x), _) => Some(virg(x)),
        (None, Some((a, b))) => Some(format!("de {} a {}", virg(*a), virg(*b))),
        _ => None,
    };
    let fase = p.fase_us.map(|f| f as f64).or(v.fase_us);
    let da_fase = match p.por_fase {
        None => "µs, sem dizer se é por fase",
        Some(true) => "µs por fase",
        Some(false) => "µs",
    };
    let mut da_contracao = "s em cada contração".to_string();
    let mut rampas_ditas = false;
    if let (Some(s), Some(d), Some(_)) = (v.subida, v.descida, numero("ligado", v.ligado)) {
        da_contracao += &format!(", contando {} s de subida e {} s de descida", virg(s), virg(d));
        rampas_ditas = true;
    }
    let linhas = [
        ("hz", v.hz, "Hz", "a frequência"),
        ("fase_us", fase, da_fase, "a duração do pulso"),
        ("ligado", v.ligado, &da_contracao, "o tempo de cada contração"),
        ("subida", v.subida, "s de subida", "a subida"),
        ("descida", v.descida, "s de descida", "a descida"),
        ("repouso", v.repouso, "s de descanso", "o descanso"),
        ("minutos", v.minutos, "min por sessão", "o tempo de sessão"),
    ];
    let (mut t, mut falta) = (vec![], vec![]);
    for (k, x, resto, nome) in linhas {
        let nota = p.notas.get(k).map(|nota| entre_parenteses(nota)).unwrap_or_default();
        match numero(k, x) {
            None => falta.push(nome),
            Some(_) if rampas_ditas && matches!(k, "subida" | "descida") => {}
            Some(n) => t.push(format!("{n} {resto}{nota}")),
        }
    }

    let mut frases = vec![format!("{}.", t.join("; "))];
    let tarde = v.canais.iter().flatten().filter(|c| c.inicio != 0.0);
    frases.extend(tarde.map(|c| format!("O canal {} começa {} s depois.", c.canal, virg(c.inicio))));
    if v.toque == Some(true) {
        frases.push("Cada contração espera um toque.".into());
    }
    if !falta.is_empty() {
        frases.push(format!("O estudo não diz {}.", lista(&falta)));
    }
    frases.join(" ")
}

/// A nota do artigo dentro da frase: sem a maiúscula do começo e sem o ponto do fim.
fn entre_parenteses(nota: &str) -> String {
    let mut letras = nota.chars();
    letras.next_back();
    let comeco: String = letras.next().map(|c| c.to_lowercase().collect()).unwrap_or_default();
    format!(" ({comeco}{})", letras.as_str())
}
