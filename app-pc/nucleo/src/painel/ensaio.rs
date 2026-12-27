//! O que está escrito no ensaio e de onde veio: da mão da pessoa, de um estudo ou de um arquivo de sequência.

use super::{ARQUIVO_MAX, Campo};
use crate::fichas::Escolhido;
use crate::ligacao::{DURACAO_MAX, Programa, decimos, em_decimos};
use crate::numeros::{arredonda1, espaco, fixo, ma, virg};
use crate::programas::{self, Biblioteca, CAMPOS, Extremo, INTERVALO, lista};
use crate::sequencia::{self, Passo};
use std::path::{Path, PathBuf};
use std::{fs, io};

// lugares em `CAMPOS`
const INTERVALO_I: usize = Campo::Intervalo.lugar();
const DURACAO_I: usize = Campo::Duracao.lugar();
const LIGADO_I: usize = Campo::Ligado.lugar();
const SUBIDA_I: usize = Campo::Subida.lugar();
const DESCIDA_I: usize = Campo::Descida.lugar();
/// daqui em diante são segundos, com uma casa
const SEGUNDOS: usize = LIGADO_I;

pub(super) struct Ensaio {
    /// na ordem de `CAMPOS`
    pub campos: [String; 8],
    pub inclui: [bool; 3],
    pub inicio: [String; 3],
    pub toque: bool,
    pub estudo: Option<DoEstudo>,
    pub arquivo: Option<Arquivo>,
    /// o campo que tem o teclado
    pub escrevendo: Option<Campo>,
    /// o ligado firme que esta tela preencheu
    firme: String,
}

pub(super) struct DoEstudo {
    pub codigo: String,
    pub nome: String,
    valores: Valores,
    movimentos: Vec<(String, Vec<usize>)>,
    extremos: Vec<(Extremo, f64, f64)>,
}

pub(super) struct Arquivo {
    pub caminho: PathBuf,
    /// como estava quando foi aberto
    pub texto: String,
    programa: Programa,
    pub passos: Vec<Passo>,
    /// o que ele faz, em uma linha
    pub resumo: String,
}

/// Por que um campo não dá um número.
#[derive(Clone, Copy, PartialEq)]
enum Erro {
    Falta,
    NaoServe,
}

/// até quantas letras de nomes de campos cabem na dica
const NOMES: usize = 44;

fn nome_inteiro(campo: Campo) -> String {
    match campo {
        Campo::Inicio(canal) => format!("começo do canal {canal}"),
        _ => CAMPOS[campo.lugar()].into(),
    }
}
/// O rótulo da tela, sem a unidade. O começo do canal não é um deles, e leva o artigo.
fn rotulo(campo: Campo) -> String {
    match campo {
        Campo::Inicio(_) => format!("o {}", nome_inteiro(campo)),
        _ => nome_inteiro(campo).split(" (").next().unwrap_or_default().into(),
    }
}
fn inteiro(campo: Campo) -> bool {
    campo.lugar() < SEGUNDOS
}

const NEGATIVO: &str = "não pode ser negativo";
fn corrija(campo: Campo, porque: &str) -> String {
    format!("Para armar, corrija {}: {porque}.", rotulo(campo))
}

/// O que está escrito num campo: "35" e "35,0" são o mesmo valor.
#[derive(PartialEq)]
enum Valor {
    Vazio,
    Numero(f64),
    Texto(String),
}

/// O que está escrito no ensaio, menos a duração, que no PC é sempre curta, e o intervalo, que nenhum estudo informa.
#[derive(PartialEq)]
struct Valores {
    campos: Vec<Valor>,
    toque: bool,
    inicio: Vec<Option<Valor>>,
}

fn numero(texto: &str) -> Option<f64> {
    texto.trim_matches(espaco).replace(',', ".").parse().ok().filter(|x: &f64| x.is_finite())
}

fn valor(texto: &str) -> Valor {
    match (numero(texto), texto.trim_matches(espaco)) {
        (Some(x), _) => Valor::Numero(x),
        (None, "") => Valor::Vazio,
        (None, t) => Valor::Texto(t.replace(',', ".")),
    }
}

