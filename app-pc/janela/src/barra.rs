//! A barra de corrente de um canal, de zero até o que a placa aceita. Arrastar a alça escolhe um ponto; quem leva a corrente até ele, aos poucos, é a ligação.
//!
//! Só vale começando na alça, e o que conta é quanto o mouse anda: um clique na barra não muda nada. Ela não recebe o teclado nem a roda do mouse: para isso há os botões "−", "+" e "Zerar".

use crate::tema;
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::ligacao::TETO;
use nucleo::numeros::{arredonda, ma};
use nucleo::painel;
use std::{cell::Cell, rc::Rc};

/// largura da alça, e a distância do centro dela em que ainda se pega
const ALCA: Pixels = px(18.);
/// altura da alça
const ALTO: Pixels = px(24.);
/// abaixo da alça ainda se pega
const FOLGA: Pixels = px(4.);
/// a mão treme num clique
const TREMOR: Pixels = px(3.);
/// a altura do trilho
const GROSSO: Pixels = px(6.);
/// uma linha de texto embaixo da alça
const LINHA: Pixels = px(16.);
/// o número da alça não chega mais perto que isto dos das pontas
const PERTO: Pixels = px(6.);

/// O centro da alça para esta corrente, contado da esquerda da barra.
fn lugar(corrente: i32, largura: Pixels) -> Pixels {
    ALCA / 2. + (largura - ALCA) * corrente.min(TETO) as f32 / TETO as f32
}

/// O que a mão fez com a alça.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mao {
    Nada,
    Pega,
    /// centésimos de mA
    Leva(i32),
    Larga,
    Desiste,
}

/// A mão na alça, sem tela. A janela guarda um por canal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arrasto(Option<Aperto>);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Aperto {
    /// onde o botão desceu
    inicio: Pixels,
    /// onde a barra começava, e a largura dela
    barra: (Pixels, Pixels),
    /// o ponto na hora em que o painel aceitou. Nada: a mão ainda não passou do tremor
    ponto: Option<i32>,
}

impl Arrasto {
    /// O botão desceu aqui. Verdadeiro: foi na alça, com a barra ligada.
    pub fn desce(&mut self, onde: Point<Pixels>, barra: Bounds<Pixels>, v: &painel::Barra) -> bool {
        let (esquerda, largura) = (barra.left(), barra.size.width);
        let na_alca = v.pode
            && self.0.is_none()
            && largura > ALCA
            && barra.contains(&onde)
            && onde.y <= barra.top() + ALTO + FOLGA
            && v.ponto.is_some_and(|p| (onde.x - esquerda - lugar(p, largura)).abs() <= ALCA);
        if na_alca {
            self.0 = Some(Aperto { inicio: onde.x, barra: (esquerda, largura), ponto: None });
        }
        na_alca
    }

    /// O mouse andou. `Pega`: pergunte ao painel, responda com `pegou` e chame `anda` de novo com o mesmo lugar; só então vem o `Leva`.
    pub fn anda(&mut self, onde: Point<Pixels>, barra: Bounds<Pixels>, apertado: bool) -> Mao {
        let Some(Aperto { inicio, barra: (esquerda, largura), ponto }) = self.0 else {
            return Mao::Nada;
        };
        let mudou = |antes: Pixels, agora: Pixels| (antes - agora).abs() >= px(0.5);
        // O botão subiu fora daqui, sem aviso; ou a barra mudou de lugar ou de tamanho, e o caminho da mão não vale mais.
        if !apertado || mudou(esquerda, barra.left()) || mudou(largura, barra.size.width) {
            return self.perdeu();
        }
        let andou = onde.x - inicio;
        match ponto {
            None if andou.abs() < TREMOR => Mao::Nada,
            None => Mao::Pega,
            Some(ponto) => {
                let passo = f64::from(TETO) / f64::from(largura - ALCA);
                let vai = arredonda(f64::from(ponto) + f64::from(andou) * passo);
                Mao::Leva(vai.clamp(0, TETO.into()) as i32)
            }
        }
    }

