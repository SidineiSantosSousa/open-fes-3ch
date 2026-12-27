//! Do que o painel sabe para o que se vê.

use super::musculo::{APAGA_S, Movimento};
use super::*;
use crate::ligacao::{Estado, Lendo, TETO};
use crate::numeros::{fixo, ma, uv};
use crate::perfis::JANELAS;
use crate::textos;

const POR_TOQUE: &str = "Por toque: cada botão contrai uma vez";

fn dito(texto: impl Into<String>, cor: Cor) -> Dito {
    Dito { texto: texto.into(), cor }
}
fn botao(texto: impl Into<String>, liga: bool) -> Botao {
    Botao { texto: texto.into(), liga }
}

impl Painel {
    /// O que muda sozinho, e depois o que se vê.
    pub(super) fn mostra(&mut self) {
        if self.defeito {
            return self.segue_a_mao();
        }
        self.arruma();
        self.vista = self.nova_vista();
    }

    fn arruma(&mut self) {
        // a caixa da T3 só aparece sem energia: com ela nada muda de lugar
        let t3 = !self.energia() && self.l.estado.is_some_and(|e| e.leitor);
        let tem = self.cabo.porta.is_some() && (self.musculo.tem || t3);
        if tem != self.musculo.tem {
            self.poe_leitor(tem);
        }
        self.ensaio.completa();
        let t = self.cabo.agora();
        let (pronta, arma) = (self.pronta(), self.pode_armar());
        for (caixa, liga) in self.marcada.iter_mut().zip([pronta, arma, arma]) {
            // uma confirmação vale pouco tempo, e apagada desmarca
            *caixa = caixa.filter(|quando| liga && t - quando <= VALE_S);
        }
        if self.musculo.tem {
            self.arruma_leitor();
        }
        let estado = self.l.estado.filter(|_| self.cabo.porta.is_some());
        let apertada = estado.is_some_and(|e| e.parada_apertada);
        self.apertada_desde = apertada.then(|| self.apertada_desde.unwrap_or(t));
        let passo_do_botao = estado.is_some_and(|e| e.fase == fase::TESTE && e.passo == 4);
        self.apertou = passo_do_botao && (apertada || self.apertou);
        // a placa mudou de fase: o que ela não aceitou antes não vem mais ao caso. Sem notícia não se sabe, e a recusa espera a próxima
        let recusada = self.cabo.recusada.take().or(self.recusada);
        self.recusada = recusada.filter(|x| estado.is_none_or(|e| x.fase == Some(e.fase)));
    }

