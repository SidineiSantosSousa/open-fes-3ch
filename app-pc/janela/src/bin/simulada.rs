//! A janela do PC com uma placa de mentira do outro lado: o programa real da placa, no computador. Serve para conhecer a tela sem a placa.
//!
//! `fes-simulada` abre a placa T2, e `fes-simulada --t3` a T3, que lê o músculo. Antes, rode firmware/t2/testar.sh ou firmware/t3/testar.sh uma vez.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::prelude::*;
use gpui_kit::*;
use janela::janela::{Janela, pasta_de_perfis, roda};
use janela::sistema::Windows;
use janela::{controles, panico, tema};
use nucleo::painel::{Marca, Meios, NaPlaca, Painel};
use nucleo::porta::{Fonte, Porta};
use nucleo::relogio;
use nucleo::viva::Viva;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const LARGURA: Pixels = px(270.);
/// de cada linha da bancada, com o espaço até a de baixo
const ALTO: Pixels = px(32.);
/// a placa pede 3 s
const SEGURA: Duration = Duration::from_millis(3500);
/// a principal parou de andar, e esta de mudar de tamanho
const SOSSEGO: Duration = Duration::from_millis(100);
/// Aqui se tira e se põe carga com um clique, e na bancada não.
const NA_DE_VERDADE: &str = "Na placa de verdade, antes de mexer na carga: parada apertada, as três luzes ARMADO apagadas e 15 s de espera.";
const LINHAS: usize = 3;

/// O tempo da placa de mentira segue o relógio.
struct Cabo {
    placa: Viva,
    /// até onde ela já andou, em segundos
    t: f64,
}

/// Faz o papel da porta serial. O painel e a janelinha mexem na mesma placa.
#[derive(Clone)]
struct NoCabo(Rc<RefCell<Cabo>>);

impl Fonte for NoCabo {
    fn portas(&self) -> Vec<String> {
        vec!["Placa simulada".into()]
    }
    fn abre(&self, _: &str) -> Result<Box<dyn Porta>, String> {
        Ok(Box::new(self.clone()))
    }
}

impl Porta for NoCabo {
    fn le(&mut self) -> Result<Vec<u8>, String> {
        let Cabo { placa, t } = &mut *self.0.borrow_mut();
        let ms = ((relogio::passou() - *t) * 1000.) as u64;
        if ms == 0 {
            return Ok(vec![]);
        }
        *t += ms as f64 / 1000.;
        Ok(placa.anda(ms.min(2000)))
    }
    fn escreve(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.borrow_mut().placa.pc(b);
        Ok(())
    }
}

/// O que a pessoa faria com as mãos na placa. Na T3, também o gerador que faz o papel do músculo. Canais de 1 a 3.
#[derive(Clone, Copy, PartialEq)]
enum Qual {
    Pareia,
    Parada,
    Resistor(usize),
    Forca(usize),
}

impl Qual {
    fn nome(self) -> String {
        match self {
            Qual::Pareia => "Segurar PAREAR por 3 s".into(),
            Qual::Parada => "Botão de parada apertado".into(),
            Qual::Resistor(canal) => format!("Resistor de 470 ohm no canal {canal}"),
            Qual::Forca(canal) => format!("Fazer força no canal {canal}"),
        }
    }
    /// Como se diz isto à placa simulada.
    fn ordem(self, sim: bool) -> String {
        let vale = |quanto| if sim { quanto } else { 0 };
        match self {
            Qual::Pareia => format!("parear {}", vale(1)),
            Qual::Parada => format!("parada {}", vale(1)),
            Qual::Resistor(canal) => format!("ohms {canal} {}", vale(470)),
            Qual::Forca(canal) => format!("forca {canal} {}", vale(120)),
        }
    }
    /// A dica da janela principal manda mexer nesta agora.
    fn e_a_vez(self, sim: bool, passo: Option<NaPlaca>) -> bool {
        match (self, passo) {
            (Qual::Pareia, Some(NaPlaca::Pareia)) | (Qual::Parada, Some(NaPlaca::Aperta)) => !sim,
            (Qual::Parada, Some(NaPlaca::ApertaESolta)) => true,
            (Qual::Parada, Some(NaPlaca::Solta)) => sim,
            (Qual::Resistor(canal), Some(NaPlaca::Carga(deve))) => sim != deve[canal - 1],
            (Qual::Forca(canal), Some(NaPlaca::Forca(vez))) => sim != (canal == vez),
            (Qual::Forca(_), Some(NaPlaca::Relaxa)) => sim,
            _ => false,
        }
    }
}

