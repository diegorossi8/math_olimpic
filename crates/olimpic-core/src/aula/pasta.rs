//! A pasta de aulas (`aulas/`): listar os `.json` e carregar todas as aulas, num lugar só para a ferramenta
//! `validar-aula` e para os testes do curso.

use std::path::{Path, PathBuf};

use super::{AulaValida, carregar};
use crate::validacao::carregar_pasta;

/// Todas as aulas de uma pasta, já validadas, na ordem de nome do arquivo. Erro se algum arquivo for ilegível ou a
/// aula for inválida: a mensagem cita o arquivo e as violações.
pub fn aulas_da_pasta(pasta: &Path) -> Result<Vec<(PathBuf, AulaValida)>, String> {
    carregar_pasta(pasta, carregar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::minima_texto;
    use crate::validacao::jsons_da_pasta;

    /// Uma pasta temporária que some quando o teste termina (passando ou falhando).
    struct PastaDeTeste(PathBuf);

    impl std::ops::Deref for PastaDeTeste {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for PastaDeTeste {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn pasta_de_teste(nome: &str) -> PastaDeTeste {
        // `CARGO_TARGET_TMPDIR` só existe nos testes de integração; aqui vale a pasta temporária do sistema.
        let pasta = std::env::temp_dir().join(format!("olimpic-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(pasta.join("sub")).expect("criar pasta");
        PastaDeTeste(pasta)
    }

    fn nomes(caminhos: &[PathBuf]) -> Vec<String> {
        caminhos
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn json_da_pasta_em_ordem_de_nome_sem_subpasta_nem_outras_extensoes() {
        let pasta = pasta_de_teste("pasta-aulas-ordem");
        for nome in ["b.json", "a.json"] {
            std::fs::write(pasta.join(nome), minima_texto()).unwrap();
        }
        std::fs::write(pasta.join("notas.txt"), "não é aula").unwrap();
        std::fs::write(pasta.join("sub").join("c.json"), "{ quebrado").unwrap();
        let arquivos = jsons_da_pasta(&pasta).expect("pasta legível");
        assert_eq!(nomes(&arquivos), ["a.json", "b.json"]);
        assert!(jsons_da_pasta(&pasta.join("nao-existe")).is_err());
    }

    #[test]
    fn aulas_da_pasta_carrega_todas_e_o_erro_cita_o_arquivo() {
        let pasta = pasta_de_teste("pasta-aulas-carga");
        std::fs::write(pasta.join("a.json"), minima_texto()).unwrap();
        let aulas = aulas_da_pasta(&pasta).expect("a mínima é válida");
        assert_eq!(aulas.len(), 1);
        assert!(aulas[0].0.ends_with("a.json"));

        let invalida = minima_texto().replace("\"versao_formato\": 1", "\"versao_formato\": 9");
        assert_ne!(invalida, minima_texto(), "a troca tem de pegar");
        std::fs::write(pasta.join("b.json"), invalida).unwrap();
        let erro = aulas_da_pasta(&pasta).expect_err("b.json é inválida");
        assert!(
            erro.contains("b.json") && erro.starts_with("ERRO: "),
            "{erro}"
        );
    }
}
