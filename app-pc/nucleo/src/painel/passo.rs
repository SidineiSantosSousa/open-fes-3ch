//! O próximo passo da pessoa: a dica da caixa Ordens, o botão que a tela destaca e o que fazer com as mãos na placa. É onde quem olha para um botão apagado lê o que falta.
//!
//! Numa falha, a dica diz um passo por vez das regras de protocolo/README.md: primeiro a parada apertada, ou os 12 V fora, e só depois as saídas e o Reconhecer.

use super::musculo::Movimento;
use super::*;
use crate::ligacao::Estado;
use crate::programas::lista;
use crate::textos;

/// Quanto a parada fica apertada antes de alguém mexer nas saídas.
const DESCARGA_S: f64 = 15.0;
const APERTADA: &str = "O botão de parada está apertado.";
const SEM_TESTE: &str = "Falta o teste de partida.";

pub(super) struct Passo {
    /// o controle dele, se já está aceso
    pub gesto: Option<Gesto>,
    /// Em branco quando quem fala é a frase grande ou o aviso do canal.
    pub dica: String,
    pub placa: Option<NaPlaca>,
}

fn diz(dica: impl Into<String>) -> Passo {
    Passo { gesto: None, dica: dica.into(), placa: None }
}
fn clica(gesto: Gesto, dica: impl Into<String>) -> Passo {
    Passo { gesto: Some(gesto), ..diz(dica) }
}
/// Na placa simulada, as mãos são as caixas da outra janela.
fn na_outra(faz: &str) -> String {
    format!("Na janela \"Placa simulada\", {faz}.")
}

impl Painel {
    /// A placa do outro lado do cabo é a simulada, e estes são os resistores dela. A dica passa a cuidar deles também, e a dizer em que janela ficam os botões da placa.
    pub fn simula(&mut self, resistores: Rc<Cell<[bool; 3]>>) {
        self.resistores = Some(resistores);
    }

    /// O que a pessoa faz na placa, com a frase para a de verdade e a para a simulada.
    fn na_placa(&self, o_que: NaPlaca, na_real: impl Into<String>, na_simulada: String) -> Passo {
        let dica = if self.resistores.is_some() { na_simulada } else { na_real.into() };
        Passo { placa: Some(o_que), ..diz(dica) }
    }

    pub(super) fn o_passo(&self, inicia: bool) -> Passo {
        let mut passo = self.qual_passo(inicia);
        passo.placa = passo.placa.or_else(|| self.o_musculo());
        passo
    }

    fn qual_passo(&self, inicia: bool) -> Passo {
        if self.cabo.porta.is_none() {
            return match self.i_porta {
                _ if !self.pode_porta() => diz(""),
                0 if self.portas.is_empty() => diz(""),
                0 => clica(Gesto::ListaPortas, "Para começar, escolha a porta na lista."),
                _ => clica(Gesto::AbreOuFecha, "Para começar, clique em Abrir a porta."),
            };
        }
        let Some(e) = self.l.estado else { return diz("") };
        // no teste de partida também: o passo 4 dele pede para apertar e soltar
        if textos::so_sem_os_12v(e.motivo) && (!e.energizada() || e.fase == fase::TESTE) {
            return self.tira_os_12v(&e);
        }
        if !self.no_comando() {
            return self.sem_o_comando(&e);
        }
        match e.fase {
            fase::PARADA => self.para_armar(&e),
            fase::TESTE if e.passo == 4 => {
                let faz = if self.apertou { "agora desmarque" } else { "marque e desmarque" };
                self.na_placa(
                    NaPlaca::ApertaESolta,
                    "Aperte e solte o botão de parada da placa.",
                    na_outra(&format!("{faz} o botão de parada")),
                )
            }
            fase::TESTE => {
                let repete = if e.passo >= 5 { " Os passos 5 a 9 se repetem em cada canal." } else { "" };
                diz(format!("Teste, passo {} de 9.{repete}", e.passo))
            }
            fase::FALHA => self.na_falha(),
            _ if e.parada_apertada => diz(APERTADA),
            fase::ARMADA => match self.recusada {
                Some(x) => diz(textos::porque(x.resultado, x.campo)),
                // até a notícia seguinte o Iniciar já clicado ainda está aceso
                None if !inicia || self.l.por_contar() => diz(""),
                None if self.falta_aprender(&e) => {
                    clica(Gesto::Inicia, "Clique em Iniciar. Para usar o esforço, clique antes em Aprender.")
                }
                None => clica(Gesto::Inicia, "Clique em Iniciar."),
            },
            fase::LIGADA => self.para_dar_corrente(&e),
            _ => diz(""),
        }
    }