struct Bancada {
    cabo: NoCabo,
    /// quais, e se está marcada
    chaves: Vec<(Qual, bool)>,
    /// os que estão postos, para a dica da janela principal
    resistores: Rc<Cell<[bool; 3]>>,
    passo: Option<NaPlaca>,
    /// PAREAR se solta sozinho
    segura: Option<Task<()>>,
    /// esta janela e a principal
    janelas: Option<[Windows; 2]>,
    /// Onde esta ficou, encostada na outra. Se a pessoa a tirar de lá, ela não anda mais sozinha.
    posta: Option<Bounds<DevicePixels>>,
    segue: Option<Task<()>>,
}

impl Bancada {
    fn nova(cabo: NoCabo, resistores: Rc<Cell<[bool; 3]>>, t3: bool) -> Bancada {
        let mut quais = vec![Qual::Pareia, Qual::Parada];
        quais.extend((1..=3).map(Qual::Resistor));
        quais.extend((1..=3).filter(|_| t3).map(Qual::Forca));
        let chaves = quais.into_iter().map(|qual| (qual, false)).collect();
        Bancada {
            cabo,
            chaves,
            resistores,
            passo: None,
            segura: None,
            janelas: None,
            posta: None,
            segue: None,
        }
    }

    fn vira(&mut self, i: usize, cx: &mut Context<Self>) {
        let (qual, sim) = &mut self.chaves[i];
        *sim = !*sim;
        let (qual, sim) = (*qual, *sim);
        self.cabo.0.borrow_mut().placa.diz(&[&qual.ordem(sim)]);
        match qual {
            Qual::Pareia => {
                self.segura = sim.then(|| {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(SEGURA).await;
                        this.update(cx, |this, cx| this.vira(i, cx)).ok();
                    })
                });
            }
            Qual::Resistor(canal) => {
                let mut postos = self.resistores.get();
                postos[canal - 1] = sim;
                self.resistores.set(postos);
            }
            _ => {}
        }
        cx.notify();
    }

    /// A principal abriu, andou, cresceu ou mudou de tela: esta vai atrás quando ela sossega.
    fn acompanha(&mut self, cx: &mut Context<Self>) {
        let Some([esta, dona]) = self.janelas else { return };
        if self.posta.is_some() && esta.lugar() != self.posta {
            return;
        }
        self.posta = None;
        self.segue = Some(cx.spawn(async move |this, cx| {
            // duas vezes, porque numa tela de outra escala ela muda de tamanho quando chega
            for _ in 0..2 {
                cx.background_executor().timer(SOSSEGO).await;
                esta.encosta(&dona);
            }
            this.update(cx, |this, _| this.posta = esta.lugar()).ok();
        }));
    }
}

impl Render for Bancada {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chaves = self.chaves.iter().enumerate().map(|(i, (qual, sim))| {
            let vira = cx.processor(move |this, (), _, cx| this.vira(i, cx));
            controles::caixa(("chave", i).into(), qual.nome(), Marca { sim: *sim, liga: true })
                .when(qual.e_a_vez(*sim, self.passo), |c| {
                    c.bg(tema::PEDE).border_color(tema::AMBAR).font_weight(FontWeight::SEMIBOLD)
                })
                .on_change(move |_, _, window, cx| vira((), window, cx))
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .bg(tema::FUNDO)
            .font_family(tema::LETRA)
            .text_size(tema::TAMANHO)
            .text_color(tema::TINTA)
            .child(controles::titulo("Suas mãos na placa"))
            .children(chaves.collect::<Vec<_>>())
            .child(controles::miudo("na-de-verdade", NA_DE_VERDADE, LINHAS).text_color(tema::CLARA))
    }
}

/// Encostada na principal, sempre por cima dela, e some com ela.
fn abre_a_bancada(principal: AnyWindowHandle, janela: Entity<Janela>, bancada: Bancada, cx: &mut App) {
    // o título também é uma linha
    let altura = ALTO * (bancada.chaves.len() + 1) + px(24.) + controles::LINHA * LINHAS;
    let tamanho = size(LARGURA, altura);
    let onde = principal.update(cx, |_, window, _| window.bounds()).unwrap_or_default();
    // o lugar certo é `acompanha` que acha
    let canto = point(onde.right(), onde.bottom() - tamanho.height);
    let opcoes = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(canto, tamanho))),
        titlebar: Some(TitlebarOptions { title: Some("Placa simulada".into()), ..Default::default() }),
        focus: false,
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    };
    let abriu = gpui_kit::open_window(opcoes, cx, move |window, cx| {
        window.on_window_should_close(cx, |_, _| false);
        cx.new(|cx| {
            cx.observe(&janela, |this: &mut Bancada, janela, cx| {
                let passo = janela.read(cx).na_placa();
                if std::mem::replace(&mut this.passo, passo) != passo {
                    cx.notify();
                }
            })
            .detach();
            bancada
        })
    });
    cx.on_window_closed(move |cx, fechou| {
        if fechou == principal.window_id() {
            cx.quit();
        }
    })
    .detach();
    cx.spawn(async move |cx| {
        let Ok((aberta, bancada)) = abriu.await else { return };
        let mut da =
            |janela: AnyWindowHandle| janela.update(cx, |_, window, _| Windows::da(window)).ok().flatten();
        let (Some(esta), Some(dona)) = (da(aberta), da(principal)) else { return };
        esta.fica_por_cima_de(&dona);
        let _ = principal.update(cx, |_, window, cx| {
            bancada.update(cx, |this, cx| {
                this.janelas = Some([esta, dona]);
                cx.observe_window_bounds(window, |this, _, cx| this.acompanha(cx)).detach();
                this.acompanha(cx);
            });
        });
    })
    .detach();
}

