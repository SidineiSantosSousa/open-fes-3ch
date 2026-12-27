//! Vistas feitas à mão, uma por situação, com os textos mais compridos que o programa produz.

use nucleo::painel::*;
use nucleo::textos;

fn b(texto: &str, liga: bool) -> Botao {
    Botao { texto: texto.into(), liga }
}
fn d(texto: &str, cor: Cor) -> Dito {
    Dito { texto: texto.into(), cor }
}
fn m(sim: bool, liga: bool) -> Marca {
    Marca { sim, liga }
}
fn lista(itens: &[&str], escolhido: usize, liga: bool) -> Lista {
    Lista { itens: itens.iter().map(|x| x.to_string()).collect(), escolhido, liga }
}
fn campos<const N: usize>(textos: [&str; N], liga: bool) -> [Escrito; N] {
    textos.map(|texto| Escrito { texto: texto.into(), liga })
}

pub fn fechada() -> Vista {
    Vista {
        titulo: "Placa T2: bancada pelo PC".into(),
        parar: "Sem cabo: a parada é pelo botão da placa".into(),
        cor_do_parar: CorDoParar::Cinza,
        fase: d("Porta fechada", Cor::Clara),
        sobre: "Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.".into(),
        portas: lista(&["Nenhuma porta: ligue o adaptador", "COM3", "COM12"], 0, true),
        b_porta: b("Abrir a porta", true),
        t_chave: "Sem chave: dá para olhar e parar.".into(),
        b_chave: b("Escolher a chave...", true),
        b_comanda: b("Comandar por este PC", false),
        t_ensaio: "Digite os valores, ou copie os de um estudo.".into(),
        b_programa: b("Escolher programa...", true),
        campos: campos(["40", "250", "100", "60", "2,0", "2,0", "0,5", "0,5"], true),
        inclui: [m(true, true), m(false, true), m(false, true)],
        inicio: campos(["0,0"; 3], true),
        toque: m(false, true),
        t_sequencia: "Sem sequência: a corrente é ajustada à mão.".into(),
        b_sequencia: b("Abrir sequência...", true),
        b_testa: b("Testar", false),
        b_arma: b("Armar", false),
        b_inicia: b("Iniciar", false),
        b_reconhece: b("Reconhecer a falha", false),
        canais: std::array::from_fn(|_| VistaCanal { valor: "--".into(), ..Default::default() }),
        t_toque: "Por toque: cada botão contrai uma vez".into(),
        b_toque: ["Canal 1", "Canal 2", "Canal 3"].map(|x| BotaoToque {
            texto: x.into(),
            liga: false,
            mostra: true,
        }),
        b_todos: b("Todos", false),
        b_solta: b("Soltar", false),
        ..Default::default()
    }
}

fn no_comando() -> Vista {
    Vista {
        parar: "PARAR TUDO  (Esc)".into(),
        cor_do_parar: CorDoParar::Vermelho,
        portas: lista(&["Escolha a porta do adaptador", "COM3"], 1, false),
        b_porta: b("Fechar a porta", false),
        t_chave: "chave-da-placa-que-fica-na-bancada-do-fundo-2025-12.txt".into(),
        b_chave: b("Escolher a chave...", false),
        b_comanda: b("Largar o comando", true),
        t_numeros:
            "Entrada 12,0 V     PAR 5,10 V     SAI 4,65 V\nPulsos pulados: 65535     Mensagens recusadas: 65535"
                .into(),
        ..fechada()
    }
}

