//! As cores e a letra, num lugar só. O tema é claro e fixo. O vermelho é só do PARAR TUDO e de falha.

use gpui_kit::component::{Colorize, Theme, ThemeMode, scroll::ScrollbarMode};
use gpui_kit::*;

/// atrás de tudo: a janela pinta com ela a sua raiz
pub const FUNDO: Rgba = cor(0xEEF0F2);
/// o das caixas, das listas e dos campos
pub const PAPEL: Rgba = cor(0xFFFFFF);
pub const TINTA: Rgba = cor(0x1C2126);
pub const CLARA: Rgba = cor(0x5B6570);
pub const VERMELHO: Rgba = cor(0xC4231C);
pub const ESCURO: Rgba = cor(0x7A1510);
pub const AMBAR: Rgba = cor(0xB45F06);
pub const VERDE: Rgba = cor(0x2E6B3A);
pub const CINZA: Rgba = cor(0x69737D);
/// o fundo do que a dica manda preencher ou mexer
pub const PEDE: Rgba = cor(0xFCF0DF);
/// a linha em volta de botão, campo e lista: mais escura que as que só separam
pub const CONTORNO: Rgba = cor(0x8A949D);

/// a barra de corrente e a do sinal
pub const TRILHO: Rgba = cor(0xCBD2D8);
pub const CHEIO: Rgba = cor(0x1F5F8B);
pub const CLARO: Rgba = cor(0x8FAFC5);
pub const APAGADO: Rgba = cor(0xAEB7BE);
pub const PEGO: Rgba = cor(0xDCE7EE);

/// os programas de estudos, com as cores do aplicativo. A primeira é a do canal 1
pub const CANAIS: [Rgba; 3] = [cor(0x0A5C9E), cor(0xA34A00), cor(0x6A3D9A)];
pub const TINTA_DA_FICHA: Rgba = cor(0x16323D);
pub const SUAVE: Rgba = cor(0x4C6570);
pub const PELE: Rgba = cor(0xEAF0F2);
pub const TRACO: Rgba = cor(0xA9B8BE);

pub const LETRA: &str = "Segoe UI";
/// a letra dos textos, dos botões e dos campos
pub const TAMANHO: Pixels = px(14.);
/// a dos números embaixo das barras
pub const MIUDA: Pixels = px(12.);

const fn cor(hex: u32) -> Rgba {
    const fn parte(hex: u32, desloca: u32) -> f32 {
        ((hex >> desloca) & 0xFF) as f32 / 255.
    }
    Rgba { r: parte(hex, 16), g: parte(hex, 8), b: parte(hex, 0), a: 1. }
}

