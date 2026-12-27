//! O que a pessoa lê: nenhum número da placa sem texto, e cada texto no número certo.

mod comum;

use comum::{constantes, do_projeto, hora_local, quando};
use nucleo::ligacao::{APRENDEU, CANCELADA, CONTRAIU, ESCALA, MUDO, NAO_APRENDEU, NAO_RELAXOU, REDE, TEMPO};
use nucleo::quadro as q;
use nucleo::relogio::{Calendario, DoWindows, Hora};
use nucleo::textos;
use std::collections::BTreeSet;

/// "firmware/t3/nucleo/falhas.h", dos dois lados.
fn da_placa(placa: &str, nomes: &[&str]) -> String {
    nomes.iter().map(|n| do_projeto(&format!("firmware/{placa}/nucleo/{n}.h"))).collect()
}

fn numeros(texto: &str, prefixo: &str) -> BTreeSet<i64> {
    constantes(texto, prefixo).into_values().collect()
}

/// Os números de 0 a 255 que têm texto.
fn com_texto(tem: impl Fn(u8) -> bool) -> BTreeSet<i64> {
    (0..=255).filter(|&n| tem(n)).map(i64::from).collect()
}

#[test]
fn todo_numero_da_placa_tem_texto() {
    let motivos = numeros(&da_placa("t3", &["falhas"]), "M_");
    assert!(motivos.len() > 30);
    assert_eq!(motivos, com_texto(|n| !textos::motivo(n, 0, false).contains("não conhece")));
    let da_t2 = numeros(&da_placa("t2", &["falhas"]), "M_");
    assert!(motivos.difference(&da_t2).eq(&[55]), "a T3 tem todos os motivos da T2 e mais um");
    assert!(da_t2.is_subset(&motivos));

    for (placa, da_t3) in [("t2", false), ("t3", true)] {
        let c = da_placa(placa, &["protocolo", "estado"]);
        assert_eq!(numeros(&c, "RC_"), com_texto(|n| textos::recusa(n) != "A placa recusou."), "{placa}");
        let resultados = numeros(&c, "R_");
        assert!(resultados.len() > 15);
        let mut com = com_texto(|n| textos::resultado(n).is_some());
        // 0 e 1 não são recusas: fez, ou começou a fazer
        com.extend([0, 1]);
        assert_eq!(resultados, com, "{placa}");

        let mut tipos = vec![
            ("T_OLA", q::OLA),
            ("T_CONFIRMA", q::CONFIRMA),
            ("T_VIVO", q::VIVO),
            ("T_TESTAR", q::TESTAR),
            ("T_PROGRAMA", q::PROGRAMA),
            ("T_ARMAR", q::ARMAR),
            ("T_INICIAR", q::INICIAR),
            ("T_CORRENTE", q::CORRENTE),
            ("T_PARAR", q::PARAR),
            ("T_RECONHECER", q::RECONHECER),
            ("T_CALIBRAR", q::CALIBRAR),
            ("T_OLHAR", q::OLHAR),
            ("T_DISPARAR", q::DISPARAR),
            ("T_DESAFIO", q::DESAFIO),
            ("T_RECUSA", q::RECUSA),
            ("T_RESPOSTA", q::RESPOSTA),
            ("T_ESTADO", q::ESTADO),
            ("T_AVISO", q::AVISO),
        ];
        if da_t3 {
            tipos.extend([("T_ESCUTAR", q::ESCUTAR), ("T_ENSINAR", q::ENSINAR), ("T_LEITURA", q::LEITURA)]);
        }
        let da_placa = constantes(&c, "T_");
        for (nome, nosso) in tipos {
            assert_eq!(da_placa.get(nome), Some(&nosso.into()), "{placa} {nome}");
        }
    }
}

