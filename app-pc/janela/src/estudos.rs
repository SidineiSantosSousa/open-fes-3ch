//! A página dos programas de estudos: aviso, lista, ficha, desenho e escolhas. O que ela diz, e quando já dá para usar, vem de `nucleo::fichas`.

use crate::{desenho::desenho, tema};
use gpui_kit::base::input::Copy;
use gpui_kit::base::{ElementExt, SelectableText, TextSelection};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::label::Label;
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{ActiveTheme, Disableable, IndexPath, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::fichas::{Escolhido, Fichas, Item, Tom, Trecho};
use std::ops::Range;

const AVISO: &str = "Registros de estudos, não recomendação. Aqui servem só para repetir a forma dos pulsos numa carga artificial. Nunca com uma pessoa ligada à placa.";
/// quanto a ficha anda a cada seta do teclado
const PASSO: Pixels = px(42.);
/// numa janela muito larga a ficha para aqui: linha comprida demais é ruim de ler
const LARGA: Pixels = px(700.);

/// A pessoa saiu da página. Nada: ela não escolheu.
#[derive(Clone, Debug, PartialEq)]
pub struct Levou(pub Option<Escolhido>);

pub struct Estudos {
    f: Fichas,
    lista: Rolagem,
    ficha: Rolagem,
    /// Ctrl+A na ficha
    tudo: bool,
    etapas: Entity<SelectState<Vec<&'static str>>>,
    _escuta: [Subscription; 2],
}

/// Uma parte que rola e recebe o teclado.
struct Rolagem {
    foco: FocusHandle,
    rola: ScrollHandle,
}

impl Rolagem {
    fn nova(cx: &mut App) -> Rolagem {
        Rolagem { foco: cx.focus_handle().tab_stop(true), rola: ScrollHandle::new() }
    }
}

impl EventEmitter<Levou> for Estudos {}

impl Focusable for Estudos {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.lista.foco.clone()
    }
}

impl Estudos {
    /// Abre no programa que já estava escolhido, ou no primeiro, com o teclado na lista.
    pub fn nova(codigo: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let f = Fichas::nova(codigo);
        let etapas = cx.new(|cx| SelectState::new(f.etapas(), Some(IndexPath::new(0)), window, cx));
        let troca = cx.subscribe_in(&etapas, window, |e, etapas, _: &SelectEvent<_>, window, cx| {
            e.f.etapa = etapas.read(cx).selected_index(cx).map_or(0, |ix| ix.row);
            e.do_comeco(window, cx);
        });
        // mais estreita, as linhas da lista quebram: a escolhida continua à vista
        let mudou = cx.observe_window_bounds(window, |e, _, _| e.mostra_na_lista());
        let [lista, ficha] = [Rolagem::nova(cx), Rolagem::nova(cx)];
        window.focus(&lista.foco, cx);
        let e = Estudos { f, lista, ficha, tudo: false, etapas, _escuta: [troca, mudou] };
        e.mostra_na_lista();
        e
    }

    fn escolhe(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        if self.f.item == item {
            return;
        }
        self.f.escolhe(item);
        let nomes = self.f.etapas();
        self.etapas.update(cx, |etapas, cx| {
            etapas.set_items(nomes, window, cx);
            etapas.set_selected_index(Some(IndexPath::new(0)), window, cx);
        });
        self.mostra_na_lista();
        self.do_comeco(window, cx);
    }

    /// O texto da ficha é outro: ela volta para o alto, sem nada selecionado.
    fn do_comeco(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        TextSelection::clear(window, cx);
        self.tudo = false;
        self.ficha.rola.set_offset(Point::default());
        cx.notify();
    }

    fn lugar_na_lista(&self) -> usize {
        self.f.itens().iter().position(|(item, _)| *item == self.f.item).unwrap_or(0)
    }

    fn mostra_na_lista(&self) {
        self.lista.rola.scroll_to_item(self.lugar_na_lista());
    }

    fn usa(&mut self, cx: &mut Context<Self>) {
        if let Some(escolhido) = self.f.escolhido() {
            cx.emit(Levou(Some(escolhido)));
        }
    }

