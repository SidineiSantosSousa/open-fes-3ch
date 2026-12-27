//! O que cabe, e o que fica no lugar.

use crate::amostras::{self, REGISTRO};
use crate::painel_mesa::Mesa;
use crate::tela::{ALTA, Bancada, Quadro, Tela, nome};
use gpui_kit::test::ElementSnapshot;
use gpui_kit::{
    Bounds, DevicePixels, ElementId, Font, FontWeight, Pixels, Role, ScaledPixels, Size, TextRun, black,
    font, point, px, size,
};
use janela::janela::{LARGA, TAMANHO};
use janela::sistema::{crescida, encostada};
use janela::tema;
use nucleo::painel::{Campo, Dialogo, Escrito, Gesto, Vista, VistaLeitor};
use nucleo::textos;
use std::collections::BTreeMap;

fn quadro(vista: Vista, alto: f32) -> Tela<Quadro> {
    let registro = REGISTRO.map(String::from).to_vec();
    Tela::abre(Quadro { vista, registro, gestos: vec![] }, size(px(1040.), px(alto)))
}

fn lugares(t: &mut Tela<Quadro>) -> BTreeMap<String, Bounds<Pixels>> {
    let de_dentro = |e: &ElementSnapshot| e.path().last().is_none_or(|x| x.to_string() != nome(e));
    t.tudo().iter().filter(|e| !de_dentro(e)).map(|e| (nome(e), e.bounds())).collect()
}

/// Nenhum texto comprido, botão que some ou caixa que se apaga tira o resto do lugar.
#[test]
fn nada_muda_de_lugar() {
    for (vistas, largura) in
        [(amostras::da_t2(), ALTA.width), (amostras::da_t3(), ALTA.width), (amostras::da_t3(), LARGA)]
    {
        let mut t = quadro(Vista::default(), ALTA.height.into());
        t.muda_de_tamanho(size(largura, ALTA.height));
        let mut antes = BTreeMap::new();
        for vista in vistas {
            let situacao = vista.fase.texto.clone();
            t.mostra(vista);
            let mut andou = vec![];
            for (nome, onde) in lugares(&mut t) {
                let primeiro = *antes.entry(nome.clone()).or_insert(onde);
                if onde != primeiro {
                    andou.push((primeiro.top(), nome, primeiro, onde));
                }
            }
            andou.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("lugares são números"));
            assert!(andou.is_empty(), "mudou de lugar em {situacao:?}: {:#?}", &andou[..andou.len().min(6)]);
        }
    }
}

/// Numa janela larga a caixa da T3 fica ao lado, da altura das outras, e nenhum lugar perde largura. Estreitando a janela, ela volta para baixo.
#[test]
fn numa_janela_larga_a_caixa_da_t3_fica_ao_lado() {
    let mut t = quadro(amostras::t3_lendo(), ALTA.height.into());
    let estreita = lugares(&mut t);
    t.muda_de_tamanho(size(LARGA, ALTA.height));
    let larga = lugares(&mut t);
    assert!(larga["musculo"].left() > larga["corrente"].right() && larga["musculo"].right() < LARGA);
    assert_eq!(larga["musculo"].top(), larga["ordens"].top());
    assert_eq!(larga["musculo"].bottom(), larga["corrente"].bottom());
    for (nome, antes) in &estreita {
        let mudou = larga[nome].size.width - antes.size.width;
        assert!(mudou >= px(0.), "{nome}: {mudou}");
        if ["ligacao", "ensaio", "ordens", "corrente", "musculo"].contains(&nome.as_str()) {
            assert!(mudou <= px(1.), "{nome}: {mudou}");
        }
    }
    t.muda_de_tamanho(size(LARGA - px(1.), ALTA.height));
    let volta = lugares(&mut t);
    assert!(volta["musculo"].top() > volta["corrente"].bottom());
    t.muda_de_tamanho(ALTA);
    assert_eq!(lugares(&mut t), estreita);
}

