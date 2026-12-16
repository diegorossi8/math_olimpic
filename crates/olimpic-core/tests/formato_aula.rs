//! Testes do formato de aula: a mínima passa, cada fixture inválida dá exatamente os erros esperados e toda regra do
//! validador tem fixture.

mod comum;

use comum::fixtures::{conferir_invalidas, conferir_nomes_das_fixtures, regras_cobertas};
use comum::{Remendo, aplicar_remendos, minima_texto, minima_valor};
use olimpic_core::aula::{Passo, Regra, UsoPergunta, carregar};

#[test]
fn minima_e_valida() {
    let v =
        carregar(&minima_texto()).unwrap_or_else(|e| panic!("a mínima deveria ser válida: {e:?}"));
    let aula = v.aula();
    assert_eq!(aula.etapas.len(), 6);
    let variacoes = aula
        .perguntas()
        .filter(|(_, _, q)| q.uso == UsoPergunta::Variacao)
        .count();
    assert_eq!(variacoes, 4);
}

#[test]
fn minima_ida_e_volta() {
    let primeira = carregar(&minima_texto()).expect("mínima");
    let json = serde_json::to_string_pretty(primeira.aula()).expect("serializar");
    let segunda =
        carregar(&json).unwrap_or_else(|e| panic!("a aula serializada deveria carregar: {e:?}"));
    assert_eq!(primeira.aula(), segunda.aula());
}

#[test]
fn cada_invalida_da_exatamente_o_erro_esperado() {
    conferir_invalidas("aulas-invalidas", &minima_valor(), |texto| {
        match carregar(texto) {
            Ok(_) => vec![],
            Err(erros) => erros
                .iter()
                .map(|e| (e.regra.codigo().to_string(), e.caminho.clone()))
                .collect(),
        }
    });
}

#[test]
fn cada_regra_tem_fixture() {
    let cobertas = regras_cobertas("aulas-invalidas");
    for e in &cobertas {
        assert!(
            Regra::de_codigo(e).is_some(),
            "fixture usa o código `{e}`, que não existe"
        );
    }
    let sem: Vec<_> = Regra::TODAS
        .iter()
        .filter(|r| !cobertas.contains(r.codigo()))
        .map(|r| r.codigo())
        .collect();
    assert!(sem.is_empty(), "regras sem fixture: {sem:?}");
    assert_eq!(Regra::TODAS.len(), 33);
}

#[test]
fn fixtures_com_a_regra_principal_no_nome() {
    conferir_nomes_das_fixtures("aulas-invalidas");
}

#[test]
fn sintaxe_quebrada() {
    let erros = carregar("{\"versao_formato\": 1,").expect_err("JSON quebrado");
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert_eq!(erros[0].regra, Regra::Json);
    assert!(
        erros[0].mensagem.starts_with("JSON malformado"),
        "{}",
        erros[0].mensagem
    );
    assert!(
        erros[0].mensagem.contains("linha 1"),
        "{}",
        erros[0].mensagem
    );
}

#[test]
fn texto_sobrando() {
    let erros =
        carregar(&format!("{} {{}}", minima_texto().trim_end())).expect_err("texto sobrando");
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert_eq!(erros[0].regra, Regra::Json);
    assert!(
        erros[0].mensagem.contains("sobrando"),
        "{}",
        erros[0].mensagem
    );
}

#[test]
fn apagar_no_fim_e_aceito() {
    let remendo = Remendo {
        op: "inserir".into(),
        caminho: "/etapas/5/passos/-".into(),
        valor: serde_json::json!({ "apagar": "q-ancora-1" }),
    };
    let valor = aplicar_remendos(minima_valor(), &[remendo]);
    let v = carregar(&valor.to_string())
        .unwrap_or_else(|e| panic!("apagar no fim deveria passar: {e:?}"));
    assert!(matches!(
        v.aula().etapas[5].passos.last(),
        Some(Passo::Apagar(_))
    ));
}

#[test]
fn mensagens_de_estrutura_em_portugues() {
    let valor = aplicar_remendos(
        minima_valor(),
        &[Remendo {
            op: "remover".into(),
            caminho: "/erros_previstos/0/reacao".into(),
            valor: serde_json::Value::Null,
        }],
    );
    let erros = carregar(&valor.to_string()).expect_err("sem reacao");
    assert_eq!(erros.len(), 1);
    assert!(
        erros[0].mensagem.starts_with("falta o campo `reacao`"),
        "{}",
        erros[0].mensagem
    );
    assert!(
        erros[0].mensagem.contains("linha "),
        "{}",
        erros[0].mensagem
    );
}
