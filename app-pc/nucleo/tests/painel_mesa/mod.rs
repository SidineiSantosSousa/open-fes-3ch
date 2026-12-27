//! A mesa dos testes do painel: o painel de um lado do cabo da banca, a placa simulada do outro, e a mão da pessoa.
//! O tempo é o da placa: cada volta do painel passa 20 ms nela.

// cada arquivo de testes usa uma parte da mesa
#![allow(dead_code)]

use super::comum::{Cabo, Pasta, Rumo, quando};
use nucleo::fichas::Escolhido;
use nucleo::ligacao::{Canal, ESTADO_N, Modo, TETO};
use nucleo::numeros::ma;
use nucleo::painel::{
    Ajuste, Barra, Caixa, Campo, Cor, Dialogo, Efeito, Gesto, Meios, NaPlaca, Painel, Toque, Vista,
    VistaCanal, VistaLeitor, VistaMovimento, VistaSinal,
};
use nucleo::perfis::{self, Perfis, Ponto};
use nucleo::quadro as q;
use nucleo::relogio::{Calendario, Hora};
use nucleo::textos;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

pub const VOLTA_MS: u64 = 20;
pub const TITULO: &str = "Placa T2: bancada pelo PC";

/// Aprendido hoje: lê o canal 1 e dispara em 5 µV. "forca 1 120" passa, "forca 1 30" não.
pub fn ponto() -> Ponto {
    Ponto { canal: 0, gatilho: 50, repouso: 20, esforco: 120, quando: quando(2026, 12, 25, 9, 0) }
}

/// O ensaio por toque dos testes da T3.
const TEMPOS_T3: Campos = &[
    (Campo::Fase, "300"),
    (Campo::Ligado, "4"),
    (Campo::Repouso, "4"),
    (Campo::Subida, "1"),
    (Campo::Descida, "1"),
    (Campo::Duracao, "300"),
];

