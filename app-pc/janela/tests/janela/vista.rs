//! A janela mostra tudo o que a `Vista` diz, cada coisa no lugar dela, e cada controle manda o gesto dele.

use crate::amostras;
use crate::tela::{ALTA, Quadro, Tela, nome};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Hsla, Rgba, Role};
use janela::tema;
use nucleo::painel::*;
use nucleo::perfis::JANELAS;

fn todas() -> Vec<Vista> {
    amostras::da_t2().into_iter().chain(amostras::da_t3()).collect()
}

fn textos(v: &Vista) -> Vec<(ElementId, &str)> {
    let mut t: Vec<(ElementId, &str)> = vec![
        ("nota".into(), &v.nota),
        ("fase".into(), &v.fase.texto),
        ("sobre".into(), &v.sobre),
        ("t-chave".into(), &v.t_chave),
        ("t-quem".into(), &v.t_quem),
        ("recusa".into(), &v.t_recusa),
        ("t-ensaio".into(), &v.t_ensaio),
        ("t-sequencia".into(), &v.t_sequencia),
        ("t-dica".into(), &v.t_dica),
        ("t-toque".into(), &v.t_toque),
        ("numeros".into(), &v.t_numeros),
    ];
    for (i, canal) in v.canais.iter().enumerate() {
        t.push((("aviso", i + 1).into(), &canal.aviso.texto));
        t.push((("valor", i + 1).into(), &canal.valor));
    }
    for escrito in v.campos.iter().chain(&v.inicio).enumerate() {
        t.push((("campo", escrito.0).into(), &escrito.1.texto));
    }
    if let Some(leitor) = &v.leitor {
        t.extend([
            ("ordem".into(), leitor.ordem.texto.as_str()),
            ("t-sinal".into(), &leitor.t_sinal),
            ("recado".into(), &leitor.recado.texto),
        ]);
        if leitor.nomeando {
            t.push(("nome".into(), &leitor.nome.texto));
        }
        for (i, movimento) in leitor.movimentos.iter().enumerate().filter(|x| x.1.mostra) {
            t.push((("movimento", i).into(), &movimento.nome.texto));
            t.push((("de", i).into(), &movimento.de));
            t.push((("quando", i).into(), &movimento.quando.texto));
        }
    }
    t
}

/// Os botões que aparecem: o nome que o leitor de tela diz, se está aceso e o que faz.
fn botoes(v: &Vista) -> Vec<(ElementId, Botao, Gesto)> {
    let b = |id: &'static str, b: &Botao, gesto| (ElementId::from(id), b.clone(), gesto);
    let mut t = vec![
        b("parar", &Botao { texto: v.parar.clone(), liga: true }, Gesto::Parar),
        b("abre", &v.b_porta, Gesto::AbreOuFecha),
        b("chave", &v.b_chave, Gesto::Pede(Dialogo::Chave)),
        b("comanda", &v.b_comanda, Gesto::Comanda),
        b("programa", &v.b_programa, Gesto::Pede(Dialogo::Programas)),
        b("sequencia", &v.b_sequencia, Gesto::Pede(Dialogo::Sequencia)),
        b("testa", &v.b_testa, Gesto::Testa),
        b("arma", &v.b_arma, Gesto::Arma),
        b("reconhece", &v.b_reconhece, Gesto::Reconhece),
        b("inicia", &v.b_inicia, Gesto::Inicia),
        b("todos", &v.b_todos, Gesto::Contrai(Toque::Todos)),
        b("solta", &v.b_solta, Gesto::Contrai(Toque::Soltar)),
    ];
    let mut poe = |id: ElementId, texto: String, liga, gesto| t.push((id, Botao { texto, liga }, gesto));
    for (i, canal) in v.canais.iter().enumerate() {
        let c = i + 1;
        poe(("zera", c).into(), format!("Zerar o canal {c}"), canal.zera, Gesto::Corrente(c, Ajuste::Zerar));
        poe(
            ("menos", c).into(),
            format!("Baixar o canal {c}"),
            canal.menos,
            Gesto::Corrente(c, Ajuste::Menos),
        );
        poe(("mais", c).into(), format!("Subir o canal {c}"), canal.mais, Gesto::Corrente(c, Ajuste::Mais));
    }
    for (i, x) in v.b_toque.iter().enumerate().filter(|x| x.1.mostra) {
        poe(("toque", i).into(), x.texto.clone(), x.liga, Gesto::Contrai(Toque::Movimento(i)));
    }
    if let Some(leitor) = &v.leitor {
        let mut poe = |id: ElementId, b: &Botao, gesto| poe(id, b.texto.clone(), b.liga, gesto);
        if leitor.nomeando {
            poe("guarda".into(), &leitor.b_guarda, Gesto::GuardaPerfil);
            poe("desiste".into(), &leitor.b_desiste, Gesto::DesistePerfil);
        } else {
            poe("novo".into(), &leitor.b_novo, Gesto::NovoPerfil);
            poe("apaga".into(), &leitor.b_apaga, Gesto::ApagaPerfil);
        }
        for (i, movimento) in leitor.movimentos.iter().enumerate().filter(|x| x.1.mostra) {
            let dele = |b: &Botao| Botao { texto: format!("{}: {}", b.texto, movimento.nome.texto), ..*b };
            poe(("aprende", i).into(), &dele(&movimento.aprende), Gesto::Aprende(i));
            poe(("prova", i).into(), &dele(&movimento.prova), Gesto::Prova(i));
            poe(("facil", i).into(), &dele(&movimento.facil), Gesto::Facilita(i));
            poe(("dificil", i).into(), &dele(&movimento.dificil), Gesto::Dificulta(i));
        }
    }
    t
}

