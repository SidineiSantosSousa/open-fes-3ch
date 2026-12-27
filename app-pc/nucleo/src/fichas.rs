//! A lista dos programas de estudos: o que está escolhido, o texto da ficha e se já dá para usar. Quem desenha é a janela.

use crate::programas::{self, Biblioteca, Estudo};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tom {
    Tinta,
    Suave,
    Laranja,
    /// a cor de um canal, de 1 a 3
    Canal(usize),
}

/// Um pedaço do texto da ficha. As quebras de linha vêm dentro dele.
#[derive(Clone, Debug, PartialEq)]
pub struct Trecho {
    pub texto: String,
    pub forte: bool,
    /// o título é maior
    pub titulo: bool,
    pub tom: Tom,
}

/// O que a pessoa levou da lista.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Escolhido {
    pub codigo: String,
    pub etapa: usize,
    /// nada: ela digita no ensaio
    pub fase: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// lugar em `Biblioteca::grupos`
    Grupo(usize),
    /// lugar em `Biblioteca::programas`
    Estudo(usize),
}

pub struct Fichas {
    pub b: &'static Biblioteca,
    pub item: Item,
    pub etapa: usize,
    /// lugar na lista de `opcoes_de_fase`: 0 é a pergunta
    pub i_fase: usize,
    pub esquerda: bool,
}

impl Fichas {
    /// Abre no programa que já estava escolhido, ou no primeiro.
    pub fn nova(codigo: Option<&str>) -> Fichas {
        let b = Biblioteca::nossa();
        let mut f = Fichas { b, item: Item::Grupo(0), etapa: 0, i_fase: 0, esquerda: false };
        let estudos = || f.itens().into_iter().map(|(item, _)| item).filter(|i| matches!(i, Item::Estudo(_)));
        let pedido = estudos()
            .find(|i| matches!(i, Item::Estudo(n) if Some(b.programas[*n].codigo.as_str()) == codigo));
        if let Some(item) = pedido.or_else(|| estudos().next()) {
            f.item = item;
        }
        f
    }

    /// Os títulos e os programas de cada um, na ordem da lista.
    pub fn itens(&self) -> Vec<(Item, &'static str)> {
        let b = self.b;
        let mut itens = vec![];
        for (i, g) in b.grupos.iter().enumerate() {
            let dele = b.programas.iter().enumerate().filter(|(_, p)| p.grupo == g.codigo);
            let dele: Vec<_> = dele.map(|(n, p)| (Item::Estudo(n), p.nome.as_str())).collect();
            if !dele.is_empty() {
                itens.push((Item::Grupo(i), g.nome.as_str()));
                itens.extend(dele);
            }
        }
        itens
    }

    pub fn escolhe(&mut self, item: Item) {
        (self.item, self.etapa, self.i_fase) = (item, 0, 0);
    }

