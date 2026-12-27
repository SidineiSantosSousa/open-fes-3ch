//! A banca dos testes: o programa real da placa (T2 ou T3) do outro lado de um cabo de mentira, com o tempo dela como relógio.
//!
//! `Cabo` é tudo o que fica fora do programa: a placa, o cabo, a hora, o calendário e a porta serial.
//! `Banca` põe uma `Ligacao` na ponta dele, com um `Anotador` no papel de dono.
//! Para o painel: `let cabo = Cabo::novo(false)`, `Painel::novo(cabo.meios(pasta.caminho()), ..)` e, a cada volta, `cabo.passa(20)` e `painel.tique(..)`.

// cada arquivo de testes usa uma parte da banca
#![allow(dead_code)]

use nucleo::ligacao::{
    Canal, Dono, ESTADO_N, Envio, Estado, Leitura, Lendo, Ligacao, Modo, Pedido, Programa,
};
use nucleo::painel::Meios;
use nucleo::perfis::Ponto;
use nucleo::porta::{Fonte, Porta};
use nucleo::quadro::{self as q, Chave, Leitor, Quadro};
use nucleo::relogio::{Calendario, Hora};
use nucleo::sequencia::Sequencia;
use nucleo::viva::Viva;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::File;
use std::os::windows::fs::OpenOptionsExt;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

// ---- sorteio, pastas e arquivos do projeto ----

/// Números sorteados de semente fixa: o mesmo teste dá sempre no mesmo.
#[derive(Clone)]
pub struct Sorteio(u64);

impl Sorteio {
    pub fn novo(semente: u64) -> Sorteio {
        Sorteio(semente)
    }
    pub fn numero(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ self.0 >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ z >> 31
    }
    /// De 0 até antes de `n`.
    pub fn ate(&mut self, n: usize) -> usize {
        (self.numero() % n as u64) as usize
    }
    /// De 0 até antes de 1.
    pub fn fracao(&mut self) -> f64 {
        (self.numero() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn escolhe<T: Clone>(&mut self, xs: &[T]) -> T {
        xs[self.ate(xs.len())].clone()
    }
    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.numero() as u8).collect()
    }
}

/// Uma pasta só deste teste, que some no fim dele. Nunca a da pessoa.
pub struct Pasta(PathBuf);

impl Pasta {
    pub fn nova() -> Pasta {
        static VEZ: AtomicU32 = AtomicU32::new(0);
        let vez = VEZ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("testes-fes-{}-{vez}", std::process::id()));
        std::fs::create_dir_all(&p).expect("uma pasta para o teste");
        Pasta(p)
    }
    pub fn caminho(&self) -> &Path {
        &self.0
    }
    /// Grava um arquivo nela e devolve onde ele ficou.
    pub fn escreve(&self, nome: &str, conteudo: impl AsRef<[u8]>) -> PathBuf {
        let c = self.0.join(nome);
        std::fs::write(&c, conteudo).expect("a pasta do teste aceita arquivos");
        c
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Outro programa com o arquivo aberto só para ele, até isto ser largado.
pub fn segura(caminho: &Path) -> File {
    File::options().read(true).share_mode(0).open(caminho).expect("ninguém mais segura o arquivo")
}

/// Um arquivo do projeto, como `firmware/t3/nucleo/falhas.h`, para comparar com o programa da placa. Sem ele o teste falha e diz o que falta.
#[track_caller]
pub fn do_projeto(caminho: &str) -> String {
    let aqui = std::env::current_dir().expect("a pasta de onde o teste roda");
    let Some(achado) = aqui.ancestors().map(|p| p.join(caminho)).find(|p| p.is_file()) else {
        panic!(
            "Falta {caminho}: este teste compara com a pasta do projeto, e ela não está em volta de app-pc."
        );
    };
    std::fs::read_to_string(&achado).unwrap_or_else(|e| panic!("Não li {caminho}: {e}"))
}

/// Os nomes com este prefixo e o número de cada um, num arquivo do programa da placa: "M_ECO = 26", "T_DESAFIO = 0x81".
pub fn constantes(texto: &str, prefixo: &str) -> BTreeMap<String, i64> {
    let de_nome = |c: char| c.is_alphanumeric() || c == '_';
    let par = |(i, sinal): (usize, &str)| {
        let nome = texto[..i].rsplit(|c| !de_nome(c)).next()?;
        let valor = texto[i + sinal.len()..].split(|c| !de_nome(c)).next()?;
        let valor = match valor.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).ok()?,
            None => valor.parse().ok()?,
        };
        nome.starts_with(prefixo).then(|| (nome.to_string(), valor))
    };
    texto.match_indices(" = ").filter_map(par).collect()
}

// ---- o calendário ----

/// O fuso da banca, três horas atrás do tempo universal, seja qual for o deste computador.
const FUSO_S: i64 = -3 * 3600;

/// Segundos desde 1970 desta data, no fuso da banca.
pub fn quando(ano: i64, mes: i64, dia: i64, hora: i64, minuto: i64) -> i64 {
    // o ano começa em março: assim o dia a mais do bissexto fica no fim
    let (a, m) = if mes > 2 { (ano, mes - 3) } else { (ano - 1, mes + 9) };
    let bissextos = a.div_euclid(4) - a.div_euclid(100) + a.div_euclid(400);
    let dias = 365 * a + bissextos + (153 * m + 2) / 5 + dia - 719_469;
    dias * 86400 + hora * 3600 + minuto * 60 - FUSO_S
}