/// O pedaço que anda da barra de rolagem do registro. Numa janela desta altura ele não cabe inteiro.
fn rolagem(t: &mut Tela<Quadro>) -> Bounds<ScaledPixels> {
    let caixa = t.acha("registro").bounds();
    t.na(|window, _| {
        let caixa = caixa.scale(window.scale_factor());
        let mut quadros = window.painted_quads();
        quadros.retain(|q| q.bounds != caixa && q.bounds.is_contained_within(&caixa));
        quadros.last().expect("a barra de rolagem").bounds
    })
}
const BAIXA: Size<Pixels> = size(px(1040.), px(785.));

/// A janela que muda de tamanho continua mostrando a última linha do registro.
#[test]
fn o_registro_continua_no_fim() {
    let mut t = quadro(amostras::pronta(), BAIXA.height.into());
    let no_fim = rolagem(&mut t);
    for outra in [ALTA, size(LARGA, BAIXA.height), size(LARGA, ALTA.height)] {
        t.muda_de_tamanho(outra);
        t.muda_de_tamanho(BAIXA);
        assert_eq!(rolagem(&mut t), no_fim, "{outra:?}");
    }
}

/// Com um pedaço marcado lá em cima para copiar, a linha nova aparece, e ele continua marcado.
#[test]
fn a_linha_nova_aparece_com_um_pedaco_marcado() {
    let mut t = quadro(amostras::pronta(), BAIXA.height.into());
    let no_fim = rolagem(&mut t);
    t.roda("registro", 1000.);
    assert!(rolagem(&mut t).bottom() < no_fim.bottom());
    let canto = t.acha("registro").bounds().origin;
    t.desce(canto + point(px(14.), px(18.)));
    t.anda_o_mouse(canto + point(px(200.), px(18.)));
    t.sobe(canto + point(px(200.), px(18.)));
    let copia = |t: &mut Tela<Quadro>| {
        t.tecla("ctrl-c");
        t.cx.read_from_clipboard().and_then(|x| x.text())
    };
    let marcado = copia(&mut t).expect("um pedaço marcado");
    assert!(REGISTRO[0].contains(&marcado), "{marcado:?}");

    t.quem.borrow_mut().registro.push("14:06:20  Este PC está no comando.".into());
    t.mostra(amostras::pronta());
    assert_eq!(rolagem(&mut t).bottom(), no_fim.bottom());
    assert_eq!(copia(&mut t), Some(marcado));
}

/// Embaixo, a caixa da T3 não tira nada do lugar, e tem a largura da de cima.
#[test]
fn a_caixa_da_t3_nao_mexe_no_resto() {
    let mut t = quadro(amostras::pronta(), ALTA.height.into());
    let antes = lugares(&mut t);
    t.mostra(amostras::t3_nomeando());
    let agora = lugares(&mut t);
    // o meio cresce, e o registro fica com o que sobra
    for (nome, onde) in antes.iter().filter(|x| !matches!(x.0.as_str(), "meio" | "registro")) {
        assert_eq!(agora[nome], *onde, "{nome}");
    }
    assert_eq!(agora["musculo"].size.width, agora["corrente"].size.width);
    assert_eq!(agora["musculo"].left(), agora["corrente"].left());
}

