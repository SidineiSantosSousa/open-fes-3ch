//! O que as janelas pedem ao Windows e o gpui não dá: a tecla Esc quando ela não chega como tecla, o mouse que o Windows toma, ficar por cima das outras, crescer, andar junto da dona, a escolha de arquivo e o aviso de que o computador vai desligar.
//!
//! O que a janela principal pede enquanto anda passa pelo trait `Sistema`, para os testes usarem um de mentira.

use gpui_kit::{Bounds, DevicePixels, Point, Size, Window, point};
use nucleo::painel::{Dialogo, Gesto};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetCapture, VK_ESCAPE};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    DefSubclassProc, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FileOpenDialog,
    IFileOpenDialog, RemoveWindowSubclass, SIGDN_FILESYSPATH, SetWindowSubclass,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumThreadWindows, GWLP_HWNDPARENT, GetClassNameW, GetForegroundWindow, GetWindowRect, HWND_NOTOPMOST,
    HWND_TOPMOST, IDCANCEL, IsIconic, KillTimer, MB_OK, PostMessageW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetTimer, SetWindowLongPtrW, SetWindowPos, WM_CLOSE, WM_COMMAND, WM_NCDESTROY,
    WM_QUERYENDSESSION,
};
use windows::core::{BOOL, Error, HSTRING, w};

/// O que o Windows diz desta janela, e o que faz por ela.
pub trait Sistema {
    /// Esc embaixo agora, com esta janela na frente. Vale também com o menu do sistema aberto ou a janela em movimento, quando a tecla não vem como tecla.
    fn esc(&self) -> bool;
    /// O mouse ainda é desta janela. O gpui não avisa quando o Windows o toma.
    fn mouse_preso(&self) -> bool;
    fn por_cima(&self, sim: bool);
    /// Estica a janela, que está nesta parte livre da tela, como `crescida` diz.
    fn cresce(&self, falta: Size<DevicePixels>, livre: Bounds<DevicePixels>);
    fn som(&self);
    /// Abre a escolha de arquivo do Windows por cima desta janela, sem prendê-la.
    fn escolhe(&self, qual: Dialogo) -> Escolha;
}

/// O lugar novo de uma janela a que falta isto. Para o lado é tudo ou nada, porque com menos a caixa que a faz crescer não cabe. Para baixo, o que a tela tiver. Se faltar espaço adiante, ela anda para trás.
pub fn crescida(
    janela: Bounds<DevicePixels>,
    falta: Size<DevicePixels>,
    livre: Bounds<DevicePixels>,
) -> Bounds<DevicePixels> {
    let mut nova = janela;
    let largura = janela.size.width + falta.width;
    if largura > janela.size.width && largura <= livre.size.width {
        nova.size.width = largura;
        nova.origin.x = janela.left().min(livre.right() - largura).max(livre.left());
    }
    let altura = (janela.size.height + falta.height).min(livre.size.height);
    if altura > janela.size.height {
        nova.size.height = altura;
        nova.origin.y = janela.top().min(livre.bottom() - altura).max(livre.top());
    }
    nova
}

/// O canto da janela pequena, encostada na dona: à direita dela, se couber na tela, ou à esquerda, ou por cima. Embaixo, porque por cima dela não pode cobrir o PARAR TUDO.
pub fn encostada(
    dona: Bounds<DevicePixels>,
    pequena: Size<DevicePixels>,
    livre: Bounds<DevicePixels>,
) -> Point<DevicePixels> {
    let fim = livre.right() - pequena.width;
    let x = if dona.right() <= fim {
        dona.right()
    } else if dona.left() - pequena.width >= livre.left() {
        dona.left() - pequena.width
    } else {
        fim.min(dona.right() - pequena.width)
    };
    let y = dona.bottom().min(livre.bottom()) - pequena.height;
    point(x.max(livre.left()), y.max(livre.top()))
}

/// Uma escolha de arquivo aberta. Largada, ela se fecha.
pub struct Escolha {
    resposta: Receiver<Option<PathBuf>>,
    fecha: Arc<AtomicBool>,
}

impl Escolha {
    /// Quem abre a escolha fica com o lado que responde e com o aviso de que ela tem de se fechar. Se ela não se abre, ele larga o lado dele sem responder.
    pub fn nova() -> (Escolha, Sender<Option<PathBuf>>, Arc<AtomicBool>) {
        let (responde, resposta) = channel();
        let fecha = Arc::new(AtomicBool::new(false));
        (Escolha { resposta, fecha: fecha.clone() }, responde, fecha)
    }

    /// Nada: a pessoa ainda está escolhendo. Senão, o que dizer ao painel.
    pub fn resposta(&self) -> Option<Gesto> {
        match self.resposta.try_recv() {
            Ok(arquivo) => Some(Gesto::Arquivo(arquivo)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Gesto::NaoAbriu),
        }
    }
}

