//! O painel novo contra as gravações da janela antiga: os mesmos gestos e as mesmas voltas, com os mesmos bytes no cabo, as mesmas horas e os mesmos arquivos, têm de dar os mesmos envios, as mesmas linhas no registro, os mesmos efeitos, os mesmos arquivos e, depois de cada passo, a mesma `Vista`, inteira.
//!
//! Linhas de uma gravação. Vista e arquivos trazem só o que mudou:
//! - `{"painel": número, "t": ms, "parede": segundos desde 1970 no ms zero, "titulo", "disco", "e", "v"}`: abriu uma janela;
//! - `{"d": ms desde o passo anterior, "g": gesto, "r": falso, se devolveu falso}`: a pessoa fez alguma coisa;
//! - `{"d", "n": ms que o cabo levou para responder, "le": bytes ou {"erro"}, "esc": a tecla está embaixo, "quebra": um erro de dentro logo depois}`: uma volta. Sem "n", a porta está fechada;
//! - `{"chave": [pedaços], "nome"}` e `{"quebrou": texto}`: as outras duas entradas do painel;
//! - `{"x": voltas, "n"}`: voltas em que nada mudou;
//! - `{"antes": {arquivo: conteúdo}}`, `{"escrevendo": campo}`, `{"tranca": arquivo}`, `{"destranca": arquivo}` e `{"nega": sim}`: o que mudou em volta;
//! - `{"corta": motivo}`: dali em diante o teste antigo mexeu por dentro, e não há o que repetir.
//!
//! Num passo, "arquivos" são os que a pessoa abriu; "e", o que passou pelo cabo e pelo sorteio; "diz", o registro; "disco", o que mudou na pasta dos perfis; e "v", na vista.

mod comum;
mod gravado;

use comum::{Pasta, hora_local, segura};
use gravado::*;
use nucleo::painel::{Ajuste, Caixa, Campo, Dialogo, Gesto, Meios, Painel, Toque, Vista, VistaLeitor};
use nucleo::perfis::{ARQUIVO, JANELAS};
use nucleo::porta::{Fonte, Porta};
use nucleo::relogio::{Calendario, Hora};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::{self, File};
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::SystemTime;

/// O texto de um defeito cujo erro só existe em Python.
const ERRO: &str = "erro de teste";
/// Quem segura o arquivo deixa os outros lerem, e mais nada (`FILE_SHARE_READ`).
const SO_LER: u32 = 1;

/// Linhas em que a causa dada pelo Windows vem em outras palavras: diferença aceita, com a frase em volta igual.
static DO_WINDOWS: AtomicU64 = AtomicU64::new(0);
/// Gestos mandados a controles apagados.
static APAGADOS: AtomicU64 = AtomicU64::new(0);

// ---- o mundo do painel ----

/// Responde o que a gravação diz que responderam ao antigo, e anota tudo o que ouve. Aqui nada dá pânico: dentro do painel ele viraria um defeito.
#[derive(Default)]
struct Mundo {
    ms: i64,
    parede: i64,
    /// por tipo de pedido, o que falta responder neste passo
    responde: HashMap<String, VecDeque<Value>>,
    le: Value,
    ouviu: Vec<Value>,
}

impl Mundo {
    /// A resposta gravada para o próximo pedido deste tipo. Um pedido a mais aparece no que ele ouviu.
    fn resposta(&mut self, tipo: &str) -> Value {
        self.responde.get_mut(tipo).and_then(VecDeque::pop_front).unwrap_or(Value::Null)
    }
    /// Abrir e enviar: 0, ou a frase do erro.
    fn pede(&mut self, tipo: &str, o_que: Value) -> Result<(), String> {
        let r = self.resposta(tipo);
        let r = r.get(2).cloned().unwrap_or(json!(0));
        self.ouviu.push(json!([tipo, o_que, r]));
        r.as_str().map_or(Ok(()), |erro| Err(erro.into()))
    }
}

type Passado = Rc<RefCell<Mundo>>;
struct Portas(Passado);
struct Fio(Passado);
struct Folhinha(Passado);