/// Parada, com uma sequência aberta e as confirmações marcadas.
pub fn pronta() -> Vista {
    Vista {
        fase: d("Parada, pronta para ordens", Cor::Verde),
        sobre: "Este PC está no comando. O teste de partida passou.".into(),
        t_ensaio: "Os valores são os da sequência.".into(),
        campos: campos(["40", "250", "100", "60", "2,0", "2,0", "0,5", "0,5"], false),
        t_sequencia: "128 passos, até 50,0 mA pedidos, 1200 s de espera: ENSAIO-DE-…RGA-FINAL.TXT".into(),
        b_sequencia: b("Tirar a sequência", true),
        vazias: m(true, true),
        b_testa: b("Testar", true),
        carga: m(true, true),
        garra: m(true, true),
        b_arma: b("Armar e rodar", true),
        // a mais comprida
        t_dica: "Falta o teste de partida. Marque que as três saídas estão vazias.".into(),
        ..no_comando()
    }
}

/// Parada, com campos em branco e um que não serve.
pub fn faltando() -> Vista {
    Vista {
        t_sequencia: fechada().t_sequencia,
        b_sequencia: b("Abrir sequência...", true),
        t_ensaio: fechada().t_ensaio,
        campos: campos(["40", "", "100", "60", "2,55", "", "0,5", "0,5"], true),
        pede: vec![Campo::Fase, Campo::Ligado, Campo::Repouso],
        vazias: m(false, true),
        carga: m(false, true),
        garra: m(false, true),
        b_testa: b("Testar", false),
        b_arma: b("Armar", false),
        t_dica: "Para armar, digite Fase e Repouso.".into(),
        ..pronta()
    }
}

pub fn testando() -> Vista {
    Vista {
        por_cima: true,
        fase: d("Teste de partida", Cor::Ambar),
        sobre: "Este PC está no comando.".into(),
        t_dica: "Aperte e solte o botão de parada da placa.".into(),
        ..no_comando()
    }
}

pub fn armada() -> Vista {
    Vista {
        por_cima: true,
        fase: d("Armada, corrente em zero", Cor::Ambar),
        sobre: "Este PC está no comando. Restam 5:00.".into(),
        t_ensaio: "Estender punho e dedos, guia de revisão".into(),
        b_programa: b("Escolher programa...", false),
        campos: campos(["40", "250", "100", "300", "2,0", "2,0", "0,5", "0,5"], false),
        inclui: [m(true, false); 3],
        inicio: campos(["0,0", "2,5", "12,5"], false),
        toque: m(true, false),
        b_sequencia: b("Abrir sequência...", false),
        b_inicia: b("Iniciar", true),
        ..no_comando()
    }
}

/// Com corrente, e a janela fora da frente.
pub fn sessao() -> Vista {
    let canal = |valor: &str, aviso, [pedida, agora, ponto]: [i32; 3], [menos, mais]: [bool; 2]| VistaCanal {
        valor: valor.into(),
        aviso,
        barra: Barra { pode: true, pedida: Some(pedida), agora: Some(agora), ponto: Some(ponto) },
        zera: true,
        menos,
        mais,
    };
    let toque = |texto: &str, liga| BotaoToque { texto: texto.into(), liga, mostra: true };
    Vista {
        nota: "Esc não vale agora: esta janela não está na frente. A sequência continua. Clique em PARAR TUDO ou use o botão da placa.".into(),
        fase: d("LIGADA, nenhum canal contraindo", Cor::Ambar),
        b_inicia: b("Iniciar", false),
        canais: [
            canal("12,5 mA", d("para subir, solte e pegue a barra de novo", Cor::Ambar), [1250, 1250, 2000], [true; 2]),
            canal("49,95 mA", d("no limite: baixe e pegue a barra de novo", Cor::Ambar), [4995, 3000, 4995], [true, false]),
            canal("0,0 mA", d("não dá para saber se há carga", Cor::Clara), [0, 0, 0], [false, true]),
        ],
        b_toque: [toque("Contraindo", true), toque("Canal 2: 255 s", false), toque("Canal 3: 255 s", true)],
        b_todos: b("Todos", true),
        b_solta: b("Soltar", true),
        ..armada()
    }
}

