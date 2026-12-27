//! O que a placa T3 aprendeu do sinal do músculo, por perfil e por movimento. Fica só neste PC, num arquivo do usuário do Windows, e nunca vai para o registro da tela.
//!
//! Um arquivo que falta, ou que não dá para entender, vale como vazio. O estragado não é apagado: ele muda de nome quando o primeiro perfil novo é guardado. O que está preso por outro programa não é estragado: ninguém mexe nele.
//! Pode haver duas janelas deste programa abertas. Quem vai gravar lê antes o que está no arquivo, e só passa por cima do que a pessoa mudou nesta.

use crate::ligacao::Leitura;
use crate::numeros::{arredonda, espaco};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::PathBuf;
use std::time::Duration;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

pub const ARQUIVO: &str = "perfis.json";
const FORMATO: i64 = 1;
pub const MAXIMO: usize = 8;
pub const LETRAS: usize = 24;
/// segundos para o esforço: as escolhas e a de quem não escolheu
pub const JANELAS: [u8; 4] = [3, 5, 10, 20];
pub const JANELA: u8 = 5;
/// o que a placa aceita, em décimos de µV
pub const PONTO_MIN: i32 = 10;
pub const PONTO_MAX: i32 = 20000;
/// vezes que tenta abrir um arquivo preso, e quanto espera entre elas: um antivírus o solta logo
const INSISTE: usize = 4;
const INSISTE_S: Duration = Duration::from_millis(50);
/// em letras
const TAMANHO_MAX: usize = 1 << 20;

/// O ponto de disparo de um movimento, e de onde ele saiu. Sinais em décimos de µV.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ponto {
    /// canal lido, de 0 a 2
    pub canal: usize,
    pub gatilho: i32,
    pub repouso: i32,
    pub esforco: i32,
    /// segundos desde 1970
    pub quando: i64,
}

impl Ponto {
    /// 1,15 vez o repouso: com menos, o músculo parado já dispararia.
    pub fn menor(&self) -> i32 {
        (23 * self.repouso + 19).div_euclid(20).max(PONTO_MIN)
    }
    /// 0,9 vez o esforço: com mais, nem ele bastaria.
    pub fn maior(&self) -> i32 {
        (9 * self.esforco).div_euclid(10).min(PONTO_MAX)
    }
    pub fn pode_facil(&self) -> bool {
        self.gatilho > self.menor()
    }
    pub fn pode_dificil(&self) -> bool {
        self.gatilho < self.maior()
    }
    pub fn vezes(&self, x: f64) -> Ponto {
        let novo = arredonda(f64::from(self.gatilho) * x) as i32;
        Ponto { gatilho: novo.min(self.maior()).max(self.menor()), ..*self }
    }
    pub fn facil(&self) -> Ponto {
        self.vezes(0.875)
    }
    pub fn dificil(&self) -> Ponto {
        self.vezes(1.125)
    }
    /// O repouso ou o esforço mudou mais de 2 vezes: o eletrodo pode estar noutro lugar.
    pub fn bem_diferente(&self, outro: &Ponto) -> bool {
        let muito = |a: i32, b: i32| a > 2 * b || b > 2 * a;
        muito(self.repouso, outro.repouso) || muito(self.esforco, outro.esforco)
    }

