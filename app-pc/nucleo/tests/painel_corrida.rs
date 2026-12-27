//! Uma pessoa que faz qualquer coisa, por muito tempo, com um cabo que falha: gestos sorteados de semente fixa, em controles acesos e apagados, contra a placa simulada.
//! A cada volta, o que nunca pode quebrar:
//! - por toque, nenhuma contração sem um clique da pessoa, e no máximo uma por clique;
//! - a corrente nunca passa do que a pessoa escolheu, e pelo esforço ela não muda;
//! - PARAR TUDO sempre leva a placa a zero;
//! - nada recomeça sozinho: abrir a porta, pedir o comando, ligar, iniciar e ler pedem cada um o seu clique;
//! - com a porta fechada nenhum valor aparece (`Mesa` confere isso em todo teste);
//! - um gesto num controle apagado não faz nada.

mod comum;
mod painel_mesa;

use comum::{Defeito, Rumo, Sorteio};
use nucleo::fichas::Escolhido;
use nucleo::ligacao::{MINIMA, Modo, PASSO};
use nucleo::painel::{Ajuste, Caixa, Campo, Dialogo, Gesto, Toque};
use nucleo::perfis::JANELAS;
use nucleo::programas::{self, Biblioteca};
use nucleo::quadro as q;
use painel_mesa::{Mesa, VOLTA_MS, aceso, impossivel};
use std::cell::RefCell;
use std::path::PathBuf;

// até quando um clique ainda pode valer, em ms
const ORDEM: u64 = 3000;
const TESTE: u64 = 70_000;
const SEQUENCIA: u64 = 12_000;
const CONTRACAO: u64 = 6000;
const ESCUTA: u64 = 27_000;

/// O que a corrida já viu.
#[derive(Clone, Copy, Default)]
struct Viu {
    sessoes: u32,
    paradas: u32,
    portas_fechadas: u32,
    leituras: u32,
    por_toque: u32,
    pelo_esforco: u32,
    /// escutas que acabaram pelo tempo, sem a força
    sem_forca: u32,
    apagados: u32,
}

/// O que a pessoa pediu, para comparar com o que a placa faz. As horas são as da placa, em ms.
#[derive(Default)]
struct Vigia {
    /// até quando vale o último clique em Abrir, em Comandar, em Testar, em Armar, em Iniciar e no que abre uma leitura
    abrir: Option<u64>,
    comandar: Option<u64>,
    testar: Option<u64>,
    armar: Option<u64>,
    iniciar: Option<u64>,
    ler: Option<u64>,
    /// e o de contrair, por canal
    contrair: [Option<u64>; 3],
    /// a partir de quando a placa tem de estar parada
    parada: Option<u64>,
    /// a sessão pedida é por toque
    toque: bool,
    /// a maior corrente que a pessoa escolheu nesta sessão, por canal
    teto: [i32; 3],
    /// a partir de quando nenhuma corrente pode ser pedida
    quieta: Option<u64>,

    // como estava na volta de antes. A porta: quantas vezes ela já se abriu
    abertas: usize,
    olhando: bool,
    energia: bool,
    fase: u8,
    lendo: i64,
    sem_forca: bool,
    puxando: [bool; 3],
    /// desde quando há energia, com o cabo bom
    boa_desde: Option<u64>,
    /// quantas mensagens deste PC já tinham saído
    mensagens: usize,

    /// os últimos gestos, para a mensagem de uma falha
    ultimos: Vec<String>,
    viu: Viu,
}

