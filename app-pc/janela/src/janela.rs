//! A janela. Só desenha a `Vista`, manda um `Gesto` por coisa que a pessoa faz e cumpre os `Efeito`s: quem decide é o painel.
//!
//! Tudo corre na linha da janela, também o tique e o cabo. Se ela travar, os sinais de vida param e a placa desarma sozinha.

use crate::barra::{Arrasto, Mao};
use crate::controles::{self, faixa, texto};
use crate::estudos::{Estudos, Levou};
use crate::lista::{Aberta, Lugares};
use crate::registro::Registro;
use crate::sistema::{Escolha, Sistema, Windows};
use crate::{panico, tema};
use gpui_kit::assets::Assets;
use gpui_kit::base;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::fichas::Escolhido;
use nucleo::painel::{Campo, CorDoParar, Dialogo, Efeito, Gesto, NaPlaca, Painel, Vista};
use nucleo::perfis;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// de quanto em quanto tempo o painel anda
const VOLTA: Duration = Duration::from_millis(20);
/// O bastante para a T2. Os poucos pontos que faltarem numa escala da tela vêm de `vai_crescer`.
pub const TAMANHO: Size<Pixels> = size(px(1040.), px(912.));
/// Daqui em diante a caixa da T3 fica ao lado das outras, que não perdem nada da largura que têm em `TAMANHO`.
pub const LARGA: Pixels = px(1642.);
/// Mais estreita, algum texto se cortaria.
const MENOR: Size<Pixels> = size(TAMANHO.width, px(520.));
/// Por fora do conteúdo vão a barra do título e as bordas.
const POR_FORA: Size<Pixels> = size(px(16.), px(48.));
const MARGEM: Pixels = px(14.);
/// três linhas inteiras, com a margem de baixo
const ALTO_DO_REGISTRO: Pixels = px(90.);

/// Quem decide: o painel, ou um de mentira nos testes.
pub trait Decide {
    fn faz(&mut self, gesto: Gesto) -> bool;
    fn tique(&mut self, esc: bool);
    fn vista(&self) -> &Vista;
    fn registro(&self) -> &[String];
    fn efeitos(&mut self) -> Vec<Efeito>;
    fn escrevendo(&mut self, campo: Option<Campo>);
    fn energia(&self) -> bool;
    fn defeito(&self) -> bool;
    fn estudo(&self) -> Option<&str>;
    fn quebrou(&mut self, texto: &str);
}

impl Decide for Painel {
    fn faz(&mut self, gesto: Gesto) -> bool {
        self.faz(gesto)
    }
    fn tique(&mut self, esc: bool) {
        self.tique(esc)
    }
    fn vista(&self) -> &Vista {
        self.vista()
    }
    fn registro(&self) -> &[String] {
        self.registro()
    }
    fn efeitos(&mut self) -> Vec<Efeito> {
        self.efeitos()
    }
    fn escrevendo(&mut self, campo: Option<Campo>) {
        self.escrevendo(campo)
    }
    fn energia(&self) -> bool {
        self.energia()
    }
    fn defeito(&self) -> bool {
        self.defeito()
    }
    fn estudo(&self) -> Option<&str> {
        self.estudo()
    }
    fn quebrou(&mut self, texto: &str) {
        self.quebrou(texto)
    }
}

/// Um controle do último desenho.
pub(crate) struct Controle {
    pub foco: FocusHandle,
    pub liga: bool,
    /// O que o Enter faz, ao descer: preso, ele repete, como nos botões do Windows.
    pub enter: Option<Gesto>,
}

