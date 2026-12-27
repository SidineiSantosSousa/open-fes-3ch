//! A lista de escolha: um botão que diz o que está escolhido, e os itens perto dele.
//!
//! É feita aqui, e não a do kit, por três coisas: os itens nunca passam por cima do que fica no alto da janela, as portas são relidas antes de abrir, e a roda em cima dela fechada rola a página.

use crate::controles::{ALTO, CANTO, anel};
use crate::janela::Janela;
use crate::tema;
use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::{Icon, IconName, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::painel::{Gesto, Lista};
use std::cell::Cell;
use std::rc::Rc;

/// entre o botão e os itens
const VAO: Pixels = px(3.);
/// até quantos itens aparecem de uma vez
const A_VISTA: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qual {
    Portas,
    Perfis,
}

impl Qual {
    const TODAS: [Qual; 2] = [Qual::Portas, Qual::Perfis];

    pub fn id(self) -> &'static str {
        match self {
            Qual::Portas => "portas",
            Qual::Perfis => "perfis",
        }
    }
    fn nome(self) -> &'static str {
        match self {
            Qual::Portas => "Porta do adaptador",
            Qual::Perfis => "Perfil",
        }
    }
}

/// A que está aberta agora. Só uma de cada vez.
pub struct Aberta {
    qual: Qual,
    /// o item em que o teclado está
    marcado: usize,
    /// Onde a página estava. Se ela rola, a lista se fecha: ela não anda junto.
    pagina: Point<Pixels>,
    rola: ScrollHandle,
}

/// Onde cada botão de lista ficou no último desenho.
#[derive(Clone, Default)]
pub struct Lugares([Rc<Cell<Bounds<Pixels>>>; 2]);

impl Janela {
    fn a_lista(&self, qual: Qual) -> Option<&Lista> {
        match qual {
            Qual::Portas => Some(&self.vista.portas),
            Qual::Perfis => self.vista.leitor.as_ref().map(|leitor| &leitor.perfis),
        }
    }