/// O que se escreve nos campos do ensaio.
pub type Campos<'a> = &'a [(Campo, &'a str)];

/// O calendário da banca, que o teste pode quebrar: é um defeito do programa, e não do cabo.
struct Quebravel(Box<dyn Calendario>, Rc<Cell<bool>>);

impl Calendario for Quebravel {
    fn agora(&self) -> i64 {
        assert!(!self.1.get(), "o calendário quebrou, porque o teste mandou");
        self.0.agora()
    }
    fn local(&self, quando: i64) -> Hora {
        self.0.local(quando)
    }
}

/// Os dados de um ESTADO ou de um AVISO, para trocar o que a placa diz.
pub struct Noticia(Vec<u8>);

impl Noticia {
    pub fn fase(&mut self, fase: u8) {
        self.0[0] = fase;
    }
    /// `canal` de 0 a 2
    pub fn motivo(&mut self, motivo: u8, canal: u8) {
        self.0[1] = motivo;
        self.0[2] = canal;
    }
    pub fn por_toque(&mut self) {
        self.0[4] |= 1 << 4;
    }
    /// Quem comanda. Só o AVISO diz isso.
    pub fn quem(&mut self, quem: u8) {
        if let Some(x) = self.0.get_mut(ESTADO_N) {
            *x = quem;
        }
    }
    /// `n` de 1 a 3
    pub fn canal(&mut self, n: usize, k: Canal) {
        let d = &mut self.0[16 + 6 * n..22 + 6 * n];
        d[..2].copy_from_slice(&(k.pedida as u16).to_le_bytes());
        d[2..4].copy_from_slice(&(k.agora as u16).to_le_bytes());
        let bits = [k.saturado, k.solto, k.ligado, k.saude, k.puxa];
        d[4] = bits.iter().rev().fold(0, |n, &sim| n << 1 | u8::from(sim));
        d[5] = k.falta_s as u8;
    }
}

pub struct Mesa {
    pub p: Painel,
    pub cabo: Rc<Cabo>,
    pub pasta: Rc<Pasta>,
    /// a tecla Esc está embaixo, com a janela na frente
    pub esc: bool,
    /// o que o painel pediu à janela desde o último gesto, com o que ele pediu nesse gesto
    pub efeitos: Vec<Efeito>,
    /// a janela já sumiu
    pub sumiu: bool,
    pub quebra_calendario: Rc<Cell<bool>>,
}

fn voltas(s: f64) -> u64 {
    (s * 1000.0 / VOLTA_MS as f64).round() as u64
}

impl Mesa {
    /// A porta ainda fechada.
    #[track_caller]
    pub fn nova(t3: bool) -> Mesa {
        Mesa::com(Cabo::novo(t3), Rc::new(Pasta::nova()))
    }

    pub fn com(cabo: Rc<Cabo>, pasta: Rc<Pasta>) -> Mesa {
        // a pasta dos perfis ainda não existe: quem a cria é o primeiro perfil
        let meios = cabo.meios(&pasta.caminho().join("perfis"));
        let quebra_calendario = Rc::new(Cell::new(false));
        let calendario = Box::new(Quebravel(meios.calendario, quebra_calendario.clone()));
        let p = Painel::novo(Meios { calendario, ..meios }, TITULO);
        Mesa { p, cabo, pasta, esc: false, efeitos: vec![], sumiu: false, quebra_calendario }
    }

    // ---- o que se vê ----

    pub fn v(&self) -> &Vista {
        self.p.vista()
    }
    /// Canal de 1 a 3.
    pub fn canal(&self, n: usize) -> &VistaCanal {
        &self.v().canais[n - 1]
    }
    /// O que a barra escreve debaixo da alça.
    #[track_caller]
    pub fn alca(&self, canal: usize) -> String {
        let b = self.canal(canal).barra;
        let (pedida, ponto) = (b.pedida.expect("há corrente pedida"), b.ponto.expect("a barra tem um ponto"));
        format!("{}{} mA", if ponto > pedida { "até " } else { "" }, ma(ponto))
    }
    #[track_caller]
    pub fn leitor(&self) -> &VistaLeitor {
        self.v().leitor.as_ref().expect("a caixa da T3 está na tela")
    }
    #[track_caller]
    pub fn recado(&self) -> &str {
        &self.leitor().recado.texto
    }
    #[track_caller]
    pub fn ordem(&self) -> &str {
        &self.leitor().ordem.texto
    }
    /// Movimento de 0 a 2.
    #[track_caller]
    pub fn movimento(&self, i: usize) -> &VistaMovimento {
        &self.leitor().movimentos[i]
    }
    /// Aprender, Provar, Mais fácil e Mais difícil deste movimento.
    #[track_caller]
    pub fn acesos(&self, i: usize) -> [bool; 4] {
        let m = self.movimento(i);
        [&m.aprende, &m.prova, &m.facil, &m.dificil].map(|b| b.liga)
    }
    /// Aprender ou Provar de algum movimento.
    #[track_caller]
    pub fn pode_ler(&self) -> bool {
        (0..3).any(|i| self.acesos(i)[0] || self.acesos(i)[1])
    }
    /// Há um aprendizado, uma prova ou uma escuta aberta deste programa.
    pub fn pedido(&self) -> bool {
        self.p.l.pedido.is_some()
    }
    pub fn escrito(&self, campo: Campo) -> &str {
        match campo {
            Campo::Inicio(n) => &self.v().inicio[n - 1].texto,
            _ => &self.v().campos[campo.lugar()].texto,
        }
    }
    pub fn registro(&self) -> String {
        self.p.registro().join("\n")
    }
    /// A última linha do registro, sem a hora.
    pub fn ultima(&self) -> &str {
        self.p.registro().last().map_or("", |l| l.get(10..).unwrap_or(l))
    }
    /// Quantas vezes o registro diz isto.
    pub fn disse(&self, trecho: &str) -> usize {
        self.registro().matches(trecho).count()
    }
    pub fn sequencia_viva(&self) -> bool {
        let sobre = &self.v().sobre;
        sobre.starts_with("Sequência") && !sobre.starts_with("Sequência encerrada")
    }
    /// O que o ensaio diz: os textos dos campos, os canais e o modo.
    pub fn ensaio(&self) -> (Vec<String>, Vec<bool>) {
        let v = self.v();
        let textos = v.campos.iter().chain(&v.inicio).map(|c| c.texto.clone());
        (textos.collect(), v.inclui.iter().chain([&v.toque]).map(|m| m.sim).collect())
    }
    pub fn fase(&self) -> Option<u8> {
        self.p.l.estado.as_ref().map(|e| e.fase)
    }
    /// O canal no ESTADO que está na tela, de 1 a 3.
    #[track_caller]
    pub fn estado(&self, canal: usize) -> Canal {
        self.p.l.estado.as_ref().expect("há um ESTADO na tela").canais[canal - 1]
    }

    // ---- a placa ----

    /// Quais canais estão no tempo ligado, antes da descida.
    pub fn puxando(&self) -> [bool; 3] {
        self.cabo.por_canal("avisos").map(|x| x & 4 != 0)
    }
    /// Só na T3: o que a placa faz com o sinal. 0: nada; 3: espera a força.
    pub fn lendo(&self) -> i64 {
        self.cabo.leitor("fase")
    }
    /// A placa está sem energia nas saídas.
    #[track_caller]
    pub fn parada(&self) {
        let (ilhas, fase) = (self.cabo.e("ilhas"), self.cabo.e("fase"));
        let parou = ilhas == "0" && (fase == "1" || fase == "7");
        assert!(parou, "a placa não parou: ilhas {ilhas}, fase {fase}\n{}", self.registro());
    }
    /// O que cada ESCUTAR leva depois da sessão: canais que contraem (nenhum: é só uma prova), canal lido, ponto e tempo.
    pub fn escutas(&self) -> Vec<Vec<u8>> {
        let mandou = self.cabo.mandou();
        let escutas = mandou.iter().map(|x| &x.quadro).filter(|x| x.tipo == q::ESCUTAR);
        escutas.map(|x| x.dados[4..].to_vec()).collect()
    }
    /// Troca o que a placa diz dela em cada ESTADO e em cada AVISO. A sessão dela continua a mesma.
    pub fn finge(&self, mut f: impl FnMut(&mut Noticia) + 'static) {
        self.cabo.filtra_volta(move |x| match x.tipo {
            q::ESTADO | q::AVISO => {
                let mut n = Noticia(x.dados.clone());
                f(&mut n);
                Rumo::Vira(n.0)
            }
            _ => Rumo::Passa,
        });
    }

    // ---- o tempo ----

    /// Quanto uma mensagem leva no cabo, em ms, para cada lado.
    pub fn demora(&self, ms: u64) {
        self.cabo.ida.set(ms);
        self.cabo.volta.set(ms);
    }

    #[track_caller]
    pub fn volta(&mut self) {
        let sumida = self.sumiu.then(|| (self.v().clone(), self.p.registro().len()));
        self.cabo.passa(VOLTA_MS);
        self.p.tique(self.esc);
        let novos = self.p.efeitos();
        if let Some((vista, linhas)) = sumida {
            let igual = *self.v() == vista && self.p.registro().len() == linhas;
            assert!(igual && novos.is_empty(), "a janela já sumiu, e ainda acontece alguma coisa");
        }
        self.efeitos.extend(novos);
        self.sumiu |= self.efeitos.contains(&Efeito::Some);
        self.confere();
    }
    #[track_caller]
    pub fn anda(&mut self, s: f64) {
        for _ in 0..voltas(s) {
            self.volta();
        }
    }
    /// Anda até isto ser verdade. Falso: não foi, em `s` segundos.
    pub fn ate(&mut self, s: f64, mut quando: impl FnMut(&Mesa) -> bool) -> bool {
        (0..voltas(s)).any(|_| {
            self.volta();
            quando(self)
        })
    }
    /// Anda até isto ser verdade. Se não for nesse tempo, o teste falha.
    #[track_caller]
    pub fn espera(&mut self, s: f64, quando: impl FnMut(&Mesa) -> bool) {
        assert!(self.ate(s, quando), "não aconteceu em {s} s\n{}\n{:#?}", self.registro(), self.v());
    }

    /// O que vale depois de cada gesto e de cada volta, em qualquer teste.
    #[track_caller]
    fn confere(&self) {
        if self.sumiu {
            // a vista não muda mais
            return assert!(!self.p.energia() && !self.cabo.aberta.get());
        }
        if self.p.defeito() {
            return self.sem_valores();
        }
        if !self.cabo.aberta.get() {
            self.sem_valores();
            assert!(self.v().leitor.is_none());
        }
        self.confere_controles();
    }
    /// Quando cada controle acende: nem antes, nem depois.
    #[track_caller]
    fn confere_controles(&self) {
        let (v, l, t) = (self.v(), &self.p.l, self.cabo.agora());
        let igual = |qual: &str, ha: bool, deve: bool| {
            assert_eq!(ha, deve, "{qual}\n{}\n{v:#?}", self.registro());
        };
        let so_se = |qual: &str, ha: bool, pode: bool| {
            assert!(pode || !ha, "{qual}, fora da hora\n{}\n{v:#?}", self.registro());
        };
        let (aberta, comando) = (self.cabo.aberta.get(), l.modo == Modo::Comando);
        let e = l.estado.as_ref();
        let fase = |quais: &[u8]| e.is_some_and(|e| quais.contains(&e.fase));

        // sem notícia, com este PC no comando, pode haver energia
        let energia = aberta && e.map_or(comando, |e| ![0, 1, 7].contains(&e.fase));
        igual("há energia", self.p.energia(), energia);
        igual("a janela por cima", v.por_cima, energia);
        let cor = match e {
            _ if !aberta => Cor::Clara,
            Some(e) if !l.outra_placa() && e.fase != 7 => {
                if energia {
                    Cor::Ambar
                } else {
                    Cor::Verde
                }
            }
            _ => Cor::Vermelho,
        };
        assert_eq!(v.fase.cor, cor, "a cor de {}", v.fase.texto);

        // a sequência que acabou num gesto ainda conta até a volta seguinte
        let roda = v.sobre.starts_with("Sequência");
        if let Some(e) = e.filter(|_| fase(&[5, 6]) && !roda && !l.outra_placa()) {
            let resta = format!("Restam {}:{:02}.", e.resta_s / 60, e.resta_s % 60);
            assert!(v.sobre.ends_with(&resta), "{}, e não {resta}", v.sobre);
        }

        // um arquivo cobre a janela: só sem energia, e não com o celular podendo ligar
        let parado = !energia && !roda && !l.esperando() && l.parada.is_none();
        let parado = parado && !(aberta && l.quem == 1);
        igual("a sequência", v.b_sequencia.liga, parado);
        igual("a chave", v.b_chave.liga, parado && l.modo == Modo::Olhando);
        let edita = parado && v.b_sequencia.texto != "Tirar a sequência";
        igual("os programas", v.b_programa.liga, edita);
        for campo in v.campos.iter().chain(&v.inicio) {
            igual("um campo", campo.liga, edita);
        }
        for marca in v.inclui.iter().chain([&v.toque]) {
            igual("uma marca do ensaio", marca.liga, edita);
        }

        // a porta e o comando
        let confirmada = l.parada.is_none();
        igual("a lista de portas", v.portas.liga, !aberta);
        igual("a porta", v.b_porta.liga, !comando && (confirmada || l.parada_atrasada(t)));
        let comanda = aberta && l.tem_chave() && !l.outra_placa() && confirmada;
        igual("o comando", v.b_comanda.liga, comanda);

        // confirmar, testar, armar, iniciar. Apagada, a marca some
        let solta = e.is_some_and(|e| !e.parada_apertada && e.espera_s == 0);
        let pronta = l.pode(t, 1) && !roda && solta;
        let testada = pronta && e.is_some_and(|e| e.testada);
        igual("saídas vazias", v.vazias.liga, pronta);
        igual("Testar", v.b_testa.liga, pronta && v.vazias.sim);
        igual("a carga", v.carga.liga, testada);
        igual("a garra", v.garra.liga, testada);
        igual("Armar", v.b_arma.liga, testada && v.carga.sim && v.garra.sim);
        so_se("marcada", v.vazias.sim, pronta);
        so_se("marcada", v.carga.sim || v.garra.sim, testada);
        igual("Iniciar", v.b_inicia.liga, l.pode(t, 4) && !roda && l.pedido.is_none());
        igual("Reconhecer", v.b_reconhece.liga, l.pode(t, 7));

        // o botão do próximo passo está aceso. Parada e sem ordem nenhuma acesa, a tela diz o que falta
        assert!(v.passo.as_ref().is_none_or(|g| aceso(v, g)), "{:?}\n{v:#?}", v.passo);
        let parada = aberta && confirmada && !l.velho() && fase(&[1]);
        let calada = l.esperando() || roda || l.sem_noticia(t) || l.por_contar();
        let ordem = [&v.b_testa, &v.b_arma].iter().any(|b| b.liga);
        so_se("sem dica", v.t_dica.is_empty(), !parada || calada || ordem);
        so_se("um campo marcado", !v.pede.is_empty(), edita);
        // o que cabe em uma linha, medido em todo_texto_cabe_no_lugar_dele
        assert!(v.t_dica.chars().count() <= 70, "{}", v.t_dica);
        // nestes motivos, nada antes de saírem os 12 V
        if e.is_some_and(|e| textos::so_sem_os_12v(e.motivo) && !e.energizada()) {
            assert!(v.passo.is_none() && v.t_dica.contains(" os 12 V"), "{:?} {}", v.passo, v.t_dica);
        }

        // a corrente: uma parada pedida, ou uma notícia de antes dela, apaga tudo
        let manda = comando && confirmada && !l.velho();
        let por_toque = e.is_some_and(|e| e.por_toque);
        for (i, c) in v.canais.iter().enumerate() {
            let k = e.filter(|_| fase(&[5, 6])).map(|e| e.canais[i]);
            let (dele, ponto) = (l.canais.contains(&(i + 1)), l.ponto(i + 1));
            // fora da sessão não há corrente nenhuma na tela
            let mostra = k.map(|k| (k.pedida, k.agora, ponto));
            assert_eq!(c.valor, k.map_or("--".into(), |k| format!("{} mA", ma(k.pedida))));
            assert_eq!(
                c.barra.pedida.zip(c.barra.agora).zip(c.barra.ponto),
                mostra.map(|(a, b, p)| ((a, b), p))
            );
            let k = k.filter(|_| manda);
            igual("Zerar", c.zera, k.is_some() && dele);
            igual("\"-\"", c.menos, k.is_some_and(|k| k.pedida != 0 || ponto != 0));
            igual("a barra", c.barra.pode, k.is_some() && l.pode_arrastar(i + 1));
            let sobe = |k: Canal| !k.saturado && ponto < TETO && (!por_toque || k.puxa);
            let sobe = dele && fase(&[5]) && !l.ocupada() && k.is_some_and(sobe);
            igual("\"+\"", c.mais, sobe);
        }

        // contrair
        let toque = manda && por_toque && fase(&[5]);
        let lendo = l.pedido.is_some() || e.is_some_and(|e| e.lendo);
        let ha_o_que = lendo || l.toque_espera() || (1..=3).any(|c| l.contraindo(c));
        igual("Soltar", v.b_solta.liga, toque && ha_o_que);
        so_se("Todos", v.b_todos.liga, toque && l.canais.len() > 1);
        // com uma leitura aberta, o botão dela é o que a fecha, mesmo sem notícia, e uma vez só
        let fecha = l.pedido.as_ref().is_some_and(|p| !p.largou);
        let contrai = if l.pedido.is_some() { fecha } else { toque };
        so_se("contrair", v.b_toque.iter().any(|b| b.liga), contrai);

        let Some(x) = &v.leitor else { return };
        // a ordem e o sinal só quando a placa já aceitou a leitura, e enquanto ela chega
        let aceita = l.pedido.as_ref().is_some_and(|p| p.aceito && !p.largou);
        if !aceita || l.leitura(t).is_none_or(|x| x.fase == 0) {
            let espere = if l.escutando() { "Espere" } else { "" };
            assert_eq!((&x.ordem.texto[..], x.sinal), (espere, VistaSinal::default()));
            assert!(!matches!(v.placa, Some(NaPlaca::Forca(_) | NaPlaca::Relaxa)), "{:?}", v.placa);
        }
        let livre = l.pedido.is_none() && !l.toque_espera();
        let troca = livre && !energia && !roda;
        for (qual, liga) in [
            ("Novo", x.b_novo.liga),
            ("o nome", x.nome.liga),
            ("Guardar", x.b_guarda.liga),
            ("Desistir", x.b_desiste.liga),
        ] {
            // sem notícia a tela não conta se uma sequência ainda roda
            so_se(qual, liga, troca);
            so_se(&format!("{qual} apagado"), troca && !liga, e.is_none());
        }
        so_se("o campo do nome", x.nomeando, troca);
        let troca = x.b_novo.liga;
        igual("a lista de perfis", x.perfis.liga, troca && x.perfis.itens.len() > 1);
        igual("Apagar", x.b_apaga.liga, troca && x.perfis.escolhido > 0);
        for tempo in &x.tempos {
            igual("um tempo", tempo.liga, livre && x.perfis.escolhido > 0);
        }
        // sem notícia a marca fica como estava: é a mesma sessão
        let espera = e.is_none() && comando && confirmada;
        so_se("pelo esforço", x.esforco.liga, espera || toque && !roda);
        so_se("marcado", x.esforco.sim, x.esforco.liga);
        for m in &x.movimentos {
            so_se("mais fácil ou mais difícil", m.facil.liga || m.dificil.liga, livre);
            for b in [&m.aprende, &m.prova] {
                let abre = l.pode(t, 4) && por_toque && !roda && livre;
                so_se(&b.texto, b.liga, abre || b.texto == "Cancelar" && fecha);
            }
        }
    }
    /// Nenhum valor da placa aparece.
    #[track_caller]
    pub fn sem_valores(&self) {
        let v = self.v();
        for c in &v.canais {
            assert!(["", "--"].contains(&&c.valor[..]), "{}", c.valor);
            assert_eq!((&c.aviso.texto[..], c.barra), ("", Barra::default()));
            assert!(!c.zera && !c.menos && !c.mais);
        }
        assert_eq!(v.t_numeros, "");
    }

    // ---- a mão da pessoa ----

    /// O gesto como ele vem, com o controle aceso ou não.
    #[track_caller]
    pub fn faz(&mut self, g: Gesto) -> bool {
        let fecha = matches!(g, Gesto::Fecha { .. });
        let vale = self.p.faz(g);
        self.efeitos = self.p.efeitos();
        self.sumiu |= fecha && vale;
        self.confere();
        vale
    }
    /// Um gesto num controle que tem de estar aceso.
    #[track_caller]
    pub fn clica(&mut self, g: Gesto) -> bool {
        assert!(aceso(self.v(), &g), "está apagado: {g:?}\n{}\n{:#?}", self.registro(), self.v());
        self.faz(g)
    }
    #[track_caller]
    pub fn marca(&mut self, caixa: Caixa) {
        self.clica(Gesto::Marca(caixa, true));
    }
    #[track_caller]
    pub fn digita(&mut self, campos: Campos) {
        for (campo, texto) in campos {
            self.clica(Gesto::Digita(*campo, texto.to_string()));
        }
    }
    /// Contrair pelo botão do movimento, de 0 a 2.
    #[track_caller]
    pub fn contrai(&mut self, i: usize) {
        self.clica(Gesto::Contrai(Toque::Movimento(i)));
    }
    #[track_caller]
    pub fn solta(&mut self) {
        self.clica(Gesto::Contrai(Toque::Soltar));
    }
    #[track_caller]
    pub fn corrente(&mut self, canal: usize, ajuste: Ajuste) {
        self.clica(Gesto::Corrente(canal, ajuste));
    }
    /// PARAR TUDO, e a placa para mesmo.
    #[track_caller]
    pub fn para(&mut self) {
        self.faz(Gesto::Parar);
        self.anda(0.3);
        self.parada();
    }
    /// Pega a alça onde ela está e leva até lá em cinco pedaços, sem soltar.
    #[track_caller]
    pub fn leva(&mut self, canal: usize, ate: i32) {
        let de = self.canal(canal).barra.ponto.expect("a barra tem um ponto");
        assert!(self.clica(Gesto::Pega(canal)), "a barra não veio para a mão");
        assert!(self.efeitos.contains(&Efeito::FocoNoParar), "com a barra na mão, Enter e Espaço param");
        for k in 1..=5 {
            self.faz(Gesto::Leva(canal, de + (ate - de) * k / 5));
            self.volta();
        }
    }
    #[track_caller]
    pub fn arrasta(&mut self, canal: usize, ate: i32) {
        self.leva(canal, ate);
        self.faz(Gesto::Larga(canal));
        self.volta();
    }

    // ---- caminhos inteiros ----

    #[track_caller]
    pub fn escolhe_porta(&mut self, nome: &str) {
        self.clica(Gesto::ListaPortas);
        let lugar = self.v().portas.itens.iter().position(|x| x == nome).expect("a porta está na lista");
        self.clica(Gesto::EscolhePorta(lugar));
    }
    #[track_caller]
    pub fn abre(&mut self) {
        self.escolhe_porta("COM7");
        self.clica(Gesto::AbreOuFecha);
        assert!(self.cabo.aberta.get(), "{}", self.registro());
    }
    /// Abre a escolha de arquivo, e a pessoa escolhe este.
    #[track_caller]
    pub fn escolhe_arquivo(&mut self, qual: Dialogo, caminho: PathBuf) {
        self.clica(Gesto::Pede(qual));
        assert_eq!((&self.efeitos[..], self.p.dialogo()), (&[Efeito::Abre(qual)][..], Some(qual)));
        self.faz(Gesto::Arquivo(Some(caminho)));
        assert_eq!(self.p.dialogo(), None);
    }
    /// Grava uma sequência e abre ela, no lugar da que estiver aberta.
    #[track_caller]
    pub fn sequencia(&mut self, texto: &str) -> PathBuf {
        if self.v().b_sequencia.texto == "Tirar a sequência" {
            self.clica(Gesto::Pede(Dialogo::Sequencia));
        }
        let caminho = self.pasta.escreve("ensaio.txt", texto);
        self.escolhe_arquivo(Dialogo::Sequencia, caminho.clone());
        caminho
    }
    /// A pessoa leva um programa da lista.
    #[track_caller]
    pub fn estudo(&mut self, codigo: &str, etapa: usize, fase: Option<i64>) {
        self.clica(Gesto::Pede(Dialogo::Programas));
        assert_eq!(self.efeitos, [Efeito::Abre(Dialogo::Programas)]);
        self.faz(Gesto::Estudo(Some(Escolhido { codigo: codigo.into(), etapa, fase })));
        assert_eq!(self.p.dialogo(), None);
    }

    /// Da porta fechada até este PC no comando.
    #[track_caller]
    pub fn comanda(&mut self) {
        self.abre();
        self.anda(0.6);
        assert!(!self.v().b_comanda.liga, "sem chave não comanda");
        self.p.usa_chave(&self.cabo.chave(), "chave-teste.txt").expect("a chave da placa serve");
        self.anda(0.1);
        self.clica(Gesto::Comanda);
        self.anda(1.5);
        assert!(self.v().t_recusa.contains("PAREAR"), "{}", self.v().t_recusa);
        self.pareia();
    }
    /// A pessoa segura o botão PAREAR da placa.
    #[track_caller]
    pub fn pareia(&mut self) {
        self.cabo.diz(&["parear 1"]);
        self.anda(3.2);
        self.cabo.diz(&["parear 0"]);
        self.espera(3.0, |m| m.p.l.modo == Modo::Comando);
    }
    /// De volta ao comando, sem o botão PAREAR: a placa ainda conhece este PC.
    #[track_caller]
    pub fn comanda_de_novo(&mut self) {
        self.clica(Gesto::Comanda);
        self.espera(6.0, |m| m.p.l.modo == Modo::Comando);
    }
    #[track_caller]
    pub fn faz_teste(&mut self) {
        self.cabo.diz(&["ohms 1 0", "ohms 2 0", "ohms 3 0"]);
        self.espera(12.0, |m| m.v().vazias.liga);
        assert!(!self.v().b_testa.liga && !self.v().b_arma.liga);
        self.marca(Caixa::Vazias);
        self.clica(Gesto::Testa);
        self.espera(20.0, |m| m.p.l.estado.as_ref().is_some_and(|e| e.passo == 4));
        self.anda(0.7);
        assert!(self.v().t_dica.contains("Aperte e solte"), "{}", self.v().t_dica);
        self.cabo.diz(&["parada 1"]);
        self.anda(0.5);
        self.cabo.diz(&["parada 0"]);
        self.espera(60.0, |m| m.v().carga.liga);
        self.cabo.diz(&["ohms 1 470", "ohms 2 470", "ohms 3 470"]);
    }
    /// As duas confirmações antes de Armar, que nunca vêm marcadas.
    #[track_caller]
    pub fn confirma(&mut self) {
        self.espera(15.0, |m| m.v().carga.liga);
        assert!(!self.v().b_arma.liga && !self.v().carga.sim && !self.v().garra.sim);
        self.marca(Caixa::Carga);
        assert!(!self.v().b_arma.liga);
        self.marca(Caixa::Garra);
    }
    #[track_caller]
    pub fn arma(&mut self) {
        self.confirma();
        self.clica(Gesto::Arma);
        self.espera(3.0, |m| m.v().b_inicia.liga);
    }
    #[track_caller]
    pub fn arma_e_inicia(&mut self) {
        self.arma();
        assert!(self.v().por_cima);
        self.clica(Gesto::Inicia);
        self.espera(2.0, |m| m.fase() == Some(5));
    }

    /// No comando e com o teste feito.
    #[track_caller]
    pub fn testada(t3: bool) -> Mesa {
        let mut m = Mesa::nova(t3);
        m.comanda();
        m.faz_teste();
        m
    }
    /// Em sessão, com a corrente em zero, nos canais 1 e 2.
    #[track_caller]
    pub fn pronta(toque: bool, campos: Campos) -> Mesa {
        let mut m = Mesa::testada(false);
        m.clica(Gesto::Inclui(2, true));
        m.clica(Gesto::PorToque(toque));
        m.digita(campos);
        m.arma_e_inicia();
        m.anda(0.3);
        m
    }
    /// Com 5 mA no canal 1, de clique em clique.
    #[track_caller]
    pub fn pulsa() -> Mesa {
        let mut m = Mesa::testada(false);
        m.arma_e_inicia();
        for _ in 0..9 {
            m.espera(2.0, |m| m.canal(1).mais);
            m.corrente(1, Ajuste::Mais);
        }
        m.anda(1.0);
        assert_eq!(m.canal(1).valor, "5,0 mA");
        assert_eq!(m.canal(1).aviso.texto, "não dá para saber se há carga");
        m
    }

    /// T3 no comando e testada, com um perfil que já aprendeu estes movimentos, e o ensaio por toque nos canais 1 e 2.
    #[track_caller]
    pub fn t3(aprendidos: &[&str], campos: Campos) -> Mesa {
        Mesa::t3_com(None, aprendidos, campos)
    }
    /// A mesma, com os canais e o modo de um estudo.
    #[track_caller]
    pub fn t3_com(estudo: Option<&str>, aprendidos: &[&str], campos: Campos) -> Mesa {
        let mut m = Mesa::nova(true);
        m.outra_janela_guarda("Pessoa A", aprendidos);
        m.comanda();
        m.faz_teste();
        match estudo {
            Some(codigo) => m.estudo(codigo, 0, None),
            None => {
                m.clica(Gesto::Inclui(2, true));
                m.clica(Gesto::PorToque(true));
            }
        }
        m.digita(TEMPOS_T3);
        m.digita(campos);
        m
    }
    #[track_caller]
    pub fn t3_armada(aprendidos: &[&str], campos: Campos) -> Mesa {
        let mut m = Mesa::t3(aprendidos, campos);
        m.arma();
        m
    }
    #[track_caller]
    pub fn t3_em_sessao(aprendidos: &[&str], campos: Campos) -> Mesa {
        let mut m = Mesa::t3(aprendidos, campos);
        m.arma_e_inicia();
        m.anda(0.3);
        m
    }

    // ---- o arquivo de perfis ----

    /// O que está gravado, lido de novo, como faz outra janela deste programa.
    pub fn perfis(&self) -> Perfis {
        Perfis::abre(self.pasta.caminho().join("perfis"))
    }
    /// Outra janela cria um perfil que já aprendeu estes movimentos.
    pub fn outra_janela_guarda(&self, nome: &str, aprendidos: &[&str]) {
        let mut outra = self.perfis();
        outra.cria(nome, false).expect("o perfil se cria");
        let id = outra.atual.expect("o novo fica escolhido");
        for qual in aprendidos {
            outra.guarda(id, qual, ponto(), false).expect("o ponto se guarda");
        }
    }
    /// O ponto gravado deste movimento, no perfil escolhido.
    #[track_caller]
    pub fn ponto_gravado(&self, qual: &str) -> i32 {
        let p = self.perfis();
        p.escolhido().expect("há um perfil escolhido no arquivo").pontos[qual].gatilho
    }
    /// O que é da pessoa fica neste computador: nem o nome do perfil nem os pontos vão para a placa ou para o registro.
    /// Pelo cabo só passa o que a placa precisa para ler o sinal: canais, ponto e tempo.
    #[track_caller]
    pub fn nada_da_pessoa(&self) {
        for x in self.cabo.mandou() {
            let dados = &x.quadro.dados;
            assert!(!dados.windows(6).any(|w| w == b"Pessoa"), "o nome foi para a placa");
            match x.quadro.tipo {
                q::ESCUTAR => assert_eq!(dados.len(), 9),
                q::ENSINAR => assert_eq!(dados.len(), 5),
                _ => {}
            }
        }
        for trecho in ["Pessoa", "µV", "vezes o repouso", "do ponto"] {
            assert_eq!(self.disse(trecho), 0, "{trecho}\n{}", self.registro());
        }
    }
    /// Cria um perfil pela tela.
    #[track_caller]
    pub fn novo_perfil(&mut self, nome: &str) {
        self.clica(Gesto::NovoPerfil);
        self.clica(Gesto::NomePerfil(nome.into()));
        self.clica(Gesto::GuardaPerfil);
        let l = self.leitor();
        assert_eq!((l.perfis.itens[l.perfis.escolhido].as_str(), l.nomeando), (nome, false));
    }
}

/// Nada na caixa da T3 está aceso.
pub fn leitor_apagado(l: &VistaLeitor) -> bool {
    let botoes = [&l.b_novo, &l.b_apaga, &l.b_guarda, &l.b_desiste];
    let movimentos = l.movimentos.iter().flat_map(|m| [&m.aprende, &m.prova, &m.facil, &m.dificil]);
    !l.esforco.liga
        && !l.tempos.iter().any(|t| t.liga)
        && !l.perfis.liga
        && !l.nome.liga
        && !botoes.into_iter().chain(movimentos).any(|b| b.liga)
}

/// A janela não tem como mandar este gesto agora. A linha do perfil e a do nome ficam uma no lugar da outra, e a alça só vem para a mão com a barra acesa.
pub fn impossivel(v: &Vista, g: &Gesto) -> bool {
    let nomeando = v.leitor.as_ref().is_some_and(|l| l.nomeando);
    match *g {
        Gesto::EscolhePerfil(_) | Gesto::NovoPerfil | Gesto::ApagaPerfil => nomeando,
        Gesto::NomePerfil(_) | Gesto::GuardaPerfil | Gesto::DesistePerfil => !nomeando,
        Gesto::Pega(canal) => !v.canais[canal - 1].barra.pode,
        _ => false,
    }
}

/// Um gesto de cada controle, com cada valor que interessa. Fechar a janela fica de fora.
pub fn todos_os_gestos() -> Vec<Gesto> {
    let caixas = [Caixa::Vazias, Caixa::Carga, Caixa::Garra];
    let escolhas = [Dialogo::Chave, Dialogo::Sequencia, Dialogo::Programas];
    let campos = Campo::VALORES.into_iter().chain((1..=3).map(Campo::Inicio));
    let mut g = vec![
        Gesto::Parar,
        Gesto::Esc { repetida: false },
        Gesto::Esc { repetida: true },
        Gesto::ListaPortas,
        Gesto::EscolhePorta(0),
        Gesto::EscolhePorta(1),
        Gesto::AbreOuFecha,
        Gesto::Arquivo(None),
        Gesto::Arquivo(Some("ensaio.txt".into())),
        Gesto::NaoAbriu,
        Gesto::Estudo(None),
        Gesto::Estudo(Some(Escolhido { codigo: "stowe".into(), etapa: 0, fase: Some(150) })),
        Gesto::Comanda,
        Gesto::Testa,
        Gesto::Arma,
        Gesto::Inicia,
        Gesto::Reconhece,
        Gesto::PorToque(true),
        Gesto::PorToque(false),
        Gesto::Contrai(Toque::Todos),
        Gesto::Contrai(Toque::Soltar),
        Gesto::Frente(true),
        Gesto::PeloEsforco(true),
        Gesto::PeloEsforco(false),
        Gesto::EscolhePerfil(0),
        Gesto::EscolhePerfil(1),
        Gesto::NovoPerfil,
        Gesto::NomePerfil("Pessoa C".into()),
        Gesto::GuardaPerfil,
        Gesto::DesistePerfil,
        Gesto::ApagaPerfil,
    ];
    g.extend(escolhas.map(Gesto::Pede));
    g.extend(caixas.iter().flat_map(|&c| [Gesto::Marca(c, true), Gesto::Marca(c, false)]));
    g.extend(campos.map(|c| Gesto::Digita(c, "1".into())));
    g.extend(perfis::JANELAS.map(Gesto::Tempo));
    for canal in 1..=3 {
        g.extend([Gesto::Inclui(canal, true), Gesto::Inclui(canal, false)]);
        g.extend([Ajuste::Zerar, Ajuste::Menos, Ajuste::Mais].map(|a| Gesto::Corrente(canal, a)));
        g.extend([Gesto::Pega(canal), Gesto::Leva(canal, 900), Gesto::Larga(canal), Gesto::Desiste(canal)]);
        let i = canal - 1;
        g.extend([Gesto::Contrai(Toque::Movimento(i)), Gesto::Aprende(i), Gesto::Prova(i)]);
        g.extend([Gesto::Facilita(i), Gesto::Dificulta(i)]);
    }
    g
}

/// O controle deste gesto está aceso e à vista? O que não é um controle vale sempre.
pub fn aceso(v: &Vista, g: &Gesto) -> bool {
    let leitor = v.leitor.as_ref();
    let movimento = |i: usize| leitor.map(|l| &l.movimentos[i]).filter(|m| m.mostra);
    // a linha do perfil e a do nome ficam uma no lugar da outra
    let perfil = leitor.filter(|l| !l.nomeando);
    let nome = leitor.filter(|l| l.nomeando);
    match *g {
        Gesto::Parar
        | Gesto::Esc { .. }
        | Gesto::Arquivo(_)
        | Gesto::NaoAbriu
        | Gesto::Estudo(_)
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
        Gesto::Digita(Campo::Inicio(n), _) => v.inicio[n - 1].liga,
        Gesto::Digita(campo, _) => v.campos[campo.lugar()].liga,
        Gesto::Inclui(n, _) => v.inclui[n - 1].liga,
        Gesto::PorToque(_) => v.toque.liga,
        Gesto::Corrente(n, Ajuste::Zerar) => v.canais[n - 1].zera,
        Gesto::Corrente(n, Ajuste::Menos) => v.canais[n - 1].menos,
        Gesto::Corrente(n, Ajuste::Mais) => v.canais[n - 1].mais,
        Gesto::Pega(n) => v.canais[n - 1].barra.pode,
        Gesto::Contrai(Toque::Movimento(i)) => v.b_toque[i].mostra && v.b_toque[i].liga,
        Gesto::Contrai(Toque::Todos) => v.b_todos.liga,
        Gesto::Contrai(Toque::Soltar) => v.b_solta.liga,
        Gesto::PeloEsforco(_) => leitor.is_some_and(|l| l.esforco.liga),
        Gesto::Tempo(s) => {
            let lugar = perfis::JANELAS.iter().position(|x| *x == s);
            leitor.zip(lugar).is_some_and(|(l, i)| l.tempos[i].liga)
        }
        Gesto::EscolhePerfil(_) => perfil.is_some_and(|l| l.perfis.liga),
        Gesto::NovoPerfil => perfil.is_some_and(|l| l.b_novo.liga),
        Gesto::ApagaPerfil => perfil.is_some_and(|l| l.b_apaga.liga),
        Gesto::NomePerfil(_) => nome.is_some_and(|l| l.nome.liga),
        Gesto::GuardaPerfil => nome.is_some_and(|l| l.b_guarda.liga),
        Gesto::DesistePerfil => nome.is_some_and(|l| l.b_desiste.liga),
        Gesto::Aprende(i) => movimento(i).is_some_and(|m| m.aprende.liga),
        Gesto::Prova(i) => movimento(i).is_some_and(|m| m.prova.liga),
        Gesto::Facilita(i) => movimento(i).is_some_and(|m| m.facil.liga),
        Gesto::Dificulta(i) => movimento(i).is_some_and(|m| m.dificil.liga),
    }
}