/// O texto de cada número fala do que o nome dele, no programa da placa, diz.
#[test]
fn cada_texto_esta_no_numero_certo() {
    let motivos = [
        ("PEDIDO_APP", "pedida pelo celular"),
        ("FIM_SESSAO", "tempo do ensaio terminou"),
        ("PARADA_FISICA", "botão de parada foi apertado"),
        ("SEM_COMUNICACAO", "sem ouvir o celular"),
        ("ARMADO_SEM_USO", "armada sem iniciar"),
        ("TESTE_OK", "teste de partida passou"),
        ("SEM_PARADA_NO_TESTE", "não percebeu o botão"),
        ("PEDIDO_PC", "pedida por este pc"),
        ("SEM_PC", "sem ouvir este pc"),
        ("PAR_ALTA", "alimentação interna subiu demais"),
        ("SOBRECARGA", "sobrecarga"),
        ("SOBRECARGA_DIF", "sobrecarga"),
        ("SEM_SAUDE", "não ficou pronto"),
        ("TRAVA_CANAL", "travou"),
        ("LACO_ATRASADO", "atrasou"),
        ("ECO", "não confirmou a corrente"),
        ("PULSO", "pulsos saíram incompletos"),
        ("CHAVE_LIGADA", "continuaram com energia"),
        ("CRISTAL", "cristal"),
        ("T1_CHAVE", "já estavam com energia"),
        ("T2_ARMAR", "ligou sem ordem"),
        ("T3_BATE", "contra travamento"),
        ("T4_PARADA", "botão de parada não cortou"),
        ("T5_SAUDE", "não ficou pronto"),
        ("T5_AVISOS", "avisos errados"),
        ("T6_ECO", "não confirmou a corrente"),
        ("T6_SATUROU", "não avisou saída aberta"),
        ("T7_AVISOS", "avisos errados"),
        ("T7_REPETICAO", "pulsos demais"),
        ("T7_LEITOR", "leitor do músculo"),
        ("T8_FASE", "pulso longo"),
        ("T8_TRAVA", "trava não segurou"),
        ("T8_AVISOS", "avisos errados"),
        ("T9_SAUDE", "não voltou depois da trava"),
    ];
    let na_placa = constantes(&da_placa("t3", &["falhas"]), "M_");
    assert_eq!(na_placa.len(), motivos.len() + 1, "falta um nome na lista daqui");
    assert_eq!((na_placa["M_NENHUM"], textos::motivo(0, 0, false).as_str()), (0, ""));
    for (nome, fala) in motivos {
        let n = na_placa[&format!("M_{nome}")] as u8;
        let texto = textos::motivo(n, 1, false);
        assert!(texto.to_lowercase().contains(fala), "{nome}: {texto}");
        assert!(!texto.contains(['{', '}']), "{texto}");
        // "T5_ECO" é do passo 5 do teste
        let passo = nome.strip_prefix('T').and_then(|x| x.split_once('_')?.0.parse::<u8>().ok());
        assert_eq!(texto.starts_with("Teste, passo "), passo.is_some(), "{nome}: {texto}");
        if let Some(passo) = passo {
            assert!(texto.starts_with(&format!("Teste, passo {passo}: ")), "{nome}: {texto}");
        }
    }

    let resultados = [
        ("ESTADO", "não aceita isso agora"),
        ("FAIXA", "fora do que a placa aceita"),
        ("TRAVADO", "bloqueada por falha"),
        ("FALTA_TESTE", "falta o teste de partida"),
        ("FALTA_PROGRAMA", "o programa não confere"),
        ("PARADA_ABERTA", "botão de parada está apertado"),
        ("TENSAO", "a fonte está fora"),
        ("ESPERE", "espere: a placa está descarregando"),
        ("SATURADO", "a saída chegou ao limite de tensão"),
        ("CANAL", "este canal está fora do ensaio"),
        ("MEMORIA", "memória"),
        ("CONTADOR", "repetida"),
        ("FORMATO", "não entendeu"),
        ("PASSO", "maior que 2 ma de uma vez"),
        ("VELHA", "chegou tarde"),
        ("DESCANSO", "ainda contrai, descansa ou vai começar"),
        ("SEM_CONTRACAO", "só sobe durante a contração"),
    ];
    let na_placa = constantes(&da_placa("t3", &["estado"]), "R_");
    for (nome, fala) in resultados {
        let texto = textos::resultado(na_placa[&format!("R_{nome}")] as u8).unwrap_or_default();
        assert!(texto.to_lowercase().contains(fala), "{nome}: {texto}");
    }
    assert_eq!(textos::resultado(10), Some(&*format!("A saída {}", textos::LIMITE)));
    assert_eq!(textos::resultado(6), Some(textos::NAO_CONFERE));

    let recusas = [
        ("SEM_CHAVE", "não tem chave gravada"),
        ("APERTE_PAREAR", "Segure o botão PAREAR da placa por 3 segundos"),
        ("OCUPADO", "está com energia nas saídas"),
        ("MEMORIA", "memória da placa está com defeito"),
        ("OUTRO", "O celular está no comando"),
    ];
    let na_placa = constantes(&da_placa("t3", &["protocolo"]), "RC_");
    for (nome, fala) in recusas {
        let texto = textos::recusa(na_placa[&format!("RC_{nome}")] as u8);
        assert!(texto.contains(fala), "{nome}: {texto}");
    }
}