    fn tecla_na_lista(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (itens, aqui) = (self.f.itens(), self.lugar_na_lista());
        let vai = match e.keystroke.key.as_str() {
            "up" => aqui.saturating_sub(1),
            "down" => (aqui + 1).min(itens.len() - 1),
            "home" | "pageup" => 0,
            "end" | "pagedown" => itens.len() - 1,
            // presa desde o botão que abriu a página, ela não vale
            "enter" if !e.is_held => return self.usa(cx),
            _ => return,
        };
        self.escolhe(itens[vai].0, window, cx);
        cx.stop_propagation();
    }

    fn tecla_na_ficha(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let rola = &self.ficha.rola;
        let (alto, fim) = (rola.bounds().size.height, rola.max_offset().y);
        let desce = match e.keystroke.key.as_str() {
            "up" => -PASSO,
            "down" => PASSO,
            "pageup" => PASSO - alto,
            "pagedown" => alto - PASSO,
            "home" => -fim,
            "end" => fim,
            "a" if e.keystroke.modifiers.control => {
                TextSelection::clear(window, cx);
                self.tudo = true;
                px(0.)
            }
            "enter" if !e.is_held => return self.usa(cx),
            _ => return,
        };
        rola.set_offset(point(px(0.), (rola.offset().y - desce).clamp(-fim, px(0.))));
        cx.stop_propagation();
        cx.notify();
    }

    fn copia(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.tudo {
            let texto = self.f.texto().into_iter().map(|t| t.texto).collect();
            cx.write_to_clipboard(ClipboardItem::new_string(texto));
        } else {
            cx.propagate(); // o que o mouse selecionou, quem copia é a janela
        }
    }
}

impl Render for Estudos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // no branco: na cor de trás da janela a letra laranja não se lê bem
        let aviso = div()
            .px_4()
            .py_1p5()
            .border_b_1()
            .border_color(tema::TRILHO)
            .child(Label::new(AVISO).text_color(tema::AMBAR).font_semibold());
        let tres = h_flex()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .child(self.lista(window, cx))
            .child(self.ficha(window, cx))
            .child(self.braco(cx));
        v_flex()
            .size_full()
            .items_stretch()
            .bg(tema::PAPEL)
            .border_1()
            .border_color(tema::TRILHO)
            .rounded_lg()
            .overflow_hidden()
            .text_sm()
            .text_color(tema::TINTA_DA_FICHA)
            .on_action(cx.listener(Self::copia))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|e, _, _, cx| {
                    if std::mem::take(&mut e.tudo) {
                        cx.notify();
                    }
                }),
            )
            .child(aviso)
            .child(tres)
            .child(self.escolhas(cx))
    }
}

impl Estudos {
    fn lista(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let com_teclado = self.lista.foco.is_focused(window);
        let linhas = self.f.itens().into_iter().enumerate().map(|(i, (item, nome))| {
            let (id, titulo) = match item {
                Item::Grupo(n) => (format!("titulo-{}", self.f.b.grupos[n].codigo), true),
                Item::Estudo(n) => (format!("estudo-{}", self.f.b.programas[n].codigo), false),
            };
            let escolhida = item == self.f.item;
            let faixa = div()
                .py_0p5()
                .pr_2()
                .rounded_md()
                .map(|d| if titulo { d.pl_2().font_bold() } else { d.pl_4() })
                .map(|d| match (escolhida, com_teclado) {
                    (true, true) => d.bg(tema::CHEIO).text_color(tema::PAPEL),
                    (true, false) => d.bg(tema::PEGO),
                    (false, _) => d.hover(|d| d.bg(tema::FUNDO)),
                })
                .child(nome);
            // o vão em volta da faixa é da linha: rolada até a borda, ela não encosta
            div()
                .id(SharedString::from(id))
                .test_support()
                .role(Role::ListBoxOption)
                .aria_label(nome)
                .aria_selected(escolhida)
                .py_0p5()
                .when(titulo && i > 0, |d| d.mt_2())
                .child(faixa)
                .on_click(cx.listener(move |e, _, window, cx| e.escolhe(item, window, cx)))
        });
        let lista = div()
            .id("lista")
            .test_support()
            .role(Role::ListBox)
            .aria_label("Programas de estudos")
            .track_focus(&self.lista.foco)
            .on_key_down(cx.listener(Self::tecla_na_lista))
            .size_full()
            .p_2()
            .pr_4()
            .line_height(relative(1.3))
            .overflow_y_scroll()
            .track_scroll(&self.lista.rola)
            .children(linhas);
        div()
            .relative()
            .flex_none()
            .w(relative(0.31))
            .max_w(px(310.))
            .border_r_1()
            .border_color(tema::TRILHO)
            .child(lista)
            .vertical_scrollbar(&self.lista.rola)
    }