/// As marcas que aparecem, e o que virar cada uma manda.
fn marcas(v: &Vista) -> Vec<(ElementId, Marca, Gesto)> {
    let mut t = vec![
        ("por-toque".into(), v.toque, Gesto::PorToque(!v.toque.sim)),
        ("vazias".into(), v.vazias, Gesto::Marca(Caixa::Vazias, !v.vazias.sim)),
        ("carga".into(), v.carga, Gesto::Marca(Caixa::Carga, !v.carga.sim)),
        ("garra".into(), v.garra, Gesto::Marca(Caixa::Garra, !v.garra.sim)),
    ];
    t.extend(
        (1..=3).map(|c| (("inclui", c).into(), v.inclui[c - 1], Gesto::Inclui(c, !v.inclui[c - 1].sim))),
    );
    if let Some(leitor) = &v.leitor {
        t.push(("esforco".into(), leitor.esforco, Gesto::PeloEsforco(!leitor.esforco.sim)));
        for (s, marca) in JANELAS.into_iter().zip(leitor.tempos) {
            t.push((("tempo", usize::from(s)).into(), marca, Gesto::Tempo(s)));
        }
    }
    t
}

/// Todos eles: se um clique vale agora, e o que ele manda.
fn controles(v: &Vista) -> Vec<(ElementId, bool, Gesto)> {
    let botoes = botoes(v).into_iter().map(|(id, b, gesto)| (id, b.liga, gesto));
    // a opção que já está escolhida não se escolhe de novo
    let vale = |m: Marca, gesto: &Gesto| m.liga && !(m.sim && matches!(gesto, Gesto::Tempo(_)));
    let marcas = marcas(v).into_iter().map(|(id, m, gesto)| (id, vale(m, &gesto), gesto));
    botoes.chain(marcas).collect()
}

fn abre() -> Tela<Quadro> {
    Tela::abre(Quadro::default(), ALTA)
}

#[test]
fn cada_coisa_no_lugar_dela() {
    let mut t = abre();
    for v in todas() {
        t.mostra(v.clone());
        for (id, texto) in textos(&v) {
            assert_eq!(t.acha(id.clone()).value(), Some(texto), "{id}");
        }
        for (id, b, _) in botoes(&v) {
            let e = t.acha(id.clone());
            assert_eq!((e.label(), e.disabled() != Some(true)), (Some(b.texto.as_str()), b.liga), "{id}");
        }
        for (id, marca, _) in marcas(&v) {
            let e = t.acha(id.clone());
            assert_eq!((e.checked(), e.disabled() != Some(true)), (Some(marca.sim), marca.liga), "{id}");
        }
        for (i, campo) in v.campos.iter().chain(&v.inicio).enumerate() {
            assert_eq!(t.acesa(("campo", i)), campo.liga, "campo {i}");
        }
        let perfis = v.leitor.as_ref().filter(|x| !x.nomeando).map(|x| ("perfis", &x.perfis));
        for (id, lista) in [Some(("portas", &v.portas)), perfis].into_iter().flatten() {
            let e = t.acha(id);
            assert!(e.label().is_some_and(|x| x.ends_with(&lista.itens[lista.escolhido])), "{:?}", e.label());
            assert_eq!(e.disabled() != Some(true), lista.liga, "{id}");
        }
        // o que a vista esconde não está na tela
        let quantos =
            |t: &mut Tela<Quadro>, papel| t.tudo().iter().filter(|e| e.role() == Some(papel)).count();
        assert_eq!(quantos(&mut t, Role::Button), botoes(&v).len());
        assert_eq!(quantos(&mut t, Role::CheckBox) + quantos(&mut t, Role::RadioButton), marcas(&v).len());
    }
}

