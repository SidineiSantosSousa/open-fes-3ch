//! Cifra, quadros, linhas e chave.

mod comum;

use comum::{Banca, Cabo, Rumo, Sorteio};
use nucleo::ligacao::{ESTADO_N, Estado, Programa, le_estado};
use nucleo::porta::{Fonte, Seriais};
use nucleo::quadro::{self as q, Chave, Leitor};

use nucleo::viva::de_hex;

fn bloco(hex: &str) -> [u8; 16] {
    de_hex(hex).try_into().expect("16 bytes")
}

#[test]
fn a_cifra_da_os_numeros_das_normas() {
    // FIPS-197, C.1
    let (chave, claro) =
        (bloco("000102030405060708090a0b0c0d0e0f"), bloco("00112233445566778899aabbccddeeff"));
    assert_eq!(q::aes(&chave, &claro), bloco("69c4e0d86a7b0430d8cdb78070b4c55a"));
    // RFC 4493
    let chave = bloco("2b7e151628aed2a6abf7158809cf4f3c");
    let texto = de_hex(
        "6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710",
    );
    for (n, certo) in [
        (0, "bb1d6929e95937287fa37d129b756746"),
        (16, "070a16b46b4d4144f79bdd9dd04a287c"),
        (40, "dfa66747de9ae63030ca32611497c827"),
        (64, "51f0bebf7e3b9d92fc49741779363cfe"),
    ] {
        assert_eq!(q::cmac(&chave, &texto[..n]), bloco(certo), "{n} bytes");
    }
    assert_eq!(q::crc16(b"123456789"), 0x29B1);
}

/// Quem só olha pergunta sem assinatura, e a placa conta o estado dela. O cabo da banca atrasa, perde, repete e troca.
#[test]
fn a_banca_fala_com_a_placa_simulada() {
    let cabo = Cabo::novo(false);
    let olha = || cabo.escreve(&q::linha(&q::monta(None, b'A', q::OLHAR, 0, &[]))).unwrap();
    let ouve = |voltas: u32| -> Vec<_> {
        let mut leitor = Leitor::default();
        (0..voltas)
            .flat_map(|_| {
                cabo.passa(20);
                leitor.recebe(&cabo.le())
            })
            .collect()
    };
    // ligando, ela ainda não ouve ninguém
    ouve(15);
    olha();
    let avisos = ouve(10);
    let [aviso] = &avisos[..] else { panic!("um AVISO por pergunta: {avisos:?}") };
    assert_eq!((aviso.tipo, aviso.dados.len(), aviso.sem_assinatura()), (q::AVISO, 51, true));
    let demorou = cabo.ultima(q::AVISO).unwrap().ms - cabo.mandou()[0].ms;

    cabo.ida.set(100);
    cabo.volta.set(60);
    olha();
    assert_eq!(ouve(20).len(), 1);
    let mandou = cabo.mandou();
    let atrasada = cabo.ultima(q::AVISO).unwrap().ms - mandou.last().unwrap().ms;
    assert!((140..=180).contains(&(atrasada - demorou)), "{demorou} e {atrasada} ms");
    cabo.ida.set(0);
    cabo.volta.set(0);

    let trocado: Vec<u8> = [5].iter().chain(&aviso.dados[1..]).copied().collect();
    let virou = trocado.clone();
    cabo.filtra_volta(move |_| Rumo::Vira(virou.clone()));
    olha();
    let [outro] = &ouve(10)[..] else { panic!("um só") };
    assert_eq!((&outro.dados, outro.sem_assinatura()), (&trocado, true));
    cabo.perde(&[q::AVISO]);
    olha();
    assert!(ouve(10).is_empty());
    cabo.filtra_volta(|_| Rumo::Repete);
    olha();
    assert_eq!(ouve(10).len(), 2);
    cabo.perde(&[]);
    cabo.corta.set(true);
    olha();
    assert!(ouve(10).is_empty());
    cabo.corta.set(false);
    assert!(ouve(10).is_empty(), "o que se perdeu não chega depois");
    assert_eq!((cabo.quantas(), cabo.vezes(q::OLHAR, 2), cabo.ruins()), (6, 4, 0));
}