    fn nova_vista(&self) -> Vista {
        let (l, t) = (&self.l, self.cabo.agora());
        let aberta = self.cabo.porta.is_some();
        let parado = self.parado();
        let edita = parado && self.ensaio.arquivo.is_none();
        let (pronta, arma) = (self.pronta(), self.pode_armar());
        let [vazias, carga, garra] = self.marcada.map(|x| x.is_some());
        let sem_sequencia = self.cabo.seq.is_none();
        let (parar, cor_do_parar) = self.o_parar();
        let (fase, sobre) = self.a_fase();
        let convite = if self.portas.is_empty() {
            "Nenhuma porta: ligue o adaptador"
        } else {
            "Escolha a porta do adaptador"
        };
        let movimentos = self.movimentos();
        let vai = (1..=3).any(|c| l.contraindo(c));
        let lendo = l.toque_espera() || l.pedido.is_some() || l.estado.is_some_and(|e| e.lendo);
        let inicia = l.pode(t, fase::ARMADA) && sem_sequencia && l.pedido.is_none();
        let passo = self.o_passo(inicia);

        Vista {
            titulo: self.titulo.clone(),
            por_cima: self.energia(),
            parar: parar.into(),
            cor_do_parar,
            nota: self.a_nota(),
            fase,
            sobre,

            portas: Lista {
                itens: std::iter::once(convite.to_string()).chain(self.portas.iter().cloned()).collect(),
                escolhido: self.i_porta,
                liga: !aberta,
            },
            b_porta: botao(if aberta { "Fechar a porta" } else { "Abrir a porta" }, self.pode_porta()),
            t_chave: self.nome_da_chave.clone(),
            b_chave: botao("Escolher a chave...", parado && l.modo == Modo::Olhando),
            t_quem: match l.modo {
                Modo::Chamando => "Pedindo o comando...",
                Modo::Olhando if aberta => "Só olhando.",
                _ => "",
            }
            .into(),
            b_comanda: botao(
                match l.modo {
                    Modo::Olhando => "Comandar por este PC",
                    Modo::Chamando => "Desistir",
                    Modo::Comando => "Largar o comando",
                },
                aberta && l.tem_chave() && !l.outra_placa() && l.parada.is_none(),
            ),
            t_recusa: l.recusa.filter(|_| l.modo == Modo::Chamando).map_or("", textos::recusa).into(),

            t_ensaio: match (&self.ensaio.arquivo, &self.ensaio.estudo) {
                (Some(_), _) => "Os valores são os da sequência.",
                (None, None) => "Digite os valores, ou copie os de um estudo.",
                (None, Some(estudo)) if self.ensaio.do_estudo() => &estudo.nome,
                _ => "Os valores não são mais os do estudo escolhido.",
            }
            .into(),
            b_programa: botao("Escolher programa...", edita),
            campos: self.ensaio.campos.clone().map(|texto| Escrito { texto, liga: edita }),
            inclui: self.ensaio.inclui.map(|sim| Marca { sim, liga: edita }),
            inicio: self.ensaio.inicio.clone().map(|texto| Escrito { texto, liga: edita }),
            pede: if edita { self.os_que_faltam() } else { vec![] },
            toque: Marca { sim: self.ensaio.toque, liga: edita },
            t_sequencia: match &self.ensaio.arquivo {
                Some(a) => a.resumo.clone(),
                None => "Sem sequência: a corrente é ajustada à mão.".into(),
            },
            b_sequencia: botao(
                if self.ensaio.arquivo.is_some() { "Tirar a sequência" } else { "Abrir sequência..." },
                parado,
            ),

            vazias: Marca { sim: vazias, liga: pronta },
            b_testa: botao("Testar", pronta && vazias),
            carga: Marca { sim: carga, liga: arma },
            garra: Marca { sim: garra, liga: arma },
            b_arma: botao(
                if self.ensaio.arquivo.is_some() { "Armar e rodar" } else { "Armar" },
                arma && carga && garra,
            ),
            b_inicia: botao("Iniciar", inicia),
            b_reconhece: botao("Reconhecer a falha", l.pode(t, fase::FALHA)),
            t_dica: passo.dica,
            passo: passo.gesto,
            placa: passo.placa,

            canais: [1, 2, 3].map(|c| self.o_canal(c)),
            t_toque: self.o_toque(&movimentos),
            b_toque: std::array::from_fn(|i| self.o_botao(movimentos.get(i))),
            b_todos: botao("Todos", self.ha_todos(&movimentos) && l.pronto(t, &l.canais)),
            b_solta: botao("Soltar", self.por_toque() && (lendo || vai)),
            t_numeros: l.estado.map_or(String::new(), |e| {
                let volts = |mv: i32, casas| fixo(f64::from(mv) / 1000.0, casas);
                format!(
                    "Entrada {} V     PAR {} V     SAI {} V\nPulsos pulados: {}     Mensagens recusadas: {}",
                    volts(e.entrada_mv, 1),
                    volts(e.par_mv, 2),
                    volts(e.sai_mv, 2),
                    e.pulados,
                    e.recusados
                )
            }),

            leitor: self.musculo.tem.then(|| self.o_leitor(&movimentos)),
        }
    }

    fn o_parar(&self) -> (&'static str, CorDoParar) {
        let (l, t) = (&self.l, self.cabo.agora());
        if self.cabo.porta.is_none() {
            ("Sem cabo: a parada é pelo botão da placa", CorDoParar::Cinza)
        } else if l.parada_atrasada(t) {
            ("NÃO CONFIRMADA: aperte agora o botão de parada da placa", CorDoParar::Escuro)
        } else if l.parada.is_some() || l.velho() {
            ("Parando...", CorDoParar::Escuro)
        } else if l.sem_noticia(t) {
            ("PARAR TUDO  (sem notícia: use o botão da placa)", CorDoParar::Escuro)
        } else {
            ("PARAR TUDO  (Esc)", CorDoParar::Vermelho)
        }
    }

    fn a_nota(&self) -> String {
        if !self.energia() || self.ativa {
            return String::new();
        }
        if self.dialogo.is_some() {
            return "Há uma escolha aberta por cima desta janela: para parar, use o botão da placa.".into();
        }
        let continua = if self.cabo.seq.is_some() {
            "A sequência continua. "
        } else if self.l.pedido.is_some() {
            "A leitura continua. "
        } else {
            ""
        };
        format!(
            "Esc não vale agora: esta janela não está na frente. {continua}Clique em PARAR TUDO ou use o botão da placa."
        )
    }