    /// Como veio do arquivo: fora do que a placa aceita, não serve.
    fn confere(self) -> Option<Ponto> {
        let sinal = 1..=65535;
        let certo = self.canal <= 2
            && (PONTO_MIN..=PONTO_MAX).contains(&self.gatilho)
            && sinal.contains(&self.repouso)
            && sinal.contains(&self.esforco)
            && (0..=1 << 32).contains(&self.quando)
            && self.menor() <= self.maior();
        certo.then(|| self.vezes(1.0))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Perfil {
    /// quem é este perfil enquanto o programa está aberto. Não vai para o arquivo
    pub id: u64,
    pub nome: String,
    /// `chave` do movimento e o ponto dele, na ordem em que foram aprendidos
    pub pontos: IndexMap<String, Ponto>,
    /// segundos para o esforço
    pub janela: u8,
}

/// O programa escolhido, ou nenhum, e os canais do botão: "codigo:1+2".
pub fn chave(codigo: &str, canais: &[usize]) -> String {
    let canais: Vec<String> = canais.iter().map(usize::to_string).collect();
    format!("{codigo}:{}", canais.join("+"))
}

/// O ponto que sai de um aprendizado: entre os canais que a placa aceitou, o de maior esforço em relação ao repouso. Nada: nenhum serviu.
pub fn aprendido(leitura: &Leitura, canais: &[usize], quando: i64) -> Option<Ponto> {
    let vezes = |p: &Ponto| f64::from(p.esforco) / f64::from(p.repouso);
    let serve = |&c: &usize| {
        let k = &leitura.canais[c - 1];
        let p = Ponto { canal: c - 1, gatilho: k.gatilho, repouso: k.repouso, esforco: k.esforco, quando };
        (k.qualidade == 1 && k.repouso > 0 && p.menor() <= p.maior()).then(|| p.vezes(1.0))
    };
    // de trás para a frente: entre dois iguais fica o primeiro
    canais.iter().filter_map(serve).rev().max_by(|a, b| vezes(a).total_cmp(&vezes(b)))
}

/// O nome com um espaço só entre as palavras, ou por que ele não serve.
fn nome_certo(t: &str) -> Result<String, String> {
    let nome = t.split(espaco).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    let se_ve = |c: char| {
        let grupo = c.general_category_group();
        c == ' ' || !matches!(grupo, GeneralCategoryGroup::Other | GeneralCategoryGroup::Separator)
    };
    if nome.is_empty() {
        Err("Escreva um nome para o perfil.".into())
    } else if nome.chars().count() > LETRAS || !nome.chars().all(se_ve) {
        Err(format!("O nome do perfil vai até {LETRAS} letras."))
    } else {
        Ok(nome)
    }
}

/// O nome para comparar: maiúscula e minúscula são a mesma letra.
fn dobra(nome: &str) -> String {
    let mut dobrado = String::new();
    for c in nome.chars() {
        match c {
            // o "i" sem pingo é outra letra
            'ı' => dobrado.push(c),
            _ => dobrado.extend(c.to_lowercase().flat_map(char::to_uppercase).flat_map(char::to_lowercase)),
        }
    }
    dobrado
}

// ---- o arquivo ----

#[derive(Serialize)]
struct Guardado<'a> {
    formato: i64,
    escolhido: Option<&'a str>,
    perfis: Vec<PerfilGuardado>,
}

#[derive(Serialize, Deserialize)]
struct PerfilGuardado {
    nome: String,
    janela: u8,
    pontos: IndexMap<String, Ponto>,
}

/// Os perfis do arquivo e o nome do escolhido. Nada: não dá para entender.
fn entende(t: &str) -> Option<(Vec<PerfilGuardado>, Option<String>)> {
    if t.chars().count() > TAMANHO_MAX {
        return None;
    }
    let d: serde_json::Value = serde_json::from_str(t).ok()?;
    if d.get("formato")?.as_i64()? != FORMATO {
        return None;
    }
    let escolhido = d.get("escolhido")?.as_str().map(str::to_string);
    let mut perfis = vec![];
    for p in d.get("perfis")?.as_array()? {
        let mut p: PerfilGuardado = serde_json::from_value(p.clone()).ok()?;
        p.nome = nome_certo(&p.nome).ok()?;
        for x in p.pontos.values_mut() {
            *x = x.confere()?;
        }
        if !JANELAS.contains(&p.janela) {
            return None;
        }
        perfis.push(p);
    }
    let nomes: HashSet<String> = perfis.iter().map(|p| dobra(&p.nome)).collect();
    (nomes.len() == perfis.len()).then_some((perfis, escolhido))
}

/// Um pedaço da lista, para comparar: com o nome dobrado e mais nada, o perfil e o tempo dele; com um movimento, o ponto dele.
#[derive(Clone, Debug, PartialEq)]
enum Pedaco {
    Perfil(String, u8),
    Ponto(Ponto),
}
type Solto = IndexMap<(String, Option<String>), Pedaco>;

fn solta<'a>(lista: impl Iterator<Item = (&'a str, u8, &'a IndexMap<String, Ponto>)>) -> Solto {
    let mut solto = Solto::new();
    for (nome, janela, pontos) in lista {
        let n = dobra(nome);
        solto.insert((n.clone(), None), Pedaco::Perfil(nome.into(), janela));
        solto.extend(pontos.iter().map(|(c, x)| ((n.clone(), Some(c.clone())), Pedaco::Ponto(*x))));
    }
    solto
}

#[derive(Debug)]
pub enum Erro {
    /// O nome não serve, com o motivo para a tela.
    Nome(String),
    /// Não deu para gravar. A mudança vale até fechar o programa.
    Disco(io::Error),
}

impl From<io::Error> for Erro {
    fn from(e: io::Error) -> Erro {
        Erro::Disco(e)
    }
}