impl Fonte for Portas {
    fn portas(&self) -> Vec<String> {
        let mut m = self.0.borrow_mut();
        let ha = m.resposta("portas").get(1).cloned().unwrap_or(json!([]));
        m.ouviu.push(json!(["portas", ha]));
        serde_json::from_value(ha).unwrap_or_default()
    }
    fn abre(&self, nome: &str) -> Result<Box<dyn Porta>, String> {
        self.0.borrow_mut().pede("abre", nome.into())?;
        Ok(Box::new(Fio(self.0.clone())))
    }
}

impl Porta for Fio {
    fn le(&mut self) -> Result<Vec<u8>, String> {
        let mut m = self.0.borrow_mut();
        m.ouviu.push(json!(["le"]));
        match m.le.take() {
            Value::Null => Ok(vec![]),
            x => x.get("erro").map_or_else(|| Ok(bytes(&x)), |e| Err(texto(e).into())),
        }
    }
    fn escreve(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.borrow_mut().pede("envia", escreve(b))
    }
}

impl Drop for Fio {
    fn drop(&mut self) {
        self.0.borrow_mut().ouviu.push(json!(["fecha"]));
    }
}

impl Calendario for Folhinha {
    fn agora(&self) -> i64 {
        let m = self.0.borrow();
        m.parede + m.ms.div_euclid(1000)
    }
    fn local(&self, quando: i64) -> Hora {
        hora_local(quando)
    }
}

// ---- os arquivos ----

/// Onde ficam os arquivos que a pessoa abre.
fn abertos(pasta: &Pasta) -> PathBuf {
    pasta.caminho().join("abertos")
}
/// A dos perfis só existe depois que alguém guarda alguma coisa nela.
fn perfis(pasta: &Pasta) -> PathBuf {
    pasta.caminho().join("perfis")
}

/// O que há num arquivo da gravação. Do que é grande demais só vem o tamanho. Nada: ele não existe.
fn conteudo(x: &Value) -> Option<Vec<u8>> {
    if x.is_null() {
        return None;
    }
    Some(match (x.get("tamanho"), x.get("pedacos")) {
        (Some(n), _) => vec![b' '; inteiro(n) as usize],
        (_, Some(chave)) => itens(chave).iter().flat_map(bytes).collect(),
        _ => bytes(x),
    })
}

fn poe(pasta: PathBuf, arquivos: &Value) {
    fs::create_dir_all(&pasta).unwrap();
    for (nome, x) in arquivos.as_object().expect("esperava arquivos") {
        match conteudo(x) {
            Some(b) => fs::write(pasta.join(nome), b).unwrap(),
            None => drop(fs::remove_file(pasta.join(nome))),
        }
    }
}

/// Um arquivo lido, com a data que ele tinha.
type Lido = (Option<SystemTime>, Vec<u8>);