/// Uma linha de texto para quem desenha à mão.
pub fn linha(
    texto: impl Into<SharedString>,
    tamanho: Pixels,
    forte: bool,
    cor: Rgba,
    window: &Window,
) -> ShapedLine {
    let texto = texto.into();
    let trecho = TextRun {
        len: texto.len(),
        font: if forte { font(LETRA).bold() } else { font(LETRA) },
        color: cor.into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().shape_line(texto, tamanho, &[trecho], None)
}

/// Ajusta o tema dos componentes, claro e fixo.
pub fn instala(cx: &mut App) {
    Theme::change(ThemeMode::Light, None, cx);
    Theme::update(cx, |t| {
        t.font_family = LETRA.into();
        t.font_size = px(16.); // a unidade dos espaços. Os componentes escrevem com 0,875 dela: `TAMANHO`
        t.scrollbar_mode = ScrollbarMode::Always;

        let [fundo, papel, tinta, clara, vermelho, escuro] =
            [FUNDO, PAPEL, TINTA, CLARA, VERMELHO, ESCURO].map(Hsla::from);
        let [contorno, trilho, cheio, claro, pego, cinza] =
            [CONTORNO, TRILHO, CHEIO, CLARO, PEGO, CINZA].map(Hsla::from);
        (t.background, t.foreground, t.caret) = (papel, tinta, tinta);
        (t.popover, t.popover_foreground) = (papel, tinta);
        (t.muted, t.muted_foreground) = (fundo, clara);
        (t.border, t.input, t.ring) = (trilho, contorno, cheio);
        (t.accent, t.accent_foreground) = (fundo, tinta);
        (t.selection, t.link) = (claro.opacity(0.5), cheio);

        (t.primary, t.primary_foreground) = (cheio, papel);
        (t.primary_hover, t.primary_active) = (cheio.darken(0.12), cheio.darken(0.24));
        (t.button_primary, t.button_primary_foreground) = (t.primary, papel);
        (t.button_primary_hover, t.button_primary_active) = (t.primary_hover, t.primary_active);
        (t.button, t.button_foreground, t.button_hover, t.button_active) = (papel, tinta, fundo, pego);
        (t.secondary, t.secondary_foreground) = (fundo, tinta);
        (t.secondary_hover, t.secondary_active) = (pego, trilho);

        (t.danger, t.danger_foreground, t.danger_hover, t.danger_active) = (vermelho, papel, escuro, escuro);
        (t.button_danger, t.button_danger_foreground) = (vermelho, papel);
        (t.button_danger_hover, t.button_danger_active) = (escuro, escuro);

        (t.colors.list, t.list_hover, t.list_active, t.list_active_border) = (papel, fundo, pego, cheio);
        (t.scrollbar, t.scrollbar_thumb, t.scrollbar_thumb_hover) = (papel.opacity(0.), contorno, cinza);
    });
}

#[cfg(test)]
mod testes {
    use super::{
        AMBAR, CANAIS, CHEIO, CINZA, CLARA, CONTORNO, ESCURO, FUNDO, PAPEL, PEDE, PEGO, SUAVE, TINTA,
        TINTA_DA_FICHA, VERDE, VERMELHO,
    };
    use gpui_kit::{Rgba, rgb};

    #[test]
    fn as_cores_saem_do_hexadecimal() {
        for (feita, hex) in
            [(FUNDO, 0xEEF0F2), (VERMELHO, 0xC4231C), (CANAIS[1], 0xA34A00), (TINTA, 0x1C2126)]
        {
            assert_eq!(feita, rgb(hex));
        }
    }

    /// O da WCAG: de 1, a mesma cor, a 21, preto no branco.
    fn contraste(a: Rgba, b: Rgba) -> f32 {
        let luz = |c: Rgba| {
            let parte = |v: f32| {
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * parte(c.r) + 0.7152 * parte(c.g) + 0.0722 * parte(c.b) + 0.05
        };
        let (a, b) = (luz(a), luz(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn cada_letra_se_le_no_fundo_dela() {
        assert!((contraste(rgb(0), PAPEL) - 21.).abs() < 0.01);
        let no_papel = [TINTA, CLARA, CINZA, VERMELHO, ESCURO, AMBAR, VERDE, TINTA_DA_FICHA, SUAVE];
        for letra in no_papel.into_iter().chain(CANAIS) {
            assert!(contraste(letra, PAPEL) >= 4.5, "{letra:?} no papel");
        }
        for letra in [TINTA, CLARA, VERMELHO, SUAVE, VERDE] {
            assert!(contraste(letra, FUNDO) >= 4.5, "{letra:?} no fundo");
        }
        for fundo in CANAIS.into_iter().chain([VERMELHO, ESCURO, CHEIO]) {
            assert!(contraste(PAPEL, fundo) >= 4.5, "branco em {fundo:?}");
        }
        assert!(contraste(TINTA_DA_FICHA, PEGO) >= 4.5);
        assert!(contraste(TINTA, PEDE) >= 4.5 && contraste(AMBAR, PEDE) >= 3.);
        assert!(contraste(CONTORNO, PAPEL) >= 3., "a linha em volta dos controles");
    }
}