/// A data deste instante no fuso da banca.
pub fn hora_local(instante: i64) -> Hora {
    let t = instante + FUSO_S;
    let (dias, s) = (t.div_euclid(86400), t.rem_euclid(86400));
    let d = dias + 719_468;
    let seculos = d.div_euclid(146_097);
    let d = d.rem_euclid(146_097);
    let ano = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let dia = d - (365 * ano + ano / 4 - ano / 100);
    let mes = (5 * dia + 2) / 153;
    let mes_do_ano = if mes < 10 { mes + 3 } else { mes - 9 };
    Hora {
        ano: (ano + 400 * seculos + i64::from(mes_do_ano <= 2)) as i32,
        mes: mes_do_ano as u8,
        dia: (dia - (153 * mes + 2) / 5 + 1) as u8,
        hora: (s / 3600) as u8,
        minuto: (s / 60 % 60) as u8,
        segundo: (s % 60) as u8,
    }
}

/// O calendário da banca: começa ao meio-dia de 25/12/2026 e anda com o tempo da placa.
pub struct Folhinha(pub Rc<Cabo>);

impl Calendario for Folhinha {
    fn agora(&self) -> i64 {
        quando(2026, 12, 25, 12, 0) + self.0.ms() as i64 / 1000 + self.0.adiante_s.get()
    }
    fn local(&self, instante: i64) -> Hora {
        hora_local(instante)
    }
}

// ---- o cabo ----

/// O que a porta faz em vez de funcionar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Defeito {
    #[default]
    Nenhum,
    /// devolve erro, como um cabo que saiu
    Erro,
    /// quebra o programa por dentro
    Panico,
}

/// Uma mensagem que passou pelo cabo.
#[derive(Clone, Debug)]
pub struct Passou {
    pub ms: u64,
    pub quadro: Quadro,
}

/// O que acontece no caminho com uma mensagem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rumo {
    Passa,
    Some,
    /// chega duas vezes
    Repete,
    /// chega com estes dados no lugar dos dela, assinada como estava
    Vira(Vec<u8>),
}

type Filtro = Box<dyn FnMut(&Quadro) -> Rumo>;

/// Todos os tipos de mensagem da placa: com `perde`, o PC fica surdo.
pub const TUDO: &[u8] = &[q::DESAFIO, q::RECUSA, q::RESPOSTA, q::ESTADO, q::AVISO, q::LEITURA];

pub struct Cabo {
    placa: RefCell<Viva>,
    /// nada passa, em nenhum sentido
    pub corta: Cell<bool>,
    /// quanto o cabo demora do PC para a placa, em ms
    pub ida: Cell<u64>,
    /// quanto o cabo demora da placa para o PC, em ms
    pub volta: Cell<u64>,
    pub ao_escrever: Cell<Defeito>,
    pub ao_ler: Cell<Defeito>,
    /// a frase do erro ao abrir a porta; nada: ela abre
    pub nao_abre: RefCell<Option<String>>,
    /// as portas que o Windows conhece
    pub portas: RefCell<Vec<String>>,
    /// as que o programa já abriu, na ordem
    pub abertas: RefCell<Vec<String>>,
    /// há uma porta aberta agora
    pub aberta: Cell<bool>,
    /// segundos somados à data, para ver um ponto de outro dia
    pub adiante_s: Cell<i64>,
    indo: RefCell<VecDeque<(u64, Vec<u8>)>>,
    vindo: RefCell<VecDeque<(u64, Vec<u8>)>>,
    /// o começo de uma linha que ainda não acabou de chegar
    meia: RefCell<Vec<u8>>,
    na_ida: RefCell<Filtro>,
    na_volta: RefCell<Filtro>,
    no_lugar_do_vivo: RefCell<Option<(u8, Vec<u8>)>>,
    mandou: RefCell<Vec<Passou>>,
    chegou: RefCell<Vec<Passou>>,
    /// ordens do PC sem resposta
    sem_resposta: RefCell<Vec<Quadro>>,
    /// o contador da última mensagem de sessão que chegou ao PC
    da_placa: Cell<u32>,
    ruins: Cell<u32>,
}

impl Cabo {
    /// Liga uma placa simulada, T2 ou T3, com a porta "COM7".
    #[track_caller]
    pub fn novo(t3: bool) -> Rc<Cabo> {
        let placa = Viva::nova(t3).unwrap_or_else(|e| panic!("{e}"));
        Rc::new(Cabo {
            placa: RefCell::new(placa),
            corta: Cell::default(),
            ida: Cell::default(),
            volta: Cell::default(),
            ao_escrever: Cell::default(),
            ao_ler: Cell::default(),
            nao_abre: RefCell::default(),
            portas: RefCell::new(vec!["COM3".into(), "COM7".into()]),
            abertas: RefCell::default(),
            aberta: Cell::default(),
            adiante_s: Cell::default(),
            indo: RefCell::default(),
            vindo: RefCell::default(),
            meia: RefCell::default(),
            na_ida: RefCell::new(Box::new(|_| Rumo::Passa)),
            na_volta: RefCell::new(Box::new(|_| Rumo::Passa)),
            no_lugar_do_vivo: RefCell::default(),
            mandou: RefCell::default(),
            chegou: RefCell::default(),
            sem_resposta: RefCell::default(),
            da_placa: Cell::default(),
            ruins: Cell::default(),
        })
    }

    /// O que o painel usa do mundo, com esta placa do outro lado. `pasta`: onde ficam os perfis.
    pub fn meios(self: &Rc<Self>, pasta: &Path) -> Meios {
        let (hora, mut sorteio) = (self.clone(), Sorteio::novo(1));
        Meios {
            fonte: Box::new(Tomada(self.clone())),
            agora: Rc::new(move || hora.agora()),
            sorteia: Box::new(move |n| sorteio.bytes(n)),
            calendario: Box::new(Folhinha(self.clone())),
            pasta: pasta.to_path_buf(),
        }
    }

