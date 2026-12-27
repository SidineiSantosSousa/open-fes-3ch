//! Como cada controle se parece. Nenhum deles conhece o painel: quem lhes dá o gesto e o teclado é a janela.

use crate::tema;
use gpui_kit::base::{self, A11yDisabledExt};
use gpui_kit::component::{Icon, IconName, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::painel::{Cor, Dito, Marca};

/// altura de botão e de lista
pub const ALTO: Pixels = px(30.);
pub const ALTO_DO_CAMPO: Pixels = px(28.);
pub const CANTO: Pixels = px(6.);
/// uma linha de texto miúdo
pub const LINHA: Pixels = px(17.);
const MIUDO: Pixels = px(13.);
/// entre a caixa de marcar e o contorno do teclado, que assim não encosta nela
const FOLGA: Pixels = px(4.);

pub fn cor(c: Cor) -> Rgba {
    match c {
        Cor::Tinta => tema::TINTA,
        Cor::Clara => tema::CLARA,
        Cor::Verde => tema::VERDE,
        Cor::Ambar => tema::AMBAR,
        Cor::Vermelho => tema::VERMELHO,
    }
}

/// Uma parte da janela com nome, que os testes acham.
pub type Parte = base::ObservedElement<Stateful<Div>>;

pub fn quadro(id: &'static str) -> Parte {
    let borda = tema::TRILHO;
    div()
        .id(id)
        .test_support()
        .flex()
        .flex_col()
        .bg(tema::PAPEL)
        .border_1()
        .border_color(borda)
        .rounded(px(8.))
}

/// Um texto da janela, do jeito que o leitor de tela também o lê: solto dentro de um `div`, ele não chega lá.
pub fn texto(id: impl Into<ElementId>, texto: impl Into<SharedString>) -> Parte {
    let texto = texto.into();
    div().id(id).test_support().role(Role::Label).aria_value(texto.clone()).child(texto)
}

pub fn titulo(nome: &'static str) -> Parte {
    texto(nome, nome).flex_none().text_size(px(15.)).line_height(px(20.)).font_weight(FontWeight::SEMIBOLD)
}

/// Uma linha de controles, todos no meio dela.
pub fn linha() -> Div {
    div().flex().items_center().gap_2()
}

/// Um texto miúdo, no lugar que é dele: tantas linhas, com ou sem o que dizer.
pub fn miudo(id: impl Into<ElementId>, diz: impl Into<SharedString>, linhas: usize) -> Parte {
    texto(id, diz).text_size(MIUDO).line_height(LINHA).min_h(LINHA * linhas)
}

/// Um texto miúdo na mesma linha de um botão, no meio da altura dele.
pub fn ao_lado(id: &'static str, diz: &str, linhas: usize) -> Parte {
    miudo(id, diz.to_string(), linhas)
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .justify_center()
        .line_clamp(linhas)
}

pub fn dito(id: impl Into<ElementId>, d: &Dito, linhas: usize) -> Parte {
    miudo(id, d.texto.clone(), linhas).text_color(cor(d.cor))
}

/// Uma faixa em volta de um controle. O gpui a pinta também embaixo dele, e por isso só serve a quem tem fundo.
pub fn faixa(cor: Rgba, largura: f32) -> BoxShadow {
    BoxShadow {
        color: cor.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(largura),
        inset: false,
    }
}

/// O contorno de quem tem o teclado, para quem está usando o teclado. Fica por fora, e não muda nada de lugar.
pub fn anel(s: StyleRefinement) -> StyleRefinement {
    s.border_color(tema::CHEIO).shadow(vec![faixa(tema::CHEIO, 1.5)])
}

/// O das caixas de marcar e das opções, que não têm fundo: por dentro.
fn anel_por_dentro(s: StyleRefinement) -> StyleRefinement {
    let faixa = BoxShadow { inset: true, ..faixa(tema::CHEIO, 2.) };
    s.border_color(tema::CHEIO).shadow(vec![faixa])
}

pub fn botao(id: ElementId, texto: impl Into<SharedString>, liga: bool) -> base::Button {
    let texto = texto.into();
    base::Button::new(id)
        .disabled(!liga)
        .accessibility_label(texto.clone())
        .h(ALTO)
        .px_3()
        .flex_none()
        .bg(tema::PAPEL)
        .border_1()
        .border_color(tema::CONTORNO)
        .rounded(CANTO)
        .whitespace_nowrap()
        .hover(|s| s.bg(tema::FUNDO))
        .active(|s| s.bg(tema::PEGO))
        .focus_visible(anel)
        .styles(|s| s.disabled(|s| s.border_color(tema::TRILHO).text_color(tema::CONTORNO)))
        .child(texto)
}

/// O próximo passo da pessoa.
pub fn principal(b: base::Button) -> base::Button {
    // o contorno é da cor do botão: sem um vão entre os dois, ele não se vê
    b.focus_visible(|s| s.shadow(vec![faixa(tema::CHEIO, 4.), faixa(tema::PAPEL, 2.)]))
        .bg(tema::CHEIO)
        .border_color(tema::CHEIO)
        .text_color(tema::PAPEL)
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|s| s.bg(tema::CHEIO.blend(tema::TINTA.opacity(0.2))))
        .active(|s| s.bg(tema::CHEIO.blend(tema::TINTA.opacity(0.35))))
}