/// A lista e o perfil escolhido. Tudo que muda é gravado na hora, menos com `espera`: aí `falta` diz que há o que gravar, e quem usa chama `grava` depois.
pub struct Perfis {
    pub lista: Vec<Perfil>,
    /// o `id` do escolhido
    pub atual: Option<u64>,
    pub estragado: bool,
    pub preso: bool,
    pub falta: bool,
    pasta: PathBuf,
    /// o que o arquivo tinha quando esta janela o leu ou gravou
    no_arquivo: Solto,
    proximo: u64,
}

impl Perfis {
    pub fn abre(pasta: PathBuf) -> Perfis {
        let mut p = Perfis {
            lista: vec![],
            atual: None,
            estragado: false,
            preso: false,
            falta: false,
            pasta,
            no_arquivo: Solto::new(),
            proximo: 1,
        };
        let escolhido = p.junta().ok().flatten();
        p.atual = p.lista.iter().find(|x| Some(&x.nome) == escolhido.as_ref()).map(|x| x.id);
        p
    }

    pub fn escolhido(&self) -> Option<&Perfil> {
        self.lista.iter().find(|p| Some(p.id) == self.atual)
    }

    fn caminho(&self) -> PathBuf {
        self.pasta.join(ARQUIVO)
    }

    /// O que está no arquivo. Nada: ele não existe.
    fn le(&self) -> io::Result<Option<Vec<u8>>> {
        let caminho = self.caminho();
        let abre = || -> io::Result<Option<Vec<u8>>> {
            let mut b = vec![];
            // o bastante para ver que passou do tamanho
            File::open(&caminho)?.take(4 * TAMANHO_MAX as u64 + 4).read_to_end(&mut b)?;
            Ok(Some(b))
        };
        let mut vezes = 1;
        loop {
            match abre() {
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                Err(_) if vezes < INSISTE => std::thread::sleep(INSISTE_S),
                leu => return leu,
            }
            vezes += 1;
        }
    }

    /// Traz o que outra janela gravou. O arquivo que não abre fica marcado em `preso`, e a lista, como estava.
    pub fn atualiza(&mut self) {
        let _ = self.junta();
    }

    /// Põe na lista o que está no arquivo, menos onde esta janela mudou alguma coisa desde a última leitura: ali vale o daqui. O que foi apagado numa não volta pela outra, a não ser um ponto aprendido ou ajustado depois. Os perfis que continuam guardam o `id`. Devolve o nome do escolhido no arquivo.
    fn junta(&mut self) -> io::Result<Option<String>> {
        self.preso = true;
        let leu = self.le()?;
        self.preso = false;
        let entendeu = leu.as_ref().map(|b| str::from_utf8(b).ok().and_then(entende));
        self.estragado = matches!(entendeu, Some(None));
        let Some((la, escolhido)) = entendeu.flatten() else {
            // não diz nada: o que esta janela sabe continua valendo inteiro
            self.no_arquivo.clear();
            return Ok(None);
        };

        let de_la = solta(la.iter().map(|p| (p.nome.as_str(), p.janela, &p.pontos)));
        let daqui = self.solta();
        let antes = std::mem::take(&mut self.no_arquivo);
        let mudou: IndexSet<_> =
            daqui.keys().chain(antes.keys()).filter(|k| daqui.get(*k) != antes.get(*k)).collect();
        // cada pedaço vale pelo de lá, ou pelo daqui, se mudou aqui. Nada: apagado aqui
        let mut tudo: IndexMap<_, _> = de_la.iter().map(|(k, x)| (k, Some(x))).collect();
        tudo.extend(mudou.iter().map(|&k| (k, daqui.get(k))));

        let nomes = la.iter().map(|p| dobra(&p.nome)).chain(self.lista.iter().map(|p| dobra(&p.nome)));
        let nomes: IndexSet<String> = nomes.collect();
        let mut lista = vec![];
        for n in nomes {
            let k = (n, None);
            let (era, eu, ele) = (antes.get(&k), daqui.get(&k), de_la.get(&k));
            let mut pontos = IndexMap::new();
            let mut ha_novo = false;
            for (&chave, &x) in tudo.iter().filter(|(chave, _)| chave.0 == k.0) {
                if let ((_, Some(c)), Some(Pedaco::Ponto(x))) = (chave, x) {
                    pontos.insert(c.clone(), *x);
                    ha_novo |= mudou.contains(chave);
                }
            }
            // apagado aqui, ou lá sem ponto novo daqui
            if era.is_some() && (eu.is_none() || ele.is_none() && !ha_novo) {
                continue;
            }
            let vale = if ele.is_none() || eu.is_some() && eu != era { eu } else { ele };
            let Some(Pedaco::Perfil(nome, janela)) = vale else { continue };
            let id = self.lista.iter().find(|p| dobra(&p.nome) == k.0).map(|p| p.id);
            let id = id.unwrap_or_else(|| self.novo_id());
            lista.push(Perfil { id, nome: nome.clone(), pontos, janela: *janela });
        }
        self.lista = lista;
        self.no_arquivo = de_la;
        self.atual = self.escolhido().map(|p| p.id);
        Ok(escolhido)
    }

