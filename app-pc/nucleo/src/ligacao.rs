//! Conversa com a placa pelo cabo, sem janela e sem porta: quem usa entrega os bytes e o relógio, e é avisado do que acontece.
//!
//! Três situações: olhando (sem chave; só pergunta o estado), chamando (a pessoa pediu o comando) e no comando (sessão aberta).
//! Nada volta sozinho: depois de uma queda, só um novo pedido da pessoa abre outra sessão.

use crate::numeros::{arredonda, arredonda1, virg};
use crate::perfis::Ponto;
use crate::quadro::{self as q, Chave, Leitor, Quadro};
use crate::textos;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Olhando,
    Chamando,
    Comando,
}

/// O valor de `visto`, `ouvido` e companhia quando ainda não houve nada.
const NUNCA: f64 = -9.0;
const DEMOROU: &str = "A contração não saiu: a placa demorou a responder.";
const SEM_CANCELAR: &str = "Sem notícia da placa, não deu para só cancelar. Mandei parar tudo.";

// segundos
const OLHA_S: f64 = 0.25;
const OLA_S: f64 = 1.0;
const CHAMA_S: f64 = 90.0;
const VIVO_S: f64 = 0.4;
const CALADA_S: f64 = 1.0;
const PARAR_S: f64 = 0.1;
const DEMORA_S: f64 = 1.0;
const RESPOSTA_S: f64 = 1.0;
const DORMIU_S: f64 = 1.0;
/// a placa fecha com 1,5 s
const SESSAO_S: f64 = 1.8;

// centésimos de mA: um toque, menor corrente com pulso, maior subida por ordem, maior pedido
pub const PASSO: i32 = 50;
pub const MINIMA: i32 = 100;
pub(crate) const SUBIDA: i32 = 200;
pub const TETO: i32 = 5000;

// barra
/// centésimos de mA por segundo, o ritmo em que a placa aplica
pub(crate) const SOBE: f64 = 500.0;
/// entre duas descidas
const DESCE_S: f64 = 0.1;
/// até o próximo ESTADO
const ESTADO_S: f64 = 0.3;
/// idade em que um ESTADO já não basta para subir
const FRESCA_S: f64 = 0.6;
/// quanto dura uma escolha sem poder subir
const DESISTE_S: f64 = 120.0;
/// quanto esperar pelo resultado de uma leitura, que a placa repete por 3 s
pub const RESULTADO_S: f64 = 3.2;

// como acabou uma leitura do músculo
pub const CONTRAIU: u8 = 1;
pub const TEMPO: u8 = 2;
pub const NAO_RELAXOU: u8 = 3;
pub const REDE: u8 = 4;
pub const ESCALA: u8 = 5;
pub const MUDO: u8 = 6;
pub const CANCELADA: u8 = 7;
pub const APRENDEU: u8 = 8;
pub const NAO_APRENDEU: u8 = 9;

/// As fases da placa, no ESTADO. A LEITURA tem outras, contadas à parte.
pub(crate) mod fase {
    pub const LIGANDO: u8 = 0;
    pub const PARADA: u8 = 1;
    pub const TESTE: u8 = 2;
    pub const ARMANDO: u8 = 3;
    pub const ARMADA: u8 = 4;
    pub const LIGADA: u8 = 5;
    pub const TERMINANDO: u8 = 6;
    pub const FALHA: u8 = 7;
}

/// Um canal no ESTADO. Correntes pedidas, em centésimos de mA: a placa não mede corrente.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Canal {
    pub pedida: i32,
    pub agora: i32,
    pub saturado: bool,
    pub solto: bool,
    pub ligado: bool,
    pub saude: bool,
    /// no tempo ligado e antes da rampa de descida: só aí, por toque, a placa aceita subir
    pub puxa: bool,
    /// segundos até a próxima contração do ciclo ou, por toque, até poder tocar de novo
    pub falta_s: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estado {
    pub fase: u8,
    pub motivo: u8,
    pub canal: u8,
    pub passo: u8,
    pub testada: bool,
    pub programada: bool,
    pub parada_apertada: bool,
    pub pareando: bool,
    pub espera_s: i32,
    pub resta_s: i32,
    pub entrada_mv: i32,
    pub par_mv: i32,
    pub sai_mv: i32,
    pub pulados: i32,
    pub recusados: i32,
    pub canais: [Canal; 3],
    pub correcao_mv: i32,
    pub por_toque: bool,
    /// placa T3: ela lê o músculo
    pub leitor: bool,
    /// está lendo agora
    pub lendo: bool,
}

impl Estado {
    /// Fase desconhecida conta como energizada.
    pub fn energizada(&self) -> bool {
        !matches!(self.fase, fase::LIGANDO | fase::PARADA | fase::FALHA)
    }
    pub fn em_sessao(&self) -> bool {
        matches!(self.fase, fase::LIGADA | fase::TERMINANDO)
    }
}

/// tamanho do ESTADO. O AVISO é ele, mais quem comanda e o número da placa
pub const ESTADO_N: usize = 42;
pub fn le_estado(d: &[u8]) -> Option<Estado> {
    let d: &[u8; ESTADO_N] = d.try_into().ok()?;
    let bit = |byte: usize, n: u8| d[byte] >> n & 1 != 0;
    let canal = |i: usize| {
        let c = 22 + 6 * i;
        Canal {
            pedida: dois(d, c),
            agora: dois(d, c + 2),
            saturado: bit(c + 4, 0),
            solto: bit(c + 4, 1),
            ligado: bit(c + 4, 2),
            saude: bit(c + 4, 3),
            puxa: bit(c + 4, 4),
            falta_s: d[c + 5].into(),
        }
    };
    Some(Estado {
        fase: d[0],
        motivo: d[1],
        canal: d[2],
        passo: d[3],
        testada: bit(4, 0),
        programada: bit(4, 1),
        parada_apertada: bit(4, 2),
        pareando: bit(4, 3),
        por_toque: bit(4, 4),
        leitor: bit(4, 5),
        lendo: bit(4, 6),
        espera_s: d[5].into(),
        resta_s: dois(d, 6),
        entrada_mv: dois(d, 8),
        par_mv: dois(d, 10),
        sai_mv: dois(d, 12),
        pulados: dois(d, 18),
        recusados: dois(d, 20),
        canais: std::array::from_fn(canal),
        correcao_mv: i16::from_le_bytes([d[40], d[41]]).into(),
    })
}

/// O número de dois bytes que começa ali.
fn dois(d: &[u8], i: usize) -> i32 {
    u16::from_le_bytes([d[i], d[i + 1]]).into()
}

/// Um canal do leitor, em décimos de microvolt. Os quatro últimos são do último aprendizado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sinal {
    /// nada: ainda não dá para dizer
    pub nivel: Option<i32>,
    /// 60 Hz, em µV
    pub rede: i32,
    /// tensão do leitor sem sinal, em passos de 20 mV
    pub parada: i32,
    pub qualidade: u8,
    pub repouso: i32,
    pub esforco: i32,
    pub gatilho: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leitura {
    pub fase: u8,
    /// como acabou a última
    pub fim: u8,
    /// qual foi a última
    pub numero: u8,
    pub quais: u8,
    pub vez: u8,
    /// décimos de segundo
    pub falta_ds: i32,
    pub gatilho: i32,
    /// décimos de segundo
    pub levou_ds: i32,
    pub pico: i32,
    pub canais: [Sinal; 3],
}