    fn sem_o_comando(&self, e: &Estado) -> Passo {
        let l = &self.l;
        match l.modo {
            _ if l.parada.is_some() || l.velho() => diz(""),
            Modo::Chamando if l.recusa.is_none() => diz("Esperando a placa aceitar o comando."),
            Modo::Chamando if l.recusa == Some(2) => self.na_placa(
                NaPlaca::Pareia,
                "Segure PAREAR na placa por 3 segundos.",
                na_outra("marque Segurar PAREAR por 3 s"),
            ),
            Modo::Chamando => diz("Veja o aviso na caixa Ligação."),
            _ if e.energizada() => diz(""),
            _ if l.quem == 1 => diz("Quem dá as ordens agora é o celular."),
            _ if l.tem_chave() && !l.outra_placa() => {
                clica(Gesto::Comanda, "Para dar ordens, clique antes em Comandar por este PC.")
            }
            _ if self.parado() => {
                clica(Gesto::Pede(Dialogo::Chave), "Para dar ordens, escolha antes a chave desta placa.")
            }
            _ => diz(""),
        }
    }

    /// Desarmar pode não ter desligado, ou a parada não funciona. Quem quer que comande, nada aqui manda soltar, testar ou reconhecer: antes têm de sair os 12 V.
    fn tira_os_12v(&self, e: &Estado) -> Passo {
        if e.motivo == 44 {
            return diz("Tire os 12 V. Não use esta placa.");
        }
        if e.parada_apertada {
            return diz(format!("{APERTADA} Tire os 12 V da placa."));
        }
        let aperte = "Aperte o botão de parada e tire os 12 V.";
        self.na_placa(NaPlaca::Aperta, aperte, aperte.into())
    }

    /// Quanto falta dos 15 s com a parada apertada, contados de quando este PC a viu assim. Nada: ela está solta.
    fn falta_descarregar(&self) -> Option<f64> {
        self.apertada_desde.map(|desde| (DESCARGA_S - (self.cabo.agora() - desde)).ceil())
    }

    fn na_falha(&self) -> Passo {
        let Some(falta) = self.falta_descarregar() else {
            return self.na_placa(
                NaPlaca::Aperta,
                "Aperte o botão de parada e deixe apertado.",
                na_outra("marque o botão de parada"),
            );
        };
        if falta > 0.0 {
            return diz(format!("{APERTADA} Espere {falta} s."));
        }
        if let Some(x) = self.recusada {
            // sem o cristal ela não sai da falha
            let travada = "A placa não aceitou. Desligue e ligue os 12 V.";
            return diz(if x.resultado == 4 { travada } else { textos::porque(x.resultado, x.campo) });
        }
        let dica = match self.resistores {
            Some(_) if self.com_resistor() => return self.tira_os_resistores(""),
            Some(_) => "Clique em Reconhecer a falha.",
            None => "Esvazie as três saídas e clique em Reconhecer a falha.",
        };
        let pode = self.l.pode(self.cabo.agora(), fase::FALHA);
        Passo { gesto: pode.then_some(Gesto::Reconhece), ..diz(dica) }
    }

