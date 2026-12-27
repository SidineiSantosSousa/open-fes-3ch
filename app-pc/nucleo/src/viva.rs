//! O programa real da placa, compilado para o computador, do outro lado de um cabo de mentira: `placa_viva.exe`, da T2, ou `placa_viva_t3.exe`, da T3. Só para os testes e para a janela simulada.
//!
//! As ordens que ela entende estão no começo de firmware/t2/testes/placa_viva.c e de firmware/t3/testes/placa_viva_t3.c.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

pub struct Viva {
    /// tempo da placa, em milissegundos
    pub ms: u64,
    /// a última linha "estado" da placa: nome e valor
    pub e: HashMap<String, String>,
    /// o que ela mandou pelo rádio
    pub radio: Vec<u8>,
    processo: Child,
    vai: Option<ChildStdin>,
    vem: BufReader<ChildStdout>,
}

/// Procura um arquivo do projeto a partir de onde este programa está, e de onde foi chamado.
fn do_projeto(caminho: &str) -> Option<PathBuf> {
    let partidas = [std::env::current_exe().ok(), std::env::current_dir().ok()];
    partidas.iter().flatten().flat_map(|p| p.ancestors()).map(|p| p.join(caminho)).find(|p| p.is_file())
}

impl Viva {
    /// Abre a placa simulada. O erro diz o que compilar antes.
    pub fn nova(t3: bool) -> Result<Viva, String> {
        let (pasta, nome) = if t3 { ("t3", "placa_viva_t3.exe") } else { ("t2", "placa_viva.exe") };
        let exe = do_projeto(&format!("firmware/{pasta}/build/pc/{nome}"))
            .ok_or_else(|| format!("Falta {nome}: rode firmware/{pasta}/testar.sh antes."))?;
        let mut processo = Command::new(&exe)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|e| format!("Não abriu {nome}: {e}"))?;
        let vai = processo.stdin.take();
        let vem = BufReader::new(processo.stdout.take().ok_or("a placa simulada não tem saída")?);
        Ok(Viva { ms: 0, e: HashMap::new(), radio: vec![], processo, vai, vem })
    }

    /// Manda uma ou mais linhas de comando, sem esperar resposta.
    pub fn diz(&mut self, linhas: &[&str]) {
        let tudo: String = linhas.iter().flat_map(|l| [l, "\n"]).collect();
        let vai = self.vai.as_mut().expect("a placa simulada está aberta");
        vai.write_all(tudo.as_bytes()).and_then(|_| vai.flush()).expect("a placa simulada fechou");
    }

    /// As linhas até a primeira que começa assim, com ela.
    fn le(&mut self, comeco: &str) -> Vec<String> {
        let mut linhas = vec![];
        loop {
            let mut l = String::new();
            let n = self.vem.read_line(&mut l).expect("a placa simulada não respondeu em texto");
            assert!(n > 0, "a placa simulada fechou");
            assert!(!l.starts_with("erro"), "a placa simulada não entendeu: {l}");
            let l = l.trim_end_matches(['\r', '\n']).to_string();
            let chegou = l.starts_with(comeco);
            linhas.push(l);
            if chegou {
                return linhas;
            }
        }
    }

    fn pede(&mut self, ordem: &str) -> String {
        self.diz(&[ordem]);
        self.le(ordem).pop().unwrap_or_default()
    }

    /// Passa o tempo e devolve o que a placa mandou pelo cabo.
    pub fn anda(&mut self, ms: u64) -> Vec<u8> {
        self.diz(&[&format!("anda {ms}")]);
        let mut saiu = vec![];
        for l in self.le("estado") {
            let mut w = l.splitn(3, ' ');
            match (w.next(), w.nth(1)) {
                (Some("pc"), Some(hex)) => saiu.extend(de_hex(hex)),
                (Some("radio"), Some(hex)) => self.radio.extend(de_hex(hex)),
                _ => {
                    let pares = l.split(' ').skip(1).filter_map(|x| x.split_once('='));
                    self.e = pares.map(|(nome, valor)| (nome.to_string(), valor.to_string())).collect();
                    let primeira = l.split_once("primeira=").map_or("", |(_, resto)| resto);
                    self.e.insert("primeira".into(), primeira.into());
                }
            }
        }
        self.ms = self.e["ms"].parse().expect("a placa simulada conta o tempo em milissegundos");
        saiu
    }

    /// Bytes do PC para a placa.
    pub fn pc(&mut self, b: &[u8]) {
        self.diz(&[&format!("pc {}", hex(b))]);
    }

    /// O texto da chave desta placa de mentira.
    pub fn chave(&mut self) -> String {
        self.pede("chave").split_off(6)
    }

    /// A linha "programa": o que está gravado na placa.
    pub fn programa(&mut self) -> String {
        self.pede("programa")
    }

    /// Só na T3: o que a placa sabe do músculo. canal1 a canal3: nível, rede, parada, qualidade, repouso, esforço e ponto.
    pub fn leitura(&mut self) -> HashMap<String, Vec<i64>> {
        let l = self.pede("leitura");
        let pares = l.split_whitespace().skip(1).filter_map(|x| x.split_once('='));
        let numeros = |v: &str| v.split(',').map(|n| n.parse().expect("um número")).collect();
        pares.map(|(nome, valor)| (nome.to_string(), numeros(valor))).collect()
    }
}

impl Drop for Viva {
    fn drop(&mut self) {
        // sem entrada ela acaba sozinha
        self.vai = None;
        let _ = self.processo.wait();
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn de_hex(t: &str) -> Vec<u8> {
    let n = |i| u8::from_str_radix(&t[i..i + 2], 16).expect("dois algarismos hexadecimais");
    (0..t.len()).step_by(2).map(n).collect()
}