    fn ficha(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let com_teclado = self.ficha.foco.is_focused(window) && window.last_input_was_keyboard();
        let fundo = self.tudo.then(|| cx.theme().selection);
        let partes = paragrafos(&self.f.texto()).into_iter().enumerate().map(|(i, p)| {
            let marcas = p.partes.into_iter().map(|(onde, tom, forte)| {
                let marca = HighlightStyle {
                    color: Some(tom_da_ficha(tom).into()),
                    font_weight: forte.then_some(FontWeight::BOLD),
                    background_color: fundo,
                    ..Default::default()
                };
                (onde, marca)
            });
            // o leitor de tela ouve um parágrafo por vez
            let linha =
                div().id(("linha-da-ficha", i)).test_support().role(Role::Label).aria_value(p.texto.clone());
            let texto = SelectableText::new(("paragrafo", i), p.texto).highlights(marcas).in_paint_order();
            linha.when(p.titulo, |d| d.text_xl().line_height(relative(1.25))).child(texto)
        });
        let ficha = div()
            .id("ficha")
            .test_support()
            .role(Role::Document)
            .aria_label("Ficha do programa")
            .track_focus(&self.ficha.foco)
            .on_key_down(cx.listener(Self::tecla_na_ficha))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.ficha.rola)
            .child(v_flex().items_stretch().gap_3().p_4().pr_6().line_height(relative(1.5)).children(partes));
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .max_w(LARGA)
            .child(ficha.contain_text_selection("so-a-ficha"))
            .vertical_scrollbar(&self.ficha.rola)
            .when(com_teclado, |d| d.child(div().absolute().inset_0().border_2().border_color(tema::CHEIO)))
    }

    fn braco(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let eletrodos = self.f.estudo().map(|p| &p.eletrodos);
        let mao = Checkbox::new("mao-esquerda")
            .label("Desenhar a mão esquerda")
            .pr_1() // para o contorno do teclado não encostar na letra
            .checked(self.f.esquerda)
            .on_change(cx.listener(|e, esquerda, _, cx| {
                e.f.esquerda = *esquerda;
                cx.notify();
            }));
        v_flex()
            .flex_1()
            .min_w_0()
            .items_start()
            .gap_2()
            .p_3()
            .border_l_1()
            .border_color(tema::TRILHO)
            .child(div().flex_1().min_h_0().w_full().child(desenho(
                &self.f.b.braco,
                eletrodos,
                self.f.esquerda,
            )))
            .child(mao)
    }

    fn escolhas(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let opcoes = self.f.opcoes_de_fase();
        let fase =
            opcoes.iter().skip(1).enumerate().map(|(i, o)| Radio::new(("fase", i)).label(o.clone()).pr_1());
        let fase = RadioGroup::horizontal("fases")
            .flex_none()
            .gap_x_4()
            .children(fase)
            .selected_index(self.f.i_fase.checked_sub(1))
            .on_change(cx.listener(|e, i, _, cx| {
                e.f.i_fase = i + 1;
                cx.notify();
            }));
        // Já escolhida a duração, no lugar da frase fica a pergunta que as opções respondem.
        let (frase, tom) = self.f.frase();
        let frase = if frase.is_empty() { opcoes.first().cloned().unwrap_or_default() } else { frase };
        let botoes = h_flex()
            .ml_auto()
            .gap_2()
            .child(
                Button::new("voltar")
                    .label("Voltar")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Levou(None)))),
            )
            .child(
                Button::new("usar")
                    .primary()
                    .label("Usar no ensaio")
                    .disabled(!self.f.pode_usar())
                    .on_click(cx.listener(|e, _, _, cx| e.usa(cx))),
            );
        v_flex()
            .flex_none()
            .items_stretch()
            .gap_2()
            .px_4()
            .py_3()
            .border_t_1()
            .border_color(tema::TRILHO)
            .child(Label::new(frase).min_h_5().text_color(tom_da_ficha(tom)))
            .child(
                h_flex()
                    .flex_wrap()
                    .min_h_8()
                    .gap_x_4()
                    .gap_y_2()
                    .when(!self.f.etapas().is_empty(), |d| {
                        let etapa =
                            Select::new(&self.etapas).id("etapa").accessibility_label("Etapa do estudo");
                        d.child(div().w(px(190.)).child(etapa))
                    })
                    .when(!opcoes.is_empty(), |d| d.child(fase))
                    .child(botoes),
            )
    }
}