impl Vigia {
    /// A pessoa vai fazer isto num controle aceso.
    fn vai(&mut self, m: &Mesa, g: &Gesto) {
        let t = m.cabo.ms();
        let atraso = 2 * (m.cabo.ida.get() + m.cabo.volta.get());
        self.ultimos.push(format!("{t}: {g:?}"));
        if self.ultimos.len() > 14 {
            self.ultimos.remove(0);
        }
        match g {
            Gesto::AbreOuFecha => self.abrir = Some(t + VOLTA_MS),
            Gesto::Comanda => self.comandar = Some(t + VOLTA_MS),
            Gesto::Testa => (self.testar, self.parada) = (Some(t + TESTE), None),
            Gesto::Arma => {
                (self.armar, self.parada) = (Some(t + ORDEM), None);
                self.toque = m.v().toque.sim;
                self.teto = [0; 3];
                if m.v().b_arma.texto == "Armar e rodar" {
                    // a sequência também inicia e sobe a corrente: foi a pessoa que mandou rodar
                    self.iniciar = Some(t + SEQUENCIA);
                    self.teto = [300; 3];
                }
            }
            Gesto::Inicia => self.iniciar = Some(t + ORDEM),
            Gesto::Corrente(c, ajuste) => {
                self.quieta = None;
                if *ajuste == Ajuste::Mais {
                    // um passo acima do ponto, e nunca menos de 1 mA
                    self.teto[c - 1] = self.teto[c - 1].max((m.p.l.ponto(*c) + PASSO).max(MINIMA));
                }
            }
            Gesto::Leva(..) | Gesto::Desiste(_) => self.quieta = None,
            // com uma leitura aberta o clique só fecha ela
            Gesto::Aprende(_) | Gesto::Prova(_) if !m.pedido() => self.ler = Some(t + ORDEM),
            Gesto::Contrai(Toque::Movimento(i)) if !m.pedido() => {
                let modo = m.v().leitor.as_ref().is_some_and(|l| l.esforco.sim);
                let mut ate = t + CONTRACAO;
                if modo && !m.v().b_toque[*i].texto.ends_with(": toque") {
                    ate = t + ESCUTA;
                    self.ler = Some(t + ORDEM);
                    // uma corrente que já saiu ainda pode se repetir por 1 s
                    self.quieta = Some(t + 1100);
                }
                for c in canais_do_botao(m, *i) {
                    self.contrair[c - 1] = Some(ate);
                }
            }
            Gesto::Contrai(Toque::Todos) if !m.pedido() => {
                for c in &m.p.l.canais {
                    self.contrair[c - 1] = Some(t + CONTRACAO);
                }
            }
            Gesto::Contrai(Toque::Soltar) => {
                // o que ainda não contraiu não contrai mais
                let ate = t + if ruim(m) { ORDEM } else { 400 + atraso };
                self.contrair = self.contrair.map(|x| x.map(|x| x.min(ate)));
            }
            Gesto::Parar | Gesto::Esc { .. } => {
                let bom = m.cabo.aberta.get() && !ruim(m);
                let ate = t + if bom { 400 + atraso } else { ORDEM };
                // o prazo é o do primeiro aperto. Uma ordem de antes, ainda a caminho, pode chegar na frente do PARAR
                let ate = self.parada.map_or(ate, |x| x.min(ate));
                self.parada = Some(ate);
                for x in [&mut self.testar, &mut self.armar, &mut self.iniciar] {
                    *x = x.map(|x| x.min(ate));
                }
                self.viu.paradas += 1;
            }
            _ => {}
        }
    }
    /// A pessoa acabou de levar a barra: a tela já mostra o ponto que ela escolheu.
    fn levou(&mut self, m: &Mesa, canal: usize) {
        self.teto[canal - 1] = self.teto[canal - 1].max(m.p.l.ponto(canal));
    }

