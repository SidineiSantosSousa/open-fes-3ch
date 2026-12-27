//! A janela aberta num teste, o Windows de mentira e a mão da pessoa.

use crate::comum::{Cabo, Pasta};
use crate::painel_mesa::{Mesa, VOLTA_MS};
use gpui_kit::prelude::*;
use gpui_kit::test::{ElementSnapshot, TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, DevicePixels, ElementId, Hsla, MouseButton, Pixels, PlatformTextSystem,
    Point, ScrollDelta, Size, TestAppContext, TestDispatcher, VisualTestContext, Window, WindowBounds,
    WindowOptions, point, px, size,
};
use janela::janela::{Decide, Janela};
use janela::sistema::{Escolha, Sistema};
use janela::tema;
use nucleo::painel::{Campo, Dialogo, Efeito, Gesto, Painel, Vista};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

/// A letra de verdade do Windows, a mesma para todos os testes. A plataforma sem janelas só tem uma de mentira.
static LETRAS: LazyLock<Arc<dyn PlatformTextSystem>> =
    LazyLock::new(|| gpui_kit::platform::current_platform(false).text_system());

/// Alta o bastante para nada precisar rolar.
pub const ALTA: Size<Pixels> = size(px(1040.), px(1500.));

/// A escolha de arquivo que a janela pediu.
pub struct Aberta {
    pub qual: Dialogo,
    responde: Sender<Option<PathBuf>>,
    fecha: Arc<AtomicBool>,
}

impl Aberta {
    /// A pessoa escolheu este arquivo, ou desistiu.
    pub fn responde(&self, arquivo: Option<PathBuf>) {
        self.responde.send(arquivo).expect("a janela espera a resposta");
    }
    /// A janela mandou a escolha se fechar.
    pub fn fechou(&self) -> bool {
        self.fecha.load(Ordering::Acquire)
    }
}

/// O Windows de mentira: diz o que o teste manda, e anota o que a janela pediu.
pub struct Falso {
    pub esc: Cell<bool>,
    pub mouse: Cell<bool>,
    pub por_cima: Cell<bool>,
    /// quanto a janela pediu, para o lado e para baixo
    pub cresceu: RefCell<Vec<[i32; 2]>>,
    pub sons: Cell<usize>,
    pub escolha: RefCell<Option<Aberta>>,
}

impl Default for Falso {
    fn default() -> Self {
        Falso {
            esc: Cell::default(),
            mouse: Cell::new(true),
            por_cima: Cell::default(),
            cresceu: RefCell::default(),
            sons: Cell::default(),
            escolha: RefCell::default(),
        }
    }
}

impl Sistema for Falso {
    fn esc(&self) -> bool {
        self.esc.get()
    }
    fn mouse_preso(&self) -> bool {
        self.mouse.get()
    }
    fn por_cima(&self, sim: bool) {
        self.por_cima.set(sim);
    }
    fn cresce(&self, falta: Size<DevicePixels>, _: Bounds<DevicePixels>) {
        let falta = [falta.width.0, falta.height.0].map(|x| x.max(0));
        if falta != [0, 0] {
            self.cresceu.borrow_mut().push(falta);
        }
    }
    fn som(&self) {
        self.sons.update(|n| n + 1);
    }
    fn escolhe(&self, qual: Dialogo) -> Escolha {
        let (escolha, responde, fecha) = Escolha::nova();
        *self.escolha.borrow_mut() = Some(Aberta { qual, responde, fecha });
        escolha
    }
}

/// O painel de verdade, com os gestos anotados.
pub struct Anota {
    pub p: Painel,
    gestos: Vec<Gesto>,
    pub escrevendo: Option<Campo>,
}

impl Decide for Anota {
    fn faz(&mut self, gesto: Gesto) -> bool {
        self.gestos.push(gesto.clone());
        self.p.faz(gesto)
    }
    fn tique(&mut self, esc: bool) {
        self.p.tique(esc)
    }
    fn vista(&self) -> &Vista {
        self.p.vista()
    }
    fn registro(&self) -> &[String] {
        self.p.registro()
    }
    fn efeitos(&mut self) -> Vec<Efeito> {
        self.p.efeitos()
    }
    fn escrevendo(&mut self, campo: Option<Campo>) {
        self.escrevendo = campo;
        self.p.escrevendo(campo)
    }
    fn energia(&self) -> bool {
        self.p.energia()
    }
    fn defeito(&self) -> bool {
        self.p.defeito()
    }
    fn estudo(&self) -> Option<&str> {
        self.p.estudo()
    }
    fn quebrou(&mut self, texto: &str) {
        self.p.quebrou(texto)
    }
}