    // ---- o tempo ----

    /// O tempo da placa, em milissegundos.
    pub fn ms(&self) -> u64 {
        self.placa.borrow().ms
    }
    /// O mesmo tempo em segundos, como o programa conta.
    pub fn agora(&self) -> f64 {
        self.ms() as f64 / 1000.0
    }
    /// Passa o tempo na placa e no cabo. O que ela mandou espera em `le`.
    pub fn passa(&self, ms: u64) {
        let b = self.placa.borrow_mut().anda(ms);
        self.vindo.borrow_mut().push_back((self.ms() + self.volta.get(), b));
        self.entrega();
    }

    // ---- a placa ----

    /// Tira esta placa do cabo e põe outra, T2 ou T3, recém-ligada, sem a porta fechar. O tempo continua de onde estava.
    #[track_caller]
    pub fn troca_placa(&self, t3: bool) {
        let mut outra = Viva::nova(t3).unwrap_or_else(|e| panic!("{e}"));
        outra.anda(self.ms());
        *self.placa.borrow_mut() = outra;
    }

    /// Mexe na placa simulada: "parear 1", "parada 0", "ohms 1 470", "forca 1 120"...
    pub fn diz(&self, linhas: &[&str]) {
        self.placa.borrow_mut().diz(linhas);
    }
    /// Um campo da linha "estado" da placa, como texto.
    pub fn e(&self, nome: &str) -> String {
        self.placa.borrow().e.get(nome).cloned().unwrap_or_default()
    }
    /// Um campo com um número por canal: "alvo", "avisos", "pulsos", "entregue".
    #[track_caller]
    pub fn por_canal(&self, nome: &str) -> [i64; 3] {
        let v: Vec<i64> = self.e(nome).split(',').filter_map(|n| n.parse().ok()).collect();
        v.try_into().unwrap_or_else(|v| panic!("{nome} não tem um número por canal: {v:?}"))
    }
    /// A corrente que a placa guarda para o canal, de 1 a 3, em centésimos de mA.
    pub fn alvo(&self, canal: usize) -> i32 {
        (self.por_canal("alvo")[canal - 1] / 10) as i32
    }
    /// Os avisos do canal na placa: 1 saturado, 2 solto, 4 contraindo.
    pub fn bits(&self, canal: usize) -> i64 {
        self.por_canal("avisos")[canal - 1]
    }
    pub fn pulsos(&self) -> [i64; 3] {
        self.por_canal("pulsos")
    }
    /// O texto da chave desta placa.
    pub fn chave(&self) -> String {
        self.placa.borrow_mut().chave()
    }
    /// A linha "programa": o que está gravado na placa.
    pub fn programa(&self) -> String {
        self.placa.borrow_mut().programa()
    }
    /// Só na T3: o que a placa sabe do músculo. Em "canal1" a "canal3": nível, rede, parada, qualidade, repouso, esforço e ponto.
    pub fn leitura(&self) -> HashMap<String, Vec<i64>> {
        self.placa.borrow_mut().leitura()
    }
    /// Só na T3: um número dela, como "fase", "fim" ou "pico".
    pub fn leitor(&self, nome: &str) -> i64 {
        self.leitura()[nome][0]
    }
    /// Bytes crus na entrada da placa, sem passar pelo atraso nem pelo registro.
    pub fn ruido(&self, b: &[u8]) {
        self.placa.borrow_mut().pc(b);
    }

    // ---- o que passa ----

    /// Vê cada mensagem do PC e escolhe o que chega à placa.
    pub fn filtra_ida(&self, f: impl FnMut(&Quadro) -> Rumo + 'static) {
        *self.na_ida.borrow_mut() = Box::new(f);
    }
    /// Vê cada mensagem da placa e escolhe o que chega ao PC.
    pub fn filtra_volta(&self, f: impl FnMut(&Quadro) -> Rumo + 'static) {
        *self.na_volta.borrow_mut() = Box::new(f);
    }
    /// As mensagens da placa destes tipos se perdem. Sem nenhum tipo, tudo volta a chegar.
    pub fn perde(&self, tipos: &'static [u8]) {
        self.filtra_volta(move |x| if tipos.contains(&x.tipo) { Rumo::Some } else { Rumo::Passa });
    }
    /// As ordens do PC destes tipos se perdem. Sem nenhum tipo, tudo volta a chegar.
    pub fn perde_ordens(&self, tipos: &'static [u8]) {
        self.filtra_ida(move |x| if tipos.contains(&x.tipo) { Rumo::Some } else { Rumo::Passa });
    }
    /// Todo ESTADO, e o de todo AVISO, chega ao PC com esta mentira. `perde(&[])` acaba com ela.
    pub fn mente(&self, mentira: impl Fn(&mut [u8]) + 'static) {
        self.filtra_volta(move |x| match x.tipo {
            q::ESTADO | q::AVISO => {
                let mut dados = x.dados.clone();
                mentira(&mut dados);
                Rumo::Vira(dados)
            }
            _ => Rumo::Passa,
        });
    }
    /// O próximo sinal de vida vira esta ordem no caminho, com a assinatura certa: a placa a recebe, e o programa não sabe dela.
    pub fn no_lugar_do_vivo(&self, tipo: u8, dados: &[u8]) {
        *self.no_lugar_do_vivo.borrow_mut() = Some((tipo, dados.to_vec()));
    }