pub fn caixa(id: ElementId, texto: impl Into<SharedString>, m: Marca) -> base::Checkbox {
    let texto = texto.into();
    base::Checkbox::new(id)
        .checked(m.sim)
        .disabled(!m.liga)
        .accessibility_label(texto.clone())
        .flex()
        .items_center()
        .gap_2()
        .px(FOLGA)
        .ml(-FOLGA - px(1.))
        .min_h(px(24.))
        .border_1()
        .border_color(transparent_black())
        .rounded(CANTO)
        .focus_visible(anel_por_dentro)
        .when(!m.liga, |c| c.text_color(tema::CLARA))
        .child(
            quadrinho(m).rounded(px(4.)).when(m.sim, |d| {
                d.child(Icon::new(IconName::Check).with_size(px(12.)).text_color(tema::PAPEL))
            }),
        )
        .child(div().min_w_0().child(texto))
}

pub fn opcao(id: ElementId, texto: impl Into<SharedString>, m: Marca) -> base::Radio {
    let texto = texto.into();
    base::Radio::new(id)
        .checked(m.sim)
        .disabled(!m.liga)
        .accessibility_label(texto.clone())
        .flex()
        .items_center()
        .gap(px(6.))
        .px_1()
        .min_h(px(24.))
        .border_1()
        .border_color(transparent_black())
        .rounded(CANTO)
        .focus_visible(anel_por_dentro)
        .when(!m.liga, |c| c.text_color(tema::CLARA))
        .child(
            quadrinho(m)
                .rounded_full()
                .when(m.sim, |d| d.child(div().size(px(6.)).rounded_full().bg(tema::PAPEL))),
        )
        .child(texto)
}

/// Um campo de escrever que não se usa agora. O do kit, apagado, continuaria a prender a tecla Tab.
pub fn campo_apagado(
    id: ElementId,
    nome: impl Into<SharedString>,
    texto: &str,
    estreito: bool,
) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .role(Role::TextInput)
        .aria_label(nome)
        .aria_value(texto.to_string())
        .h(ALTO_DO_CAMPO)
        .px_2()
        .flex()
        .items_center()
        .when(estreito, |d| d.px_1().justify_center())
        .border_1()
        .border_color(tema::TRILHO)
        .rounded(CANTO)
        .bg(tema::FUNDO)
        .text_color(tema::CLARA)
        .child(texto.to_string())
        .a11y_disabled(true)
}

fn quadrinho(m: Marca) -> Div {
    let (cheio, borda) = match m.liga {
        true => (tema::CHEIO, tema::CONTORNO),
        false => (tema::CONTORNO, tema::APAGADO),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(16.))
        .border_1()
        .border_color(if m.sim { cheio } else { borda })
        .bg(if m.sim { cheio } else { tema::PAPEL })
}