fn tom_da_ficha(tom: Tom) -> Rgba {
    match tom {
        Tom::Tinta => tema::TINTA_DA_FICHA,
        Tom::Suave => tema::SUAVE,
        Tom::Laranja => tema::AMBAR,
        Tom::Canal(canal) => tema::CANAIS[canal - 1],
    }
}

#[derive(Debug, PartialEq)]
struct Paragrafo {
    texto: String,
    /// cada parte, com a cor dela e se é forte
    partes: Vec<(Range<usize>, Tom, bool)>,
    titulo: bool,
}

/// A ficha em parágrafos: uma linha em branco separa um do outro.
fn paragrafos(trechos: &[Trecho]) -> Vec<Paragrafo> {
    let texto: String = trechos.iter().map(|t| t.texto.as_str()).collect();
    let mut fim = 0;
    let lugares: Vec<(Range<usize>, &Trecho)> = trechos
        .iter()
        .map(|t| {
            let de = fim;
            fim += t.texto.len();
            (de..fim, t)
        })
        .collect();
    let mut de = 0;
    let paragrafo = |pedaco: &str| {
        let aqui = de..de + pedaco.trim_end().len();
        de += pedaco.len() + 2;
        let dentro = |(r, t): &(Range<usize>, &Trecho)| {
            let r = r.start.max(aqui.start)..r.end.min(aqui.end);
            (!r.is_empty()).then(|| (r.start - aqui.start..r.end - aqui.start, t.tom, t.forte))
        };
        let titulo = lugares.iter().any(|(r, t)| t.titulo && r.contains(&aqui.start));
        Paragrafo { partes: lugares.iter().filter_map(dentro).collect(), texto: texto[aqui].into(), titulo }
    };
    texto.split("\n\n").map(paragrafo).collect()
}

#[cfg(test)]
mod testes {
    use super::{Estudos, Levou, paragrafos};
    use gpui_kit::test::{TestAppContextExt, TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Bounds, ClipboardItem, Entity, InputEvent, KeyDownEvent, Keystroke,
        Role, TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
    };
    use nucleo::fichas::{Escolhido, Fichas};
    use std::{cell::RefCell, rc::Rc, time::Duration};

    type Levados = Rc<RefCell<Vec<Levou>>>;