impl Drop for Escolha {
    fn drop(&mut self) {
        self.fecha.store(true, Ordering::Release);
    }
}

/// O Windows de verdade, para uma janela.
#[derive(Clone, Copy)]
pub struct Windows {
    janela: HWND,
}

impl Windows {
    /// Nada: a janela não é do Windows, como a dos testes.
    pub fn da(janela: &Window) -> Option<Windows> {
        match HasWindowHandle::window_handle(janela).ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(Windows { janela: HWND(h.hwnd.get() as _) }),
            _ => None,
        }
    }

    /// Esta janela passa a ser da outra: fica sempre por cima dela, também quando a outra está por cima de todas.
    pub fn fica_por_cima_de(&self, dona: &Windows) {
        // SAFETY: só troca a dona desta janela. As duas são desta linha.
        unsafe { SetWindowLongPtrW(self.janela, GWLP_HWNDPARENT, dona.janela.0 as isize) };
    }

    /// Onde ela está na tela, com a borda. Nada: minimizada.
    pub fn lugar(&self) -> Option<Bounds<DevicePixels>> {
        let mut r = RECT::default();
        // SAFETY: `r` vive até o fim da chamada, e as duas só perguntam ao Windows.
        let ok = unsafe { !IsIconic(self.janela).as_bool() && GetWindowRect(self.janela, &mut r).is_ok() };
        ok.then(|| limites(r))
    }

    /// Põe esta janela encostada na dona, na tela em que a dona está. Sem o Windows responder, ela fica onde está.
    pub fn encosta(&self, dona: &Windows) {
        let mut tela = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: `tela` vive até o fim da chamada, e as duas só perguntam ao Windows.
        let sei = unsafe {
            GetMonitorInfoW(MonitorFromWindow(dona.janela, MONITOR_DEFAULTTONEAREST), &mut tela).as_bool()
        };
        let (Some(dela), Some(minha), true) = (dona.lugar(), self.lugar(), sei) else { return };
        let canto = encostada(dela, minha.size, limites(tela.rcWork));
        if canto != minha.origin {
            let jeito = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            // SAFETY: só muda o lugar desta janela.
            let _ = unsafe { SetWindowPos(self.janela, None, canto.x.0, canto.y.0, 0, 0, jeito) };
        }
    }

    /// Chama `f` quando o Windows avisa que vai desligar ou encerrar a sessão, antes de responder que pode.
    pub fn ao_desligar(&self, f: impl Fn() + 'static) {
        let f: Box<Box<dyn Fn()>> = Box::new(Box::new(f));
        // SAFETY: `f` fica com a janela até WM_NCDESTROY, quando `ouve` o devolve. Se o Windows recusar, ele volta aqui mesmo.
        unsafe {
            let f = Box::into_raw(f);
            if !SetWindowSubclass(self.janela, Some(ouve), OUVE, f as usize).as_bool() {
                drop(Box::from_raw(f));
            }
        }
    }
}

fn limites(r: RECT) -> Bounds<DevicePixels> {
    let canto = |x, y| point(DevicePixels(x), DevicePixels(y));
    Bounds::from_corners(canto(r.left, r.top), canto(r.right, r.bottom))
}

const OUVE: usize = 1;

/// SAFETY: só o Windows chama, na linha da janela, com o `dado` que `ao_desligar` deixou.
unsafe extern "system" fn ouve(
    janela: HWND,
    mensagem: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    dado: usize,
) -> LRESULT {
    let f = dado as *mut Box<dyn Fn()>;
    // SAFETY: `f` vive até WM_NCDESTROY, a última mensagem de uma janela, e só é devolvido ali.
    unsafe {
        match mensagem {
            WM_QUERYENDSESSION => {
                (*f)();
                let _ = PostMessageW(Some(janela), WM_CLOSE, WPARAM(0), LPARAM(0));
                return LRESULT(1);
            }
            WM_NCDESTROY => {
                let _ = RemoveWindowSubclass(janela, Some(ouve), OUVE);
                drop(Box::from_raw(f));
            }
            _ => {}
        }
        DefSubclassProc(janela, mensagem, w, l)
    }
}

impl Sistema for Windows {
    fn esc(&self) -> bool {
        // SAFETY: as duas só perguntam ao Windows.
        unsafe { GetForegroundWindow() == self.janela && GetAsyncKeyState(VK_ESCAPE.0.into()) < 0 }
    }

    fn mouse_preso(&self) -> bool {
        // Nas fotos os botões são apertados por comando, que não passa pelo Windows: lá ele não prende o mouse.
        // SAFETY: só pergunta ao Windows.
        cfg!(feature = "driver") || unsafe { GetCapture() == self.janela }
    }