pub const LEITURA_N: usize = 47;
pub fn le_leitura(d: &[u8]) -> Option<Leitura> {
    let d: &[u8; LEITURA_N] = d.try_into().ok()?;
    let sinal = |i: usize| {
        let c = 11 + 12 * i;
        Sinal {
            nivel: Some(dois(d, c)).filter(|n| *n != 0xFFFF),
            rede: dois(d, c + 2),
            parada: d[c + 4].into(),
            qualidade: d[c + 5],
            repouso: dois(d, c + 6),
            esforco: dois(d, c + 8),
            gatilho: dois(d, c + 10),
        }
    };
    Some(Leitura {
        fase: d[0],
        fim: d[1],
        numero: d[2],
        quais: d[3],
        vez: d[4],
        falta_ds: d[5].into(),
        gatilho: dois(d, 6),
        levou_ds: d[8].into(),
        pico: dois(d, 9),
        canais: std::array::from_fn(sinal),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lendo {
    Aprende,
    Prova,
    Escuta,
}

/// O aprendizado ou a janela de escuta que a pessoa abriu. A placa só conta que uma leitura acabou: de quem ela era, quem sabe é este PC.
#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub tipo: Lendo,
    /// de 1 a 3
    pub canais: Vec<usize>,
    pub ponto: Option<Ponto>,
    /// a placa disse que começou
    pub aceito: bool,
    /// a pessoa mandou acabar
    pub largou: bool,
    /// hora em que o ESTADO disse que ela não lê mais, sem ter chegado o resultado
    pub apagou: Option<f64>,
    /// maior nível já visto
    pub maior: i32,
}

/// Um ensaio com carga artificial. Tempos em segundos; os três canais usam os mesmos, e cada um pode começar mais tarde.
#[derive(Clone, Debug, PartialEq)]
pub struct Programa {
    pub frequencia: i64,
    pub fase: i64,
    pub intervalo: i64,
    pub ligado: f64,
    pub repouso: f64,
    pub subida: f64,
    pub descida: f64,
    pub duracao: i64,
    /// de 1 a 3
    pub canais: Vec<usize>,
    /// cada contração espera uma ordem, e o repouso é o descanso mínimo entre duas
    pub toque: bool,
    pub inicio: [f64; 3],
}

/// o valor da etapa 8 de primeira-energizacao.md: ensaio pelo PC é curto, com a pessoa ao lado
pub(crate) const DURACAO_MAX: i64 = 300;

impl Default for Programa {
    fn default() -> Self {
        Programa {
            frequencia: 20,
            fase: 200,
            intervalo: 80,
            ligado: 20.0,
            repouso: 0.0,
            subida: 0.0,
            descida: 0.0,
            duracao: 300,
            canais: vec![1],
            toque: false,
            inicio: [0.0; 3],
        }
    }
}

/// A placa conta de 0,1 em 0,1 s.
pub fn decimos(s: f64) -> bool {
    let x = s * 10.0;
    (x - x.round_ties_even()).abs() < 1e-6
}

/// Segundos em décimos. O que passa muito do que cabe na mensagem fica no limite, que também não cabe.
pub(crate) fn em_decimos(s: f64) -> i64 {
    arredonda((s * 10.0).clamp(-1e9, 1e9))
}

impl Programa {
    /// O que a pessoa tem de corrigir, ou nada.
    pub fn problema(&self) -> Option<String> {
        if !(1..=DURACAO_MAX).contains(&self.duracao) {
            return Some(format!("A duração do ensaio vai de 1 a {DURACAO_MAX} s."));
        }
        if self.canais.is_empty() {
            return Some("Escolha ao menos um canal.".into());
        }
        if self.bytes().is_none() {
            return Some("Há um número que não cabe na mensagem para a placa.".into());
        }
        let tempos = [self.ligado, self.repouso, self.subida, self.descida];
        if !tempos.iter().chain(&self.inicio).all(|s| decimos(*s)) {
            return Some("Os tempos vão de 0,1 em 0,1 s: há um com casas demais.".into());
        }
        let minimo = self.firme_minimo();
        (em_decimos(self.ligado) < minimo).then(|| {
            format!(
                "Por toque, ponha ao menos {} s em Ligado firme. Com menos, a corrente não tem tempo de subir, ou um toque sai mais fraco que o outro.",
                virg(minimo as f64 / 10.0)
            )
        })
    }

    /// Por toque, em décimos de segundo, a regra da placa: 0,5 s antes da rampa de descida, para a corrente poder sair do zero, e o tempo entre dois pulsos mais 0,1 s no alto, para sempre haver um pulso ali.
    pub fn firme_minimo(&self) -> i64 {
        if !self.toque || self.frequencia <= 0 {
            return 0;
        }
        (5 - em_decimos(self.subida)).max((1000 / self.frequencia + 199) / 100)
    }

    /// Os dados da mensagem PROGRAMA. Nada: há um número que não cabe.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        let um = |x: i64| u8::try_from(x).ok();
        let dois = |x: i64| u16::try_from(x).ok().map(u16::to_le_bytes);
        let (subida, ligado) = (em_decimos(self.subida), em_decimos(self.ligado));
        let (descida, repouso) = (em_decimos(self.descida), em_decimos(self.repouso));

        let mut d = vec![um(self.frequencia)?, um(self.intervalo)?, self.toque.into()];
        d.extend(dois(subida + ligado + descida + repouso)?);
        d.extend(dois(self.duracao)?);
        for (canal, inicio) in (1..).zip(self.inicio) {
            if !self.canais.contains(&canal) {
                d.extend([0; 10]);
                continue;
            }
            // a área só faz sentido com eletrodo; a placa exige um número, e com resistor vai 1
            d.extend([1, 1]);
            d.extend(dois(self.fase)?);
            d.extend(dois(em_decimos(inicio))?);
            d.push(um(subida)?);
            d.extend(dois(ligado)?);
            d.push(um(descida)?);
        }
        Some(d)
    }
}

/// O que aconteceu com os bytes entregues ao cabo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Envio {
    /// Saíram, ou não há porta aberta.
    Foi,
    /// A porta deu erro e já foi fechada. `acabou`: havia uma sequência rodando, e ela acabou por isso.
    Caiu { acabou: bool },
}

/// Quem usa a ligação: tem o cabo, o relógio e o registro, e ouve o que acontece.
/// `negada`, `limitou` e `avisou` devolvem verdadeiro quando uma sequência acabou por causa deles: aí a ligação manda parar na mesma hora.
pub trait Dono {
    /// Segundos, sempre para a frente.
    fn agora(&self) -> f64;
    fn sorteia(&mut self, n: usize) -> Vec<u8>;
    fn envia(&mut self, b: &[u8]) -> Envio;
    fn avisa(&mut self, texto: &str, grave: bool);
    fn negada(&mut self, _tipo: u8, _resultado: u8) -> bool {
        false
    }
    /// O mesmo, para a tela: depois da linha do registro, e só quando ela sai.
    fn recusada(&mut self, _ordem: Recusada) {}
    /// `canal` de 0 a 2.
    fn limitou(&mut self, _canal: usize) -> bool {
        false
    }
    /// Aviso de saturado (1) ou solto (2) que a placa tinha antes desta ordem.
    fn avisou(&mut self, _canal: usize, _bits: u32) -> bool {
        false
    }
    /// Um aprendizado ou uma janela de escuta acabou. Sem leitura: o resultado se perdeu. Quem parou ou caiu não passa por aqui.
    fn acabou(&mut self, _pedido: &Pedido, _leitura: Option<&Leitura>) {}
}

/// Uma ordem que a placa não aceitou.
#[derive(Clone, Copy)]
pub struct Recusada {
    pub resultado: u8,
    /// de um programa, o que ela não aceitou nele
    pub campo: u8,
    /// a fase da placa quando a pessoa deu a ordem
    pub fase: Option<u8>,
}

/// Uma ordem que saiu e ainda não teve resposta.
struct Pendente {
    conta: u32,
    tipo: u8,
    quando: f64,
    /// a da placa, no clique
    fase: Option<u8>,
    dados: Vec<u8>,
    /// a barra mandou sozinha
    da_barra: bool,
    /// baixava a corrente
    desce: bool,
}

impl Pendente {
    /// De uma ordem de corrente, o canal, de 0 a 2, e o valor.
    fn corrente(&self) -> Option<(usize, i32)> {
        match self.dados[..] {
            [i, a, b] if self.tipo == q::CORRENTE => Some((i.into(), u16::from_le_bytes([a, b]).into())),
            _ => None,
        }
    }
}

/// Um bit para cada canal.
fn bits(canais: &[usize]) -> u8 {
    canais.iter().map(|c| 1 << (c - 1)).sum()
}

/// Os canais vão de 1 a 3 em todas as funções. `t` é a hora de agora, a mesma de `Dono::agora`.
pub struct Ligacao {
    pub modo: Modo,
    /// por que a placa não entregou o comando, pelos números de `textos::recusa`
    pub recusa: Option<u8>,
    pub estado: Option<Estado>,
    /// 0 ninguém, 1 o celular, 2 este PC
    pub quem: u8,
    pub placa: Option<[u8; 8]>,
    /// os do ensaio armado
    pub canais: Vec<usize>,
    pub programa: Option<Programa>,
    /// 1: a placa aceitou o último ARMAR; 2: já chegou um ESTADO depois disso
    pub armar: u8,
    /// hora do pedido de parada ainda sem confirmação
    pub parada: Option<f64>,
    /// quantas paradas até hoje
    pub pedidas: u32,
    /// ponto escolhido na barra de cada canal enquanto a corrente não chega nele
    pub destino: [Option<i32>; 3],
    /// placa T3: o que está sendo lido
    pub pedido: Option<Pedido>,