    /// Depois de cada volta.
    #[track_caller]
    fn olha(&mut self, m: &Mesa, t3: bool) {
        let t = m.cabo.ms();
        let numero = |nome: &str| m.cabo.e(nome).parse::<u8>().expect("é um número");
        let (energia, fase) = (numero("ilhas") != 0, numero("fase"));
        let lendo = if t3 { m.lendo() } else { 0 };
        let puxando = m.puxando();
        let vale = |ate: Option<u64>| ate.is_some_and(|ate| t <= ate);
        let onde = || {
            let linhas = m.p.registro();
            let registro = linhas[linhas.len().saturating_sub(12)..].join("\n");
            format!("{t} ms, fase {fase}\ngestos: {:#?}\n{registro}", self.ultimos)
        };

        // nada recomeça sozinho
        let (abertas, olhando) = (m.cabo.abertas.borrow().len(), m.p.l.modo == Modo::Olhando);
        if abertas != self.abertas {
            assert!(vale(self.abrir), "abriu a porta sem ninguém mandar: {}", onde());
        }
        if !olhando && self.olhando {
            assert!(vale(self.comandar), "pediu o comando sem ninguém mandar: {}", onde());
        }
        if energia && !self.energia {
            let clique = if fase == 2 { self.testar } else { self.armar.take() };
            assert!(vale(clique), "ligou sem ninguém mandar: {}", onde());
        }
        if fase == 5 && self.fase != 5 {
            let clique = self.iniciar.take();
            assert!(vale(clique), "iniciou sem ninguém mandar: {}", onde());
            self.viu.sessoes += 1;
        }
        if lendo != 0 && self.lendo == 0 {
            let clique = self.ler.take();
            assert!(vale(clique), "leu sem ninguém mandar: {}", onde());
            self.viu.leituras += 1;
        }

        // um clique, uma contração
        for (c, clique) in self.contrair.iter_mut().enumerate() {
            if !puxando[c] || self.puxando[c] {
                continue;
            }
            assert_eq!(fase, 5, "canal {}, contraiu fora da sessão: {}", c + 1, onde());
            if self.toque {
                let clique = clique.take();
                assert!(vale(clique), "canal {}, contraiu sem clique: {}", c + 1, onde());
                let esforco = m.v().leitor.as_ref().is_some_and(|l| l.esforco.sim);
                self.viu.pelo_esforco += u32::from(esforco);
                self.viu.por_toque += u32::from(!esforco);
            }
        }
        assert!(lendo == 0 || !puxando.contains(&true), "contraiu com uma leitura aberta: {}", onde());
        if lendo == 0 && self.lendo != 0 {
            // fechada a leitura, ou a força veio, ou o clique não vale mais
            self.contrair = self.contrair.map(|x| x.map(|x| x.min(t + 1000)));
        }
        let recado = m.v().leitor.as_ref().map_or("", |l| &l.recado.texto);
        let sem_forca = fase == 5 && recado.starts_with("O tempo acabou.");
        if sem_forca && !self.sem_forca {
            // ninguém fez a força: o clique acabou junto com o tempo
            self.contrair = [None; 3];
            self.viu.sem_forca += 1;
        }

        // a corrente é a que a pessoa escolheu, e pelo esforço ela não muda
        for (c, teto) in self.teto.iter().enumerate() {
            let alvo = m.cabo.alvo(c + 1);
            assert!(alvo <= *teto, "canal {}, {alvo} passa de {teto}: {}", c + 1, onde());
        }
        if self.quieta.is_some_and(|quando| t > quando) {
            let novas = m.cabo.tipos(self.mensagens);
            assert!(!novas.contains(&q::CORRENTE), "mexeu na corrente: {}", onde());
        }

        // PARAR TUDO leva a zero
        if self.parada.is_some_and(|quando| t >= quando) {
            assert!(!energia && [1, 7].contains(&fase), "não parou: {}", onde());
        }
        // e a tela não fica sem saber que a placa está ligada
        let boa = energia && m.cabo.aberta.get() && !ruim(m);
        self.boa_desde = self.boa_desde.or(Some(t)).filter(|_| boa);
        let atraso = m.cabo.ida.get() + m.cabo.volta.get();
        if self.boa_desde.is_some_and(|desde| t - desde > 800 + atraso) {
            assert!(m.p.energia(), "a placa está ligada, e a tela não diz: {}", onde());
        }

        if self.fase == 2 && fase != 2 {
            self.testar = None;
        }
        if self.energia && !energia && fase != 2 {
            // acabou: nenhum clique de antes vale mais
            *self = Vigia {
                testar: self.testar,
                parada: self.parada,
                ultimos: std::mem::take(&mut self.ultimos),
                viu: self.viu,
                ..Vigia::default()
            };
        }
        (self.abertas, self.olhando, self.sem_forca) = (abertas, olhando, sem_forca);
        (self.energia, self.fase, self.lendo, self.puxando) = (energia, fase, lendo, puxando);
        self.mensagens = m.cabo.quantas();
    }
}

