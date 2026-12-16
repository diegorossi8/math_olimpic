//! Embute o banco de questões (`banco/*.json`) e as aulas (`aulas/*.json`), na raiz do repositório, no binário: gera
//! `$OUT_DIR/banco_embutido.rs` (`BANCO_JSON`) e `$OUT_DIR/aulas_embutidas.rs` (`AULAS_JSON`), que `src/catalogo.rs`
//! inclui. Acrescentar um lote ou uma aula é só criar o arquivo na pasta.

#[path = "src/pasta_json.rs"]
mod pasta_json;

use std::path::PathBuf;

/// Embute os `.json` de `pasta` (relativa à raiz do repositório) em `$OUT_DIR/<arquivo_saida>` como `constante`;
/// devolve o caminho da pasta.
fn embutir(pasta: &str, constante: &str, arquivo_saida: &str) -> PathBuf {
    let manifesto = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let pasta_abs = manifesto.join("../..").join(pasta);
    let arquivos = pasta_json::jsons_da_pasta(&pasta_abs).unwrap_or_else(|e| {
        panic!("o build precisa da pasta `{pasta}/` na raiz do repositório: {e}")
    });
    println!("cargo:rerun-if-changed={}", pasta_abs.display());
    for arquivo in &arquivos {
        println!("cargo:rerun-if-changed={}", arquivo.display());
    }
    let saida = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join(arquivo_saida);
    std::fs::write(&saida, pasta_json::fonte_embutida(constante, &arquivos))
        .unwrap_or_else(|e| panic!("falhou ao escrever {}: {e}", saida.display()));
    pasta_abs
}

fn main() {
    let banco = embutir("banco", "BANCO_JSON", "banco_embutido.rs");
    // O caminho da pasta, para `catalogo::PASTA_BANCO` (testes e ferramentas): um lugar só.
    println!("cargo:rustc-env=OLIMPIC_PASTA_BANCO={}", banco.display());
    embutir("aulas", "AULAS_JSON", "aulas_embutidas.rs");
}