    /// muda a cada abertura do programa: um PC esquecido não volta a comandar
    pc: Vec<u8>,
    leitor: Leitor,

    // horas
    /// última mensagem boa
    ouvido: f64,
    /// último ESTADO ou AVISO, que é o que a tela mostra
    visto: f64,
    olhou: f64,
    /// última volta, e a anterior: um quadro pode ter chegado a qualquer hora entre as duas
    tocou: f64,
    chegou: f64,
    /// a pessoa pediu o comando
    desde: f64,
    ola: f64,
    vivo: f64,
    parou_em: f64,

    // sessão
    chave: Option<Chave>,
    id: Option<[u8; 8]>,
    sorteado: Option<Vec<u8>>,
    proposta: Option<Chave>,
    sessao: Option<Chave>,

    // contadores
    conta: u32,
    /// o da última mensagem da placa
    da_placa: u32,
    /// o do último ESTADO ou RESPOSTA, que é o que uma ordem cita
    citada: u32,
    /// o do último ESTADO
    do_estado: u32,
    /// o das paradas sem sessão. Longe dos de sessão, que começam em 1
    solta: u32,

    /// na ordem em que saíram
    pendentes: Vec<Pendente>,
    dados_do_programa: Vec<u8>,
    paradas: HashSet<u32>,
    /// qual ESTADO está na mão, e qual estava quando a parada foi confirmada
    versao: u64,
    /// a versão que valia na resposta ao último clique
    respondeu: Option<u64>,
    antes: Option<u64>,
    /// a sessão ou uma contração começou depois do último ESTADO, e ele ainda não conta
    mexeu: bool,

    // a barra de cada canal
    mao: [bool; 3],
    /// a subida deste arrasto acabou, e daí em diante ele só baixa
    so_desce: [bool; 3],
    /// o ponto foi escolhido para baixar, e nunca faz a corrente subir
    para_baixo: [bool; 3],
    /// o registro já tem a linha deste limite de tensão
    disse: [bool; 3],
    /// hora da próxima ordem de cada lado
    desce_em: [f64; 3],
    sobe_em: [f64; 3],
    /// último sinal de que o ponto interessa
    andou: [f64; 3],
    /// último canal que subiu, de 0 a 2
    vez: usize,

    /// canais de um clique em contrair que espera a resposta de outra ordem
    toque: Vec<usize>,
    /// ponto e segundos, se esse clique é pelo esforço
    escuta: Option<(Ponto, u8)>,
    leitura: Option<Leitura>,
    /// quando a LEITURA chegou
    lida: f64,
    numero: Option<u8>,
}

impl Ligacao {
    pub fn nova(d: &mut dyn Dono) -> Ligacao {
        let pc = d.sorteia(8);
        let solta = d.sorteia(3).iter().rev().fold(0x80, |n, b| n << 8 | u32::from(*b));
        let agora = d.agora();
        Ligacao {
            modo: Modo::Olhando,
            recusa: None,
            estado: None,
            quem: 0,
            placa: None,
            canais: vec![],
            programa: None,
            armar: 0,
            parada: None,
            pedidas: 0,
            destino: [None; 3],
            pedido: None,
            pc,
            leitor: Leitor::default(),
            ouvido: NUNCA,
            visto: NUNCA,
            olhou: NUNCA,
            tocou: agora,
            chegou: agora,
            desde: NUNCA,
            ola: NUNCA,
            vivo: NUNCA,
            parou_em: NUNCA,
            chave: None,
            id: None,
            sorteado: None,
            proposta: None,
            sessao: None,
            conta: 0,
            da_placa: 0,
            citada: 0,
            do_estado: 0,
            solta,
            pendentes: vec![],
            dados_do_programa: vec![],
            paradas: HashSet::new(),
            versao: 0,
            respondeu: None,
            antes: None,
            mexeu: false,
            mao: [false; 3],
            so_desce: [false; 3],
            para_baixo: [false; 3],
            disse: [false; 3],
            desce_em: [0.0; 3],
            sobe_em: [0.0; 3],
            andou: [0.0; 3],
            vez: 0,
            toque: vec![],
            escuta: None,
            leitura: None,
            lida: NUNCA,
            numero: None,
        }
    }

    // ---- o que a janela pergunta ----

    /// Uma RESPOSTA não renova os valores da tela.
    pub fn sem_noticia(&self, t: f64) -> bool {
        t - self.visto >= CALADA_S
    }
    pub fn parada_atrasada(&self, t: f64) -> bool {
        self.parada.is_some_and(|pedida| t - pedida >= DEMORA_S)
    }
    /// Parou, e o ESTADO na mão ainda é de antes.
    pub fn velho(&self) -> bool {
        self.estado.is_some() && self.antes == Some(self.versao)
    }
    /// A placa respondeu a um clique, ou um canal começou a contrair, e o ESTADO na mão ainda é de antes.
    pub fn por_contar(&self) -> bool {
        self.mexeu || self.respondeu == Some(self.versao)
    }
    pub fn outra_placa(&self) -> bool {
        self.id.is_some() && self.placa.is_some() && self.placa != self.id
    }
    /// A última LEITURA, enquanto vale.
    pub fn leitura(&self, t: f64) -> Option<&Leitura> {
        self.leitura.as_ref().filter(|_| t - self.lida < CALADA_S)
    }
    /// Este PC pode mandar uma ordem agora, com a placa nesta fase?
    pub fn pode(&self, t: f64, fase: u8) -> bool {
        self.modo == Modo::Comando
            && self.parada.is_none()
            && !self.ocupada()
            && !self.velho()
            && !self.sem_noticia(t)
            && self.estado.is_some_and(|e| e.fase == fase)
    }
    /// Há ordem a caminho: a placa pode estar ligando agora.
    pub fn esperando(&self) -> bool {
        !self.pendentes.is_empty()
    }
    /// Há ordem de um clique a caminho. As que a barra manda sozinha não contam: não podem fazer um botão perder o clique.
    pub fn ocupada(&self) -> bool {
        self.pendentes.iter().any(|p| !p.da_barra)
    }
    pub fn tem_chave(&self) -> bool {
        self.chave.is_some()
    }

    /// O ESTADO, se ele é de um ensaio que este PC comanda agora.
    fn na_sessao(&self) -> Option<&Estado> {
        let vale = self.modo == Modo::Comando && self.parada.is_none() && !self.velho();
        self.estado.as_ref().filter(|e| vale && e.em_sessao())
    }

    // ---- pedidos da pessoa ----