pub fn nao_confirmada() -> Vista {
    let mut v = Vista {
        nota: "Há uma escolha aberta por cima desta janela: para parar, use o botão da placa.".into(),
        parar: "NÃO CONFIRMADA: aperte agora o botão de parada da placa".into(),
        cor_do_parar: CorDoParar::Escuro,
        b_comanda: b("Largar o comando", false),
        b_todos: b("Todos", false),
        b_solta: b("Soltar", false),
        ..sessao()
    };
    for canal in &mut v.canais {
        canal.barra.pode = false;
        (canal.zera, canal.menos, canal.mais) = (false, false, false);
    }
    for toque in &mut v.b_toque {
        toque.liga = false;
    }
    v
}

pub fn falha() -> Vista {
    Vista {
        fase: d("FALHA", Cor::Vermelho),
        sobre: format!(
            "{}. {} {}",
            textos::QUEM[2],
            textos::motivo(29, 0, true),
            textos::o_que_fazer(29, true)
        ),
        b_reconhece: b("Reconhecer a falha", true),
        t_dica: "Esvazie as três saídas e clique em Reconhecer a falha.".into(),
        ..no_comando()
    }
}

/// O celular está no comando, e este PC espera a vez.
pub fn chamando() -> Vista {
    Vista {
        t_quem: "Pedindo o comando...".into(),
        b_comanda: b("Desistir", true),
        t_recusa: textos::recusa(5).into(),
        fase: d("Parada, pronta para ordens", Cor::Verde),
        sobre: "O celular está no comando.".into(),
        ..no_comando()
    }
}

pub fn defeito() -> Vista {
    let apagados = sessao().b_toque.map(|x| BotaoToque { liga: false, ..x });
    Vista {
        nota: String::new(),
        parar: "DEFEITO: aperte o botão de parada da placa".into(),
        cor_do_parar: CorDoParar::Escuro,
        fase: d("DEFEITO NESTE PROGRAMA", Cor::Vermelho),
        sobre:
            "Esta tela não vale mais. Aperte o botão de parada da placa, feche esta janela e abra de novo."
                .into(),
        t_numeros: String::new(),
        canais: Default::default(),
        b_toque: apagados,
        b_todos: b("Todos", false),
        b_solta: b("Soltar", false),
        b_comanda: b("Largar o comando", false),
        ..sessao()
    }
}

// ---- a placa T3 ----

fn movimento(nome: &str, dentro: bool, de: &str, quando: Dito) -> VistaMovimento {
    let sabe = !de.is_empty();
    VistaMovimento {
        mostra: true,
        nome: d(nome, if dentro { Cor::Tinta } else { Cor::Clara }),
        aprende: b("Aprender", true),
        prova: b("Provar", sabe),
        facil: b("Mais fácil", sabe),
        dificil: b("Mais difícil", sabe),
        de: de.into(),
        quando,
    }
}

/// do tamanho que um nome pode ter
const PERFIL: &str = "BANCADA DA OFICINA 10-12";
const VELHO: &str =
    "Aprendido em 12/12/2025. O sinal muda de um dia para o outro: aprenda de novo antes de usar.";

/// Parada, com três movimentos, e a pessoa dando nome a um perfil.
pub fn t3_nomeando() -> Vista {
    Vista {
        titulo: "Placa T3: bancada pelo PC".into(),
        leitor: Some(VistaLeitor {
            esforco: m(false, false),
            tempos: [false, true, false, false].map(|sim| m(sim, true)),
            recado: d("Crie ou escolha um perfil: é nele que fica o que a placa aprender.", Cor::Clara),
            perfis: lista(&["Escolha um perfil", PERFIL], 1, true),
            b_novo: b("Novo...", true),
            b_apaga: b("Apagar", true),
            nomeando: true,
            nome: Escrito { texto: PERFIL.into(), liga: true },
            b_guarda: b("Guardar", true),
            b_desiste: b("Desistir", true),
            movimentos: [
                movimento(
                    "Canal 1",
                    true,
                    "lê o canal 1, ponto 25 µV",
                    d("Aprendido hoje, 14:05", Cor::Clara),
                ),
                movimento("Canal 2", true, "", d("Ainda não aprendido: contrai só por toque.", Cor::Clara)),
                movimento("Canal 3", false, "lê o canal 3, ponto 2000 µV", d(VELHO, Cor::Ambar)),
            ],
            ..Default::default()
        }),
        ..pronta()
    }
}

