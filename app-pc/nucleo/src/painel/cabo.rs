//! O lado de fora da ligação: a porta, o relógio, o registro e a sequência que está rodando.

use super::Efeito;
use crate::ligacao::{Dono, Envio, Leitura, Pedido, Recusada};
use crate::porta::Porta;
use crate::relogio::Calendario;
use crate::sequencia::Sequencia;
use std::rc::Rc;

pub(super) struct Cabo {
    pub porta: Option<Box<dyn Porta>>,
    pub agora: Rc<dyn Fn() -> f64>,
    pub sorteia: Box<dyn FnMut(usize) -> Vec<u8>>,
    pub calendario: Box<dyn Calendario>,
    pub registro: Vec<String>,
    pub efeitos: Vec<Efeito>,
    pub seq: Option<Sequencia>,
    /// as leituras do músculo que acabaram nesta volta
    pub acabadas: Vec<(Pedido, Option<Leitura>)>,
    /// a ordem que a placa não aceitou nesta volta
    pub recusada: Option<Recusada>,
}

impl Cabo {
    /// A porta deu erro. Verdadeiro: havia uma sequência rodando, e ela acabou por isso.
    pub fn caiu(&mut self, erro: &str) -> bool {
        self.porta = None;
        self.avisa(&format!("{erro} Se a placa estava ligada, aperte o botão de parada dela."), true);
        self.seq.as_mut().is_some_and(Sequencia::caiu)
    }
}

impl Dono for Cabo {
    fn agora(&self) -> f64 {
        (self.agora)()
    }
    fn sorteia(&mut self, n: usize) -> Vec<u8> {
        (self.sorteia)(n)
    }
    fn envia(&mut self, b: &[u8]) -> Envio {
        match self.porta.as_mut().map(|porta| porta.escreve(b)) {
            Some(Err(erro)) => Envio::Caiu { acabou: self.caiu(&erro) },
            _ => Envio::Foi,
        }
    }
    fn avisa(&mut self, texto: &str, grave: bool) {
        let h = self.calendario.local(self.calendario.agora());
        let linha = format!("{:02}:{:02}:{:02}  {}", h.hora, h.minuto, h.segundo, texto.trim());
        self.registro.push(linha);
        if grave {
            self.efeitos.push(Efeito::Som);
        }
    }
    fn negada(&mut self, _: u8, _: u8) -> bool {
        self.seq.as_mut().is_some_and(Sequencia::negada)
    }
    fn recusada(&mut self, ordem: Recusada) {
        self.recusada = Some(ordem);
    }
    fn limitou(&mut self, _: usize) -> bool {
        self.seq.as_mut().is_some_and(Sequencia::limitou)
    }
    fn avisou(&mut self, _: usize, bits: u32) -> bool {
        self.seq.as_mut().is_some_and(|s| s.avisou(bits))
    }
    fn acabou(&mut self, pedido: &Pedido, leitura: Option<&Leitura>) {
        self.acabadas.push((pedido.clone(), leitura.copied()));
    }
}
