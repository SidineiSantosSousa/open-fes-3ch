//! A conversa com a placa: comando, teste, armar, corrente, parar e as falhas do cabo e do PC.

mod comum;

use comum::{Banca, Defeito, Gancho, Sorteio, TUDO, estado_em, resposta};
use nucleo::ligacao::{Ligacao, Modo, Programa};
use nucleo::{quadro as q, textos};

/// Nem a chave certa nem nenhuma outra.
const OUTRA_CHAVE: q::Chave = [b'x'; 16];

fn ciclo() -> Programa {
    Programa::default()
}

// ---- comando ----

#[test]
fn sem_chave_so_olha() {
    let mut b = Banca::nova(false);
    assert!(b.sem_noticia());
    b.anda(3.0);
    assert_eq!((b.estado().fase, b.l.quem, b.l.modo), (1, 0, Modo::Olhando));
    assert!((11_900..=12_100).contains(&b.estado().entrada_mv), "{}", b.estado().entrada_mv);
    assert!(b.cabo.tipos(0).iter().all(|&t| t == q::OLHAR));
    assert!(!b.l.tem_chave());
    assert!(!b.comanda() && !b.testa() && !b.arma(&ciclo()) && !b.inicia() && !b.corrente(1, 100));
    b.cabo.corta.set(true);
    b.anda(1.2);
    assert!(b.sem_noticia() && b.l.estado.is_none());
    b.limpa();
    b.cabo.corta.set(false);
    b.anda(0.5);
    b.para();
    assert!(b.l.parada.is_some());
    b.anda(0.2);
    assert_eq!(b.l.parada, None, "parar vale mesmo sem chave");
}

#[test]
fn chave_que_nao_serve_nao_muda_nada() {
    let mut b = Banca::nova(false);
    assert!(b.l.usa_chave(&mut b.d, "FES1:curta").is_err());
    assert!(!b.l.tem_chave() && !b.comanda());
}

#[test]
fn chave_de_outra_placa() {
    let mut b = Banca::nova(false);
    let chave = format!("FES1:{}", "B".repeat(32));
    b.l.usa_chave(&mut b.d, &chave).unwrap();
    b.anda(1.0);
    assert!(b.l.outra_placa());
    b.comanda();
    b.anda(3.0);
    assert_eq!((b.l.modo, b.l.recusa), (Modo::Chamando, None), "recusa com a chave errada não vale");
}

/// Só olhando, vale o AVISO: 51 bytes, sem assinatura.
#[test]
fn so_olhando_vale_o_aviso() {
    let mut b = Banca::nova(false);
    let aviso = [&estado_em(1)[..], &[2], &[7; 8]].concat();
    b.finge_com(Some(&OUTRA_CHAVE), 0, q::AVISO, &aviso);
    b.finge_com(None, 0, q::AVISO, &aviso[1..]);
    b.finge_com(None, 0, q::ESTADO, &aviso[..42]);
    assert_eq!(b.l.estado, None);
    b.finge_com(None, 0, q::AVISO, &aviso);
    assert_eq!((b.estado().fase, b.l.quem, b.l.placa), (1, 2, Some([7; 8])));
}

/// Quem pede o comando sem a permissão da placa (1) recebe a recusa sem assinatura. As outras só valem com a chave dela, e com o comando nenhuma fica na tela.
#[test]
fn recusa_que_vale() {
    let mut b = Banca::nova(false);
    let texto = b.cabo.chave();
    let (_, certa) = q::le_chave(&texto).unwrap();
    b.finge_com(None, 0, q::RECUSA, &[1]);
    assert_eq!(b.l.recusa, None, "ninguém pediu nada");
    b.l.usa_chave(&mut b.d, &texto).unwrap();
    assert!(b.comanda());
    for (chave, porque, vale) in
        [(None, 3, false), (Some(&OUTRA_CHAVE), 3, false), (Some(&certa), 3, true), (None, 1, true)]
    {
        b.l.recusa = None;
        b.finge_com(chave, 0, q::RECUSA, &[porque]);
        assert_eq!(b.l.recusa, vale.then_some(porque), "{porque}");
    }
    let mut b = Banca::nova(false);
    b.toma_o_comando();
    assert_eq!(b.l.recusa, None);
}