/// Os mesmos três movimentos, com o perfil escolhido e a pergunta de apagar.
pub fn t3_tres() -> Vista {
    let mut v = t3_nomeando();
    if let Some(leitor) = &mut v.leitor {
        leitor.nomeando = false;
        leitor.b_apaga = b("Apagar mesmo?", true);
        leitor.recado = d(&textos::nao_aprendi(&[(1, 3), (2, 4), (3, 2)]), Cor::Tinta);
    }
    v
}

/// Aprendendo, com um programa de dois movimentos e a sessão ligada.
pub fn t3_lendo() -> Vista {
    let nomes = [("Pegar: 255 s", true), ("Vai contrair", true), ("", false)];
    Vista {
        titulo: "Placa T3: bancada pelo PC".into(),
        nota: "Esc não vale agora: esta janela não está na frente. A leitura continua. Clique em PARAR TUDO ou use o botão da placa.".into(),
        fase: d("LIGADA, lendo o músculo", Cor::Ambar),
        t_toque: "Pelo esforço: o botão espera a força. \"Todos\" e onde diz \"toque\" contraem na hora.".into(),
        b_toque: nomes.map(|(texto, mostra)| BotaoToque { texto: texto.into(), liga: mostra, mostra }),
        leitor: Some(VistaLeitor {
            esforco: m(true, true),
            tempos: [false, true, false, false].map(|sim| m(sim, false)),
            ordem: d("Faça força, esforço 3 de 3: 5 s", Cor::Verde),
            sinal: VistaSinal { nivel: Some(130.), ponto: Some(100.), teto: Some(200.) },
            t_sinal: "99 vezes o ponto".into(),
            recado: d(&textos::fim(2, false, 90, 50, 3, true), Cor::Tinta),
            perfis: lista(&["Escolha um perfil", PERFIL], 1, false),
            b_novo: b("Novo...", false),
            b_apaga: b("Apagar", false),
            nome: Escrito::default(),
            b_guarda: b("Guardar", false),
            b_desiste: b("Desistir", false),
            nomeando: false,
            movimentos: [
                movimento("Pegar", true, "lê o canal 1, ponto 5,1 µV", d(VELHO, Cor::Ambar)),
                movimento("Abrir", false, "lê o canal 3, ponto 2000 µV", d("Fora do ensaio.", Cor::Clara)),
                VistaMovimento::default(),
            ],
        }),
        ..sessao()
    }
}

pub fn da_t2() -> Vec<Vista> {
    vec![
        fechada(),
        chamando(),
        pronta(),
        faltando(),
        testando(),
        armada(),
        sessao(),
        nao_confirmada(),
        falha(),
        defeito(),
    ]
}

pub fn da_t3() -> Vec<Vista> {
    vec![t3_nomeando(), t3_tres(), t3_lendo()]
}

/// O registro com uma linha mais comprida que a janela.
pub const REGISTRO: [&str; 5] = [
    "14:05:12  Porta COM3 aberta. Confira se é a do cabo da J5.",
    "14:05:20  Este PC está no comando.",
    "14:06:02  Armar: 40 Hz, fase de 250 µs, 60 s, canais 1, 2, 3, por toque.",
    "14:06:11  A corrente parou de subir: esta janela saiu da frente.",
    "14:06:15  Programa: Pegar e soltar. No estudo: 40 Hz, 250 µs. Falta digitar: Subida (s) e Descida (s). O ligado firme é sem as rampas. O intervalo de 100 µs é o menor da placa; o estudo não o informa. Pelo PC o ensaio vai até 300 s. A corrente começa em zero.",
];