/// A T3 sai do cabo e entra uma T2, com a porta aberta: o tempo continua, e quem responde é a outra.
#[test]
fn a_banca_troca_de_placa() {
    let mut b = Banca::nova(true);
    b.espera(2.0, |b| b.l.estado.is_some_and(|e| e.leitor));
    let t = b.cabo.ms();
    b.cabo.troca_placa(false);
    assert_eq!(b.cabo.ms(), t);
    b.espera(2.0, |b| b.l.estado.is_some_and(|e| !e.leitor));
}

fn chave_ao_acaso(s: &mut Sorteio) -> Chave {
    s.bytes(16).try_into().unwrap()
}

/// Um bit trocado em qualquer lugar: o quadro não abre, ou a assinatura não vale. Refazer o CRC não engana a assinatura.
#[test]
fn um_bit_trocado() {
    let mut s = Sorteio::novo(3);
    let (chave, outra, dados) = (chave_ao_acaso(&mut s), chave_ao_acaso(&mut s), s.bytes(ESTADO_N));
    let certo = q::monta(Some(&chave), b'D', q::ESTADO, 7, &dados);
    let x = q::abre(&certo).unwrap();
    assert_eq!((x.tipo, x.conta, &x.dados), (q::ESTADO, 7, &dados));
    assert!(x.vale(&chave) && !x.vale(&outra) && !x.sem_assinatura());
    let sem_crc = certo.len() - 2;
    for bit in 0..8 * certo.len() {
        let mut torto = certo.clone();
        torto[bit / 8] ^= 1 << (bit % 8);
        assert!(q::abre(&torto).is_none(), "bit {bit}");
        if bit / 8 < sem_crc {
            let torto = com_crc(&torto[..sem_crc]);
            assert!(q::abre(&torto).is_none_or(|x| !x.vale(&chave)), "bit {bit}");
        }
    }
    // o que o próprio PC assinou não volta como se fosse da placa
    let do_pc = q::abre(&q::monta(Some(&chave), b'A', q::ESTADO, 7, &dados)).unwrap();
    assert!(!do_pc.vale(&chave));
    let sem = q::abre(&q::monta(None, b'D', q::ESTADO, 7, &dados)).unwrap();
    assert!(sem.sem_assinatura() && !sem.vale(&chave));
}

/// Este corpo com o CRC certo no fim.
fn com_crc(corpo: &[u8]) -> Vec<u8> {
    [corpo, &q::crc16(corpo).to_le_bytes()].concat()
}

/// Falta ou sobra um byte, o tamanho mente ou a versão é outra: não é um quadro, mesmo com o CRC certo.
#[test]
fn quadro_de_outro_tamanho() {
    for n in [0, 1, 42, 255] {
        let certo = q::monta(None, b'D', q::ESTADO, 1, &vec![5; n]);
        assert_eq!(certo.len(), 17 + n);
        assert_eq!(q::abre(&certo).unwrap().dados.len(), n);
        let corpo = &certo[..certo.len() - 2];
        for ate in 0..corpo.len() {
            assert!(q::abre(&com_crc(&corpo[..ate])).is_none(), "{n}: {ate} bytes");
        }
        assert!(q::abre(&com_crc(&[corpo, &[0]].concat())).is_none());
        for (lugar, valor) in [(0, 0), (0, 2), (6, n as u8 ^ 1)] {
            let mut torto = corpo.to_vec();
            torto[lugar] = valor;
            assert!(q::abre(&com_crc(&torto)).is_none(), "byte {lugar} com {valor}");
        }
    }
}

