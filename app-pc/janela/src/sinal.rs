//! O sinal do músculo, de zero até o teto, com uma marca no ponto de disparo quando há um. É só uma ajuda: o texto ao lado diz a mesma coisa.

use crate::tema;
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::painel::VistaSinal;

const ALTO: Pixels = px(16.);
const GROSSO: Pixels = px(10.);
/// a palavra embaixo da marca
const LINHA: Pixels = px(16.);

pub fn sinal(id: impl Into<ElementId>, v: VistaSinal) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .role(Role::Meter)
        .aria_label("Sinal do músculo")
        .w_full()
        .h(ALTO + LINHA)
        .child(
            canvas(|_, _, _| (), move |limites, (), window, cx| pinta(limites, &v, window, cx)).size_full(),
        )
}

/// Quanto do trilho este valor ocupa, de 0 a 1. Nada, enquanto não se sabe até onde ele vai.
fn parte(valor: Option<f64>, teto: Option<f64>) -> Option<f32> {
    let teto = teto.filter(|teto| *teto > 0.)?;
    valor.map(|valor| (valor / teto).clamp(0., 1.) as f32)
}

/// Verde: o esforço já basta.
fn cor(v: &VistaSinal) -> Rgba {
    match (v.nivel, v.ponto) {
        (Some(nivel), Some(ponto)) if nivel >= ponto => tema::VERDE,
        _ => tema::CHEIO,
    }
}

fn pinta(limites: Bounds<Pixels>, v: &VistaSinal, window: &mut Window, cx: &mut App) {
    let largura = limites.size.width;
    let topo = limites.top() + (ALTO - GROSSO) / 2.;
    let mut faixa = |ate: f32, cor: Rgba| {
        let lugar = Bounds::new(point(limites.left(), topo), size(largura * ate, GROSSO));
        window.paint_quad(fill(lugar, cor));
    };
    faixa(1., tema::TRILHO);
    if let Some(ate) = parte(v.nivel, v.teto) {
        faixa(ate, cor(v));
    }
    if let Some(ate) = parte(v.ponto, v.teto) {
        let x = limites.left() + largura * ate;
        let marca = Bounds::new(point(x - px(1.), limites.top()), size(px(2.), ALTO));
        window.paint_quad(fill(marca, tema::TINTA));
        let t = tema::linha("ponto", tema::MIUDA, false, tema::CLARA, window);
        let x = (x - t.width() / 2.).min(limites.right() - t.width()).max(limites.left());
        t.paint(point(x, limites.top() + ALTO), LINHA, TextAlign::Left, None, window, cx).ok();
    }
}

#[cfg(test)]
mod testes {
    use super::{cor, parte, sinal};
    use crate::tema;
    use gpui_kit::component::v_flex;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Context, IntoElement, ParentElement, Render, Role, TestAppContext, Window, WindowOptions,
        px,
    };
    use nucleo::painel::VistaSinal;

    /// Do repouso até passar do teto. Sem o ponto, a placa ainda está aprendendo.
    const TODAS: [VistaSinal; 7] = [
        com(None, None, None),
        com(Some(30.), None, Some(100.)),
        com(None, Some(50.), Some(100.)),
        com(Some(49.), Some(50.), Some(100.)),
        com(Some(50.), Some(50.), Some(100.)),
        com(Some(900.), Some(50.), Some(100.)),
        com(Some(30.), Some(0.), Some(0.)),
    ];

    const fn com(nivel: Option<f64>, ponto: Option<f64>, teto: Option<f64>) -> VistaSinal {
        VistaSinal { nivel, ponto, teto }
    }

    #[test]
    fn enche_ate_o_teto_e_fica_verde_no_ponto() {
        let cheio = TODAS.map(|v| parte(v.nivel, v.teto));
        assert_eq!(cheio, [None, Some(0.3), None, Some(0.49), Some(0.5), Some(1.), None]);
        let marca = TODAS.map(|v| parte(v.ponto, v.teto));
        assert_eq!(marca, [None, None, Some(0.5), Some(0.5), Some(0.5), Some(0.5), None]);
        let verde = TODAS.map(|v| cor(&v) == tema::VERDE);
        assert_eq!(verde, [false, false, false, false, true, true, true]);
    }

    struct Todos;
    impl Render for Todos {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            v_flex().children(TODAS.into_iter().enumerate().map(|(i, v)| sinal(("sinal", i), v)))
        }
    }

    #[gpui_kit::test]
    async fn ocupa_a_largura_que_recebe(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let janela =
            cx.update(|cx| gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Todos)));
        let (janela, _) = janela.await.expect("a janela de mentira abre");
        cx.update_window(janela, |_, window, cx| {
            window.render_frame(cx);
            let sinais = window.find_all_by_role(Role::Meter);
            assert_eq!(sinais.len(), TODAS.len());
            for s in sinais {
                assert_eq!(s.bounds().size.width, window.viewport_size().width);
                assert_eq!(s.bounds().size.height, px(32.));
            }
        })
        .expect("a janela está aberta");
    }
}