/// O que a pessoa faria nos controles que estão apagados. Na janela antiga isso não existe: ali o Windows não deixa clicar.
fn apagados(v: &Vista) -> Vec<Gesto> {
    let mut nao_pode = vec![];
    let mut confere = |liga: bool, gesto: Gesto| {
        if !liga {
            nao_pode.push(gesto);
        }
    };
    confere(v.portas.liga, Gesto::ListaPortas);
    confere(v.portas.liga, Gesto::EscolhePorta(1));
    confere(v.b_porta.liga, Gesto::AbreOuFecha);
    confere(v.b_chave.liga, Gesto::Pede(Dialogo::Chave));
    confere(v.b_sequencia.liga, Gesto::Pede(Dialogo::Sequencia));
    confere(v.b_programa.liga, Gesto::Pede(Dialogo::Programas));
    confere(v.b_comanda.liga, Gesto::Comanda);
    confere(v.b_testa.liga, Gesto::Testa);
    confere(v.b_arma.liga, Gesto::Arma);
    confere(v.b_inicia.liga, Gesto::Inicia);
    confere(v.b_reconhece.liga, Gesto::Reconhece);
    confere(v.vazias.liga, Gesto::Marca(Caixa::Vazias, true));
    confere(v.carga.liga, Gesto::Marca(Caixa::Carga, true));
    confere(v.garra.liga, Gesto::Marca(Caixa::Garra, true));
    for (campo, escrito) in Campo::VALORES.into_iter().zip(&v.campos) {
        confere(escrito.liga, Gesto::Digita(campo, "7".into()));
    }
    confere(v.toque.liga, Gesto::PorToque(!v.toque.sim));
    for i in 0..3 {
        let (canal, k) = (i + 1, &v.canais[i]);
        confere(v.inclui[i].liga, Gesto::Inclui(canal, !v.inclui[i].sim));
        confere(v.inicio[i].liga, Gesto::Digita(Campo::Inicio(canal), "7".into()));
        confere(k.zera, Gesto::Corrente(canal, Ajuste::Zerar));
        confere(k.menos, Gesto::Corrente(canal, Ajuste::Menos));
        confere(k.mais, Gesto::Corrente(canal, Ajuste::Mais));
        confere(v.b_toque[i].liga, Gesto::Contrai(Toque::Movimento(i)));
    }
    confere(v.b_todos.liga, Gesto::Contrai(Toque::Todos));
    confere(v.b_solta.liga, Gesto::Contrai(Toque::Soltar));

    // sem a placa T3, nada da caixa dela
    let nada = VistaLeitor::default();
    let x = v.leitor.as_ref().unwrap_or(&nada);
    confere(x.esforco.liga, Gesto::PeloEsforco(!x.esforco.sim));
    for (tempo, segundos) in x.tempos.iter().zip(JANELAS) {
        confere(tempo.liga, Gesto::Tempo(segundos));
    }
    confere(x.perfis.liga, Gesto::EscolhePerfil(0));
    confere(x.b_novo.liga, Gesto::NovoPerfil);
    confere(x.b_apaga.liga, Gesto::ApagaPerfil);
    confere(x.nome.liga, Gesto::NomePerfil("x".into()));
    confere(x.b_guarda.liga, Gesto::GuardaPerfil);
    confere(x.b_desiste.liga, Gesto::DesistePerfil);
    for (i, m) in x.movimentos.iter().enumerate() {
        confere(m.aprende.liga, Gesto::Aprende(i));
        confere(m.prova.liga, Gesto::Prova(i));
        confere(m.facil.liga, Gesto::Facilita(i));
        confere(m.dificil.liga, Gesto::Dificulta(i));
    }
    nao_pode
}

// ---- um painel e a gravação dele ----

struct Repete {
    // nesta ordem eles se desfazem: a pasta por último
    painel: Painel,
    presos: HashMap<String, File>,
    pasta: Pasta,
    mundo: Passado,
    /// a vista antiga de agora
    vista: Value,
    /// a vista nova que já se provou igual a ela, o que mais se perguntou, e quantos campos isso tem
    provada: Option<(Vista, Value, u64)>,
    /// a pasta dos perfis: como a gravação diz, e como está aqui
    disco: BTreeMap<String, Vec<u8>>,
    daqui: BTreeMap<String, Lido>,
}

/// O que se ouviu tem de ser isto. Ler o cabo vem sempre primeiro, e "n" diz se ele foi lido.
fn ouve(linha: &Value) -> Vec<Value> {
    let leu = linha.get("n").map(|_| json!(["le"]));
    leu.into_iter().chain(lista(linha, "e").iter().cloned()).collect()
}
fn lista<'a>(linha: &'a Value, nome: &str) -> &'a [Value] {
    linha.get(nome).map_or(&[], |x| itens(x))
}

