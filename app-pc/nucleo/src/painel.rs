//! O que a janela faz, sem janela: guarda o que a pessoa escolheu, conversa com a ligação e diz o que aparece.
//!
//! A tela só desenha a `Vista` e devolve cada coisa que a pessoa faz como um `Gesto`. Um erro aqui dentro é contido: o painel manda parar uma vez, se cala e mostra o defeito.

mod cabo;
mod ensaio;
mod mostra;
mod musculo;
mod passo;

use crate::fichas::Escolhido;
use crate::ligacao::{Dono, Lendo, Ligacao, Modo, PASSO, Recusada, fase};
use crate::perfis::{self, Ponto};
use crate::porta::Fonte;
use crate::relogio::{self, Calendario};
use crate::sequencia::Sequencia;
use crate::textos::MEXER_NA_CARGA;
use cabo::Cabo;
use ensaio::{Ensaio, le_arquivo, so_o_nome};
use musculo::Musculo;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::rc::Rc;

/// quanto dura uma confirmação marcada e não usada
pub const VALE_S: f64 = 60.0;
/// maior arquivo de chave ou de sequência, em bytes
pub const ARQUIVO_MAX: u64 = 65536;

// ---- o que a pessoa faz ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Campo {
    Frequencia,
    Fase,
    Intervalo,
    Duracao,
    Ligado,
    Repouso,
    Subida,
    Descida,
    /// quando o canal começa; de 1 a 3
    Inicio(usize),
}

impl Campo {
    /// Os de `programas::CAMPOS`, na ordem de lá.
    pub const VALORES: [Campo; 8] = [
        Campo::Frequencia,
        Campo::Fase,
        Campo::Intervalo,
        Campo::Duracao,
        Campo::Ligado,
        Campo::Repouso,
        Campo::Subida,
        Campo::Descida,
    ];
    /// Lugar em `programas::CAMPOS`. O começo de um canal não está lá, e vem depois.
    pub const fn lugar(self) -> usize {
        match self {
            Campo::Frequencia => 0,
            Campo::Fase => 1,
            Campo::Intervalo => 2,
            Campo::Duracao => 3,
            Campo::Ligado => 4,
            Campo::Repouso => 5,
            Campo::Subida => 6,
            Campo::Descida => 7,
            Campo::Inicio(canal) => 7 + canal,
        }
    }
}

/// As confirmações antes de Testar e de Armar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Caixa {
    Vazias,
    Carga,
    Garra,
}

/// Os botões de contrair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Toque {
    /// lugar do botão, de 0 a 2
    Movimento(usize),
    Todos,
    Soltar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ajuste {
    Zerar,
    Menos,
    Mais,
}

/// Uma escolha que se abre a pedido da pessoa. Só sem energia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dialogo {
    Chave,
    Sequencia,
    Programas,
}

/// Uma coisa que a pessoa, ou o Windows, fez. Canais de 1 a 3; movimentos de 0 a 2.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Gesto {
    Parar,
    /// A tecla. `repetida`: o Windows está repetindo um aperto que continua embaixo.
    Esc {
        repetida: bool,
    },
    /// Abrir a lista de portas relê as que existem.
    ListaPortas,
    /// Lugar na lista; 0 é "Escolha a porta".
    EscolhePorta(usize),
    AbreOuFecha,
    /// Os três botões que abrem uma escolha. O da sequência também tira a que está posta.
    Pede(Dialogo),
    /// O arquivo que a pessoa escolheu, ou nada, se desistiu.
    Arquivo(Option<PathBuf>),
    /// O Windows não abriu a escolha de arquivo.
    NaoAbriu,
    /// O programa que ela levou da lista, ou nada.
    Estudo(Option<Escolhido>),
    Comanda,
    Testa,
    Arma,
    Inicia,
    Reconhece,
    Marca(Caixa, bool),
    Digita(Campo, String),
    Inclui(usize, bool),
    PorToque(bool),
    Corrente(usize, Ajuste),
    /// A mão pegou a barra. Devolve se pode.
    Pega(usize),
    /// Centésimos de mA. Devolve se a barra ainda está na mão.
    Leva(usize, i32),
    Larga(usize),
    Desiste(usize),
    Contrai(Toque),
    /// A janela veio para a frente ou saiu dela. Ao sair, mandar este antes de soltar a barra, e soltá-la sem gesto nenhum.
    Frente(bool),
    // só na placa T3
    PeloEsforco(bool),
    /// segundos para o esforço
    Tempo(u8),
    /// Lugar na lista; 0 é nenhum.
    EscolhePerfil(usize),
    NovoPerfil,
    NomePerfil(String),
    GuardaPerfil,
    DesistePerfil,
    ApagaPerfil,
    Aprende(usize),
    Prova(usize),
    Facilita(usize),
    Dificulta(usize),
    /// Pediram para fechar a janela. `veto`: dá para esperar a parada ser confirmada (o Windows desligando não espera).
    Fecha {
        veto: bool,
    },
}

