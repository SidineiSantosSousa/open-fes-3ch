//! Cifra, quadros e linhas do protocolo das placas T2 e T3. O contrato está em protocolo/README.md.
//! Nada foi copiado do programa da placa: os testes comparam os dois.

use crate::numeros::espaco;
use aes::Aes128;
use aes::cipher::{BlockCipherEncrypt, KeyInit};

pub type Chave = [u8; 16];

const VERSAO: u8 = 1;
const SEM_ASSINATURA: [u8; 8] = [0; 8];

// do PC para a placa. As duas últimas só existem na placa T3
pub const OLA: u8 = 1;
pub const CONFIRMA: u8 = 2;
pub const VIVO: u8 = 3;
pub const TESTAR: u8 = 4;
pub const PROGRAMA: u8 = 5;
pub const ARMAR: u8 = 6;
pub const INICIAR: u8 = 7;
pub const CORRENTE: u8 = 8;
pub const PARAR: u8 = 9;
pub const RECONHECER: u8 = 10;
pub const CALIBRAR: u8 = 11;
pub const OLHAR: u8 = 12;
pub const DISPARAR: u8 = 13;
pub const ESCUTAR: u8 = 14;
pub const ENSINAR: u8 = 15;

// da placa para o PC
pub const DESAFIO: u8 = 0x81;
pub const RECUSA: u8 = 0x82;
pub const RESPOSTA: u8 = 0x90;
pub const ESTADO: u8 = 0x91;
pub const AVISO: u8 = 0x92;
pub const LEITURA: u8 = 0x93;

/// Sem dados, um quadro tem este tamanho: versão, tipo, contador, tamanho, assinatura e CRC.
const VAZIO: usize = 17;
/// Um resto de linha maior que isto não é de quadro nenhum.
const LINHA_MAX: usize = 300;

/// Um bloco cifrado com AES-128.
pub fn aes(chave: &Chave, bloco: &[u8; 16]) -> [u8; 16] {
    let mut b = (*bloco).into();
    Aes128::new(&(*chave).into()).encrypt_block(&mut b);
    b.into()
}

fn dobra(b: [u8; 16]) -> [u8; 16] {
    let n = u128::from_be_bytes(b);
    ((n << 1) ^ if n >> 127 == 1 { 0x87 } else { 0 }).to_be_bytes()
}

/// AES-CMAC, RFC 4493.
pub fn cmac(chave: &Chave, dados: &[u8]) -> [u8; 16] {
    let mut k = dobra(aes(chave, &[0; 16]));
    let mut d = dados.to_vec();
    if d.is_empty() || !d.len().is_multiple_of(16) {
        d.push(0x80);
        d.resize(d.len().next_multiple_of(16), 0);
        k = dobra(k);
    }
    let ultimo = d.len() - 16;
    for (x, k) in d[ultimo..].iter_mut().zip(k) {
        *x ^= k;
    }
    d.as_chunks::<16>().0.iter().fold([0; 16], |mut x, bloco| {
        for (x, b) in x.iter_mut().zip(bloco) {
            *x ^= b;
        }
        aes(chave, &x)
    })
}

/// CRC-16 com polinômio 0x1021 e começo 0xFFFF.
pub fn crc16(dados: &[u8]) -> u16 {
    dados.iter().fold(0xFFFF, |c, &b| {
        (0..8).fold(c ^ (u16::from(b) << 8), |c, _| if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 })
    })
}

fn assina(chave: &Chave, sentido: u8, corpo: &[u8]) -> [u8; 8] {
    let inteira = cmac(chave, &[&[sentido], corpo].concat());
    std::array::from_fn(|i| inteira[i])
}

/// Um quadro pronto. `chave` vazia: sem assinatura. `sentido`: b'A' do PC para a placa, b'D' da placa para o PC.
pub fn monta(chave: Option<&Chave>, sentido: u8, tipo: u8, conta: u32, dados: &[u8]) -> Vec<u8> {
    let tamanho = u8::try_from(dados.len()).expect("os dados de um quadro têm no máximo 255 bytes");
    let mut q = vec![VERSAO, tipo];
    q.extend(conta.to_le_bytes());
    q.push(tamanho);
    q.extend(dados);
    let mac = chave.map_or(SEM_ASSINATURA, |c| assina(c, sentido, &q));
    q.extend(mac);
    q.extend(crc16(&q).to_le_bytes());
    q
}