pub struct Janela {
    painel: Rc<RefCell<dyn Decide>>,
    sistema: Rc<dyn Sistema>,
    /// o que está na tela
    pub(crate) vista: Rc<Vista>,
    parar: FocusHandle,
    pub(crate) focos: HashMap<ElementId, FocusHandle>,
    pub(crate) controles: Vec<Controle>,
    /// os do ensaio, na ordem de `Campo::lugar`
    pub(crate) campos: Vec<(Campo, Entity<InputState>)>,
    pub(crate) nome: Entity<InputState>,
    pub(crate) arrastos: [Arrasto; 3],
    pub(crate) lista: Option<Aberta>,
    pub(crate) lugares: Lugares,
    pub(crate) rola: ScrollHandle,
    registro: Registro,
    /// a do Windows, aberta por cima desta janela
    escolha: Option<Escolha>,
    /// a página dos programas, no lugar do meio
    estudos: Option<Entity<Estudos>>,
    na_frente: bool,
    /// Chegou um Esc, e quem sabe se ele é repetição ainda não o viu.
    esc: bool,
    /// O desenho do meio deu defeito, e não se tenta de novo.
    sem_meio: bool,
    /// A caixa da T3 já fez a janela crescer. Dali em diante o tamanho é o que a pessoa quiser.
    cresceu: bool,
    lugar: Bounds<Pixels>,
    /// O controle em que o mouse desceu e ainda não subiu, aceso desde então. O gpui guarda um clique pela metade, e o terminaria com um soltar vindo de outro lugar.
    apertado: Option<ElementId>,
    _ouve: Vec<Subscription>,
    _volta: Task<()>,
}

/// O programa inteiro: a janela de verdade, para este painel, até ela fechar. `depois` é chamado com ela aberta.
pub fn roda(
    painel: impl Decide + 'static,
    depois: impl FnOnce(AnyWindowHandle, Entity<Janela>, &mut App) + 'static,
) {
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        tema::instala(cx);
        let painel: Rc<RefCell<dyn Decide>> = Rc::new(RefCell::new(painel));
        panico::instala(&painel);
        let opcoes = opcoes(&painel.borrow().vista().titulo, cx);
        let abriu = gpui_kit::open_window(opcoes, cx, move |window, cx| {
            let sistema = Windows::da(window).expect("toda janela daqui é do Windows");
            sistema.ao_desligar({
                let painel = painel.clone();
                move || fecha_a_forca(&painel)
            });
            cx.new(|cx| Janela::nova(painel, Rc::new(sistema), window, cx))
        });
        cx.spawn(async move |cx| match abriu.await {
            Ok((aberta, janela)) => cx.update(|cx| depois(aberta, janela, cx)),
            Err(e) => {
                panico::diz(&format!("A janela não abriu: {e:#}"));
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// Os perfis da pessoa ficam na conta dela no Windows, e nunca na pasta do projeto.
pub fn pasta_de_perfis() -> PathBuf {
    let da_conta = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("USERPROFILE"));
    PathBuf::from(da_conta.unwrap_or_default()).join("FES-3-CH")
}

/// No meio da tela, do tamanho que couber nela.
fn opcoes(titulo: &str, cx: &App) -> WindowOptions {
    let cabe = cx.primary_display().map(|d| d.visible_bounds().size - POR_FORA);
    let tamanho = cabe.map_or(TAMANHO, |cabe| TAMANHO.min(&cabe));
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, tamanho, cx)),
        window_min_size: Some(MENOR),
        titlebar: Some(TitlebarOptions { title: Some(titulo.to_string().into()), ..Default::default() }),
        is_minimizable: false,
        ..Default::default()
    }
}

/// O Windows não espera. Vale também com a janela ocupada, porque o painel não está.
fn fecha_a_forca(painel: &RefCell<dyn Decide>) {
    if let Ok(mut painel) = painel.try_borrow_mut() {
        painel.faz(Gesto::Fecha { veto: false });
    }
}