    /// O ponto que a barra tinha na hora em que o painel aceitou. Nada: ele recusou, e a mão está vazia.
    pub fn pegou(&mut self, ponto: Option<i32>) {
        self.0 = self.0.filter(|_| ponto.is_some()).map(|aperto| Aperto { ponto, ..aperto });
    }

    /// `Larga`, ou `Nada` se foi só um clique.
    pub fn sobe(&mut self) -> Mao {
        self.acaba(Mao::Larga)
    }

    /// O Windows tomou o mouse, ou a janela andou. `Desiste`, ou `Nada` se foi só um clique.
    pub fn perdeu(&mut self) -> Mao {
        self.acaba(Mao::Desiste)
    }

    /// Larga sem avisar ninguém.
    pub fn solta(&mut self) {
        self.0 = None;
    }

    /// Do botão embaixo até o fim, com ou sem `Pega`.
    pub fn na_mao(&self) -> bool {
        self.0.is_some()
    }

    fn acaba(&mut self, como: Mao) -> Mao {
        let levando = self.levando();
        self.0 = None;
        if levando { como } else { Mao::Nada }
    }

    fn levando(&self) -> bool {
        self.0.is_some_and(|aperto| aperto.ponto.is_some())
    }
}

type Aviso = Box<dyn Fn(Point<Pixels>, Bounds<Pixels>, bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct BarraDeCorrente {
    id: ElementId,
    nome: SharedString,
    v: painel::Barra,
    a: Arrasto,
    desce: Option<Aviso>,
    anda: Option<Aviso>,
    sobe: Option<Aviso>,
}

/// `nome` é o que um leitor de tela diz.
pub fn barra(
    id: impl Into<ElementId>,
    nome: impl Into<SharedString>,
    v: painel::Barra,
    a: Arrasto,
) -> BarraDeCorrente {
    BarraDeCorrente { id: id.into(), nome: nome.into(), v, a, desce: None, anda: None, sobe: None }
}

/// Cada aviso traz o lugar do mouse, os limites da barra e se o botão está apertado. Depois que o botão desce nela, os avisos chegam também de fora da barra, até ele subir.
impl BarraDeCorrente {
    pub fn ao_descer(
        mut self,
        f: impl Fn(Point<Pixels>, Bounds<Pixels>, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.desce = Some(Box::new(f));
        self
    }
    pub fn ao_andar(
        mut self,
        f: impl Fn(Point<Pixels>, Bounds<Pixels>, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.anda = Some(Box::new(f));
        self
    }
    pub fn ao_subir(
        mut self,
        f: impl Fn(Point<Pixels>, Bounds<Pixels>, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.sobe = Some(Box::new(f));
        self
    }
}

impl RenderOnce for BarraDeCorrente {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, nome, v, a, desce, anda, sobe } = self;
        div()
            .id(id)
            .test_support()
            .role(Role::Slider)
            .aria_label(nome)
            .aria_max_numeric_value(f64::from(TETO) / 100.)
            .when_some(v.ponto, |d, p| d.aria_numeric_value(f64::from(p) / 100.).aria_value(numero(&v, p)))
            .w_full()
            .h(ALTO + px(2.) + LINHA)
            .child(
                canvas(
                    |limites, window, _| window.insert_hitbox(limites, HitboxBehavior::Normal),
                    move |limites, alvo, window, cx| {
                        pinta(limites, &v, a.levando(), window, cx);
                        if a.na_mao() {
                            window.set_window_cursor_style(CursorStyle::PointingHand);
                        } else if v.pode {
                            window.set_cursor_style(CursorStyle::PointingHand, &alvo);
                        }
                        escuta(limites, alvo, a.na_mao(), [desce, anda, sobe], window);
                    },
                )
                .size_full(),
            )
    }
}

/// O número da alça: "20,0 mA", ou "até 20,0 mA" enquanto a corrente ainda não chegou lá.
fn numero(v: &painel::Barra, ponto: i32) -> String {
    let ate = if v.pedida.is_some_and(|pedida| ponto > pedida) { "até " } else { "" };
    format!("{ate}{} mA", ma(ponto))
}

/// Os avisos do mouse. Os lugares vão na medida da tela: assim, se a janela anda com a alça na mão, `Arrasto` vê.
/// Entre o botão descer e o próximo desenho a janela ainda não disse se a alça está na mão, e por isso `segue` vale desde já.
fn escuta(
    limites: Bounds<Pixels>,
    alvo: Hitbox,
    na_mao: bool,
    [desce, anda, sobe]: [Option<Aviso>; 3],
    window: &mut Window,
) {
    let avisa = move |f: &Option<Aviso>, onde: Point<Pixels>, apertado, window: &mut Window, cx: &mut App| {
        if let Some(f) = f {
            let janela = window.bounds().origin;
            f(janela + onde, limites + janela, apertado, window, cx);
        }
    };
    let segue = Rc::new(Cell::new(na_mao));
    window.on_mouse_event({
        let segue = segue.clone();
        move |e: &MouseDownEvent, fase, window, cx| {
            if fase.bubble() && e.button == MouseButton::Left && alvo.is_hovered(window) {
                window.prevent_default(); // o teclado fica onde está
                segue.set(true);
                avisa(&desce, e.position, true, window, cx);
            }
        }
    });
    window.on_mouse_event({
        let segue = segue.clone();
        move |e: &MouseMoveEvent, fase, window, cx| {
            if fase.capture() && segue.get() {
                avisa(&anda, e.position, e.dragging(), window, cx);
            }
        }
    });
    window.on_mouse_event(move |e: &MouseUpEvent, fase, window, cx| {
        if fase.capture() && e.button == MouseButton::Left && segue.replace(false) {
            avisa(&sobe, e.position, false, window, cx);
        }
    });
}

fn pinta(limites: Bounds<Pixels>, v: &painel::Barra, levando: bool, window: &mut Window, cx: &mut App) {
    let meio = limites.top() + ALTO / 2.;
    let em = |corrente| limites.left() + lugar(corrente, limites.size.width);
    let mut faixa = |ate: Pixels, cor: Rgba| {
        let canto = point(em(0) - GROSSO / 2., meio - GROSSO / 2.);
        let fundo = fill(Bounds::new(canto, size(ate - em(0) + GROSSO, GROSSO)), cor);
        window.paint_quad(fundo.corner_radii(GROSSO / 2.));
    };
    faixa(em(TETO), tema::TRILHO);
    for (corrente, cor) in [(v.pedida, tema::CLARO), (v.agora, tema::CHEIO)] {
        if let Some(corrente) = corrente.filter(|c| *c > 0) {
            faixa(em(corrente), cor);
        }
    }

    if let Some(ponto) = v.ponto {
        alca(point(em(ponto), meio), v.pode, levando, window);
    }
    for (texto, x) in textos(v, limites.size.width, window) {
        let onde = limites.origin + point(x, ALTO + px(2.));
        texto.paint(onde, LINHA, TextAlign::Left, None, window, cx).ok();
    }
}

/// Os textos embaixo da barra, e onde cada um começa, contado da esquerda dela. O "0 mA" e o "50 mA" somem quando o número da alça chega perto deles.
fn textos(v: &painel::Barra, largura: Pixels, window: &mut Window) -> Vec<(ShapedLine, Pixels)> {
    let mut todos = vec![];
    // onde o número da alça começa e acaba. Sem ele, nada atrapalha as pontas
    let (mut de, mut ate) = (largura, px(0.));
    if let Some(ponto) = v.ponto {
        let cor = if v.pode { tema::TINTA } else { tema::CLARA };
        let texto = tema::linha(numero(v, ponto), tema::MIUDA, true, cor, window);
        de = (lugar(ponto, largura) - texto.width() / 2.).min(largura - texto.width()).max(px(0.));
        ate = de + texto.width();
        todos.push((texto, de));
    }
    let zero = tema::linha("0 mA", tema::MIUDA, false, tema::CLARA, window);
    if zero.width() + PERTO <= de {
        todos.push((zero, px(0.)));
    }
    let fim = format!("{} mA", TETO / 100);
    let fim = tema::linha(fim, tema::MIUDA, false, tema::CLARA, window);
    let x = largura - fim.width();
    if ate + PERTO <= x {
        todos.push((fim, x));
    }
    todos
}

/// A alça, em pontos inteiros da tela: assim os três riscos ficam nítidos e iguais dos dois lados.
fn alca(centro: Point<Pixels>, pode: bool, levando: bool, window: &mut Window) {
    let centro = window.pixel_snap_point(centro);
    let [meia, meio_risco, vao] = [ALCA / 2., px(0.8), px(4.)].map(|x| window.pixel_snap(x));
    let cor = if pode { tema::TINTA } else { tema::APAGADO };
    let (papel, borda) = if levando { (tema::PEGO, px(2.4)) } else { (tema::PAPEL, px(1.4)) };
    let caixa = |x: Pixels, meia_largura: Pixels, altura: Pixels| {
        Bounds::new(point(x - meia_largura, centro.y - altura / 2.), size(meia_largura * 2., altura))
    };
    let corpo = fill(caixa(centro.x, meia, ALTO), papel);
    window.paint_quad(corpo.corner_radii(px(4.)).border_widths(borda).border_color(cor));
    for x in [centro.x - vao, centro.x, centro.x + vao] {
        window.paint_quad(fill(caixa(x, meio_risco, px(10.)), cor));
    }
}

#[cfg(test)]
mod testes {
    use super::{Arrasto, Mao, PERTO, barra, lugar, textos};
    use gpui_kit::component::button::Button;
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Bounds, Context, Entity, FocusHandle, InputEvent,
        InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
        ParentElement, Pixels, Point, Render, ScrollDelta, StatefulInteractiveElement, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    };
    use nucleo::painel;

    /// 300 pontos da tela para 50 mA: cada ponto vale 16,67 centésimos.
    const BARRA: Bounds<Pixels> =
        Bounds { origin: Point { x: px(100.), y: px(50.) }, size: size(px(318.), px(42.)) };

    fn ligada(ponto: i32) -> painel::Barra {
        painel::Barra { pode: true, pedida: Some(ponto), agora: Some(ponto), ponto: Some(ponto) }
    }

    /// Um ponto da tela, contado do centro da alça e do topo da barra.
    fn da_alca(ponto: i32, dx: f32, y: f32) -> Point<Pixels> {
        BARRA.origin + point(lugar(ponto, BARRA.size.width) + px(dx), px(y))
    }

    /// Com a alça de 10 mA na mão, já aceita pelo painel.
    fn na_mao() -> Arrasto {
        let mut a = Arrasto::default();
        assert!(a.desce(da_alca(1000, 0., 12.), BARRA, &ligada(1000)));
        assert_eq!(a.anda(da_alca(1000, 3., 12.), BARRA, true), Mao::Pega);
        a.pegou(Some(1000));
        a
    }

    #[test]
    fn so_vale_na_alca() {
        let v = ligada(1000);
        let vale = |dx, y, v: painel::Barra| Arrasto::default().desce(da_alca(1000, dx, y), BARRA, &v);
        for (dx, y) in [(0., 0.), (18., 12.), (-18., 12.), (0., 28.)] {
            assert!(vale(dx, y, v), "{dx} {y}");
        }
        for (dx, y) in [(18.5, 12.), (-18.5, 12.), (200., 12.), (0., 28.5), (0., 41.), (0., -1.)] {
            assert!(!vale(dx, y, v), "{dx} {y}");
        }
        assert!(!vale(0., 12., painel::Barra { pode: false, ..v }));
        assert!(!vale(0., 12., painel::Barra { ponto: None, ..v }));
        assert!(!na_mao().desce(da_alca(1000, 0., 12.), BARRA, &v), "já está na mão");
        let nenhuma = Bounds::default();
        assert!(!Arrasto::default().desce(Point::default(), nenhuma, &ligada(0)), "barra sem tamanho");
    }

    #[test]
    fn um_clique_nao_muda_nada() {
        let mut a = Arrasto::default();
        for acaba in [Arrasto::sobe, Arrasto::perdeu] {
            assert!(a.desce(da_alca(1000, 9., 12.), BARRA, &ligada(1000)));
            assert!(a.na_mao());
            assert_eq!(a.anda(da_alca(1000, 9., 20.), BARRA, true), Mao::Nada);
            assert_eq!(acaba(&mut a), Mao::Nada);
            assert!(!a.na_mao());
            assert_eq!(a.anda(da_alca(1000, 90., 12.), BARRA, true), Mao::Nada);
        }
    }

    #[test]
    fn a_mao_treme_ate_tres_pontos() {
        for lado in [1., -1.] {
            let mut a = Arrasto::default();
            a.desce(da_alca(1000, 5., 12.), BARRA, &ligada(1000));
            assert_eq!(a.anda(da_alca(1000, 5. + 2.9 * lado, 12.), BARRA, true), Mao::Nada);
            assert_eq!(a.anda(da_alca(1000, 5. + 3. * lado, 12.), BARRA, true), Mao::Pega);
            assert_eq!(
                a.anda(da_alca(1000, 5. + 3. * lado, 12.), BARRA, true),
                Mao::Pega,
                "sem resposta, pergunta"
            );
            a.pegou(Some(1000));
            let leva = 1000 + 50 * lado as i32;
            assert_eq!(a.anda(da_alca(1000, 5. + 3. * lado, 12.), BARRA, true), Mao::Leva(leva));
        }
    }

    #[test]
    fn conta_quanto_a_mao_andou() {
        let mut a = na_mao();
        for (dx, leva) in [(30., 1500), (-30., 500), (0., 1000), (1., 1017), (900., 5000), (-900., 0)] {
            // de fora da barra também, para cima ou para baixo
            assert_eq!(a.anda(da_alca(1000, dx, 300.), BARRA, true), Mao::Leva(leva), "{dx}");
        }
        // O ponto é o da hora em que o painel aceitou, e não o de quando o botão desceu.
        a = Arrasto::default();
        a.desce(da_alca(1000, 0., 12.), BARRA, &ligada(1000));
        a.anda(da_alca(1000, 6., 12.), BARRA, true);
        a.pegou(Some(1200));
        assert_eq!(a.anda(da_alca(1000, 6., 12.), BARRA, true), Mao::Leva(1300));
    }

    #[test]
    fn o_meio_vai_para_o_par() {
        // meio centésimo por ponto da tela
        let barra = Bounds::new(Point::default(), size(px(10018.), px(42.)));
        let x = |dx: f32| point(lugar(1000, barra.size.width) + px(dx), px(12.));
        let mut a = Arrasto::default();
        a.desce(x(0.), barra, &ligada(1000));
        a.anda(x(3.), barra, true);
        a.pegou(Some(1000));
        for (dx, leva) in [(3., 1002), (5., 1002), (7., 1004), (-3., 998)] {
            assert_eq!(a.anda(x(dx), barra, true), Mao::Leva(leva), "{dx}");
        }
    }

    #[test]
    fn soltar_larga_uma_vez() {
        let mut a = na_mao();
        assert_eq!((a.sobe(), a.na_mao(), a.sobe()), (Mao::Larga, false, Mao::Nada));
        a = na_mao();
        assert_eq!((a.perdeu(), a.na_mao(), a.perdeu()), (Mao::Desiste, false, Mao::Nada));
        a = na_mao();
        a.solta();
        assert_eq!((a.na_mao(), a.sobe()), (false, Mao::Nada));
    }

    #[test]
    fn o_botao_solto_fora_desiste() {
        let mut a = na_mao();
        assert_eq!(a.anda(da_alca(1000, 30., 12.), BARRA, false), Mao::Desiste);
        assert!(!a.na_mao());
        a.desce(da_alca(1000, 0., 12.), BARRA, &ligada(1000));
        assert_eq!(a.anda(da_alca(1000, 30., 12.), BARRA, false), Mao::Nada, "ainda era só um clique");
        assert!(!a.na_mao());
    }

    #[test]
    fn a_barra_que_mudou_desiste() {
        let mudou = |dx, dy, largura| {
            let barra = Bounds::new(
                BARRA.origin + point(px(dx), px(dy)),
                size(BARRA.size.width + px(largura), px(42.)),
            );
            na_mao().anda(da_alca(1000, 30., 12.), barra, true)
        };
        assert_eq!(mudou(0., 0., 0.), Mao::Leva(1500));
        assert_eq!(mudou(0., 200., 0.), Mao::Leva(1500), "rolar a página não muda o caminho da mão");
        for (dx, largura) in [(1., 0.), (-1., 0.), (0., 1.), (0., -40.)] {
            assert_eq!(mudou(dx, 0., largura), Mao::Desiste, "{dx} {largura}");
        }
    }

    #[test]
    fn a_recusa_do_painel_esvazia_a_mao() {
        let mut a = Arrasto::default();
        a.desce(da_alca(1000, 0., 12.), BARRA, &ligada(1000));
        assert_eq!(a.anda(da_alca(1000, 9., 12.), BARRA, true), Mao::Pega);
        a.pegou(None);
        assert!(!a.na_mao());
        assert_eq!(a.anda(da_alca(1000, 90., 12.), BARRA, true), Mao::Nada);
        assert_eq!(a.sobe(), Mao::Nada);
        a.pegou(Some(1000));
        assert!(!a.na_mao(), "a resposta atrasada não põe a alça de volta na mão");
    }

    /// Uma janela com a barra, um botão ao lado, um fundo que toma o teclado de quem o clica e um painel de mentira.
    struct Bancada {
        fundo: FocusHandle,
        v: painel::Barra,
        a: Arrasto,
        aceita: bool,
        disse: Vec<Mao>,
        /// onde a barra disse que estava
        lugar: Bounds<Pixels>,
        largura: f32,
    }

    impl Bancada {
        fn anda(&mut self, onde: Point<Pixels>, barra: Bounds<Pixels>, apertado: bool) {
            self.lugar = barra;
            let mut mao = self.a.anda(onde, barra, apertado);
            if mao == Mao::Pega {
                self.disse.push(mao);
                self.a.pegou(self.v.ponto.filter(|_| self.aceita));
                mao = self.a.anda(onde, barra, apertado);
            }
            if let Mao::Leva(ponto) = mao {
                self.v.ponto = Some(ponto);
            }
            self.disse.push(mao);
        }
    }

    impl Render for Bancada {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let eu = cx.entity();
            let avisa = |f: fn(&mut Bancada, Point<Pixels>, Bounds<Pixels>, bool)| {
                let eu = eu.clone();
                move |onde: Point<Pixels>,
                      barra: Bounds<Pixels>,
                      apertado: bool,
                      _: &mut Window,
                      cx: &mut App| {
                    eu.update(cx, |b, cx| {
                        f(b, onde, barra, apertado);
                        cx.notify();
                    });
                }
            };
            let peca = barra("barra", "Corrente", self.v, self.a)
                .ao_descer(avisa(|b, onde, barra, _| {
                    b.a.desce(onde, barra, &b.v);
                }))
                .ao_andar(avisa(Bancada::anda))
                .ao_subir(avisa(|b, _, _, _| {
                    let mao = b.a.sobe();
                    b.disse.push(mao);
                }));
            div()
                .id("rola")
                .test_support()
                .track_focus(&self.fundo)
                .size_full()
                .p_4()
                .overflow_y_scroll()
                .child(Button::new("ao-lado").label("Ao lado"))
                .child(div().w(px(self.largura)).child(peca))
                .child(div().h(px(2000.)))
        }
    }

    async fn abre(cx: &mut TestAppContext, v: painel::Barra) -> (AnyWindowHandle, Entity<Bancada>) {
        cx.update(gpui_kit::init);
        let tamanho = Bounds::new(point(px(300.), px(200.)), size(px(640.), px(480.)));
        let opcoes =
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(tamanho)), ..Default::default() };
        let nova = Bancada {
            fundo: cx.update(|cx| cx.focus_handle()),
            v,
            a: Arrasto::default(),
            aceita: true,
            disse: vec![],
            lugar: Bounds::default(),
            largura: 318.,
        };
        let janela = cx.update(|cx| gpui_kit::open_window(opcoes, cx, |_, cx| cx.new(|_| nova)));
        janela.await.expect("a janela de mentira abre")
    }

    #[gpui_kit::test]
    async fn arrastar_a_alca_leva_e_larga(cx: &mut TestAppContext) {
        let (janela, bancada) = abre(cx, ligada(1000)).await;
        cx.update_window(janela, |_, window, cx| {
            window.render_frame(cx);
            let peca = window.find("barra");
            assert_eq!((peca.numeric_value(), peca.value()), (Some(10.), Some("10,0 mA")));
            let na_janela = peca.bounds();
            let alca = na_janela.origin + point(lugar(1000, px(318.)), px(12.));
            // acaba longe da barra: os avisos seguem até o botão subir
            window.drag(alca, alca + point(px(60.), px(200.)), cx);
            let b = bancada.read(cx);
            assert_eq!(b.disse[0], Mao::Pega);
            assert_eq!(b.disse[b.disse.len() - 2..], [Mao::Leva(2000), Mao::Larga]);
            let na_tela = na_janela + point(px(300.), px(200.));
            assert_eq!(b.lugar, na_tela, "se a janela anda, o lugar muda, e a mão desiste");
            assert_eq!(window.find("barra").value(), Some("até 20,0 mA"));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    async fn os_textos_cabem_e_nao_se_encostam(cx: &mut TestAppContext) {
        let (janela, _) = abre(cx, ligada(0)).await;
        cx.update_window(janela, |_, window, _| {
            let largura = px(240.);
            for ponto in (0..=5000).step_by(50) {
                for pedida in [ponto, 0] {
                    let v = painel::Barra { pedida: Some(pedida), ..ligada(ponto) };
                    let mut todos: Vec<_> = textos(&v, largura, window)
                        .iter()
                        .map(|(texto, x)| (*x, *x + texto.width()))
                        .collect();
                    let (de, ate) = todos[0];
                    assert!(ate - de < largura / 2., "{ponto}: o número da alça é largo demais");
                    let sobra = ((de + ate) / 2. - lugar(ponto, largura)).abs();
                    assert!(
                        sobra < px(0.01) || de == px(0.) || (ate - largura).abs() < px(0.01),
                        "{ponto}: o número fica embaixo da alça"
                    );
                    todos.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                    assert!(todos.len() > 1, "{ponto}: uma das pontas está sempre escrita");
                    assert!(todos[0].0 >= px(0.) && todos[todos.len() - 1].1 <= largura + px(0.01));
                    for dois in todos.windows(2) {
                        assert!(dois[0].1 + PERTO <= dois[1].0, "{ponto}: {todos:?}");
                    }
                }
            }
        })
        .unwrap();
    }

    #[gpui_kit::test]
    async fn clique_roda_e_teclado_nao_mudam_a_corrente(cx: &mut TestAppContext) {
        let (janela, bancada) = abre(cx, ligada(1000)).await;
        cx.update_window(janela, |_, window, cx| {
            window.render_frame(cx);
            window.press("tab", cx);
            assert_eq!(window.find("ao-lado").focused(), Some(true));
            for dx in [lugar(1000, px(318.)), px(250.)] {
                window.click_at("barra", point(dx, px(12.)), cx);
                assert_eq!(window.find("ao-lado").focused(), Some(true), "o teclado fica onde está");
            }
            for tecla in ["left", "right", "up", "home", "end", "pageup"] {
                window.press(tecla, cx);
            }
            window.press("tab", cx);
            assert_eq!(window.find("ao-lado").focused(), Some(true), "a barra não recebe o teclado");
            let antes = window.find("barra").bounds().top();
            window.scroll("barra", ScrollDelta::Pixels(point(px(0.), px(-30.))), cx);
            assert!(window.find("barra").bounds().top() < antes, "a roda em cima da barra rola a página");
            let b = bancada.read(cx);
            assert_eq!(b.v, ligada(1000));
            assert!(b.disse.iter().all(|mao| *mao == Mao::Nada), "{:?}", b.disse);
        })
        .unwrap();
    }

    /// Aperta a alça, arrasta 30 pontos e muda alguma coisa com o botão ainda embaixo.
    async fn com_a_mao_na_alca(
        cx: &mut TestAppContext,
        muda: impl FnOnce(&mut Bancada),
        apertado: Option<MouseButton>,
    ) -> Vec<Mao> {
        let (janela, bancada) = abre(cx, ligada(1000)).await;
        cx.update_window(janela, |_, window, cx| {
            window.render_frame(cx);
            let alca = window.find("barra").bounds().origin + point(lugar(1000, px(318.)), px(12.));
            let anda = |dx, pressed_button, window: &mut Window, cx: &mut App| {
                let e = MouseMoveEvent {
                    position: alca + point(px(dx), px(0.)),
                    pressed_button,
                    ..Default::default()
                };
                window.dispatch_event(e.to_platform_input(), cx);
                window.render_frame(cx);
            };
            anda(0., None, window, cx);
            let desce = MouseDownEvent {
                position: alca,
                click_count: 2, // o segundo clique de um clique duplo também pega
                ..Default::default()
            };
            window.dispatch_event(desce.to_platform_input(), cx);
            // sem desenhar de novo: o primeiro movimento já conta
            let e = MouseMoveEvent {
                position: alca + point(px(30.), px(0.)),
                pressed_button: Some(MouseButton::Left),
                ..Default::default()
            };
            window.dispatch_event(e.to_platform_input(), cx);
            assert_eq!(bancada.read(cx).disse[..2], [Mao::Pega, Mao::Leva(1500)]);
            bancada.update(cx, |b, cx| {
                b.disse.clear();
                muda(b);
                cx.notify();
            });
            window.render_frame(cx);
            anda(36., apertado, window, cx);
            let sobe = MouseUpEvent { position: alca, click_count: 1, ..Default::default() };
            window.dispatch_event(sobe.to_platform_input(), cx);
            window.render_frame(cx);
            assert!(!bancada.read(cx).a.na_mao());
            bancada.read(cx).disse.clone()
        })
        .unwrap()
    }

    #[gpui_kit::test]
    async fn so_o_botao_esquerdo_vale(cx: &mut TestAppContext) {
        let (janela, bancada) = abre(cx, ligada(1000)).await;
        cx.update_window(janela, |_, window, cx| {
            window.render_frame(cx);
            let position = window.find("barra").bounds().origin + point(lugar(1000, px(318.)), px(12.));
            let mut botao = |button, desce, cx: &mut App| {
                let e = if desce {
                    MouseDownEvent { button, position, click_count: 1, ..Default::default() }
                        .to_platform_input()
                } else {
                    MouseUpEvent { button, position, click_count: 1, ..Default::default() }
                        .to_platform_input()
                };
                window.dispatch_event(e, cx);
                window.render_frame(cx);
                bancada.read(cx).a.na_mao()
            };
            assert!(!botao(MouseButton::Right, true, cx));
            assert!(!botao(MouseButton::Right, false, cx));
            assert!(botao(MouseButton::Left, true, cx));
            assert!(botao(MouseButton::Right, false, cx), "o outro botão não larga a alça");
            assert!(!botao(MouseButton::Left, false, cx));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    async fn o_que_acontece_com_a_alca_na_mao(cx: &mut TestAppContext) {
        let esquerdo = Some(MouseButton::Left);
        let segue = com_a_mao_na_alca(cx, |_| (), esquerdo).await;
        assert_eq!(segue, [Mao::Leva(1600), Mao::Larga]);
        // Desligar a barra não solta a mão: quem solta é a resposta ao próximo `Leva`.
        let desligada = com_a_mao_na_alca(cx, |b| b.v.pode = false, esquerdo).await;
        assert_eq!(desligada, [Mao::Leva(1600), Mao::Larga]);
        let recusada = com_a_mao_na_alca(cx, |b| b.a.solta(), esquerdo).await;
        assert_eq!(recusada, []);
        let solta_fora = com_a_mao_na_alca(cx, |_| (), None).await;
        assert_eq!(solta_fora, [Mao::Desiste]);
        let esticada = com_a_mao_na_alca(cx, |b| b.largura += 40., esquerdo).await;
        assert_eq!(esticada, [Mao::Desiste]);
    }
}
