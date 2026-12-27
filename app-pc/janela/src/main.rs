//! O programa do PC para as placas T2 e T3. Só para bancada, com carga artificial. Nunca com uma pessoa ligada à placa.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use janela::janela::{pasta_de_perfis, roda};
use nucleo::painel::{Meios, Painel};
use nucleo::porta::Seriais;

fn main() {
    let meios = Meios::deste_pc(Box::new(Seriais), pasta_de_perfis());
    roda(Painel::novo(meios, "Placa T2: bancada pelo PC"), |_, _, _| ());
}
