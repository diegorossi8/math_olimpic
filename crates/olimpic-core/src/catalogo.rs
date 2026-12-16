//! Qual aula a sala dá: no app, a **aula da vez da trilha** ([`aula`] valida a pedida; ver [`crate::trilha`]).
//! [`aula_em_uso`] é só a aula da montagem sem trilha: a piloto, `aulas/galinhas-e-coelhos.json`, trocada em **uma**
//! linha ([`AULA_EM_USO_JSON`]). A fixture mínima de teste (em `tests/fixtures/aulas/`) é só dos testes de mecânica.
//! Também guarda o mapa curricular do curso (`curriculo/mapa-curricular.json`), em [`MAPA_CURRICULAR_JSON`], e o
//! banco de questões embutido (`banco/*.json`), em [`BANCO_JSON`] e [`banco()`], e as aulas do curso (`aulas/*.json`),
//! embutidas em [`AULAS_JSON`] e carregadas sob demanda por [`aula`].

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Deserialize;

use crate::aula::{AulaValida, carregar};
use crate::banco::{self, ListaValida};
use crate::curriculo::{self, MapaValido};

/// O JSON da aula que a sala carrega.
pub const AULA_EM_USO_JSON: &str = include_str!("../../../aulas/galinhas-e-coelhos.json");

/// A pasta `aulas/` do repositório, em tempo de compilação. **Só para testes e ferramentas**: a sala embute a aula com
/// `include_str!` ([`AULA_EM_USO_JSON`]) e não lê o disco.
pub const PASTA_AULAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../aulas");

/// A pasta `banco/` do repositório (listas de questões), em tempo de compilação. **Só para testes e ferramentas**.
pub const PASTA_BANCO: &str = env!("OLIMPIC_PASTA_BANCO");

/// A aula em uso, já validada.
pub fn aula_em_uso() -> Arc<AulaValida> {
    Arc::new(carregar(AULA_EM_USO_JSON).expect(
        "a aula em uso é inválida: rode `cargo test -p olimpic-core catalogo` e `validar-aula` para ver os erros",
    ))
}

/// O JSON do mapa curricular: tópicos, ordem de ensino e a classificação das provas da amostra.
pub const MAPA_CURRICULAR_JSON: &str = include_str!("../../../curriculo/mapa-curricular.json");

/// O mapa curricular do curso, já validado.
pub fn mapa_curricular() -> Arc<MapaValido> {
    Arc::new(curriculo::carregar(MAPA_CURRICULAR_JSON).expect(
        "o mapa curricular é inválido: rode `cargo test -p olimpic-core --test curriculo` para ver os erros",
    ))
}

/// Carrega um texto embutido e confere que o `id` dele é o nome do arquivo. Embutido inválido é pânico, com a `ajuda`
/// (o que rodar para ver os erros): o banco e as aulas passam por aqui.
fn validar_embutido<T, E>(
    tipo: &str,
    nome: &str,
    texto: &str,
    carregar: impl Fn(&str) -> Result<T, Vec<E>>,
    id: impl Fn(&T) -> &str,
    ajuda: &str,
) -> T {
    let valido = carregar(texto)
        .unwrap_or_else(|e| panic!("{tipo} `{nome}` é inválido ({} erro(s)): {ajuda}", e.len()));
    assert_eq!(
        id(&valido),
        nome,
        "{tipo} `{nome}.json` tem outro `id`: {ajuda}"
    );
    valido
}

// `BANCO_JSON: &[(&str, &str)]`: `(id da lista, texto do JSON)` de cada `banco/*.json`, em ordem de nome. Gerado pelo
// `build.rs`: acrescentar um lote é só criar `banco/<id>.json`, sem lista à mão.
include!(concat!(env!("OUT_DIR"), "/banco_embutido.rs"));

/// O banco de questões embutido, já validado (cada arquivo, o nome igual ao `id`, e o conjunto contra o mapa curricular).
pub fn banco() -> Arc<[ListaValida]> {
    const AJUDA: &str = "rode `cargo test -p olimpic-core --test banco` para ver os erros";
    let listas: Vec<ListaValida> = BANCO_JSON
        .iter()
        .map(|&(nome, texto)| {
            validar_embutido(
                "o banco embutido",
                nome,
                texto,
                banco::carregar,
                |l| l.lista().id.as_str(),
                AJUDA,
            )
        })
        .collect();
    let erros = banco::conferir_banco(&listas, &mapa_curricular());
    assert!(
        erros.is_empty(),
        "o banco embutido não confere com o mapa curricular ({} erro(s)): {AJUDA}",
        erros.len()
    );
    listas.into()
}

// `AULAS_JSON: &[(&str, &str)]`: `(id da aula, texto do JSON)` de cada `aulas/*.json`, em ordem de nome. Gerado pelo
// `build.rs`, como o banco.
include!(concat!(env!("OUT_DIR"), "/aulas_embutidas.rs"));

const AJUDA_AULAS: &str = "rode `cargo test -p olimpic-core catalogo` para ver os erros";