impl Default for Ensaio {
    fn default() -> Self {
        let p = Programa::default();
        let inteiros = [p.frequencia, p.fase, p.intervalo, p.duracao].map(|x| x.to_string());
        let [frequencia, fase, intervalo, duracao] = inteiros;
        let [ligado, repouso, subida, descida] = [p.ligado, p.repouso, p.subida, p.descida].map(virg);
        Ensaio {
            campos: [frequencia, fase, intervalo, duracao, ligado, repouso, subida, descida],
            inclui: [true, false, false],
            inicio: p.inicio.map(virg),
            toque: p.toque,
            estudo: None,
            arquivo: None,
            escrevendo: None,
            firme: String::new(),
        }
    }
}

impl Ensaio {
    pub fn digita(&mut self, campo: Campo, texto: String) {
        match campo {
            Campo::Inicio(canal) => self.inicio[canal - 1] = texto,
            _ => self.campos[campo.lugar()] = texto,
        }
    }

    /// Os canais marcados, de 1 a 3.
    pub fn canais(&self) -> Vec<usize> {
        (1..=3).filter(|c| self.inclui[c - 1]).collect()
    }

    fn valores(&self) -> Valores {
        let que_contam = |i: &usize| ![INTERVALO_I, DURACAO_I].contains(i);
        Valores {
            campos: (0..CAMPOS.len()).filter(que_contam).map(|i| valor(&self.campos[i])).collect(),
            toque: self.toque,
            inicio: self.inclui.iter().zip(&self.inicio).map(|(sim, t)| sim.then(|| valor(t))).collect(),
        }
    }

    /// Só enquanto nenhum valor do estudo foi mudado, e o que ele dá em dois extremos ficou entre eles. Preencher o que ele não diz não conta.
    pub fn do_estudo(&self) -> bool {
        let Some(e) = &self.estudo else { return false };
        let agora = self.valores();
        let dentro = |(extremo, a, b): &(Extremo, f64, f64)| {
            let soma = match extremo {
                Extremo::Campo(i) => self.soma(&[*i]),
                Extremo::Inteira => self.soma(&[SUBIDA_I, LIGADO_I, DESCIDA_I]),
            };
            soma.is_none_or(|s| a - 0.06 < s && s < b + 0.06)
        };
        e.valores.campos.iter().zip(&agora.campos).all(|(era, x)| *era == Valor::Vazio || era == x)
            && e.valores.toque == agora.toque
            && e.valores.inicio == agora.inicio
            && e.extremos.iter().all(dentro)
    }

    /// Os segundos digitados nestes campos. Nada: falta algum.
    fn soma(&self, campos: &[usize]) -> Option<f64> {
        campos.iter().map(|i| numero(&self.campos[*i])).sum()
    }

    /// A contração inteira, quando o estudo a diz sem dizer as rampas.
    fn inteira(&self) -> Option<f64> {
        let e = self.estudo.as_ref().filter(|_| self.arquivo.is_none())?;
        let x = e.extremos.iter().find(|x| x.0 == Extremo::Inteira && x.1 == x.2)?;
        Some(x.1).filter(|s| *s != 0.0)
    }

    /// Digitadas as rampas, o ligado firme é o que sobra da contração inteira. O que a pessoa escreveu ali fica.
    pub fn completa(&mut self) {
        let Some(inteira) = self.inteira() else { return };
        let ligado = &self.campos[LIGADO_I];
        let da_pessoa = !ligado.is_empty() && *ligado != self.firme;
        if self.escrevendo == Some(Campo::Ligado) || da_pessoa {
            return;
        }
        let rampas = self.soma(&[SUBIDA_I, DESCIDA_I]).filter(|r| (0.0..inteira).contains(r));
        self.firme = rampas.map_or(String::new(), |r| virg(arredonda1(inteira - r)));
        self.campos[LIGADO_I].clone_from(&self.firme);
    }

    /// Por toque: o nome de cada botão e os canais que ele contrai. São os movimentos do programa escolhido, enquanto os canais forem os dele, ou um canal por botão.
    pub fn movimentos(&self) -> Vec<(String, Vec<usize>)> {
        if let Some(e) = self.estudo.as_ref().filter(|e| self.arquivo.is_none() && !e.movimentos.is_empty()) {
            let mut canais: Vec<usize> = e.movimentos.iter().flat_map(|m| &m.1).copied().collect();
            canais.sort_unstable();
            if canais == self.canais() {
                return e.movimentos.clone();
            }
        }
        (1..=3).map(|c| (format!("Canal {c}"), vec![c])).collect()
    }

