//! Porta serial do Windows, sem biblioteca de fora: 115200, 8 bits, sem paridade. Ler e escrever nunca param o programa.

use std::collections::BTreeSet;
use windows::Win32::Devices::Communication::{
    COMMTIMEOUTS, DCB, GetCommState, NOPARITY, ONESTOPBIT, PURGE_RXABORT, PURGE_RXCLEAR, PURGE_TXABORT,
    PURGE_TXCLEAR, PurgeComm, SetCommState, SetCommTimeouts, SetupComm,
};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, GENERIC_READ, GENERIC_WRITE, HANDLE, WIN32_ERROR,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_NONE, OPEN_EXISTING, ReadFile, WriteFile,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey, RegEnumValueW, RegOpenKeyExW,
};
use windows::core::{HSTRING, PWSTR, w};

/// De onde vêm as portas: o Windows, uma placa simulada ou um teste.
pub trait Fonte {
    fn portas(&self) -> Vec<String>;
    fn abre(&self, nome: &str) -> Result<Box<dyn Porta>, String>;
}

/// Uma porta aberta. Fecha ao ser largada. O erro é a frase que a pessoa lê.
pub trait Porta {
    /// O que já chegou, sem esperar.
    fn le(&mut self) -> Result<Vec<u8>, String>;
    fn escreve(&mut self, b: &[u8]) -> Result<(), String>;
}

/// As portas seriais que o Windows conhece agora.
pub struct Seriais;

impl Fonte for Seriais {
    fn portas(&self) -> Vec<String> {
        let mut chave = HKEY::default();
        // SAFETY: o nome é fixo e termina em zero; `chave` vive até depois da chamada.
        let abriu = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                w!(r"HARDWARE\DEVICEMAP\SERIALCOMM"),
                None,
                KEY_READ,
                &mut chave,
            )
        };
        if abriu.is_err() {
            return vec![];
        }
        let mut nomes = BTreeSet::new();
        for i in 0.. {
            let (mut nome, mut dado) = ([0u16; 512], [0u8; 512]);
            let (mut n_nome, mut n_dado, mut tipo) = (nome.len() as u32, dado.len() as u32, 0);
            // SAFETY: os tamanhos dados são os das duas listas, que vivem até depois da chamada.
            let achou = unsafe {
                RegEnumValueW(
                    chave,
                    i,
                    Some(PWSTR(nome.as_mut_ptr())),
                    &mut n_nome,
                    None,
                    Some(&mut tipo),
                    Some(dado.as_mut_ptr()),
                    Some(&mut n_dado),
                )
            };
            if achou.is_err() {
                break;
            }
            if tipo == REG_SZ.0 {
                let letras = dado[..n_dado as usize].as_chunks().0.iter().map(|b| u16::from_le_bytes(*b));
                let porta = String::from_utf16_lossy(&letras.take_while(|&c| c != 0).collect::<Vec<_>>());
                nomes.insert((porta.chars().count(), porta));
            }
        }
        // SAFETY: a chave foi aberta acima e não é usada depois.
        let _ = unsafe { RegCloseKey(chave) };
        nomes.into_iter().map(|(_, porta)| porta).collect()
    }

    fn abre(&self, nome: &str) -> Result<Box<dyn Porta>, String> {
        Ok(Box::new(Serial::abre(nome)?))
    }
}

struct Serial(HANDLE);

impl Serial {
    fn abre(nome: &str) -> Result<Serial, String> {
        // sem repartir: um segundo programa não abre a mesma porta
        // SAFETY: o nome vive até o fim da chamada, e não há outros ponteiros.
        let h = unsafe {
            CreateFileW(
                &HSTRING::from(format!(r"\\.\{nome}")),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        };
        let porta = Serial(h.map_err(|e| match WIN32_ERROR::from_error(&e) {
            Some(ERROR_ACCESS_DENIED) => format!("A porta {nome} está em uso por outro programa."),
            Some(ERROR_FILE_NOT_FOUND) => format!("A porta {nome} não existe."),
            _ => format!("Não abriu a porta {nome} (erro {} do Windows).", numero(&e)),
        })?);
        porta
            .ajusta()
            .map_err(|e| format!("A porta {nome} não aceitou 115200 (erro {} do Windows).", numero(&e)))?;
        // SAFETY: a porta está aberta; as duas chamadas só recebem números.
        unsafe {
            let _ = SetupComm(porta.0, 4096, 4096);
            let _ = PurgeComm(porta.0, PURGE_TXABORT | PURGE_RXABORT | PURGE_TXCLEAR | PURGE_RXCLEAR);
        }
        Ok(porta)
    }

    fn ajusta(&self) -> windows::core::Result<()> {
        let mut d = DCB { DCBlength: size_of::<DCB>() as u32, ..Default::default() };
        // ler devolve na hora o que houver; escrever espera até 0,2 s
        let prazos = COMMTIMEOUTS {
            ReadIntervalTimeout: u32::MAX,
            WriteTotalTimeoutConstant: 200,
            ..Default::default()
        };
        // SAFETY: a porta está aberta, e as duas estruturas vivem até o fim das chamadas.
        unsafe {
            GetCommState(self.0, &mut d)?;
            d.BaudRate = 115_200;
            d.ByteSize = 8;
            d.Parity = NOPARITY;
            d.StopBits = ONESTOPBIT;
            // só o bit fBinary: sem controle de fluxo, com DTR e RTS desligados
            d._bitfield = 1;
            SetCommState(self.0, &d)?;
            SetCommTimeouts(self.0, &prazos)
        }
    }
}

fn numero(e: &windows::core::Error) -> u32 {
    WIN32_ERROR::from_error(e).map_or(e.code().0 as u32, |e| e.0)
}

impl Porta for Serial {
    fn le(&mut self) -> Result<Vec<u8>, String> {
        let (mut b, mut n) = (vec![0; 4096], 0);
        // SAFETY: a porta está aberta, e `b` e `n` vivem até o fim da chamada, que não é assíncrona.
        unsafe { ReadFile(self.0, Some(&mut b), Some(&mut n), None) }
            .map_err(|_| "A porta parou de responder: o cabo saiu?".to_string())?;
        b.truncate(n as usize);
        Ok(b)
    }

    fn escreve(&mut self, b: &[u8]) -> Result<(), String> {
        let mut n = 0;
        // SAFETY: a porta está aberta, e `b` e `n` vivem até o fim da chamada, que não é assíncrona.
        match unsafe { WriteFile(self.0, Some(b), Some(&mut n), None) } {
            Ok(()) if n as usize == b.len() => Ok(()),
            _ => Err("A porta não aceitou os dados: o cabo saiu?".to_string()),
        }
    }
}

impl Drop for Serial {
    fn drop(&mut self) {
        // SAFETY: a porta é só desta estrutura, e ninguém a usa depois daqui.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
