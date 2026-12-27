//! O registro embaixo da janela: o que aconteceu, com a hora. Dá para selecionar e copiar, e ele acompanha a última linha.

use crate::{controles, tema};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::*;

pub struct Registro {
    texto: Entity<TextareaState>,
    /// quantas linhas do painel já estão na tela
    linhas: usize,
}

impl Registro {
    pub fn novo(window: &mut Window, cx: &mut App) -> Registro {
        let texto = cx.new(|cx| {
            // Um menu do Windows prenderia a linha da janela enquanto estivesse aberto.
            let mut t =
                TextareaState::new(window, cx).context_menu(false).indent_with_tab(false).searchable(false);
            t.set_readonly(true, cx);
            t
        });
        Registro { texto, linhas: 0 }
    }

    /// As linhas do painel que ainda não estão na tela.
    pub fn novas(&mut self, todas: &[String]) -> Option<String> {
        let novas = todas.get(self.linhas..).filter(|n| !n.is_empty())?.join("\n");
        self.linhas = todas.len();
        Some(novas)
    }

    /// Acrescenta no fim. O que a pessoa selecionou para copiar continua selecionado.
    pub fn anota(&self, novo: &str, window: &mut Window, cx: &mut App) {
        self.texto.update(cx, |t, cx| {
            let (marcado, ao_contrario) = (t.selected_range(), t.is_selection_reversed());
            let fim = t.text().len();
            t.set_selected_range(fim..fim, cx);
            t.insert(if fim == 0 { novo.to_string() } else { format!("\n{novo}") }, window, cx);
            if !marcado.is_empty() {
                t.set_selected_range_with_direction(marcado, ao_contrario, cx);
            }
        });
        self.vai_ao_fim(cx);
    }

    pub fn vai_ao_fim(&self, cx: &mut App) {
        self.texto.update(cx, |t, cx| t.set_scroll_y_f64(f64::MIN / 2., cx));
    }

    pub fn desenha(&self, window: &Window, cx: &App) -> impl IntoElement + use<> {
        let pelo_teclado = self.texto.focus_handle(cx).is_focused(window) && window.last_input_was_keyboard();
        controles::quadro("registro")
            .flex_1()
            .min_h_0()
            .p(px(2.))
            .text_color(tema::TINTA)
            .when(pelo_teclado, |d| {
                d.border_color(tema::CHEIO).shadow(vec![controles::faixa(tema::CHEIO, 1.5)])
            })
            .child(
                Textarea::new(&self.texto)
                    .appearance(false)
                    .readonly(true)
                    .h(relative(1.))
                    .aria_label("Registro"),
            )
    }
}