/// Uma chave guardada não volta a comandar sozinha: sem PAREAR, desiste em 90 s.
#[test]
fn programa_reaberto() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.d.sorteio = Sorteio::novo(5);
    b.l = Ligacao::nova(&mut b.d);
    b.para();
    b.anda(0.1);
    b.parada();
    assert_eq!(b.l.parada, None);
    b.anda(2.0);
    let chave = b.cabo.chave();
    b.l.usa_chave(&mut b.d, &chave).unwrap();
    b.comanda();
    b.anda(2.0);
    assert_eq!(b.l.modo, Modo::Chamando);
    assert_eq!(b.l.recusa, Some(2), "segure PAREAR");
    b.anda(87.0);
    assert_eq!(b.l.modo, Modo::Chamando);
    b.anda(3.0);
    assert_eq!(b.l.modo, Modo::Olhando);
    assert_eq!(b.disse("não entregou o comando"), 1);
    b.limpa();
}

#[test]
fn parar_desiste_de_comandar() {
    let mut b = Banca::nova(false);
    let chave = b.cabo.chave();
    b.l.usa_chave(&mut b.d, &chave).unwrap();
    b.comanda();
    b.anda(1.0);
    let n = b.cabo.quantas();
    b.para();
    b.cabo.diz(&["parear 1"]);
    b.anda(8.0);
    assert_eq!(b.l.modo, Modo::Olhando);
    assert!(b.cabo.tipos(n).iter().all(|t| [q::PARAR, q::OLHAR].contains(t)));
}

// ---- o ensaio ----

#[test]
fn ensaio_do_comeco_ao_fim() {
    let mut b = Banca::pronta(false);
    b.pulsa(10);
    let mut maior = 0;
    b.ate(0.3, |b| {
        maior = maior.max(b.cabo.por_canal("entregue")[0]);
        false
    });
    assert!((95..=105).contains(&maior), "saíram {maior} décimos de mA");
    let gravado = "freq=20 intervalo=80 toque=0 ciclo=200 sessao=300 canal1=1,1,200,0,0,200,0 canal2=0";
    assert!(b.cabo.programa().contains(gravado), "{}", b.cabo.programa());
    // a placa não sobe 3 mA de uma vez
    b.corrente(1, 1300);
    b.anda(0.2);
    assert_eq!(b.canal(1).pedida, 1000);
    assert_eq!(b.disse(textos::resultado(15).unwrap()), 1);
    assert!(b.corrente(1, 500));
    b.anda(0.6);
    assert_eq!(b.canal(1).pedida, 500);

    b.para();
    b.anda(0.1);
    b.parada();
    assert_eq!(b.l.parada, None);
    b.anda(0.4);
    assert_eq!((b.cabo.e("motivo").as_str(), b.l.modo), ("8", Modo::Comando));
    let n = b.cabo.e("armadas");
    b.anda(5.0);
    assert_eq!(b.cabo.e("armadas"), n);

    assert!(b.arma(&ciclo()));
    b.anda(1.0);
    assert_eq!(b.estado().fase, 4);
    b.solta();
    b.anda(0.2);
    b.parada();
    assert_eq!(b.l.modo, Modo::Olhando);
    b.limpa();
}

/// Ninguém aperta o botão no passo 4: o teste não passa, e isso é grave mesmo sem ser uma falha.
#[test]
fn teste_sem_apertar_o_botao() {
    let mut b = Banca::nova(false);
    b.toma_o_comando();
    b.cabo.diz(&["ohms 1 0", "ohms 2 0", "ohms 3 0"]);
    b.espera(15.0, |b| b.estado().espera_s == 0);
    assert!(b.testa());
    b.espera(1.0, |b| b.estado().fase == 2);
    b.espera(120.0, |b| b.estado().fase != 2);
    let e = b.estado();
    assert_eq!((e.fase, e.motivo, e.testada), (1, 7, false));
    let avisos: Vec<_> = b.d.graves.iter().filter(|a| a.starts_with("Parou. A placa não percebeu")).collect();
    assert_eq!(avisos.len(), 1, "{:?}", b.d.avisos);
    b.parada();
}