    fn solta(&self) -> Solto {
        solta(self.lista.iter().map(|p| (p.nome.as_str(), p.janela, &p.pontos)))
    }

    fn novo_id(&mut self) -> u64 {
        self.proximo += 1;
        self.proximo
    }

    /// Lê o que está lá, escreve ao lado e troca de uma vez: uma queda de luz no meio deixa o arquivo antigo inteiro.
    pub fn grava(&mut self, espera: bool) -> Result<(), Erro> {
        self.falta = espera;
        if espera {
            return Ok(());
        }
        self.junta()?;
        fs::create_dir_all(&self.pasta)?;
        let caminho = self.caminho();
        if self.estragado && caminho.exists() {
            let livre =
                (1..).map(|n| self.pasta.join(format!("perfis-estragado-{n}.json"))).find(|x| !x.exists());
            fs::rename(&caminho, livre.unwrap_or_default())?;
        }
        self.estragado = false;
        let novo = self.pasta.join(format!("{ARQUIVO}.{}.novo", std::process::id()));
        if let Err(e) = self.escreve(&novo).and_then(|_| fs::rename(&novo, &caminho)) {
            let _ = fs::remove_file(&novo);
            return Err(e.into());
        }
        self.no_arquivo = self.solta();
        Ok(())
    }

    fn escreve(&self, onde: &PathBuf) -> io::Result<()> {
        let perfis = self.lista.iter().map(|p| PerfilGuardado {
            nome: p.nome.clone(),
            janela: p.janela,
            pontos: p.pontos.clone(),
        });
        let escolhido = self.escolhido().map(|p| p.nome.as_str());
        let mut b = vec![];
        let recuo = serde_json::ser::PrettyFormatter::with_indent(b" ");
        Guardado { formato: FORMATO, escolhido, perfis: perfis.collect() }
            .serialize(&mut serde_json::Serializer::with_formatter(&mut b, recuo))?;
        let texto = String::from_utf8_lossy(&b).replace('\n', "\r\n");
        let mut f = File::create(onde)?;
        f.write_all(texto.as_bytes())?;
        f.sync_all()
    }

    // ---- pedidos da pessoa ----

    pub fn cria(&mut self, nome: &str, espera: bool) -> Result<(), Erro> {
        let nome = nome_certo(nome).map_err(Erro::Nome)?;
        self.atualiza();
        if self.lista.len() >= MAXIMO {
            return Err(Erro::Nome(format!("Já há {MAXIMO} perfis. Apague um para criar outro.")));
        }
        if self.lista.iter().any(|p| dobra(&p.nome) == dobra(&nome)) {
            return Err(Erro::Nome("Já há um perfil com esse nome.".into()));
        }
        let id = self.novo_id();
        self.lista.push(Perfil { id, nome, pontos: IndexMap::new(), janela: JANELA });
        self.atual = Some(id);
        self.grava(espera)
    }

    /// `i`: lugar na lista.
    pub fn escolhe(&mut self, i: Option<usize>, espera: bool) -> Result<(), Erro> {
        self.atual = i.and_then(|i| self.lista.get(i)).map(|p| p.id);
        self.grava(espera)
    }

    /// O perfil escolhido, com o que ele aprendeu. Não há volta.
    pub fn apaga(&mut self, espera: bool) -> Result<(), Erro> {
        self.lista.retain(|p| Some(p.id) != self.atual);
        self.atual = None;
        self.grava(espera)
    }

    pub fn janela(&mut self, segundos: u8, espera: bool) -> Result<(), Erro> {
        if let Some(p) = self.lista.iter_mut().find(|p| Some(p.id) == self.atual) {
            p.janela = segundos;
        }
        self.grava(espera)
    }

    /// Guarda o ponto de um movimento. Um perfil que já foi apagado é ignorado.
    pub fn guarda(&mut self, perfil: u64, qual: &str, ponto: Ponto, espera: bool) -> Result<(), Erro> {
        if let Some(p) = self.lista.iter_mut().find(|p| p.id == perfil) {
            p.pontos.insert(qual.into(), ponto);
        }
        self.grava(espera)
    }
}