    pub fn usa_chave(&mut self, d: &mut dyn Dono, texto: &str) -> Result<(), String> {
        self.solta(d);
        let (id, chave) = q::le_chave(texto)?;
        (self.id, self.chave) = (Some(id), Some(chave));
        Ok(())
    }
    pub fn comanda(&mut self, d: &mut dyn Dono) -> bool {
        if self.chave.is_none() || self.modo != Modo::Olhando {
            return false;
        }
        self.recusa = None;
        (self.modo, self.desde, self.ola) = (Modo::Chamando, d.agora(), NUNCA);
        true
    }
    /// Larga o comando. Sempre manda parar antes: o último ESTADO pode ser de antes de um Armar.
    pub fn solta(&mut self, d: &mut dyn Dono) {
        if self.modo == Modo::Comando {
            self.para(d);
        }
        self.fecha();
    }
    /// Sempre vale, com ou sem comando. Repete até a resposta, sem sinal de vida nesse tempo.
    pub fn para(&mut self, d: &mut dyn Dono) {
        self.pendentes.clear();
        self.toque.clear();
        self.pedido = None;
        self.esquece_todos();
        self.pedidas += 1;
        // quem manda parar desistiu de comandar
        if self.modo == Modo::Chamando {
            self.fecha();
        }
        if self.parada.is_none() {
            self.parada = Some(d.agora());
            self.paradas.clear();
        }
        self.manda_parar(d);
    }
    pub fn testa(&mut self, d: &mut dyn Dono) -> bool {
        self.pode(d.agora(), fase::PARADA) && self.ordem(d, q::TESTAR, &[0xA5])
    }
    pub fn reconhece(&mut self, d: &mut dyn Dono) -> bool {
        self.pode(d.agora(), fase::FALHA) && self.ordem(d, q::RECONHECER, &[])
    }
    pub fn inicia(&mut self, d: &mut dyn Dono) -> bool {
        self.pode(d.agora(), fase::ARMADA) && self.pedido.is_none() && self.ordem(d, q::INICIAR, &[])
    }
    /// Manda o programa e, se a placa aceitar exatamente ele, arma. Corrente em zero.
    pub fn arma(&mut self, d: &mut dyn Dono, programa: &Programa) -> bool {
        if !self.pode(d.agora(), fase::PARADA) || programa.problema().is_some() {
            return false;
        }
        let Some(dados) = programa.bytes() else { return false };
        self.dados_do_programa.clone_from(&dados);
        self.canais.clone_from(&programa.canais);
        (self.programa, self.armar) = (Some(programa.clone()), 0);
        self.ordem(d, q::PROGRAMA, &dados)
    }
    /// `valor` em centésimos de mA. Descer vale mesmo com outra ordem sem resposta. Desfaz o ponto escolhido na barra.
    pub fn corrente(&mut self, d: &mut dyn Dono, canal: usize, valor: i32) -> bool {
        self.manda_corrente(d, canal, valor, false)
    }
    /// Um clique em "+" ou "−"; nada zera. Com a corrente ainda indo para o ponto da barra, "+" põe o ponto um passo acima.
    pub fn passo(&mut self, d: &mut dyn Dono, canal: usize, quanto: Option<i32>) -> bool {
        if self.na_sessao().is_none() {
            return false;
        }
        let Some(quanto) = quanto else { return self.corrente(d, canal, 0) };
        let (destino, menor) = (self.destino[canal - 1], self.menor(canal));
        if quanto > 0 {
            if destino.is_some() {
                self.escolhe(d, canal, MINIMA.max(self.ponto(canal) + quanto));
                return true;
            }
            return self.corrente(d, canal, MINIMA.max(menor + quanto));
        }
        // um "−" conta também do ponto em que a mão deixou a barra
        let novo = destino.map_or(menor, |x| x.min(menor)) + quanto;
        self.corrente(d, canal, if novo < MINIMA { 0 } else { novo })
    }

    fn manda_corrente(&mut self, d: &mut dyn Dono, canal: usize, valor: i32, da_barra: bool) -> bool {
        let Some(e) = self.na_sessao() else { return false };
        let k = e.canais[canal - 1];
        let nao_sobe = e.por_toque && !k.puxa;
        if valor > k.pedida && (self.ocupada() || self.a_caminho(canal).next().is_some() || nao_sobe) {
            return false;
        }
        if !da_barra {
            self.esquece(canal);
        }
        let [a, b] = (valor.clamp(0, TETO) as u16).to_le_bytes();
        self.ordem_de(d, q::CORRENTE, &[canal as u8 - 1, a, b], da_barra, valor < k.pedida)
    }
    /// As correntes pedidas para este canal que ainda não tiveram resposta.
    fn a_caminho(&self, canal: usize) -> impl Iterator<Item = i32> {
        let correntes = self.pendentes.iter().filter_map(Pendente::corrente);
        correntes.filter(move |(i, _)| *i == canal - 1).map(|(_, valor)| valor)
    }
    /// A menor corrente que o canal tem ou vai ter com as ordens que já saíram.
    fn menor(&self, canal: usize) -> i32 {
        let tem = self.estado.map_or(0, |e| e.canais[canal - 1].pedida);
        self.a_caminho(canal).fold(tem, i32::min)
    }

    // ---- a barra: a pessoa escolhe um ponto e a corrente vai atrás ----

    /// Um ponto mais alto, mesmo em repouso: a corrente espera a próxima contração para subir. Se quem começa essa contração é o esforço, não: ele nunca muda a corrente.
    fn pode_escolher(&self, canal: usize) -> bool {
        self.na_sessao().is_some_and(|e| e.fase == fase::LIGADA && !e.canais[canal - 1].saturado)
            && self.canais.contains(&canal)
            && !self.escutando()
    }
    pub fn pode_arrastar(&self, canal: usize) -> bool {
        let tem = self.menor(canal) > 0 || self.destino[canal - 1].is_some();
        self.pode_escolher(canal) || self.na_sessao().is_some() && tem
    }
    pub fn ponto(&self, canal: usize) -> i32 {
        let tem = self.estado.filter(Estado::em_sessao).map_or(0, |e| e.canais[canal - 1].pedida);
        self.destino[canal - 1].unwrap_or(tem)
    }
    /// Há um ponto acima do que algum canal tem.
    pub fn subindo(&self) -> bool {
        self.estado.is_some_and(|e| (1..=3).any(|c| self.ponto(c) > e.canais[c - 1].pedida))
    }
    /// A pessoa pegou a barra. Só então `leva` vale, e só até algo esquecer o ponto: um botão, parar, carga solta, ordem recusada, falta de notícia. No limite de tensão ela continua na mão, mas daí em diante só baixa. Pega com uma escuta aberta, também: a mão que já estava nela não sobe a corrente quando a força vem.
    pub fn pega(&mut self, canal: usize) -> bool {
        let i = canal - 1;
        (self.mao[i], self.so_desce[i]) = (self.pode_arrastar(canal), self.escutando());
        self.mao[i]
    }
    /// Novo ponto. Para baixo a corrente muda na hora; para cima, sobe aos poucos. Falso: a barra saiu da mão, e é preciso pegar de novo.
    pub fn leva(&mut self, d: &mut dyn Dono, canal: usize, valor: i32) -> bool {
        if !self.mao[canal - 1] || !self.pode_arrastar(canal) {
            return false;
        }
        let redondo = (valor + PASSO / 2).div_euclid(PASSO) * PASSO;
        let ponto = if 2 * valor < MINIMA { 0 } else { redondo.max(MINIMA) };
        let sobe = self.pode_escolher(canal) && !self.so_desce[canal - 1];
        self.escolhe(d, canal, if sobe { ponto } else { ponto.min(self.menor(canal)) });
        self.segue(d, canal, false);
        true
    }
    /// A corrente continua até o ponto.
    pub fn larga(&mut self, canal: usize) {
        self.mao[canal - 1] = false;
    }
    /// Está na mão, e para subir basta soltar e pegar de novo.
    pub fn presa(&self, canal: usize) -> bool {
        self.mao[canal - 1] && self.so_desce[canal - 1] && self.pode_escolher(canal)
    }
    /// O Windows tomou o mouse: nada mais sobe, e a descida que faltava sai agora.
    pub fn desiste(&mut self, d: &mut dyn Dono, canal: usize) {
        self.segue(d, canal, true);
        self.esquece(canal);
    }
    /// A janela saiu da frente, ou a placa calou: nada mais sobe, e o clique em contrair que esperava não vale mais. Verdadeiro se havia um.
    pub fn sai(&mut self, d: &mut dyn Dono) -> bool {
        let esperava = !std::mem::take(&mut self.toque).is_empty();
        for canal in 1..=3 {
            self.desiste(d, canal);
        }
        esperava
    }

