//! O que a pessoa lê. Os números são os de firmware/t3/nucleo/falhas.h, que tem todos os da T2, e de protocolo/README.md; os testes conferem se falta algum.

use crate::ligacao::{CANCELADA, CONTRAIU, ESCALA, MUDO, NAO_RELAXOU, REDE, TEMPO};
use crate::numeros::fixo;
use crate::relogio::Calendario;

pub const FASE: [&str; 8] = [
    "Ligando",
    "Parada, pronta para ordens",
    "Teste de partida",
    "Armando",
    "Armada, corrente em zero",
    "COM PULSOS",
    "Terminando",
    "FALHA",
];
pub const QUEM: [&str; 3] = ["Ninguém no comando", "O celular está no comando", "Este PC está no comando"];

pub fn recusa(n: u8) -> &'static str {
    match n {
        1 => "A placa não tem chave gravada.",
        2 => "Segure o botão PAREAR da placa por 3 segundos, com uma haste de plástico.",
        3 => "A placa está com energia nas saídas. Aperte o botão de parada da placa e espere.",
        4 => "A memória da placa está com defeito. Não use.",
        5 => {
            "O celular está no comando, ou a janela de PAREAR foi aberta para ele. Feche o aplicativo do celular e, com esta tela esperando, segure PAREAR por 3 segundos."
        }
        _ => "A placa recusou.",
    }
}

/// Depois de "O canal 1" ou de "A saída".
pub const LIMITE: &str = "chegou ao limite de tensão. Para tentar subir de novo, baixe um pouco antes. Na barra, depois de baixar, solte e pegue a alça outra vez.";
/// O programa que a placa guardou não é o que saiu daqui.
pub const NAO_CONFERE: &str = "O programa não confere com o que está na placa. Arme de novo.";

/// Nada: a placa respondeu um número que este programa não conhece.
pub fn resultado(n: u8) -> Option<&'static str> {
    Some(match n {
        2 => "A placa não aceita isso agora.",
        3 => "Um valor está fora do que a placa aceita.",
        4 => "A placa está bloqueada por falha.",
        5 => "Falta o teste de partida.",
        6 => NAO_CONFERE,
        7 => "O botão de parada está apertado.",
        8 => "A fonte está fora de 10,5 a 13,5 V.",
        9 => "Espere: a placa está descarregando, ou acabou de receber uma parada.",
        // LIMITE, com quem chegou a ele
        10 => {
            "A saída chegou ao limite de tensão. Para tentar subir de novo, baixe um pouco antes. Na barra, depois de baixar, solte e pegue a alça outra vez."
        }
        11 => "Este canal está fora do ensaio.",
        12 => "A memória da placa está com defeito.",
        13 => "A mensagem chegou repetida e não valeu.",
        14 => {
            "A placa não entendeu a mensagem. O programa do PC e o da placa podem ser de versões diferentes."
        }
        15 => "A subida foi maior que 2 mA de uma vez.",
        16 => "A ordem chegou tarde e não valeu.",
        17 => "Um canal ainda contrai, descansa ou vai começar. Espere e clique de novo.",
        18 => "Por toque, a corrente só sobe durante a contração.",
        _ => return None,
    })
}

/// Por que a placa não aceitou uma ordem, curto o bastante para caber em cima dos botões. O registro tem a frase inteira. `campo`: num programa, o que ela não aceitou nele.
pub fn porque(n: u8, campo: u8) -> &'static str {
    match (n, campo) {
        (3, 1) => "A frequência vai de 1 a 100 Hz.",
        (3, 2) => "O intervalo vai de 80 a 200 µs.",
        (3, 3) => "A soma dos tempos vai de 1 a 300 s.",
        (3, 4) => "A placa não aceita essa duração.",
        (3, 5) => "Escolha ao menos um canal.",
        (3, 6) => "A fase vai de 120 a 500 µs.",
        (3, 7) => "Pulsos demais: baixe a frequência ou a fase.",
        (3, 8) => "Rampas até 10 s, e o começo até o Repouso.",
        (3, _) => "Um valor está fora do que ela aceita.",
        (6, _) => "O programa não confere. Arme de novo.",
        (9, _) => "Espere um pouco e tente de novo.",
        (13 | 16, _) => "A ordem não valeu. Tente de novo.",
        // estas já são curtas
        (2 | 4 | 7 | 8 | 12, _) => resultado(n).unwrap_or_default(),
        _ => "A placa não aceitou: veja o registro.",
    }
}