#[test]
fn corrente_na_tela() {
    let mut b = Banca::em_sessao(false, &ciclo());
    b.anda(0.1);
    for k in [200, 400, 600, 550, 700, 0] {
        assert!(b.corrente(1, k));
        if k > 200 {
            assert!(!b.corrente(1, 5000), "sobe com ordem a caminho");
        }
        b.espera(0.06, |b| b.canal(1).pedida == k);
    }
    assert!(b.corrente(1, 200));
    assert!(b.corrente(1, 0), "descer vale com outra ordem a caminho");
    b.anda(0.5);
    assert_eq!(b.canal(1).pedida, 0);

    // fora dos limites sai o limite. Subir tanto de uma vez, quem recusa é a placa
    for (pede, sai) in [(9000, 5000), (-5, 0)] {
        assert!(b.corrente(1, pede));
        assert_eq!(b.correntes_a_caminho(1), [sai]);
        b.anda(0.3);
    }
    assert!(b.passo(1, Some(50)));
    b.anda(0.5);
    assert_eq!(b.canal(1).pedida, 100, "abaixo de 1 mA não há pulso");
    assert!(b.passo(1, Some(-50)));
    b.anda(0.5);
    assert_eq!(b.canal(1).pedida, 0);
}

#[test]
fn energia() {
    let com_energia = |fase| nucleo::ligacao::le_estado(&estado_em(fase)).unwrap().energizada();
    let certo = [false, false, true, true, true, true, true, false, true, true];
    assert_eq!([0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(com_energia), certo);
}

#[test]
fn falha_e_reconhecer() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.diz(&["defeito apaga_saude 1 1"]);
    b.anda(0.5);
    assert_eq!(b.estado().fase, 7);
    assert_eq!(b.d.graves.iter().filter(|a| a.contains("canal 1 travou")).count(), 1, "{:?}", b.d.avisos);
    assert!(!b.testa() && !b.arma(&ciclo()));
    assert!(b.reconhece());
    b.anda(0.5);
    assert_eq!((b.estado().fase, b.estado().testada), (1, false));
    b.parada();
}

// ---- o programa ----

#[test]
fn programas_recusados() {
    let mut b = Banca::pronta(false);
    let mut armadas = b.cabo.e("armadas");
    let recusados = [
        (Programa { frequencia: 101, ..ciclo() }, "frequência"),
        (Programa { frequencia: 100, fase: 500, ..ciclo() }, "10%"),
        (Programa { intervalo: 79, ..ciclo() }, "intervalo"),
        (Programa { fase: 119, ..ciclo() }, "fase"),
        (Programa { subida: 11.0, ..ciclo() }, "rampas"),
        (Programa { ligado: 0.1, ..ciclo() }, "tempos"),
        (Programa { ligado: 300.0, repouso: 10.0, ..ciclo() }, "tempos"),
        (Programa { repouso: 5.0, inicio: [5.1, 0.0, 0.0], ..ciclo() }, "tempos"),
    ];
    for (p, campo) in recusados {
        b.d.avisos.clear();
        assert!(b.arma(&p));
        b.anda(0.5);
        if campo == "10%" && b.estado().fase != 1 {
            // 100 Hz com 500 µs é exatamente 10%: vale
            b.para();
            b.anda(0.5);
            armadas = b.cabo.e("armadas");
            continue;
        }
        assert!(b.d.avisos.first().is_some_and(|a| a.contains(campo)), "{p:?}: {:?}", b.d.avisos);
        assert_eq!(b.cabo.e("armadas"), armadas);
    }

    let com_problema = [
        Programa { duracao: 301, ..ciclo() },
        Programa { duracao: 0, ..ciclo() },
        Programa { canais: vec![], ..ciclo() },
        Programa { frequencia: 300, ..ciclo() },
        Programa { ligado: 9999.0, ..ciclo() },
        Programa { subida: -1.0, ..ciclo() },
        Programa { inicio: [-1.0, 0.0, 0.0], ..ciclo() },
        Programa { ligado: 0.25, ..ciclo() },
        Programa { subida: 0.04, ..ciclo() },
        Programa { repouso: 1.33, ..ciclo() },
        Programa { inicio: [0.0, 0.55, 0.0], ..ciclo() },
        Programa { toque: true, ligado: 0.0, descida: 2.0, ..ciclo() },
        Programa { toque: true, ligado: 0.0, subida: 1.0, ..ciclo() },
        Programa { toque: true, ligado: 0.4, ..ciclo() },
    ];
    for p in com_problema {
        assert!(p.problema().is_some(), "{p:?}");
        assert!(!b.arma(&p));
    }
    let sem_problema = [
        Programa { ligado: 0.3, subida: 0.1, descida: 0.7, repouso: 1.1, ..ciclo() },
        Programa { ligado: 0.0, descida: 2.0, ..ciclo() },
        Programa { ligado: 0.1, ..ciclo() },
        Programa { toque: true, ligado: 0.5, ..ciclo() },
        Programa { toque: true, ligado: 0.2, subida: 0.3, ..ciclo() },
    ];
    for p in sem_problema {
        assert_eq!(p.problema(), None, "{p:?}");
    }
    let diz = |p: Programa| p.problema().unwrap();
    assert!(diz(Programa { toque: true, ligado: 0.4, ..ciclo() }).contains("ao menos 0,5 s em Ligado firme"));
    assert!(diz(Programa { toque: true, ligado: 1.0, frequencia: 1, ..ciclo() }).contains("ao menos 1,1 s"));
    b.limpa();
}

