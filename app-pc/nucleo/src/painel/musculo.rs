//! Placa T3: o perfil da pessoa, o aprendizado e a contração pelo esforço. Com a T2 nada disto existe.

use super::{Efeito, Painel};
use crate::ligacao::{APRENDEU, Dono, Leitura, Lendo, NAO_APRENDEU, Pedido, TEMPO, fase};
use crate::perfis::{self, JANELA, MAXIMO, Perfil, Perfis, Ponto};
use crate::textos;
use std::collections::HashMap;
use std::path::PathBuf;

/// um clique duplo não abre e fecha uma leitura, nem apaga um perfil, e o clique de fechar que chegou tarde não abre outra
const GUARDA_S: f64 = 0.7;
/// quanto tempo o segundo clique de apagar vale
pub(super) const APAGA_S: f64 = 5.0;

pub(super) struct Musculo {
    /// uma placa T3 se apresentou nesta porta
    pub tem: bool,
    /// lidos quando a primeira aparece
    pub perfis: Option<Perfis>,
    pasta: PathBuf,
    /// "Contrair pelo esforço"
    pub esforco: bool,
    pub esforco_liga: bool,
    /// como acabou a última leitura
    pub recado: String,
    /// hora do clique que abriu a leitura de agora, e hora em que a última acabou
    abriu: f64,
    fechou: f64,
    /// de que perfil e movimento ela é
    de_quem: Option<(u64, String)>,
    /// por movimento, as vezes seguidas em que o tempo acabou, e se em cada uma o sinal já tinha chegado ao ponto
    seguidos: HashMap<String, Vec<bool>>,
    /// hora do primeiro clique em "Apagar"
    pub apagar: Option<f64>,
    /// o campo do nome está no lugar da lista
    pub nomeando: bool,
    pub nome: String,
}

impl Musculo {
    pub fn novo(pasta: PathBuf) -> Musculo {
        Musculo {
            tem: false,
            perfis: None,
            pasta,
            esforco: false,
            esforco_liga: false,
            recado: String::new(),
            abriu: -9.0,
            fechou: -9.0,
            de_quem: None,
            seguidos: HashMap::new(),
            apagar: None,
            nomeando: false,
            nome: String::new(),
        }
    }
    pub fn lista(&self) -> &[Perfil] {
        self.perfis.as_ref().map_or(&[], |p| &p.lista)
    }
}

/// Um movimento do ensaio, com o que o perfil escolhido sabe dele.
pub(super) struct Movimento {
    pub nome: String,
    pub canais: Vec<usize>,
    pub ponto: Option<Ponto>,
    /// todos os canais dele estão no ensaio
    pub dentro: bool,
}

impl Painel {
    /// Uma placa T3 se apresentou, ou a porta fechou.
    pub(super) fn poe_leitor(&mut self, sim: bool) {
        if sim {
            self.le_perfis();
        }
        self.musculo.tem = sim;
        self.musculo.esforco = false;
        self.musculo.recado.clear();
        self.nomeia(false);
        // na mesma abertura do programa a próxima placa pode ser uma T2
        let (de, para) = if sim { ("T2", "T3") } else { ("T3", "T2") };
        self.titulo = self.titulo.replacen(de, para, 1);
    }

    /// A cada vez que a caixa aparece: outra janela deste programa pode ter mudado o arquivo.
    fn le_perfis(&mut self) {
        let p = match self.musculo.perfis.take() {
            Some(mut p) => {
                p.atualiza();
                p
            }
            None => Perfis::abre(self.musculo.pasta.clone()),
        };
        if p.estragado {
            let vazia = if p.lista.is_empty() { ", e comecei com a lista vazia" } else { "" };
            self.avisa(
                &format!("Não consegui entender o arquivo de perfis{vazia}. O arquivo não foi apagado: ele muda de nome quando um perfil novo é guardado."),
                true,
            );
        }
        if p.preso {
            self.avisa(
                "Não consegui abrir o arquivo de perfis: outro programa pode estar com ele. Não mexi nele. Para tentar de novo, feche a porta e abra outra vez.",
                true,
            );
        }
        self.musculo.perfis = Some(p);
    }