/// O que não é quadro passa sem atrapalhar, e um resto que nunca acaba não fica guardado.
#[test]
fn o_leitor_acha_as_linhas() {
    let certa = q::linha(&q::monta(None, b'D', q::ESTADO, 7, &[9; ESTADO_N]));
    let contas = |x: Vec<q::Quadro>| -> Vec<u32> { x.iter().map(|x| x.conta).collect() };
    let mut l = Leitor::default();
    let comeco = [b"lixo~~~\n+EVENT\n\r\n", &certa[..30]].concat();
    assert_eq!((l.recebe(&comeco), l.ruins), (vec![], 1), "só a linha com til conta");
    assert_eq!(contas(l.recebe(&certa[30..])), [7]);
    // o quadro começa no último til da linha, e ela acaba em \r ou em \n
    let sujas = [b"abc~def".as_slice(), &certa, b"~~", &certa].concat();
    assert_eq!((contas(l.recebe(&sujas)), l.ruins), (vec![7, 7], 1));
    let com_r = [&certa[..certa.len() - 1], b"\r", &certa].concat();
    assert_eq!(contas(l.recebe(&com_r)), [7, 7]);

    l.recebe(&certa[..30]);
    l.limpa();
    assert_eq!((l.recebe(&certa[30..]), l.ruins), (vec![], 1), "a metade foi esquecida");
    // até 300 letras ele guarda; com mais, joga fora e conta uma ruim
    l.recebe(&[b'x'; 300]);
    assert_eq!((contas(l.recebe(&certa)), l.ruins), (vec![7], 1));
    for vez in 0..50 {
        l.recebe(&[b'x'; 301]);
        assert_eq!(l.ruins, 2 + vez);
    }
    assert_eq!((contas(l.recebe(&certa)), l.ruins), (vec![7], 51));

    let mut s = Sorteio::novo(3);
    for _ in 0..3000 {
        let n = s.ate(200);
        l.recebe(&s.bytes(n));
    }
    l.recebe(b"\n");
    assert_eq!(contas(l.recebe(&certa)), [7]);

    // dias de lixo no cabo não estouram a conta
    l.ruins = u32::MAX;
    l.recebe(b"~x\n");
    l.recebe(&[b'x'; 301]);
    assert_eq!((contas(l.recebe(&certa)), l.ruins), (vec![7], u32::MAX));
}

/// O enchimento de base64 que a placa não manda, e letras que não são dela.
#[test]
fn linhas_tortas() {
    let le = |t: &[u8]| {
        let mut l = Leitor::default();
        (l.recebe(&[b"~", t, b"\n"].concat()).len(), l.ruins)
    };
    // quantos sinais de igual ainda servem no fim, pelo tamanho dos dados
    for (n, servem) in [(8, 0..3), (9, 0..2), (10, 0..9), (42, 0..2)] {
        let linha = q::linha(&q::monta(None, b'D', q::RESPOSTA, 7, &vec![3; n]));
        let t = &linha[1..linha.len() - 1];
        for iguais in 0..9 {
            let certo = if servem.contains(&iguais) { (1, 0) } else { (0, 1) };
            assert_eq!(le(&[t, &b"=".repeat(iguais)].concat()), certo, "{n} dados, {iguais}");
        }
        let (comeco, fim) = t.split_at(5);
        let falta_uma = &t[..t.len() - 1];
        for torta in [
            [t, b"=A"].concat(),
            [t, b"=", t].concat(),
            [falta_uma, b"=", &t[t.len() - 1..]].concat(),
            [comeco, b" ", fim].concat(),
            [comeco, b"+", &fim[1..]].concat(),
            [comeco, b"/", &fim[1..]].concat(),
            [comeco, b"\xc3", &fim[1..]].concat(),
            [b" ", t].concat(),
            [t, b" "].concat(),
            [t, b"A"].concat(),
            [t, b"AAAA"].concat(),
            falta_uma.to_vec(),
            t[4..].to_vec(),
            vec![],
        ] {
            assert_eq!(le(&torta), (0, 1), "{}", String::from_utf8_lossy(&torta));
        }
    }
}

/// Todo quadro vai em letras de base64 de URL e volta igual, com qualquer tamanho.
#[test]
fn todo_quadro_vai_e_volta() {
    let mut s = Sorteio::novo(11);
    let mut l = Leitor::default();
    for n in 0..=255 {
        let (chave, dados) = (chave_ao_acaso(&mut s), s.bytes(n));
        let (tipo, conta) = (s.numero() as u8, s.numero() as u32);
        let linha = q::linha(&q::monta(Some(&chave), b'D', tipo, conta, &dados));
        let [b'~', letras @ .., b'\n'] = &linha[..] else { panic!("{linha:?}") };
        assert_eq!(letras.len(), ((17 + n) * 4).div_ceil(3));
        assert!(letras.iter().all(|c| c.is_ascii_alphanumeric() || b"-_".contains(c)));
        let voltou = l.recebe(&linha);
        let [x] = &voltou[..] else { panic!("{n}: {voltou:?}") };
        assert_eq!((x.tipo, x.conta, &x.dados), (tipo, conta, &dados));
        assert!(x.vale(&chave));
    }
    assert_eq!(l.ruins, 0);
}

