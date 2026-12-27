//! Defeito deste programa fora do painel, que já contém os dele.
//!
//! O gpui não volta ao normal depois de um pânico no meio do desenho, e um que chega ao Windows derruba o programa. Por isso o aviso de pânico age na hora, antes de qualquer coisa se desfazer: manda parar, e deixa na tela uma caixa do próprio Windows que ainda manda outra parada.

use crate::janela::Decide;
use nucleo::painel::{Gesto, texto_do_erro};
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, PanicHookInfo, catch_unwind};
use std::rc::{Rc, Weak};
use windows::Win32::UI::WindowsAndMessaging::{
    IDRETRY, MB_ICONERROR, MB_OK, MB_RETRYCANCEL, MB_SETFOREGROUND, MB_TOPMOST, MESSAGEBOX_RESULT,
    MESSAGEBOX_STYLE, MessageBoxW,
};
use windows::core::{HSTRING, w};

thread_local! {
    static PAINEL: RefCell<Option<Weak<RefCell<dyn Decide>>>> = const { RefCell::new(None) };
    static CONTENDO: Cell<bool> = const { Cell::new(false) };
    static ONDE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Na linha da janela, antes de abrir a primeira.
pub fn instala(painel: &Rc<RefCell<dyn Decide>>) {
    PAINEL.set(Some(Rc::downgrade(painel)));
    let antes = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        antes(p);
        avisa(p);
    }));
}

/// Onde foi o último pânico: arquivo e linha. Uma vez só.
pub fn onde() -> Option<String> {
    ONDE.take()
}

/// Faz `f` sem deixar um defeito dela passar daqui. O erro é o que aconteceu. Serve para o código desta janela, que não deixa nada do gpui pela metade.
pub fn contido<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    let antes = CONTENDO.replace(true);
    let r = catch_unwind(AssertUnwindSafe(f));
    CONTENDO.set(antes);
    r.map_err(|e| texto_do_erro(&*e))
}

fn avisa(p: &PanicHookInfo) {
    ONDE.set(p.location().map(|onde| onde.to_string()));
    if CONTENDO.get() {
        return;
    }
    // Sem painel: outra linha, que não manda na placa. Painel ocupado: o defeito é dentro dele, e ele o contém.
    let Some(painel) = PAINEL.with_borrow(|p| p.as_ref().and_then(Weak::upgrade)) else {
        return;
    };
    let Ok(mut painel) = painel.try_borrow_mut() else {
        return;
    };
    let erro = texto_do_erro(p.payload());
    painel.quebrou(&erro);
    let onde = onde().unwrap_or_default();
    let texto = format!(
        "DEFEITO NESTE PROGRAMA. A parada já foi mandada. Aperte o botão de parada da placa.\n\nRepetir: manda parar outra vez.\nCancelar: fecha o programa.\n\n{erro}\nOnde foi: {onde}"
    );
    while caixa(&texto, MB_RETRYCANCEL) == Some(IDRETRY) {
        painel.faz(Gesto::Parar);
    }
    std::process::exit(1)
}

/// O programa não pôde abrir, e não há janela onde dizer isso.
pub fn diz(texto: &str) {
    caixa(texto, MB_OK);
}

/// Noutra linha, porque a caixa entrega mensagens às janelas da linha dela, e a nossa pode estar no meio de um desenho.
fn caixa(texto: &str, botoes: MESSAGEBOX_STYLE) -> Option<MESSAGEBOX_RESULT> {
    let texto = HSTRING::from(texto);
    let jeito = botoes | MB_ICONERROR | MB_TOPMOST | MB_SETFOREGROUND;
    // SAFETY: os textos vivem até a caixa fechar.
    std::thread::spawn(move || unsafe { MessageBoxW(None, &texto, w!("FES-3-CH"), jeito) }).join().ok()
}