    /// O código do estudo que está nos campos. Vazio: nenhum, ou os campos são os de um arquivo.
    pub fn codigo(&self) -> &str {
        self.estudo.as_ref().filter(|_| self.arquivo.is_none()).map_or("", |e| &e.codigo)
    }

    /// Põe os valores do estudo nos campos. Devolve a linha do registro.
    pub fn poe_programa(&mut self, escolhido: &Escolhido) -> Option<String> {
        let p = Biblioteca::nossa().estudo(&escolhido.codigo)?;
        let etapa = escolhido.etapa;
        let v = programas::ensaio(p, etapa, escolhido.fase);
        let extremos = programas::extremos(p, etapa);
        let inteira = extremos.iter().find(|x| x.0 == Extremo::Inteira).map(|x| (x.1, x.2));
        let sozinho = inteira.is_some_and(|(a, b)| 0.0 < a && a == b);
        let nome = programas::nome(p, etapa);

        self.campos = v.campos.map(|x| x.map_or(String::new(), virg));
        for (i, (inclui, inicio)) in self.inclui.iter_mut().zip(&mut self.inicio).enumerate() {
            let comeca = v.canais.iter().find(|(canal, _)| *canal == i + 1).map(|x| x.1);
            (*inclui, *inicio) = (comeca.is_some(), virg(comeca.unwrap_or(0.0)));
        }
        self.toque = v.toque;
        self.firme.clear();
        self.estudo = Some(DoEstudo {
            codigo: p.codigo.clone(),
            nome: nome.clone(),
            valores: self.valores(),
            movimentos: programas::movimentos(p),
            extremos,
        });

        let falta = |i: &usize| v.campos[*i].is_none() && !(*i == LIGADO_I && sozinho);
        let falta: Vec<&str> = (0..CAMPOS.len()).filter(falta).map(|i| CAMPOS[i]).collect();
        let mut dito = format!("Programa: {nome}. No estudo: {}", programas::pulsos(p, etapa));
        if !falta.is_empty() {
            dito += &format!(" Falta digitar: {}.", lista(&falta));
        }
        match (inteira.filter(|(a, _)| *a != 0.0), v.campos[SUBIDA_I].zip(v.campos[DESCIDA_I])) {
            (None, _) => {}
            (Some((a, _)), _) if sozinho => {
                dito += &format!(" O ligado firme sai sozinho: é o que as rampas deixam dos {} s.", virg(a));
            }
            (Some((a, b)), Some((subida, descida))) => {
                let r = subida + descida;
                dito += &format!(" O ligado firme é sem as rampas: de {} a {} s.", virg(a - r), virg(b - r));
            }
            (Some(_), None) => dito += " O ligado firme é sem as rampas.",
        }
        Some(format!(
            "{dito} O intervalo de {INTERVALO} µs é o menor da placa; o estudo não o informa. Pelo PC o ensaio vai até {DURACAO_MAX} s. A corrente começa em zero."
        ))
    }

    /// Põe o arquivo de sequência nos campos. Devolve a linha do registro.
    pub fn poe_sequencia(&mut self, caminho: &Path, texto: String) -> Result<String, String> {
        let (p, passos) = sequencia::le(&texto)?;
        let segundos = |x| {
            let t = fixo(x, 1);
            t.strip_suffix(",0").map(str::to_string).unwrap_or(t)
        };
        let [frequencia, fase, intervalo, duracao] =
            [p.frequencia, p.fase, p.intervalo, p.duracao].map(|x| x.to_string());
        let [ligado, repouso, subida, descida] = [p.ligado, p.repouso, p.subida, p.descida].map(segundos);
        self.campos = [frequencia, fase, intervalo, duracao, ligado, repouso, subida, descida];
        self.inclui = [1, 2, 3].map(|c| p.canais.contains(&c));
        self.inicio = p.inicio.map(virg);
        self.toque = p.toque;
        // os campos agora são os do arquivo
        self.estudo = None;
        self.firme.clear();

        let pico = passos.iter().map(|x| if let Passo::Corrente(_, k) = x { *k } else { 0 }).max();
        let espera: f64 = passos.iter().map(|x| if let Passo::Espera(s) = x { *s } else { 0.0 }).sum();
        let n = passos.len();
        let s = if n == 1 { "" } else { "s" };
        let faz =
            format!("{n} passo{s}, até {} mA pedidos, {} s de espera", ma(pico.unwrap_or(0)), virg(espera));
        // os números primeiro: um nome comprido não os esconde
        let nome = so_o_nome(caminho);
        let letras: Vec<char> = nome.chars().collect();
        let encurtado = match letras.len() {
            0..25 => nome.clone(),
            n => format!("{}…{}", String::from_iter(&letras[..12]), String::from_iter(&letras[n - 11..])),
        };
        let resumo = format!("{faz}: {encurtado}");
        self.arquivo = Some(Arquivo { caminho: caminho.into(), texto, programa: p, passos, resumo });
        Ok(format!("Sequência {nome}: {faz}."))
    }