    /// A frase grande e a linha embaixo dela.
    fn a_fase(&self) -> (Dito, String) {
        let l = &self.l;
        if self.cabo.porta.is_none() {
            return (
                dito("Porta fechada", Cor::Clara),
                "Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.".into(),
            );
        }
        let Some(e) = l.estado else {
            return (
                dito("SEM NOTÍCIA DA PLACA", Cor::Vermelho),
                "Não dá para saber se há energia nas saídas. Confira a porta, o cabo e os 12 V.".into(),
            );
        };
        let quem = textos::QUEM[usize::from(l.quem).min(2)];
        if l.outra_placa() {
            let sobre = "A chave escolhida não é a da placa que está neste cabo.";
            return match e.energizada() {
                true => (
                    dito("OUTRA PLACA, COM ENERGIA", Cor::Vermelho),
                    format!("{sobre} {quem}. PARAR TUDO vale para ela."),
                ),
                false => (dito("OUTRA PLACA", Cor::Vermelho), sobre.into()),
            };
        }
        let cor = match e.fase {
            fase::FALHA => Cor::Vermelho,
            _ if e.energizada() => Cor::Ambar,
            _ => Cor::Verde,
        };
        let sobre = match &self.cabo.seq {
            Some(seq) => seq.texto(self.cabo.agora()),
            None => {
                let mut frases = vec![format!("{quem}.")];
                if !e.energizada() {
                    frases.push(textos::motivo(e.motivo, e.canal, e.leitor));
                    frases.push(textos::o_que_fazer(e.motivo, e.leitor).into());
                }
                if e.em_sessao() {
                    frases.push(format!("Restam {}:{:02}.", e.resta_s / 60, e.resta_s % 60));
                }
                frases.retain(|x| !x.is_empty());
                frases.join(" ")
            }
        };
        (dito(self.nome_da_fase(&e), cor), sobre)
    }

    fn nome_da_fase(&self, e: &Estado) -> String {
        let (l, olhando) = (&self.l, !self.no_comando());
        let ligada = e.fase == fase::LIGADA;
        if e.lendo && matches!(e.fase, fase::ARMADA | fase::LIGADA) {
            return format!("{}, lendo o músculo", if ligada { "LIGADA" } else { "Armada" });
        }
        if ligada {
            // por toque, a corrente guardada num canal em descanso não está saindo. Só olhando não dá para saber se ele descansa ou ainda vai começar
            let contrai = |c: usize| l.contraindo(c) || olhando && e.canais[c - 1].falta_s > 0;
            let sai = |c: usize| {
                let k = e.canais[c - 1];
                k.agora > 0 || k.pedida > 0 && contrai(c)
            };
            let algum_ligado = e.canais.iter().any(|k| k.ligado);
            let nada_pedido = e.canais.iter().all(|k| k.pedida == 0);
            if nada_pedido || e.por_toque && algum_ligado && !(1..=3).any(sai) {
                return "LIGADA, corrente em zero".into();
            }
            if e.por_toque && !e.canais.iter().any(|k| k.ligado && (k.pedida > 0 || olhando)) {
                let vai = (1..=3).any(|c| l.contraindo(c));
                return if vai { "LIGADA, vai contrair" } else { "LIGADA, nenhum canal contraindo" }.into();
            }
        }
        match textos::FASE.get(usize::from(e.fase)) {
            Some(nome) => nome.to_string(),
            None => format!("Estado {}, que este programa não conhece", e.fase),
        }
    }

    /// Abrir ou fechar a porta. Uma parada sem resposta segura o botão por um instante.
    pub(super) fn pode_porta(&self) -> bool {
        let l = &self.l;
        !self.no_comando() && (l.parada.is_none() || l.parada_atrasada(self.cabo.agora()))
    }