fn main() {
    let t3 = std::env::args().skip(1).any(|a| a == "--t3");
    let mut placa = match Viva::nova(t3) {
        Ok(placa) => placa,
        Err(e) => return panico::diz(&e),
    };
    let chave = placa.chave();
    let cabo = NoCabo(Rc::new(RefCell::new(Cabo { placa, t: relogio::passou() })));
    // o que se aprende com a placa de mentira não se mistura com o da bancada
    let meios = Meios::deste_pc(Box::new(cabo.clone()), pasta_de_perfis().join("simulada"));
    let mut painel = Painel::novo(meios, "Placa T2: bancada pelo PC (SIMULADA)");
    if let Err(e) = painel.usa_chave(&chave, "chave da placa simulada") {
        return panico::diz(&e);
    }
    let resistores = Rc::new(Cell::default());
    painel.simula(resistores.clone());
    let bancada = Bancada::nova(cabo, resistores, t3);
    roda(painel, move |principal, janela, cx| abre_a_bancada(principal, janela, bancada, cx));
}

#[cfg(test)]
mod testes {
    use super::Qual::{Forca, Parada, Pareia, Resistor};
    use super::{Bancada, Cabo, NaPlaca, NoCabo};
    use nucleo::viva::Viva;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    /// As que a dica pede são as que faltam para ficar como ela diz: feitas todas, nenhuma mais se destaca.
    #[test]
    fn so_se_destaca_a_que_falta() {
        let nenhuma: [bool; 8] = [false; 8];
        let quais = [Pareia, Parada, Resistor(1), Resistor(2), Resistor(3), Forca(1), Forca(2), Forca(3)];
        let vez = |sim: [bool; 8], passo| std::array::from_fn(|i| quais[i].e_a_vez(sim[i], passo));
        let so = |quais: &[usize]| std::array::from_fn(|i| quais.contains(&i));
        assert_eq!(vez(so(&[2, 5]), None), nenhuma);
        for (sim, passo, deve) in [
            (so(&[2]), NaPlaca::Pareia, so(&[0])),
            (so(&[0]), NaPlaca::Pareia, nenhuma),
            (nenhuma, NaPlaca::ApertaESolta, so(&[1])),
            (so(&[1]), NaPlaca::ApertaESolta, so(&[1])),
            (nenhuma, NaPlaca::Aperta, so(&[1])),
            (so(&[1]), NaPlaca::Aperta, nenhuma),
            (so(&[1]), NaPlaca::Solta, so(&[1])),
            (nenhuma, NaPlaca::Solta, nenhuma),
            (so(&[2, 4, 5]), NaPlaca::Carga([false; 3]), so(&[2, 4])),
            (so(&[4]), NaPlaca::Carga([true, false, true]), so(&[2])),
            (nenhuma, NaPlaca::Forca(2), so(&[6])),
            (so(&[5, 6]), NaPlaca::Forca(2), so(&[5])),
            (so(&[2, 7]), NaPlaca::Relaxa, so(&[7])),
        ] {
            assert_eq!(vez(sim, Some(passo)), deve, "{passo:?}");
        }
    }

    /// Cada caixa diz à placa o que o nome dela promete.
    #[test]
    fn as_ordens_que_a_placa_entende() {
        for t3 in [false, true] {
            let placa = Viva::nova(t3).unwrap_or_else(|e| panic!("{e}"));
            let cabo = NoCabo(Rc::new(RefCell::new(Cabo { placa, t: 0. })));
            let bancada = Bancada::nova(cabo.clone(), Rc::new(Cell::default()), t3);
            assert_eq!(bancada.chaves.len(), if t3 { 8 } else { 5 });
            for (qual, _) in bancada.chaves {
                for sim in [true, false] {
                    let placa = &mut cabo.0.borrow_mut().placa;
                    placa.diz(&[&qual.ordem(sim)]);
                    // com uma ordem que ela não conhece, o programa para aqui
                    placa.anda(1);
                }
            }
        }
    }
}