    /// A corrente fica onde está, e a barra volta para ela.
    fn esquece(&mut self, canal: usize) {
        (self.destino[canal - 1], self.mao[canal - 1]) = (None, false);
    }
    fn esquece_todos(&mut self) {
        (self.destino, self.mao) = ([None; 3], [false; 3]);
    }
    /// Nada mais sobe. Com a barra na mão o arrasto continua valendo, só para baixo.
    fn acaba_subida(&mut self, canal: usize) {
        if !self.mao[canal - 1] {
            return self.esquece(canal);
        }
        self.so_desce[canal - 1] = true;
        if self.quer_subir(canal) {
            self.destino[canal - 1] = None;
        }
    }
    /// O ponto está acima do que o canal tem, ou vai ter com o que já saiu.
    fn quer_subir(&self, canal: usize) -> bool {
        self.destino[canal - 1].is_some_and(|x| x > self.menor(canal))
    }
    /// Faltou tensão, e a placa já baixou sozinha. Um limite, uma linha no registro, conte primeiro a resposta de uma ordem ou o ESTADO.
    fn limite(&mut self, d: &mut dyn Dono, i: usize) {
        self.so_desce[i] = true;
        if std::mem::replace(&mut self.disse[i], true) {
            return;
        }
        if d.limitou(i) {
            self.para(d);
        } else {
            d.avisa(&format!("O canal {} {}", i + 1, textos::LIMITE), false);
        }
    }
    /// A placa não aceitou este valor: a contração acabou, ou faltou tensão, e ela já tem menos que isso. Se a mão está mais embaixo, a descida sai agora. Senão a subida espera o próximo ESTADO, ou acaba: quem escolheu este ponto para baixar não quer subir até ele.
    fn nao_subiu(&mut self, d: &mut dyn Dono, canal: usize, valor: i32, continua: bool) {
        let i = canal - 1;
        if self.estado.is_some_and(|e| valor < e.canais[i].pedida) {
            self.mostra(i, valor);
        }
        let destino = self.destino[i];
        if self.na_sessao().is_some() && destino.is_some_and(|x| x < self.menor(canal)) {
            self.desce_em[i] = 0.0;
            self.segue(d, canal, false);
        } else if continua && !(destino.is_some() && self.para_baixo[i]) {
            self.sobe_em[i] = d.agora() + ESTADO_S;
        } else if self.estado.is_some() {
            self.acaba_subida(canal);
        }
    }
    fn escolhe(&mut self, d: &dyn Dono, canal: usize, ponto: i32) {
        let (i, menor) = (canal - 1, self.menor(canal));
        self.para_baixo[i] = ponto <= menor && self.estado.is_some_and(|e| ponto < e.canais[i].pedida);
        (self.destino[i], self.andou[i]) = (Some(ponto.min(TETO)), d.agora());
    }
    /// Leva a corrente para o ponto. Descer é uma ordem só. Subir é um passo por vez, sem outra ordem a caminho, no ritmo em que a placa aplica e só com o canal puxando: o pedido nunca corre na frente do que já está saindo.
    /// `so_desce`: a mão largou, ou vem uma contração. Se um passo da subida ainda pode chegar à placa, a descida vai atrás dele.
    fn segue(&mut self, d: &mut dyn Dono, canal: usize, so_desce: bool) {
        let (i, t) = (canal - 1, d.agora());
        let (Some(destino), Some(e)) = (self.destino[i], self.na_sessao()) else { return };
        let k = e.canais[i];
        let menor = self.menor(canal);
        let maior = self.a_caminho(canal).fold(k.pedida, i32::max);

        if destino == k.pedida && self.a_caminho(canal).next().is_none() {
            self.destino[i] = None;
        } else if destino < if so_desce { maior } else { menor } {
            if so_desce || t >= self.desce_em[i] {
                self.desce_em[i] = t + DESCE_S;
                self.manda_corrente(d, canal, destino.min(menor), true);
            }
        } else if so_desce {
            // o que falta é subir
        } else if destino > k.pedida
            && t >= self.sobe_em[i]
            && self.pendentes.is_empty()
            && self.pode_escolher(canal)
            && k.puxa
            && t - self.visto < FRESCA_S
        {
            let novo = destino.min(if k.pedida < MINIMA { MINIMA } else { k.pedida + PASSO });
            self.sobe_em[i] = t + f64::from(novo - k.pedida) / SOBE;
            (self.andou[i], self.vez) = (t, i);
            self.manda_corrente(d, canal, novo, true);
        } else if t - self.andou[i] >= DESISTE_S {
            // escolhido há muito tempo: não surpreende ninguém na próxima contração
            self.esquece(canal);
        }
    }

    // ---- por toque ----

    /// Um clique em contrair vale agora. Vale também com ordens de corrente a caminho: ele espera por elas. Ver `toca`.
    pub fn pronto(&self, t: f64, canais: &[usize]) -> bool {
        let Some(e) = self.na_sessao() else { return false };
        let descansou = |c: &usize| self.canais.contains(c) && e.canais[c - 1].falta_s == 0;
        !self.sem_noticia(t)
            && e.fase == fase::LIGADA
            && e.por_toque
            && self.toque.is_empty()
            && self.pedido.is_none()
            && self.pendentes.iter().all(|p| p.tipo == q::CORRENTE)
            && canais.iter().all(descansou)
    }
    pub fn toque_espera(&self) -> bool {
        !self.toque.is_empty()
    }
    /// O clique que espera é pelo esforço.
    pub fn vai_escutar(&self) -> bool {
        self.toque_espera() && self.escuta.is_some()
    }
    /// A placa T3 lê, ou vai ler, para este PC.
    pub fn escutando(&self) -> bool {
        self.pedido.is_some() || self.vai_escutar()
    }
    /// Por toque: o canal está contraindo, ou ainda vai começar por causa do último clique. O que passa disso é descanso.
    pub fn contraindo(&self, canal: usize) -> bool {
        let Some(e) = self.estado.filter(|e| e.fase == fase::LIGADA && e.por_toque) else { return false };
        let k = e.canais[canal - 1];
        k.ligado
            || self.modo == Modo::Comando
                && self.descanso_s(canal).is_some_and(|descanso| f64::from(k.falta_s - 1) >= descanso)
    }
    /// Como `contraindo`, mas errando para o lado seguro: `falta_s` vem em segundos inteiros, arredondado para cima, e numa contração de menos de 1 s `contraindo` já lê descanso antes de ela começar.
    fn ainda_contrai(&self, canal: usize) -> bool {
        self.estado.is_some_and(|e| {
            let k = e.canais[canal - 1];
            k.ligado || self.descanso_s(canal).is_some_and(|descanso| f64::from(k.falta_s) > descanso)
        })
    }
    /// Quanto falta para o canal poder contrair de novo quando ele acaba de contrair. A placa conta até 255, que quer dizer 255 ou mais.
    fn descanso_s(&self, canal: usize) -> Option<f64> {
        let p = self.programa.as_ref().filter(|_| self.canais.contains(&canal))?;
        Some(arredonda1(p.repouso - p.inicio[canal - 1]).min(254.0))
    }
    /// Uma contração destes canais. Quem estiver contraindo e não for pedido solta. Sem canal, só solta, e vale mesmo com outra ordem sem resposta: fecha também a janela de escuta.
    /// O clique em contrair espera a placa responder às ordens que já saíram: a contração começa na corrente nova. Se uma delas se perder, tudo para em 1 s e a contração não vem.
    pub fn toca(&mut self, d: &mut dyn Dono, canais: &[usize]) -> bool {
        self.clica(d, canais, None)
    }
    fn clica(&mut self, d: &mut dyn Dono, canais: &[usize], escuta: Option<(Ponto, u8)>) -> bool {
        let soltar = canais.is_empty();
        let vale = match soltar {
            true => self.na_sessao().is_some_and(|e| e.fase == fase::LIGADA && e.por_toque),
            false => self.pronto(d.agora(), canais),
        };
        if !vale {
            return false;
        }
        for canal in 1..=3 {
            if soltar || escuta.is_some() {
                // soltar é também desistir da subida, como no aplicativo. Pelo esforço também: a contração sai com a corrente que já está pedida
                self.desiste(d, canal);
            } else {
                // a descida que esperava a vez sai antes, e a contração já começa com ela
                self.segue(d, canal, true);
            }
        }
        // a porta caiu ao enviar
        if self.modo != Modo::Comando {
            return false;
        }
        (self.toque, self.escuta) = (canais.to_vec(), escuta);
        if !soltar {
            return self.contrai(d);
        }
        if let Some(p) = &mut self.pedido {
            p.largou = true;
        }
        self.ordem(d, q::DISPARAR, &[0])
    }
    /// O clique que esperava sai agora, se já não há resposta a esperar.
    fn contrai(&mut self, d: &mut dyn Dono) -> bool {
        if self.toque.is_empty() || !self.pendentes.is_empty() {
            return !self.toque.is_empty();
        }
        let (canais, t) = (std::mem::take(&mut self.toque), d.agora());
        match self.escuta {
            Some(escuta) if self.pode_escutar(t, &canais) => {
                return self.abre(d, Lendo::Escuta, &canais, Some(escuta));
            }
            None if self.pronto(t, &canais) => return self.ordem(d, q::DISPARAR, &[bits(&canais)]),
            _ => {}
        }
        // a resposta veio, mas a tela já não vale
        if self.sem_noticia(t) {
            d.avisa(DEMOROU, false);
        }
        false
    }