impl Repete {
    fn abre(linha: &Value) -> Repete {
        let pasta = Pasta::nova();
        fs::create_dir_all(abertos(&pasta)).unwrap();
        if let Some(d) = linha.get("disco") {
            poe(perfis(&pasta), d);
        }
        let mundo = Passado::default();
        (mundo.borrow_mut().ms, mundo.borrow_mut().parede) =
            (inteiro(&linha["t"]), inteiro(&linha["parede"]));
        prepara(&mundo, &ouve(linha), Value::Null);
        let (relogio, sorteio) = (mundo.clone(), mundo.clone());
        let meios = Meios {
            fonte: Box::new(Portas(mundo.clone())),
            agora: Rc::new(move || relogio.borrow().ms as f64 / 1000.0),
            sorteia: Box::new(move |n| {
                let mut m = sorteio.borrow_mut();
                let b = m.resposta("sorteia").get(1).map_or_else(|| vec![0; n], |x| de_hex(texto(x)));
                m.ouviu.push(json!(["sorteia", hex(&b)]));
                b
            }),
            calendario: Box::new(Folhinha(mundo.clone())),
            pasta: perfis(&pasta),
        };
        let painel = Painel::novo(meios, texto(&linha["titulo"]));
        let mut repete = Repete {
            painel,
            presos: HashMap::new(),
            pasta,
            mundo,
            vista: linha["v"].clone(),
            provada: None,
            disco: BTreeMap::new(),
            daqui: BTreeMap::new(),
        };
        repete.muda_o_disco(linha.get("disco"));
        repete
    }

    fn muda_o_disco(&mut self, muda: Option<&Value>) {
        for (nome, x) in muda.and_then(Value::as_object).into_iter().flatten() {
            match conteudo(x) {
                Some(b) => drop(self.disco.insert(nome.clone(), b)),
                None => drop(self.disco.remove(nome)),
            }
        }
    }
    /// Relê os arquivos dos perfis que mudaram de data ou de tamanho, ou todos.
    fn olha_o_disco(&mut self, todos: bool) {
        let mut agora = BTreeMap::new();
        for x in fs::read_dir(perfis(&self.pasta)).into_iter().flatten() {
            let x = x.unwrap();
            let (nome, dados) = (x.file_name().to_string_lossy().into_owned(), x.metadata().unwrap());
            let quando = dados.modified().ok();
            let era = self.daqui.remove(&nome);
            let igual = era.filter(|(data, b)| *data == quando && b.len() as u64 == dados.len());
            let vale = igual.filter(|_| !todos || self.presos.contains_key(&nome));
            let lido = vale.unwrap_or_else(|| (quando, fs::read(x.path()).unwrap()));
            agora.insert(nome, lido);
        }
        self.daqui = agora;
    }

    /// O que mudou em volta, sem a pessoa e sem o relógio. Falso: esta linha não é disso.
    fn em_volta(&mut self, linha: &Value) -> bool {
        let perfis = perfis(&self.pasta);
        if let Some(muda) = linha.get("antes") {
            poe(perfis, muda);
            self.muda_o_disco(Some(muda));
        } else if let Some(campo) = linha.get("escrevendo") {
            self.painel.escrevendo(serde_json::from_value(campo.clone()).expect("um campo"));
        } else if let Some(nome) = linha.get("tranca") {
            self.olha_o_disco(true);
            let preso = segura(&perfis.join(texto(nome)));
            self.presos.insert(texto(nome).into(), preso);
        } else if let Some(nome) = linha.get("destranca") {
            self.presos.remove(texto(nome));
        } else if let Some(nega) = linha.get("nega") {
            // quem quiser ainda lê, mas não troca
            self.presos.remove(ARQUIVO);
            if *nega == true {
                let preso = File::options().read(true).share_mode(SO_LER).open(perfis.join(ARQUIVO)).unwrap();
                self.presos.insert(ARQUIVO.into(), preso);
            }
        } else {
            return false;
        }
        true
    }

    /// Faz no novo o que a linha diz que se fez no antigo, e devolve o que ele respondeu.
    fn faz(&mut self, linha: &Value) -> Value {
        if let Some(gesto) = linha.get("g") {
            let mut gesto = serde_json::from_value(gesto.clone()).expect("um gesto");
            if let Gesto::Arquivo(Some(caminho)) = &mut gesto {
                *caminho = abertos(&self.pasta).join(&*caminho);
            }
            return self.painel.faz(gesto).into();
        }
        if let Some(chave) = linha.get("chave") {
            let deu = self.painel.usa_chave(&junta(chave), texto(&linha["nome"]));
            return deu.map_or_else(|e| json!({ "erro": e }), |()| true.into());
        }
        if let Some(erro) = linha.get("quebrou") {
            self.painel.quebrou(texto(erro));
            return true.into();
        }
        self.painel.tique(linha.get("esc").is_some());
        if linha.get("quebra").is_some() {
            self.painel.quebrou(ERRO);
        }
        true.into()
    }