    pub(super) fn pelo_esforco(&self) -> bool {
        self.musculo.tem && self.musculo.esforco
    }
    pub(super) fn pode_fechar(&self) -> bool {
        self.l.pedido.as_ref().is_some_and(|p| !p.largou)
            && self.cabo.agora() - self.musculo.abriu >= GUARDA_S
    }
    pub(super) fn acaba_de_fechar(&self) -> bool {
        self.cabo.agora() - self.musculo.fechou < GUARDA_S
    }
    /// Nada é lido nem vai ser: dá para mexer no perfil e nos pontos.
    pub(super) fn livre(&self) -> bool {
        self.l.pedido.is_none() && !self.l.toque_espera()
    }
    /// Dá para trocar de perfil, criar e apagar.
    pub(super) fn troca(&self) -> bool {
        self.livre() && !self.energia() && self.cabo.seq.is_none()
    }

    pub(super) fn perfil(&self) -> Option<&Perfil> {
        self.musculo.perfis.as_ref()?.escolhido()
    }
    fn qual(&self, canais: &[usize]) -> String {
        perfis::chave(self.ensaio.codigo(), canais)
    }
    pub(super) fn ponto_de(&self, canais: &[usize]) -> Option<Ponto> {
        self.perfil()?.pontos.get(&self.qual(canais)).copied()
    }
    pub(super) fn movimentos(&self) -> Vec<Movimento> {
        let completa = |(nome, canais): (String, Vec<usize>)| Movimento {
            ponto: self.ponto_de(&canais),
            dentro: canais.iter().all(|c| self.ensaio.inclui[c - 1]),
            nome,
            canais,
        };
        self.ensaio.movimentos().into_iter().map(completa).collect()
    }
    /// A última leitura foi deste movimento.
    pub(super) fn e_o_ultimo_lido(&self, m: &Movimento) -> bool {
        self.musculo.de_quem.as_ref().is_some_and(|(_, qual)| *qual == self.qual(&m.canais))
    }
    /// Os canais do botão neste lugar. Vazio: o programa tem menos movimentos.
    pub(super) fn canais_de(&self, i: usize) -> Vec<usize> {
        self.ensaio.movimentos().into_iter().nth(i).map_or(vec![], |m| m.1)
    }

    // ---- leituras ----

    fn comeca(&mut self, canais: &[usize]) {
        let qual = self.qual(canais);
        self.musculo.de_quem = self.perfil().map(|p| (p.id, qual));
        self.musculo.abriu = self.cabo.agora();
        self.musculo.recado.clear();
    }
    /// O mesmo botão fecha o que abriu, mas não num clique duplo.
    fn cancela(&mut self) {
        if self.pode_fechar() {
            self.l.cancela(&mut self.cabo);
        }
    }
    /// O botão de um movimento. Pelo esforço ele abre uma janela de escuta, e o segundo clique fecha. Movimento sem ponto aprendido contrai na hora, como sempre.
    pub(super) fn contrai(&mut self, canais: &[usize]) {
        self.encerra("a pessoa pediu uma contração");
        if self.l.pedido.is_some() {
            return self.cancela();
        }
        let ponto = self.ponto_de(canais).filter(|_| self.pelo_esforco());
        let (Some(ponto), Some(janela)) = (ponto, self.perfil().map(|p| p.janela)) else {
            self.musculo.recado.clear();
            self.l.toca(&mut self.cabo, canais);
            return;
        };
        self.comeca(canais);
        let subia = self.l.subindo();
        if self.l.escuta(&mut self.cabo, canais, &ponto, janela) && subia {
            self.avisa(
                "A corrente parou de subir: o esforço não muda a corrente. Para subir, use a barra ou \"+\" durante a contração.",
                false,
            );
        }
    }
    /// Aprender ou provar, com a placa armada. O teclado vai para o PARAR TUDO: um Enter preso não abre outra.
    pub(super) fn le(&mut self, i: usize, tipo: Lendo) {
        self.efeito(Efeito::FocoNoParar);
        if self.l.pedido.is_some() {
            return self.cancela();
        }
        let canais = self.canais_de(i);
        self.comeca(&canais);
        if tipo == Lendo::Aprende {
            self.l.ensina(&mut self.cabo, &canais);
        } else if let (Some(ponto), Some(p)) = (self.ponto_de(&canais), self.perfil()) {
            let janela = p.janela;
            self.l.prova(&mut self.cabo, &canais, &ponto, janela);
        }
    }
    pub(super) fn trata_acabadas(&mut self) {
        for (pedido, leitura) in std::mem::take(&mut self.cabo.acabadas) {
            self.acabou(&pedido, leitura);
        }
    }
    /// Um aprendizado ou uma janela de escuta acabou, e isto diz como. Nada abre outra: só o próximo clique.
    fn acabou(&mut self, p: &Pedido, x: Option<Leitura>) {
        self.musculo.fechou = self.cabo.agora();
        let Some((perfil, qual)) = self.musculo.de_quem.clone() else { return };
        let ponto = p.ponto.map_or(1, |x| x.gatilho);
        let vezes = self.musculo.seguidos.entry(qual.clone()).or_default();
        match x.filter(|x| x.fim == TEMPO) {
            Some(x) => vezes.push(x.pico >= ponto),
            None => vezes.clear(),
        }
        let (seguidos, tenso) = (vezes.len(), vezes.contains(&true));

        self.musculo.recado = match x {
            None => textos::NAO_SOUBE.into(),
            Some(x) if matches!(x.fim, APRENDEU | NAO_APRENDEU) => {
                let quando = self.cabo.calendario.agora();
                let novo = perfis::aprendido(&x, &p.canais, quando).filter(|_| x.fim == APRENDEU);
                match novo {
                    Some(novo) => {
                        let antes = self.musculo.lista().iter().find(|p| p.id == perfil);
                        let antes = antes.and_then(|p| p.pontos.get(&qual));
                        let diferente = antes.is_some_and(|x| x.bem_diferente(&novo));
                        self.grava(|p, espera| p.guarda(perfil, &qual, novo, espera));
                        textos::aprendi(novo.esforco, novo.repouso, novo.canal + 1, diferente)
                    }
                    None => {
                        let canais = p.canais.iter().map(|c| (*c, x.canais[c - 1].qualidade));
                        textos::nao_aprendi(&canais.collect::<Vec<_>>())
                    }
                }
            }
            Some(x) => textos::fim(x.fim, p.tipo == Lendo::Prova, x.pico, ponto, seguidos, tenso),
        };
    }
    pub(super) fn muda_modo(&mut self, sim: bool) {
        self.musculo.esforco = sim;
        // desmarcar com uma escuta aberta fecha ela
        if !sim {
            self.l.cancela(&mut self.cabo);
        }
        self.musculo.recado.clear();
        self.efeito(Efeito::FocoNoParar);
    }