/// O campo do programa que a placa não aceitou.
pub fn campo(n: u8) -> &'static str {
    match n {
        1 => "frequência (1 a 100 Hz)",
        2 => "intervalo entre as fases (80 a 200 µs)",
        3 => "soma dos tempos (de 1 a 300 s)",
        4 => "duração do ensaio",
        5 => "nenhum canal incluído",
        6 => "duração da fase (120 a 500 µs)",
        7 => "os pulsos somam mais de 10% do tempo: baixe a frequência ou a fase",
        8 => "tempos: rampas até 10 s, e tudo tem de caber no ciclo",
        9 => "área",
        _ => "",
    }
}

/// Motivos em que desarmar pode não ter desligado os canais, ou em que o botão de parada não funciona. Antes de tudo saem os 12 V: a tela não pede para soltar o botão, nem para testar ou reconhecer.
pub fn so_sem_os_12v(motivo: u8) -> bool {
    matches!(motivo, 28 | 41..=44)
}

/// Por que a placa parou. {c} é "o canal 2", {C} é o mesmo no começo da frase, e {d} é "do canal 2".
fn motivo_cru(n: u8) -> Option<&'static str> {
    Some(match n {
        0 => "",
        1 => "Parada pedida pelo celular.",
        2 => "O tempo do ensaio terminou.",
        3 => "O botão de parada foi apertado.",
        4 => "A placa ficou sem ouvir o celular e parou sozinha.",
        5 => "A placa ficou 1 minuto armada sem iniciar e desarmou.",
        6 => "O teste de partida passou.",
        7 => "A placa não percebeu o botão de parada ser apertado e solto no teste.",
        8 => "Parada pedida por este PC.",
        9 => "A placa ficou sem ouvir este PC e parou sozinha.",
        20 => "A alimentação interna subiu demais.",
        21 | 22 => "A energia dos canais caiu: há sobrecarga.",
        23 => "{C} não ficou pronto.",
        24 => "{C} travou por proteção.",
        25 => "O programa da placa atrasou.",
        26 => "{C} não confirmou a corrente pedida.",
        27 => "Os pulsos saíram incompletos.",
        28 => "Os canais continuaram com energia depois de desligados.",
        29 => "O cristal do relógio parou ou não partiu.",
        41 => "Teste, passo 1: os canais já estavam com energia.",
        42 => "Teste, passo 2: a chave de energia ligou sem ordem.",
        43 => "Teste, passo 3: a proteção contra travamento não agiu.",
        44 => "Teste, passo 4: o botão de parada não cortou a energia.",
        45 => "Teste, passo 5: {c} não ficou pronto.",
        46 => "Teste, passo 5: {c} deu avisos errados.",
        47 => "Teste, passo 6: {c} não confirmou a corrente pedida.",
        48 => "Teste, passo 6: {c} não avisou saída aberta. Pode haver algo ligado na saída.",
        49 => "Teste, passo 7: {c} deu avisos errados.",
        50 => "Teste, passo 7: a proteção contra pulsos demais não agiu: {c}.",
        51 => "Teste, passo 8: a proteção contra pulso longo não agiu: {c}.",
        52 => "Teste, passo 8: a trava não segurou: {c}.",
        53 => "Teste, passo 8: {c} deu avisos errados.",
        54 => "Teste, passo 9: {c} não voltou depois da trava.",
        55 => "Teste, passo 7: o leitor do músculo {d} não abriu.",
        _ => return None,
    })
}

/// `canal` de 0 a 2; outro número: a placa não disse qual. `leitor`: é a placa que lê o músculo, e nela o 25 quer dizer mais uma coisa.
pub fn motivo(n: u8, canal: u8, leitor: bool) -> String {
    let frase = match motivo_cru(n) {
        _ if leitor && n == 25 => "O programa da placa atrasou ou ficou sem ler as tensões.",
        Some(frase) => frase,
        None => return format!("Motivo {n}, que este programa não conhece."),
    };
    let numero = canal.saturating_add(1);
    let (c, inicial, d) = match canal < 3 {
        true => (format!("o canal {numero}"), format!("O canal {numero}"), format!("do canal {numero}")),
        false => ("um canal".into(), "Um canal".into(), "de um canal".into()),
    };
    frase.replace("{c}", &c).replace("{C}", &inicial).replace("{d}", &d)
}