impl Janela {
    pub fn nova(
        painel: Rc<RefCell<dyn Decide>>,
        sistema: Rc<dyn Sistema>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Janela {
        let mut ouve = vec![];
        let campos = Campo::VALORES.into_iter().chain((1..=3).map(Campo::Inicio)).map(|campo| {
            let texto = campo_novo(None, window, cx);
            ouve.push(cx.subscribe_in(&texto, window, move |this, texto, e, window, cx| {
                if let InputEvent::Change = e {
                    let texto = texto.read(cx).value().to_string();
                    this.faz(Gesto::Digita(campo, texto), window, cx);
                }
            }));
            (campo, texto)
        });
        let campos = campos.collect();
        let nome = campo_novo(Some(perfis::LETRAS), window, cx);
        ouve.push(cx.subscribe_in(&nome, window, |this, nome, e, window, cx| {
            if let InputEvent::Change = e {
                let nome = nome.read(cx).value().to_string();
                this.faz(Gesto::NomePerfil(nome), window, cx);
            }
        }));
        ouve.push(ouve_o_esc(window, cx));
        ouve.push(cx.observe_window_activation(window, Self::mudou_a_frente));
        ouve.push(cx.observe_window_bounds(window, |this, window, cx| {
            // O gpui também avisa quando a janela só veio para a frente, e o clique que a traz pode ser o que pega a alça.
            let lugar = window.bounds();
            let era = std::mem::replace(&mut this.lugar, lugar);
            if era != lugar {
                // andou ou mudou de tamanho: o caminho da mão não vale mais
                (1..=3).for_each(|canal| this.perde(canal, window, cx));
            }
            if era.size != lugar.size {
                // as linhas do registro se quebram noutro lugar
                this.registro.vai_ao_fim(cx);
            }
        }));
        // o controle que tinha o teclado saiu da tela
        ouve.push(cx.on_focus_lost(window, |this, window, cx| window.focus(&this.parar, cx)));
        ouve.push(cx.on_app_quit(|this, _| {
            fecha_a_forca(&this.painel);
            async {}
        }));
        let eu = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            eu.update(cx, |this, cx| this.faz(Gesto::Fecha { veto: true }, window, cx)).unwrap_or(true)
        });