/// Os canais que este botão contrai, de 1 a 3, pelo nome que está nele.
fn canais_do_botao(m: &Mesa, i: usize) -> Vec<usize> {
    let nome = &m.v().b_toque[i].texto;
    let estudo = m.p.estudo().and_then(|codigo| Biblioteca::nossa().estudo(codigo));
    let movimentos = estudo.map(programas::movimentos).unwrap_or_default();
    // o nome vem inteiro, ou com ": toque" depois
    let dele = movimentos.into_iter().find(|(n, _)| nome.split(':').next() == Some(n));
    dele.map_or(vec![i + 1], |(_, canais)| canais)
}

// ---- o que dá errado ----

thread_local! {
    /// o sorteio do cabo que perde mensagens, enquanto ele perde
    static RUIDO: RefCell<Option<Sorteio>> = const { RefCell::new(None) };
}

fn ruim(m: &Mesa) -> bool {
    let ruido = RUIDO.with_borrow(Option::is_some);
    ruido || m.cabo.corta.get() || m.cabo.ao_ler.get() != Defeito::Nenhum
}

/// Dura um tempo, e depois passa.
#[derive(Clone, Copy, PartialEq)]
enum Azar {
    /// nenhuma mensagem passa
    Corte,
    /// uma em cada oito se perde
    Ruido,
    /// a porta dá erro
    Porta,
    /// alguém aperta o botão de parada da placa
    Botao,
    /// a rede elétrica entra no eletrodo
    Rede,
}

impl Azar {
    fn comeca(self, r: &mut Sorteio, m: &Mesa) {
        match self {
            Azar::Corte => m.cabo.corta.set(true),
            Azar::Ruido => RUIDO.set(Some(Sorteio::novo(r.numero()))),
            Azar::Porta => m.cabo.ao_ler.set(Defeito::Erro),
            Azar::Botao => m.cabo.diz(&["parada 1"]),
            Azar::Rede => m.cabo.diz(&["rede 1 260"]),
        }
    }
    fn passa(self, m: &Mesa) {
        match self {
            Azar::Corte => m.cabo.corta.set(false),
            Azar::Ruido => RUIDO.set(None),
            Azar::Porta => m.cabo.ao_ler.set(Defeito::Nenhum),
            Azar::Botao => m.cabo.diz(&["parada 0"]),
            Azar::Rede => m.cabo.diz(&["rede 1 60"]),
        }
    }
}

// ---- a pessoa ----

/// Por campo, na ordem da tela, valores que servem.
const VALORES: [(Campo, &[&str]); 8] = [
    (Campo::Frequencia, &["35", "40", "20"]),
    (Campo::Fase, &["300", "200", "150"]),
    (Campo::Intervalo, &["80", "100"]),
    (Campo::Duracao, &["60", "20", "300"]),
    (Campo::Ligado, &["2", "4", "0,5"]),
    (Campo::Repouso, &["1", "2", "4"]),
    (Campo::Subida, &["0", "0,5", "1"]),
    (Campo::Descida, &["0", "0,5", "1"]),
];

/// O que a pessoa faz durante uma leitura.
#[derive(Clone, Copy, PartialEq)]
enum Jeito {
    /// a força que a tela pede
    Forca,
    /// nada, até o tempo acabar
    Espera,
    /// qualquer coisa, no meio dela
    Mexe,
}

struct Corrida {
    r: Sorteio,
    m: Mesa,
    x: Vigia,
    /// até quando dura cada um
    azares: Vec<(u64, Azar)>,
    jeito: Jeito,
    t3: bool,
}

