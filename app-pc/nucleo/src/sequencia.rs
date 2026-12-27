//! Sequência de ensaio: um arquivo de texto com o programa e as correntes, para repetir medidas com carga artificial.
//!
//! Não testa, não arma, não reconhece falha e não calibra. Testar, armar e reconhecer são da pessoa, um clique por vez, e cada clique em "Armar e rodar" roda a sequência uma vez só.
//! Qualquer coisa fora do esperado acaba a sequência com PARAR. Ela nunca recomeça.

use crate::ligacao::{
    DURACAO_MAX, Dono, Envio, Ligacao, MINIMA, Modo, Programa, SOBE, SUBIDA, TETO, decimos, fase,
};
use crate::numeros::{arredonda, curto, espaco, fixo, virg};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Passo {
    /// canal de 1 a 3 e centésimos de mA
    Corrente(usize, i32),
    /// segundos
    Espera(f64),
    Toque(Vec<usize>),
    Solta,
}

/// Hora em que a placa termina de subir. Ela sobe 5 mA por segundo, uma ordem atrás da outra; baixar vale na hora.
fn chega(fim: f64, t: f64, de: i32, para: i32) -> f64 {
    let d = f64::from(para - de) / SOBE;
    if d > 0.0 { fim.max(t) + d } else { (fim + d).max(t) }
}

/// Cada passo espera a resposta da placa, e cada toque, o ESTADO que conta o fim do descanso.
fn folga(passos: &[Passo]) -> f64 {
    passos.iter().map(|x| if matches!(x, Passo::Toque(_)) { 0.3 } else { 0.1 }).sum()
}

// ---- leitura do arquivo ----

enum Erro {
    NaoConheco,
    NaoEntendi,
    Diz(String),
}

fn diz<T>(texto: impl Into<String>) -> Result<T, Erro> {
    Err(Erro::Diz(texto.into()))
}

/// Até cinco algarismos, e até três casas.
fn numero(t: &str) -> Result<f64, Erro> {
    let algarismos = |x: &str, max| (1..=max).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_digit());
    let certo = match t.split_once('.') {
        Some((inteiro, casas)) => algarismos(inteiro, 5) && algarismos(casas, 3),
        None => algarismos(t, 5),
    };
    t.parse().ok().filter(|_| certo).ok_or(Erro::NaoEntendi)
}

/// De 1 a 3, ou nada.
fn canal(x: f64) -> Option<usize> {
    (1..=3).find(|c| *c as f64 == x)
}

/// O que já foi lido, e a conta de quanto tempo isso leva.
#[derive(Default)]
struct Lido {
    p: Programa,
    passos: Vec<Passo>,
    total: f64,
    /// a corrente pedida até aqui
    ja: [i32; 3],
    /// hora em que ela chega
    fim: [f64; 3],
    /// hora em que o canal começou a contrair
    tocou: [Option<f64>; 3],
    /// a folga dos passos até esse toque
    gasto: [f64; 3],
    /// hora em que ele acaba de descansar
    livre: [f64; 3],
}