        let parar = cx.focus_handle();
        window.focus(&parar, cx);
        let mut janela = Janela {
            painel,
            sistema,
            vista: Rc::default(),
            parar,
            focos: HashMap::new(),
            controles: vec![],
            campos,
            nome,
            arrastos: Default::default(),
            lista: None,
            lugares: Lugares::default(),
            rola: ScrollHandle::new(),
            registro: Registro::novo(window, cx),
            escolha: None,
            estudos: None,
            na_frente: true,
            esc: false,
            sem_meio: false,
            cresceu: false,
            lugar: window.bounds(),
            apertado: None,
            _ouve: ouve,
            _volta: cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(VOLTA).await;
                    if this.update_in(cx, |this, window, cx| this.tique(window, cx)).is_err() {
                        break;
                    }
                }
            }),
        };
        janela.segue(window, cx);
        if !janela.cresceu {
            janela.vai_crescer(window, cx);
        }
        janela
    }

    /// O que a dica manda fazer na placa, para a janela da simulada.
    pub fn na_placa(&self) -> Option<NaPlaca> {
        self.vista.placa
    }

    // ---- o painel ----

    /// Verdadeiro se o painel deixou.
    pub fn faz(&mut self, gesto: Gesto, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.diz_onde_escreve(window, cx);
        let pode = self.painel.borrow_mut().faz(gesto);
        self.segue(window, cx);
        pode
    }

    fn tique(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(resposta) = self.escolha.as_ref().and_then(Escolha::resposta) {
            self.escolha = None;
            self.faz(resposta, window, cx);
        }
        if !self.sistema.mouse_preso() {
            (1..=3).for_each(|canal| self.perde(canal, window, cx));
        }
        // o Esc de uma escolha aberta é dela: só fecha a escolha
        let esc = self.escolha.is_none() && self.estudos.is_none() && self.sistema.esc();
        self.diz_onde_escreve(window, cx);
        self.painel.borrow_mut().tique(esc);
        self.segue(window, cx);
    }

    /// O painel não preenche sozinho o campo em que a pessoa está escrevendo.
    fn diz_onde_escreve(&self, window: &Window, cx: &App) {
        let tem = |x: &&(Campo, Entity<InputState>)| x.1.focus_handle(cx).is_focused(window);
        let campo = self.campos.iter().find(tem).filter(|_| self.na_frente);
        self.painel.borrow_mut().escrevendo(campo.map(|x| x.0));
    }

    /// Cumpre o que o painel pediu e põe na tela o que mudou.
    fn segue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        loop {
            let efeitos = self.painel.borrow_mut().efeitos();
            if efeitos.is_empty() {
                break;
            }
            for efeito in efeitos {
                self.cumpre(efeito, window, cx);
            }
        }
        let (novas, defeito, vista) = {
            let painel = self.painel.borrow();
            let vista = (*painel.vista() != *self.vista).then(|| painel.vista().clone());
            (self.registro.novas(painel.registro()), painel.defeito(), vista)
        };
        if let Some(novas) = novas {
            self.registro.anota(&novas, window, cx);
        }
        if defeito {
            self.arrastos = Default::default();
            if let Some(onde) = panico::onde() {
                self.registro.anota(&format!("Onde foi: {onde}"), window, cx);
            }
        }
        if let Some(vista) = vista {
            let antes = std::mem::replace(&mut self.vista, Rc::new(vista));
            self.mudou(&antes, window, cx);
        }
        self.preenche(window, cx);
    }

    fn cumpre(&mut self, efeito: Efeito, window: &mut Window, cx: &mut Context<Self>) {
        match efeito {
            Efeito::FocoNoParar => window.focus(&self.parar, cx),
            Efeito::FocoNoNome => self.nome.update(cx, |nome, cx| nome.focus(window, cx)),
            Efeito::Som => self.sistema.som(),
            Efeito::Abre(Dialogo::Programas) => self.abre_estudos(window, cx),
            Efeito::Abre(qual) => self.escolha = Some(self.sistema.escolhe(qual)),
            Efeito::FechaDialogo => {
                self.escolha = None;
                let resposta = match self.estudos.take() {
                    Some(_) => Gesto::Estudo(None),
                    None => Gesto::Arquivo(None),
                };
                window.focus(&self.parar, cx);
                self.painel.borrow_mut().faz(resposta);
                cx.notify();
            }
            Efeito::Some => window.remove_window(),
        }
    }

    /// A vista mudou: o que não se resolve só desenhando de novo.
    fn mudou(&mut self, antes: &Vista, window: &mut Window, cx: &mut Context<Self>) {
        let v = self.vista.clone();
        if v.titulo != antes.titulo {
            window.set_window_title(&v.titulo);
        }
        if v.por_cima != antes.por_cima {
            let (sistema, sim) = (self.sistema.clone(), v.por_cima);
            // fora daqui, porque o Windows responde na hora à janela, e ela está ocupada
            cx.spawn(async move |_, _| sistema.por_cima(sim)).detach();
        }
        if v.leitor.is_some() && !std::mem::replace(&mut self.cresceu, true) {
            self.vai_crescer(window, cx);
        }
        self.confere_lista();
        cx.notify();
    }

    /// Os campos que não dizem o mesmo que o painel. No que a pessoa escreve ele já concorda.
    fn preenche(&self, window: &mut Window, cx: &mut Context<Self>) {
        let v = &self.vista;
        let escritos = v.campos.iter().chain(&v.inicio).zip(self.campos.iter().map(|x| &x.1));
        let nome = v.leitor.as_ref().map(|leitor| (&leitor.nome, &self.nome));
        for (escrito, campo) in escritos.chain(nome) {
            if campo.read(cx).value() != escrito.texto {
                campo.update(cx, |campo, cx| campo.set_value(escrito.texto.clone(), window, cx));
            }
        }
    }

    /// Para nada precisar rolar, a janela vai até onde a tela deixa: com a caixa da T3, primeiro para o lado, e depois, para baixo, o que ainda faltar.
    fn vai_crescer(&self, window: &mut Window, cx: &mut Context<Self>) {
        let lado = if self.vista.leitor.is_some() { LARGA - window.viewport_size().width } else { px(0.) };
        let foi = self.estica(size(lado, px(0.)), window, cx);
        cx.spawn_in(window, async move |this, cx| {
            foi.await;
            // no segundo quadro, quando o que é novo na tela já tem o tamanho dele
            this.update_in(cx, |_, window, cx| {
                cx.on_next_frame(window, |_, window, cx| cx.on_next_frame(window, Self::cresce_para_baixo));
            })
        })
        .detach();
    }

    fn cresce_para_baixo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.estica(size(px(0.), self.rola.max_offset().y), window, cx).detach();
    }

    /// Falta isto à janela. Maximizada, ela fica como está.
    fn estica(&self, falta: Size<Pixels>, window: &Window, cx: &mut Context<Self>) -> Task<()> {
        let tela = window.display(cx).filter(|_| !window.is_maximized());
        let (sistema, escala) = (self.sistema.clone(), window.scale_factor());
        // fora daqui, porque o Windows responde na hora à janela, e ela está ocupada
        cx.spawn(async move |_, _| {
            if let Some(tela) = tela {
                let falta = falta.map(|x| DevicePixels((f32::from(x) * escala).ceil() as i32));
                sistema.cresce(falta, tela.visible_bounds().to_device_pixels(escala));
            }
        })
    }

    // ---- a frente e o teclado ----

    fn mudou_a_frente(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sim = window.is_window_active();
        if sim == self.na_frente {
            return;
        }
        self.na_frente = sim;
        self.faz(Gesto::Frente(sim), window, cx);
        if !sim {
            // só depois do gesto, que já desistiu das barras
            self.arrastos = Default::default();
            self.lista = None;
            self.apertado = None;
            // nem um Espaço pela metade: o gpui o esquece quando o teclado muda de lugar
            if let Some(foco) = window.focused(cx) {
                window.blur(cx);
                window.focus(&foco, cx);
            }
        }
        cx.notify();
    }

    /// Vê toda tecla antes de qualquer controle.
    fn tecla(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.esc) {
            return self.tecla_esc(e.is_held, window, cx);
        }
        if self.tecla_na_lista(&e.keystroke, window, cx) {
            return cx.stop_propagation();
        }
        // ao descer, e com qualquer outra tecla embaixo: o gpui não conta Enter nem Espaço com Shift, Ctrl ou Alt, nem um Espaço com outra tecla no meio
        if self.parar.is_focused(window) && matches!(e.keystroke.key.as_str(), "enter" | "space") {
            cx.stop_propagation();
            self.faz(Gesto::Parar, window, cx);
            return;
        }
        if e.keystroke.key == "enter" && !e.keystroke.modifiers.modified() {
            let Some(c) = self.controles.iter().find(|c| c.foco.is_focused(window)) else {
                return;
            };
            let gesto = c.enter.clone().filter(|_| c.liga);
            cx.stop_propagation();
            if let Some(gesto) = gesto {
                self.faz(gesto, window, cx);
            }
        }
    }

    fn tecla_esc(&mut self, repetida: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.fecha_lista(cx);
        self.faz(Gesto::Esc { repetida }, window, cx);
    }

    /// Sem energia, o Esc na página dos programas é dela: fecha a lista que estiver aberta nela, e só depois ela.
    fn esc_dos_estudos(&self) -> bool {
        self.estudos.is_some() && !self.painel.borrow().energia()
    }

    /// O teclado de um controle. Entra na conta dos que estão na tela.
    pub(crate) fn controle(
        &mut self,
        id: &ElementId,
        liga: bool,
        enter: Option<Gesto>,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        if !liga && self.apertado.as_ref() == Some(id) {
            self.apertado = None;
        }
        let foco = self.focos.entry(id.clone()).or_insert_with(|| cx.focus_handle()).clone();
        self.controles.push(Controle { foco: foco.clone(), liga, enter });
        foco
    }

    /// O mouse desceu neste controle.
    pub(crate) fn aperta(
        id: &ElementId,
        cx: &Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        let id = id.clone();
        cx.listener(move |this, _: &MouseDownEvent, _, _| this.apertado = Some(id.clone()))
    }

    /// O clique neste controle, que faz o gesto dele. O do mouse só vale se ele desceu aqui, e se o controle ficou aceso até ele subir. O do teclado vale sempre.
    pub(crate) fn clique(
        id: &ElementId,
        cx: &Context<Self>,
    ) -> impl Fn(Gesto, &ClickEvent, &mut Window, &mut App) + 'static {
        let id = id.clone();
        let faz = cx.processor(move |this, (gesto, e): (Gesto, ClickEvent), window, cx| {
            if e.mouse_position().is_none() || this.apertado.take().as_ref() == Some(&id) {
                this.faz(gesto, window, cx);
            }
        });
        move |gesto, e, window, cx| faz((gesto, e.clone()), window, cx)
    }

    // ---- a barra de corrente ----

    pub(crate) fn desce(
        &mut self,
        canal: usize,
        onde: Point<Pixels>,
        barra: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.arrastos[canal - 1].desce(onde, barra, &self.vista.canais[canal - 1].barra) {
            cx.notify();
        }
    }

    pub(crate) fn anda(
        &mut self,
        canal: usize,
        onde: Point<Pixels>,
        barra: Bounds<Pixels>,
        apertado: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let i = canal - 1;
        let mut mao = self.arrastos[i].anda(onde, barra, apertado);
        if mao == Mao::Pega {
            let pode = self.faz(Gesto::Pega(canal), window, cx);
            self.arrastos[i].pegou(self.vista.canais[i].barra.ponto.filter(|_| pode));
            mao = self.arrastos[i].anda(onde, barra, apertado);
        }
        match mao {
            Mao::Leva(corrente) => {
                if !self.faz(Gesto::Leva(canal, corrente), window, cx) {
                    self.arrastos[i].solta();
                }
            }
            Mao::Desiste => {
                self.faz(Gesto::Desiste(canal), window, cx);
            }
            Mao::Nada | Mao::Pega | Mao::Larga => return,
        }
        cx.notify();
    }

    pub(crate) fn sobe(&mut self, canal: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.arrastos[canal - 1].sobe() == Mao::Larga {
            self.faz(Gesto::Larga(canal), window, cx);
        }
        cx.notify();
    }

    fn perde(&mut self, canal: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.arrastos[canal - 1].na_mao() {
            return;
        }
        if self.arrastos[canal - 1].perdeu() == Mao::Desiste {
            self.faz(Gesto::Desiste(canal), window, cx);
        }
        cx.notify();
    }

    // ---- a página dos programas ----

    fn abre_estudos(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let codigo = self.painel.borrow().estudo().map(str::to_string);
        let estudos = cx.new(|cx| Estudos::nova(codigo.as_deref(), window, cx));
        cx.subscribe_in(&estudos, window, |this, _, Levou(escolhido), window, cx| {
            this.volta_dos_estudos(escolhido.clone(), window, cx);
        })
        .detach();
        // quem a desenha é esta janela
        cx.observe(&estudos, |_, _, cx| cx.notify()).detach();
        window.focus(&estudos.focus_handle(cx), cx);
        self.estudos = Some(estudos);
        cx.notify();
    }

    fn volta_dos_estudos(
        &mut self,
        escolhido: Option<Escolhido>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.estudos.take().is_none() {
            return;
        }
        let foco = self.focos.get(&"programa".into()).unwrap_or(&self.parar).clone();
        window.focus(&foco, cx);
        self.faz(Gesto::Estudo(escolhido), window, cx);
        cx.notify();
    }

    // ---- o desenho ----

    fn o_parar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let v = self.vista.clone();
        let cor = match v.cor_do_parar {
            CorDoParar::Cinza => tema::CINZA,
            CorDoParar::Vermelho => tema::VERMELHO,
            CorDoParar::Escuro => tema::ESCURO,
        };
        base::Button::new("parar")
            .track_focus(&self.parar)
            .accessibility_label(v.parar.clone())
            .w_full()
            .h(px(64.))
            .flex_none()
            .rounded(px(10.))
            .bg(cor)
            .hover(|s| s.bg(cor.blend(tema::TINTA.opacity(0.15))))
            .active(|s| s.bg(cor.blend(tema::TINTA.opacity(0.3))))
            .focus(|s| s.shadow(vec![faixa(tema::TINTA, 4.), faixa(tema::FUNDO, 2.)]))
            .text_color(tema::PAPEL)
            .text_size(px(24.))
            .font_weight(FontWeight::BOLD)
            .whitespace_nowrap()
            // Ao descer, e antes de todos: o gpui perde o clique se uma tecla descer antes de o mouse subir, e uma lista aberta do kit fica com o aperto que a fecha.
            .capture_any_mouse_down(cx.listener(|this, e: &MouseDownEvent, window, cx| {
                if e.button == MouseButton::Left {
                    this.faz(Gesto::Parar, window, cx);
                }
            }))
            // Sem isto o leitor de tela não teria o que clicar. O clique dele chega como o do mouse, que já valeu ao descer.
            .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                if e.mouse_position().is_none() {
                    this.faz(Gesto::Parar, window, cx);
                }
            }))
            .child(v.parar.clone())
    }

    /// Sempre à vista: a parada, e o que está acontecendo. Os lugares são reservados.
    fn alto(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let v = self.vista.clone();
        let linha = px(20.);
        div()
            .flex_none()
            .flex()
            .flex_col()
            .px(MARGEM)
            .pt(MARGEM)
            .pb(px(10.))
            .child(self.o_parar(cx))
            .child(
                texto("nota", v.nota.clone())
                    .mt(px(8.))
                    .min_h(linha)
                    .line_height(linha)
                    .text_color(tema::VERMELHO)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                texto("fase", v.fase.texto.clone())
                    .min_h(px(36.))
                    .line_height(px(36.))
                    .text_size(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(controles::cor(v.fase.cor)),
            )
            .child(texto("sobre", v.sobre.clone()).min_h(linha * 2.).line_height(linha))
    }

    /// O que fica entre o alto e o registro: a única parte que rola, ou a página dos programas. Aqui só se montam as peças: um defeito não deixa nada do gpui pela metade, e o PARAR TUDO continua.
    fn o_meio(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (vista, larga) = (self.vista.clone(), window.viewport_size().width >= LARGA);
        let pecas = match (self.sem_meio, self.estudos.clone()) {
            (true, _) => return None,
            (_, None) => panico::contido(|| self.quadros(&vista, larga, cx).into_any_element()),
            (_, Some(estudos)) => estudos
                .update(cx, |estudos, cx| panico::contido(|| estudos.render(window, cx).into_any_element())),
        };
        match pecas {
            Ok(pagina) if self.estudos.is_some() => Some(
                div()
                    .id("programas")
                    .flex_1()
                    .min_h_0()
                    .px(MARGEM)
                    .pb(MARGEM)
                    .child(pagina)
                    .into_any_element(),
            ),
            Ok(quadros) => {
                let rola = div().id("meio").test_support().min_h_0().px(MARGEM).pb(MARGEM).child(quadros);
                Some(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .min_h(px(120.))
                        .child(rola.overflow_y_scroll().track_scroll(&self.rola))
                        // há mais em cima
                        .when(self.rola.offset().y < px(0.), |d| {
                            d.child(div().absolute().top_0().left_0().right_0().h(px(1.)).bg(tema::CONTORNO))
                        })
                        .vertical_scrollbar(&self.rola)
                        .into_any_element(),
                )
            }
            Err(erro) => {
                self.sem_meio = true;
                self.controles.clear();
                self.painel.borrow_mut().quebrou(&erro);
                cx.defer_in(window, |this, window, cx| {
                    this.volta_dos_estudos(None, window, cx);
                    this.segue(window, cx);
                });
                None
            }
        }
    }
}