    // ---- perfis ----

    /// Muda os perfis e grava, ou deixa para depois da sessão: com ela ligada, um disco lento prenderia a janela, e o PARAR TUDO junto. Devolve por que um nome não serve.
    /// Nada do perfil vai para o registro: nem o nome, nem os pontos.
    pub(super) fn grava(
        &mut self,
        muda: impl FnOnce(&mut Perfis, bool) -> Result<(), perfis::Erro>,
    ) -> Option<String> {
        let espera = self.em_sessao();
        match muda(self.musculo.perfis.as_mut()?, espera) {
            Ok(()) => None,
            Err(perfis::Erro::Nome(porque)) => Some(porque),
            Err(perfis::Erro::Disco(_)) => {
                self.avisa(
                    "Não consegui guardar os perfis neste computador. O que mudou vale até fechar esta janela.",
                    true,
                );
                None
            }
        }
    }
    /// Com energia, o teclado volta para o PARAR TUDO.
    fn foco_com_energia(&mut self) {
        if self.energia() {
            self.efeito(Efeito::FocoNoParar);
        }
    }
    pub(super) fn muda_janela(&mut self, segundos: u8) {
        self.grava(|p, espera| p.janela(segundos, espera));
        self.foco_com_energia();
    }
    /// Só o clique da pessoa muda o ponto.
    pub(super) fn ajusta(&mut self, i: usize, como: fn(&Ponto) -> Ponto) {
        let canais = self.canais_de(i);
        let (Some(ponto), Some(perfil)) = (self.ponto_de(&canais), self.perfil().map(|p| p.id)) else {
            return;
        };
        let qual = self.qual(&canais);
        self.musculo.seguidos.remove(&qual);
        self.musculo.recado.clear();
        self.grava(|p, espera| p.guarda(perfil, &qual, como(&ponto), espera));
        self.foco_com_energia();
    }
    fn outro_perfil(&mut self) {
        self.musculo.recado.clear();
        self.musculo.seguidos.clear();
        self.musculo.apagar = None;
    }
    pub(super) fn escolhe_perfil(&mut self, i: usize) {
        self.grava(|p, espera| p.escolhe(i.checked_sub(1), espera));
        self.outro_perfil();
    }
    /// Em dois cliques, com um tempo entre eles: nem clique duplo nem Enter preso apagam.
    pub(super) fn apaga_perfil(&mut self) {
        let t = self.cabo.agora();
        let antes = self.musculo.apagar.replace(t);
        if antes.is_some_and(|antes| (GUARDA_S..APAGA_S).contains(&(t - antes))) {
            self.grava(Perfis::apaga);
            self.outro_perfil();
        }
    }
    /// Troca a linha do perfil pelo campo do nome, no mesmo lugar, e de volta.
    pub(super) fn nomeia(&mut self, sim: bool) {
        if sim && self.musculo.lista().len() >= MAXIMO {
            self.musculo.recado = format!("Já há {MAXIMO} perfis. Apague um para criar outro.");
            return;
        }
        let m = &mut self.musculo;
        if sim == m.nomeando {
            return;
        }
        (m.nomeando, m.apagar) = (sim, None);
        m.recado.clear();
        m.nome.clear();
        self.efeito(if sim { Efeito::FocoNoNome } else { Efeito::FocoNoParar });
    }
    pub(super) fn cria_perfil(&mut self) {
        let nome = self.musculo.nome.clone();
        if let Some(porque) = self.grava(|p, espera| p.cria(&nome, espera)) {
            self.musculo.recado = porque;
            return self.efeito(Efeito::FocoNoNome);
        }
        self.nomeia(false);
        self.outro_perfil();
    }

