//! As caixas do meio da janela. Cada texto que muda tem o lugar dele reservado, para nada andar embaixo do dedo.

use crate::barra::barra;
use crate::controles::{self, Parte, ao_lado, dito, linha, miudo, principal, quadro, texto, titulo};
use crate::janela::{Controle, Janela};
use crate::lista::Qual;
use crate::sinal::sinal;
use crate::tema;
use gpui_kit::base;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use nucleo::painel::{
    Ajuste, Botao, Caixa, Campo, Dialogo, Escrito, Gesto, Marca, Toque, Vista, VistaCanal, VistaLeitor,
    VistaMovimento,
};
use nucleo::perfis::JANELAS;
use nucleo::programas::CAMPOS;
use nucleo::textos;

const VAO: Pixels = px(14.);
/// os botões da esquerda, menos o da porta, que divide a linha com uma lista comprida
const DA_ESQUERDA: Pixels = px(162.);
const DA_PORTA: Pixels = px(118.);
/// os das ordens
const DA_DIREITA: Pixels = px(132.);
/// o nome do canal e a corrente, antes da barra
const DO_CANAL: Pixels = px(96.);
/// o nome do movimento, antes dos botões dele
const DO_MOVIMENTO: Pixels = px(52.);
/// entre os controles de uma linha da caixa da T3, que tem muitos
const VAO_DA_T3: Pixels = px(6.);

fn caixa_de(id: &'static str, nome: &'static str) -> Parte {
    quadro(id).p(VAO).gap_2().child(titulo(nome))
}

fn coluna(peso: f32) -> Div {
    div().flex().flex_col().gap(VAO).flex_grow(peso).flex_shrink(1.).flex_basis(px(0.)).min_w_0()
}

/// Um campo de escrever. `falta`: a dica manda preencher ou corrigir este.
fn escrito(
    id: impl Into<ElementId>,
    estado: &Entity<InputState>,
    e: &Escrito,
    nome: impl Into<SharedString>,
    falta: bool,
    estreito: bool,
) -> AnyElement {
    if !e.liga {
        return controles::campo_apagado(id.into(), nome, &e.texto, estreito).into_any_element();
    }
    let mut campo = Input::new(estado).id(id).aria_label(nome).px_2();
    if estreito {
        // à esquerda, o kit guarda 10 px para o cursor e empurra o primeiro algarismo para fora
        campo = campo.px_1().text_center();
    }
    if falta {
        campo = Styled::bg(Styled::border_color(campo, tema::AMBAR), tema::PEDE);
    }
    Styled::h(campo, controles::ALTO_DO_CAMPO).into_any_element()
}

impl Janela {
    /// A caixa da T3 fica ao lado das outras com a janela `larga`. Senão, embaixo, para não tirar largura delas.
    pub(crate) fn quadros(&mut self, v: &Vista, larga: bool, cx: &mut Context<Self>) -> Div {
        let esquerda = coluna(7.).child(self.ligacao(v, cx)).child(self.ensaio(v, cx).flex_1());
        let direita = coluna(10.).child(self.ordens(v, cx)).child(self.corrente(v, cx).flex_1());
        let musculo = v.leitor.as_ref().map(|leitor| coluna(10.).child(self.musculo(leitor, cx).flex_1()));
        let (ao_lado, embaixo) = if larga { (musculo, None) } else { (None, musculo) };
        let em_cima = div().flex().items_stretch().gap(VAO).child(esquerda).child(direita).children(ao_lado);
        let embaixo = embaixo.map(|x| div().flex().gap(VAO).child(coluna(7.)).child(x));
        div().flex().flex_col().gap(VAO).child(em_cima).children(embaixo)
    }

    // ---- os controles, com o gesto de cada um ----

