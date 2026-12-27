//! O lugar dos eletrodos no antebraço: as vistas que têm eletrodo, lado a lado. Borda tracejada: lugar aproximado.
//!
//! As medidas são em milímetros, as mesmas de braco.json, que tem a mão direita vista pelas costas.

use crate::tema;
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::programas::{Braco, Eletrodo, Eletrodos, Face, Traco, traco};

/// a faixa do título em cima do braço
const TOPO: f64 = 40.;
/// a largura de cada vista
const LARGO: f64 = 232.;
/// do começo da vista até o meio do punho
const EIXO: f64 = 92.;
/// numa janela baixa o braço encolhe e o título dele não: com menos que isto ele encosta no da outra vista
const MENOR_VISTA: f64 = 128.;
/// o eletrodo, quando o estudo não diz o tamanho
const PADRAO: f64 = 50.;
/// menor que isto não se lê
const MENOR_LETRA: Pixels = px(12.);
/// o título e os nomes não crescem além disto, para não brigar com o título da ficha
const MAIOR_LETRA: Pixels = px(16.);

pub fn desenho(
    braco: &'static Braco,
    eletrodos: Option<&'static Eletrodos>,
    esquerda: bool,
) -> impl IntoElement {
    div()
        .id("desenho")
        .test_support()
        .role(Role::Image)
        .aria_label("Lugar dos eletrodos no antebraço")
        .size_full()
        .bg(tema::PAPEL)
        .child(
            canvas(
                |_, _, _| (),
                move |limites, (), window, cx| {
                    if let Some(e) = eletrodos {
                        let vistas = vistas(limites, braco, e, esquerda);
                        vistas.iter().for_each(|v| pinta(v, braco, e, window));
                        // por último: o papel de uma vista não cobre os nomes da outra
                        vistas.iter().for_each(|v| escreve(v, e, window, cx));
                    }
                },
            )
            .size_full(),
        )
}

/// Uma vista do braço na tela.
struct Vista {
    face: Face,
    /// tudo o que é dela
    lugar: Bounds<Pixels>,
    /// quanto vale um milímetro
    k: f64,
    /// 1 com o polegar do lado do arquivo, -1 espelhada
    lado: f64,
}

fn vistas(limites: Bounds<Pixels>, braco: &Braco, e: &Eletrodos, esquerda: bool) -> Vec<Vista> {
    let faces: Vec<Face> =
        [Face::Dorso, Face::Palma].into_iter().filter(|f| e.pontos.iter().any(|p| p.face == *f)).collect();
    let quantas = faces.len() as f64;
    let (largura, altura) = (f64::from(limites.size.width), f64::from(limites.size.height));
    let k = (altura / (TOPO + braco.caixa[3])).min(largura / (LARGO * quantas));
    let largo = (LARGO * k).max(MENOR_VISTA.min(largura / quantas));
    let cada = size(px(largo as f32), px(((TOPO + braco.caixa[3]) * k) as f32));
    let comeco = limites.left() + px(((largura - largo * quantas) / 2.) as f32);
    let vista = |(i, face)| Vista {
        face,
        lugar: Bounds::new(point(comeco + cada.width * i as f32, limites.top()), cada),
        k,
        lado: if (face == Face::Dorso) != esquerda { 1. } else { -1. },
    };
    faces.into_iter().enumerate().map(vista).collect()
}

impl Vista {
    fn mm(&self, medida: f64) -> Pixels {
        px((medida * self.k) as f32)
    }
    fn em(&self, x: f64, y: f64) -> Point<Pixels> {
        self.lugar.origin + point(self.mm(EIXO + x * self.lado), self.mm(TOPO + y))
    }
    fn eletrodo(&self, p: &Eletrodo) -> Bounds<Pixels> {
        let alto = p.mm.unwrap_or(PADRAO);
        let tamanho = size(self.mm(p.largo.unwrap_or(alto)), self.mm(alto));
        Bounds::centered_at(self.em(p.x, p.y), tamanho)
    }