    fn o_canal(&self, canal: usize) -> VistaCanal {
        let l = &self.l;
        let Some(e) = l.estado.filter(Estado::em_sessao) else {
            return VistaCanal { valor: "--".into(), aviso: dito("", Cor::Clara), ..VistaCanal::default() };
        };
        let k = e.canais[canal - 1];
        let presa = l.presa(canal);
        let aviso = if k.solto {
            "carga solta: zerado"
        } else if k.saturado {
            "no limite: baixe e pegue a barra de novo"
        } else if presa {
            "para subir, solte e pegue a barra de novo"
        } else if (100..700).contains(&k.pedida) {
            "não dá para saber se há carga"
        } else if !k.ligado && l.contraindo(canal) {
            "vai contrair"
        } else if k.pedida != 0 && !k.ligado {
            "em repouso"
        } else {
            ""
        };
        let pode = self.no_comando() && l.parada.is_none() && !l.velho();
        let (ponto, do_ensaio) = (l.ponto(canal), l.canais.contains(&canal));
        VistaCanal {
            valor: format!("{} mA", ma(k.pedida)),
            aviso: dito(aviso, if k.solto || k.saturado || presa { Cor::Ambar } else { Cor::Clara }),
            barra: Barra {
                pode: pode && l.pode_arrastar(canal),
                pedida: Some(k.pedida),
                agora: Some(k.agora),
                ponto: Some(ponto),
            },
            zera: pode && do_ensaio,
            menos: pode && (k.pedida != 0 || ponto != 0),
            mais: pode
                && do_ensaio
                && !k.saturado
                && e.fase == fase::LIGADA
                && ponto < TETO
                && !l.ocupada()
                && (!e.por_toque || k.puxa),
        }
    }

    /// "Todos" só vale com um botão para cada canal.
    fn ha_todos(&self, movimentos: &[Movimento]) -> bool {
        self.l.canais.len() > 1 && movimentos[0].nome == "Canal 1"
    }

    fn o_toque(&self, movimentos: &[Movimento]) -> String {
        if !self.pelo_esforco() {
            return POR_TOQUE.into();
        }
        let falta = movimentos.iter().any(|m| m.dentro && m.ponto.is_none());
        let na_hora = match (self.ha_todos(movimentos), falta) {
            (true, true) => " \"Todos\" e onde diz \"toque\" contraem na hora.",
            (true, false) => " \"Todos\" contrai na hora.",
            (false, true) => " Onde diz \"toque\", contrai na hora.",
            (false, false) => "",
        };
        format!("Pelo esforço: o botão espera a força.{na_hora}")
    }

    /// O botão de contrair de um movimento. Sem movimento, ele some e guarda o lugar.
    pub(super) fn o_botao(&self, m: Option<&Movimento>) -> BotaoToque {
        let Some(m) = m else { return BotaoToque::default() };
        let (l, t) = (&self.l, self.cabo.agora());
        let escuta = l.pedido.as_ref().is_some_and(|p| p.tipo == Lendo::Escuta && p.canais == m.canais);
        if escuta {
            let fase = l.leitura(t).map(|x| x.fase);
            return BotaoToque { texto: textos::passo(fase).into(), liga: self.pode_fechar(), mostra: true };
        }
        let e = l.estado.filter(|e| e.em_sessao() && e.por_toque);
        let canais = || m.canais.iter().filter_map(|c| Some(e?.canais[c - 1]));
        let falta = canais().map(|k| k.falta_s).max().unwrap_or(0);
        let modo = self.pelo_esforco();
        let na_hora = modo && m.ponto.is_none() && m.canais.iter().all(|c| l.canais.contains(c));
        let nome = &m.nome;
        let texto = if falta != 0 && canais().any(|k| k.ligado) {
            "Contraindo".into()
        } else if falta != 0 && m.canais.iter().any(|c| l.contraindo(*c)) {
            "Vai contrair".into()
        } else if falta != 0 {
            format!("{nome}: {falta} s")
        } else if na_hora {
            format!("{nome}: toque")
        } else {
            nome.clone()
        };
        let pronto = match modo && m.ponto.is_some() {
            true => l.pode_escutar(t, &m.canais),
            false => l.pronto(t, &m.canais),
        };
        BotaoToque { texto, liga: pronto && !self.acaba_de_fechar(), mostra: true }
    }