    fn botao(
        &mut self,
        id: impl Into<ElementId>,
        b: &Botao,
        gesto: Gesto,
        cx: &mut Context<Self>,
    ) -> base::Button {
        let id = id.into();
        let foco = self.controle(&id, b.liga, Some(gesto.clone()), cx);
        let botao = controles::botao(id.clone(), b.texto.clone(), b.liga);
        // uma coisa forte por vez: o próximo passo da pessoa
        let botao = if self.vista.passo.as_ref() == Some(&gesto) { principal(botao) } else { botao };
        let clique = Self::clique(&id, cx);
        botao
            .track_focus(&foco)
            .on_mouse_down(MouseButton::Left, Self::aperta(&id, cx))
            .on_click(move |e, window, cx| clique(gesto.clone(), e, window, cx))
    }

    fn caixa(
        &mut self,
        id: impl Into<ElementId>,
        texto: impl Into<SharedString>,
        m: Marca,
        gesto: impl Fn(bool) -> Gesto + 'static,
        cx: &mut Context<Self>,
    ) -> base::Checkbox {
        let id = id.into();
        let foco = self.controle(&id, m.liga, None, cx);
        let clique = Self::clique(&id, cx);
        controles::caixa(id.clone(), texto, m)
            .track_focus(&foco)
            .on_mouse_down(MouseButton::Left, Self::aperta(&id, cx))
            .on_change(move |estado, e, window, cx| {
                clique(gesto(estado == base::CheckboxState::Checked), e, window, cx)
            })
    }

    /// Um campo de número. Quem o preenche é `preenche`, e o que a pessoa escreve sai pelo aviso dele.
    fn campo(
        &mut self,
        campo: Campo,
        e: &Escrito,
        nome: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let estado = self.campos[campo.lugar()].1.clone();
        self.controles.push(Controle { foco: estado.focus_handle(cx), liga: e.liga, enter: None });
        let falta = self.vista.pede.contains(&campo);
        escrito(("campo", campo.lugar()), &estado, e, nome, falta, matches!(campo, Campo::Inicio(_)))
    }

    // ---- as caixas ----

    fn ligacao(&mut self, v: &Vista, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let b_porta = self.botao("abre", &v.b_porta, Gesto::AbreOuFecha, cx).w(DA_PORTA);
        let b_chave = self.botao("chave", &v.b_chave, Gesto::Pede(Dialogo::Chave), cx).w(DA_ESQUERDA);
        let b_comanda = self.botao("comanda", &v.b_comanda, Gesto::Comanda, cx).w(DA_ESQUERDA);
        let portas = self.lista(Qual::Portas, cx);
        caixa_de("ligacao", "Ligação")
            .child(linha().child(portas).child(b_porta))
            .child(linha().child(ao_lado("t-chave", &v.t_chave, 2)).child(b_chave))
            .child(linha().child(ao_lado("t-quem", &v.t_quem, 1)).child(b_comanda))
            .child(miudo("recusa", v.t_recusa.clone(), 3).text_color(tema::AMBAR))
    }

    fn ensaio(&mut self, v: &Vista, cx: &mut Context<Self>) -> Parte {
        use Campo::*;
        let b_programa =
            self.botao("programa", &v.b_programa, Gesto::Pede(Dialogo::Programas), cx).w(DA_ESQUERDA);
        let mut valores = |campos: [Campo; 4]| {
            div().flex_1().flex().flex_col().gap(px(6.)).children(campos.map(|campo| {
                let i = campo.lugar();
                let valor = self.campo(campo, &v.campos[i], CAMPOS[i], cx);
                linha().justify_between().child(CAMPOS[i]).child(div().w(px(66.)).flex_none().child(valor))
            }))
        };
        let pulso = valores([Frequencia, Fase, Intervalo, Duracao]);
        let contracao = valores([Ligado, Repouso, Subida, Descida]);
        let canais = [1, 2, 3].map(|canal| {
            let m = v.inclui[canal - 1];
            let inclui = self.caixa(
                ("inclui", canal),
                format!("Canal {canal}"),
                m,
                move |sim| Gesto::Inclui(canal, sim),
                cx,
            );
            // só "Canal 1" é o botão de contrair
            let inclui = inclui.accessibility_label(format!("Canal {canal} no ensaio"));
            let nome = format!("Começo do canal {canal} (s)");
            let inicio = self.campo(Inicio(canal), &v.inicio[canal - 1], nome, cx);
            linha().gap(px(2.)).child(inclui).child(div().w(px(42.)).flex_none().child(inicio))
        });
        let toque = self.caixa(
            "por-toque",
            "Por toque: cada contração espera um clique",
            v.toque,
            Gesto::PorToque,
            cx,
        );
        let b_sequencia =
            self.botao("sequencia", &v.b_sequencia, Gesto::Pede(Dialogo::Sequencia), cx).w(DA_ESQUERDA);
        caixa_de("ensaio", "Ensaio")
            .child(linha().child(ao_lado("t-ensaio", &v.t_ensaio, 2)).child(b_programa))
            .child(div().flex().gap(px(22.)).child(pulso).child(contracao))
            .child(miudo("canais", "Canais do ensaio e quando cada um começa (s)", 1).mt(px(2.)))
            .child(div().flex().justify_between().children(canais))
            .child(div().flex().child(toque))
            .child(linha().child(ao_lado("t-sequencia", &v.t_sequencia, 3)).child(b_sequencia))
    }

