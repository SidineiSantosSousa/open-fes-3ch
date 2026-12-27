//! Os dois relógios do computador: o tempo que passa, que governa a ligação, e a hora de parede, só para o registro e para dizer de quando é um ponto aprendido.

use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

/// Segundos desde que o computador ligou, sempre para a frente. Conta também o tempo em que ele dormiu: é assim que a ligação descobre que ficou parada e larga o comando. `Instant` não promete isso.
pub fn passou() -> f64 {
    // SAFETY: só pergunta ao Windows.
    unsafe { GetTickCount64() as f64 / 1000.0 }
}

/// Data e hora locais.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hora {
    pub ano: i32,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
}

pub trait Calendario {
    /// Segundos desde 1970, em tempo universal.
    fn agora(&self) -> i64;
    /// O mesmo instante no fuso deste computador.
    fn local(&self, quando: i64) -> Hora;
}

/// O relógio do Windows.
pub struct DoWindows;

/// O Windows conta de 100 em 100 ns, desde 1601.
const DE_1601_A_1970: i64 = 11_644_473_600;

impl Calendario for DoWindows {
    fn agora(&self) -> i64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
    }

    fn local(&self, quando: i64) -> Hora {
        let t = quando.saturating_add(DE_1601_A_1970).saturating_mul(10_000_000).max(0) as u64;
        let t = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
        let (mut utc, mut aqui) = (SYSTEMTIME::default(), SYSTEMTIME::default());
        // SAFETY: os três ponteiros são de variáveis daqui, vivas até o fim da chamada.
        let deu = unsafe {
            FileTimeToSystemTime(&t, &mut utc)
                .and_then(|_| SystemTimeToTzSpecificLocalTime(None, &utc, &mut aqui))
        };
        if deu.is_err() {
            return Hora::default();
        }
        Hora {
            ano: aqui.wYear.into(),
            mes: aqui.wMonth as u8,
            dia: aqui.wDay as u8,
            hora: aqui.wHour as u8,
            minuto: aqui.wMinute as u8,
            segundo: aqui.wSecond as u8,
        }
    }
}