/// Só mostra uma `Vista` feita à mão, e anota os gestos.
#[derive(Default)]
pub struct Quadro {
    pub vista: Vista,
    pub registro: Vec<String>,
    pub gestos: Vec<Gesto>,
}

impl Decide for Quadro {
    fn faz(&mut self, gesto: Gesto) -> bool {
        self.gestos.push(gesto);
        true
    }
    fn tique(&mut self, _: bool) {}
    fn vista(&self) -> &Vista {
        &self.vista
    }
    fn registro(&self) -> &[String] {
        &self.registro
    }
    fn efeitos(&mut self) -> Vec<Efeito> {
        vec![]
    }
    fn escrevendo(&mut self, _: Option<Campo>) {}
    fn energia(&self) -> bool {
        self.vista.por_cima
    }
    fn defeito(&self) -> bool {
        false
    }
    fn estudo(&self) -> Option<&str> {
        None
    }
    fn quebrou(&mut self, texto: &str) {
        panic!("{texto}")
    }
}

/// O nome de um controle: o último do caminho dele, fora as peças de dentro de um campo.
pub fn nome(e: &ElementSnapshot) -> String {
    let nomes: Vec<String> = e.path().iter().map(|x| x.to_string()).collect();
    let de_dentro = |x: &&String| ["input", "view", "gpui"].iter().any(|y| x.starts_with(y));
    nomes.iter().rfind(|x| !de_dentro(x)).cloned().unwrap_or_default()
}

/// Uma janela aberta com este painel, de verdade ou não.
pub struct Tela<D: Decide + 'static> {
    pub cx: TestAppContext,
    pub janela: AnyWindowHandle,
    pub quem: Rc<RefCell<D>>,
    pub win: Rc<Falso>,
}