    fn ordens(&mut self, v: &Vista, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let marca = |qual| move |sim| Gesto::Marca(qual, sim);
        let vazias = self.caixa("vazias", "As três saídas estão vazias", v.vazias, marca(Caixa::Vazias), cx);
        let b_testa = self.botao("testa", &v.b_testa, Gesto::Testa, cx).w(DA_DIREITA);
        let carga =
            self.caixa("carga", "Só há carga artificial nas saídas", v.carga, marca(Caixa::Carga), cx);
        let garra = "Osciloscópio só com ponta diferencial, ou a bateria e sem USB";
        let garra = self.caixa("garra", garra, v.garra, marca(Caixa::Garra), cx);
        let b_arma = self.botao("arma", &v.b_arma, Gesto::Arma, cx).w(DA_DIREITA);
        let b_reconhece = self.botao("reconhece", &v.b_reconhece, Gesto::Reconhece, cx);
        let b_inicia = self.botao("inicia", &v.b_inicia, Gesto::Inicia, cx).w(DA_DIREITA);
        // em cima dos botões: quem para num botão apagado lê ali o que falta
        let dica = miudo("t-dica", v.t_dica.clone(), 1).flex_1().min_w_0().text_right();
        let dica = dica.text_color(tema::AMBAR).font_weight(FontWeight::SEMIBOLD);
        quadro("ordens")
            .p(VAO)
            .gap_2()
            .child(linha().items_baseline().child(titulo("Ordens")).child(dica))
            .child(linha().justify_between().child(vazias).child(b_testa))
            .child(
                linha()
                    .justify_between()
                    .child(div().flex().flex_col().items_start().gap(px(2.)).child(carga).child(garra))
                    .child(b_arma),
            )
            .child(linha().justify_end().child(b_reconhece).child(b_inicia))
    }

    fn corrente(&mut self, v: &Vista, cx: &mut Context<Self>) -> Parte {
        let canais = [1, 2, 3].map(|canal| self.canal(canal, &v.canais[canal - 1], cx));
        let mut contrai = vec![];
        for (i, b) in v.b_toque.iter().enumerate() {
            let botao = Botao { texto: b.texto.clone(), liga: b.liga };
            let gesto = Gesto::Contrai(Toque::Movimento(i));
            let botao = b.mostra.then(|| self.botao(("toque", i), &botao, gesto, cx).w_full().h(px(36.)));
            // o que some deixa o espaço
            contrai.push(div().flex_1().min_w_0().h(px(36.)).children(botao));
        }
        let b_todos = self.botao("todos", &v.b_todos, Gesto::Contrai(Toque::Todos), cx).w(px(72.)).h(px(36.));
        let b_solta =
            self.botao("solta", &v.b_solta, Gesto::Contrai(Toque::Soltar), cx).w(px(72.)).h(px(36.));
        let clara = |id: &'static str, diz: &'static str| miudo(id, diz, 1).text_color(tema::CLARA);
        let como = clara("como", "Arraste a alça para escolher a corrente. Clicar na barra não muda nada.");
        let quem_mede =
            clara("quem-mede", "A placa não mede a corrente: quem mede é o osciloscópio, na carga.");
        quadro("corrente")
            .p(VAO)
            .gap_2()
            .child(linha().justify_between().items_baseline().child(titulo("Corrente pedida")).child(como))
            .child(div().flex().flex_col().gap(px(12.)).children(canais))
            .child(miudo("t-toque", v.t_toque.clone(), 1).mt(px(4.)))
            .child(div().flex().gap_2().children(contrai).child(b_todos).child(b_solta))
            // o que sobra da altura fica antes dos dois últimos, que não têm botão
            .child(quem_mede.mt_auto())
            .child(miudo("numeros", v.t_numeros.clone(), 2).text_color(tema::CLARA))
    }

