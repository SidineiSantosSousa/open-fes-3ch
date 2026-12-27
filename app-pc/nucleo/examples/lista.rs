//! Escreve ../programas/LISTA.md: os programas, com o texto que o PC e o aplicativo mostram.
//! Uso, na pasta app-pc: `cargo run --example lista`

use nucleo::programas::{Biblioteca, Estudo, pulsos};
use std::collections::BTreeSet;

const LISTA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../programas/LISTA.md");

fn main() -> std::io::Result<()> {
    std::fs::write(LISTA, pagina(Biblioteca::nossa()))
}

fn pagina(b: &Biblioteca) -> String {
    let mut partes = vec![
        format!("# Os {} programas e o lugar dos eletrodos", b.programas.len()),
        "> Registros do que foi estudado, **não recomendação**. A placa é só para carga artificial. A escolha para uma pessoa cabe a um profissional de saúde.".into(),
        "Página gerada por [lista.rs](../app-pc/nucleo/examples/lista.rs) a partir de [programas.json](programas.json). Não a edite.".into(),
        "**Placas.** A T2 é a placa atual do projeto. A T3 é a próxima versão, com um leitor de músculo; o circuito e o programa dela ainda não estão na cópia pública.".into(),
        "**Como ler o desenho.** É a mão direita, com os dedos para cima. O número no eletrodo é o canal. Borda cheia: o estudo descreve o lugar. Borda tracejada: o estudo diz só o músculo ou nada, e o lugar veio de outra fonte. É uma região aproximada, não o ponto certo para cada pessoa.".into(),
        format!("**Palavras.** {}", b.palavras),
    ];
    for g in &b.grupos {
        partes.push(format!("## {}", g.nome));
        partes.extend(g.resumo.clone());
        partes.extend(b.do_grupo(&g.codigo).into_iter().flat_map(|p| programa(b, p)));
    }
    partes.join("\n\n") + "\n"
}

fn programa(b: &Biblioteca, p: &Estudo) -> Vec<String> {
    let e = &p.eletrodos;
    let pulsos = match p.etapas.as_slice() {
        [] => format!(" {}", pulsos(p, 0)),
        etapas => {
            let linhas = etapas.iter().enumerate().map(|(i, x)| format!("\n- {}: {}", x.nome, pulsos(p, i)));
            format!("\n{}", linhas.collect::<String>())
        }
    };
    let canais: BTreeSet<usize> = e.pontos.iter().map(|x| x.canal).collect();
    let lugares = canais.into_iter().map(|c| {
        let lugares: Vec<&str> = e.pontos.iter().filter(|x| x.canal == c).map(|x| &*x.lugar).collect();
        format!("\n- Canal {c}: {}", lugares.join(" "))
    });
    let tamanho = match &e.tamanho {
        Some(t) => format!("Tamanho no estudo: {t}."),
        None => "O estudo não diz o tamanho.".into(),
    };
    let fonte = e.fonte.as_ref().map_or(String::new(), |f| format!(" Lugar tirado de: {f}"));

    let mut partes = vec![
        format!("### {}", p.nome),
        format!(
            "<img src=\"imagens/{}.svg\" height=\"380\" alt=\"Lugar dos eletrodos no antebraço\">",
            p.codigo
        ),
        p.para.clone(),
        format!("**No estudo:** {}", p.dose),
        format!("**Resultado:** {}", p.resultado),
        format!("**Pulsos:**{pulsos}"),
    ];
    partes.extend(p.observacao.as_ref().map(|o| format!("**Atenção:** {o}")));
    partes.extend([
        format!("**Eletrodos.** {}.\n{}", p.onde, lugares.collect::<String>()),
        format!("{} {tamanho}{fonte}", format!("{} {}", b.precisao[&e.precisao], e.texto).trim_end()),
        format!("Fonte: {} [Abrir o estudo]({})", p.fonte, p.link),
    ]);
    partes
}

#[test]
fn a_lista_esta_em_dia() {
    let lista = std::fs::read_to_string(LISTA).expect("não achei programas/LISTA.md").replace("\r\n", "\n");
    let nova = pagina(Biblioteca::nossa());
    let muda = lista.lines().zip(nova.lines()).find(|(a, b)| a != b);
    assert!(muda.is_none() && lista == nova, "rode `cargo run --example lista`: {muda:#?}");
}