/// Os limites que a frase conta são os da placa: ela aceita as duas pontas e recusa o que vem logo depois.
#[test]
fn os_limites_das_frases_sao_os_da_placa() {
    let mut b = Banca::pronta(false);
    let com = |campo: u8, x: f64| match campo {
        1 => Programa { frequencia: x as i64, ..ciclo() },
        2 => Programa { intervalo: x as i64, ..ciclo() },
        3 => Programa { ligado: x, ..ciclo() },
        6 => Programa { fase: x as i64, ..ciclo() },
        _ => Programa { subida: x, ..ciclo() },
    };
    for (campo, passo) in [(1, 1.0), (2, 1.0), (3, 0.1), (6, 1.0), (8, 0.1)] {
        let frase = textos::campo(campo);
        let numeros = frase.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse::<f64>().ok());
        let limites: Vec<f64> = numeros.collect();
        let mut casos = vec![(limites[limites.len() - 1], 1.0)];
        if limites.len() > 1 {
            casos.push((limites[0], -1.0));
        }
        for (ponta, lado) in casos {
            b.d.avisos.clear();
            assert!(b.arma(&com(campo, ponta)), "{frase}: {ponta}");
            b.espera(1.0, |b| b.pode(4));
            assert_eq!(b.d.avisos, [] as [String; 0], "{frase}: {ponta}");
            b.para();
            b.espera(1.0, |b| b.pode(1) && b.estado().espera_s == 0);

            b.d.avisos.clear();
            let fora = ponta + lado * passo;
            assert!(b.arma(&com(campo, fora)), "{frase}: {fora}");
            b.anda(0.3);
            assert!(b.disse(frase) == 1 && b.pode(1), "{frase}: {fora}, {:?}", b.d.avisos);
        }
    }
    b.limpa();
}

/// Por toque, o PC recusa exatamente o que a placa recusa: contração sem tempo de a corrente sair do zero, ou sem um pulso certo com a força inteira.
#[test]
fn por_toque_curto_demais() {
    let mut b = Banca::pronta(false);
    for frequencia in [1, 2, 5, 9, 10, 35, 100] {
        for subida in [0.0, 0.2, 0.5, 2.0] {
            let p = Programa { toque: true, frequencia, subida, repouso: 1.0, ..ciclo() };
            let justo = p.firme_minimo();
            assert!(justo > 1);
            for firme in [justo - 1, justo] {
                let p = Programa { ligado: firme as f64 / 10.0, ..p.clone() };
                let (resultado, _) = b.ordem_crua(q::PROGRAMA, &p.bytes().unwrap());
                let vale = firme == justo;
                assert_eq!((resultado == 0, p.problema().is_none()), (vale, vale), "{p:?}: {resultado}");
                assert!(vale || resultado == 3);
            }
        }
    }
    b.limpa();
}