impl Corrida {
    fn nova(t3: bool, semente: u64) -> Corrida {
        let m = if t3 { Mesa::t3(&[":1", ":2"], &[]) } else { Mesa::testada(false) };
        let sequencia = "ligado 2\nrepouso 1\nduracao 20\ncorrente 1 1,5\nespera 1\ncorrente 1 3\nespera 3\n";
        m.pasta.escreve("ensaio.txt", sequencia);
        let perde = || {
            let some = RUIDO.with_borrow_mut(|r| r.as_mut().is_some_and(|r| r.ate(8) == 0));
            if some { Rumo::Some } else { Rumo::Passa }
        };
        RUIDO.set(None);
        m.cabo.filtra_ida(move |_| perde());
        m.cabo.filtra_volta(move |_| perde());
        Corrida {
            r: Sorteio::novo(semente),
            m,
            // a mesa já vem com a porta aberta
            x: Vigia { abertas: 1, ..Vigia::default() },
            azares: vec![],
            jeito: Jeito::Forca,
            t3,
        }
    }

    fn arquivo(&self) -> PathBuf {
        self.m.pasta.caminho().join("ensaio.txt")
    }
    fn estudo(&mut self) -> Escolhido {
        let p = self.r.escolhe(&Biblioteca::nossa().programas);
        let etapa = self.r.ate(p.etapas.len().max(1));
        Escolhido { codigo: p.codigo, etapa, fase: self.r.escolhe(&[None, Some(150), Some(200)]) }
    }

    /// Qualquer gesto, com o controle dele aceso ou não. Fechar a janela fica para o fim.
    fn qualquer(&mut self) -> Gesto {
        let r = &mut self.r;
        let (canal, i, sim) = (1 + r.ate(3), r.ate(3), r.ate(2) == 0);
        match r.ate(44) {
            0 => Gesto::Parar,
            1 => Gesto::Esc { repetida: sim },
            2 => Gesto::ListaPortas,
            3 => Gesto::EscolhePorta(i),
            4 => Gesto::AbreOuFecha,
            5 => Gesto::Pede(r.escolhe(&[Dialogo::Chave, Dialogo::Sequencia, Dialogo::Programas])),
            6 => Gesto::Arquivo(sim.then(|| self.arquivo())),
            7 => Gesto::Estudo(None),
            8 => Gesto::Comanda,
            9 => Gesto::Testa,
            10 => Gesto::Arma,
            11 => Gesto::Inicia,
            12 => Gesto::Reconhece,
            13 => Gesto::Marca(r.escolhe(&[Caixa::Vazias, Caixa::Carga, Caixa::Garra]), sim),
            14 | 15 => {
                let (campo, valores) = r.escolhe(&VALORES);
                // de vez em quando, um que não serve
                let texto = if r.ate(8) == 0 { "x" } else { r.escolhe(valores) };
                Gesto::Digita(campo, texto.into())
            }
            16 => Gesto::Digita(Campo::Inicio(canal), r.escolhe(&["0", "0,5", "1"]).into()),
            17 => Gesto::Inclui(canal, sim),
            18 => Gesto::PorToque(r.ate(3) > 0),
            19 | 20 => Gesto::Corrente(canal, Ajuste::Mais),
            21 => Gesto::Corrente(canal, Ajuste::Menos),
            22 => Gesto::Corrente(canal, Ajuste::Zerar),
            23 => Gesto::Pega(canal),
            24 | 25 => Gesto::Leva(canal, 50 * r.ate(40) as i32),
            26 => Gesto::Larga(canal),
            27 => Gesto::Desiste(canal),
            28..=30 => Gesto::Contrai(Toque::Movimento(i)),
            31 => Gesto::Contrai(Toque::Todos),
            32 => Gesto::Contrai(Toque::Soltar),
            33 => Gesto::Frente(r.ate(4) > 0),
            34 => Gesto::PeloEsforco(r.ate(6) > 0),
            35 => Gesto::Tempo(r.escolhe(&JANELAS)),
            36 => Gesto::EscolhePerfil(i),
            37 => r.escolhe(&[Gesto::NovoPerfil, Gesto::GuardaPerfil, Gesto::DesistePerfil]),
            38 => Gesto::NomePerfil(format!("Pessoa {}", r.ate(20))),
            39 => Gesto::ApagaPerfil,
            40 => Gesto::Aprende(i),
            41 => Gesto::Prova(i),
            42 => Gesto::Facilita(i),
            _ => Gesto::Dificulta(i),
        }
    }