impl Render for Janela {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.controles.clear();
        let alto = self.alto(cx).into_any_element();
        let meio = self.o_meio(window, cx);
        // o teclado de um controle que se apagou não vai para o vizinho, que pode ser o "+"
        if self.controles.iter().any(|c| !c.liga && c.foco.is_focused(window)) {
            window.focus(&self.parar, cx);
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(tema::FUNDO)
            .font_family(tema::LETRA)
            .text_size(tema::TAMANHO)
            .line_height(px(19.))
            .text_color(tema::TINTA)
            .capture_any_mouse_down(cx.listener(|this, _, _, _| this.apertado = None))
            // Depois de uma tecla o gpui diz que o mouse não está em cima de nada, e nenhum botão veria este soltar. Andar com o mouse desfaz isso.
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|_, e: &MouseUpEvent, window, cx| {
                    if window.last_input_was_keyboard() {
                        cx.stop_propagation();
                        let e = e.clone();
                        window.defer(cx, move |window, cx| {
                            let anda = MouseMoveEvent {
                                position: e.position,
                                pressed_button: Some(e.button),
                                modifiers: e.modifiers,
                            };
                            window.dispatch_event(PlatformInput::MouseMove(anda), cx);
                            window.dispatch_event(PlatformInput::MouseUp(e), cx);
                        });
                    }
                }),
            )
            .capture_key_down(cx.listener(Self::tecla))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                if e.keystroke.key == "escape" && !e.is_held && this.esc_dos_estudos() {
                    this.volta_dos_estudos(None, window, cx);
                }
            }))
            .child(alto)
            .children(meio)
            .child(
                div()
                    // o que sobra da altura é dele, a não ser com a página dos programas, que precisa dela
                    .flex_grow(if self.estudos.is_none() { 1. } else { 0. })
                    .flex_shrink(0.)
                    .flex_basis(ALTO_DO_REGISTRO)
                    .flex()
                    .px(MARGEM)
                    .pb(MARGEM)
                    .child(self.registro.desenha(window, cx)),
            )
            .children(self.lista_aberta(window, cx))
    }
}