    /// O que muda na caixa sem ninguém clicar.
    pub(super) fn arruma_leitor(&mut self) {
        let e = self.l.estado;
        // na mesma sessão, uma notícia atrasada não troca o modo por baixo da mão da pessoa
        if e.is_some() || !self.no_comando() || self.l.parada.is_some() {
            let sabe = || self.movimentos().iter().any(|m| m.ponto.is_some() && m.dentro);
            let le = self.por_toque() && e.is_some_and(|e| e.leitor);
            self.musculo.esforco_liga = le && self.cabo.seq.is_none() && sabe();
            // apagada, desmarca
            self.musculo.esforco &= self.musculo.esforco_liga;
        }
        let t = self.cabo.agora();
        self.musculo.apagar = self.musculo.apagar.filter(|quando| t - quando < APAGA_S);
        if self.musculo.nomeando && !self.troca() {
            self.nomeia(false);
        }
    }

    /// O que falta para usar a leitura, enquanto não há recado.
    pub(super) fn proximo_passo(&self, movimentos: &[Movimento]) -> String {
        let (e, no_comando, energia) = (self.l.estado, self.no_comando(), self.energia());
        let sabe = movimentos.iter().any(|m| m.ponto.is_some() && m.dentro);
        let texto = match e {
            // trocaram a placa sem fechar a porta
            Some(e) if !e.leitor => "A placa que está neste cabo não lê o músculo.",
            // é o celular que comanda
            _ if energia && !no_comando => "",
            _ if self.perfil().is_none() && energia => {
                "Nenhum perfil escolhido. Para aprender, pare tudo, crie ou escolha um perfil e arme de novo."
            }
            _ if self.perfil().is_none() => {
                "Crie ou escolha um perfil: é nele que fica o que a placa aprender."
            }
            None => "",
            _ if self.l.parada.is_some() || self.l.velho() || self.cabo.seq.is_some() => "",
            _ if self.pelo_esforco() => "Clique no movimento, relaxe e espere \"Faça força\".",
            _ if self.por_toque() && sabe => {
                "Marque \"Contrair pelo esforço\" para o botão do movimento esperar a força."
            }
            _ if self.por_toque() => {
                "Nada aprendido neste perfil para este ensaio: os botões contraem por toque. Para aprender, pare e arme de novo."
            }
            Some(e) if no_comando && e.fase == fase::ARMADA && e.por_toque && sabe => {
                "Clique em \"Aprender\" no movimento. Nada contrai enquanto a placa aprende. \"Provar\" mostra se o esforço passa do ponto, também sem contrair."
            }
            Some(e) if no_comando && e.fase == fase::ARMADA && e.por_toque => {
                "Clique em \"Aprender\" no movimento. Nada contrai enquanto a placa aprende."
            }
            Some(e) if no_comando && matches!(e.fase, fase::ARMADA | fase::LIGADA) => {
                "Só em ensaio por toque a placa lê o músculo. Pare, marque \"Por toque\" no ensaio e arme de novo."
            }
            Some(_) => {
                let mut falta = vec![];
                if self.ensaio.arquivo.is_some() {
                    falta.push("tire a sequência");
                }
                if !self.ensaio.toque {
                    falta.push("marque \"Por toque\" no ensaio");
                }
                falta.push("arme a placa");
                return format!("Para aprender ou provar: {}.", crate::programas::lista(&falta));
            }
        };
        texto.into()
    }

    /// JANELA, se nenhum perfil está escolhido.
    pub(super) fn janela(&self) -> u8 {
        self.perfil().map_or(JANELA, |p| p.janela)
    }
}