    /// A página numa janela de mentira, e tudo o que ela leva embora.
    struct Aberta<'a> {
        janela: AnyWindowHandle,
        estudos: Entity<Estudos>,
        levados: Levados,
        cx: &'a mut TestAppContext,
    }

    impl Aberta<'_> {
        fn faz<R>(&mut self, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
            self.cx.update_window(self.janela, |_, window, cx| f(window, cx)).expect("a janela está aberta")
        }

        /// O que a página levou desde a última vez.
        fn levou(&self) -> Vec<Levou> {
            self.levados.take()
        }
    }

    async fn abre<'a>(cx: &'a mut TestAppContext, codigo: Option<&'static str>, altura: f32) -> Aberta<'a> {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::tema::instala(cx);
        });
        let tamanho = Bounds::new(Default::default(), size(px(1000.), px(altura)));
        let opcoes =
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(tamanho)), ..Default::default() };
        let nova = cx.update(|cx| {
            gpui_kit::open_window(opcoes, cx, move |window, cx| {
                cx.new(|cx| Estudos::nova(codigo, window, cx))
            })
        });
        let (janela, estudos) = nova.await.expect("a janela de mentira abre");
        let levados = Levados::default();
        let guarda = levados.clone();
        cx.update(|cx| cx.subscribe(&estudos, move |_, l: &Levou, _| guarda.borrow_mut().push(l.clone())))
            .detach();
        let mut aberta = Aberta { janela, estudos, levados, cx };
        aberta.faz(|window, cx| window.render_frame(cx));
        aberta
    }

    /// O nome da linha escolhida, e se o botão está aceso.
    fn na_lista(window: &Window) -> (String, bool) {
        let linhas = window.find_all_by_role(Role::ListBoxOption);
        let mut escolhidas = linhas.iter().filter(|l| l.selected() == Some(true));
        let nome = escolhidas.next().and_then(|l| l.label()).expect("há uma linha escolhida");
        assert!(escolhidas.next().is_none(), "só uma linha escolhida");
        (nome.into(), window.find("usar").disabled() != Some(true))
    }

    fn escolhido(codigo: &str, etapa: usize, fase: Option<i64>) -> Levou {
        Levou(Some(Escolhido { codigo: codigo.into(), etapa, fase }))
    }

    #[test]
    fn os_paragrafos_guardam_o_texto_inteiro() {
        let mut f = Fichas::nova(None);
        for (item, nome) in f.itens() {
            f.escolhe(item);
            for etapa in 0..f.etapas().len().max(1) {
                f.etapa = etapa;
                let trechos = f.texto();
                let inteiro: String = trechos.iter().map(|t| t.texto.as_str()).collect();
                let ps = paragrafos(&trechos);
                let juntos: Vec<&str> = ps.iter().map(|p| p.texto.as_str()).collect();
                assert_eq!(juntos.join("\n\n"), inteiro.trim_end());
                assert_eq!((juntos[0], ps[0].titulo), (nome, true));
                assert!(ps[1..].iter().all(|p| !p.titulo && !p.texto.is_empty()));
                for p in &ps {
                    let fim = p.partes.iter().fold(0, |de, (r, ..)| {
                        assert_eq!(r.start, de, "as partes se encostam: {}", p.texto);
                        r.end
                    });
                    assert_eq!(fim, p.texto.len());
                }
            }
        }
    }

    #[gpui_kit::test]
    async fn a_lista_tem_os_titulos_e_os_programas(cx: &mut TestAppContext) {
        let mut p = abre(cx, None, 700.).await;
        p.faz(|window, _| {
            let linhas = window.find_all_by_role(Role::ListBoxOption);
            let nomes: Vec<&str> = linhas.iter().filter_map(|l| l.label()).collect();
            let certos: Vec<&str> = Fichas::nova(None).itens().into_iter().map(|(_, nome)| nome).collect();
            assert_eq!((nomes.len(), nomes), (19, certos));
            assert_eq!(na_lista(window), ("Abrir a mão, em duas etapas".into(), true));
            assert_eq!(window.find("lista").focused(), Some(true), "o teclado já está na lista");
        });
    }

    /// Um leitor de tela diz o nome de cada controle, e não há dois iguais. O grupo das durações do pulso não tem nome: cada uma se explica sozinha.
    #[gpui_kit::test]
    async fn todo_controle_tem_nome(cx: &mut TestAppContext) {
        let mut p = abre(cx, None, 700.).await;
        p.faz(|window, cx| {
            for tecla in ["home"].into_iter().chain(["down"; 18]) {
                window.press(tecla, cx);
                let mut todos = window.elements();
                todos.retain(|e| !matches!(e.role(), None | Some(Role::Label | Role::RadioGroup)));
                for e in &todos {
                    assert!(e.label().is_some_and(|x| !x.is_empty()), "{:?} não tem nome", e.path());
                    assert_eq!(todos.iter().filter(|x| x.label() == e.label()).count(), 1, "{:?}", e.label());
                }
            }
            assert_eq!(na_lista(window).0, "Extensão do punho, 10 s por 10 s", "foi até o fim");
        });
    }

    /// O texto da ficha também chega ao leitor de tela, um parágrafo por vez.
    #[gpui_kit::test]
    async fn a_ficha_se_ouve(cx: &mut TestAppContext) {
        let mut p = abre(cx, Some("cauraugh"), 700.).await;
        let estudos = p.estudos.clone();
        p.faz(|window, cx| {
            let linhas = window.find_all_by_role(Role::Label);
            let ouve: Vec<&str> = linhas.iter().filter_map(|e| e.value()).collect();
            let ficha = paragrafos(&estudos.read(cx).f.texto());
            assert!(ficha.iter().any(|p| p.texto.starts_with("Atenção:")));
            for p in ficha {
                assert!(ouve.contains(&p.texto.as_str()), "{}", p.texto);
            }
        });
    }

    #[gpui_kit::test]
    async fn a_linha_escolhida_fica_a_vista(cx: &mut TestAppContext) {
        let mut p = abre(cx, Some("huang"), 420.).await;
        let a_vista = |window: &Window| {
            assert_eq!(na_lista(window).0, "Extensão do punho, 10 s por 10 s");
            let (linha, lista) = (window.find("estudo-huang").bounds(), window.find("lista").bounds());
            assert!(linha.top() >= lista.top() && linha.bottom() <= lista.bottom());
            assert!(!window.find("estudo-knutson16").visible(), "a lista não cabe inteira");
        };
        p.faz(|window, _| a_vista(window));
        // mais estreita, as linhas quebram e a lista fica mais comprida
        p.cx.simulate_window_resize(p.janela, size(px(700.), px(420.)));
        p.faz(|window, cx| {
            window.render_frame(cx);
            a_vista(window);
        });
    }

    #[gpui_kit::test]
    async fn as_setas_andam_e_os_titulos_nao_tem_o_que_usar(cx: &mut TestAppContext) {
        let mut p = abre(cx, None, 700.).await;
        p.faz(|window, cx| {
            for (tecla, nome, usa) in [
                ("up", "Mais de 6 meses depois do AVC", false),
                ("up", "Mais de 6 meses depois do AVC", false),
                ("enter", "Mais de 6 meses depois do AVC", false),
                ("down", "Abrir a mão, em duas etapas", true),
                ("down", "Abrir a mão, em três etapas", true),
                ("end", "Extensão do punho, 10 s por 10 s", true),
                ("down", "Extensão do punho, 10 s por 10 s", true),
                ("pageup", "Mais de 6 meses depois do AVC", false),
            ] {
                window.press(tecla, cx);
                assert_eq!(na_lista(window), (nome.into(), usa), "{tecla}");
            }
            window.click("estudo-boyaci", cx);
            assert_eq!(na_lista(window), ("Estender punho e dedos, sem esforço".into(), true));
        });
        assert_eq!(p.levou(), [], "andar na lista não leva nada");
    }

    #[gpui_kit::test]
    async fn sem_a_duracao_do_pulso_o_botao_fica_apagado(cx: &mut TestAppContext) {
        let [menor, maior] = [("fase", 0usize), ("fase", 1)];
        let mut p = abre(cx, Some("stowe"), 700.).await;
        p.faz(|window, cx| {
            assert!(!na_lista(window).1);
            window.press("enter", cx);
            window.click("usar", cx);
        });
        assert_eq!(p.levou(), []);
        p.faz(|window, cx| {
            window.click(menor, cx);
            assert!(na_lista(window).1);
            window.click(maior, cx);
            assert_eq!(window.find(menor).checked(), Some(false));
            window.click("usar", cx);
        });
        assert_eq!(p.levou(), [escolhido("stowe", 0, Some(300))]);
        p.faz(|window, cx| {
            window.click("estudo-nussbaum", cx);
            window.click("estudo-stowe", cx);
            assert_eq!(window.find(maior).checked(), Some(false), "outra vez, a pergunta volta sem resposta");
            assert!(!na_lista(window).1);
        });
    }

    #[gpui_kit::test]
    async fn a_etapa_escolhida_vai_junto(cx: &mut TestAppContext) {
        let mut p = abre(cx, Some("knutson26"), 700.).await;
        let estudos = p.estudos.clone();
        p.faz(|window, cx| {
            assert_eq!(window.find("etapa").value(), Some("Semanas 1 e 2"));
            window.press("tab", cx);
            window.press("end", cx);
            assert_ne!(estudos.read(cx).ficha.rola.offset().y, px(0.));
            window.within("etapa").click("input", cx);
            window.press("down", cx);
            window.press("down", cx);
            window.press("enter", cx);
        });
        p.cx.wait_for(p.janela, Duration::from_secs(2), |window, _| {
            window.find("etapa").value() == Some("Semanas 5 a 12")
        })
        .await;
        p.faz(|window, cx| {
            assert_eq!(estudos.read(cx).ficha.rola.offset().y, px(0.), "a ficha volta para o alto");
            window.click("usar", cx);
        });
        assert_eq!(p.levou(), [escolhido("knutson26", 2, None)]);
        p.faz(|window, cx| {
            window.click("estudo-knutson16", cx);
            assert_eq!(window.find("etapa").value(), Some("Começo"), "outro programa, a primeira etapa");
            window.click("estudo-kimberley", cx);
            assert!(window.try_find("etapa").is_none(), "sem etapas, sem lista");
        });
    }

    fn enter(presa: bool, window: &mut Window, cx: &mut App) {
        let keystroke = Keystroke::parse("enter").expect("é uma tecla");
        let tecla = KeyDownEvent { keystroke, is_held: presa, prefer_character_input: false };
        window.dispatch_event(tecla.to_platform_input(), cx);
        window.render_frame(cx);
    }

    #[gpui_kit::test]
    async fn enter_usa_e_voltar_nao_leva_nada(cx: &mut TestAppContext) {
        let mut p = abre(cx, Some("kimberley"), 700.).await;
        p.faz(|window, cx| enter(true, window, cx));
        assert_eq!(p.levou(), [], "presa desde o botão que abriu a página, a tecla não vale");
        p.faz(|window, cx| enter(false, window, cx));
        assert_eq!(p.levou(), [escolhido("kimberley", 0, Some(200))]);
        p.faz(|window, cx| window.click("voltar", cx));
        assert_eq!(p.levou(), [Levou(None)]);
    }

    #[gpui_kit::test]
    async fn a_ficha_rola_e_se_copia_inteira(cx: &mut TestAppContext) {
        let mut p = abre(cx, Some("stowe"), 700.).await;
        let estudos = p.estudos.clone();
        p.faz(|window, cx| {
            let lugar = |cx: &App| estudos.read(cx).ficha.rola.offset().y;
            window.press("tab", cx);
            assert_eq!(window.find("ficha").focused(), Some(true));
            window.press("down", cx);
            assert_eq!(lugar(cx), -super::PASSO);
            window.press("end", cx);
            assert!(lugar(cx) < -super::PASSO * 2.);
            window.click(("fase", 0usize), cx);
            assert_ne!(lugar(cx), px(0.), "a duração do pulso não muda o texto: ele fica onde está");
            window.click("estudo-ramirez", cx);
            assert_eq!(lugar(cx), px(0.), "outro programa começa do alto");

            window.press("tab", cx);
            window.press("ctrl-a", cx);
            window.press("ctrl-c", cx);
            let copiado = |cx: &App| cx.read_from_clipboard().and_then(|c| c.text());
            let texto = estudos.read(cx).f.texto().into_iter().map(|t| t.texto).collect();
            assert_eq!(copiado(cx), Some(texto));

            // outro programa, ou um clique: já não há nada selecionado
            let outro = |window: &mut Window, cx: &mut App| {
                for tecla in ["shift-tab", "up", "tab"] {
                    window.press(tecla, cx);
                }
            };
            let clique = |window: &mut Window, cx: &mut App| window.click("ficha", cx);
            for larga in [&outro as &dyn Fn(&mut Window, &mut App), &clique] {
                window.press("ctrl-a", cx);
                larga(window, cx);
                assert_eq!(window.find("ficha").focused(), Some(true));
                cx.write_to_clipboard(ClipboardItem::new_string("de antes".into()));
                window.press("ctrl-c", cx);
                assert_eq!(copiado(cx).as_deref(), Some("de antes"));
            }

            // o que o mouse selecionou também se copia
            let ficha = window.find("ficha").bounds();
            let titulo = ficha.origin + point(px(17.), px(28.));
            window.drag(titulo, point(ficha.right() - px(30.), titulo.y), cx);
            window.press("ctrl-c", cx);
            let pedaco = copiado(cx).unwrap_or_default();
            assert!(pedaco.len() > 9 && "Abrir as duas mãos juntas".starts_with(&pedaco), "{pedaco}");
        });
    }

    #[gpui_kit::test]
    async fn a_mao_esquerda_continua_de_um_programa_para_o_outro(cx: &mut TestAppContext) {
        let mut p = abre(cx, None, 700.).await;
        p.faz(|window, cx| {
            window.click("mao-esquerda", cx);
            window.click("estudo-zhou", cx);
            assert_eq!(window.find("mao-esquerda").checked(), Some(true));
        });
    }
}