    /// O que o PC mandou, na ordem.
    pub fn mandou(&self) -> Vec<Passou> {
        self.mandou.borrow().clone()
    }
    /// Quantas mensagens o PC já mandou: serve de marca para `tipos` e `vezes`.
    pub fn quantas(&self) -> usize {
        self.mandou.borrow().len()
    }
    /// Os tipos do que o PC mandou, a partir desta marca.
    pub fn tipos(&self, desde: usize) -> Vec<u8> {
        self.mandou.borrow()[desde..].iter().map(|x| x.quadro.tipo).collect()
    }
    /// Quantas mensagens deste tipo o PC mandou, a partir desta marca.
    pub fn vezes(&self, tipo: u8, desde: usize) -> usize {
        self.mandou.borrow()[desde..].iter().filter(|x| x.quadro.tipo == tipo).count()
    }
    /// O contador da última mensagem deste tipo que o PC mandou.
    #[track_caller]
    pub fn conta_de(&self, tipo: u8) -> u32 {
        let mandou = self.mandou.borrow();
        let x = mandou.iter().rfind(|x| x.quadro.tipo == tipo);
        x.unwrap_or_else(|| panic!("o PC não mandou nenhuma mensagem de tipo {tipo}")).quadro.conta
    }
    /// O que chegou inteiro ao PC, na ordem.
    pub fn chegou(&self) -> Vec<Passou> {
        self.chegou.borrow().clone()
    }
    /// Quantas mensagens deste tipo já chegaram ao PC.
    pub fn chegaram(&self, tipo: u8) -> usize {
        self.chegou.borrow().iter().filter(|x| x.quadro.tipo == tipo).count()
    }
    /// A última mensagem deste tipo que chegou ao PC.
    pub fn ultima(&self, tipo: u8) -> Option<Passou> {
        self.chegou.borrow().iter().rfind(|x| x.quadro.tipo == tipo).cloned()
    }
    /// Linhas que chegaram ao PC sem ser uma mensagem inteira.
    pub fn ruins(&self) -> u32 {
        self.ruins.get()
    }
    /// O contador da última mensagem de sessão que chegou ao PC.
    pub fn da_placa(&self) -> u32 {
        self.da_placa.get()
    }
    /// As ordens do PC que ainda não tiveram resposta, da mais velha para a mais nova. Uma parada esquece as anteriores.
    pub fn a_caminho(&self) -> Vec<Quadro> {
        self.sem_resposta.borrow().clone()
    }

    /// A chave que fica na placa e no texto da pessoa.
    fn da_fabrica(&self) -> Chave {
        q::le_chave(&self.chave()).expect("a chave da placa simulada").1
    }
    /// A chave da sessão aberta, achada como a placa acha: pelo OLÁ e pelo DESAFIO que passaram.
    #[track_caller]
    pub fn sessao(&self) -> Chave {
        let desafio = self.ultima(q::DESAFIO).expect("a placa não mandou um DESAFIO").quadro.dados;
        let mandou = self.mandou.borrow();
        let responde = |x: &&Passou| x.quadro.tipo == q::OLA && x.quadro.dados[8..] == desafio[16..];
        let ola = &mandou.iter().rfind(responde).expect("o DESAFIO responde a um OLÁ deste PC").quadro.dados;
        q::cmac(&self.da_fabrica(), &[b"S", &ola[..], &desafio[8..16]].concat())
    }

    /// As vias que chegam do outro lado, uma linha cada.
    fn vias(&self, rumo: Rumo, bytes: &[u8], quadro: &Quadro, sentido: u8) -> Vec<Vec<u8>> {
        match rumo {
            Rumo::Passa => vec![bytes.to_vec()],
            Rumo::Some => vec![],
            Rumo::Repete => vec![bytes.to_vec(); 2],
            Rumo::Vira(dados) => {
                let chave = match quadro.tipo {
                    _ if quadro.sem_assinatura() => None,
                    q::OLA | q::DESAFIO | q::RECUSA => Some(self.da_fabrica()),
                    _ => Some(self.sessao()),
                };
                vec![q::linha(&q::monta(chave.as_ref(), sentido, quadro.tipo, quadro.conta, &dados))]
            }
        }
    }

    fn entrega(&self) {
        let agora = self.ms();
        while let Some((_, b)) = self.indo.borrow_mut().pop_front_if(|(quando, _)| *quando <= agora) {
            self.placa.borrow_mut().pc(&b);
        }
    }

    /// Anota uma linha que chega ao PC, se for uma mensagem.
    fn anota(&self, bytes: &[u8]) {
        let Some(quadro) = Leitor::default().recebe(bytes).pop() else {
            return;
        };
        if quadro.tipo == q::RESPOSTA && quadro.dados.len() == 10 {
            self.sem_resposta.borrow_mut().retain(|x| x.conta.to_le_bytes() != quadro.dados[2..6]);
        }
        match quadro.tipo {
            // sessão nova, contadores do começo
            q::RESPOSTA if quadro.dados.first() == Some(&q::CONFIRMA) => self.da_placa.set(quadro.conta),
            q::RESPOSTA | q::ESTADO | q::LEITURA => self.da_placa.update(|n| n.max(quadro.conta)),
            _ => {}
        }
        self.chegou.borrow_mut().push(Passou { ms: self.ms(), quadro });
    }