/// O cabo entrega em pedaços de qualquer tamanho: as mensagens são as mesmas de quem recebe tudo de uma vez.
#[test]
fn o_leitor_nao_liga_para_os_pedacos() {
    let mut s = Sorteio::novo(21);
    for vez in 0..300 {
        let (mut tudo, mut contas) = (vec![], vec![]);
        for conta in 0..s.ate(12) as u32 {
            let n = s.ate(60);
            let linha = q::linha(&q::monta(None, b'D', q::ESTADO, conta, &s.bytes(n)));
            match s.ate(4) {
                // uma mensagem cortada, que emenda na seguinte, e uma com uma letra trocada
                0 => tudo.extend(&linha[..s.ate(linha.len() - 1)]),
                1 => {
                    let mut torta = linha.clone();
                    torta[1 + s.ate(linha.len() - 2)] = b"*=~Zz9"[s.ate(6)];
                    tudo.extend(torta);
                }
                2 => {
                    let n = s.ate(80);
                    tudo.extend(s.bytes(n).iter().map(|b| if *b == b'~' { b'-' } else { *b }));
                    tudo.push(b'\n');
                    tudo.extend(&linha);
                    contas.push(conta);
                }
                _ => {
                    tudo.extend(&linha);
                    contas.push(conta);
                }
            }
        }
        let mut inteiro = Leitor::default();
        let certo = inteiro.recebe(&tudo);
        let vieram: Vec<u32> = certo.iter().map(|x| x.conta).collect();
        assert!(contas.iter().all(|c| vieram.contains(c)), "{vez}: {contas:?} e {vieram:?}");
        let (mut aos_poucos, mut veio, mut resto) = (Leitor::default(), vec![], &tudo[..]);
        while !resto.is_empty() {
            let (pedaco, depois) = resto.split_at(1 + s.ate(resto.len().min(40)));
            veio.extend(aos_poucos.recebe(pedaco));
            resto = depois;
        }
        assert_eq!((veio, aos_poucos.ruins), (certo, inteiro.ruins), "{vez}");
    }
}

/// A chave do aparelho é o que vem no arquivo: FES1, dois pontos e 32 letras.
#[test]
fn a_chave_do_aparelho() {
    let com = |comeco: &str, letras: &str| format!("{comeco}{letras}");
    let a = "A".repeat(32);
    for ruim in [
        String::new(),
        "FES1:".into(),
        a.clone(),
        com("FES1:", &a[1..]),
        com("FES1:", &(a.clone() + "A")),
        com("FES1:", &(a.clone() + "=")),
        com("FES1:", &(a.clone() + "====")),
        com("FES2:", &a),
        com("fes1:", &a),
        com("FES1: ", &a),
        com("FES1:", &"+".repeat(32)),
        com("FES1:", &"á".repeat(32)),
        com("FES1:", &"á".repeat(16)),
        com("FES1:", &(a[1..].to_string() + "=")),
        com("FES1:", &(a[4..].to_string() + "====")),
        com("FES1:", &format!("{} {}", &a[..16], &a[17..])),
    ] {
        let erro = q::le_chave(&ruim).unwrap_err();
        assert_eq!(erro, "Este arquivo não tem uma chave de aparelho (FES1:...).", "{ruim:?}");
    }
    assert_eq!(q::le_chave(&com(" FES1:", &(a + "\r\n"))), Ok(([0; 8], [0; 16])));
    let contada = com("\t\nFES1:", "AAECAwQFBgcICQoLDA0ODxAREhMUFRYX");
    let certo = (std::array::from_fn(|i| i as u8), std::array::from_fn(|i| 8 + i as u8));
    assert_eq!(q::le_chave(&contada), Ok(certo));

    let mut s = Sorteio::novo(8);
    let letras = ["A", "z", "0", "-", "_", "=", "+", " ", "á", "\n", "FES1:", "\u{1f}", "😀", ":"];
    for _ in 0..5000 {
        let n = s.ate(45);
        let t: String = (0..n).map(|_| s.escolhe(&letras)).collect();
        let _ = q::le_chave(&t);
        let _ = q::le_chave(&com("FES1:", &t));
    }
}