    // ---- placa T3: o sinal do músculo. Um pedido da pessoa, uma leitura; nada abre outra sozinho ----

    /// Aprender ou provar vale agora: só armada, em programa por toque, uma leitura de cada vez.
    pub fn pode_ler(&self, t: f64, canais: &[usize]) -> bool {
        self.pode(t, fase::ARMADA)
            && self.estado.is_some_and(|e| e.leitor && e.por_toque)
            && self.pedido.is_none()
            && !self.mexeu
            && canais.iter().all(|c| self.canais.contains(c))
    }
    /// Um clique pelo esforço vale agora: estes canais já descansaram, e nenhum outro contrai nem vai contrair.
    pub fn pode_escutar(&self, t: f64, canais: &[usize]) -> bool {
        self.pronto(t, canais)
            && self.estado.is_some_and(|e| e.leitor)
            && !self.mexeu
            && !(1..=3).any(|c| self.ainda_contrai(c))
    }
    /// A placa guia descanso e esforço, três vezes, lendo estes canais. Acaba sozinho, em até 45 s, e `Dono::acabou` conta como.
    pub fn ensina(&mut self, d: &mut dyn Dono, canais: &[usize]) -> bool {
        !canais.is_empty() && self.pode_ler(d.agora(), canais) && self.abre(d, Lendo::Aprende, canais, None)
    }
    /// Uma janela de escuta que não contrai nada: só diz se o esforço passa do ponto.
    pub fn prova(&mut self, d: &mut dyn Dono, canais: &[usize], ponto: &Ponto, janela: u8) -> bool {
        let todos = [canais, &[ponto.canal + 1]].concat();
        self.pode_ler(d.agora(), &todos) && self.abre(d, Lendo::Prova, canais, Some((*ponto, janela)))
    }
    /// Pelo esforço: o mesmo caminho de `toca`, e no fim dele a placa abre uma janela, de 3 a 20 s, no lugar de contrair. Uma janela começa no máximo uma contração.
    pub fn escuta(&mut self, d: &mut dyn Dono, canais: &[usize], ponto: &Ponto, janela: u8) -> bool {
        self.pode_escutar(d.agora(), canais) && self.clica(d, canais, Some((*ponto, janela)))
    }
    /// Fecha o que está sendo lido, mesmo com a ordem que o abriu ainda sem resposta, ou com o clique ainda esperando a corrente. Sem notícia da placa não dá para saber se a ordem de fechar chega, e ela pode estar escutando: aí para tudo.
    pub fn cancela(&mut self, d: &mut dyn Dono) -> bool {
        if self.modo != Modo::Comando || self.parada.is_some() || self.velho() || !self.escutando() {
            return false;
        }
        // já mandou: sem resposta, tudo para em 1 s
        let largou = self.pedido.as_ref().is_some_and(|p| p.largou);
        let Some(e) = self.estado else {
            if !largou {
                self.para(d);
                d.avisa(SEM_CANCELAR, false);
            }
            return !largou;
        };
        // em sessão, quem fecha é o soltar
        if self.vai_escutar() || e.fase == fase::LIGADA {
            return self.toca(d, &[]);
        }
        if largou || e.fase != fase::ARMADA {
            return false;
        }
        if let Some(p) = &mut self.pedido {
            p.largou = true;
        }
        self.ordem(d, q::ENSINAR, &[0])
    }

    /// Sem ponto, é um aprendizado.
    fn abre(&mut self, d: &mut dyn Dono, tipo: Lendo, canais: &[usize], escuta: Option<(Ponto, u8)>) -> bool {
        self.pedido = Some(Pedido {
            tipo,
            canais: canais.to_vec(),
            ponto: escuta.map(|(ponto, _)| ponto),
            aceito: false,
            largou: false,
            apagou: None,
            maior: 0,
        });
        let Some((ponto, janela)) = escuta else { return self.ordem(d, q::ENSINAR, &[bits(canais)]) };
        let contraem = if tipo == Lendo::Escuta { bits(canais) } else { 0 };
        let [a, b] = (ponto.gatilho as u16).to_le_bytes();
        self.ordem(d, q::ESCUTAR, &[contraem, ponto.canal as u8, a, b, janela])
    }
    /// Uma LEITURA. O fim é a mudança do número, com o leitor parado: as repetidas não contam de novo, nem as da leitura anterior.
    fn leu(&mut self, d: &mut dyn Dono, x: Leitura) {
        let antes = self.numero.replace(x.numero);
        (self.leitura, self.lida) = (Some(x), self.chegou);
        let Some(p) = self.pedido.as_mut().filter(|p| p.aceito) else { return };
        if x.fase != 0 {
            p.maior = x.canais.iter().filter_map(|k| k.nivel).fold(p.maior, i32::max);
        } else if antes != Some(x.numero) {
            self.acabou(d, Some(x));
        }
    }
    /// Sem leitura: ela se perdeu, e só se sabe que acabou.
    fn acabou(&mut self, d: &mut dyn Dono, x: Option<Leitura>) {
        let Some(p) = self.pedido.take() else { return };
        if p.tipo == Lendo::Escuta && x.is_some_and(|x| x.fim == CONTRAIU) {
            self.comecou(&p.canais);
        }
        if x.is_some() || !p.largou {
            d.acabou(&p, x.as_ref());
        }
    }
    /// Estes canais começaram a contrair: um segundo clique, antes do próximo ESTADO, não sai, nem uma escuta de outro canal.
    fn comecou(&mut self, canais: &[usize]) {
        self.mexeu = true;
        if let Some(mut e) = self.estado {
            for c in canais {
                let falta = &mut e.canais[c - 1].falta_s;
                *falta = (*falta).max(1);
            }
            self.poe(Some(e));
        }
    }

    // ---- ritmo ----

    /// Chamar a cada 50 ms ou menos.
    pub fn tique(&mut self, d: &mut dyn Dono) {
        let t = d.agora();
        if self.sem_noticia(t) {
            if self.sai(d) {
                d.avisa(DEMOROU, false);
            }
            self.estado = None;
        }
        if self.parada.is_some() {
            if t - self.parou_em >= PARAR_S {
                self.manda_parar(d);
            }
            if self.modo == Modo::Comando && t - self.ouvido >= SESSAO_S {
                self.caiu(d);
            }
            if self.modo != Modo::Comando {
                self.olha(d, t);
            }
            return;
        }
        match self.modo {
            Modo::Comando => return self.no_comando(d, t),
            Modo::Chamando if t - self.desde >= CHAMA_S => {
                self.fecha();
                d.avisa(
                    "A placa não entregou o comando a este PC. Clique em Comandar para tentar de novo.",
                    false,
                );
            }
            Modo::Chamando if t - self.ola >= OLA_S => {
                let sorteado = d.sorteia(8);
                let dados = [&self.pc[..], &sorteado].concat();
                (self.ola, self.sorteado, self.proposta) = (t, Some(sorteado), None);
                self.envia(d, &q::linha(&q::monta(self.chave.as_ref(), b'A', q::OLA, 0, &dados)));
            }
            Modo::Chamando | Modo::Olhando => {}
        }
        self.olha(d, t);
    }
    fn no_comando(&mut self, d: &mut dyn Dono, t: f64) {
        if t - self.ouvido >= SESSAO_S {
            return self.caiu(d);
        }
        if self.pendentes.iter().any(|p| t - p.quando >= RESPOSTA_S) {
            self.para(d);
            return d.avisa("A placa não respondeu a uma ordem. Mandei parar.", true);
        }
        if t - self.vivo >= VIVO_S {
            self.vivo = t;
            self.manda(d, q::VIVO, &[]);
        }
        if let Some(p) = &self.pedido
            && let Some(apagou) = p.apagou
            && t - apagou >= if p.largou { ESTADO_S } else { RESULTADO_S }
        {
            self.acabou(d, None);
        }
        // com dois canais subindo, um passo de cada
        let ultimo = self.vez;
        for i in 1..=3 {
            self.segue(d, (ultimo + i) % 3 + 1, false);
        }
    }
    fn olha(&mut self, d: &mut dyn Dono, t: f64) {
        if t - self.olhou >= OLHA_S {
            self.olhou = t;
            self.envia(d, &q::linha(&q::monta(None, b'A', q::OLHAR, 0, &[])));
        }
    }

