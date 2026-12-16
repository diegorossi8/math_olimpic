//! Auxiliares dos testes de integração do formato de aula (compartilhados por `formato_aula.rs` e `validar_aula.rs`).
#![allow(dead_code)]

use std::path::PathBuf;

pub mod aulas;
pub mod banco;
pub mod figuras;
pub mod fixtures;
pub mod poligonos;

use olimpic_core::aula::Referencia;
use olimpic_core::curriculo::MapaValido;
use serde_json::Value;

/// Toda observação de referência (de aula ou de questão do banco) começa assim: só a estrutura, nunca o enunciado.
pub const PREFIXO_OBSERVACAO: &str = "Só a estrutura:";

/// A referência é uma questão da amostra do tópico no mapa curricular (mesma prova, ano, fase e número) ou uma
/// evidência do tópico?
pub fn referencia_na_amostra(mapa: &MapaValido, topico: &str, r: &Referencia) -> bool {
    let amostra = mapa.questoes_do_topico(topico);
    let da_amostra = amostra.iter().any(|q| {
        q.fonte.prova == r.prova
            && q.fonte.ano == r.ano
            && q.fonte.fase == r.fase
            && Some(q.questao) == r.questao.map(u32::from)
    });
    let evidencia = mapa.topico(topico).is_some_and(|t| {
        t.evidencias.iter().any(|v| {
            v.prova == r.prova && v.ano == r.ano && v.fase == r.fase && v.questao == r.questao
        })
    });
    da_amostra || evidencia
}

/// A raiz do repositório (`aulas/`, `docs/`, `curriculo/`).
pub fn raiz_do_repositorio() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// `crates/olimpic-core/tests/fixtures`.
pub fn pasta_fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// O texto de uma fixture de `tests/fixtures/<subpasta>/<arquivo>`.
pub fn fixture_texto(subpasta: &str, arquivo: &str) -> String {
    let caminho = pasta_fixtures().join(subpasta).join(arquivo);
    std::fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não li {}: {e}", caminho.display()))
}

fn fixture_valor(subpasta: &str, arquivo: &str) -> Value {
    serde_json::from_str(&fixture_texto(subpasta, arquivo))
        .unwrap_or_else(|e| panic!("a fixture {subpasta}/{arquivo} não é JSON válido: {e}"))
}

/// O texto da aula mínima válida.
pub fn minima_texto() -> String {
    fixture_texto("aulas", "minima.json")
}

pub fn minima_valor() -> Value {
    fixture_valor("aulas", "minima.json")
}

/// O texto do mapa curricular mínimo e válido.
pub fn curriculo_minimo_texto() -> String {
    fixture_texto("curriculo", "minimo.json")
}

pub fn curriculo_minimo_valor() -> Value {
    fixture_valor("curriculo", "minimo.json")
}

/// O texto da lista mínima e válida do banco de questões.
pub fn banco_minima_texto() -> String {
    fixture_texto("banco", "minima.json")
}

pub fn banco_minima_valor() -> Value {
    fixture_valor("banco", "minima.json")
}

/// Um remendo de fixture inválida: `op` é `trocar`, `remover` ou `inserir`; `caminho` é um JSON Pointer.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Remendo {
    pub op: String,
    pub caminho: String,
    #[serde(default)]
    pub valor: Value,
}

/// Aplica os remendos, na ordem. `inserir` com índice de array insere nessa posição e `-` acrescenta no fim; em objeto
/// cria a chave. Entra em pânico, com mensagem clara, se o caminho não existir (fixture quebrada).
pub fn aplicar_remendos(mut valor: Value, remendos: &[Remendo]) -> Value {
    for r in remendos {
        let (pai, ultimo) = r
            .caminho
            .rsplit_once('/')
            .unwrap_or_else(|| panic!("caminho de remendo sem `/`: {}", r.caminho));
        let ultimo = ultimo.replace("~1", "/").replace("~0", "~");
        let alvo = valor.pointer_mut(pai).unwrap_or_else(|| {
            panic!(
                "remendo {} `{}`: o caminho pai `{pai}` não existe",
                r.op, r.caminho
            )
        });
        match (r.op.as_str(), alvo) {
            ("trocar", Value::Array(v)) => {
                let i = indice(&ultimo, &r.caminho);
                assert!(
                    i < v.len(),
                    "remendo trocar `{}`: índice fora do array",
                    r.caminho
                );
                v[i] = r.valor.clone();
            }
            ("trocar", Value::Object(m)) => {
                assert!(
                    m.contains_key(&ultimo),
                    "remendo trocar `{}`: a chave não existe (use inserir)",
                    r.caminho
                );
                m.insert(ultimo, r.valor.clone());
            }
            ("remover", Value::Array(v)) => {
                let i = indice(&ultimo, &r.caminho);
                assert!(
                    i < v.len(),
                    "remendo remover `{}`: índice fora do array",
                    r.caminho
                );
                v.remove(i);
            }
            ("remover", Value::Object(m)) => {
                assert!(
                    m.remove(&ultimo).is_some(),
                    "remendo remover `{}`: a chave não existe",
                    r.caminho
                );
            }
            ("inserir", Value::Array(v)) => {
                let i = if ultimo == "-" {
                    v.len()
                } else {
                    indice(&ultimo, &r.caminho)
                };
                assert!(
                    i <= v.len(),
                    "remendo inserir `{}`: índice fora do array",
                    r.caminho
                );
                v.insert(i, r.valor.clone());
            }
            ("inserir", Value::Object(m)) => {
                assert!(
                    !m.contains_key(&ultimo),
                    "remendo inserir `{}`: a chave já existe (use trocar)",
                    r.caminho
                );
                m.insert(ultimo, r.valor.clone());
            }
            (op, outro) => panic!(
                "remendo `{op}` em `{}`: o pai é {outro:?}, que não aceita isso",
                r.caminho
            ),
        }
    }
    valor
}

fn indice(texto: &str, caminho: &str) -> usize {
    texto
        .parse()
        .unwrap_or_else(|_| panic!("índice `{texto}` inválido no caminho `{caminho}`"))
}