    fn canal(&mut self, canal: usize, v: &VistaCanal, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut ajuste = |id: &'static str, texto: &str, nome: &str, liga, qual| {
            let b = Botao { texto: texto.into(), liga };
            self.botao((id, canal), &b, Gesto::Corrente(canal, qual), cx)
                .accessibility_label(format!("{nome} o canal {canal}"))
        };
        let zera = ajuste("zera", "Zerar", "Zerar", v.zera, Ajuste::Zerar).w(px(60.));
        let menos =
            ajuste("menos", "−", "Baixar", v.menos, Ajuste::Menos).w(px(36.)).px_0().text_size(px(18.));
        let mais = ajuste("mais", "+", "Subir", v.mais, Ajuste::Mais).w(px(36.)).px_0().text_size(px(18.));
        let desce = cx.processor(move |this, (onde, barra), _, cx| this.desce(canal, onde, barra, cx));
        let anda = cx.processor(move |this, (onde, barra, apertado), window, cx| {
            this.anda(canal, onde, barra, apertado, window, cx);
        });
        let sobe = cx.processor(move |this, (), window, cx| this.sobe(canal, window, cx));
        let nome = format!("Corrente do canal {canal}");
        let barra = barra(("barra", canal), nome, v.barra, self.arrastos[canal - 1])
            .ao_descer(move |onde, barra, _, window, cx| desce((onde, barra), window, cx))
            .ao_andar(move |onde, barra, apertado, window, cx| anda((onde, barra, apertado), window, cx))
            .ao_subir(move |_, _, _, window, cx| sobe((), window, cx));
        div()
            .flex()
            .flex_col()
            // o número da alça de cima não encosta no aviso
            .gap(px(3.))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div()
                            .w(DO_CANAL)
                            .flex_none()
                            .line_height(controles::LINHA)
                            .child(format!("Canal {canal}")),
                    )
                    .child(dito(("aviso", canal), &v.aviso, 1).flex_1().min_w_0()),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        texto(("valor", canal), v.valor.clone())
                            .w(DO_CANAL)
                            .flex_none()
                            .text_size(px(20.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(div().flex_1().min_w_0().child(barra))
                    .child(div().flex().gap(px(6.)).mt(px(-3.)).child(zera).child(menos).child(mais)),
            )
    }

    fn musculo(&mut self, v: &VistaLeitor, cx: &mut Context<Self>) -> Parte {
        let esforco = self.caixa("esforco", "Contrair pelo esforço", v.esforco, Gesto::PeloEsforco, cx);
        let tempos = std::array::from_fn::<_, 4, _>(|i| {
            let (s, m) = (JANELAS[i], v.tempos[i]);
            let id: ElementId = ("tempo", usize::from(s)).into();
            let foco = self.controle(&id, m.liga, None, cx);
            let clique = Self::clique(&id, cx);
            controles::opcao(id.clone(), format!("{s} s"), m)
                .accessibility_label(format!("{s} s para a força"))
                .set_position(i + 1, 4)
                .track_focus(&foco)
                .on_mouse_down(MouseButton::Left, Self::aperta(&id, cx))
                .on_change(move |_, e, window, cx| clique(Gesto::Tempo(s), e, window, cx))
        });
        let linha_do_perfil = self.perfil(v, cx);
        let movimentos = [0, 1, 2].map(|i| self.movimento(i, &v.movimentos[i], cx));
        quadro("musculo")
            .p(VAO)
            .gap(px(8.))
            .child(
                linha().justify_between().items_baseline().child(titulo("Leitura do músculo")).child(
                    miudo("gerador", textos::GERADOR, 1)
                        .text_color(tema::AMBAR)
                        .font_weight(FontWeight::SEMIBOLD),
                ),
            )
            .child(linha().justify_between().child(esforco).child(
                linha().child("Tempo para a força:").child(
                    base::RadioGroup::new("tempos").axis(Axis::Horizontal).flex().gap_1().children(tempos),
                ),
            ))
            .child(
                texto("ordem", v.ordem.texto.clone())
                    .min_h(px(34.))
                    .line_height(px(34.))
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(controles::cor(v.ordem.cor)),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(div().flex_1().min_w_0().child(sinal("sinal", v.sinal)))
                    .child(miudo("t-sinal", v.t_sinal.clone(), 1).w(px(112.)).flex_none()),
            )
            .child(dito("recado", &v.recado, 3))
            .child(miudo("dica", textos::DICA, 2).text_color(tema::CLARA))
            // o que sobra da altura separa a leitura do que se aprende
            .child(linha_do_perfil.mt_auto())
            .children(movimentos)
    }

    /// A linha do perfil, ou a do nome de um novo, no mesmo lugar.
    fn perfil(&mut self, v: &VistaLeitor, cx: &mut Context<Self>) -> Div {
        if v.nomeando {
            let estado = self.nome.clone();
            let diz = "Nome do perfil novo";
            let enter = Some(Gesto::GuardaPerfil);
            self.controles.push(Controle { foco: estado.focus_handle(cx), liga: v.nome.liga, enter });
            let nome = escrito("nome", &estado, &v.nome, diz, false, false);
            return linha()
                .h(controles::ALTO)
                .child(diz)
                .child(div().flex_1().min_w_0().child(nome))
                .child(self.botao("guarda", &v.b_guarda, Gesto::GuardaPerfil, cx))
                .child(self.botao("desiste", &v.b_desiste, Gesto::DesistePerfil, cx));
        }
        linha()
            .h(controles::ALTO)
            .gap(VAO_DA_T3)
            .child(div().w(DO_MOVIMENTO).flex_none().child("Perfil"))
            .child(self.lista(Qual::Perfis, cx))
            .child(self.botao("novo", &v.b_novo, Gesto::NovoPerfil, cx))
            .child(self.botao("apaga", &v.b_apaga, Gesto::ApagaPerfil, cx).w(px(124.)))
    }

    /// Duas linhas: os botões do movimento, e o que se sabe dele. Sem movimento, só o espaço.
    fn movimento(&mut self, i: usize, v: &VistaMovimento, cx: &mut Context<Self>) -> Div {
        let alto = controles::ALTO + px(4.) + controles::LINHA;
        if !v.mostra {
            return div().h(alto);
        }
        let mut botao = |id: &'static str, b: &Botao, gesto, largura| {
            let nome = format!("{}: {}", b.texto, v.nome.texto);
            self.botao((id, i), b, gesto, cx).accessibility_label(nome).w(px(largura)).px_0()
        };
        let aprende = botao("aprende", &v.aprende, Gesto::Aprende(i), 78.);
        let prova = botao("prova", &v.prova, Gesto::Prova(i), 78.);
        let facil = botao("facil", &v.facil, Gesto::Facilita(i), 78.);
        let dificil = botao("dificil", &v.dificil, Gesto::Dificulta(i), 86.);
        let nome = texto(("movimento", i), v.nome.texto.clone()).text_color(controles::cor(v.nome.cor));
        div()
            .h(alto)
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                linha()
                    .gap(VAO_DA_T3)
                    .child(nome.w(DO_MOVIMENTO).flex_none())
                    .child(aprende)
                    .child(prova)
                    .child(facil)
                    .child(dificil)
                    .child(
                        miudo(("de", i), v.de.clone(), 1).flex_1().min_w_0().pl(VAO_DA_T3).text_size(px(12.)),
                    ),
            )
            .child(dito(("quando", i), &v.quando, 1))
    }
}