/// O resumo que a placa devolve tem de ser o do programa que saiu daqui.
#[test]
fn programa_trocado_nao_arma() {
    let mut b = Banca::pronta(false);
    b.cabo.corta.set(true);
    let certo = q::crc16(&ciclo().bytes().unwrap());
    assert!(b.arma(&ciclo()));
    let n = b.cabo.quantas();
    b.responde(q::PROGRAMA, 0, u32::from(certo ^ 1));
    assert_eq!((b.cabo.quantas(), b.l.esperando()), (n, false));
    assert_eq!(b.d.avisos.last().unwrap(), textos::NAO_CONFERE);

    assert!(b.arma(&ciclo()));
    let n = b.cabo.quantas();
    b.responde(q::PROGRAMA, 0, u32::from(certo));
    assert_eq!(b.cabo.tipos(n), [q::ARMAR]);
}

// ---- parar ----

#[test]
fn parar_sempre() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.corta.set(true);
    let n = b.cabo.quantas();
    b.para();
    assert!(!(0..=7).any(|fase| b.pode(fase)) && !b.corrente(1, 0));
    b.anda(0.9);
    assert!(!b.l.parada_atrasada(b.t()));
    b.para();
    b.anda(0.4);
    assert!(b.l.parada_atrasada(b.t()), "a demora conta desde o primeiro pedido");
    assert!(b.cabo.tipos(n).iter().all(|&t| t == q::PARAR), "com parada pedida, nada mais sai");
    assert!(b.cabo.quantas() - n > 9, "repete a cada 0,1 s");
    b.anda(1.0);
    b.parada();
    assert_eq!(b.cabo.e("motivo"), "9");
    assert_eq!(b.l.modo, Modo::Olhando);
    assert!(b.l.parada.is_some());
    b.cabo.corta.set(false);
    b.anda(0.3);
    assert_eq!(b.l.parada, None, "o cabo voltou e a parada foi confirmada");
    b.anda(3.0);
    b.parada();
    assert_eq!(b.l.modo, Modo::Olhando, "nada volta sozinho");
    b.limpa();
}

#[test]
fn parar_logo_depois_de_armar() {
    let mut b = Banca::pronta(false);
    for atraso in [0, 40, 150, 300, 600] {
        for quando in (0..1500).step_by(140) {
            let quem = (atraso, quando);
            b.cabo.ida.set(0);
            b.cabo.volta.set(0);
            b.anda(2.5);
            if b.l.modo != Modo::Comando {
                b.comanda();
                // a permissão deste PC vale até desligar
                b.espera(5.0, |b| b.l.modo == Modo::Comando);
            }
            b.descansa();
            b.cabo.ida.set(atraso);
            b.cabo.volta.set(atraso);
            assert!(b.arma(&ciclo()));
            b.anda(f64::from(quando) / 1000.0);
            let n = b.cabo.quantas();
            b.para();
            b.anda(2.6);
            let depois = b.cabo.tipos(n);
            assert!(depois.iter().all(|t| [q::PARAR, q::VIVO, q::OLHAR].contains(t)), "{quem:?}: {depois:?}");
            b.parada();
            let armadas = b.cabo.e("armadas");
            b.anda(1.0);
            assert_eq!(b.cabo.e("armadas"), armadas);
            b.parada();
        }
    }
    b.limpa();
}