impl Lido {
    fn linha(&mut self, w: &[&str]) -> Result<(), Erro> {
        let nome = w[0].to_lowercase();
        let programa = |l: &Lido| match l.passos.is_empty() {
            true => Ok(()),
            false => diz("o programa vem antes do primeiro passo"),
        };
        let numeros = || w[1..].iter().map(|x| numero(x)).collect::<Result<Vec<_>, _>>();
        let em_decimos = |v: &[f64]| match v.last() {
            Some(x) if !decimos(*x) => diz("os tempos do programa vão de 0,1 em 0,1 s"),
            _ => Ok(()),
        };
        match nome.as_str() {
            "modo" => {
                let toque = match w[1..] {
                    ["toque"] => true,
                    ["ciclo"] => false,
                    _ => return diz("modo: toque ou ciclo"),
                };
                programa(self)?;
                self.p.toque = toque;
            }
            "toque" => self.toque(&numeros()?)?,
            "solta" => self.solta(&numeros()?)?,
            "espera" => {
                let &[s] = numeros()?.as_slice() else { return Err(Erro::NaoEntendi) };
                self.passos.push(Passo::Espera(s));
                self.total = self.fim.iter().fold(self.total, |a, b| a.max(*b)) + s;
            }
            "corrente" => self.corrente(&numeros()?)?,
            "canais" => {
                let v = numeros()?;
                programa(self)?;
                let canais: Option<BTreeSet<usize>> = v.iter().map(|x| canal(*x)).collect();
                match canais.filter(|c| !c.is_empty()) {
                    Some(c) => self.p.canais = c.into_iter().collect(),
                    None => return diz("canais: 1, 2 ou 3"),
                }
            }
            "inicio" => {
                let v = numeros()?;
                em_decimos(&v)?;
                programa(self)?;
                let &[c, s] = v.as_slice() else { return Err(Erro::NaoEntendi) };
                let Some(c) = canal(c) else { return diz("canal: 1, 2 ou 3") };
                self.p.inicio[c - 1] = s;
            }
            "ligado" | "repouso" | "subida" | "descida" => {
                let v = numeros()?;
                em_decimos(&v)?;
                programa(self)?;
                let &[s] = v.as_slice() else { return Err(Erro::NaoEntendi) };
                *match nome.as_str() {
                    "ligado" => &mut self.p.ligado,
                    "repouso" => &mut self.p.repouso,
                    "subida" => &mut self.p.subida,
                    _ => &mut self.p.descida,
                } = s;
            }
            "frequencia" | "fase" | "intervalo" | "duracao" => {
                let v = numeros()?;
                programa(self)?;
                let &[x] = v.as_slice() else { return Err(Erro::NaoEntendi) };
                if x.fract() != 0.0 {
                    return diz(format!("\"{nome}\" é um número inteiro"));
                }
                *match nome.as_str() {
                    "frequencia" => &mut self.p.frequencia,
                    "fase" => &mut self.p.fase,
                    "intervalo" => &mut self.p.intervalo,
                    _ => &mut self.p.duracao,
                } = x as i64;
            }
            _ => return Err(Erro::NaoConheco),
        }
        Ok(())
    }

    fn corrente(&mut self, v: &[f64]) -> Result<(), Erro> {
        let &[c, ma] = v else { return Err(Erro::NaoEntendi) };
        let k = arredonda(ma * 100.0) as i32;
        let Some(c) = canal(c) else { return diz("canal: 1, 2 ou 3") };
        let i = c - 1;
        let ja = self.ja[i];
        if !self.p.canais.contains(&c) {
            return diz(format!("o canal {c} não está na linha \"canais\""));
        }
        if k > TETO {
            return diz("a placa aceita até 50 mA");
        }
        if 0 < k && k < MINIMA {
            return diz("abaixo de 1 mA a placa não solta pulso: escreva 0, ou 1 ou mais");
        }
        if k > ja + SUBIDA {
            let esta = curto(f64::from(ja) / 100.0);
            return diz(format!(
                "a placa sobe até 2 mA por ordem, e o canal {c} está em {esta} mA: escreva um passo no meio"
            ));
        }
        if self.p.toque && k > ja {
            let Some(tocou) = self.tocou[i] else {
                return diz(format!(
                    "no modo toque a corrente só sobe durante a contração: escreva antes \"toque {c}\""
                ));
            };
            self.total = self.total.max(tocou);
        }
        self.fim[i] = chega(self.fim[i], self.total, ja, k);
        self.ja[i] = k;
        self.passos.push(Passo::Corrente(c, k));
        Ok(())
    }

    fn so_por_toque(&self) -> Result<(), Erro> {
        match self.p.toque {
            true => Ok(()),
            false => diz("só no modo toque: escreva \"modo toque\" antes dos passos"),
        }
    }

    fn solta(&mut self, v: &[f64]) -> Result<(), Erro> {
        self.so_por_toque()?;
        if !v.is_empty() {
            return diz("\"solta\" vale para todos os canais e vem sozinho");
        }
        self.contrai(&BTreeSet::new(), Passo::Solta);
        Ok(())
    }

    fn toque(&mut self, v: &[f64]) -> Result<(), Erro> {
        self.so_por_toque()?;
        let do_ensaio = |x: &f64| canal(*x).filter(|c| self.p.canais.contains(c));
        let pedidos: Option<BTreeSet<usize>> = v.iter().map(do_ensaio).collect();
        let Some(pedidos) = pedidos.filter(|c| !c.is_empty()) else {
            return diz("toque: os canais que contraem, entre os da linha \"canais\"");
        };
        let passo = Passo::Toque(pedidos.iter().copied().collect());
        self.contrai(&pedidos, passo);
        Ok(())
    }