    pub(crate) fn lista(&mut self, qual: Qual, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let v = self.a_lista(qual).cloned().unwrap_or_default();
        let foco = self.controle(&qual.id().into(), v.liga, None, cx);
        let aberta = self.lista.as_ref().is_some_and(|a| a.qual == qual);
        let escolhido: SharedString = v.itens.get(v.escolhido).cloned().unwrap_or_default().into();
        let lugar = self.lugares.0[qual as usize].clone();
        let (abre, fecha) = {
            let foco = foco.clone();
            let abre = move |this: &mut Self, (), window: &mut Window, cx: &mut Context<Self>| {
                window.focus(&foco, cx);
                this.abre_lista(qual, window, cx);
            };
            (cx.processor(abre), cx.processor(|this, (), _, cx| this.fecha_lista(cx)))
        };
        let da_vez = qual == Qual::Portas && self.vista.passo == Some(Gesto::ListaPortas);
        let (fundo, contorno) = match (da_vez, v.liga) {
            // como um campo que falta preencher
            (true, _) => (tema::PEDE, tema::AMBAR),
            (_, true) => (tema::PAPEL, tema::CONTORNO),
            (_, false) => (tema::PAPEL, tema::TRILHO),
        };
        div()
            .id(qual.id())
            .test_support()
            .role(Role::ComboBox)
            .aria_label(format!("{}: {escolhido}", qual.nome()))
            .aria_expanded(aberta)
            .track_focus(&foco.tab_stop(v.liga))
            .focus_visible(anel)
            .relative()
            .h(ALTO)
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap_1()
            .pl(px(10.))
            .pr(px(6.))
            .border_1()
            .rounded(CANTO)
            .bg(fundo)
            .border_color(contorno)
            .when(!v.liga, |d| d.text_color(tema::CLARA))
            .when(v.liga, |d| {
                d.hover(|s| s.bg(tema::FUNDO))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| match &this.lista {
                            Some(a) if a.qual == qual => this.fecha_lista(cx),
                            _ => this.abre_lista(qual, window, cx),
                        }),
                    )
                    // um leitor de tela pede por aqui, sem o mouse
                    .on_a11y_action(AccessibleAction::Expand, move |_, window, cx| abre((), window, cx))
                    .on_a11y_action(AccessibleAction::Collapse, move |_, window, cx| fecha((), window, cx))
            })
            .child(div().flex_1().min_w_0().truncate().child(escolhido))
            .child(Icon::new(IconName::ChevronDown).with_size(px(14.)).text_color(tema::CLARA))
            .child(
                canvas(move |onde, _, _| lugar.set(onde), |_, _, _, _| ())
                    .absolute()
                    .size_full()
                    .top_0()
                    .left_0(),
            )
            // é também o que faz a página rolar até ela, quando recebe o teclado
            .a11y_disabled(!v.liga)
    }

    fn abre_lista(&mut self, qual: Qual, window: &mut Window, cx: &mut Context<Self>) {
        if qual == Qual::Portas {
            // as portas de agora, e não as de quando o programa abriu
            self.faz(Gesto::ListaPortas, window, cx);
        }
        let Some(v) = self.a_lista(qual).filter(|v| v.liga) else {
            return;
        };
        let (marcado, pagina) = (v.escolhido, self.rola.offset());
        let rola = ScrollHandle::new();
        rola.scroll_to_item(marcado);
        self.lista = Some(Aberta { qual, marcado, pagina, rola });
        cx.notify();
    }

    pub(crate) fn fecha_lista(&mut self, cx: &mut Context<Self>) {
        if self.lista.take().is_some() {
            cx.notify();
        }
    }

    /// Uma lista que se apagou, ou cuja página rolou, não fica aberta.
    pub(crate) fn confere_lista(&mut self) {
        let pagina = self.rola.offset();
        let vale = |a: &Aberta| a.pagina == pagina && self.a_lista(a.qual).is_some_and(|v| v.liga);
        if !self.lista.as_ref().is_some_and(vale) {
            self.lista = None;
        }
    }

    fn escolhe(&mut self, qual: Qual, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.fecha_lista(cx);
        if self.a_lista(qual).is_some_and(|v| v.escolhido == i) {
            return;
        }
        let gesto = match qual {
            Qual::Portas => Gesto::EscolhePorta(i),
            Qual::Perfis => Gesto::EscolhePerfil(i),
        };
        self.faz(gesto, window, cx);
    }

    /// O Tab leva o item marcado e fecha a lista, como nas do Windows.
    pub(crate) fn sai_da_lista(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((qual, i)) = self.lista.as_ref().map(|a| (a.qual, a.marcado)) {
            self.escolhe(qual, i, window, cx);
        }
    }

    /// As teclas das listas do Windows, menos o Tab, que o kit come antes. Verdadeiro se a tecla era para ela.
    pub(crate) fn tecla_na_lista(
        &mut self,
        k: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let tem = |q: &Qual| self.focos.get(&q.id().into()).is_some_and(|f| f.is_focused(window));
        let Some(qual) = Qual::TODAS.into_iter().find(tem) else {
            return false;
        };
        let Some(v) = self.a_lista(qual).filter(|v| v.liga) else {
            return false;
        };
        let (escolhido, ultimo) = (v.escolhido, v.itens.len().saturating_sub(1));
        let aberta = self.lista.as_ref().map(|a| a.marcado);
        let de = aberta.unwrap_or(escolhido);
        let para = match (k.key.as_str(), k.modifiers.alt) {
            ("f4", false) | ("up" | "down", true) => {
                match aberta {
                    Some(_) => self.fecha_lista(cx),
                    None => self.abre_lista(qual, window, cx),
                }
                return true;
            }
            _ if k.modifiers.modified() => return false,
            ("enter" | "space", _) => {
                match aberta {
                    Some(i) => self.escolhe(qual, i, window, cx),
                    None => self.abre_lista(qual, window, cx),
                }
                return true;
            }
            ("up", _) => de.saturating_sub(1),
            ("down", _) => (de + 1).min(ultimo),
            ("home", _) => 0,
            ("end", _) => ultimo,
            // o seguinte que começa com esta letra
            (letra, _) if letra.chars().count() == 1 => {
                let comeca = |i: &usize| v.itens.get(*i).is_some_and(|x| x.to_lowercase().starts_with(letra));
                let Some(i) = (de + 1..=ultimo).chain(0..=de).find(comeca) else {
                    return true;
                };
                i
            }
            _ => return false,
        };
        match &mut self.lista {
            Some(a) => {
                a.marcado = para;
                a.rola.scroll_to_item(para);
                cx.notify();
            }
            None => self.escolhe(qual, para, window, cx),
        }
        true
    }

    /// Os itens da lista aberta, embaixo do botão dela, ou em cima quando lá há mais lugar. Só no espaço do meio para baixo: o alto da janela nunca se cobre.
    pub(crate) fn lista_aberta(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        self.confere_lista();
        let Aberta { qual, marcado, rola, .. } = self.lista.as_ref()?;
        let (qual, marcado) = (*qual, *marcado);
        let v = self.a_lista(qual)?;
        let botao = self.lugares.0[qual as usize].get();
        let teto = self.rola.bounds().top();
        let quer = ALTO * v.itens.len().min(A_VISTA) + px(10.);
        let embaixo = window.viewport_size().height - botao.bottom() - VAO - px(8.);
        let em_cima = botao.top() - teto - VAO;
        let sobe = quer > embaixo && em_cima > embaixo;
        let alto = quer.min(if sobe { em_cima } else { embaixo }).max(ALTO);
        let y = if sobe { botao.top() - VAO - alto } else { botao.bottom() + VAO };
        let itens = v.itens.iter().enumerate().map(|(i, nome)| {
            div()
                .id(("item", i))
                .test_support()
                .role(Role::ListBoxOption)
                .aria_label(nome.clone())
                .aria_selected(i == v.escolhido)
                .h(ALTO)
                .flex_none()
                .flex()
                .items_center()
                .px(px(9.))
                .rounded(px(4.))
                .when(i == marcado, |d| d.bg(tema::PEGO))
                .when(i == v.escolhido, |d| d.font_weight(FontWeight::SEMIBOLD))
                .hover(|s| s.bg(tema::PEGO))
                .on_click(cx.listener(move |this, _, window, cx| this.escolhe(qual, i, window, cx)))
                .child(div().min_w_0().truncate().child(nome.clone()))
        });
        Some(
            div()
                .id("itens")
                .test_support()
                .role(Role::ListBox)
                .aria_label(qual.nome())
                .occlude()
                .absolute()
                .left(botao.left())
                .top(y.max(teto))
                .w(botao.size.width)
                .h(alto)
                .p(px(4.))
                .flex()
                .flex_col()
                .bg(tema::PAPEL)
                .border_1()
                .border_color(tema::CONTORNO)
                .rounded(CANTO)
                .shadow_md()
                .overflow_y_scroll()
                .track_scroll(rola)
                .on_mouse_down_out(cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    // no botão dela, quem fecha é ele
                    if !botao.contains(&e.position) {
                        this.fecha_lista(cx);
                    }
                }))
                .children(itens.collect::<Vec<_>>()),
        )
    }
}