    /// Parada: o que falta até o Armar.
    fn para_armar(&self, e: &Estado) -> Passo {
        let [vazias, carga, garra] = self.marcada.map(|x| x.is_some());
        let pronta = self.pronta() && !self.l.por_contar();
        if e.espera_s != 0 {
            let apertada = if e.parada_apertada { format!("{APERTADA} ") } else { String::new() };
            return diz(format!("{apertada}Espere {} s.", e.espera_s));
        }
        // com uma ordem a caminho, a placa pode estar começando o teste: o resistor posto agora o estragaria
        let a_caminho = self.l.esperando() || self.l.por_contar();
        let refaz = !e.testada || vazias && !(carga && garra);
        if let Some(passo) = self.acerta_os_resistores(refaz).filter(|_| !a_caminho) {
            return passo;
        }
        if e.parada_apertada {
            // na simulada o resistor entra e sai com um clique
            if let Some(falta) = self.falta_descarregar()
                && falta > 0.0
                && self.resistores.is_none()
            {
                return diz(format!("{APERTADA} Espere {falta} s para mexer na carga."));
            }
            let solte = na_outra("desmarque o botão de parada");
            return self.na_placa(NaPlaca::Solta, format!("{APERTADA} Para seguir, solte."), solte);
        }
        // falta de teste e parada apertada a placa já conta em toda notícia
        if let Some(x) = self.recusada.filter(|x| !matches!(x.resultado, 5 | 7)) {
            if !e.testada {
                return diz(format!("{SEM_TESTE} {}", textos::porque(x.resultado, x.campo)));
            }
            // a placa diz só o campo, e esta tela sabe o que há de errado nele
            let sabido = if x.resultado == 3 { self.o_que_escrever() } else { None };
            return sabido.unwrap_or_else(|| diz(textos::porque(x.resultado, x.campo)));
        }
        // o motivo 7 não diz se a pessoa não apertou ou se o botão não abre: a frase de cima manda não usar a placa no segundo caso
        let (teste, marque) = match e.motivo {
            7 => ("Se não deu tempo, clique em Testar.", "Se não deu tempo, marque as saídas vazias."),
            _ => ("Clique em Testar.", "Marque que as três saídas estão vazias."),
        };
        if carga && garra {
            let sequencia = self.ensaio.arquivo.is_some();
            let arma = if sequencia { "Clique em Armar e rodar." } else { "Clique em Armar." };
            return self.o_que_escrever().unwrap_or_else(|| clica(Gesto::Arma, arma));
        }
        match (vazias, e.testada) {
            (true, true) => clica(Gesto::Testa, "Clique em Testar para refazer o teste."),
            (true, false) => clica(Gesto::Testa, format!("{SEM_TESTE} {teste}")),
            (false, false) if !pronta => diz(SEM_TESTE),
            (false, false) => diz(format!("{SEM_TESTE} {marque}")),
            (false, true) if !pronta => diz(""),
            (false, true) => self
                .o_que_escrever()
                .unwrap_or_else(|| diz("Com a carga no lugar, marque as duas caixas ao lado de Armar.")),
        }
    }

    /// Com um valor que falta ou não serve, Armar só desmarcaria as confirmações.
    fn o_que_escrever(&self) -> Option<Passo> {
        let (_, dito) = self.ensaio.falta();
        (!dito.is_empty()).then(|| diz(dito))
    }

    /// Os campos do ensaio que a tela marca: os que faltam, e os que não servem. O que a pessoa está escrevendo agora, não.
    pub(super) fn os_que_faltam(&self) -> Vec<Campo> {
        let (mut campos, _) = self.ensaio.falta();
        campos.retain(|campo| Some(*campo) != self.ensaio.escrevendo);
        campos
    }

    /// Ligada e sem corrente nenhuma: como ela começa. Com a carga solta ela não começa.
    fn para_dar_corrente(&self, e: &Estado) -> Passo {
        let l = &self.l;
        if l.parada.is_some() || l.velho() || self.cabo.seq.is_some() {
            return diz("");
        }
        // o aviso da placa fica até a corrente subir de novo, mesmo com o resistor já de volta
        let voltou = |canal: usize| self.resistores.as_ref().is_some_and(|x| x.get()[canal - 1]);
        if let Some(canal) = l.canais.iter().find(|c| e.canais[*c - 1].solto && !voltou(**c)) {
            return self.na_placa(
                NaPlaca::Aperta,
                format!(
                    "Canal {canal}: carga solta. Aperte a parada e espere {DESCARGA_S} s para mexer nela."
                ),
                format!("Falta o resistor do canal {canal}. Marque antes o botão de parada."),
            );
        }
        let contraem: Vec<usize> = (1..=3).filter(|c| l.contraindo(*c)).collect();
        let contrai = !contraem.is_empty();
        // pelo esforço, quem fala é a caixa da T3, até o canal contrair. Acabada a contração ela só conta que percebeu, e a dica diz onde clicar de novo
        let esforco = self.pelo_esforco() && !contrai;
        let espera = esforco && self.musculo.recado != textos::PERCEBEU;
        if l.pedido.is_some() || espera || e.canais.iter().any(|k| k.pedida != 0) {
            return diz("");
        }
        // pelo esforço, a alça de antes do clique não vale: a corrente se escolhe na contração, no canal que contrai
        let quem = if self.pelo_esforco() { &contraem } else { &l.canais };
        let escolheu = esforco || quem.iter().any(|c| l.ponto(*c) > 0);
        match (e.por_toque && !contrai, escolheu) {
            (false, false) => match &contraem.iter().map(usize::to_string).collect::<Vec<_>>()[..] {
                [] => diz("Arraste a alça do canal para dar corrente."),
                [canal] => diz(format!("Arraste a alça do canal {canal} para dar corrente.")),
                varios => diz(format!("Arraste as alças dos canais {} para dar corrente.", lista(varios))),
            },
            (true, false) => diz("Arraste a alça do canal. Depois, clique no botão que o contrai."),
            // a pessoa já clicou, e a contração ainda não apareceu
            (true, true) if l.esperando() || l.por_contar() => diz(""),
            (true, true) => self.o_que_contrai(e),
            _ if e.por_toque => diz(""),
            // em ciclo a corrente só sobe com o canal contraindo, e ele pode demorar a começar, ou já não começar
            _ => {
                let escolhidos = || l.canais.iter().filter(|c| l.ponto(**c) > 0).map(|c| &e.canais[c - 1]);
                if escolhidos().any(|k| k.puxa) {
                    diz("")
                } else if escolhidos().any(|k| k.falta_s < e.resta_s) {
                    diz("A corrente sobe quando o canal contrair. Espere.")
                } else {
                    diz("O ensaio acaba antes da próxima contração.")
                }
            }
        }
    }