    fn contrai(&mut self, pedidos: &BTreeSet<usize>, passo: Passo) {
        self.total = pedidos.iter().fold(self.total, |t, c| t.max(self.livre[c - 1]));
        let (total, antes) = (self.total, folga(&self.passos));
        self.passos.push(passo);
        let p = &self.p;
        for &c in &p.canais {
            let i = c - 1;
            if pedidos.contains(&c) {
                self.livre[i] = total + p.subida + p.ligado + p.descida + p.repouso;
                self.tocou[i] = Some(total + p.inicio[i]);
                self.gasto[i] = antes;
            } else if let Some(tocou) = self.tocou[i] {
                // quem não foi pedido solta, e só descansa. A descida começa da altura em que ele pode estar, contando a folga
                let s = total - tocou + folga(&self.passos) - self.gasto[i];
                let altura = if s <= 0.0 {
                    0.0
                } else if s >= p.subida {
                    1.0
                } else {
                    s / p.subida
                };
                let solto = total + p.descida * altura + (p.repouso - p.inicio[i]).max(0.0);
                self.livre[i] = self.livre[i].min(solto);
            }
        }
    }
}

/// O programa e os passos do arquivo, ou o que está errado nele.
pub fn le(texto: &str) -> Result<(Programa, Vec<Passo>), String> {
    let mut lido = Lido::default();
    // os fins de linha do Unicode, os antigos e o do Windows, que são dois e contam um
    let fim = ['\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}', '\u{2029}'];
    let texto = texto.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    for (n, linha) in texto.split(fim).enumerate() {
        let util = linha.split('#').next().unwrap_or("").replace(',', ".");
        let w: Vec<&str> = util.split(espaco).filter(|x| !x.is_empty()).collect();
        if w.is_empty() {
            continue;
        }
        lido.linha(&w).map_err(|e| {
            let erro = match e {
                Erro::NaoConheco => format!("não conheço \"{}\"", w[0]),
                Erro::NaoEntendi => format!("não entendi \"{}\"", linha.trim_matches(espaco)),
                Erro::Diz(texto) => texto,
            };
            format!("Linha {}: {erro}.", n + 1)
        })?;
    }
    let Lido { p, passos, total, .. } = lido;
    if let Some(problema) = p.problema() {
        return Err(problema);
    }
    if passos.is_empty() {
        return Err("Falta ao menos um passo: corrente, espera ou toque.".into());
    }
    let precisa = (total + 0.5 + folga(&passos) - 1e-6).ceil() as i64;
    if precisa > p.duracao {
        // o arredondamento de um quase zero para cima dá "-0,0": passando por inteiro, dá "0,0"
        let soma = fixo((total * 10.0 - 1e-6).ceil() as i64 as f64 / 10.0, 1);
        let tire = match precisa > DURACAO_MAX {
            true => format!(" O máximo é {DURACAO_MAX} s: tire alguma espera."),
            false => String::new(),
        };
        return Err(format!(
            "As subidas da corrente, as esperas e os descansos somam {soma} s. Com a troca de passos, a duração tem de ser de {precisa} s ou mais, e está em {} s.{tire}",
            p.duracao
        ));
    }
    Ok((p, passos))
}

// ---- a sequência rodando ----

/// Começa armada pela pessoa. Quem usa chama `tique` junto com o da ligação, e `acaba` em qualquer clique que mude alguma coisa.
#[derive(Debug)]
pub struct Sequencia {
    pub passos: Vec<Passo>,
    /// o passo de agora
    pub n: usize,
    /// por que acabou
    pub fim: Option<String>,
    /// até quando vai a espera
    ate: Option<f64>,
    /// a corrente que o ESTADO ainda tem de mostrar
    pediu: Option<(usize, i32)>,
    tocou: bool,
    iniciou: bool,
    desde: f64,
    /// a corrente que cada canal já tem de ter, e a hora em que a placa termina de subir
    chegou: [i32; 3],
    sobe: [f64; 3],
    pedidas: u32,
}