    /// O que chegou ao PC até agora.
    pub fn le(&self) -> Vec<u8> {
        let agora = self.ms();
        let mut meia = self.meia.borrow_mut();
        while let Some((_, b)) = self.vindo.borrow_mut().pop_front_if(|(quando, _)| *quando <= agora) {
            meia.extend(b);
        }
        if self.corta.get() {
            meia.clear();
            return vec![];
        }
        let inteiras = meia.iter().rposition(|&c| c == b'\n').map_or(0, |i| i + 1);
        let inteiras: Vec<u8> = meia.drain(..inteiras).collect();
        drop(meia);
        let mut saiu = vec![];
        for linha in inteiras.split_inclusive(|&c| c == b'\n') {
            let mut leitor = Leitor::default();
            let vias = match leitor.recebe(linha).pop() {
                Some(quadro) => {
                    let rumo = (self.na_volta.borrow_mut())(&quadro);
                    self.vias(rumo, linha, &quadro, b'D')
                }
                None => vec![linha.to_vec()],
            };
            self.ruins.update(|n| n + leitor.ruins);
            for via in vias {
                self.anota(&via);
                saiu.extend(via);
            }
        }
        saiu
    }

    /// O PC manda. Cada chamada leva uma mensagem inteira, e só uma.
    #[track_caller]
    pub fn escreve(&self, b: &[u8]) -> Result<(), String> {
        match self.ao_escrever.get() {
            Defeito::Nenhum => {}
            Defeito::Erro => return Err("A porta não aceitou os dados.".into()),
            Defeito::Panico => panic!("a porta quebrou ao escrever, porque o teste mandou"),
        }
        let quadros = Leitor::default().recebe(b);
        let [quadro] = &quadros[..] else { panic!("o PC mandou {} mensagens de uma vez", quadros.len()) };
        self.mandou.borrow_mut().push(Passou { ms: self.ms(), quadro: quadro.clone() });
        match quadro.tipo {
            q::PARAR | q::OLA => self.sem_resposta.borrow_mut().clear(),
            q::CONFIRMA | q::VIVO | q::OLHAR => {}
            _ => self.sem_resposta.borrow_mut().push(quadro.clone()),
        }
        if self.corta.get() {
            return Ok(());
        }
        let outra = if quadro.tipo == q::VIVO { self.no_lugar_do_vivo.take() } else { None };
        let vias = match outra {
            Some((tipo, dados)) => {
                let dados = [&quadro.dados[..4], &dados[..]].concat();
                vec![q::linha(&q::monta(Some(&self.sessao()), b'A', tipo, quadro.conta, &dados))]
            }
            None => {
                let rumo = (self.na_ida.borrow_mut())(quadro);
                self.vias(rumo, b, quadro, b'A')
            }
        };
        let quando = self.ms() + self.ida.get();
        self.indo.borrow_mut().extend(vias.into_iter().map(|b| (quando, b)));
        self.entrega();
        Ok(())
    }
}

/// O lugar de onde vêm as portas: a lista e o que acontece ao abrir estão no `Cabo`.
pub struct Tomada(pub Rc<Cabo>);

impl Fonte for Tomada {
    fn portas(&self) -> Vec<String> {
        self.0.portas.borrow().clone()
    }
    fn abre(&self, nome: &str) -> Result<Box<dyn Porta>, String> {
        if let Some(erro) = self.0.nao_abre.borrow().clone() {
            return Err(erro);
        }
        self.0.abertas.borrow_mut().push(nome.to_string());
        self.0.aberta.set(true);
        Ok(Box::new(Ponta(self.0.clone())))
    }
}

/// A porta aberta. Largada, ela se fecha.
struct Ponta(Rc<Cabo>);

impl Porta for Ponta {
    fn le(&mut self) -> Result<Vec<u8>, String> {
        match self.0.ao_ler.get() {
            Defeito::Nenhum => Ok(self.0.le()),
            Defeito::Erro => Err("A porta COM7 parou de responder.".into()),
            Defeito::Panico => panic!("a porta quebrou ao ler, porque o teste mandou"),
        }
    }
    fn escreve(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.escreve(b)
    }
}

impl Drop for Ponta {
    fn drop(&mut self) {
        self.0.aberta.set(false);
    }
}

// ---- o dono ----

/// Um dos três ganchos que podem acabar uma sequência.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gancho {
    /// tipo da ordem e resultado
    Negada(u8, u8),
    /// canal de 0 a 2
    Limitou(usize),
    /// canal de 0 a 2 e os bits
    Avisou(usize, u32),
}

/// O dono da ligação nos testes: anota os avisos, os ganchos e o fim das leituras, e toma conta da sequência como o painel.
pub struct Anotador {
    pub cabo: Rc<Cabo>,
    pub sorteio: Sorteio,
    pub avisos: Vec<String>,
    /// os avisos que tocam o som
    pub graves: Vec<String>,
    pub ganchos: Vec<Gancho>,
    /// o que responder aos ganchos quando não há sequência
    pub acabou_por_isso: bool,
    /// o que acabou, para quais canais, e como. Sem número: o resultado se perdeu
    pub fins: Vec<(Lendo, Vec<usize>, Option<u8>)>,
    pub seq: Option<Sequencia>,
}

impl Anotador {
    pub fn novo(cabo: &Rc<Cabo>, semente: u64) -> Anotador {
        Anotador {
            cabo: cabo.clone(),
            sorteio: Sorteio::novo(semente),
            avisos: vec![],
            graves: vec![],
            ganchos: vec![],
            acabou_por_isso: false,
            fins: vec![],
            seq: None,
        }
    }
    fn gancho(&mut self, qual: Gancho, na_sequencia: impl Fn(&mut Sequencia) -> bool) -> bool {
        self.ganchos.push(qual);
        self.seq.as_mut().map_or(self.acabou_por_isso, na_sequencia)
    }
}