/// Um leitor de tela diz o nome de cada controle, e nenhum outro tem o nome de um aceso.
#[test]
fn todo_controle_tem_nome() {
    let confere = |t: &mut Tela<Quadro>| {
        let mut todos = t.tudo();
        todos.retain(|e| !matches!(e.role(), None | Some(Role::Label)));
        for e in &todos {
            assert!(e.label().is_some_and(|x| !x.is_empty()), "{:?} {} não tem nome", e.role(), nome(e));
            let quantos = todos.iter().filter(|x| x.label() == e.label()).count();
            assert!(quantos == 1 || e.disabled() == Some(true), "{quantos} se chamam {:?}", e.label());
        }
    };
    let mut t = abre();
    for v in todas() {
        t.mostra(v);
        confere(&mut t);
    }
    t.mostra(amostras::fechada());
    t.clica("portas");
    assert!(t.tem("itens"));
    confere(&mut t);
    // o que na tela se sabe pelo lugar, ou por um texto ao lado, o nome diz
    t.mostra(amostras::t3_tres());
    for (id, deve) in [
        (("barra", 2usize), "Corrente do canal 2"),
        (("inclui", 2), "Canal 2 no ensaio"),
        (("tempo", 5), "5 s para a força"),
    ] {
        assert_eq!(t.acha(id).label(), Some(deve));
    }
}

/// O próximo passo se destaca: o botão dele fica cheio, e o que falta escolher ou digitar, laranja.
#[test]
fn o_que_a_dica_pede_se_destaca() {
    let cores = |fundo: Rgba, borda: Rgba| [fundo, borda].map(Hsla::from);
    let comum = cores(tema::PAPEL, tema::CONTORNO);
    let pede = cores(tema::PEDE, tema::AMBAR);
    let cheio = cores(tema::CHEIO, tema::CHEIO);
    let mut t = abre();
    let com = |passo, v| Vista { passo: Some(passo), ..v };
    t.mostra(com(Gesto::ListaPortas, amostras::fechada()));
    assert_eq!(["portas", "abre"].map(|id| t.cores(id)), [pede, comum]);
    t.mostra(com(Gesto::AbreOuFecha, amostras::fechada()));
    assert_eq!(["portas", "abre"].map(|id| t.cores(id)), [comum, cheio]);
    t.mostra(com(Gesto::Contrai(Toque::Movimento(2)), amostras::sessao()));
    assert_eq!([0usize, 2].map(|i| t.cores(("toque", i))), [comum, cheio]);
    let v = amostras::faltando();
    t.mostra(v.clone());
    for i in 0..v.campos.len() {
        let falta = v.pede.iter().any(|campo| campo.lugar() == i);
        assert_eq!(t.cores(("campo", i)), if falta { pede } else { comum }, "campo {i}");
    }
}

/// Um clique, um gesto. Um controle apagado não manda nada.
#[test]
fn cada_controle_manda_o_gesto_dele() {
    let mut t = abre();
    for v in todas() {
        t.mostra(v.clone());
        t.gestos();
        for (id, liga, gesto) in controles(&v) {
            t.clica(id.clone());
            let foi = t.gestos();
            assert_eq!(foi, if liga { vec![gesto] } else { vec![] }, "{id}");
        }
    }
}