    fn pontos<'a>(&self, e: &'a Eletrodos) -> impl Iterator<Item = &'a Eletrodo> {
        e.pontos.iter().filter(|p| p.face == self.face)
    }

    /// Um caminho de SVG. O que não dá para ler fica sem desenho: a biblioteca já conferiu todos.
    fn risca(&self, d: &str, mut p: PathBuilder) -> PathBuilder {
        for t in traco(d).unwrap_or_default() {
            match t {
                Traco::Vai(x, y) => p.move_to(self.em(x, y)),
                Traco::Curva([a, b, c, d, x, y]) => {
                    p.cubic_bezier_to(self.em(x, y), self.em(a, b), self.em(c, d))
                }
                Traco::Arco([a, b, x, y]) => p.curve_to(self.em(x, y), self.em(a, b)),
                Traco::Fecha => p.close(),
            }
        }
        p
    }

    /// Uma pena redonda, com a grossura em milímetros.
    fn pena(&self, grossura: f64) -> PathBuilder {
        PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
            line_width: self.mm(grossura).as_f32(),
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        }))
    }
    fn tracejada(&self, grossura: f64, [cheio, vazio]: [f64; 2]) -> PathBuilder {
        PathBuilder::stroke(self.mm(grossura)).dash_array(&[self.mm(cheio), self.mm(vazio)])
    }
}

fn preenche(p: PathBuilder, cor: impl Into<Background>, window: &mut Window) {
    if let Ok(caminho) = p.build() {
        window.paint_path(caminho, cor);
    }
}

fn pinta(v: &Vista, braco: &Braco, e: &Eletrodos, window: &mut Window) {
    let firme = matches!(e.precisao.as_str(), "medida" | "marcos");
    let linhas = match v.face {
        Face::Dorso => &braco.dorso,
        Face::Palma => &braco.palma,
    };
    preenche(v.risca(&braco.contorno, PathBuilder::fill()), tema::PELE, window);
    let todas = linhas.iter().fold(v.pena(1.6), |p, d| v.risca(d, p));
    preenche(todas, tema::TRACO, window);

    // a linha entre dois marcos, dividida em três
    let marcos = e.linha.as_ref().filter(|_| v.face == Face::Dorso);
    if let Some([&[xa, ya], &[xb, yb]]) = marcos.map(|[a, b]| [&braco.marcos[a], &braco.marcos[b]]) {
        let mut linha = v.tracejada(2., [3., 5.]);
        linha.move_to(v.em(xa, ya));
        linha.line_to(v.em(xb, yb));
        preenche(linha, tema::TINTA_DA_FICHA, window);
        for t in [0., 1. / 3., 2. / 3., 1.] {
            let lado = v.mm(7.2);
            let bola = Bounds::centered_at(v.em(xa + (xb - xa) * t, ya + (yb - ya) * t), size(lado, lado));
            preenche(elipse(bola, PathBuilder::fill()), tema::TINTA_DA_FICHA, window);
        }
    }

    for p in v.pontos(e) {
        let cor = tema::CANAIS[p.canal - 1];
        let forma = |caneta| {
            let caixa = v.eletrodo(p);
            if p.redondo { elipse(caixa, caneta) } else { cantos_redondos(caixa, v.mm(6.), caneta) }
        };
        let dentro = if firme { cor } else { Rgba { a: 0.78, ..cor } };
        preenche(forma(PathBuilder::fill()), dentro, window);
        preenche(forma(if firme { v.pena(3.) } else { v.tracejada(3., [8., 5.]) }), cor, window);
    }

    // O que passa da borda do braço some embaixo do papel.
    let mut fora = v.risca(&braco.contorno, PathBuilder::fill());
    let Bounds { origin, size } = v.lugar;
    let canto = |x, y| origin + point(size.width * x, size.height * y);
    fora.add_polygon(&[canto(0., 0.), canto(1., 0.), canto(1., 1.), canto(0., 1.)], true);
    preenche(fora, tema::PAPEL, window);
    preenche(v.risca(&braco.contorno, v.pena(2.4)), tema::SUAVE, window);
}