pub fn o_que_fazer(n: u8, leitor: bool) -> &'static str {
    match n {
        // sem leituras novas, ela pode continuar a ver a parada apertada
        25 if leitor => {
            "Aperte a parada e deixe apertada, espere 15 s, esvazie as saídas e reconheça a falha. Depois solte a parada e refaça o teste. Se repetir, ou se a parada aparecer apertada sem estar, tire os 12 V e não use a placa."
        }
        28 | 41..=43 => {
            "Aperte o botão de parada da placa e tire os 12 V. Desarmar pelo PC pode não desligar os canais."
        }
        44 => "Tire os 12 V. Não use a placa: o botão de parada não está funcionando.",
        7 => {
            "Se você apertou e soltou, tire os 12 V e não use a placa: o botão pode não estar funcionando. Se não deu tempo, refaça o teste."
        }
        48 => {
            "Aperte a parada e deixe apertada, espere 15 s, tire tudo das saídas e reconheça a falha. Depois solte a parada e refaça o teste."
        }
        29 => {
            "Aperte a parada e deixe apertada, espere 15 s, esvazie as saídas e reconheça a falha. Se a placa não aceitar, desligue e ligue. Depois solte a parada e refaça o teste. Se repetir, não use a placa."
        }
        20.. => {
            "Aperte a parada e deixe apertada, espere 15 s, esvazie as saídas e reconheça a falha. Depois solte a parada e refaça o teste. Se repetir, não use a placa."
        }
        _ => "",
    }
}

pub const MEXER_NA_CARGA: &str = "Para mexer na carga: aperte o botão de parada e deixe apertado, confira as três luzes ARMADO apagadas e TP3 abaixo de 0,3 V, e espere 15 s.";

// ---- placa T3: a leitura do músculo ----

/// Só no PC: os outros textos são os do aplicativo, onde há uma pessoa.
pub const GERADOR: &str = "Só com gerador de sinal. Nunca com uma pessoa ligada.";
pub const DICA: &str = "Faça só o movimento pedido, com o braço apoiado. A placa percebe esforço, não movimento, e pode ouvir o músculo vizinho.";
pub const NAO_SOUBE: &str =
    "Acabou, mas não soube o resultado: a resposta da placa se perdeu. Toque para tentar de novo.";
const INSISTE: &str = "Se preferir, use \"Mais fácil\", ou aprenda de novo.";
const APRENDA: &str = "Se preferir, aprenda de novo.";
const DIFERENTE: &str = "Bem diferente da última vez. Confira se os eletrodos estão no mesmo lugar.";

/// O que fazer agora, em letra grande, pela fase da LEITURA.
pub fn ordem(fase: u8, vez: u8, falta_ds: i32) -> String {
    let s = falta_ds.div_euclid(10) + i32::from(falta_ds.rem_euclid(10) > 0);
    match fase {
        2 => "Relaxe".into(),
        3 => format!("Faça força: {} s", s.max(1)),
        4 if s != 0 => format!("Relaxe: {s} s"),
        4 => "Relaxe até o sinal baixar".into(),
        5 => format!("Faça força, esforço {vez} de 3: {} s", s.max(1)),
        _ => "Espere".into(),
    }
}

/// No botão, que é estreito.
pub fn passo(fase: Option<u8>) -> &'static str {
    match fase {
        Some(2) => "Relaxe",
        Some(3) => "Faça força",
        _ => "Espere",
    }
}

/// O fim bom de uma escuta. Só conta: o próximo clique quem diz é a dica.
pub const PERCEBEU: &str = "Esforço percebido. Pode soltar a força.";