#[test]
fn o_motivo_diz_o_canal() {
    assert_eq!(textos::motivo(24, 0, false), "O canal 1 travou por proteção.");
    assert_eq!(textos::motivo(24, 2, false), "O canal 3 travou por proteção.");
    assert_eq!(textos::motivo(24, 3, false), "Um canal travou por proteção.");
    assert_eq!(textos::motivo(24, 255, false), "Um canal travou por proteção.");
    assert_eq!(textos::motivo(45, 1, false), "Teste, passo 5: o canal 2 não ficou pronto.");
    assert_eq!(textos::motivo(45, 255, false), "Teste, passo 5: um canal não ficou pronto.");
    assert_eq!(textos::motivo(55, 1, false), "Teste, passo 7: o leitor do músculo do canal 2 não abriu.");
    assert_eq!(textos::motivo(55, 255, false), "Teste, passo 7: o leitor do músculo de um canal não abriu.");
    assert_eq!(textos::motivo(99, 1, false), "Motivo 99, que este programa não conhece.");
    assert_eq!(textos::o_que_fazer(55, false), textos::o_que_fazer(54, false));
}

/// A T3 dá o motivo 25 também quando o conversor dela para. Os outros são os mesmos nas duas placas.
#[test]
fn o_motivo_que_na_t3_diz_mais() {
    let muda = |n: &u8| {
        textos::motivo(*n, 1, true) != textos::motivo(*n, 1, false)
            || textos::o_que_fazer(*n, true) != textos::o_que_fazer(*n, false)
    };
    assert!((0..=255).filter(muda).eq([25]));
    assert_eq!(textos::motivo(25, 1, false), "O programa da placa atrasou.");
    assert_eq!(textos::motivo(25, 1, true), "O programa da placa atrasou ou ficou sem ler as tensões.");
    assert!(textos::o_que_fazer(25, true).contains("tire os 12 V"));
}

/// Todo conselho de mexer na saída ou no cabo começa pela parada apertada e pela espera.
#[test]
fn quem_mexe_na_saida_para_antes() {
    let mexe: Vec<_> = (0..=255)
        .flat_map(|n| [textos::o_que_fazer(n, false), textos::o_que_fazer(n, true)])
        .filter(|t| t.contains("saída") || t.contains("cabo"))
        .collect();
    assert!(mexe.len() > 20);
    for t in mexe {
        let ordem = [
            "aperte a parada e deixe apertada",
            "15 s",
            "saídas",
            "reconheça a falha",
            "depois solte a parada",
            "refaça o teste",
        ];
        let onde = ordem.map(|x| t.to_lowercase().find(x));
        assert!(onde.is_sorted() && onde.iter().all(Option::is_some), "{onde:?} em {t}");
    }
    for n in 20..=255 {
        let t = textos::o_que_fazer(n, false).to_lowercase();
        assert!(t.contains("aperte a parada e deixe apertada") || t.contains("tire os 12 v"), "{n}: {t}");
    }
    // sem falha não há o que fazer, a não ser quando a placa não viu o botão
    assert!((0..20).filter(|&n| !textos::o_que_fazer(n, false).is_empty()).eq([7]));
    assert!(textos::o_que_fazer(7, false).contains("refaça o teste"));
    // com energia presa nos canais, só tirar os 12 V resolve
    for n in [28, 41, 42, 43, 44] {
        let t = textos::o_que_fazer(n, false);
        assert!(t.to_lowercase().contains("tire os 12 v") && !t.contains("reconheça"), "{n}: {t}");
    }
    let (aperte, espere) =
        (textos::MEXER_NA_CARGA.find("botão de parada"), textos::MEXER_NA_CARGA.find("15 s"));
    assert!(aperte.is_some() && aperte < espere);
}

// ---- placa T3 ----