/// Em quantas linhas este texto se escreve nesta largura.
fn linhas(t: &mut Tela<Quadro>, texto: &str, largura: Pixels, tamanho: f32, peso: FontWeight) -> usize {
    let pedaco = TextRun {
        len: texto.len(),
        font: Font { weight: peso, ..font(tema::LETRA) },
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    t.na(|window, _| {
        let texto = texto.to_string().into();
        let escritas = window.text_system().shape_text(texto, px(tamanho), &[pedaco], Some(largura), None);
        escritas.expect("o texto se escreve").iter().map(|l| l.wrap_boundaries().len() + 1).sum()
    })
}

#[track_caller]
fn cabe(
    t: &mut Tela<Quadro>,
    id: impl Into<ElementId>,
    tamanho: f32,
    peso: FontWeight,
    em: usize,
    textos: &[String],
) {
    let id = id.into();
    let largura = t.acha(id.clone()).bounds().size.width;
    for texto in textos {
        let n = linhas(t, texto, largura, tamanho, peso);
        assert!(n <= em, "{id}: {n} linhas, e só cabem {em}\n{texto}");
    }
}

const NORMAL: FontWeight = FontWeight::NORMAL;

/// Os lugares de texto, com tudo o que o programa sabe escrever neles.
#[test]
fn todo_texto_cabe_no_lugar_dele() {
    let mut t = quadro(amostras::t3_tres(), ALTA.height.into());

    let mut sobre = vec![
        "Não dá para saber se há energia nas saídas. Confira a porta, o cabo e os 12 V.".to_string(),
        "A chave escolhida não é a da placa que está neste cabo. O celular está no comando. PARAR TUDO vale para ela.".into(),
        "Esta tela não vale mais. Aperte o botão de parada da placa, feche esta janela e abra de novo.".into(),
    ];
    for quem in textos::QUEM {
        for n in 0..=60 {
            for canal in [2, 9] {
                sobre.push(format!(
                    "{quem}. {} {}",
                    textos::motivo(n, canal, true),
                    textos::o_que_fazer(n, true)
                ));
            }
        }
    }
    cabe(&mut t, "sobre", 14., NORMAL, 2, &sobre);
    cabe(
        &mut t,
        "recusa",
        13.,
        NORMAL,
        3,
        &std::array::from_fn::<_, 7, _>(|n| textos::recusa(n as u8).into()),
    );

    let mut recados = vec![textos::NAO_SOUBE.to_string()];
    for n in 0..=8 {
        for (pico, tenso) in [(30, false), (30, true), (90, false)] {
            recados.push(textos::fim(n, false, pico, 50, 3, tenso));
            recados.push(textos::fim(n, true, pico, 50, 3, tenso));
        }
    }
    recados.push(textos::aprendi(9999, 1, 3, true));
    for [a, b, c] in (0..216).map(|n| [n / 36, n / 6 % 6, n % 6]) {
        recados.push(textos::nao_aprendi(&[(1, a), (2, b), (3, c)]));
        recados.push(textos::nao_aprendi(&[(1, a), (3, b)]));
    }
    recados.push("Clique em \"Aprender\" no movimento. Nada contrai enquanto a placa aprende. \"Provar\" mostra se o esforço passa do ponto, também sem contrair.".into());
    recados.push("Nada aprendido neste perfil para este ensaio: os botões contraem por toque. Para aprender, pare e arme de novo.".into());
    cabe(&mut t, "recado", 13., NORMAL, 3, &recados);
    cabe(&mut t, "dica", 13., NORMAL, 2, &[textos::DICA.into()]);
    cabe(&mut t, "gerador", 13., FontWeight::SEMIBOLD, 1, &[textos::GERADOR.into()]);
    let ordens: Vec<String> =
        (0..=5).flat_map(|fase| [0, 199].map(|ds| textos::ordem(fase, 3, ds))).collect();
    cabe(&mut t, "ordem", 24., FontWeight::BOLD, 1, &ordens);
    let sinal = ["999% do ponto", "99 vezes o ponto", "6553,4 µV"].map(String::from);
    cabe(&mut t, "t-sinal", 13., NORMAL, 1, &sinal);

    let notas = [amostras::sessao(), amostras::nao_confirmada(), amostras::t3_lendo()].map(|v| v.nota);
    cabe(&mut t, "nota", 14., FontWeight::SEMIBOLD, 1, &notas);
    let fases = textos::FASE.map(String::from).to_vec();
    cabe(&mut t, "fase", 28., FontWeight::BOLD, 1, &fases);
    cabe(&mut t, "fase", 28., FontWeight::BOLD, 1, &["Estado 255, que este programa não conhece".into()]);

    // as mais compridas de cada tipo. O miolo confere que nenhuma tem mais letras
    let mut dicas: Vec<String> = [
        "Falta o teste de partida. Marque que as três saídas estão vazias.",
        "Falta o teste de partida. Se não deu tempo, marque as saídas vazias.",
        "Na janela \"Placa simulada\", marque os resistores dos canais 1, 2 e 3.",
        "Na janela \"Placa simulada\", agora desmarque o botão de parada.",
        "Na janela \"Placa simulada\", desmarque os resistores para testar.",
        "Para armar, corrija Frequência: tem de ser um número inteiro.",
        "Para armar, digite Fase, Duração, Repouso e o começo do canal 1.",
        "Para armar, corrija o começo do canal 3: não pode ser negativo.",
        "Canal 1: carga solta. Aperte a parada e espere 15 s para mexer nela.",
        "Clique em Iniciar. Para usar o esforço, clique antes em Aprender.",
        "Com a carga no lugar, marque as duas caixas ao lado de Armar.",
        "Agora clique em \"Extensão dos dedos e polegar\", embaixo das barras.",
        "Espere 255 s. Depois, clique em \"Extensão dos dedos e polegar\".",
        "O botão de parada está apertado. Espere 15 s para mexer na carga.",
        "Teste, passo 9 de 9. Os passos 5 a 9 se repetem em cada canal.",
        "Esvazie as três saídas e clique em Reconhecer a falha.",
    ]
    .map(String::from)
    .to_vec();
    for (resultado, campo) in (0..20).flat_map(|r| (0..10).map(move |c| (r, c))) {
        dicas.push(format!("Falta o teste de partida. {}", textos::porque(resultado, campo)));
    }
    cabe(&mut t, "t-dica", 13., FontWeight::SEMIBOLD, 1, &dicas);

    for v in amostras::da_t2().into_iter().chain(amostras::da_t3()) {
        cabe(&mut t, "t-chave", 13., NORMAL, 2, &[v.t_chave]);
        cabe(&mut t, "t-quem", 13., NORMAL, 1, &[v.t_quem]);
        cabe(&mut t, "t-ensaio", 13., NORMAL, 2, &[v.t_ensaio]);
        cabe(&mut t, "t-sequencia", 13., NORMAL, 3, &[v.t_sequencia]);
        cabe(&mut t, "t-dica", 13., FontWeight::SEMIBOLD, 1, &[v.t_dica]);
        cabe(&mut t, "t-toque", 13., NORMAL, 1, &[v.t_toque]);
        cabe(&mut t, "numeros", 13., NORMAL, 2, &[v.t_numeros]);
        for (i, canal) in v.canais.into_iter().enumerate() {
            cabe(&mut t, ("aviso", i + 1), 13., NORMAL, 1, &[canal.aviso.texto]);
            cabe(&mut t, ("valor", i + 1), 20., FontWeight::BOLD, 1, &[canal.valor]);
        }
        for (i, movimento) in v.leitor.into_iter().flat_map(|x| x.movimentos).enumerate() {
            cabe(&mut t, ("de", i), 12., NORMAL, 1, &[movimento.de]);
            cabe(&mut t, ("quando", i), 13., NORMAL, 1, &[movimento.quando.texto]);
        }
    }
}

/// O que está escrito em cada botão cabe nele, com uma folga dos dois lados.
#[test]
fn o_nome_de_cada_botao_cabe_nele() {
    let mut t = quadro(Vista::default(), ALTA.height.into());
    for vista in amostras::da_t2().into_iter().chain(amostras::da_t3()) {
        t.mostra(vista);
        for e in t.tudo().into_iter().filter(|e| e.role() == Some(Role::Button)) {
            let dito = e.label().unwrap_or_default().to_string();
            // estes três dizem só "Zerar", "−" e "+"
            if dito.contains(" o canal ") {
                continue;
            }
            // e nos de um movimento o nome dele não está escrito
            let do_movimento = e.path().contains(&"musculo".into());
            let nome = dito.split(": ").next().filter(|_| do_movimento).unwrap_or(&dito);
            let (tamanho, peso) = if nome == t.quem.borrow().vista.parar {
                (24., FontWeight::BOLD)
            } else {
                (14., FontWeight::SEMIBOLD)
            };
            let livre = e.bounds().size.width - px(16.);
            assert_eq!(linhas(&mut t, nome, livre, tamanho, peso), 1, "{nome}, em {livre}");
        }
        let v = t.quem.borrow().vista.clone();
        let listas =
            [Some(("portas", v.portas)), v.leitor.filter(|x| !x.nomeando).map(|x| ("perfis", x.perfis))];
        for (id, lista) in listas.into_iter().flatten() {
            let livre = t.acha(id).bounds().size.width - px(36.);
            for item in lista.itens {
                assert_eq!(linhas(&mut t, &item, livre, 14., NORMAL), 1, "{item}");
            }
        }
    }
}

/// O campo do começo de cada canal é estreito, e o número inteiro cabe nele: com o cursor no fim, ele não anda para o lado.
#[test]
fn o_comeco_do_canal_cabe_no_campo() {
    let mut vista = amostras::fechada();
    vista.inicio = ["0,5", "10,5", "120"].map(|texto| Escrito { texto: texto.into(), liga: true });
    let mut t = quadro(vista.clone(), ALTA.height.into());
    t.desenha();
    for (i, Escrito { texto, .. }) in vista.inicio.into_iter().enumerate() {
        let id = ("campo", Campo::Inicio(i + 1).lugar());
        t.clica(id);
        let campo = t.acha(id).bounds();
        let [comeco, fim] = ["home", "end"].map(|tecla| {
            t.tecla(tecla);
            t.desenha();
            t.na(|window, _| {
                let escala = window.scale_factor();
                let (campo, fino) = (campo.scale(escala), px(1.).scale(escala));
                let mut cursor = window.painted_quads();
                cursor.retain(|q| q.bounds.size.width == fino && campo.contains(&q.bounds.center()));
                cursor.first().expect("o cursor está no campo").bounds.left().as_f32() / escala
            })
        });
        let largura =
            t.na(|window, _| tema::linha(texto.clone(), tema::TAMANHO, false, tema::TINTA, window).width);
        assert!((fim - comeco - f32::from(largura)).abs() < 1., "{texto}: de {comeco} a {fim}, {largura}");
    }
}

/// Em qualquer altura a parada, o que está acontecendo e o registro ficam inteiros na tela, sem se cobrir.
#[test]
fn numa_tela_baixa_so_o_meio_rola() {
    let mut t = quadro(amostras::t3_lendo(), 922.);
    for alto in [520., 611., 670., 785., 922., 1080., 1500.] {
        t.muda_de_tamanho(size(px(1040.), px(alto)));
        let onde = lugares(&mut t);
        let pilha = ["parar", "nota", "fase", "sobre", "meio", "registro"].map(|nome| onde[nome]);
        assert_eq!(pilha[0].size.height, px(64.));
        for par in pilha.windows(2) {
            assert!(par[0].bottom() <= par[1].top(), "{alto}: {par:?}");
        }
        assert!(pilha[4].size.height >= px(120.), "{alto}");
        assert!(pilha[5].size.height >= px(70.) && pilha[5].bottom() <= px(alto), "{alto}: {:?}", pilha[5]);
        let direita = onde.values().map(|x| x.right()).max();
        assert!(direita <= Some(px(1040.)), "{direita:?}");
    }
}

/// Numa tela de notebook cabem juntos o botão de contrair, o aviso do gerador, a ordem e o recado.
#[test]
fn no_notebook_ve_se_o_botao_e_a_ordem_juntos() {
    let mut t = quadro(amostras::t3_lendo(), 670.);
    let onde = lugares(&mut t);
    let alto = onde["recado"].bottom() - onde["toque-0"].top();
    assert!(alto <= onde["meio"].size.height, "{alto} em {}", onde["meio"].size.height);
}

/// A roda em cima de uma lista fechada, ou de um campo, rola a página e não troca nada.
#[test]
fn a_roda_so_rola_a_pagina() {
    let mut vista = amostras::t3_nomeando();
    vista.leitor.iter_mut().for_each(|leitor: &mut VistaLeitor| leitor.nomeando = false);
    let mut t = quadro(vista, 670.);
    let alto = |t: &mut Tela<Quadro>| t.acha("ligacao").bounds().top();
    t.gestos();
    for id in [ElementId::from("portas"), ("campo", 0usize).into(), "abre".into(), ("barra", 1usize).into()] {
        let antes = alto(&mut t);
        for _ in 0..4 {
            t.roda(id.clone(), -5.);
        }
        assert_eq!(antes - alto(&mut t), px(20.), "{id}");
        t.roda(id, 20.);
        assert_eq!(alto(&mut t), antes);
    }
    t.roda("portas", -5000.);
    let (perfis, meio) = (t.acha("perfis").bounds(), t.acha("meio").bounds());
    assert!(perfis.bottom() <= meio.bottom() && perfis.top() >= meio.top(), "rolando, chega-se ao fim");
    t.roda("perfis", 10.);
    assert_eq!(t.acha("perfis").bounds().top(), perfis.top() + px(10.));
    assert_eq!(t.gestos(), []);
}

/// Um botão cortado na borda vale no pedaço que aparece, e a página não anda embaixo do dedo.
#[test]
fn o_botao_cortado_na_borda_vale() {
    let mut t = quadro(amostras::pronta(), 611.);
    let borda = t.acha("meio").bounds().bottom();
    let falta = borda - px(6.) - t.acha("sequencia").bounds().top();
    t.roda("ligacao", falta.into());
    let botao = t.acha("sequencia").bounds();
    assert_eq!(borda - botao.top(), px(6.));
    t.gestos();
    let onde = point(botao.center().x, borda - px(3.));
    t.desce(onde);
    t.sobe(onde);
    assert_eq!(t.gestos(), [Gesto::Pede(Dialogo::Sequencia)]);
    t.desenha();
    assert_eq!(t.acha("sequencia").bounds(), botao);
}

/// Passam os quadros em que uma caixa nova se desenha. Quanto a janela pediu para crescer desde a última pergunta.
fn cresceu(b: &mut Bancada) -> Vec<[i32; 2]> {
    for _ in 0..3 {
        b.na(|window, cx| window.simulate_next_frame(cx));
        b.desenha();
    }
    b.win.cresceu.take()
}

/// A T3 se reconhece ao abrir a porta: a caixa entra, e a janela cresce uma vez só. Primeiro para o lado; se a tela não deixa, para baixo.
#[test]
fn com_a_t3_a_janela_cresce_uma_vez() {
    for cabe in [true, false] {
        let mut b = Bancada::com(Mesa::nova(true), TAMANHO);
        cresceu(&mut b);
        let abre = |b: &mut Bancada| {
            b.clica("abre");
            b.espera(2., |v| v.leitor.is_some());
            b.win.cresceu.take()
        };
        b.quem.borrow_mut().p.faz(Gesto::ListaPortas);
        b.quem.borrow_mut().p.faz(Gesto::EscolhePorta(2));
        b.volta();
        assert!(!b.tem("musculo"));
        let escala = b.na(|window, _| window.scale_factor());
        assert_eq!(abre(&mut b), [[(f32::from(LARGA - TAMANHO.width) * escala) as i32, 0]]);
        if cabe {
            b.muda_de_tamanho(size(LARGA, TAMANHO.height));
        }
        assert!(b.tem("musculo"));
        let baixo: i32 = cresceu(&mut b).iter().map(|[lado, baixo]| lado * 10_000 + baixo).sum();
        assert!(
            if cabe { (0..30).contains(&baixo) } else { (300..3000).contains(&baixo) },
            "{cabe}: {baixo}"
        );
        assert_eq!(b.v().titulo, "Placa T3: bancada pelo PC");

        b.clica("abre");
        b.volta();
        assert!(!b.tem("musculo"));
        assert!(abre(&mut b).is_empty() && cresceu(&mut b).is_empty());
    }
}

/// Para o lado, só se a largura toda couber na tela. Para baixo, até onde der.
#[test]
fn a_janela_cresce_ate_onde_a_tela_deixa() {
    let em = |x: i32, y: i32, largura: i32, altura: i32| {
        Bounds::new(point(x, y), size(largura, altura)).map(DevicePixels)
    };
    let falta = |lado: i32, baixo: i32| size(lado, baixo).map(DevicePixels);
    // 2560 x 1440 a 125%: cabe ao lado, e a janela anda para a esquerda
    let (tela, janela) = (em(0, 0, 2560, 1380), em(621, 97, 1318, 1189));
    let ao_lado = crescida(janela, falta(753, 0), tela);
    assert_eq!(ao_lado, em(489, 97, 2071, 1189));
    assert_eq!(crescida(ao_lado, falta(0, 6), tela), em(489, 97, 2071, 1195));
    assert_eq!(crescida(ao_lado, falta(0, 0), tela), ao_lado);
    // com lugar à direita, ela fica onde está
    assert_eq!(crescida(em(10, 97, 1318, 1189), falta(753, 0), tela), em(10, 97, 2071, 1189));
    // 1366 x 768 a 100% e 1920 x 1080 a 125%: não cabe ao lado, e a janela vai de alto a baixo
    for (tela, janela, lado) in [
        (em(0, 0, 1366, 728), em(155, 5, 1056, 719), 602),
        (em(0, 0, 1920, 1020), em(301, 10, 1318, 1000), 753),
    ] {
        assert_eq!(crescida(janela, falta(lado, 0), tela), janela);
        let alta = crescida(janela, falta(0, 900), tela);
        assert_eq!(
            alta,
            Bounds {
                origin: point(janela.origin.x, tela.origin.y),
                size: size(janela.size.width, tela.size.height)
            }
        );
    }
    // noutra tela, à esquerda da principal
    let (tela, janela) = (em(-2560, 40, 2560, 1400), em(-1300, 100, 1318, 1189));
    assert_eq!(crescida(janela, falta(753, 400), tela), em(-2071, 40, 2071, 1400));
}

/// A janela da placa simulada fica ao lado da principal, na tela em que a principal está. Sem lugar ao lado, em cima do canto de baixo, longe do PARAR TUDO.
#[test]
fn a_pequena_encosta_na_principal() {
    let em = |x: i32, y: i32, largura: i32, altura: i32| {
        Bounds::new(point(x, y), size(largura, altura)).map(DevicePixels)
    };
    let pequena = size(354, 330).map(DevicePixels);
    // 2560 x 1440 a 125%, e outra tela em pé à direita dela
    let (tela, em_pe) = (em(0, 0, 2560, 1380), em(2560, 0, 1080, 1872));
    for (dona, livre, deve) in [
        (em(621, 97, 1318, 1189), tela, (1939, 956)),
        // a T3 cresceu até a borda direita
        (em(489, 97, 2071, 1189), tela, (135, 956)),
        // não cabe de nenhum lado
        (em(200, 97, 2071, 1189), tela, (1917, 956)),
        // maximizada, a borda dela passa da tela
        (em(-8, -8, 2576, 1396), tela, (2206, 1050)),
        (em(2552, -8, 1096, 1888), em_pe, (3286, 1542)),
        (em(2600, 100, 1040, 1100), em_pe, (3286, 870)),
        // com parte para fora da tela
        (em(2300, 900, 1318, 1189), tela, (1946, 1050)),
        (em(-1000, 300, 1318, 1189), tela, (318, 1050)),
    ] {
        let canto = encostada(dona, pequena, livre);
        assert_eq!((canto.x.0, canto.y.0), deve, "{dona:?}");
    }
    // numa tela menor que ela, o começo aparece
    assert_eq!(encostada(tela, pequena, em(0, 0, 300, 200)), point(0, 0).map(DevicePixels));
}

/// Com a T2 a janela não muda de tamanho nem de título. No que ela abre, só os poucos pontos que a escala da tela pede, e então tudo aparece sem rolar.
#[test]
fn com_a_t2_a_janela_nao_cresce() {
    let mut b = Bancada::com(Mesa::testada(false), TAMANHO);
    let falta: i32 = cresceu(&mut b).iter().map(|[lado, baixo]| lado * 10_000 + baixo).sum();
    assert!((0..30).contains(&falta), "{falta}");
    let escala = b.na(|window, _| window.scale_factor());
    b.muda_de_tamanho(TAMANHO + size(px(0.), px(falta as f32 / escala)));
    let antes = b.acha("ligacao").bounds();
    b.roda("ligacao", -100.);
    assert_eq!(b.acha("ligacao").bounds(), antes);
    b.anda(1.);
    assert!(cresceu(&mut b).is_empty());
    assert!(!b.tem("musculo"));
}