    fn texto(&self, campo: Campo) -> &str {
        match campo {
            Campo::Inicio(canal) => &self.inicio[canal - 1],
            _ => &self.campos[campo.lugar()],
        }
    }
    fn le(&self, campo: Campo) -> Result<f64, Erro> {
        let texto = self.texto(campo);
        if texto.trim_matches(espaco).is_empty() {
            return Err(Erro::Falta);
        }
        // "40,0" também é 40
        numero(texto).filter(|x| !inteiro(campo) || x.fract() == 0.0).ok_or(Erro::NaoServe)
    }

    /// O que está escrito dá um número para este campo. Se a placa o aceita, ver `fora_da_faixa`.
    fn serve(&self, campo: Campo) -> bool {
        self.le(campo).is_ok_and(|x| match campo {
            Campo::Duracao => (1.0..=DURACAO_MAX as f64).contains(&x),
            _ => x >= 0.0 && decimos(x),
        })
    }
    /// Os que valem para este ensaio, na ordem da tela.
    fn os_campos(&self) -> impl Iterator<Item = Campo> {
        Campo::VALORES.into_iter().chain(self.canais().into_iter().map(Campo::Inicio))
    }

    /// O que falta para a placa aceitar este ensaio: os campos que a pessoa tem de escrever ou corrigir, e a frase. Sem frase, não falta nada.
    pub fn falta(&self) -> (Vec<Campo>, String) {
        let (fora, porque) = self.fora_da_faixa();
        let Err(erro) = self.programa() else { return (fora, porque) };
        let pouco = self.monta().is_ok_and(|p| em_decimos(p.ligado) < p.firme_minimo());
        // `completa` ainda vai escrever o ligado firme: o que falta são as rampas
        let sozinho = self.inteira().is_some()
            && self.le(Campo::Ligado) == Err(Erro::Falta)
            && self.soma(&[SUBIDA_I, DESCIDA_I]).is_none_or(|r| r < 0.0);
        let da_pessoa = |c: &Campo| !(sozinho && *c == Campo::Ligado);
        let falta = |c: &Campo| !self.serve(*c) || pouco && *c == Campo::Ligado || fora.contains(c);
        let faltam: Vec<Campo> = self.os_campos().filter(|c| da_pessoa(c) && falta(c)).collect();
        let vazio = |c: &Campo| self.le(*c) == Err(Erro::Falta);
        let vazios: Vec<String> = self.os_campos().filter(|c| da_pessoa(c) && vazio(c)).map(rotulo).collect();
        if !vazios.is_empty() {
            let nomes = lista(&vazios);
            let quais = match nomes.chars().count() {
                0..=NOMES => nomes,
                _ => format!("os {} valores que faltam no Ensaio", vazios.len()),
            };
            return (faltam, format!("Para armar, digite {quais}."));
        }
        let errado = |c: Campo| match self.le(c) {
            Err(Erro::NaoServe) if inteiro(c) => Some("tem de ser um número inteiro"),
            Err(Erro::NaoServe) => Some("não é um número"),
            // dos inteiros, a faixa da placa já diz
            Ok(x) if x < 0.0 && !inteiro(c) => Some(NEGATIVO),
            _ => None,
        };
        if let Some((campo, porque)) = self.os_campos().find_map(|c| Some((c, errado(c)?))) {
            return (faltam, corrija(campo, porque));
        }
        // os números se entendem, mas não servem. A primeira frase diz o que fazer
        let erro = format!("{}.", erro.split(". ").next().unwrap_or_default().trim_end_matches('.'));
        (faltam, if porque.is_empty() { erro } else { porque })
    }