impl Dono for Anotador {
    fn agora(&self) -> f64 {
        self.cabo.agora()
    }
    fn sorteia(&mut self, n: usize) -> Vec<u8> {
        self.sorteio.bytes(n)
    }
    fn envia(&mut self, b: &[u8]) -> Envio {
        match self.cabo.escreve(b) {
            Ok(()) => Envio::Foi,
            Err(_) => Envio::Caiu { acabou: self.seq.as_mut().is_some_and(Sequencia::caiu) },
        }
    }
    fn avisa(&mut self, texto: &str, grave: bool) {
        self.avisos.push(texto.to_string());
        if grave {
            self.graves.push(texto.to_string());
        }
    }
    fn negada(&mut self, tipo: u8, resultado: u8) -> bool {
        self.gancho(Gancho::Negada(tipo, resultado), Sequencia::negada)
    }
    fn limitou(&mut self, canal: usize) -> bool {
        self.gancho(Gancho::Limitou(canal), Sequencia::limitou)
    }
    fn avisou(&mut self, canal: usize, bits: u32) -> bool {
        self.gancho(Gancho::Avisou(canal, bits), |s| s.avisou(bits))
    }
    fn acabou(&mut self, pedido: &Pedido, leitura: Option<&Leitura>) {
        self.fins.push((pedido.tipo, pedido.canais.clone(), leitura.map(|x| x.fim)));
    }
}

// ---- a banca da ligação ----

/// Canais 1 e 2 no ciclo: 4 s ligados e 4 s de repouso.
pub fn no_ciclo() -> Programa {
    Programa { ligado: 4.0, repouso: 4.0, canais: vec![1, 2], ..Programa::default() }
}
/// Canais 1 e 2 por toque: 4 s firmes, rampas de 1 s e 4 s de descanso.
pub fn por_toque() -> Programa {
    Programa { subida: 1.0, descida: 1.0, toque: true, ..no_ciclo() }
}
/// Lê o canal 1 e dispara em 5 µV: "forca 1 120" passa, "forca 1 30" não.
pub const PONTO: Ponto = Ponto { canal: 0, gatilho: 50, repouso: 20, esforco: 120, quando: 0 };

/// Uma placa, um cabo e a ligação do PC, sem painel. As funções com o mesmo nome das de `Ligacao` só poupam escrever o dono e a hora.
pub struct Banca {
    pub cabo: Rc<Cabo>,
    pub d: Anotador,
    pub l: Ligacao,
}

impl Banca {
    #[track_caller]
    pub fn nova(t3: bool) -> Banca {
        let cabo = Cabo::novo(t3);
        let mut d = Anotador::novo(&cabo, 1);
        let l = Ligacao::nova(&mut d);
        Banca { cabo, d, l }
    }
    /// No comando, com o teste feito e um resistor de 470 ohms em cada canal.
    #[track_caller]
    pub fn pronta(t3: bool) -> Banca {
        let mut b = Banca::nova(t3);
        b.toma_o_comando();
        b.faz_o_teste();
        b.cabo.diz(&["ohms 1 470", "ohms 2 470", "ohms 3 470"]);
        b
    }
    /// Com este programa armado, sem começar.
    #[track_caller]
    pub fn armada(t3: bool, p: &Programa) -> Banca {
        let mut b = Banca::pronta(t3);
        b.prepara(p);
        b
    }
    /// Em sessão com este programa, e a corrente em zero.
    #[track_caller]
    pub fn em_sessao(t3: bool, p: &Programa) -> Banca {
        let mut b = Banca::armada(t3, p);
        b.comeca();
        b
    }

    // ---- o tempo ----

    /// Uma volta do relógio da janela, de 20 ms.
    pub fn volta(&mut self) {
        self.volta_da_ligacao();
        self.volta_da_sequencia();
    }
    pub fn volta_da_ligacao(&mut self) {
        self.trava(20);
        self.l.tique(&mut self.d);
    }
    pub fn volta_da_sequencia(&mut self) {
        // fora do dono enquanto manda: a ligação também usa ele
        if let Some(mut s) = self.d.seq.take() {
            s.tique(&mut self.l, &mut self.d);
            self.d.seq = Some(s);
        }
    }
    /// O programa ficou parado este tempo, e então leu de uma vez o que esperava na fila.
    pub fn trava(&mut self, ms: u64) {
        self.cabo.passa(ms);
        let b = self.cabo.le();
        self.l.recebe(&mut self.d, &b);
    }
    pub fn anda(&mut self, s: f64) {
        self.ate(s, |_| false);
    }
    /// Anda até acontecer, no máximo este tempo. Falso: não aconteceu.
    pub fn ate(&mut self, s: f64, mut aconteceu: impl FnMut(&mut Banca) -> bool) -> bool {
        let fim = self.cabo.ms() + (s * 1000.0).round() as u64;
        while self.cabo.ms() < fim {
            self.volta();
            if aconteceu(self) {
                return true;
            }
        }
        false
    }
    /// Anda até acontecer. Se não acontecer nesse tempo, o teste falha.
    #[track_caller]
    pub fn espera(&mut self, s: f64, aconteceu: impl FnMut(&mut Banca) -> bool) {
        let (de, onde) = (self.cabo.ms(), Location::caller());
        let deu = self.ate(s, aconteceu);
        assert!(deu, "{onde}: não aconteceu em {s} s, a partir de {de} ms\n{}", self.situacao());
    }
    pub fn situacao(&self) -> String {
        let avisos = &self.d.avisos[self.d.avisos.len().saturating_sub(3)..];
        let campos = ["fase", "motivo", "ilhas", "alvo", "avisos", "primeira"];
        let placa = campos.map(|n| format!("{n}={}", self.cabo.e(n))).join(" ");
        let (modo, estado) = (self.l.modo, &self.l.estado);
        format!("placa: {placa}\nligação: {modo:?} {estado:?}\núltimos avisos: {avisos:?}")
    }

    // ---- até ter pulsos ----