#[test]
fn so_a_resposta_certa_confirma() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.corta.set(true);
    b.para();
    let certo = b.cabo.conta_de(q::PARAR);
    let da_parada = |r, conta| resposta(q::PARAR, r, conta, 0);
    let (sessao, parado) = (b.cabo.sessao(), estado_em(1).to_vec());
    let aviso = [&parado[..], &[0; 9]].concat();
    // chave, contador (nada: o próximo da placa), tipo e dados
    let falsas = [
        (Some(sessao), None, q::RESPOSTA, da_parada(0, certo + 50)),
        (Some(sessao), None, q::RESPOSTA, da_parada(0, 1)),
        (Some(sessao), None, q::RESPOSTA, da_parada(2, certo)),
        (Some(OUTRA_CHAVE), None, q::RESPOSTA, da_parada(0, certo)),
        (Some(sessao), Some(1), q::RESPOSTA, da_parada(0, certo)),
        (Some(sessao), None, q::RESPOSTA, resposta(q::VIVO, 0, certo, 0)),
        (Some(sessao), None, q::ESTADO, parado),
        (None, Some(0), q::AVISO, aviso),
        (None, Some(0), q::RESPOSTA, da_parada(0, certo + 50)),
        // sem assinatura, só com o contador zero
        (None, Some(9999), q::RESPOSTA, da_parada(0, certo)),
    ];
    for (n, (chave, conta, tipo, dados)) in falsas.into_iter().enumerate() {
        let conta = conta.unwrap_or(b.cabo.da_placa() + 1 + n as u32);
        b.finge_com(chave.as_ref(), conta, tipo, &dados);
        assert!(b.l.parada.is_some(), "{n}");
        assert!(!(0..=7).any(|fase| b.pode(fase)) && !b.corrente(1, 0), "{n}");
        assert!(!b.arma(&ciclo()) && !b.inicia() && !b.testa() && !b.reconhece(), "{n}");
    }
    let conta = b.cabo.da_placa() + 100;
    b.finge_com(Some(&sessao), conta, q::RESPOSTA, &da_parada(0, certo));
    assert_eq!(b.l.parada, None);

    b.para();
    let certo = b.cabo.conta_de(q::PARAR);
    b.finge_com(None, 0, q::RESPOSTA, &da_parada(0, certo));
    assert_eq!(b.l.parada, None, "sem assinatura também vale: a sessão pode ter acabado");
}

/// Qualquer uma das paradas repetidas que a placa confirme serve; a de um pedido anterior, não.
#[test]
fn a_parada_de_antes_nao_confirma_a_de_agora() {
    let mut b = Banca::pronta(false);
    b.cabo.corta.set(true);
    b.para();
    let primeira = b.cabo.conta_de(q::PARAR);
    b.anda(0.25);
    assert_ne!(b.cabo.conta_de(q::PARAR), primeira);
    b.finge(q::RESPOSTA, &resposta(q::PARAR, 0, primeira, 0));
    assert_eq!(b.l.parada, None);
    b.para();
    b.finge(q::RESPOSTA, &resposta(q::PARAR, 0, primeira, 0));
    assert!(b.l.parada.is_some());
}

#[test]
fn ruido_antes_de_parar() {
    for n in [50, 110, 130, 300, 5000] {
        let mut b = Banca::pronta(false);
        b.pulsa(4);
        for i in (0..n).step_by(500) {
            b.cabo.ruido(&vec![b'#'; 500.min(n - i)]);
        }
        b.para();
        b.cabo.corta.set(true);
        b.anda(0.02 + n as f64 / 11520.0);
        b.parada();
    }
}

#[test]
fn largar_sempre_para() {
    let mut b = Banca::pronta(false);
    for s in [0.0, 0.02, 0.1, 0.2] {
        b.descansa();
        b.arma(&ciclo());
        b.anda(s);
        b.solta();
        b.anda(0.08);
        b.parada();
        b.anda(0.5);
        b.parada();
        assert_eq!(b.l.parada, None);
        b.anda(1.6);
        b.comanda();
        b.espera(5.0, |b| b.l.modo == Modo::Comando);
    }
    b.descansa();
    b.pulsa(4);
    b.cabo.corta.set(true);
    b.anda(1.1);
    assert_eq!(b.l.estado, None);
    b.cabo.corta.set(false);
    b.solta();
    b.anda(0.06);
    b.parada();
}

#[test]
fn depois_de_confirmar_espera_o_estado() {
    for comando in [true, false] {
        let mut b = Banca::pronta(false);
        b.pulsa(4);
        b.para();
        b.espera(0.1, |b| b.l.parada.is_none());
        assert!(b.l.velho());
        assert!(!(0..=7).any(|fase| b.pode(fase)) && !b.corrente(1, 0));
        if !comando {
            b.solta();
        }
        b.espera(0.4, |b| b.l.parada.is_none() && !b.l.velho());
        assert!(!b.estado().energizada());
    }
}

// ---- ordem sem resposta ----

#[test]
fn ordem_sem_resposta_para() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.perde_ordens(&[q::CORRENTE]);
    assert!(b.corrente(1, 500));
    b.anda(0.9);
    assert_eq!(b.l.parada, None);
    b.anda(0.4);
    b.parada();
    assert_eq!(b.disse("não respondeu"), 1);
    assert_eq!(b.d.graves, ["A placa não respondeu a uma ordem. Mandei parar."]);
}