/// Quadro que chegou, com CRC certo. Falta conferir a assinatura com `vale`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quadro {
    pub tipo: u8,
    pub conta: u32,
    pub dados: Vec<u8>,
    corpo: Vec<u8>,
    mac: [u8; 8],
}

impl Quadro {
    pub fn vale(&self, chave: &Chave) -> bool {
        assina(chave, b'D', &self.corpo) == self.mac
    }
    pub fn sem_assinatura(&self) -> bool {
        self.mac == SEM_ASSINATURA
    }
}

pub fn abre(b: &[u8]) -> Option<Quadro> {
    let (inteiro, crc) = b.split_last_chunk::<2>()?;
    if b.len() < VAZIO || b[0] != VERSAO || b.len() != VAZIO + usize::from(b[6]) {
        return None;
    }
    if crc16(inteiro) != u16::from_le_bytes(*crc) {
        return None;
    }
    let (corpo, mac) = inteiro.split_last_chunk::<8>()?;
    Some(Quadro {
        tipo: b[1],
        conta: u32::from_le_bytes([b[2], b[3], b[4], b[5]]),
        dados: corpo[7..].to_vec(),
        corpo: corpo.to_vec(),
        mac: *mac,
    })
}

// ---- linha de texto ----

const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64 de URL. O sinal de igual do fim pode faltar, e pode sobrar depois de um grupo inteiro de 4 letras.
fn abre64(t: &[u8]) -> Option<Vec<u8>> {
    let letras = t.iter().rposition(|&c| c != b'=').map_or(0, |i| i + 1);
    let iguais = t.len() - letras + (4 - t.len() % 4) % 4;
    if letras % 4 == 1 || iguais > 2 && (letras == 0 || letras % 4 != 0) {
        return None;
    }
    let (mut saiu, mut guardado, mut bits) = (Vec::with_capacity(letras * 3 / 4), 0u32, 0);
    for c in &t[..letras] {
        let valor = LETRAS.iter().position(|x| x == c)?;
        guardado = guardado << 6 | valor as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            saiu.push((guardado >> bits) as u8);
            guardado &= (1 << bits) - 1;
        }
    }
    Some(saiu)
}

/// O quadro como linha de texto: til, base64 de URL sem enchimento e fim de linha.
pub fn linha(quadro: &[u8]) -> Vec<u8> {
    let mut l = vec![b'~'];
    for tres in quadro.chunks(3) {
        let n = tres.iter().chain([&0, &0]).take(3).fold(0u32, |n, &b| n << 8 | u32::from(b));
        l.extend((0..=tres.len()).map(|i| LETRAS[(n >> (18 - 6 * i) & 63) as usize]));
    }
    l.push(b'\n');
    l
}

/// Junta os bytes que chegam e entrega um quadro por linha boa.
#[derive(Default)]
pub struct Leitor {
    guardado: Vec<u8>,
    /// linhas que não eram um quadro inteiro
    pub ruins: u32,
}

impl Leitor {
    pub fn limpa(&mut self) {
        self.guardado.clear();
    }

    pub fn recebe(&mut self, b: &[u8]) -> Vec<Quadro> {
        self.guardado.extend(b);
        let tudo = std::mem::take(&mut self.guardado);
        let mut linhas: Vec<&[u8]> = tudo.split(|&c| c == b'\n' || c == b'\r').collect();
        let resto = linhas.pop().unwrap_or_default();
        if resto.len() > LINHA_MAX {
            self.ruins = self.ruins.saturating_add(1);
        } else {
            self.guardado = resto.to_vec();
        }
        let mut quadros = vec![];
        for l in linhas {
            let Some(til) = l.iter().rposition(|&c| c == b'~') else { continue };
            match abre64(&l[til + 1..]).and_then(|b| abre(&b)) {
                Some(q) => quadros.push(q),
                None => self.ruins = self.ruins.saturating_add(1),
            }
        }
        quadros
    }
}

// ---- chave do aparelho ----

/// O texto de chave-ID.txt: devolve o número do aparelho e a chave.
pub fn le_chave(texto: &str) -> Result<([u8; 8], Chave), String> {
    texto
        .trim_matches(espaco)
        .strip_prefix("FES1:")
        .filter(|t| t.chars().count() == 32)
        .and_then(|t| abre64(t.as_bytes()))
        .and_then(|b| Some((*b.first_chunk()?, *b.get(8..)?.as_array()?)))
        .ok_or_else(|| "Este arquivo não tem uma chave de aparelho (FES1:...).".to_string())
}