    /// Os campos que a placa recusaria, pela tabela de PROGRAMA em protocolo/README.md, e por que ela não aceita o primeiro.
    fn fora_da_faixa(&self) -> (Vec<Campo>, String) {
        let Ok(p) = self.monta() else { return Default::default() };
        let [firme, repouso, subida, descida] = [p.ligado, p.repouso, p.subida, p.descida].map(em_decimos);
        let ligado = subida + firme + descida;
        let ciclo = !(10..=3000).contains(&(ligado + repouso));
        // o 7, das duas fases juntas, não aparece: com a frequência e a fase na faixa delas, ele nunca passa do limite
        let mut fora = vec![
            (1, !(1..=100).contains(&p.frequencia), Campo::Frequencia),
            (2, !(80..=200).contains(&p.intervalo), Campo::Intervalo),
            (3, ciclo, Campo::Ligado),
            (3, ciclo, Campo::Repouso),
            (6, !(120..=500).contains(&p.fase), Campo::Fase),
            // por toque, `firme_minimo` pede mais do que isso
            (8, ligado < 1 && !p.toque, Campo::Ligado),
            (8, subida > 100, Campo::Subida),
            (8, descida > 100, Campo::Descida),
            (8, repouso < 0, Campo::Repouso),
        ];
        for c in p.canais.iter().filter(|c| em_decimos(p.inicio[**c - 1]) > repouso.max(0)) {
            fora.extend([(8, true, Campo::Inicio(*c)), (8, true, Campo::Repouso)]);
        }
        fora.retain(|x| x.1);
        let porque = match fora.first() {
            None => String::new(),
            // a placa junta estes num motivo só
            Some((8, _, Campo::Inicio(canal))) => {
                format!("O começo do canal {canal} não pode passar do Repouso.")
            }
            Some((8, _, Campo::Repouso)) => corrija(Campo::Repouso, NEGATIVO),
            Some((8, _, Campo::Ligado)) => "Ponha ao menos 0,1 s em Ligado firme.".into(),
            Some((8, ..)) => "A subida e a descida vão até 10 s.".into(),
            Some((campo, ..)) => crate::textos::porque(3, *campo).into(),
        };
        (self.os_campos().filter(|c| fora.iter().any(|x| x.2 == *c)).collect(), porque)
    }

    /// O que está nos campos, pronto para armar, ou o que a pessoa tem de corrigir.
    pub fn programa(&self) -> Result<Programa, String> {
        if let Some(a) = &self.arquivo {
            return Ok(a.programa.clone());
        }
        let p = self.monta()?;
        p.problema().map_or(Ok(p), Err)
    }

    /// O programa dos campos, com números que ainda podem não servir.
    fn monta(&self) -> Result<Programa, String> {
        let le = |campo| {
            let onde = nome_inteiro(campo);
            self.le(campo).map_err(|erro| match erro {
                Erro::Falta => format!("Falta digitar {onde}."),
                Erro::NaoServe => format!("Não entendi \"{}\" em {onde}.", self.texto(campo)),
            })
        };
        let mut v = [0.0; 8];
        for (x, campo) in v.iter_mut().zip(Campo::VALORES) {
            *x = le(campo)?;
        }
        let mut inicio = [0.0; 3];
        for canal in self.canais() {
            inicio[canal - 1] = le(Campo::Inicio(canal))?;
        }
        let [frequencia, fase, intervalo, duracao, ligado, repouso, subida, descida] = v;
        Ok(Programa {
            frequencia: frequencia as i64,
            fase: fase as i64,
            intervalo: intervalo as i64,
            ligado,
            repouso,
            subida,
            descida,
            duracao: duracao as i64,
            canais: self.canais(),
            toque: self.toque,
            inicio,
        })
    }
}

/// Só o nome do arquivo, sem a pasta.
pub(super) fn so_o_nome(caminho: &Path) -> String {
    caminho.file_name().unwrap_or(caminho.as_os_str()).to_string_lossy().into_owned()
}

/// Um arquivo pequeno de texto, ou por que não deu para ler.
pub(super) fn le_arquivo(caminho: &Path) -> Result<String, String> {
    let do_windows = |e: io::Error| {
        let texto = e.to_string();
        texto.split(" (os error").next().unwrap_or_default().to_string()
    };
    if fs::metadata(caminho).map_err(do_windows)?.len() > ARQUIVO_MAX {
        return Err("o arquivo é grande demais.".into());
    }
    let texto = String::from_utf8(fs::read(caminho).map_err(do_windows)?)
        .map_err(|_| "o texto não está em UTF-8. Salve de novo com essa codificação.")?;
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(&texto);
    Ok(texto.replace("\r\n", "\n").replace('\r', "\n"))
}