impl<D: Decide + 'static> Tela<D> {
    pub fn abre(quem: D, tamanho: Size<Pixels>) -> Self {
        let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, LETRAS.clone());
        let (quem, win) = (Rc::new(RefCell::new(quem)), Rc::new(Falso::default()));
        let abriu = cx.update(|cx| {
            gpui_kit::init(cx);
            tema::instala(cx);
            let lugar = Bounds::new(point(px(40.), px(40.)), tamanho);
            let opcoes =
                WindowOptions { window_bounds: Some(WindowBounds::Windowed(lugar)), ..Default::default() };
            let (quem, win) = (quem.clone(), win.clone());
            gpui_kit::open_window(opcoes, cx, |window, cx| cx.new(|cx| Janela::nova(quem, win, window, cx)))
        });
        let (janela, _) = cx.foreground_executor().block_test(abriu).expect("a janela abre");
        let mut t = Tela { cx, janela, quem, win };
        t.na(|window, _| window.activate_window());
        t
    }

    /// Faz isto na janela, e espera ela sossegar.
    pub fn na<R>(&mut self, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let r =
            self.cx.update_window(self.janela, |_, window, cx| f(window, cx)).expect("a janela está aberta");
        self.cx.run_until_parked();
        r
    }

    // ---- o que está na tela ----

    pub fn desenha(&mut self) {
        self.na(|window, cx| window.render_frame(cx));
    }
    #[track_caller]
    pub fn acha(&mut self, id: impl Into<ElementId>) -> ElementSnapshot {
        self.na(|window, _| window.find(id))
    }
    pub fn tem(&mut self, id: impl Into<ElementId>) -> bool {
        self.na(|window, _| window.try_find(id).is_some())
    }
    /// Tudo o que está na tela.
    pub fn tudo(&mut self) -> Vec<ElementSnapshot> {
        self.na(|window, _| window.elements())
    }
    #[track_caller]
    pub fn com_o_teclado(&mut self, id: impl Into<ElementId>) -> bool {
        self.acha(id).focused() == Some(true)
    }
    /// Quem tem o teclado agora.
    #[track_caller]
    pub fn o_do_teclado(&mut self) -> ElementSnapshot {
        self.desenha();
        let tudo = self.tudo();
        let com = |e: &&ElementSnapshot| e.try_focused().is_ok_and(|x| x == Some(true));
        tudo.iter().rfind(com).cloned().expect("alguém tem o teclado")
    }
    /// Leva o teclado até este controle, só com a tecla Tab.
    #[track_caller]
    pub fn vai_ate(&mut self, quem: &str) {
        let mut por = vec![];
        for _ in 0..80 {
            self.tecla("tab");
            por.push(nome(&self.o_do_teclado()));
            if por.last().is_some_and(|x| x == quem) {
                return;
            }
        }
        panic!("o Tab não chega em {quem}, só em {por:?}");
    }
    #[track_caller]
    pub fn acesa(&mut self, id: impl Into<ElementId>) -> bool {
        self.acha(id).disabled() != Some(true)
    }
    /// O fundo e a borda com que este controle está pintado.
    #[track_caller]
    pub fn cores(&mut self, id: impl Into<ElementId>) -> [Hsla; 2] {
        let onde = self.acha(id).bounds();
        self.na(|window, _| {
            let onde = onde.scale(window.scale_factor());
            let mut quadros = window.painted_quads();
            quadros.retain(|q| q.bounds == onde);
            let fundo = quadros.iter().find_map(|q| q.background.as_solid().filter(|c| c.is_opaque()));
            let borda = quadros.iter().map(|q| q.border_color).find(|c| c.is_opaque());
            [fundo, borda].map(|c| c.expect("tem fundo e borda"))
        })
    }

    // ---- a mão da pessoa ----

    #[track_caller]
    pub fn clica(&mut self, id: impl Into<ElementId>) {
        self.na(|window, cx| window.click(id, cx));
    }
    /// Desce e sobe a tecla.
    pub fn tecla(&mut self, tecla: &str) {
        self.na(|window, cx| window.press(tecla, cx));
    }
    /// Desce a tecla, e ela fica embaixo.
    pub fn aperta(&mut self, tecla: &str) {
        self.na(|window, cx| window.key_down(tecla, false, cx));
    }
    pub fn larga(&mut self, tecla: &str) {
        self.na(|window, cx| window.key_up(tecla, cx));
    }
    /// A tecla fica embaixo: desce uma vez, e o Windows a repete.
    pub fn repete(&mut self, tecla: &str, vezes: usize) {
        for _ in 0..vezes {
            self.na(|window, cx| window.key_down(tecla, true, cx));
        }
    }
    pub fn escreve(&mut self, texto: &str) {
        self.na(|window, cx| window.input(texto, cx));
    }
    pub fn desce(&mut self, onde: Point<Pixels>) {
        self.na(|window, cx| window.pointer_down(onde, MouseButton::Left, cx));
    }
    pub fn anda_o_mouse(&mut self, onde: Point<Pixels>) {
        self.na(|window, cx| window.pointer_move(onde, Some(MouseButton::Left), cx));
    }
    /// O mouse anda sem nenhum botão apertado.
    pub fn passa(&mut self, onde: Point<Pixels>) {
        self.na(|window, cx| window.pointer_move(onde, None, cx));
    }
    pub fn sobe(&mut self, onde: Point<Pixels>) {
        self.na(|window, cx| window.pointer_up(onde, MouseButton::Left, cx));
    }
    #[track_caller]
    pub fn roda(&mut self, id: impl Into<ElementId>, quanto: f32) {
        let quanto = ScrollDelta::Pixels(point(px(0.), px(quanto)));
        self.na(|window, cx| window.scroll(id, quanto, cx));
    }

    // ---- a janela ----

    pub fn sai_da_frente(&mut self) {
        VisualTestContext::from_window(self.janela, &self.cx).deactivate_window();
        self.cx.run_until_parked();
    }
    pub fn volta_para_a_frente(&mut self) {
        self.na(|window, _| window.activate_window());
    }
    pub fn muda_de_tamanho(&mut self, tamanho: Size<Pixels>) {
        self.cx.simulate_window_resize(self.janela, tamanho);
        self.cx.run_until_parked();
        self.desenha();
    }
    pub fn aberta(&self) -> bool {
        !self.cx.windows().is_empty()
    }
}

impl Tela<Quadro> {
    pub fn mostra(&mut self, vista: Vista) {
        self.quem.borrow_mut().vista = vista;
        self.cx.executor().advance_clock(Duration::from_millis(VOLTA_MS));
        self.cx.run_until_parked();
        self.desenha();
    }
    pub fn gestos(&self) -> Vec<Gesto> {
        std::mem::take(&mut self.quem.borrow_mut().gestos)
    }
}