/// Os ids das aulas embutidas, em ordem de nome de arquivo.
pub fn ids_das_aulas() -> Vec<&'static str> {
    AULAS_JSON.iter().map(|&(id, _)| id).collect()
}

/// A aula embutida `id`, validada na hora (só a pedida): `None` se não existe. Aula embutida inválida é pânico.
pub fn aula(id: &str) -> Option<Arc<AulaValida>> {
    let &(nome, texto) = AULAS_JSON.iter().find(|&&(nome, _)| nome == id)?;
    let aula = validar_embutido(
        "a aula embutida",
        nome,
        texto,
        carregar,
        |a| a.aula().id.as_str(),
        AJUDA_AULAS,
    );
    Some(Arc::new(aula))
}

/// Só o que a leitura leve dos títulos precisa de uma aula (o resto do arquivo é ignorado, sem validar).
#[derive(Deserialize)]
struct Cabecalho {
    id: String,
    titulo: String,
}

/// O título de cada aula embutida, por id, sem validar as aulas (a trilha mostra todas de uma vez).
pub fn titulos_das_aulas() -> Arc<BTreeMap<String, String>> {
    let titulos = AULAS_JSON
        .iter()
        .map(|&(nome, texto)| {
            let c: Cabecalho = serde_json::from_str(texto).unwrap_or_else(|e| {
                panic!(
                    "a aula embutida `{nome}` não tem `id` e `titulo` legíveis ({e}): {AJUDA_AULAS}"
                )
            });
            (c.id, c.titulo)
        })
        .collect();
    Arc::new(titulos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aula_em_uso_e_valida() {
        let aula = aula_em_uso();
        assert_eq!(aula.aula().titulo, "Galinhas e coelhos: quatro métodos");
    }

    #[test]
    fn pasta_aulas_tem_a_piloto() {
        let piloto = std::path::Path::new(PASTA_AULAS).join("galinhas-e-coelhos.json");
        assert_eq!(
            std::fs::read_to_string(&piloto).expect("a piloto está em aulas/"),
            AULA_EM_USO_JSON
        );
    }

    #[test]
    fn mapa_curricular_e_valido() {
        let mapa = mapa_curricular();
        assert!(!mapa.mapa().topicos.is_empty());
        assert!(mapa.topico("galinhas-e-coelhos").is_some());
    }

    #[test]
    fn banco_embutido_e_a_pasta() {
        let arquivos = crate::pasta_json::jsons_da_pasta(std::path::Path::new(PASTA_BANCO))
            .expect("a pasta banco/ existe");
        assert_eq!(BANCO_JSON.len(), arquivos.len());
        for (&(nome, texto), arquivo) in BANCO_JSON.iter().zip(&arquivos) {
            assert_eq!(arquivo.file_stem().unwrap().to_string_lossy(), nome);
            assert_eq!(
                std::fs::read_to_string(arquivo).expect("ler o arquivo do banco"),
                texto,
                "o embutido de `{nome}` envelheceu: o build.rs não rodou de novo"
            );
        }
    }

    #[test]
    fn banco_embutido_e_valido() {
        assert_eq!(banco().len(), BANCO_JSON.len());
    }

    #[test]
    fn aulas_embutidas_sao_a_pasta() {
        let arquivos = crate::pasta_json::jsons_da_pasta(std::path::Path::new(PASTA_AULAS))
            .expect("a pasta aulas/ existe");
        assert_eq!(AULAS_JSON.len(), 50);
        assert_eq!(AULAS_JSON.len(), arquivos.len());
        for (&(nome, texto), arquivo) in AULAS_JSON.iter().zip(&arquivos) {
            assert_eq!(arquivo.file_stem().unwrap().to_string_lossy(), nome);
            assert_eq!(
                std::fs::read_to_string(arquivo).expect("ler o arquivo da aula"),
                texto,
                "o embutido de `{nome}` envelheceu: o build.rs não rodou de novo"
            );
        }
    }

    #[test]
    fn toda_aula_embutida_e_valida_com_o_id_do_arquivo() {
        let ids = ids_das_aulas();
        assert_eq!(ids.len(), 50);
        for id in ids {
            let a = aula(id).unwrap_or_else(|| panic!("`{id}` deveria existir"));
            assert_eq!(a.aula().id, id);
        }
    }

    #[test]
    fn aula_inexistente_e_none() {
        assert!(aula("nao-existe").is_none());
        assert!(aula("").is_none());
    }

    #[test]
    fn embutidas_casam_com_o_mapa() {
        let erros = curriculo::conferir_aulas(&mapa_curricular(), &ids_das_aulas());
        assert!(erros.is_empty(), "{erros:?}");
    }

    #[test]
    fn titulos_leves_iguais_aos_da_aula() {
        let titulos = titulos_das_aulas();
        assert_eq!(titulos.len(), 50);
        for id in ids_das_aulas() {
            assert_eq!(titulos[id], aula(id).unwrap().aula().titulo, "{id}");
        }
    }
}