    #[track_caller]
    pub fn toma_o_comando(&mut self) {
        let chave = self.cabo.chave();
        self.l.usa_chave(&mut self.d, &chave).expect("a chave da placa simulada serve");
        assert!(self.comanda());
        self.espera(3.0, |b| b.l.recusa.is_some());
        self.cabo.diz(&["parear 1"]);
        self.anda(3.2);
        self.cabo.diz(&["parear 0"]);
        self.espera(3.0, |b| b.l.modo == Modo::Comando);
        self.espera(1.0, |b| b.l.estado.is_some());
    }
    #[track_caller]
    pub fn faz_o_teste(&mut self) {
        self.cabo.diz(&["ohms 1 0", "ohms 2 0", "ohms 3 0"]);
        self.espera(12.0, |b| b.estado().espera_s == 0);
        assert!(self.testa());
        self.espera(20.0, |b| b.estado().fase == 2 && b.estado().passo == 4);
        self.anda(0.7);
        self.cabo.diz(&["parada 1"]);
        self.anda(0.5);
        self.cabo.diz(&["parada 0"]);
        self.espera(60.0, |b| b.estado().fase == 1);
        assert!(self.estado().testada, "{}", self.situacao());
    }
    /// Espera a placa aceitar outro ARMAR.
    #[track_caller]
    pub fn descansa(&mut self) {
        self.espera(12.0, |b| b.pode(1) && b.estado().espera_s == 0);
    }
    /// Arma este programa.
    #[track_caller]
    pub fn prepara(&mut self, p: &Programa) {
        self.descansa();
        assert!(self.arma(p), "{:?}", p.problema());
        self.espera(3.0, |b| b.pode(4));
    }
    /// Começa a sessão, com a corrente em zero.
    #[track_caller]
    pub fn comeca(&mut self) {
        assert!(self.inicia());
        self.espera(2.0, |b| b.pode(5));
    }
    #[track_caller]
    pub fn ensaia(&mut self, p: &Programa) {
        self.prepara(p);
        self.comeca();
    }
    /// Ensaio comum, no canal 1, com esta corrente em mA e já com pulsos.
    #[track_caller]
    pub fn pulsa(&mut self, ma: i32) {
        self.ensaia(&Programa::default());
        for k in (200..=ma * 100).step_by(200) {
            assert!(self.corrente(1, k), "{k}");
            self.espera(1.0, |b| !b.l.esperando());
        }
        self.anda(2.5);
        assert_eq!(self.canal(1).pedida, ma * 100);
        assert!(self.cabo.pulsos()[0] > 0);
    }

    // ---- o que se vê ----

    pub fn t(&self) -> f64 {
        self.cabo.agora()
    }
    /// O ESTADO que está na tela.
    #[track_caller]
    pub fn estado(&self) -> &Estado {
        self.l.estado.as_ref().expect("há um ESTADO na tela")
    }
    /// Um canal do ESTADO que está na tela, de 1 a 3.
    #[track_caller]
    pub fn canal(&self, canal: usize) -> Canal {
        self.estado().canais[canal - 1]
    }
    pub fn pode(&self, fase: u8) -> bool {
        self.l.pode(self.t(), fase)
    }
    pub fn pronto(&self, canais: &[usize]) -> bool {
        self.l.pronto(self.t(), canais)
    }
    pub fn pode_ler(&self, canais: &[usize]) -> bool {
        self.l.pode_ler(self.t(), canais)
    }
    pub fn pode_escutar(&self, canais: &[usize]) -> bool {
        self.l.pode_escutar(self.t(), canais)
    }
    pub fn leitura(&self) -> Option<&Leitura> {
        self.l.leitura(self.t())
    }
    pub fn sem_noticia(&self) -> bool {
        self.l.sem_noticia(self.t())
    }
    /// Há uma sessão deste PC com a corrente à mão.
    pub fn ouve(&self) -> bool {
        let e = self.l.estado.as_ref();
        self.l.modo == Modo::Comando
            && self.l.parada.is_none()
            && !self.l.velho()
            && e.is_some_and(Estado::em_sessao)
    }
    /// O canal aceita um ponto mais alto que a corrente dele.
    pub fn pode_escolher(&self, canal: usize) -> bool {
        self.ouve()
            && self.estado().fase == 5
            && !self.canal(canal).saturado
            && self.l.canais.contains(&canal)
            && !self.l.escutando()
    }
    /// As correntes pedidas a este canal que ainda não tiveram resposta, em centésimos de mA.
    pub fn correntes_a_caminho(&self, canal: usize) -> Vec<i32> {
        let deste = |x: &&Quadro| x.tipo == q::CORRENTE && usize::from(x.dados[4]) == canal - 1;
        let valor = |x: &Quadro| i32::from(u16::from_le_bytes([x.dados[5], x.dados[6]]));
        self.cabo.a_caminho().iter().filter(deste).map(valor).collect()
    }
    /// A menor corrente que o canal tem, ou vai ter com as ordens que já saíram.
    #[track_caller]
    pub fn menor(&self, canal: usize) -> i32 {
        self.correntes_a_caminho(canal).into_iter().fold(self.canal(canal).pedida, i32::min)
    }
    /// Quantos avisos têm este pedaço.
    pub fn disse(&self, pedaco: &str) -> usize {
        self.d.avisos.iter().filter(|a| a.contains(pedaco)).count()
    }
    /// Por que a sequência acabou. Vazio: ainda não acabou.
    pub fn fim_da_sequencia(&self) -> &str {
        self.d.seq.as_ref().and_then(|s| s.fim.as_deref()).unwrap_or_default()
    }

    // ---- o que a pessoa faz ----

