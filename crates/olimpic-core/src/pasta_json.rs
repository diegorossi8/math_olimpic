//! Os `.json` de uma pasta e a fonte Rust que os embute no binário. **Só `std`**: o `build.rs` inclui este arquivo com
//! `#[path = "src/pasta_json.rs"] mod pasta_json;` e o crate o usa também, para as duas pontas concordarem.

use std::path::{Path, PathBuf};

/// Os `.json` diretos de uma pasta, em ordem de nome (subpastas e outras extensões ficam de fora).
pub fn jsons_da_pasta(pasta: &Path) -> Result<Vec<PathBuf>, String> {
    let entradas = std::fs::read_dir(pasta)
        .map_err(|e| format!("não consegui ler a pasta {}: {e}", pasta.display()))?;
    let mut arquivos: Vec<PathBuf> = entradas
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json"))
        .collect();
    arquivos.sort();
    Ok(arquivos)
}

/// O código Rust da constante `constante` (`BANCO_JSON`, `AULAS_JSON`): um `(nome do arquivo sem ".json", texto)` por
/// arquivo, o texto vindo de `include_str!` com o caminho absoluto (escrito como literal Rust, que escapa barras e
/// aspas).
// No crate só os testes usam esta função; quem a usa de verdade é o `build.rs`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn fonte_embutida(constante: &str, arquivos: &[PathBuf]) -> String {
    let mut fonte = format!("pub const {constante}: &[(&str, &str)] = &[\n");
    for arquivo in arquivos {
        let nome = arquivo
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        fonte.push_str(&format!(
            "    ({nome:?}, include_str!({:?})),\n",
            arquivo.display().to_string()
        ));
    }
    fonte.push_str("];\n");
    fonte
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/banco-embutido")
    }

    #[test]
    fn fonte_embutida_so_os_json_diretos_em_ordem() {
        let arquivos = jsons_da_pasta(&fixture()).expect("a fixture existe");
        let nomes: Vec<_> = arquivos
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(nomes, ["a.json", "b.json"]);
        let fonte = fonte_embutida("BANCO_JSON", &arquivos);
        let (a, b) = (fonte.find("\"a\""), fonte.find("\"b\""));
        assert!(a.is_some() && b.is_some() && a < b, "{fonte}");
        assert_eq!(fonte.matches("include_str!").count(), 2, "{fonte}");
        assert!(
            !fonte.contains("leia") && !fonte.contains("\"c\""),
            "{fonte}"
        );
    }

    #[test]
    fn fonte_embutida_de_pasta_vazia_e_lista_vazia() {
        assert_eq!(
            fonte_embutida("BANCO_JSON", &[]),
            "pub const BANCO_JSON: &[(&str, &str)] = &[\n];\n"
        );
    }

    #[test]
    fn fonte_embutida_usa_o_nome_da_constante() {
        let arquivos = jsons_da_pasta(&fixture()).expect("a fixture existe");
        let aulas = fonte_embutida("AULAS_JSON", &arquivos);
        let banco = fonte_embutida("BANCO_JSON", &arquivos);
        assert!(
            aulas.starts_with("pub const AULAS_JSON: &[(&str, &str)] = &[\n"),
            "{aulas}"
        );
        assert!(
            banco.starts_with("pub const BANCO_JSON: &[(&str, &str)] = &[\n"),
            "{banco}"
        );
        assert!(!aulas.contains("BANCO_JSON") && !banco.contains("AULAS_JSON"));
    }

    #[test]
    fn pasta_que_nao_existe_da_mensagem() {
        let erro = jsons_da_pasta(Path::new("/nao/existe/mesmo")).unwrap_err();
        assert!(erro.contains("não consegui ler a pasta"), "{erro}");
    }
}