/// O que a janela tem de fazer depois de um gesto ou de um tique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Efeito {
    /// O teclado vai para o PARAR TUDO.
    FocoNoParar,
    /// O teclado vai para o nome do perfil novo.
    FocoNoNome,
    Som,
    Abre(Dialogo),
    /// Apareceu energia: a escolha aberta se fecha.
    FechaDialogo,
    /// A janela pode sumir.
    Some,
}

// ---- o que se vê ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Cor {
    #[default]
    Tinta,
    Clara,
    Verde,
    Ambar,
    Vermelho,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum CorDoParar {
    #[default]
    Cinza,
    Vermelho,
    Escuro,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Dito {
    pub texto: String,
    pub cor: Cor,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Botao {
    pub texto: String,
    pub liga: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Marca {
    pub sim: bool,
    pub liga: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Escrito {
    pub texto: String,
    pub liga: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Lista {
    pub itens: Vec<String>,
    pub escolhido: usize,
    pub liga: bool,
}

/// A barra de corrente. Sem valores: não se sabe, e ela não mostra nenhum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Barra {
    pub pode: bool,
    pub pedida: Option<i32>,
    pub agora: Option<i32>,
    pub ponto: Option<i32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct VistaCanal {
    pub valor: String,
    pub aviso: Dito,
    pub barra: Barra,
    pub zera: bool,
    pub menos: bool,
    pub mais: bool,
}

/// Um botão de contrair. Escondido, guarda o lugar.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BotaoToque {
    pub texto: String,
    pub liga: bool,
    pub mostra: bool,
}

/// O sinal do músculo, todos na mesma medida. Sem nível: barra vazia.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct VistaSinal {
    pub nivel: Option<f64>,
    pub ponto: Option<f64>,
    pub teto: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct VistaMovimento {
    pub mostra: bool,
    pub nome: Dito,
    pub aprende: Botao,
    pub prova: Botao,
    pub facil: Botao,
    pub dificil: Botao,
    /// o canal lido e o ponto
    pub de: String,
    pub quando: Dito,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct VistaLeitor {
    pub esforco: Marca,
    /// na ordem de `perfis::JANELAS`
    pub tempos: [Marca; 4],
    pub ordem: Dito,
    pub sinal: VistaSinal,
    pub t_sinal: String,
    pub recado: Dito,
    pub perfis: Lista,
    pub b_novo: Botao,
    pub b_apaga: Botao,
    /// a linha do nome está no lugar da linha do perfil
    pub nomeando: bool,
    pub nome: Escrito,
    pub b_guarda: Botao,
    pub b_desiste: Botao,
    pub movimentos: [VistaMovimento; 3],
}

/// O que as mãos da pessoa fazem agora na placa, e não na tela. Canais de 1 a 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NaPlaca {
    /// segurar PAREAR
    Pareia,
    /// o botão de parada, no teste
    ApertaESolta,
    Aperta,
    Solta,
    /// quais canais ficam com carga
    Carga([bool; 3]),
    Forca(usize),
    Relaxa,
}

/// Tudo o que a tela mostra, menos o registro.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Vista {
    pub titulo: String,
    /// com energia, a janela fica por cima das outras
    pub por_cima: bool,
    pub parar: String,
    pub cor_do_parar: CorDoParar,
    pub nota: String,
    pub fase: Dito,
    pub sobre: String,

    pub portas: Lista,
    pub b_porta: Botao,
    pub t_chave: String,
    pub b_chave: Botao,
    pub t_quem: String,
    pub b_comanda: Botao,
    pub t_recusa: String,

    pub t_ensaio: String,
    pub b_programa: Botao,
    /// na ordem de `programas::CAMPOS`
    pub campos: [Escrito; 8],
    pub inclui: [Marca; 3],
    pub inicio: [Escrito; 3],
    /// Os que faltam ou não servem, para a tela marcar.
    #[serde(skip)] // como `passo`
    pub pede: Vec<Campo>,
    pub toque: Marca,
    pub t_sequencia: String,
    pub b_sequencia: Botao,

    pub vazias: Marca,
    pub b_testa: Botao,
    pub carga: Marca,
    pub garra: Marca,
    pub b_arma: Botao,
    pub b_inicia: Botao,
    pub b_reconhece: Botao,
    /// o que falta para o próximo botão acender, ou o que fazer agora
    pub t_dica: String,
    /// O controle do próximo passo, que a tela destaca: um botão, ou a lista das portas. Está sempre aceso.
    #[serde(skip)] // os testes comparam a vista com gravações que não têm este campo
    pub passo: Option<Gesto>,
    /// O próximo passo, quando ele é na placa. Só a janela da placa simulada usa.
    #[serde(skip)]
    pub placa: Option<NaPlaca>,

    pub canais: [VistaCanal; 3],
    pub t_toque: String,
    pub b_toque: [BotaoToque; 3],
    pub b_todos: Botao,
    pub b_solta: Botao,
    /// duas linhas
    pub t_numeros: String,

    /// só com a placa T3
    pub leitor: Option<VistaLeitor>,
}

// ---- o painel ----

/// O que o painel usa do mundo. Nos testes, tudo isto é de mentira.
pub struct Meios {
    pub fonte: Box<dyn Fonte>,
    /// segundos, sempre para a frente
    pub agora: Rc<dyn Fn() -> f64>,
    pub sorteia: Box<dyn FnMut(usize) -> Vec<u8>>,
    pub calendario: Box<dyn Calendario>,
    /// onde fica o arquivo de perfis
    pub pasta: PathBuf,
}

impl Meios {
    /// O relógio, o acaso e o calendário deste computador.
    pub fn deste_pc(fonte: Box<dyn Fonte>, pasta: PathBuf) -> Meios {
        let sorteia = |n| {
            let mut b = vec![0; n];
            getrandom::fill(&mut b).expect("o Windows não deu números ao acaso");
            b
        };
        Meios {
            fonte,
            agora: Rc::new(relogio::passou),
            sorteia: Box::new(sorteia),
            calendario: Box::new(relogio::DoWindows),
            pasta,
        }
    }
}

pub struct Painel {
    pub l: Ligacao,
    cabo: Cabo,
    fonte: Box<dyn Fonte>,
    /// as que existiam quando a lista foi lida
    portas: Vec<String>,
    /// lugar na lista da tela; 0 é nenhuma
    i_porta: usize,
    nome_da_chave: String,
    ensaio: Ensaio,
    musculo: Musculo,
    titulo: String,
    /// hora em que cada confirmação foi marcada, na ordem de `Caixa`
    marcada: [Option<f64>; 3],
    /// hora em que a placa disse que o botão de parada estava apertado, enquanto ele está
    apertada_desde: Option<f64>,
    /// no passo 4 do teste de partida, ele já foi apertado
    apertou: bool,
    /// vale até a pessoa fazer outra coisa, ou a placa mudar de fase
    recusada: Option<Recusada>,
    /// os da placa simulada, se é ela que está do outro lado
    resistores: Option<Rc<Cell<[bool; 3]>>>,
    /// esta janela está na frente
    ativa: bool,
    /// a tecla está embaixo, e este aperto já foi tratado
    esc: bool,
    dialogo: Option<Dialogo>,
    /// espera a parada ser confirmada para fechar
    fechando: bool,
    fechada: bool,
    defeito: bool,
    vista: Vista,
}

const MEXEU: &str = "a pessoa mexeu na corrente";

impl Painel {
    /// `titulo`: o da janela, com "T2" no nome da placa.
    pub fn novo(meios: Meios, titulo: &str) -> Painel {
        let Meios { fonte, agora, sorteia, calendario, pasta } = meios;
        let mut cabo = Cabo {
            porta: None,
            agora,
            sorteia,
            calendario,
            registro: vec![],
            efeitos: vec![],
            seq: None,
            acabadas: vec![],
            recusada: None,
        };
        let mut painel = Painel {
            l: Ligacao::nova(&mut cabo),
            cabo,
            fonte,
            portas: vec![],
            i_porta: 0,
            nome_da_chave: "Sem chave: dá para olhar e parar.".into(),
            ensaio: Ensaio::default(),
            musculo: Musculo::novo(pasta),
            titulo: titulo.into(),
            marcada: [None; 3],
            apertada_desde: None,
            apertou: false,
            recusada: None,
            resistores: None,
            ativa: true,
            esc: false,
            dialogo: None,
            fechando: false,
            fechada: false,
            defeito: false,
            vista: Vista::default(),
        };
        painel.lista_portas();
        painel.mostra();
        painel
    }

    pub fn vista(&self) -> &Vista {
        &self.vista
    }
    /// As linhas do registro, com a hora.
    pub fn registro(&self) -> &[String] {
        &self.cabo.registro
    }
    /// O que a janela ainda tem de fazer, na ordem.
    pub fn efeitos(&mut self) -> Vec<Efeito> {
        std::mem::take(&mut self.cabo.efeitos)
    }
    /// Qual campo do ensaio tem o teclado: o que a pessoa está escrevendo não se preenche sozinho.
    pub fn escrevendo(&mut self, campo: Option<Campo>) {
        self.ensaio.escrevendo = campo;
    }
    /// Há, ou pode haver, energia nas saídas.
    pub fn energia(&self) -> bool {
        self.cabo.porta.is_some() && self.l.estado.map_or(self.no_comando(), |e| e.energizada())
    }
    fn em_sessao(&self) -> bool {
        self.cabo.porta.is_some() && self.l.estado.map_or(self.no_comando(), |e| e.em_sessao())
    }
    pub fn defeito(&self) -> bool {
        self.defeito
    }
    /// A escolha aberta agora.
    pub fn dialogo(&self) -> Option<Dialogo> {
        self.dialogo
    }
    /// O programa que a lista deve mostrar ao abrir.
    pub fn estudo(&self) -> Option<&str> {
        self.ensaio.estudo.as_ref().map(|e| e.codigo.as_str())
    }

    fn no_comando(&self) -> bool {
        self.l.modo == Modo::Comando
    }
    /// Nada ligado, e nada que possa ligar: dá para mexer no ensaio e abrir uma escolha, que cobre a janela. Com o celular no comando, não.
    fn parado(&self) -> bool {
        !self.energia()
            && self.cabo.seq.is_none()
            && !self.l.esperando()
            && self.l.parada.is_none()
            && (self.cabo.porta.is_none() || self.l.quem != 1)
    }
    fn pronta(&self) -> bool {
        let solta = self.l.estado.is_some_and(|e| !e.parada_apertada && e.espera_s == 0);
        self.l.pode(self.cabo.agora(), fase::PARADA) && self.cabo.seq.is_none() && solta
    }
    fn pode_armar(&self) -> bool {
        self.pronta() && self.l.estado.is_some_and(|e| e.testada)
    }
    /// Em sessão por toque, com este PC no comando.
    fn por_toque(&self) -> bool {
        self.no_comando()
            && self.l.parada.is_none()
            && !self.l.velho()
            && self.l.estado.is_some_and(|e| e.por_toque && e.fase == fase::LIGADA)
    }

    fn avisa(&mut self, texto: &str, grave: bool) {
        self.cabo.avisa(texto, grave);
    }
    fn efeito(&mut self, efeito: Efeito) {
        self.cabo.efeitos.push(efeito);
    }

    // ---- o que a pessoa faz ----

    /// Verdadeiro, a não ser em `Pega`, `Leva` e `Fecha`, que respondem se pode.
    pub fn faz(&mut self, gesto: Gesto) -> bool {
        let mut pode = false;
        self.protege(|p| pode = p.trata(gesto));
        pode || self.fechada
    }
    /// Um defeito aqui dentro não derruba a janela: manda parar e se cala.
    fn protege(&mut self, faz: impl FnOnce(&mut Painel)) {
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| faz(self))) {
            self.quebrou(&texto_do_erro(&*e));
        }
    }

    /// Um controle apagado não faz nada. PARAR TUDO, o Esc e fechar valem sempre. A barra só deixa pegar a alça acesa; daí em diante quem responde é a ligação.
    fn aceso(&self, gesto: &Gesto) -> bool {
        let v = &self.vista;
        let do_leitor = |liga: &dyn Fn(&VistaLeitor) -> bool| v.leitor.as_ref().is_some_and(liga);
        match *gesto {
            Gesto::Parar
            | Gesto::Esc { .. }
            | Gesto::Arquivo(_)
            | Gesto::NaoAbriu
            | Gesto::Estudo(_)
            | Gesto::Pega(_)
            | Gesto::Leva(..)
            | Gesto::Larga(_)
            | Gesto::Desiste(_)
            | Gesto::Frente(_)
            | Gesto::Fecha { .. } => true,
            Gesto::ListaPortas | Gesto::EscolhePorta(_) => v.portas.liga,
            Gesto::AbreOuFecha => v.b_porta.liga,
            Gesto::Pede(Dialogo::Chave) => v.b_chave.liga,
            Gesto::Pede(Dialogo::Sequencia) => v.b_sequencia.liga,
            Gesto::Pede(Dialogo::Programas) => v.b_programa.liga,
            Gesto::Comanda => v.b_comanda.liga,
            Gesto::Testa => v.b_testa.liga,
            Gesto::Arma => v.b_arma.liga,
            Gesto::Inicia => v.b_inicia.liga,
            Gesto::Reconhece => v.b_reconhece.liga,
            Gesto::Marca(Caixa::Vazias, _) => v.vazias.liga,
            Gesto::Marca(Caixa::Carga, _) => v.carga.liga,
            Gesto::Marca(Caixa::Garra, _) => v.garra.liga,
            Gesto::Digita(Campo::Inicio(canal), _) => v.inicio[canal - 1].liga,
            Gesto::Digita(campo, _) => v.campos[campo.lugar()].liga,
            Gesto::Inclui(canal, _) => v.inclui[canal - 1].liga,
            Gesto::PorToque(_) => v.toque.liga,
            Gesto::Corrente(canal, Ajuste::Zerar) => v.canais[canal - 1].zera,
            Gesto::Corrente(canal, Ajuste::Menos) => v.canais[canal - 1].menos,
            Gesto::Corrente(canal, Ajuste::Mais) => v.canais[canal - 1].mais,
            Gesto::Contrai(Toque::Movimento(i)) => v.b_toque[i].liga,
            Gesto::Contrai(Toque::Todos) => v.b_todos.liga,
            Gesto::Contrai(Toque::Soltar) => v.b_solta.liga,
            Gesto::PeloEsforco(_) => do_leitor(&|x| x.esforco.liga),
            Gesto::Tempo(s) => do_leitor(&|x| perfis::JANELAS.contains(&s) && x.tempos[0].liga),
            Gesto::EscolhePerfil(_) => do_leitor(&|x| x.perfis.liga),
            Gesto::NovoPerfil => do_leitor(&|x| x.b_novo.liga),
            Gesto::NomePerfil(_) => do_leitor(&|x| x.nome.liga),
            Gesto::GuardaPerfil => do_leitor(&|x| x.b_guarda.liga),
            Gesto::DesistePerfil => do_leitor(&|x| x.b_desiste.liga),
            Gesto::ApagaPerfil => do_leitor(&|x| x.b_apaga.liga),
            Gesto::Aprende(i) => do_leitor(&|x| x.movimentos[i].aprende.liga),
            Gesto::Prova(i) => do_leitor(&|x| x.movimentos[i].prova.liga),
            Gesto::Facilita(i) => do_leitor(&|x| x.movimentos[i].facil.liga),
            Gesto::Dificulta(i) => do_leitor(&|x| x.movimentos[i].dificil.liga),
        }
    }

    fn trata(&mut self, gesto: Gesto) -> bool {
        if !self.aceso(&gesto) {
            return true;
        }
        if !matches!(gesto, Gesto::Frente(_)) {
            self.recusada = None;
        }
        let mut pode = true;
        match gesto {
            Gesto::Parar => self.para(),
            Gesto::Esc { repetida } => {
                // repetição de um aperto já tratado, como o que fechou uma escolha. Com energia, todo Esc para
                if !(repetida && self.esc) || self.energia() {
                    self.esc = true;
                    self.para();
                }
            }
            Gesto::ListaPortas => self.lista_portas(),
            Gesto::EscolhePorta(i) => self.i_porta = i.min(self.portas.len()),
            Gesto::AbreOuFecha => self.abre_ou_fecha(),
            Gesto::Pede(Dialogo::Sequencia) if self.ensaio.arquivo.is_some() => self.ensaio.arquivo = None,
            Gesto::Pede(qual) => {
                self.dialogo = Some(qual);
                self.efeito(Efeito::Abre(qual));
            }
            Gesto::Arquivo(caminho) => self.escolheu_arquivo(caminho),
            Gesto::NaoAbriu => {
                if self.volta_da_escolha().is_some() {
                    self.avisa("Não consegui abrir a escolha de arquivo. Tente de novo.", true);
                }
            }
            Gesto::Estudo(escolhido) => self.escolheu_estudo(escolhido),
            Gesto::Comanda if self.l.modo == Modo::Olhando => {
                self.l.comanda(&mut self.cabo);
            }
            Gesto::Comanda => self.l.solta(&mut self.cabo),
            Gesto::Testa => {
                self.l.testa(&mut self.cabo);
                self.marcada = [None; 3];
            }
            Gesto::Arma => self.arma(),
            Gesto::Inicia => {
                self.musculo.recado.clear();
                self.l.inicia(&mut self.cabo);
            }
            Gesto::Reconhece => {
                self.l.reconhece(&mut self.cabo);
            }
            Gesto::Marca(caixa, sim) => self.marcada[caixa as usize] = sim.then(|| self.cabo.agora()),
            Gesto::Digita(campo, texto) => self.ensaio.digita(campo, texto),
            Gesto::Inclui(canal, sim) => self.ensaio.inclui[canal - 1] = sim,
            Gesto::PorToque(sim) => self.ensaio.toque = sim,
            Gesto::Corrente(canal, ajuste) => {
                self.encerra(MEXEU);
                let quanto = match ajuste {
                    Ajuste::Zerar => None,
                    Ajuste::Menos => Some(-PASSO),
                    Ajuste::Mais => Some(PASSO),
                };
                self.l.passo(&mut self.cabo, canal, quanto);
                if ajuste == Ajuste::Mais {
                    // cada subida é um clique: Enter preso não sobe sozinho, e o próximo para tudo
                    self.efeito(Efeito::FocoNoParar);
                }
            }
            Gesto::Pega(canal) => {
                self.encerra(MEXEU);
                // arrastando, Enter e Espaço também param
                self.efeito(Efeito::FocoNoParar);
                pode = self.l.pega(canal);
            }
            Gesto::Leva(canal, valor) => pode = self.l.leva(&mut self.cabo, canal, valor),
            Gesto::Larga(canal) => self.l.larga(canal),
            Gesto::Desiste(canal) => self.l.desiste(&mut self.cabo, canal),
            Gesto::Contrai(Toque::Movimento(i)) => self.contrai(&self.canais_de(i)),
            Gesto::Contrai(Toque::Todos) => self.contrai(&self.l.canais.clone()),
            Gesto::Contrai(Toque::Soltar) => {
                self.encerra("a pessoa mandou soltar");
                self.l.toca(&mut self.cabo, &[]);
            }
            Gesto::Frente(sim) => self.frente(sim),
            Gesto::PeloEsforco(sim) => self.muda_modo(sim),
            Gesto::Tempo(segundos) => self.muda_janela(segundos),
            Gesto::EscolhePerfil(i) => self.escolhe_perfil(i),
            Gesto::NovoPerfil => self.nomeia(true),
            Gesto::NomePerfil(nome) => self.musculo.nome = nome,
            Gesto::GuardaPerfil => self.cria_perfil(),
            Gesto::DesistePerfil => self.nomeia(false),
            Gesto::ApagaPerfil => self.apaga_perfil(),
            Gesto::Aprende(i) => self.le(i, Lendo::Aprende),
            Gesto::Prova(i) => self.le(i, Lendo::Prova),
            Gesto::Facilita(i) => self.ajusta(i, Ponto::facil),
            Gesto::Dificulta(i) => self.ajusta(i, Ponto::dificil),
            Gesto::Fecha { veto } => pode = self.fecha(veto),
        }
        self.trata_acabadas();
        self.mostra();
        pode
    }

    fn para(&mut self) {
        self.encerra("parada pedida");
        if self.musculo.tem {
            self.nomeia(false);
        }
        if self.cabo.porta.is_some() {
            // com defeito ou sem, a janela tem de poder fechar depois disto
            self.protege(|p| p.l.para(&mut p.cabo));
        }
    }
    /// Acaba a sequência que está rodando, e com ela tudo para.
    fn encerra(&mut self, porque: &str) {
        if self.cabo.seq.as_mut().is_some_and(|seq| seq.acaba(porque)) {
            self.l.para(&mut self.cabo);
        }
    }

    /// Nenhuma porta vem escolhida: ela pode ser de outro aparelho, e abrir já escreve nela.
    fn lista_portas(&mut self) {
        let antes = self.i_porta.checked_sub(1).and_then(|i| self.portas.get(i)).cloned();
        self.portas = self.fonte.portas();
        self.i_porta = self.portas.iter().position(|p| Some(p) == antes.as_ref()).map_or(0, |i| i + 1);
    }
    fn abre_ou_fecha(&mut self) {
        if self.cabo.porta.take().is_some() {
            // só com o comando já largado: o botão apaga com ele
            self.l.solta(&mut self.cabo);
            (self.l.parada, self.l.estado) = (None, None);
            return;
        }
        let Some(nome) = self.i_porta.checked_sub(1).and_then(|i| self.portas.get(i)) else {
            return self.avisa(
                "Escolha na lista a porta do adaptador USB (sinais de 3,3 V). Para saber qual é: olhe a lista sem ele, ligue o adaptador e clique na lista de novo.",
                false,
            );
        };
        match self.fonte.abre(nome) {
            Ok(porta) => {
                let dito = format!("Porta {nome} aberta. Confira se é a do cabo da J5.");
                self.cabo.porta = Some(porta);
                self.avisa(&dito, false);
            }
            Err(e) => self.avisa(&e, true),
        }
    }

    /// Uma escolha fechou. Devolve qual era, se o que a pessoa escolheu nela ainda vale: só com a placa sem energia.
    fn volta_da_escolha(&mut self) -> Option<Dialogo> {
        let qual = self.dialogo.take()?;
        if self.energia() || self.defeito {
            return None;
        }
        // o Esc que fechou a escolha ainda está embaixo: só vale de novo depois de solto
        self.esc = true;
        Some(qual)
    }
    fn escolheu_arquivo(&mut self, caminho: Option<PathBuf>) {
        let (Some(qual), Some(caminho)) = (self.volta_da_escolha(), caminho) else { return };
        let nome = so_o_nome(&caminho);
        let deu = match (le_arquivo(&caminho), qual) {
            (Err(e), _) => Err(format!("Não consegui ler {nome}: {e}")),
            (Ok(texto), Dialogo::Chave) => self.usa_chave(&texto, &nome).map(|_| {
                "Chave lida. Ela fica só na memória deste programa, até fechar a janela.".to_string()
            }),
            (Ok(texto), _) => self.ensaio.poe_sequencia(&caminho, texto).map_err(|e| format!("{nome}: {e}")),
        };
        match deu {
            Ok(dito) => self.avisa(&dito, false),
            Err(e) => self.avisa(&e, true),
        }
    }
    fn escolheu_estudo(&mut self, escolhido: Option<Escolhido>) {
        let (Some(_), Some(escolhido)) = (self.volta_da_escolha(), escolhido) else { return };
        if let Some(dito) = self.ensaio.poe_programa(&escolhido) {
            self.avisa(&dito, false);
        }
    }
    /// A chave da placa, com o nome que aparece na tela.
    pub fn usa_chave(&mut self, texto: &str, nome: &str) -> Result<(), String> {
        self.l.usa_chave(&mut self.cabo, texto)?;
        self.nome_da_chave = nome.into();
        Ok(())
    }

    fn arma(&mut self) {
        // vale uma vez: cada Armar pede de novo
        self.marcada = [None; 3];
        self.musculo.recado.clear();
        let p = match self.confere_sequencia().and_then(|_| self.ensaio.programa()) {
            Ok(p) => p,
            Err(e) => return self.avisa(&e, true),
        };
        if !self.l.arma(&mut self.cabo, &p) {
            return;
        }
        let canais: Vec<String> = p.canais.iter().map(usize::to_string).collect();
        let toque = if p.toque { ", por toque" } else { "" };
        let passos = self.ensaio.arquivo.as_ref().map(|a| a.passos.clone());
        let fim = if passos.is_some() { ", com a sequência." } else { "." };
        self.avisa(
            &format!(
                "Armar: {} Hz, fase de {} µs, {} s, canais {}{toque}{fim}",
                p.frequencia,
                p.fase,
                p.duracao,
                canais.join(", ")
            ),
            false,
        );
        self.cabo.seq = passos.map(|passos| Sequencia::nova(&self.l, self.cabo.agora(), passos));
    }
    /// Só roda o que está na tela. Se o arquivo mudou no disco, mostra os valores novos e não arma: a pessoa confere e confirma de novo.
    fn confere_sequencia(&mut self) -> Result<(), String> {
        let Some(a) = &self.ensaio.arquivo else { return Ok(()) };
        let (caminho, nome) = (a.caminho.clone(), so_o_nome(&a.caminho));
        let texto = le_arquivo(&caminho).map_err(|e| format!("Não armei: não consegui reler {nome}: {e}"))?;
        if texto == a.texto {
            return Ok(());
        }
        let novos = self.ensaio.poe_sequencia(&caminho, texto);
        let dito = novos.map_err(|e| format!("Não armei: {nome} mudou e agora tem um erro. {e}"))?;
        self.avisa(&dito, false);
        Err(format!(
            "Não armei: {nome} mudou depois de aberto. Os valores novos já estão na tela: confira, confirme de novo e clique outra vez."
        ))
    }

    /// Só com esta janela na frente o Esc vale: atrás de outra, a barra sai da mão e nada que ela escolheu continua subindo. Uma sequência continua: quem mede olha o osciloscópio, que pode estar noutra janela, e com energia esta fica por cima.
    fn frente(&mut self, sim: bool) {
        self.ativa = sim;
        if sim || self.defeito {
            return;
        }
        let subia = self.l.subindo();
        let esperava = self.l.sai(&mut self.cabo);
        if subia {
            self.avisa("A corrente parou de subir: esta janela saiu da frente.", false);
        }
        if esperava {
            self.avisa("A contração não saiu: esta janela saiu da frente.", false);
        }
    }

    fn fecha(&mut self, veto: bool) -> bool {
        // parada sem confirmação: talvez o celular esteja com pulsos
        let manda = self.cabo.porta.is_some() && (self.no_comando() || self.l.parada.is_some());
        // só depois da conta: o PARAR dela pode ser o que descobre que o cabo caiu
        self.encerra("a janela foi fechada");
        if manda || self.defeito {
            self.para();
        }
        // espera a confirmação; sem ela, não fecha
        self.fechando = manda && veto && !self.defeito && !self.l.parada_atrasada(self.cabo.agora());
        if !self.fechando {
            self.some();
        }
        !self.fechando
    }
    /// Fechar vale sempre, mesmo que gravar os perfis dê errado.
    fn some(&mut self) {
        (self.fechando, self.fechada) = (false, true);
        self.cabo.porta = None;
        if let Some(p) = self.musculo.perfis.as_mut().filter(|p| p.falta) {
            let _ = catch_unwind(AssertUnwindSafe(|| p.grava(false)));
        }
    }

    // ---- ritmo ----

    /// Uma volta, a cada 20 ms: lê o cabo, segue a ligação e a sequência, e refaz a vista. `esc`: a tecla está embaixo com esta janela na frente.
    pub fn tique(&mut self, esc: bool) {
        if self.defeito || self.fechada {
            return;
        }
        self.protege(|p| p.volta(esc));
    }
    fn volta(&mut self, esc: bool) {
        match self.cabo.porta.as_mut().map(|porta| porta.le()) {
            Some(Ok(b)) => self.l.recebe(&mut self.cabo, &b),
            Some(Err(e)) => {
                let acabou = self.cabo.caiu(&e);
                self.l.cabo_caiu(&mut self.cabo, acabou);
            }
            None => {}
        }
        if self.cabo.porta.is_some() {
            self.l.tique(&mut self.cabo);
        }
        self.trata_acabadas();
        // o Esc também com o menu do sistema aberto, a janela em movimento ou o mouse preso: nesses casos a tecla não chega como gesto
        if esc && !self.esc {
            self.para();
        }
        self.esc = esc;
        if self.dialogo.is_some() && self.energia() {
            // a escolha cobre o PARAR TUDO
            self.efeito(Efeito::FechaDialogo);
        }
        if let Some(mut seq) = self.cabo.seq.take() {
            seq.tique(&mut self.l, &mut self.cabo);
            if seq.fim.is_some() {
                let texto = seq.texto(self.cabo.agora());
                self.avisa(&format!("{texto} {MEXER_NA_CARGA}"), false);
            } else {
                self.cabo.seq = Some(seq);
            }
        }
        if !self.em_sessao() && self.musculo.perfis.as_ref().is_some_and(|p| p.falta) {
            // o que mudou em sessão
            self.grava(|p, _| p.grava(false));
        }
        self.mostra();

        if self.fechando && self.l.parada.is_none() {
            self.some();
            self.efeito(Efeito::Some);
        } else if self.fechando && (self.cabo.porta.is_none() || self.l.parada_atrasada(self.cabo.agora())) {
            self.fechando = false;
            self.avisa(
                "Não fechei: a parada não foi confirmada. Aperte o botão de parada da placa. Depois feche de novo.",
                true,
            );
        }
    }

    /// Defeito deste programa. Manda parar uma vez e se cala: se era este PC no comando, a placa também para sozinha em até 1,5 s.
    pub fn quebrou(&mut self, texto: &str) {
        if std::mem::replace(&mut self.defeito, true) {
            return;
        }
        if self.cabo.porta.is_some() {
            let _ = catch_unwind(AssertUnwindSafe(|| self.l.para(&mut self.cabo)));
        }
        self.cabo.efeitos.extend([Efeito::FocoNoParar, Efeito::Som]);
        self.cabo.registro.push(
            "DEFEITO NESTE PROGRAMA. Aperte o botão de parada da placa, feche esta janela e abra de novo."
                .into(),
        );
        self.cabo.registro.extend(texto.lines().map(str::to_string));
        self.mostra_defeito();
    }
}

/// O que um pânico disse.
pub fn texto_do_erro(e: &(dyn Any + Send)) -> String {
    let texto = e.downcast_ref::<String>().map(String::as_str).or_else(|| e.downcast_ref::<&str>().copied());
    texto.unwrap_or("erro sem descrição").into()
}