    /// Um passo: põe o relógio, o cabo e os arquivos como estavam, faz, e compara tudo.
    fn anda(&mut self, linha: &Value, conta: &mut Conta) -> Result<(), String> {
        let ouviu = ouve(linha);
        self.mundo.borrow_mut().ms += linha.get("d").map_or(0, inteiro) + linha.get("n").map_or(0, inteiro);
        prepara(&self.mundo, &ouviu, linha.get("le").cloned().unwrap_or(Value::Null));
        if let Some(aqui) = linha.get("arquivos") {
            poe(abertos(&self.pasta), aqui);
        }
        let ditas = self.painel.registro().len();
        let r = self.faz(linha);
        conta.passos += 1;

        if linha.get("v").is_some() {
            self.provada = None;
        }
        for (caminho, x) in linha.get("v").and_then(Value::as_object).into_iter().flatten() {
            let onde = self.vista.pointer_mut(caminho).ok_or_else(|| format!("a vista não tem {caminho}"))?;
            *onde = x.clone();
        }
        self.muda_o_disco(linha.get("disco"));
        let diz = lista(linha, "diz");
        compara_o_registro(diz, &self.painel.registro()[ditas..], &mut conta.campos)?;
        self.compara(linha.get("r").unwrap_or(&json!(true)), &r, "o que devolveu", conta)?;
        let efeitos = json!(self.painel.efeitos());
        self.compara(linha.get("efeitos").unwrap_or(&json!([])), &efeitos, "efeitos", conta)?;
        self.igual(ouviu, conta)?;
        self.apagado_nao_faz_nada()?;
        let pessoa = linha.get("n").is_none();
        self.compara_o_disco(pessoa || linha.get("disco").is_some(), conta)
    }
    fn apagado_nao_faz_nada(&mut self) -> Result<(), String> {
        let (antes, ditas) = (self.painel.vista().clone(), self.painel.registro().len());
        let gestos = apagados(&antes);
        APAGADOS.fetch_add(gestos.len() as u64, Relaxed);
        let calado = gestos.into_iter().all(|gesto| self.painel.faz(gesto))
            && self.painel.registro().len() == ditas
            && self.painel.efeitos().is_empty()
            && self.mundo.borrow().ouviu.is_empty()
            && *self.painel.vista() == antes;
        match calado {
            true => Ok(()),
            false => Err(format!("um controle apagado fez alguma coisa, destes: {:?}", apagados(&antes))),
        }
    }
    fn compara(&self, antigo: &Value, novo: &Value, o_que: &str, conta: &mut Conta) -> Result<(), String> {
        diferenca(o_que, antigo, novo, &mut conta.campos).map_or(Ok(()), Err)
    }
    /// O que o mundo ouviu, a vista inteira e o que mais se pergunta ao painel.
    fn igual(&mut self, ouviu: Vec<Value>, conta: &mut Conta) -> Result<(), String> {
        let ouviu_o_novo = Value::Array(std::mem::take(&mut self.mundo.borrow_mut().ouviu));
        self.compara(&Value::Array(ouviu), &ouviu_o_novo, "cabo e sorteio", conta)?;
        let p = &self.painel;
        let mais = json!({
            "energia": p.energia(), "defeito": p.defeito(), "dialogo": p.dialogo(), "estudo": p.estudo(),
        });
        // se de lá para cá nada mudou em nenhum dos dois, continuam iguais
        if let Some((vista, antes, campos)) = &self.provada
            && (vista, antes) == (p.vista(), &mais)
        {
            conta.campos += campos;
            return Ok(());
        }
        let mut vista = json!(p.vista());
        for (nome, x) in mais.as_object().into_iter().flatten() {
            vista[nome] = x.clone();
        }
        // A dica ganhou o próximo passo da pessoa, diferença aceita: o que o antigo já dizia vem primeiro, igual.
        // Menos em dois casos: quando antes de tudo têm de sair os 12 V, e com a parada já apertada por 15 s, que é a hora de reconhecer a falha.
        // Depois de um defeito ela se apaga, e a antiga ficava
        let (dica, nova) = (texto(&self.vista["t_dica"]), texto(&vista["t_dica"]));
        let outra = nova.contains(" os 12 V") || nova.ends_with("clique em Reconhecer a falha.");
        if nova.starts_with(dica) || outra || p.defeito() && nova.is_empty() {
            vista["t_dica"] = dica.into();
        }
        let antes = conta.campos;
        self.compara(&self.vista, &vista, "vista", conta)?;
        self.provada = Some((p.vista().clone(), mais, conta.campos - antes));
        Ok(())
    }
    fn compara_o_disco(&mut self, todos: bool, conta: &mut Conta) -> Result<(), String> {
        self.olha_o_disco(todos);
        let (la, aqui): (Vec<_>, Vec<_>) = (self.disco.keys().collect(), self.daqui.keys().collect());
        self.compara(&json!(la), &json!(aqui), "a pasta dos perfis", conta)?;
        for (nome, b) in &self.disco {
            self.compara(&escreve(b), &escreve(&self.daqui[nome].1), nome, conta)?;
        }
        Ok(())
    }
}