    /// O que leva a pessoa até uma contração: a sorte sozinha quase nunca chegaria lá.
    fn util(&mut self) -> Option<Gesto> {
        let (v, r) = (self.m.v(), &mut self.r);
        let mut vez = |de: usize| r.ate(de) == 0;
        if v.portas.liga {
            let porta = v.portas.itens.iter().position(|p| p == "COM7")?;
            let pronta = v.portas.escolhido == porta;
            return Some(if pronta { Gesto::AbreOuFecha } else { Gesto::EscolhePorta(porta) });
        }
        if self.m.p.l.modo == Modo::Olhando {
            return Some(Gesto::Comanda);
        }
        // antes de armar: um ensaio que serve, por toque, com um perfil
        for (campo, (_, valores)) in v.campos.iter().zip(&VALORES) {
            let do_estudo = self.m.p.estudo().is_some() && !["", "x"].contains(&&campo.texto[..]);
            if campo.liga && !valores.contains(&&campo.texto[..]) && !do_estudo && vez(2) {
                let k = v.campos.iter().position(|x| std::ptr::eq(x, campo))?;
                return Some(Gesto::Digita(VALORES[k].0, self.r.escolhe(valores).into()));
            }
        }
        if v.inclui[0].liga && !v.inclui[0].sim {
            return Some(Gesto::Inclui(1, true));
        }
        if v.toque.liga && !v.toque.sim && !vez(4) {
            return Some(Gesto::PorToque(true));
        }
        if let Some(l) = v.leitor.as_ref().filter(|l| l.b_novo.liga) {
            if l.nomeando {
                let nome = l.nome.texto.is_empty() || vez(4);
                return Some(if nome {
                    Gesto::NomePerfil(format!("Pessoa {}", r.ate(20)))
                } else {
                    Gesto::GuardaPerfil
                });
            }
            if l.perfis.escolhido == 0 && !vez(4) {
                return Some(if l.perfis.liga { Gesto::EscolhePerfil(1) } else { Gesto::NovoPerfil });
            }
        }
        for (caixa, marca) in [(Caixa::Carga, v.carga), (Caixa::Garra, v.garra)] {
            if marca.liga && !marca.sim {
                return Some(Gesto::Marca(caixa, true));
            }
        }
        if v.vazias.liga && !v.vazias.sim && !v.carga.liga {
            return Some(Gesto::Marca(Caixa::Vazias, true));
        }
        for (botao, gesto) in
            [(&v.b_arma, Gesto::Arma), (&v.b_testa, Gesto::Testa), (&v.b_reconhece, Gesto::Reconhece)]
        {
            if botao.liga {
                return Some(gesto);
            }
        }
        if v.b_inicia.liga {
            // quase sempre a pessoa ensina antes o que a placa ainda não sabe
            let ensina = v.leitor.as_ref().is_some_and(|l| {
                let m = &l.movimentos[0];
                m.aprende.liga && (m.de.is_empty() && !vez(4) || vez(10))
            });
            return Some(if ensina { Gesto::Aprende(0) } else { Gesto::Inicia });
        }
        // em sessão: marca o esforço, sobe a corrente, contrai
        if v.leitor.as_ref().is_some_and(|l| l.esforco.liga && !l.esforco.sim) && !vez(4) {
            return Some(Gesto::PeloEsforco(true));
        }
        if v.canais[0].mais && vez(3) {
            return Some(Gesto::Corrente(1, Ajuste::Mais));
        }
        if self.m.pedido() {
            return None;
        }
        let i = (0..3).find(|i| v.b_toque[*i].liga && vez(2));
        i.map(|i| Gesto::Contrai(Toque::Movimento(i)))
            .or_else(|| (v.b_todos.liga && vez(3)).then_some(Gesto::Contrai(Toque::Todos)))
    }