    /// Com uma corrente já escolhida: o botão que contrai o canal dela, se está aceso. Pelo esforço, o do movimento que acabou de contrair. No descanso, quanto falta para o primeiro acender.
    fn o_que_contrai(&self, e: &Estado) -> Passo {
        let movimentos = self.movimentos();
        let com_ponto = |m: &Movimento| match self.pelo_esforco() {
            true => self.e_o_ultimo_lido(m),
            false => m.canais.iter().any(|c| self.l.ponto(*c) > 0),
        };
        if let Some(i) = movimentos.iter().position(|m| com_ponto(m) && self.o_botao(Some(m)).liga) {
            let dica = format!("Agora clique em \"{}\", embaixo das barras.", movimentos[i].nome);
            return clica(Gesto::Contrai(Toque::Movimento(i)), dica);
        }
        let falta = |m: &Movimento| m.canais.iter().map(|c| e.canais[c - 1].falta_s).max().unwrap_or(0);
        let descansam = movimentos.iter().filter(|m| com_ponto(m) && falta(m) > 0);
        match descansam.min_by_key(|m| falta(m)) {
            Some(m) => diz(format!("Espere {} s. Depois, clique em \"{}\".", falta(m), m.nome)),
            None => diz(""),
        }
    }

    /// Na T3, armada por toque, com um perfil em que nada foi aprendido para este ensaio.
    fn falta_aprender(&self, e: &Estado) -> bool {
        let sabe = |m: Movimento| m.dentro && m.ponto.is_some();
        e.leitor && e.por_toque && self.perfil().is_some() && !self.movimentos().into_iter().any(sabe)
    }

    // ---- só na placa simulada ----

    fn com_resistor(&self) -> bool {
        self.resistores.as_ref().is_some_and(|x| x.get().contains(&true))
    }
    fn tira_os_resistores(&self, para_que: &str) -> Passo {
        let tire = na_outra(&format!("desmarque os resistores{para_que}"));
        self.na_placa(NaPlaca::Carga([false; 3]), "", tire)
    }
    /// Eles saem antes do teste, e entram antes de armar.
    fn acerta_os_resistores(&self, vai_testar: bool) -> Option<Passo> {
        let ha = self.resistores.as_ref()?.get();
        if vai_testar {
            return self.com_resistor().then(|| self.tira_os_resistores(" para testar"));
        }
        let canais = self.ensaio.canais();
        let faltam: Vec<String> = canais.iter().filter(|c| !ha[*c - 1]).map(usize::to_string).collect();
        let quais = match &faltam[..] {
            [] => return None,
            [canal] => format!("marque o resistor do canal {canal}"),
            _ => format!("marque os resistores dos canais {}", lista(&faltam)),
        };
        let deve = std::array::from_fn(|i| ha[i] || canais.contains(&(i + 1)));
        Some(self.na_placa(NaPlaca::Carga(deve), "", na_outra(&quais)))
    }
    /// Com uma leitura aberta na T3: o que o músculo faz agora. Quem diz isso na tela é a caixa dela.
    fn o_musculo(&self) -> Option<NaPlaca> {
        let p = self.l.pedido.as_ref().filter(|p| p.aceito && !p.largou)?;
        let canal = p.ponto.map(|x| x.canal + 1).or(p.canais.first().copied())?;
        match self.l.leitura(self.cabo.agora())?.fase {
            3 | 5 => Some(NaPlaca::Forca(canal)),
            2 | 4 => Some(NaPlaca::Relaxa),
            _ => None,
        }
    }
}