    pub fn para(&mut self) {
        self.l.para(&mut self.d);
    }
    pub fn solta(&mut self) {
        self.l.solta(&mut self.d);
    }
    pub fn comanda(&mut self) -> bool {
        self.l.comanda(&mut self.d)
    }
    pub fn testa(&mut self) -> bool {
        self.l.testa(&mut self.d)
    }
    pub fn reconhece(&mut self) -> bool {
        self.l.reconhece(&mut self.d)
    }
    pub fn arma(&mut self, p: &Programa) -> bool {
        self.l.arma(&mut self.d, p)
    }
    pub fn inicia(&mut self) -> bool {
        self.l.inicia(&mut self.d)
    }
    pub fn corrente(&mut self, canal: usize, valor: i32) -> bool {
        self.l.corrente(&mut self.d, canal, valor)
    }
    pub fn passo(&mut self, canal: usize, quanto: Option<i32>) -> bool {
        self.l.passo(&mut self.d, canal, quanto)
    }
    pub fn pega(&mut self, canal: usize) -> bool {
        self.l.pega(canal)
    }
    pub fn leva(&mut self, canal: usize, valor: i32) -> bool {
        self.l.leva(&mut self.d, canal, valor)
    }
    pub fn larga(&mut self, canal: usize) {
        self.l.larga(canal);
    }
    pub fn desiste(&mut self, canal: usize) {
        self.l.desiste(&mut self.d, canal);
    }
    /// Pega a barra, leva até este ponto e larga.
    #[track_caller]
    pub fn arrasta(&mut self, canal: usize, ate: i32) {
        assert!(self.pega(canal), "{}", self.situacao());
        assert!(self.leva(canal, ate));
        self.larga(canal);
    }
    pub fn sai(&mut self) -> bool {
        self.l.sai(&mut self.d)
    }
    pub fn toca(&mut self, canais: &[usize]) -> bool {
        self.l.toca(&mut self.d, canais)
    }
    pub fn ensina(&mut self, canais: &[usize]) -> bool {
        self.l.ensina(&mut self.d, canais)
    }
    pub fn prova(&mut self, canais: &[usize], ponto: &Ponto, janela: u8) -> bool {
        self.l.prova(&mut self.d, canais, ponto, janela)
    }
    pub fn escuta(&mut self, canais: &[usize], ponto: &Ponto, janela: u8) -> bool {
        self.l.escuta(&mut self.d, canais, ponto, janela)
    }
    pub fn cancela(&mut self) -> bool {
        self.l.cancela(&mut self.d)
    }

    // ---- no lugar da placa ----

    /// Uma mensagem como se viesse da placa, na sessão aberta e mais nova que todas.
    #[track_caller]
    pub fn finge(&mut self, tipo: u8, dados: &[u8]) {
        let (sessao, conta) = (self.cabo.sessao(), self.cabo.da_placa() + 1);
        self.cabo.anota(&q::linha(&q::monta(Some(&sessao), b'D', tipo, conta, dados)));
        self.finge_com(Some(&sessao), conta, tipo, dados);
    }
    /// O mesmo, com a chave e o contador que o teste quiser. Ela não entra na conta das que chegaram.
    pub fn finge_com(&mut self, chave: Option<&Chave>, conta: u32, tipo: u8, dados: &[u8]) {
        self.l.recebe(&mut self.d, &q::linha(&q::monta(chave, b'D', tipo, conta, dados)));
    }
    /// A placa responde à última ordem deste tipo com este resultado.
    #[track_caller]
    pub fn responde(&mut self, tipo: u8, resultado: u8, extra: u32) {
        let conta = self.cabo.conta_de(tipo);
        self.finge(q::RESPOSTA, &resposta(tipo, resultado, conta, extra));
    }
    /// Manda uma ordem à placa sem a ligação saber, anda até a resposta e devolve o resultado e o extra.
    #[track_caller]
    pub fn ordem_crua(&mut self, tipo: u8, dados: &[u8]) -> (u8, u32) {
        let desde = self.cabo.chegou.borrow().len();
        self.cabo.no_lugar_do_vivo(tipo, dados);
        let mut veio = vec![];
        self.espera(2.0, |b| {
            let chegou = b.cabo.chegou.borrow();
            let r =
                chegou[desde..].iter().find(|x| x.quadro.tipo == q::RESPOSTA && x.quadro.dados[0] == tipo);
            veio = r.map(|x| x.quadro.dados.clone()).unwrap_or_default();
            !veio.is_empty()
        });
        (veio[1], u32::from_le_bytes([veio[6], veio[7], veio[8], veio[9]]))
    }

    // ---- como tem de acabar ----

    /// A placa não viu nada errado, e nenhuma linha dela chegou estragada.
    #[track_caller]
    pub fn limpa(&self) {
        let vista = (self.cabo.e("infracoes"), self.cabo.ruins());
        assert_eq!(vista, ("0".into(), 0), "{}", self.cabo.e("primeira"));
    }
    /// A placa está parada, sem energia nos canais.
    #[track_caller]
    pub fn parada(&self) {
        let (ilhas, fase) = (self.cabo.e("ilhas"), self.cabo.e("fase"));
        assert!(ilhas == "0" && (fase == "1" || fase == "7"), "{}", self.situacao());
    }
}

/// Os dados de uma RESPOSTA.
pub fn resposta(tipo: u8, resultado: u8, conta: u32, extra: u32) -> Vec<u8> {
    [&[tipo, resultado][..], &conta.to_le_bytes(), &extra.to_le_bytes()].concat()
}
/// Os dados de um ESTADO nesta fase, com o resto em zero.
pub fn estado_em(fase: u8) -> [u8; ESTADO_N] {
    let mut dados = [0; ESTADO_N];
    dados[0] = fase;
    dados
}