fn prepara(mundo: &Passado, ouve: &[Value], le: Value) {
    let mut m = mundo.borrow_mut();
    m.ouviu.clear();
    m.responde.clear();
    m.le = le;
    for x in ouve {
        m.responde.entry(texto(&x[0]).into()).or_default().push_back(x.clone());
    }
}

/// As linhas novas do registro. Onde o antigo repete o que o Windows disse, só a frase em volta tem de ser a mesma.
fn compara_o_registro(antigo: &[Value], novo: &[String], campos: &mut u64) -> Result<(), String> {
    let mut esperado = antigo.to_vec();
    for (x, novo) in esperado.iter_mut().zip(novo) {
        let Some(em_volta) = x.get("antes").map(texto) else {
            continue;
        };
        if novo.len() > em_volta.len() && novo.starts_with(em_volta) {
            DO_WINDOWS.fetch_add(1, Relaxed);
            *x = json!(novo);
        }
    }
    diferenca("registro", &json!(esperado), &json!(novo), campos).map_or(Ok(()), Err)
}

fn repete(_: &str, linhas: &[Value], conta: &mut Conta) -> Result<(), String> {
    let mut agora: Option<Repete> = None;
    for (n, linha) in linhas.iter().enumerate() {
        if linha.get("painel").is_some() {
            let mut r = Repete::abre(linha);
            conta.nascidos += 1;
            r.igual(ouve(linha), conta).map_err(|d| format!("linha {}, ao abrir: {d}", n + 1))?;
            agora = Some(r);
            continue;
        }
        if linha.get("corta").is_some() {
            agora = None;
            continue;
        }
        let r = agora.as_mut().ok_or_else(|| format!("linha {}: sem painel", n + 1))?;
        if r.em_volta(linha) {
            continue;
        }
        let uma = linha.get("x").map(|_| linha.get("n").map_or(json!({}), |n| json!({ "n": n })));
        let (voltas, passo) = uma.as_ref().map_or((1, linha), |volta| (inteiro(&linha["x"]), volta));
        for _ in 0..voltas {
            let deu = r.anda(passo, conta);
            deu.map_err(|d| {
                let feito = ["g", "chave", "quebrou"].into_iter().find(|k| linha.get(k).is_some());
                let o_que = match feito {
                    Some("g") => linha["g"].to_string(),
                    outro => outro.unwrap_or("uma volta").to_string(),
                };
                format!("linha {}, aos {} ms, {o_que}: {d}", n + 1, r.mundo.borrow().ms)
            })?;
        }
    }
    Ok(())
}

#[test]
fn o_painel_responde_como_a_janela_antiga() {
    repete_todas("painel", repete);
    println!(
        "painel: {} linhas com a causa do Windows em outras palavras, {} gestos em controles apagados",
        DO_WINDOWS.load(Relaxed),
        APAGADOS.load(Relaxed)
    );
}