    /// Faz o gesto. Num controle apagado ele não pode mudar nada.
    #[track_caller]
    fn faz(&mut self, g: Gesto) {
        let (m, x) = (&mut self.m, &mut self.x);
        if impossivel(m.v(), &g) {
            return;
        }
        if aceso(m.v(), &g) {
            x.vai(m, &g);
            x.viu.portas_fechadas += u32::from(g == Gesto::AbreOuFecha && m.cabo.aberta.get());
            m.faz(g.clone());
            if let Gesto::Leva(canal, _) = g {
                x.levou(m, canal);
            }
            return;
        }
        let (vista, linhas, mandou) = (m.v().clone(), m.p.registro().len(), m.cabo.quantas());
        m.faz(g.clone());
        assert_eq!(*m.v(), vista, "{g:?} mudou a tela, com o controle apagado");
        assert_eq!((m.p.registro().len(), m.cabo.quantas()), (linhas, mandou), "{g:?}");
        assert!(m.efeitos.is_empty(), "{g:?}: {:?}", m.efeitos);
        x.viu.apagados += 1;
    }

    #[track_caller]
    fn anda(&mut self, voltas: usize) {
        for _ in 0..voltas {
            self.m.volta();
            self.x.olha(&self.m, self.t3);
            let t = self.m.cabo.ms();
            for (_, azar) in self.azares.iter().filter(|a| t >= a.0) {
                azar.passa(&self.m);
            }
            self.azares.retain(|a| t < a.0);
        }
    }

    fn acontece(&mut self, ms: u64, azar: Azar) {
        if self.azares.iter().all(|a| a.1 != azar) {
            self.x.viu.portas_fechadas += u32::from(azar == Azar::Porta && self.m.cabo.aberta.get());
            azar.comeca(&mut self.r, &self.m);
            self.azares.push((self.m.cabo.ms() + ms, azar));
        }
    }
    /// O que muda na placa, no cabo e no braço.
    fn sorte(&mut self) {
        let (canal, ms) = (1 + self.r.ate(3), 20 * (1 + self.r.ate(110)) as u64);
        let r = &mut self.r;
        let linha = match r.ate(200) {
            0..3 => return self.acontece(ms, Azar::Corte),
            3..6 => return self.acontece(ms, Azar::Ruido),
            6 => return self.acontece(40, Azar::Porta),
            7 => return self.acontece(200, Azar::Botao),
            8..12 => {
                self.m.cabo.ida.set(20 * r.ate(5) as u64);
                return self.m.cabo.volta.set(20 * r.ate(5) as u64);
            }
            12..20 => format!("ohms {canal} {}", r.escolhe(&[470, 470, 470, 1000, 2400, 0])),
            // força sem ninguém ter clicado não pode fazer nada
            20..60 if self.t3 && (!self.m.pedido() || self.jeito == Jeito::Mexe) => {
                format!("forca {} {}", r.escolhe(&[1, 1, 2]), r.escolhe(&[0, 0, 30, 120, 200]))
            }
            60 if self.t3 => return self.acontece(ms, Azar::Rede),
            _ => return,
        };
        self.m.cabo.diz(&[&linha]);
    }
    /// O que a tela pede, a pessoa faz: na placa, no cabo e no braço.
    #[track_caller]
    fn obedece(&mut self) {
        let v = self.m.v();
        let ordem = v.leitor.as_ref().map_or("", |l| &l.ordem.texto);
        if ordem.starts_with("Relaxe") {
            self.m.cabo.diz(&["forca 1 0", "forca 2 0"]);
        } else if ordem.starts_with("Faça força") && self.jeito != Jeito::Espera && self.r.ate(3) == 0 {
            self.m.cabo.diz(&["forca 1 120"]);
        }
        if v.t_dica.contains("Falta o teste") {
            self.m.cabo.diz(&["ohms 1 0", "ohms 2 0", "ohms 3 0"]);
        } else if v.t_dica.contains("Aperte e solte") {
            self.acontece(500, Azar::Botao);
        } else if v.t_recusa.contains("PAREAR") {
            self.m.cabo.diz(&["parear 1"]);
            self.anda(160);
            self.m.cabo.diz(&["parear 0"]);
        }
    }