#[test]
fn duas_ordens_sem_resposta() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.corta.set(true);
    assert!(b.corrente(1, 300));
    assert!(b.corrente(1, 0));
    b.anda(1.5);
    assert!(b.l.parada.is_some());
    assert!(b.cabo.vezes(q::PARAR, 0) > 3);
    b.anda(1.0);
    b.parada();
}

/// Uma RESPOSTA de outra ordem, ou de outro tipo, não responde à que está a caminho.
#[test]
fn so_a_resposta_da_ordem_responde() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.corta.set(true);
    assert!(b.corrente(1, 300));
    let conta = b.cabo.conta_de(q::CORRENTE);
    b.finge(q::RESPOSTA, &resposta(q::CORRENTE, 0, conta + 1, 0));
    b.finge(q::RESPOSTA, &resposta(q::ARMAR, 0, conta, 0));
    b.finge(q::RESPOSTA, &resposta(q::CORRENTE, 0, conta, 0)[..9]);
    b.finge_com(None, 0, q::RESPOSTA, &resposta(q::CORRENTE, 0, conta, 0));
    assert!(b.l.esperando());
    assert_eq!(b.canal(1).pedida, 400);
    b.finge(q::RESPOSTA, &resposta(q::CORRENTE, 0, conta, 0));
    assert!(!b.l.esperando());
    assert_eq!(b.canal(1).pedida, 300);
}

// ---- o PC trava, ou dorme ----

#[test]
fn pc_travado() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.passa(1700);
    b.parada();
    assert_eq!(b.cabo.e("motivo"), "9");
    b.anda(3.0);
    assert_eq!(b.l.modo, Modo::Olhando);
    b.parada();
}

/// O computador travou, e o clique vem antes de a janela se atualizar: o que está nela já não vale, e só parar sai.
#[test]
fn clique_com_a_tela_vencida() {
    let mut b = Banca::pronta(false);
    assert!(b.pode(1));
    b.cabo.passa(1000);
    let n = b.cabo.quantas();
    assert!(b.l.estado.is_some() && b.sem_noticia());
    assert!(!b.pode(1) && !b.testa() && !b.arma(&ciclo()));
    assert_eq!(b.cabo.quantas(), n);
    b.para();
    assert_eq!(b.cabo.tipos(n), [q::PARAR]);
    b.limpa();
}

#[test]
fn pc_que_dormiu() {
    for ms in [1200, 60_000] {
        let mut b = Banca::pronta(false);
        b.pulsa(4);
        let n = b.cabo.quantas();
        b.cabo.passa(ms);
        let velho = b.cabo.le();
        assert!(velho.len() > 300);
        b.l.recebe(&mut b.d, &velho);
        b.l.tique(&mut b.d);
        assert_eq!(b.l.estado, None, "mostrou quadro velho");
        assert_eq!(b.l.modo, Modo::Olhando);
        b.anda(0.06);
        b.parada();
        // depois de 1,8 s a placa já parou por silêncio
        assert_eq!(b.cabo.vezes(q::PARAR, n) > 0, ms < 1800);
        assert_eq!(b.disse("ficou parado e largou o comando"), 1);
        b.anda(5.0);
        b.parada();
        assert_eq!((b.l.modo, b.estado().fase), (Modo::Olhando, 1));
    }
}

/// A mensagem que estava pela metade quando o computador dormiu é de antes: o resto que chega depois não a completa.
#[test]
fn metade_de_antes_de_dormir() {
    let aviso = [&estado_em(1)[..], &[0; 9]].concat();
    let linha = q::linha(&q::monta(None, b'D', q::AVISO, 0, &aviso));
    let (metade, fim) = linha.split_at(linha.len() - 1);
    for (ms, vale) in [(500, true), (1200, false)] {
        let mut b = Banca::nova(false);
        b.l.recebe(&mut b.d, metade);
        b.cabo.passa(ms);
        b.l.recebe(&mut b.d, b"");
        b.l.recebe(&mut b.d, fim);
        assert_eq!(b.l.estado.is_some(), vale, "{ms}");
    }
}