    fn por_cima(&self, sim: bool) {
        let onde = if sim { HWND_TOPMOST } else { HWND_NOTOPMOST };
        // SAFETY: não muda o tamanho nem o lugar, e não traz a janela para a frente.
        let _ = unsafe {
            SetWindowPos(self.janela, Some(onde), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
        };
    }

    fn cresce(&self, falta: Size<DevicePixels>, livre: Bounds<DevicePixels>) {
        let Some(antes) = self.lugar() else { return };
        let nova = crescida(antes, falta, livre);
        if nova != antes {
            let (x, y, tamanho) = (nova.left().0, nova.top().0, nova.size);
            let jeito = SWP_NOZORDER | SWP_NOACTIVATE;
            // SAFETY: só muda o tamanho e o lugar desta janela.
            let _ =
                unsafe { SetWindowPos(self.janela, None, x, y, tamanho.width.0, tamanho.height.0, jeito) };
        }
    }

    fn som(&self) {
        // SAFETY: toca o som comum do Windows e volta logo.
        let _ = unsafe { MessageBeep(MB_OK) };
    }

    fn escolhe(&self, qual: Dialogo) -> Escolha {
        let (escolha, responde, fecha) = Escolha::nova();
        let dona = self.janela.0 as usize;
        std::thread::spawn(move || {
            if let Ok(arquivo) = pergunta(HWND(dona as _), qual, fecha) {
                let _ = responde.send(arquivo);
            }
        });
        escolha
    }
}

thread_local! {
    /// o aviso da escolha aberta nesta linha
    static FECHA: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// Mostra a escolha e espera. Numa linha só dela: a da janela não pode parar.
fn pergunta(dona: HWND, qual: Dialogo, fecha: Arc<AtomicBool>) -> windows::core::Result<Option<PathBuf>> {
    let tipo = |nome, quais| COMDLG_FILTERSPEC { pszName: nome, pszSpec: quais };
    let (titulo, tipos) = match qual {
        Dialogo::Chave => (
            w!("Chave da placa"),
            vec![tipo(w!("Chave (chave-*.txt)"), w!("chave-*.txt")), tipo(w!("Todos"), w!("*.*"))],
        ),
        Dialogo::Sequencia => (w!("Sequência de ensaio"), vec![tipo(w!("Sequência (*.txt)"), w!("*.txt"))]),
        Dialogo::Programas => return Ok(None),
    };
    FECHA.set(Some(fecha.clone()));
    // SAFETY: o COM, o relógio e a escolha são desta linha, e acabam nela na ordem contrária. O texto do caminho é do Windows, e volta para ele depois de copiado.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let relogio = SetTimer(None, 0, 50, Some(confere));
        let escolheu = (|| {
            if relogio == 0 {
                // ninguém a fecharia quando aparecesse energia
                return Err(Error::from_thread());
            }
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetOptions(FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR)?;
            d.SetTitle(titulo)?;
            d.SetFileTypes(&tipos)?;
            if fecha.load(Ordering::Acquire) || d.Show(Some(dona)).is_err() {
                return Ok(None);
            }
            let caminho = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let arquivo = PathBuf::from(HSTRING::from_wide(caminho.as_wide()).to_os_string());
            CoTaskMemFree(Some(caminho.0 as _));
            Ok(Some(arquivo))
        })();
        let _ = KillTimer(None, relogio);
        CoUninitialize();
        escolheu
    }
}

/// SAFETY: o relógio do Windows chama, na linha da escolha.
unsafe extern "system" fn confere(_: HWND, _: u32, _: usize, _: u32) {
    if FECHA.with_borrow(|f| f.as_ref().is_some_and(|f| f.load(Ordering::Acquire))) {
        // SAFETY: só percorre as janelas desta linha, que é a da escolha.
        let _ = unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(cancela), LPARAM(0)) };
    }
}

/// SAFETY: só `EnumThreadWindows` chama, com uma janela viva. Apertar Cancelar vale também para a pergunta que a escolha tiver aberto por cima dela.
unsafe extern "system" fn cancela(janela: HWND, _: LPARAM) -> BOOL {
    let mut classe = [0; 16];
    // SAFETY: `classe` vive até o fim da chamada, e a mensagem não leva endereço nenhum.
    unsafe {
        let n = GetClassNameW(janela, &mut classe) as usize;
        if classe[..n] == *w!("#32770").as_wide() {
            let _ = PostMessageW(Some(janela), WM_COMMAND, WPARAM(IDCANCEL.0 as usize), LPARAM(0));
        }
    }
    true.into()
}
