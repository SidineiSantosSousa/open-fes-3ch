//! Contas e números escritos do mesmo jeito em todo o programa.

/// Arredonda para o inteiro mais perto; no meio, para o par.
pub fn arredonda(x: f64) -> i64 {
    x.round_ties_even() as i64
}

/// Arredonda em uma casa decimal.
pub(crate) fn arredonda1(x: f64) -> f64 {
    format!("{x:.1}").parse().unwrap_or(x)
}

/// Até seis algarismos e sem zeros sobrando: 0.5, 20, 33.3333.
pub fn curto(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let cientifico = format!("{x:.5e}");
    let (mantissa, expoente) = cientifico.split_once('e').unwrap_or((&cientifico, "0"));
    let expoente: i32 = expoente.parse().unwrap_or(0);
    let apara = |t: &str| match t.contains('.') {
        true => t.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => t.to_string(),
    };
    if (-4..6).contains(&expoente) {
        apara(&format!("{x:.*}", (5 - expoente) as usize))
    } else {
        let sinal = if expoente < 0 { '-' } else { '+' };
        format!("{}e{sinal}{:02}", apara(mantissa), expoente.abs())
    }
}

/// O número curto, com vírgula.
pub(crate) fn virg(x: f64) -> String {
    curto(x).replace('.', ",")
}

/// Com casas fixas e vírgula.
pub fn fixo(x: f64, casas: usize) -> String {
    format!("{x:.casas$}").replace('.', ",")
}

/// Centésimos de mA escritos em mA: 0,0, 20,5 ou 1,25.
pub fn ma(k: i32) -> String {
    fixo(f64::from(k) / 100.0, if k % 10 == 0 { 1 } else { 2 })
}

/// Décimos de microvolt escritos em µV.
pub fn uv(d: i32) -> String {
    let x = f64::from(d) / 10.0;
    let numero = if d < 1000 { fixo(x, 1) } else { arredonda(x).to_string() };
    format!("{numero} µV")
}

/// Espaço em branco para separar palavras e aparar textos: os do Unicode e os quatro separadores antigos do ASCII.
pub(crate) fn espaco(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}