/// Travou por menos que isso: continua, mas o quadro que esperou na fila não vale por mais 1 s.
#[test]
fn pc_que_travou_um_pouco() {
    for ms in [0, 500, 940] {
        let mut b = Banca::pronta(false);
        b.pulsa(4);
        let conta = b.cabo.da_placa();
        b.espera(0.4, |b| b.cabo.da_placa() != conta);
        if ms > 0 {
            b.trava(ms);
        }
        b.cabo.corta.set(true);
        assert_eq!(b.l.modo, Modo::Comando);
        b.anda(1.02 - ms as f64 / 1000.0);
        assert_eq!(b.l.estado, None, "{ms}");
    }
}

#[test]
fn pc_que_travou_pedindo() {
    let mut b = Banca::nova(false);
    let chave = b.cabo.chave();
    b.l.usa_chave(&mut b.d, &chave).unwrap();
    b.comanda();
    b.anda(1.0);
    b.cabo.passa(1200);
    b.l.recebe(&mut b.d, b"");
    assert_eq!(b.l.modo, Modo::Olhando);
    assert_eq!(b.disse("desistiu de pedir"), 1);
}

// ---- cabo ruim e mensagens falsas ----

/// As respostas chegam, os ESTADO se perdem no cabo: em 1 s os valores saem da tela.
#[test]
fn estados_perdidos() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.perde(&[q::ESTADO]);
    let t = b.cabo.ms();
    while b.l.estado.is_some() && b.cabo.ms() - t < 1500 {
        b.corrente(1, 400);
        b.anda(0.1);
    }
    assert!(b.cabo.ms() - t <= 1100);
    assert_eq!(b.l.modo, Modo::Comando);
    assert!(!b.pode(5));
}

/// Nada chega por 1,8 s: a sessão acabou, e isso é dito.
#[test]
fn cabo_mudo() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.perde(TUDO);
    b.anda(1.7);
    assert_eq!((b.l.modo, b.l.estado), (Modo::Comando, None));
    b.anda(0.2);
    assert_eq!(b.l.modo, Modo::Olhando);
    assert_eq!(b.d.graves.iter().filter(|a| a.contains("parou de responder")).count(), 1);
}

#[test]
fn so_a_placa_da_sessao_muda_os_valores() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    let (certo, conta) = (b.l.estado, b.cabo.da_placa());
    let (sessao, parado) = (b.cabo.sessao(), estado_em(1));
    b.finge_com(Some(&OUTRA_CHAVE), conta + 1, q::ESTADO, &parado);
    b.finge_com(None, conta + 1, q::ESTADO, &parado);
    b.finge_com(Some(&sessao), conta, q::ESTADO, &parado);
    b.finge_com(None, 0, q::AVISO, &[&parado[..], &[0; 9]].concat());
    assert_eq!((b.l.estado, b.l.quem), (certo, 2));
    b.finge(q::ESTADO, &parado);
    assert_eq!(b.estado().fase, 1);
    // de outra versão da placa: a tela fica sem valores, e não com valores errados
    b.finge(q::ESTADO, &parado[1..]);
    assert_eq!(b.l.estado, None);
}

#[test]
fn aviso_quando_a_porta_cai() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.corta.set(true);
    assert!(b.corrente(1, 200));
    // quem ouve o aviso manda parar, e a porta dá erro nessa hora
    b.d.acabou_por_isso = true;
    b.cabo.ao_escrever.set(Defeito::Erro);
    b.responde(q::CORRENTE, 0, 2);
    assert_eq!(b.d.ganchos, [Gancho::Avisou(0, 2)]);
    assert_eq!((b.l.modo, b.l.estado, b.l.esperando()), (Modo::Olhando, None, false));
}

#[test]
fn porta_falha_no_envio() {
    let mut b = Banca::pronta(false);
    b.pulsa(4);
    b.cabo.ao_escrever.set(Defeito::Erro);
    assert!(!b.corrente(1, 0));
    assert_eq!((b.l.modo, b.l.estado, b.l.esperando()), (Modo::Olhando, None, false));
    b.para();
    b.anda(0.3);
    assert!(b.l.parada.is_some(), "o pedido de parada fica até alguém confirmar");
    b.cabo.ao_escrever.set(Defeito::Nenhum);
    b.anda(0.2);
    b.parada();
    assert_eq!(b.l.parada, None);
}