/// Os bytes do ESTADO outra vez, cada campo no lugar dele em protocolo/README.md.
fn de_volta(e: &Estado) -> [u8; ESTADO_N] {
    let bits = |xs: &[bool]| (0..).zip(xs).map(|(i, &x)| u8::from(x) << i).sum::<u8>();
    let mut d = [0; ESTADO_N];
    d[..4].copy_from_slice(&[e.fase, e.motivo, e.canal, e.passo]);
    d[4] = bits(&[e.testada, e.programada, e.parada_apertada, e.pareando, e.por_toque, e.leitor, e.lendo]);
    d[5] = e.espera_s.try_into().unwrap();
    let mut dois = |i: usize, x: u16| d[i..i + 2].copy_from_slice(&x.to_le_bytes());
    for (i, x) in [
        (6, e.resta_s),
        (8, e.entrada_mv),
        (10, e.par_mv),
        (12, e.sai_mv),
        (18, e.pulados),
        (20, e.recusados),
    ] {
        dois(i, x.try_into().unwrap());
    }
    dois(40, i16::try_from(e.correcao_mv).unwrap() as u16);
    for (c, k) in (22..).step_by(6).zip(&e.canais) {
        dois(c, k.pedida.try_into().unwrap());
        dois(c + 2, k.agora.try_into().unwrap());
    }
    for (c, k) in (22..).step_by(6).zip(&e.canais) {
        d[c + 4] = bits(&[k.saturado, k.solto, k.ligado, k.saude, k.puxa]);
        d[c + 5] = k.falta_s.try_into().unwrap();
    }
    d
}

/// Qualquer ESTADO de 42 bytes se lê, e cada campo vem do lugar dele. Com outro tamanho não é um ESTADO.
#[test]
fn qualquer_estado() {
    let mut s = Sorteio::novo(42);
    for _ in 0..2000 {
        let mut d = s.bytes(ESTADO_N);
        let e = le_estado(&d).unwrap();
        // o que o protocolo guarda para depois, e este programa não olha
        d[14..18].fill(0);
        d[4] &= 0x7F;
        for c in [26, 32, 38] {
            d[c] &= 0x1F;
        }
        assert_eq!(de_volta(&e)[..], d);
        assert_eq!(e.energizada(), ![0, 1, 7].contains(&d[0]));
        assert_eq!(e.em_sessao(), [5, 6].contains(&d[0]));
    }
    for n in (0..200).filter(|n| *n != ESTADO_N) {
        assert_eq!(le_estado(&s.bytes(n)), None);
    }
}