    /// A caixa da placa T3.
    fn o_leitor(&self, movimentos: &[Movimento]) -> VistaLeitor {
        let (l, t, m) = (&self.l, self.cabo.agora(), &self.musculo);
        let perfil = self.perfil();
        let (livre, troca) = (self.livre(), self.troca());
        let (ordem, sinal, t_sinal) = self.o_sinal();
        let recado = if !m.recado.is_empty() {
            dito(m.recado.clone(), Cor::Tinta)
        } else if l.escutando() {
            dito("", Cor::Clara)
        } else {
            dito(self.proximo_passo(movimentos), Cor::Clara)
        };
        let convite = if m.lista().is_empty() { "Nenhum perfil ainda" } else { "Escolha um perfil" };
        let nomes = m.lista().iter().map(|p| p.nome.clone());
        let lugar = perfil.and_then(|p| m.lista().iter().position(|x| x.id == p.id));
        let certeza = m.apagar.is_some_and(|quando| t - quando < APAGA_S);

        VistaLeitor {
            esforco: Marca { sim: m.esforco, liga: m.esforco_liga },
            tempos: JANELAS.map(|s| Marca { sim: s == self.janela(), liga: livre && perfil.is_some() }),
            ordem,
            sinal,
            t_sinal,
            recado,
            perfis: Lista {
                itens: std::iter::once(convite.to_string()).chain(nomes).collect(),
                escolhido: lugar.map_or(0, |i| i + 1),
                liga: troca && !m.lista().is_empty(),
            },
            b_novo: botao("Novo...", troca),
            b_apaga: botao(if certeza { "Apagar mesmo?" } else { "Apagar" }, troca && perfil.is_some()),
            nomeando: m.nomeando,
            nome: Escrito { texto: m.nome.clone(), liga: troca },
            b_guarda: botao("Guardar", troca),
            b_desiste: botao("Desistir", troca),
            movimentos: std::array::from_fn(|i| match movimentos.get(i) {
                Some(movimento) => self.o_movimento(movimento),
                None => VistaMovimento {
                    nome: dito("", Cor::Clara),
                    quando: dito("", Cor::Clara),
                    aprende: botao("Aprender", false),
                    prova: botao("Provar", false),
                    facil: botao("Mais fácil", false),
                    dificil: botao("Mais difícil", false),
                    ..VistaMovimento::default()
                },
            }),
        }
    }

    /// O que fazer agora, a barra do sinal e o que ela quer dizer.
    fn o_sinal(&self) -> (Dito, VistaSinal, String) {
        let l = &self.l;
        let leitura = l.leitura(self.cabo.agora()).filter(|x| x.fase != 0);
        let pedido = l.pedido.as_ref().filter(|p| p.aceito && !p.largou);
        let (Some(p), Some(x)) = (pedido, leitura) else {
            let espere = if l.escutando() { "Espere" } else { "" };
            return (dito(espere, Cor::Tinta), VistaSinal::default(), String::new());
        };
        let cor = if matches!(x.fase, 3 | 5) { Cor::Verde } else { Cor::Tinta };
        let ordem = dito(textos::ordem(x.fase, x.vez, x.falta_ds), cor);
        let Some(p_lido) = p.ponto else {
            // aprendendo: o canal mais forte
            let nivel = p.canais.iter().filter_map(|c| x.canais[c - 1].nivel).max();
            let teto = (1.25 * f64::from(p.maior)).max(200.0);
            let sinal = VistaSinal { nivel: nivel.map(f64::from), ponto: None, teto: Some(teto) };
            return (ordem, sinal, nivel.map_or(String::new(), uv));
        };
        let (nivel, ponto) = (x.canais[p_lido.canal].nivel, p_lido.gatilho);
        let sinal = VistaSinal {
            nivel: nivel.map(f64::from),
            ponto: Some(ponto.into()),
            teto: Some(f64::from(2 * ponto)),
        };
        let texto = match nivel {
            None => String::new(),
            Some(n) if n < 10 * ponto => format!("{}% do ponto", 100 * n / ponto),
            Some(n) => format!("{} vezes o ponto", n / ponto),
        };
        (ordem, sinal, texto)
    }