impl Sequencia {
    pub fn nova(l: &Ligacao, agora: f64, passos: Vec<Passo>) -> Sequencia {
        Sequencia {
            passos,
            n: 0,
            fim: None,
            ate: None,
            pediu: None,
            tocou: false,
            iniciou: false,
            desde: agora,
            chegou: [0; 3],
            sobe: [0.0; 3],
            pedidas: l.pedidas,
        }
    }

    /// Verdadeiro: acabou agora, por isto. Só marca: quem chama manda parar.
    pub fn acaba(&mut self, porque: &str) -> bool {
        let agora = self.fim.is_none();
        self.fim.get_or_insert_with(|| porque.to_string());
        agora
    }

    // O que a ligação descobre fora do tique da sequência: o `Dono` repassa para cá o que ouve. Verdadeiro: ela acabou por isto.
    pub fn negada(&mut self) -> bool {
        self.acaba("a placa recusou uma ordem")
    }
    pub fn limitou(&mut self) -> bool {
        self.acaba("um canal chegou ao limite de tensão")
    }
    pub fn avisou(&mut self, bits: u32) -> bool {
        self.acaba(if bits & 2 != 0 {
            "a carga de um canal está solta"
        } else {
            "um canal chegou ao limite de tensão"
        })
    }
    pub fn caiu(&mut self) -> bool {
        self.acaba("o cabo caiu")
    }

    pub fn tique(&mut self, l: &mut Ligacao, d: &mut dyn Dono) {
        if self.fim.is_some() {
            return;
        }
        if let Some(porque) = self.anda(l, d)
            && self.acaba(&porque)
        {
            l.para(&mut Ouvinte { d, seq: self });
        }
    }

    /// Um passo adiante, se for a hora. Devolve por que a sequência acaba aqui.
    fn anda(&mut self, l: &mut Ligacao, d: &mut dyn Dono) -> Option<String> {
        let t = d.agora();
        // mesmo que já confirmada
        if l.pedidas != self.pedidas {
            return Some("parada pedida".into());
        }
        if l.modo != Modo::Comando {
            return Some("este PC perdeu o comando".into());
        }
        let e = l.estado?;
        if e.parada_apertada {
            return Some("o botão de parada foi apertado".into());
        }
        if e.em_sessao() && e.canais.iter().any(|c| c.solto) {
            return Some("a carga de um canal está solta".into());
        }
        // antes de Iniciar, o aviso é do ensaio anterior
        if e.em_sessao() && e.canais.iter().any(|c| c.saturado) {
            return Some("um canal chegou ao limite de tensão".into());
        }
        if !self.iniciou {
            // um toque na parada enquanto armava pode não aparecer em nenhum ESTADO
            if l.armar == 2 && !matches!(e.fase, fase::ARMANDO | fase::ARMADA) {
                return Some("a placa parou".into());
            }
            if l.inicia(&mut Ouvinte { d, seq: self }) {
                (self.iniciou, self.desde) = (true, t);
            } else if !matches!(e.fase, fase::PARADA | fase::ARMANDO | fase::ARMADA) || t - self.desde > 5.0 {
                return Some("a placa não armou".into());
            }
            return None;
        }
        if e.fase != fase::LIGADA {
            // o ESTADO ainda não mostra o começo
            if e.fase == fase::ARMADA && t - self.desde < 1.0 {
                return None;
            }
            let no_tempo = e.fase == fase::TERMINANDO || e.motivo == 2;
            return Some(match no_tempo {
                true => {
                    format!("a duração do ensaio acabou no passo {} de {}", self.n + 1, self.passos.len())
                }
                false => "a placa parou".into(),
            });
        }
        if let Some(ate) = self.ate {
            if t < ate {
                return None;
            }
            self.ate = None;
            self.n += 1;
        }
        if let Some((c, k)) = self.pediu {
            let i = c - 1;
            if e.canais[i].pedida != k {
                return (t - self.desde > 1.0).then(|| "a corrente pedida não ficou".into());
            }
            self.pediu = None;
            self.n += 1;
            self.sobe[i] = chega(self.sobe[i], t, self.chegou[i], k);
            self.chegou[i] = k;
        }
        // depois de soltar, por último, a corrente que não subiu já não importa
        if self.tocou && !l.esperando() && self.passos[self.n..] == [Passo::Solta] {
            return Some("fim da sequência".into());
        }
        // por toque, o que não deu tempo de subir a placa descarta: o resto do arquivo não seria mais o que está escrito
        for (i, k) in self.chegou.iter().enumerate() {
            let tem = e.canais[i].pedida;
            if tem < *k {
                let ma = |k: i32| virg(f64::from(k) / 100.0);
                return Some(format!(
                    "{}o canal {} ficou em {} mA, abaixo dos {} mA pedidos. Cada 5 mA levam 1 s",
                    if e.por_toque { "a contração acabou e " } else { "" },
                    i + 1,
                    ma(tem),
                    ma(*k)
                ));
            }
        }
        if self.tocou {
            // a recusa chega pelo `Dono`
            if l.esperando() {
                return None;
            }
            self.tocou = false;
            self.n += 1;
        }
        let Some(passo) = self.passos.get(self.n).cloned() else {
            return Some("fim da sequência".into());
        };
        let canais = match passo {
            // conta com a corrente já no valor pedido
            Passo::Espera(s) => {
                self.ate = Some(self.sobe.iter().fold(t, |a, b| a.max(*b)) + s);
                return None;
            }
            Passo::Corrente(c, k) => {
                let agora = e.canais[c - 1];
                if e.por_toque && k > agora.pedida && !agora.puxa {
                    let inicio = l.programa.as_ref().map_or(0.0, |p| p.inicio[c - 1]);
                    return (t - self.desde > inicio + 1.0).then(|| {
                        format!(
                            "no modo toque a corrente só sobe durante a contração, e o canal {c} não estava contraindo"
                        )
                    });
                }
                if l.corrente(&mut Ouvinte { d, seq: self }, c, k) {
                    (self.pediu, self.desde) = (Some((c, k)), t);
                }
                return None;
            }
            Passo::Toque(canais) => canais,
            Passo::Solta => vec![],
        };
        // o toque espera o descanso do canal
        if l.toca(&mut Ouvinte { d, seq: self }, &canais) {
            (self.tocou, self.desde) = (true, t);
        }
        None
    }