/// Uma tecla presa no meio do clique não o tira de nenhum controle.
#[test]
fn o_clique_vale_com_uma_tecla_presa() {
    let mut t = abre();
    for v in [amostras::sessao(), amostras::t3_tres()] {
        t.mostra(v.clone());
        for (id, _, gesto) in controles(&v).into_iter().filter(|x| x.1) {
            let onde = t.acha(id.clone()).bounds().center();
            t.gestos();
            t.desce(onde);
            t.repete("f5", 1);
            t.sobe(onde);
            assert_eq!(t.gestos(), [gesto], "{id}");
        }
    }
}

/// PARAR TUDO vale quando o mouse desce, e uma vez por clique, também com outra janela na frente.
#[test]
fn parar_vale_ao_descer_o_mouse() {
    let mut t = abre();
    t.mostra(amostras::sessao());
    let onde = t.acha("parar").bounds().center();
    for na_frente in [true, false] {
        if !na_frente {
            t.sai_da_frente();
        }
        t.gestos();
        t.desce(onde);
        assert_eq!(t.gestos(), [Gesto::Parar]);
        t.sobe(onde);
        assert_eq!(t.gestos(), []);
    }
    t.na(|window, cx| window.right_click("parar", cx));
    assert_eq!(t.gestos(), [], "só o botão da esquerda");
}

/// O mouse desceu num controle, e o clique ficou pela metade: soltar ali depois não vale.
#[test]
fn o_clique_pela_metade_nao_vale() {
    let mut t = abre();
    let casos: [(ElementId, Vista, Vista); 5] = [
        (("mais", 1usize).into(), amostras::sessao(), amostras::nao_confirmada()),
        (("toque", 0usize).into(), amostras::sessao(), amostras::nao_confirmada()),
        ("inicia".into(), amostras::armada(), amostras::sessao()),
        ("carga".into(), amostras::pronta(), amostras::armada()),
        (("tempo", usize::from(JANELAS[0])).into(), amostras::t3_tres(), amostras::t3_lendo()),
    ];
    for (id, acesa, apagada) in casos {
        t.mostra(acesa.clone());
        let outro = controles(&acesa).into_iter().find(|x| x.1 && x.0 != id && x.2 != Gesto::Parar);
        let outro = outro.expect("outro controle aceso").0;
        let [nele, no_outro, fora] = [id.clone(), outro, "fase".into()].map(|x| t.acha(x).bounds().center());
        let vem_de = |t: &mut Tela<Quadro>, onde| {
            t.desce(onde);
            t.anda_o_mouse(nele);
            t.sobe(nele);
        };
        t.gestos();
        // o soltar nunca chegou
        for de in [fora, no_outro] {
            t.desce(nele);
            vem_de(&mut t, de);
        }
        // chegou com ele apagado
        t.desce(nele);
        t.mostra(apagada.clone());
        t.sobe(nele);
        t.mostra(acesa.clone());
        vem_de(&mut t, fora);
        // chegou depois de ele se apagar e acender
        t.desce(nele);
        t.mostra(apagada);
        t.mostra(acesa);
        t.sobe(nele);
        assert_eq!(t.gestos(), [], "{id}");
        // chegou depois de outra janela ficar na frente
        t.desce(nele);
        t.sai_da_frente();
        t.volta_para_a_frente();
        t.sobe(nele);
        assert_eq!(t.gestos(), [Gesto::Frente(false), Gesto::Frente(true)], "{id}");
        t.clica(id.clone());
        assert_eq!(t.gestos().len(), 1, "{id}");
    }
}

/// Com o teclado num botão, o Enter faz o mesmo que o clique, e o Espaço também.
#[test]
fn o_teclado_faz_o_mesmo_que_o_clique() {
    let mut t = abre();
    for v in [amostras::pronta(), amostras::t3_tres(), amostras::t3_nomeando(), amostras::sessao()] {
        t.mostra(v.clone());
        let mut faltam = botoes(&v);
        faltam.retain(|x| x.1.liga);
        for _ in 0..60 {
            t.tecla("tab");
            let quem = nome(&t.o_do_teclado());
            let Some(i) = faltam.iter().position(|x| x.0.to_string() == quem) else {
                continue;
            };
            let (_, _, gesto) = faltam.remove(i);
            t.gestos();
            t.tecla("enter");
            t.tecla("space");
            assert_eq!(t.gestos(), [gesto.clone(), gesto], "{quem}");
        }
        assert!(faltam.is_empty(), "{faltam:?}");
    }
}