/// Como acabou uma janela de escuta. `seguidos`: quantas vezes o tempo acabou neste movimento, contando esta. `tenso`: em alguma delas o sinal passou do ponto sem uma força nova; com um ponto mais fácil o repouso sozinho começaria a contração.
pub fn fim(n: u8, prova: bool, pico: i32, ponto: i32, seguidos: usize, tenso: bool) -> String {
    let parar = " Pare tudo antes de mexer em eletrodo ou fio.";
    match n {
        CONTRAIU if prova => "Passou do ponto. Com a sessão ligada, isso começaria a contração.".into(),
        CONTRAIU => PERCEBEU.into(),
        TEMPO => {
            let passou = pico >= ponto;
            let como = match passou {
                true => "O sinal chegou ao ponto, mas não o bastante. Relaxe bem antes e, na hora da força, segure um pouco mais.".into(),
                false => format!("O sinal chegou a {}% do ponto. Toque para tentar de novo.", (100 * pico).div_euclid(ponto)),
            };
            let conselho = match seguidos {
                0..3 => String::new(),
                _ => format!(" {}", if tenso || passou { APRENDA } else { INSISTE }),
            };
            format!("O tempo acabou. {como}{conselho}")
        }
        NAO_RELAXOU => {
            "O músculo não relaxou a tempo. Apoie o braço, espere um pouco e toque de novo.".into()
        }
        REDE => format!("Interferência demais, ou eletrodo solto.{parar}"),
        ESCALA => format!(
            "O sinal passou do que a placa consegue ler. Pode ser fio balançando ou eletrodo mal colado.{parar}"
        ),
        MUDO => {
            "O leitor deste canal não respondeu. Continue por toque. Se repetir, não use a leitura.".into()
        }
        CANCELADA => String::new(),
        _ => format!("A placa acabou por um motivo que este programa não conhece ({n})."),
    }
}

pub fn aprendi(esforco: i32, repouso: i32, canal: usize, diferente: bool) -> String {
    let vezes = fixo(f64::from(esforco) / f64::from(repouso), 1);
    let resto = if diferente { format!(" {DIFERENTE}") } else { String::new() };
    format!("Aprendi. O esforço deu {vezes} vezes o repouso. Canal lido: {canal}.{resto}")
}

fn por_que_nao(qualidade: u8) -> &'static str {
    match qualidade {
        1 => "o ponto ficou fora do que a placa aceita",
        2 => "o esforço foi fraco ou curto demais",
        3 => "interferência demais, ou eletrodo solto",
        4 => "o sinal passou do que a placa consegue ler",
        5 => "o leitor não respondeu",
        _ => "sem resultado",
    }
}

/// `canais`: canal de 1 a 3 e a qualidade dele, na ordem. O porquê de cada um, com os iguais juntos, e o que fazer.
pub fn nao_aprendi(canais: &[(usize, u8)]) -> String {
    let mut juntos: Vec<(u8, Vec<String>)> = vec![];
    for (canal, qualidade) in canais {
        match juntos.iter_mut().find(|(q, _)| q == qualidade) {
            Some((_, cs)) => cs.push(canal.to_string()),
            None => juntos.push((*qualidade, vec![canal.to_string()])),
        }
    }
    let nomes = |cs: &[String]| match cs {
        [so] => format!("Canal {so}"),
        [comeco @ .., ultimo] => format!("Canais {} e {ultimo}", comeco.join(", ")),
        [] => String::new(),
    };
    let porques: Vec<String> =
        juntos.iter().map(|(q, cs)| format!("{}: {}.", nomes(cs), por_que_nao(*q))).collect();
    let algum = |quais: [u8; 2]| juntos.iter().any(|(q, _)| quais.contains(q));
    let faca = if algum([3, 4]) {
        "Pare tudo, confira os três eletrodos do canal e tente de novo."
    } else if algum([0, 5]) {
        "Siga por toque. Se repetir, não use a leitura."
    } else {
        "Apoie o braço e tente de novo. Se continuar assim, siga por toque: nem todo músculo dá sinal bastante."
    };
    format!("Não aprendi. {} {faca}", porques.join(" "))
}

/// De quando é o ponto guardado.
pub fn aprendido(quando: i64, calendario: &dyn Calendario) -> String {
    let (x, h) = (calendario.local(quando), calendario.local(calendario.agora()));
    if (x.ano, x.mes, x.dia) == (h.ano, h.mes, h.dia) {
        return format!("Aprendido hoje, {:02}:{:02}", x.hora, x.minuto);
    }
    let ano = if x.ano == h.ano { String::new() } else { format!("/{}", x.ano) };
    format!(
        "Aprendido em {:02}/{:02}{ano}. O sinal muda de um dia para o outro: aprenda de novo antes de usar.",
        x.dia, x.mes
    )
}