fn escreve(v: &Vista, e: &Eletrodos, window: &mut Window, cx: &mut App) {
    let mut poe = |texto: &str, tamanho: Pixels, forte, cor, onde: Point<Pixels>, no_meio| {
        let t = tema::linha(texto.to_string(), tamanho, forte, cor, window);
        let x = if no_meio { (onde.x - t.width() / 2.).max(v.lugar.left()) } else { onde.x };
        // o meio dos algarismos e das maiúsculas fica a 0,35 da letra acima da linha de base
        let topo = onde.y + tamanho * 0.35 - t.ascent;
        t.paint(point(x, topo), t.ascent + t.descent, TextAlign::Left, None, window, cx).ok();
    };
    let numero = v.mm(28.).max(MENOR_LETRA);
    for p in v.pontos(e) {
        poe(&p.canal.to_string(), numero, true, tema::PAPEL, v.em(p.x, p.y), true);
    }
    let titulo = match v.face {
        Face::Dorso => "Costas do antebraço",
        Face::Palma => "Lado da palma",
    };
    let tamanho = v.mm(21.).clamp(MENOR_LETRA, MAIOR_LETRA);
    poe(titulo, tamanho, true, tema::TINTA_DA_FICHA, v.em(0., 14. - TOPO), true);
    let tamanho = v.mm(18.).clamp(MENOR_LETRA, tema::TAMANHO);
    for (nome, y) in [("punho", 189.), ("cotovelo", 457.)] {
        let onde = point(v.lugar.left() + v.mm(EIXO + 60.), v.em(0., y).y);
        poe(nome, tamanho, false, tema::SUAVE, onde, false);
    }
}

fn elipse(b: Bounds<Pixels>, mut p: PathBuilder) -> PathBuilder {
    let raios = point(b.size.width / 2., b.size.height / 2.);
    let (esquerda, direita) = (point(b.left(), b.center().y), point(b.right(), b.center().y));
    p.move_to(esquerda);
    for ate in [direita, esquerda] {
        p.arc_to(raios, px(0.), false, true, ate);
    }
    p.close();
    p
}

fn cantos_redondos(b: Bounds<Pixels>, raio: Pixels, mut p: PathBuilder) -> PathBuilder {
    let raios = point(raio, raio);
    let (e, d, t, f) = (b.left(), b.right(), b.top(), b.bottom());
    p.move_to(point(e + raio, t));
    for (reta, canto) in [
        (point(d - raio, t), point(d, t + raio)),
        (point(d, f - raio), point(d - raio, f)),
        (point(e + raio, f), point(e, f - raio)),
        (point(e, t + raio), point(e + raio, t)),
    ] {
        p.line_to(reta);
        p.arc_to(raios, px(0.), false, true, canto);
    }
    p.close();
    p
}

#[cfg(test)]
mod testes {
    use super::{Bounds, Face, Pixels, Point, Traco, Vista, point, px, size, traco, vistas};
    use nucleo::programas::{Biblioteca, Eletrodos};

    const LUGARES: [Bounds<Pixels>; 4] = [
        Bounds { origin: Point { x: px(700.), y: px(140.) }, size: size(px(330.), px(420.)) },
        Bounds { origin: Point { x: px(500.), y: px(160.) }, size: size(px(240.), px(330.)) },
        Bounds { origin: Point { x: px(0.), y: px(0.) }, size: size(px(600.), px(600.)) },
        Bounds { origin: Point { x: px(640.), y: px(160.) }, size: size(px(330.), px(210.)) },
    ];

