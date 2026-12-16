//! Fixtures inválidas (`tests/fixtures/<subpasta>/<regra>-<n>.json`): cada arquivo é um conjunto de remendos sobre a
//! fixture mínima válida e a lista exata de erros `(regra, caminho)` esperados. Compartilhado pelos testes do formato
//! de aula, do mapa curricular e do banco.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::{Value, json};

use super::{Remendo, aplicar_remendos, banco_minima_valor, pasta_fixtures};

#[derive(Deserialize)]
pub struct Esperado {
    pub regra: String,
    pub caminho: String,
}

#[derive(Deserialize)]
pub struct Invalida {
    pub descricao: String,
    pub remendos: Vec<Remendo>,
    pub esperado: Vec<Esperado>,
}

/// As fixtures inválidas de uma subpasta de `tests/fixtures`, em ordem de nome.
pub fn invalidas(subpasta: &str) -> Vec<(String, Invalida)> {
    let pasta = pasta_fixtures().join(subpasta);
    let mut nomes: Vec<_> = std::fs::read_dir(&pasta)
        .unwrap_or_else(|e| panic!("não li {}: {e}", pasta.display()))
        .map(|e| e.expect("entrada da pasta").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    nomes.sort();
    nomes
        .into_iter()
        .map(|p| {
            let nome = p.file_name().expect("nome").to_string_lossy().into_owned();
            let texto = std::fs::read_to_string(&p).expect("ler fixture");
            let f = serde_json::from_str(&texto)
                .unwrap_or_else(|e| panic!("fixture {nome} mal formada: {e}"));
            (nome, f)
        })
        .collect()
}

/// Aplica os remendos de cada fixture da subpasta sobre `minimo` e confere que o validador (`carregar`, que devolve os
/// erros como `(código da regra, caminho)`; vazio se o documento é válido) dá **exatamente** os erros esperados.
/// Devolve quantas fixtures conferiu.
pub fn conferir_invalidas(
    subpasta: &str,
    minimo: &Value,
    carregar: impl Fn(&str) -> Vec<(String, String)>,
) -> usize {
    let todas = invalidas(subpasta);
    assert!(!todas.is_empty(), "nenhuma fixture em {subpasta}");
    let n = todas.len();
    for (nome, f) in todas {
        let valor = aplicar_remendos(minimo.clone(), &f.remendos);
        let texto = serde_json::to_string(&valor).expect("serializar remendada");
        let obtido = carregar(&texto);
        let esperado: Vec<(String, String)> = f
            .esperado
            .iter()
            .map(|e| (e.regra.clone(), e.caminho.clone()))
            .collect();
        assert_eq!(
            obtido, esperado,
            "fixture {nome} ({})\n  esperado: {esperado:#?}\n  obtido:   {obtido:#?}",
            f.descricao
        );
    }
    n
}

/// Os códigos de regra que alguma fixture da subpasta espera.
pub fn regras_cobertas(subpasta: &str) -> BTreeSet<String> {
    invalidas(subpasta)
        .into_iter()
        .flat_map(|(_, f)| f.esperado.into_iter().map(|e| e.regra))
        .collect()
}

/// O nome `<regra>-<n>.json` diz a regra que a fixture exercita; ela tem de aparecer em `esperado`.
pub fn conferir_nomes_das_fixtures(subpasta: &str) {
    for (nome, f) in invalidas(subpasta) {
        let regra = nome
            .trim_end_matches(".json")
            .rsplit_once('-')
            .expect("nome <regra>-<n>")
            .0
            .to_string();
        assert!(
            f.esperado.iter().any(|e| e.regra == regra),
            "fixture {nome} não espera a regra `{regra}`"
        );
    }
}

/// A questão 1 da mínima do banco (objetiva, `obmep-f1`) com o id `id`.
pub fn objetiva(id: &str) -> Value {
    let mut q = banco_minima_valor()["questoes"][0].clone();
    q["id"] = json!(id);
    q
}

/// Uma questão discursiva de um só item, com `valor` pontos de justificativa, do estilo `estilo` e da prova `prova`.
pub fn discursiva(id: &str, estilo: &str, prova: &str, nivel: &str, valor: u32) -> Value {
    json!({
        "id": id,
        "estilo": estilo,
        "topico": "topico-a",
        "valor": valor,
        "referencia": { "id": "ref", "prova": prova, "nivel": nivel, "ano": 2024, "questao": 1,
                        "observacao": "Só a estrutura." },
        "enunciado": "Um enunciado de teste.",
        "erros_previstos": [{ "id": "e-x", "tipo": "conceito", "descricao": "d", "origem": "o", "reacao": "r" }],
        "gabarito": { "discursiva": { "itens": [{
            "id": "a", "enunciado": "Item.",
            "criterios": [{ "id": "a-j", "tipo": "justificativa", "descricao": "Justifica.",
                            "pontos": valor, "erro": "e-x" }]
        }] } },
        "solucao": ["Um passo."],
        "ideia": "Uma ideia."
    })
}

/// O JSON de uma lista de teste (id `sim`) com as `questoes`; `simulado` é o estilo do simulado, se for um.
pub fn lista(simulado: Option<&str>, questoes: Vec<Value>) -> String {
    let mut l = json!({ "versao_formato": 1, "id": "sim", "titulo": "Simulado de teste", "questoes": questoes });
    if let Some(s) = simulado {
        l["simulado"] = json!(s);
    }
    l.to_string()
}

/// Uma questão objetiva do Canguru (Nível E), com id `sim-q{i}` e `valor` pontos, a partir da [`objetiva`].
pub fn canguru(i: usize, valor: u32) -> Value {
    let mut q = objetiva(&format!("sim-q{i:02}"));
    q["estilo"] = json!("canguru");
    q["valor"] = json!(valor);
    q["referencia"]["prova"] = json!("Canguru de Matemática Brasil");
    q["referencia"]["nivel"] = json!("Nível E");
    q["referencia"].as_object_mut().unwrap().remove("fase");
    q
}