/// Um campo de uma linha. Sem o menu do Windows, que prenderia a linha da janela enquanto estivesse aberto.
fn campo_novo(letras: Option<usize>, window: &mut Window, cx: &mut Context<Janela>) -> Entity<InputState> {
    cx.new(|cx| {
        let campo = InputState::new(window, cx).context_menu(false);
        match letras {
            Some(n) => campo.validate(move |texto, _| texto.chars().count() <= n),
            None => campo,
        }
    })
}

/// O Tab, que o kit come, e o Esc, que vale em qualquer lugar: nenhum campo ou lista o come. Quem sabe se ele é repetição é `tecla`, que vem logo depois; sem ninguém com o teclado ela não vem, e ele vale como um aperto.
fn ouve_o_esc(window: &Window, cx: &mut Context<Janela>) -> Subscription {
    let (alvo, eu) = (window.window_handle(), cx.weak_entity());
    cx.intercept_keystrokes(move |e, window, cx| {
        if window.window_handle() != alvo {
            return;
        }
        if e.keystroke.key == "tab" {
            eu.update(cx, |this, cx| this.sai_da_lista(window, cx)).ok();
        }
        if e.keystroke.key != "escape" {
            return;
        }
        eu.update(cx, |this, cx| {
            if this.esc_dos_estudos() {
                return;
            }
            cx.stop_propagation();
            this.esc = true;
            cx.defer_in(window, |this, window, cx| {
                if std::mem::take(&mut this.esc) {
                    this.tecla_esc(false, window, cx);
                }
            });
        })
        .ok();
    })
}