#[test]
fn a_ordem_em_letra_grande() {
    let ordens = [
        ((0, 0, 0), "Espere"),
        ((1, 0, 0), "Espere"),
        ((2, 0, 80), "Relaxe"),
        ((3, 0, 50), "Faça força: 5 s"),
        ((3, 0, 41), "Faça força: 5 s"),
        ((3, 0, 40), "Faça força: 4 s"),
        ((3, 0, 0), "Faça força: 1 s"),
        ((4, 0, 60), "Relaxe: 6 s"),
        ((4, 0, 1), "Relaxe: 1 s"),
        ((4, 1, 0), "Relaxe até o sinal baixar"),
        ((5, 1, 31), "Faça força, esforço 1 de 3: 4 s"),
        ((5, 3, 1), "Faça força, esforço 3 de 3: 1 s"),
        ((5, 3, 0), "Faça força, esforço 3 de 3: 1 s"),
        ((9, 0, 0), "Espere"),
    ];
    for ((fase, vez, falta), certo) in ordens {
        assert_eq!(textos::ordem(fase, vez, falta), certo);
    }
    let passos = [None, Some(0), Some(1), Some(2), Some(3), Some(4), Some(5)].map(textos::passo);
    assert_eq!(passos, ["Espere", "Espere", "Espere", "Relaxe", "Faça força", "Espere", "Espere"]);
}

#[test]
fn como_acabou_uma_janela() {
    let fim = |n, pico, ponto, seguidos, tenso| textos::fim(n, false, pico, ponto, seguidos, tenso);
    let so = |n| fim(n, 0, 1, 0, false);
    assert_eq!(so(CONTRAIU), "Esforço percebido. Pode soltar a força.");
    assert_eq!(
        textos::fim(CONTRAIU, true, 0, 1, 0, false),
        "Passou do ponto. Com a sessão ligada, isso começaria a contração."
    );

    let (faltou, passou) = (
        |quanto| format!("O tempo acabou. O sinal chegou a {quanto}% do ponto. Toque para tentar de novo."),
        "O tempo acabou. O sinal chegou ao ponto, mas não o bastante. Relaxe bem antes e, na hora da força, segure um pouco mais.",
    );
    let insiste = "Se preferir, use \"Mais fácil\", ou aprenda de novo.";
    let aprenda = "Se preferir, aprenda de novo.";
    assert_eq!(fim(TEMPO, 35, 50, 2, false), faltou(70));
    assert_eq!(fim(TEMPO, 35, 50, 2, true), faltou(70));
    assert_eq!(fim(TEMPO, 199, 200, 3, false), format!("{} {insiste}", faltou(99)));
    assert_eq!(fim(TEMPO, 0, 200, 9, false), format!("{} {insiste}", faltou(0)));
    assert_eq!(fim(TEMPO, 50, 50, 0, false), passou);
    assert_eq!(
        fim(TEMPO, 60, 50, 3, true),
        format!("{passou} {aprenda}"),
        "mais fácil, o repouso sozinho começaria"
    );
    assert_eq!(fim(TEMPO, 60, 50, 3, false), format!("{passou} {aprenda}"));
    assert_eq!(
        fim(TEMPO, 35, 50, 3, true),
        format!("{} {aprenda}", faltou(70)),
        "uma das três começou tensa"
    );

    assert_eq!(
        so(NAO_RELAXOU),
        "O músculo não relaxou a tempo. Apoie o braço, espere um pouco e toque de novo."
    );
    assert_eq!(
        so(REDE),
        "Interferência demais, ou eletrodo solto. Pare tudo antes de mexer em eletrodo ou fio."
    );
    assert_eq!(
        so(ESCALA),
        "O sinal passou do que a placa consegue ler. Pode ser fio balançando ou eletrodo mal colado. Pare tudo antes de mexer em eletrodo ou fio."
    );
    assert_eq!(
        so(MUDO),
        "O leitor deste canal não respondeu. Continue por toque. Se repetir, não use a leitura."
    );
    assert_eq!(so(CANCELADA), "", "quem cancelou já sabe");
    // de uma escuta não sai um aprendizado
    for n in [0, APRENDEU, NAO_APRENDEU, 40, 255] {
        assert_eq!(so(n), format!("A placa acabou por um motivo que este programa não conhece ({n})."));
    }
}