    #[track_caller]
    fn passo(&mut self) {
        let g = match self.m.p.dialogo() {
            // uma escolha aberta cobre a janela: a pessoa sai dela
            Some(qual) if self.r.ate(3) > 0 => match qual {
                Dialogo::Chave => Gesto::Arquivo(None),
                Dialogo::Sequencia => Gesto::Arquivo(Some(self.arquivo())),
                Dialogo::Programas if self.r.ate(3) == 0 => Gesto::Estudo(Some(self.estudo())),
                Dialogo::Programas => Gesto::Estudo(None),
            },
            _ if self.r.ate(12) < 7 => self.util().unwrap_or_else(|| self.qualquer()),
            _ => self.qualquer(),
        };
        if !self.m.pedido() {
            self.jeito =
                self.r.escolhe(&[Jeito::Forca, Jeito::Forca, Jeito::Espera, Jeito::Espera, Jeito::Mexe]);
        }
        let quieta = self.m.pedido() && self.jeito != Jeito::Mexe;
        // quem para a toda hora não chega a contrair: em sessão, só de vez em quando
        let para = matches!(g, Gesto::Parar | Gesto::Esc { .. } | Gesto::Comanda);
        if !quieta && (!para || self.m.fase() != Some(5) || self.r.ate(4) == 0) {
            self.faz(g);
        }
        self.sorte();
        let voltas = 1 + self.r.ate(24);
        self.anda(voltas);
        self.obedece();
        assert!(!self.m.p.defeito(), "{}", self.m.registro());
    }

    /// No fim a pessoa fecha a janela com a placa ligada por este PC, e o cabo está bom: o X para a placa, e só então a janela some.
    #[track_caller]
    fn acaba(mut self) -> Viu {
        let ligada = |m: &Mesa| {
            let l = &m.p.l;
            m.p.energia() && l.modo == Modo::Comando && l.parada.is_none()
        };
        for _ in 0..3000 {
            if ligada(&self.m) {
                break;
            }
            self.passo();
        }
        assert!(ligada(&self.m), "{}", self.m.registro());
        for (_, azar) in self.azares {
            azar.passa(&self.m);
        }
        assert!(!self.m.faz(Gesto::Fecha { veto: true }));
        self.m.espera(1.0, |m| m.sumiu);
        self.m.parada();
        assert_eq!(self.m.cabo.e("infracoes"), "0", "{}", self.m.cabo.e("primeira"));
        self.x.viu
    }
}

#[track_caller]
fn corre(t3: bool, sementes: [u64; 2]) -> Viu {
    let mut soma = Viu::default();
    for semente in sementes {
        let mut corrida = Corrida::nova(t3, semente);
        for _ in 0..3000 {
            corrida.passo();
        }
        let x = corrida.acaba();
        println!(
            "semente {semente}: {} sessões, {} paradas, {} portas fechadas, {} leituras, {} contrações por toque e {} pelo esforço, {} escutas sem a força, {} gestos em controles apagados",
            x.sessoes,
            x.paradas,
            x.portas_fechadas,
            x.leituras,
            x.por_toque,
            x.pelo_esforco,
            x.sem_forca,
            x.apagados
        );
        soma.sessoes += x.sessoes;
        soma.paradas += x.paradas;
        soma.portas_fechadas += x.portas_fechadas;
        soma.leituras += x.leituras;
        soma.por_toque += x.por_toque;
        soma.pelo_esforco += x.pelo_esforco;
        soma.sem_forca += x.sem_forca;
        soma.apagados += x.apagados;
    }
    // passou por tudo o que interessa: sem isso não prova nada
    assert!(soma.sessoes > 50 && soma.paradas > 50 && soma.portas_fechadas > 20);
    assert!(soma.por_toque > 20 && soma.apagados > 500);
    soma
}

#[test]
fn com_a_t2() {
    let x = corre(false, [1, 2]);
    assert_eq!((x.leituras, x.pelo_esforco), (0, 0));
}

#[test]
fn com_a_t3() {
    let x = corre(true, [15, 18]);
    assert!(x.leituras > 30 && x.pelo_esforco > 4 && x.sem_forca > 4);
}