    fn cada_um(mut f: impl FnMut(&str, &'static Eletrodos, bool, Bounds<Pixels>, Vec<Vista>)) {
        let b = Biblioteca::nossa();
        for p in &b.programas {
            for esquerda in [false, true] {
                for onde in LUGARES {
                    let e = &p.eletrodos;
                    f(&p.codigo, e, esquerda, onde, vistas(onde, &b.braco, e, esquerda));
                }
            }
        }
    }

    #[test]
    fn as_vistas_ficam_lado_a_lado_e_dentro_do_lugar() {
        let mut duas = 0;
        cada_um(|nome, e, _, onde, vs| {
            assert!(!vs.is_empty(), "{nome}");
            assert!(vs.iter().map(|v| v.pontos(e).count()).sum::<usize>() == e.pontos.len(), "{nome}");
            let (primeira, ultima) = (&vs[0].lugar, &vs[vs.len() - 1].lugar);
            assert!(primeira.left() >= onde.left() - px(0.1) && ultima.right() <= onde.right() + px(0.1));
            assert!(primeira.top() == onde.top() && primeira.bottom() <= onde.bottom() + px(0.1));
            if let [costas, palma] = vs.as_slice() {
                assert!(costas.face == Face::Dorso && palma.face == Face::Palma);
                assert!((costas.lugar.right() - palma.lugar.left()).abs() < px(0.1));
                assert!(palma.lugar.size.width >= px(120.), "os títulos não se encostam");
                duas += 1;
            }
        });
        assert_eq!(duas, 2 * 2 * LUGARES.len(), "ramirez e stowe têm eletrodo dos dois lados");
    }

    #[test]
    fn o_polegar_da_mao_direita_vista_pelas_costas_fica_a_esquerda() {
        cada_um(|nome, _, esquerda, _, vs| {
            for v in vs {
                let polegar = v.em(-50., 100.).x < v.em(0., 100.).x;
                assert_eq!(polegar, (v.face == Face::Dorso) != esquerda, "{nome}");
            }
        });
    }

    #[test]
    fn o_braco_e_os_eletrodos_cabem_na_vista_deles() {
        let contorno = traco(&Biblioteca::nossa().braco.contorno).expect("o contorno se lê");
        cada_um(|nome, e, _, _, vs| {
            for v in vs {
                let dentro = |p: Point<Pixels>| v.lugar.dilate(px(0.1)).contains(&p);
                for t in &contorno {
                    let (Traco::Vai(x, y) | Traco::Curva([.., x, y]) | Traco::Arco([.., x, y])) = *t else {
                        continue;
                    };
                    assert!(dentro(v.em(x, y)), "{nome}: {x} {y}");
                }
                for p in v.pontos(e) {
                    let caixa = v.eletrodo(p);
                    assert!(dentro(caixa.origin) && dentro(caixa.bottom_right()), "{nome}: {}", p.lugar);
                    let largo = p.largo.or(p.mm).unwrap_or(super::PADRAO);
                    assert!((caixa.size.width - v.mm(largo)).abs() < px(0.1), "{nome}: {}", p.lugar);
                    assert!((caixa.center() - v.em(p.x, p.y)).magnitude() < 0.1, "{nome}: {}", p.lugar);
                }
            }
        });
    }

    #[test]
    fn as_medidas_aumentam_com_o_lugar() {
        let b = Biblioteca::nossa();
        let k = |largura, altura| {
            let onde = Bounds::new(point(px(0.), px(0.)), size(px(largura), px(altura)));
            vistas(onde, &b.braco, &b.programas[0].eletrodos, false)[0].k
        };
        let inteiro = (super::TOPO + b.braco.caixa[3]) as f32;
        assert!((k(232., inteiro) - 1.).abs() < 1e-6);
        assert!((k(232., 9999.) - 1.).abs() < 1e-6, "a largura manda quando falta");
        assert!((k(9999., inteiro / 2.) - 0.5).abs() < 1e-6, "a altura manda quando falta");
    }
}