/// Um programa com qualquer número: a mensagem tem 37 bytes com cada campo no lugar dele, ou não existe. O que passa por `problema` sempre cabe.
#[test]
fn qualquer_programa() {
    let mut s = Sorteio::novo(37);
    let inteiros = [0, 1, -1, 5, 20, 100, 255, 256, 500, 65535, 65536, i64::MAX, i64::MIN];
    let tempos = [
        0.0,
        -0.0,
        0.1,
        0.05,
        -0.04,
        -0.1,
        1.0,
        2.5,
        25.5,
        25.6,
        300.0,
        6553.5,
        6553.6,
        1e9,
        1e300,
        -1e300,
        f64::MIN_POSITIVE,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    let (mut cabem, mut servem) = (0, 0);
    for vez in 0..20_000 {
        let manso = s.ate(2) == 0;
        let mut inteiro = |ate: usize| match manso {
            true => s.ate(ate) as i64,
            false => s.escolhe(&inteiros),
        };
        let (frequencia, fase) = (inteiro(120), inteiro(600));
        let (intervalo, duracao) = (inteiro(300), inteiro(320));
        let mut tempo = || match manso {
            true => s.ate(300) as f64 / 10.0,
            false => s.escolhe(&tempos),
        };
        let p = Programa {
            frequencia,
            fase,
            intervalo,
            duracao,
            ligado: tempo(),
            repouso: tempo(),
            subida: tempo(),
            descida: tempo(),
            inicio: [tempo(), tempo(), tempo()],
            canais: (0..s.ate(4)).map(|_| s.escolhe(&[1, 2, 3, 0, 4, usize::MAX])).collect(),
            toque: s.ate(2) == 0,
        };
        assert!((0..=1 << 32).contains(&p.firme_minimo()), "{p:?}");
        let (problema, bytes) = (p.problema(), p.bytes());
        servem += u32::from(problema.is_none());
        assert!(problema.is_some() || bytes.is_some(), "{vez}: {p:?}");
        let Some(d) = bytes else { continue };
        cabem += 1;
        assert_eq!(d.len(), 37);
        let dois = |i: usize| i64::from(u16::from_le_bytes([d[i], d[i + 1]]));
        assert_eq!([d[0], d[1]].map(i64::from), [p.frequencia, p.intervalo]);
        assert_eq!((d[2], dois(5)), (p.toque.into(), p.duracao));
        // em décimos de segundo, o mais perto do que foi pedido
        let perto = |veio: i64, s: f64| s.is_nan() || (veio as f64 - 10.0 * s).abs() <= 0.5 + 1e-9;
        for (canal, inicio) in (1..).zip(p.inicio) {
            let c = 10 * canal - 3;
            if !p.canais.contains(&canal) {
                assert_eq!(d[c..c + 10], [0; 10]);
                continue;
            }
            assert_eq!((&d[c..c + 2], dois(c + 2)), (&[1, 1][..], p.fase));
            assert!(perto(dois(c + 4), inicio) && perto(d[c + 6].into(), p.subida), "{p:?}");
            assert!(perto(dois(c + 7), p.ligado) && perto(d[c + 9].into(), p.descida), "{p:?}");
            let soma = i64::from(d[c + 6]) + dois(c + 7) + i64::from(d[c + 9]);
            assert!(perto(dois(3) - soma, p.repouso), "{p:?}");
        }
    }
    assert!(cabem > 1000 && servem > 1000, "{cabem} cabem e {servem} servem");
}

/// Só o DESAFIO assinado com a chave da placa, para o número que este PC sorteou agora, tem resposta. Depois de PARAR TUDO nem ele.
#[test]
fn desafio_falso() {
    let letras = format!("FES1:{}", "B".repeat(32));
    let (placa, chave) = q::le_chave(&letras).unwrap();
    for caso in ["certo", "assinatura", "sorteado", "placa", "parada"] {
        let mut b = Banca::nova(false);
        b.cabo.corta.set(true);
        b.l.usa_chave(&mut b.d, &letras).unwrap();
        assert!(b.comanda());
        b.volta();
        let mandou = b.cabo.mandou();
        let ola = &mandou.iter().rfind(|x| x.quadro.tipo == q::OLA).unwrap().quadro;
        let (mut assina, mut quem, mut sorteado) = (chave, placa, ola.dados[8..].to_vec());
        match caso {
            "assinatura" => assina = [b'y'; 16],
            "sorteado" => sorteado = vec![0; 8],
            "placa" => quem = [0; 8],
            "parada" => b.para(),
            _ => {}
        }
        let desde = b.cabo.quantas();
        let dados = [&quem[..], b"nnnnnnnn", &sorteado].concat();
        b.finge_com(Some(&assina), 0, q::DESAFIO, &dados);
        let certo: &[u8] = if caso == "certo" { &[q::CONFIRMA] } else { &[] };
        assert_eq!(b.cabo.tipos(desde), certo, "{caso}");
    }
}

/// Só abre uma porta que não está na lista: um aparelho de alguém pode estar ligado numa das outras.
#[test]
fn uma_porta_que_nao_existe() {
    if Seriais.portas().iter().all(|p| p != "COM250") {
        let erro = Seriais.abre("COM250").err();
        assert_eq!(erro.as_deref(), Some("A porta COM250 não existe."));
    }
}

/// As portas deste computador, sem abrir nenhuma: um aparelho de alguém pode estar ligado numa delas.
#[test]
fn as_portas_do_windows() {
    let portas = Seriais.portas();
    assert!(portas.iter().all(|p| !p.is_empty() && !p.contains('\0')), "{portas:?}");
    let em_ordem = |a: &String, b: &String| (a.chars().count(), a) < (b.chars().count(), b);
    assert!(portas.is_sorted_by(em_ordem), "COM3 antes de COM10, e sem repetir: {portas:?}");
}