    pub fn texto(&self, agora: f64) -> String {
        if let Some(fim) = &self.fim {
            return format!("Sequência encerrada: {fim}.");
        }
        if !self.iniciou {
            return "Sequência: esperando a placa armar.".into();
        }
        let passo = match self.passos.get(self.n) {
            None => return "Sequência: último passo feito.".into(),
            Some(Passo::Espera(s)) => {
                let falta = (self.ate.unwrap_or(0.0) - agora).max(0.0);
                let como = match falta > *s {
                    true => "a corrente ainda está subindo".into(),
                    false => format!("faltam {falta:.0} s"),
                };
                format!("espera de {} s, {como}", curto(*s))
            }
            Some(Passo::Solta) => "soltar".into(),
            Some(Passo::Toque(canais)) => {
                let canais: Vec<String> = canais.iter().map(usize::to_string).collect();
                format!("toque, canal {}", canais.join(" e "))
            }
            Some(Passo::Corrente(c, k)) => format!("canal {c}, {} mA pedidos", curto(f64::from(*k) / 100.0)),
        };
        format!("Sequência, passo {} de {}: {passo}", self.n + 1, self.passos.len())
    }
}

/// Enquanto a sequência anda, ela está fora do `Cabo`: é por aqui que ela sabe que ele caiu com uma ordem dela.
struct Ouvinte<'a> {
    d: &'a mut dyn Dono,
    seq: &'a mut Sequencia,
}

impl Dono for Ouvinte<'_> {
    fn agora(&self) -> f64 {
        self.d.agora()
    }
    fn sorteia(&mut self, n: usize) -> Vec<u8> {
        self.d.sorteia(n)
    }
    fn envia(&mut self, b: &[u8]) -> Envio {
        match self.d.envia(b) {
            Envio::Caiu { .. } => Envio::Caiu { acabou: self.seq.caiu() },
            foi => foi,
        }
    }
    fn avisa(&mut self, texto: &str, grave: bool) {
        self.d.avisa(texto, grave);
    }
}