impl<D: Decide + 'static> Drop for Tela<D> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.cx.quit();
            self.cx.run_until_parked();
        }
    }
}

/// Com a placa do outro lado do cabo.
pub struct Bancada {
    pub t: Tela<Anota>,
    pub cabo: Rc<Cabo>,
    pub pasta: Rc<Pasta>,
}

impl std::ops::Deref for Bancada {
    type Target = Tela<Anota>;
    fn deref(&self) -> &Tela<Anota> {
        &self.t
    }
}
impl std::ops::DerefMut for Bancada {
    fn deref_mut(&mut self) -> &mut Tela<Anota> {
        &mut self.t
    }
}

impl Bancada {
    /// A janela se abre com o painel já nesta situação.
    pub fn nova(m: Mesa) -> Bancada {
        Bancada::com(m, ALTA)
    }
    pub fn com(m: Mesa, tamanho: Size<Pixels>) -> Bancada {
        let t = Tela::abre(Anota { p: m.p, gestos: vec![], escrevendo: None }, tamanho);
        t.quem.borrow_mut().gestos.clear();
        Bancada { t, cabo: m.cabo, pasta: m.pasta }
    }

    /// Uma volta do relógio: a placa anda 20 ms, e a janela dá um tique.
    pub fn volta(&mut self) {
        self.cabo.passa(VOLTA_MS);
        self.t.cx.executor().advance_clock(Duration::from_millis(VOLTA_MS));
        self.t.cx.run_until_parked();
    }
    pub fn anda(&mut self, s: f64) {
        for _ in 0..(s * 1000. / VOLTA_MS as f64).round() as u64 {
            self.volta();
        }
    }
    #[track_caller]
    pub fn espera(&mut self, s: f64, quando: impl Fn(&Vista) -> bool) {
        for _ in 0..(s * 1000. / VOLTA_MS as f64).round() as u64 {
            self.volta();
            if quando(&self.v()) {
                return;
            }
        }
        panic!("não aconteceu em {s} s\n{}\n{:#?}", self.registro(), self.v());
    }

    pub fn v(&self) -> Vista {
        self.quem.borrow().p.vista().clone()
    }
    pub fn registro(&self) -> String {
        self.quem.borrow().p.registro().join("\n")
    }
    /// O que a janela mandou ao painel desde a última pergunta.
    pub fn gestos(&self) -> Vec<Gesto> {
        std::mem::take(&mut self.quem.borrow_mut().gestos)
    }
    /// A placa está sem energia nas saídas.
    #[track_caller]
    pub fn parou(&mut self) {
        self.anda(0.3);
        let (ilhas, fase) = (self.cabo.e("ilhas"), self.cabo.e("fase"));
        assert!(ilhas == "0" && fase == "1", "não parou: ilhas {ilhas}, fase {fase}\n{}", self.registro());
    }

    // ---- a barra ----

    #[track_caller]
    pub fn limites(&mut self, canal: usize) -> Bounds<Pixels> {
        self.acha(("barra", canal)).bounds()
    }
    /// Quantos pontos da tela valem de 0 a 50 mA nesta barra.
    #[track_caller]
    pub fn caminho(&mut self, canal: usize) -> Pixels {
        self.limites(canal).size.width - px(18.)
    }
    /// O meio da alça, no ponto em que a barra está.
    #[track_caller]
    pub fn alca(&mut self, canal: usize) -> Point<Pixels> {
        let ponto = self.v().canais[canal - 1].barra.ponto.expect("a barra tem um ponto");
        self.em(canal, ponto)
    }
    /// Onde o meio da alça fica com esta corrente.
    #[track_caller]
    pub fn em(&mut self, canal: usize, corrente: i32) -> Point<Pixels> {
        let anda = self.caminho(canal) * (corrente as f32 / 5000.);
        self.limites(canal).origin + point(px(9.) + anda, px(12.))
    }
    /// Pega a alça onde ela está e leva até lá em pedaços, sem soltar.
    #[track_caller]
    pub fn leva(&mut self, canal: usize, ate: i32) -> Point<Pixels> {
        let (de, ate) = (self.alca(canal), self.em(canal, ate));
        self.desce(de);
        for k in 1..=4 {
            self.anda_o_mouse(de + (ate - de) * (k as f32 / 4.));
            self.volta();
        }
        ate
    }
}