    fn o_movimento(&self, m: &Movimento) -> VistaMovimento {
        let (l, t) = (&self.l, self.cabo.agora());
        let calendario = &*self.cabo.calendario;
        let dia = |quando| {
            let h = calendario.local(quando);
            (h.ano, h.mes, h.dia)
        };
        let de_hoje = m.ponto.is_some_and(|x| dia(x.quando) == dia(calendario.agora()));
        let quando = match (m.ponto, self.perfil()) {
            _ if !m.dentro => "Fora do ensaio.".into(),
            (_, None) => String::new(),
            (None, _) => "Ainda não aprendido: contrai só por toque.".into(),
            (Some(x), _) => textos::aprendido(x.quando, calendario),
        };
        let velho = m.dentro && m.ponto.is_some() && !de_hoje;
        let abre = self.perfil().is_some()
            && self.cabo.seq.is_none()
            && l.pode_ler(t, &m.canais)
            && !self.acaba_de_fechar();
        let meu = l.pedido.as_ref().filter(|p| p.canais == m.canais).map(|p| p.tipo);
        let de_ler = |tipo, texto, pode: bool| match meu == Some(tipo) {
            true => botao("Cancelar", self.pode_fechar()),
            false => botao(texto, pode && abre),
        };
        let ajusta = self.livre() && m.dentro;
        VistaMovimento {
            mostra: true,
            nome: dito(m.nome.clone(), if m.dentro { Cor::Tinta } else { Cor::Clara }),
            aprende: de_ler(Lendo::Aprende, "Aprender", true),
            prova: de_ler(Lendo::Prova, "Provar", m.ponto.is_some()),
            facil: botao("Mais fácil", ajusta && m.ponto.is_some_and(|x| x.pode_facil())),
            dificil: botao("Mais difícil", ajusta && m.ponto.is_some_and(|x| x.pode_dificil())),
            de: m
                .ponto
                .map_or(String::new(), |x| format!("lê o canal {}, ponto {}", x.canal + 1, uv(x.gatilho))),
            quando: dito(quando, if velho { Cor::Ambar } else { Cor::Clara }),
        }
    }

    /// Depois de um defeito, o que a pessoa ainda escreve e marca continua aparecendo.
    fn segue_a_mao(&mut self) {
        let (ensaio, v) = (&self.ensaio, &mut self.vista);
        let campos = v.campos.iter_mut().chain(&mut v.inicio);
        for (campo, texto) in campos.zip(ensaio.campos.iter().chain(&ensaio.inicio)) {
            campo.texto.clone_from(texto);
        }
        for (marca, sim) in v.inclui.iter_mut().zip(ensaio.inclui) {
            marca.sim = sim;
        }
        v.toque.sim = ensaio.toque;
        if let Some(x) = &mut v.leitor {
            x.nomeando = self.musculo.nomeando;
            x.nome.texto.clone_from(&self.musculo.nome);
        }
    }

    /// Depois de um defeito deste programa: nada do que estava na tela vale, e só o PARAR TUDO continua aceso.
    pub(super) fn mostra_defeito(&mut self) {
        let v = &mut self.vista;
        v.parar = "DEFEITO: aperte o botão de parada da placa".into();
        v.cor_do_parar = CorDoParar::Escuro;
        v.fase = dito("DEFEITO NESTE PROGRAMA", Cor::Vermelho);
        v.sobre =
            "Esta tela não vale mais. Aperte o botão de parada da placa, feche esta janela e abra de novo."
                .into();
        v.nota.clear();
        v.t_dica.clear();
        v.passo = None;
        v.placa = None;
        v.pede.clear();
        v.t_numeros.clear();
        for c in &mut v.canais {
            c.valor.clear();
            c.aviso.texto.clear();
            (c.barra, c.zera, c.menos, c.mais) = (Barra::default(), false, false, false);
        }
        v.portas.liga = false;
        for m in [&mut v.vazias, &mut v.carga, &mut v.garra] {
            m.liga = false;
        }
        for b in &mut v.b_toque {
            b.liga = false;
        }
        for b in [
            &mut v.b_porta,
            &mut v.b_chave,
            &mut v.b_comanda,
            &mut v.b_programa,
            &mut v.b_sequencia,
            &mut v.b_testa,
            &mut v.b_arma,
            &mut v.b_inicia,
            &mut v.b_reconhece,
            &mut v.b_todos,
            &mut v.b_solta,
        ] {
            b.liga = false;
        }
        let Some(x) = &mut v.leitor else { return };
        x.ordem.texto.clear();
        x.recado.texto.clear();
        x.t_sinal.clear();
        x.sinal = VistaSinal::default();
        for m in std::iter::once(&mut x.esforco).chain(&mut x.tempos) {
            m.liga = false;
        }
        (x.perfis.liga, x.nome.liga) = (false, false);
        for b in [&mut x.b_novo, &mut x.b_apaga, &mut x.b_guarda, &mut x.b_desiste] {
            b.liga = false;
        }
        for m in &mut x.movimentos {
            for b in [&mut m.aprende, &mut m.prova, &mut m.facil, &mut m.dificil] {
                b.liga = false;
            }
        }
    }
}