    pub fn estudo(&self) -> Option<&'static Estudo> {
        match self.item {
            Item::Estudo(n) => self.b.programas.get(n),
            Item::Grupo(_) => None,
        }
    }

    /// Vazia: o programa não tem etapas.
    pub fn etapas(&self) -> Vec<&'static str> {
        self.estudo().map_or(vec![], |p| p.etapas.iter().map(|e| e.nome.as_str()).collect())
    }

    fn fases(&self) -> Vec<i64> {
        self.estudo().map_or(vec![], programas::fases)
    }

    /// Vazia: não há o que escolher.
    pub fn opcoes_de_fase(&self) -> Vec<String> {
        let (fases, de) = (self.fases(), self.fase_do_artigo());
        if fases.len() < 2 {
            return vec![];
        }
        let inteiro = |f| if f == de { String::new() } else { format!(" ({de} no pulso inteiro)") };
        let mut opcoes = vec![format!("Como usar os {de} µs do artigo?")];
        opcoes.extend(fases.iter().map(|&f| format!("{f} µs em cada fase{}", inteiro(f))));
        opcoes
    }

    fn fase_do_artigo(&self) -> i64 {
        self.estudo().and_then(|p| p.fase_us).unwrap_or(0)
    }

    fn fase(&self) -> Option<i64> {
        match self.fases().as_slice() {
            [so] => Some(*so),
            varias => self.i_fase.checked_sub(1).and_then(|i| varias.get(i).copied()),
        }
    }

    pub fn texto(&self) -> Vec<Trecho> {
        let mut t = Texto(vec![]);
        match self.item {
            Item::Grupo(n) => {
                let g = &self.b.grupos[n];
                t.titulo(&g.nome);
                if let Some(resumo) = &g.resumo {
                    t.junta(format!("{resumo}\n\n"));
                }
                t.junta("Escolha na lista um dos programas deste título.\n");
            }
            Item::Estudo(n) => self.ficha(&self.b.programas[n], &mut t),
        }
        t.suave(format!("\n{}", self.b.palavras));
        t.0
    }

    fn ficha(&self, p: &Estudo, t: &mut Texto) {
        let resumo = self.b.grupo(&p.grupo).and_then(|g| g.resumo.as_deref());
        t.titulo(&p.nome);
        t.junta(format!("{}\n\n", p.para));
        t.fato("No estudo:", &p.dose);
        t.fato("Resultado:", &p.resultado);
        t.fato("Neste grupo:", resumo.unwrap_or(""));
        t.fato("Pulsos:", &programas::pulsos(p, self.etapa));
        t.fato("Atenção:", p.observacao.as_deref().unwrap_or(""));
        t.junta(format!("{}.\n", p.onde));

        let e = &p.eletrodos;
        for canal in e.pontos.iter().map(|x| x.canal).collect::<BTreeSet<_>>() {
            t.forte(format!("\nEletrodos do canal {canal}\n"), Tom::Canal(canal));
            for x in e.pontos.iter().filter(|x| x.canal == canal) {
                t.junta(format!("{}\n", x.lugar));
            }
        }
        let precisao = self.b.precisao.get(&e.precisao).map_or("", String::as_str);
        let lugar = format!("\n{precisao} {}", e.texto);
        let tamanho = match &e.tamanho {
            Some(x) => format!("Tamanho no estudo: {x}."),
            None => "O estudo não diz o tamanho.".into(),
        };
        t.junta(format!(
            "{} {tamanho} É uma região aproximada, não o ponto certo para cada pessoa.\n",
            lugar.trim_end()
        ));
        if let Some(fonte) = &e.fonte {
            t.suave(format!("Lugar tirado de: {fonte}\n"));
        }
        t.suave(format!("\n{}\n{}\n", p.fonte, p.link));
    }

    /// Há mais de uma leitura da duração do pulso, e a pessoa ainda não disse qual.
    fn falta_a_fase(&self) -> bool {
        self.fases().len() > 1 && self.fase().is_none()
    }

    /// A frase sobre a duração do pulso. Laranja: falta escolher.
    pub fn frase(&self) -> (String, Tom) {
        let Some(p) = self.estudo() else { return (String::new(), Tom::Suave) };
        let de = self.fase_do_artigo();
        let frase = match self.fases().as_slice() {
            [menor, maior, ..] if self.falta_a_fase() => {
                let frase = format!(
                    "Falta escolher como usar os {de} µs do artigo. {menor} µs em cada fase dá metade da carga de {maior}."
                );
                return (frase, Tom::Laranja);
            }
            [_, _, ..] => String::new(),
            [] => "A fase é digitada no ensaio.".into(),
            [f] if p.por_fase.is_some() => format!("Fase de {f} µs."),
            [f] if *f == de => {
                format!("Fase de {de} µs, a leitura de maior carga: a placa não faz a outra, {} µs.", de / 2)
            }
            [f] => format!("Fase de {f} µs, a leitura de menor carga: a placa não faz a outra, {de} µs."),
        };
        (frase, Tom::Suave)
    }

    /// O botão só acende com a duração do pulso resolvida.
    pub fn pode_usar(&self) -> bool {
        self.estudo().is_some() && !self.falta_a_fase()
    }

    pub fn escolhido(&self) -> Option<Escolhido> {
        let p = self.estudo().filter(|_| self.pode_usar())?;
        Some(Escolhido { codigo: p.codigo.clone(), etapa: self.etapa, fase: self.fase() })
    }
}

struct Texto(Vec<Trecho>);

impl Texto {
    fn junta(&mut self, texto: impl Into<String>) {
        self.0.push(Trecho { texto: texto.into(), forte: false, titulo: false, tom: Tom::Tinta });
    }
    fn suave(&mut self, texto: String) {
        self.0.push(Trecho { texto, forte: false, titulo: false, tom: Tom::Suave });
    }
    fn forte(&mut self, texto: String, tom: Tom) {
        self.0.push(Trecho { texto, forte: true, titulo: false, tom });
    }
    fn titulo(&mut self, nome: &str) {
        self.0.push(Trecho { texto: format!("{nome}\n\n"), forte: true, titulo: true, tom: Tom::Tinta });
    }
    fn fato(&mut self, nome: &str, texto: &str) {
        if !texto.is_empty() {
            self.forte(format!("{nome} "), Tom::Tinta);
            self.junta(format!("{texto}\n\n"));
        }
    }
}