    fn envia(&mut self, d: &mut dyn Dono, b: &[u8]) {
        if let Envio::Caiu { acabou } = d.envia(b) {
            self.cabo_caiu(d, acabou);
        }
    }
    /// A porta deu erro, e já está fechada. `acabou`: havia uma sequência rodando, e ela acabou por isso.
    pub fn cabo_caiu(&mut self, d: &mut dyn Dono, acabou: bool) {
        if acabou {
            self.para(d);
        }
        self.fecha();
        self.estado = None;
    }
    fn manda(&mut self, d: &mut dyn Dono, tipo: u8, dados: &[u8]) -> u32 {
        self.conta += 1;
        let conta = self.conta;
        // uma corrente cita o ESTADO que está na tela: por ele a placa sabe se a pessoa já viu que a carga soltou
        let citada = if tipo == q::CORRENTE { self.do_estado } else { self.citada };
        let dados = [&citada.to_le_bytes(), dados].concat();
        self.envia(d, &q::linha(&q::monta(self.sessao.as_ref(), b'A', tipo, conta, &dados)));
        conta
    }
    /// Uma ordem de um clique.
    fn ordem(&mut self, d: &mut dyn Dono, tipo: u8, dados: &[u8]) -> bool {
        self.ordem_de(d, tipo, dados, false, false)
    }
    fn ordem_de(&mut self, d: &mut dyn Dono, tipo: u8, dados: &[u8], da_barra: bool, desce: bool) -> bool {
        let conta = self.manda(d, tipo, dados);
        // a porta caiu ao enviar
        if self.modo != Modo::Comando {
            return false;
        }
        let (quando, fase) = (d.agora(), self.estado.map(|e| e.fase));
        self.pendentes.push(Pendente { conta, tipo, quando, fase, dados: dados.to_vec(), da_barra, desce });
        true
    }
    fn manda_parar(&mut self, d: &mut dyn Dono) {
        self.parou_em = d.agora();
        let conta = match self.sessao {
            Some(_) => &mut self.conta,
            None => &mut self.solta,
        };
        *conta += 1;
        let conta = *conta;
        self.paradas.insert(conta);
        let quadro = q::monta(self.sessao.as_ref(), b'A', q::PARAR, conta, &[]);
        // o fim de linha antes: o que tiver ficado pela metade no cabo não estraga esta
        self.envia(d, &[b"\n", &q::linha(&quadro)[..]].concat());
    }
    /// Volta a só olhar, sem mandar nada.
    pub fn fecha(&mut self) {
        (self.modo, self.sessao, self.proposta, self.sorteado) = (Modo::Olhando, None, None, None);
        self.pendentes.clear();
        self.toque.clear();
        (self.pedido, self.leitura) = (None, None);
        self.esquece_todos();
    }
    fn caiu(&mut self, d: &mut dyn Dono) {
        self.fecha();
        self.estado = None;
        d.avisa(
            "A placa parou de responder. Ela para sozinha em até 1,5 s sem ouvir este PC; se houver dúvida, aperte o botão de parada da placa.",
            true,
        );
    }

    // ---- o que chega ----

    /// Chamar em toda volta, mesmo sem bytes: é aqui que se percebe que o PC dormiu ou travou.
    pub fn recebe(&mut self, d: &mut dyn Dono, b: &[u8]) {
        let t = d.agora();
        let parado = t - self.tocou;
        (self.chegou, self.tocou) = (self.tocou, t);
        if parado >= DORMIU_S {
            // o que está na fila é de antes: não mostra
            return self.acordou(d, parado);
        }
        for x in self.leitor.recebe(b) {
            self.quadro(d, &x);
        }
    }
    fn acordou(&mut self, d: &mut dyn Dono, parado: f64) {
        self.leitor.limpa();
        (self.estado, self.ouvido, self.visto) = (None, NUNCA, NUNCA);
        if self.modo == Modo::Chamando {
            d.avisa(
                "Este computador ficou parado e desistiu de pedir o comando. Clique em Comandar de novo.",
                false,
            );
        }
        if self.modo == Modo::Comando {
            // a sessão ainda pode estar aberta; depois disso a placa já parou por silêncio
            if parado < SESSAO_S {
                self.para(d);
            }
            d.avisa(
                "Este computador ficou parado e largou o comando. Se houver dúvida, aperte o botão de parada da placa.",
                true,
            );
        }
        self.fecha();
    }
    fn quadro(&mut self, d: &mut dyn Dono, x: &Quadro) {
        let chamando = self.modo == Modo::Chamando;
        match (x.tipo, x.dados.as_slice()) {
            // só para mostrar: nunca confirma uma parada
            (q::AVISO, dados) if x.sem_assinatura() && dados.len() == ESTADO_N + 9 => {
                let (estado, resto) = dados.split_at(ESTADO_N);
                self.placa = resto[1..].try_into().ok().filter(|placa| *placa != [0; 8]);
                if self.modo != Modo::Comando {
                    (self.ouvido, self.visto, self.quem) = (self.chegou, self.chegou, resto[0]);
                    self.novo(d, le_estado(estado));
                }
            }
            (q::RESPOSTA, dados) if x.sem_assinatura() && x.conta == 0 => self.resposta(d, dados, true),
            (q::RECUSA, &[porque]) if chamando && (porque == 1 || self.chave.is_some_and(|c| x.vale(&c))) => {
                self.recusa = Some(porque);
            }
            (q::DESAFIO, dados) if chamando && dados.len() == 24 => self.desafio(d, x),
            (q::RESPOSTA | q::ESTADO | q::LEITURA, _) => self.da_sessao(d, x),
            _ => {}
        }
    }
    /// Um desafio por OLÁ. Quem responde certo abre a sessão.
    fn desafio(&mut self, d: &mut dyn Dono, x: &Quadro) {
        let (Some(chave), Some(id), Some(sorteado)) = (self.chave, self.id, &self.sorteado) else { return };
        if !x.vale(&chave) || x.dados[16..] != sorteado[..] || x.dados[..8] != id {
            return;
        }
        let proposta = q::cmac(&chave, &[b"S", &self.pc[..], sorteado, &x.dados[8..16]].concat());
        (self.proposta, self.sorteado) = (Some(proposta), None);
        self.envia(d, &q::linha(&q::monta(Some(&proposta), b'A', q::CONFIRMA, 1, &[])));
    }
    fn da_sessao(&mut self, d: &mut dyn Dono, x: &Quadro) {
        let Some(sessao) = self.sessao else { return self.abre_sessao(d, x) };
        if x.conta <= self.da_placa || !x.vale(&sessao) {
            return;
        }
        (self.da_placa, self.ouvido) = (x.conta, self.chegou);
        if x.tipo == q::LEITURA {
            // prova que a placa está viva, e mais nada: não renova o ESTADO da tela, e nenhuma ordem a cita
            if let Some(leitura) = le_leitura(&x.dados) {
                self.leu(d, leitura);
            }
            return;
        }
        self.citada = x.conta;
        if x.tipo == q::ESTADO {
            (self.visto, self.do_estado) = (self.chegou, x.conta);
            if self.armar == 1 {
                self.armar = 2;
            }
            self.novo(d, le_estado(&x.dados));
        } else {
            self.resposta(d, &x.dados, false);
        }
        self.contrai(d);
    }
    fn abre_sessao(&mut self, d: &mut dyn Dono, x: &Quadro) {
        let Some(proposta) = self.proposta else { return };
        let aceita = x.tipo == q::RESPOSTA && x.dados.len() == 10 && x.dados[..2] == [q::CONFIRMA, 0];
        if !aceita || !x.vale(&proposta) {
            return;
        }
        (self.sessao, self.proposta, self.modo, self.quem) = (Some(proposta), None, Modo::Comando, 2);
        self.recusa = None;
        (self.conta, self.da_placa, self.citada, self.do_estado) = (1, x.conta, x.conta, x.conta);
        (self.ouvido, self.vivo, self.numero) = (self.chegou, NUNCA, None);
        self.placa = self.id;
        d.avisa("Este PC está no comando.", false);
    }