#[test]
fn como_acabou_um_aprendizado() {
    assert_eq!(
        textos::aprendi(64, 10, 1, false),
        "Aprendi. O esforço deu 6,4 vezes o repouso. Canal lido: 1."
    );
    assert_eq!(
        textos::aprendi(100, 30, 3, true),
        "Aprendi. O esforço deu 3,3 vezes o repouso. Canal lido: 3. Bem diferente da última vez. Confira se os eletrodos estão no mesmo lugar."
    );

    let confira = "Pare tudo, confira os três eletrodos do canal e tente de novo.";
    let siga = "Siga por toque. Se repetir, não use a leitura.";
    let apoie = "Apoie o braço e tente de novo. Se continuar assim, siga por toque: nem todo músculo dá sinal bastante.";
    let fraco = "o esforço foi fraco ou curto demais";
    let interferencia = "interferência demais, ou eletrodo solto";
    let casos: [(&[(usize, u8)], String); 10] = [
        (&[(1, 2)], format!("Canal 1: {fraco}. {apoie}")),
        (&[(2, 1)], format!("Canal 2: o ponto ficou fora do que a placa aceita. {apoie}")),
        (&[(1, 2), (3, 3)], format!("Canal 1: {fraco}. Canal 3: {interferencia}. {confira}")),
        (&[(1, 3), (2, 2), (3, 3)], format!("Canais 1 e 3: {interferencia}. Canal 2: {fraco}. {confira}")),
        (&[(1, 5), (2, 5), (3, 5)], format!("Canais 1, 2 e 3: o leitor não respondeu. {siga}")),
        (&[(2, 4)], format!("Canal 2: o sinal passou do que a placa consegue ler. {confira}")),
        (&[(2, 5)], format!("Canal 2: o leitor não respondeu. {siga}")),
        (
            &[(1, 5), (2, 4)],
            format!(
                "Canal 1: o leitor não respondeu. Canal 2: o sinal passou do que a placa consegue ler. {confira}"
            ),
        ),
        (&[(1, 0)], format!("Canal 1: sem resultado. {siga}")),
        (&[(1, 9)], format!("Canal 1: sem resultado. {apoie}")),
    ];
    for (canais, certo) in casos {
        assert_eq!(textos::nao_aprendi(canais), format!("Não aprendi. {certo}"));
    }
}

/// Um dia parado, no fuso da banca.
struct Dia(i64);

impl Calendario for Dia {
    fn agora(&self) -> i64 {
        self.0
    }
    fn local(&self, instante: i64) -> Hora {
        hora_local(instante)
    }
}

#[test]
fn de_quando_e_o_ponto() {
    let outro_dia = "O sinal muda de um dia para o outro: aprenda de novo antes de usar.";
    let diz = |aprendeu, agora| textos::aprendido(aprendeu, &Dia(agora));
    let natal = |hora, minuto| quando(2026, 12, 25, hora, minuto);
    assert_eq!(diz(natal(14, 32), natal(23, 59)), "Aprendido hoje, 14:32");
    assert_eq!(diz(natal(0, 5), natal(23, 59)), "Aprendido hoje, 00:05");
    assert_eq!(diz(quando(2026, 12, 24, 23, 59), natal(0, 1)), format!("Aprendido em 24/12. {outro_dia}"));
    assert_eq!(diz(quando(2026, 3, 5, 9, 0), natal(0, 1)), format!("Aprendido em 05/03. {outro_dia}"));
    // o mesmo dia de outro mês, e de outro ano
    assert_eq!(diz(quando(2026, 11, 25, 9, 0), natal(9, 0)), format!("Aprendido em 25/11. {outro_dia}"));
    assert_eq!(diz(quando(2025, 12, 25, 9, 0), natal(9, 0)), format!("Aprendido em 25/12/2025. {outro_dia}"));
}

/// O fuso do computador não importa: a diferença para o tempo universal é de quartos de hora, e a data anda junto.
#[test]
fn o_calendario_do_windows() {
    let agora = DoWindows.agora();
    assert!(agora > quando(2026, 1, 1, 0, 0), "o relógio deste computador está atrasado");
    for instante in [0, 951_782_400, 1_709_164_800, quando(2026, 12, 31, 20, 59), agora, 4_102_444_800] {
        let h = DoWindows.local(instante);
        let aqui = quando(h.ano.into(), h.mes.into(), h.dia.into(), h.hora.into(), h.minuto.into())
            + i64::from(h.segundo);
        // o que o fuso da banca tira sai da conta
        let fuso = aqui - 3 * 3600 - instante;
        assert!(fuso % 900 == 0 && fuso.abs() <= 14 * 3600, "{instante}: {h:?}, {fuso} s de fuso");
    }
}