    /// Todo ESTADO novo passa por aqui: `velho` compara qual deles está na mão.
    fn poe(&mut self, e: Option<Estado>) {
        self.estado = e;
        self.versao += 1;
    }
    /// Mostra esta corrente sem esperar o próximo ESTADO.
    fn mostra(&mut self, i: usize, valor: i32) {
        if let Some(mut e) = self.estado {
            e.canais[i].pedida = valor;
            self.poe(Some(e));
        }
    }
    fn novo(&mut self, d: &mut dyn Dono, e: Option<Estado>) {
        let antes = self.estado;
        self.poe(e);
        self.mexeu = false;
        match (&mut self.pedido, e.filter(|e| matches!(e.fase, fase::ARMADA | fase::LIGADA))) {
            // parou, falhou ou acabou o tempo: é o ESTADO que conta
            (pedido, None) => *pedido = None,
            // a LEITURA que diz como acabou pode vir logo atrás
            (Some(p), Some(e)) if p.aceito => {
                p.apagou = if e.lendo { None } else { p.apagou.or(Some(self.chegou)) };
            }
            _ => {}
        }
        for canal in 1..=3 {
            let i = canal - 1;
            let agora = e.filter(Estado::em_sessao).map(|e| e.canais[i]);
            let tinha = antes.map(|e| e.canais[i]);
            let soltou = agora.is_some_and(|k| k.solto) && !tinha.is_some_and(|k| k.solto);
            if agora.is_none() || soltou {
                self.esquece(canal);
            } else if self.quer_subir(canal) && (self.para_baixo[i] || !self.pode_escolher(canal)) {
                self.acaba_subida(canal);
            }
            // o limite chegou nesta pegada, mesmo com a corrente já no ponto. `pega` desfaz
            let limitou = agora.is_some_and(|k| k.saturado) && tinha.is_some_and(|k| !k.saturado);
            if limitou && self.modo == Modo::Comando {
                self.limite(d, i);
            }
            self.disse[i] = false;
        }
        let Some(e) = e else { return };
        // há falha que aparece com a placa parada
        let falhou = e.fase == fase::FALHA && antes.is_none_or(|a| a.fase != fase::FALHA);
        let parou = antes.is_some_and(|a| a.energizada()) && !e.energizada();
        if falhou || parou {
            let comeco = if falhou { "FALHA." } else { "Parou." };
            let (motivo, o_que_fazer) =
                (textos::motivo(e.motivo, e.canal, e.leitor), textos::o_que_fazer(e.motivo, e.leitor));
            d.avisa(&format!("{comeco} {motivo} {o_que_fazer}"), falhou || e.motivo == 7);
        }
    }

    fn resposta(&mut self, d: &mut dyn Dono, dados: &[u8], solta: bool) {
        let Ok(&[tipo, r, c0, c1, c2, c3, x0, x1, x2, x3]) = <&[u8; 10]>::try_from(dados) else { return };
        let (conta, extra) = (u32::from_le_bytes([c0, c1, c2, c3]), u32::from_le_bytes([x0, x1, x2, x3]));
        if tipo == q::PARAR {
            if self.parada.is_some() && r == 0 && self.paradas.contains(&conta) {
                self.parada = None;
                self.antes = self.estado.map(|_| self.versao);
                self.vivo = NUNCA;
                d.avisa("A placa confirmou a parada.", false);
            }
            return;
        }
        // VIVO recusado: o problema aparece pelo silêncio
        let achou = self.pendentes.iter().position(|p| !solta && p.conta == conta && p.tipo == tipo);
        let Some(p) = achou.map(|n| self.pendentes.remove(n)) else { return };
        if let Some((i, valor)) = p.corrente() {
            return self.resposta_da_corrente(d, &p, i, valor, r, extra);
        }
        // recusada ou não: quem diz como ficou é o próximo ESTADO
        self.respondeu = Some(self.versao);
        self.mexeu |= matches!(tipo, q::INICIAR | q::DISPARAR);
        let abria = tipo == q::ESCUTAR || tipo == q::ENSINAR && p.dados != [0];
        if r > 1 {
            // repetida no cabo: a primeira via já valeu, e a resposta dela se perdeu. Se a placa está lendo, quem diz é o ESTADO
            if let Some(pedido) = self.pedido.as_mut().filter(|_| abria && r == 13) {
                pedido.aceito = true;
                return;
            }
            if abria {
                self.pedido = None;
            }
            return self.recusou(d, &p, r, extra);
        }
        match tipo {
            q::PROGRAMA => {
                let resumo = q::crc16(&self.dados_do_programa);
                if extra == u32::from(resumo) {
                    // é o mesmo clique, e a fase que conta é a dele
                    if self.ordem(d, q::ARMAR, &resumo.to_le_bytes())
                        && let Some(armar) = self.pendentes.last_mut()
                    {
                        armar.fase = p.fase;
                    }
                } else {
                    d.avisa(textos::NAO_CONFERE, false);
                    d.recusada(Recusada { resultado: 6, campo: 0, fase: p.fase });
                }
            }
            q::ARMAR => self.armar = 1,
            q::DISPARAR => {
                let contraem: Vec<usize> = (1..=3).filter(|c| p.dados[0] >> (c - 1) & 1 != 0).collect();
                self.comecou(&contraem);
            }
            _ => {
                if let Some(pedido) = self.pedido.as_mut().filter(|_| abria) {
                    pedido.aceito = true;
                }
            }
        }
    }
    fn resposta_da_corrente(
        &mut self,
        d: &mut dyn Dono,
        p: &Pendente,
        i: usize,
        valor: i32,
        r: u8,
        extra: u32,
    ) {
        let canal = i + 1;
        // o canal já estava no limite de tensão quando a ordem chegou, com a corrente que a placa baixou sozinha. Um "+" recusado por ser grande demais é isso também
        let limite = matches!(r, 0 | 1 | 10 | 15) && extra & 1 != 0;
        if limite && self.estado.is_some_and(|e| !e.canais[i].saturado) {
            // o ESTADO ainda não contou
            self.limite(d, i);
        }
        if r <= 1 {
            // aceita: não espera o próximo ESTADO para mostrar
            self.mostra(i, valor);
            // e a placa já apagou o aviso de carga solta: se ele voltar, é notícia nova, mesmo que o ESTADO do meio se perca
            if valor > 0
                && let Some(e) = &mut self.estado
            {
                e.canais[i].solto = false;
            }
            // a mão já tinha voltado para cima
            if self.estado.is_some() && self.so_desce[i] && self.quer_subir(canal) {
                self.acaba_subida(canal);
            }
            if extra & 3 != 0 && d.avisou(i, extra) {
                self.para(d);
            }
            return;
        }
        // acabou a contração ou faltou tensão com a ordem a caminho
        if p.da_barra && matches!(r, 10 | 15 | 18) {
            return self.nao_subiu(d, canal, valor, r == 18);
        }
        let acabou_a_sessao = matches!(r, 2 | 4);
        if acabou_a_sessao {
            self.esquece(canal);
        } else {
            self.desiste(d, canal);
        }
        if r == 2 && extra & 2 != 0 {
            // a carga soltou antes de este PC saber, e a placa não religou: o próximo ESTADO conta
            if d.avisou(i, extra) {
                self.para(d);
            }
            return;
        }
        // com a ordem a caminho: o ESTADO já conta
        if p.da_barra && acabou_a_sessao {
            return;
        }
        if limite {
            // o registro já tem a linha dele
            self.negada(d, p.tipo, r);
            return;
        }
        // quem baixou não errou, a placa é que já tinha menos. Numa sequência a frase sai, para dizer por que ela acabou
        if r == 18 && p.desce && !self.negada(d, p.tipo, r) {
            return;
        }
        self.recusou(d, p, r, extra);
    }
    fn recusou(&mut self, d: &mut dyn Dono, p: &Pendente, r: u8, extra: u32) {
        let mut texto = textos::resultado(r)
            .map_or_else(|| format!("A placa respondeu {r}, que este programa não conhece."), str::to_string);
        let [campo, canal, ..] = extra.to_le_bytes();
        if p.tipo == q::PROGRAMA && r == 3 {
            texto += &format!(" {}", textos::campo(campo));
            if canal < 3 {
                texto += &format!(", canal {}", canal + 1);
            }
        }
        self.negada(d, p.tipo, r);
        d.avisa(&texto, false);
        d.recusada(Recusada { resultado: r, campo, fase: p.fase });
    }
    /// Verdadeiro: havia uma sequência, e ela acabou por isto.
    fn negada(&mut self, d: &mut dyn Dono, tipo: u8, r: u8) -> bool {
        let acabou = d.negada(tipo, r);
        if acabou {
            self.para(d);
        }
        acabou
    }
}
