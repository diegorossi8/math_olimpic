//! Testes do banco de questões: a lista mínima passa, cada fixture inválida dá exatamente os erros esperados, toda
//! regra do validador tem fixture, os simulados seguem o formato oficial e a pasta `banco/` do repositório é válida.

mod comum;

use std::path::Path;

use comum::banco::{confere_ineditas_no_banco, referencias_repetidas};
use comum::fixtures::{
    canguru, conferir_invalidas, conferir_nomes_das_fixtures, discursiva, lista, objetiva,
    regras_cobertas,
};
use comum::{
    Remendo, aplicar_remendos, banco_minima_texto, banco_minima_valor, curriculo_minimo_texto,
};
use olimpic_core::banco::{
    Estilo, RegraBanco, TipoQuestao, carregar, conferir_banco, listas_da_pasta,
};
use olimpic_core::catalogo::{PASTA_BANCO, mapa_curricular};
use olimpic_core::curriculo;
use serde_json::{Value, json};

/// Os erros de um texto como `(código da regra, caminho)`; vazio se a lista é válida.
fn erros_de(texto: &str) -> Vec<(String, String)> {
    match carregar(texto) {
        Ok(_) => vec![],
        Err(erros) => erros
            .iter()
            .map(|e| (e.regra.codigo().to_string(), e.caminho.clone()))
            .collect(),
    }
}

fn par(regra: &str, caminho: &str) -> (String, String) {
    (regra.to_string(), caminho.to_string())
}

#[test]
fn minima_e_valida() {
    let v = carregar(&banco_minima_texto())
        .unwrap_or_else(|e| panic!("a mínima deveria ser válida: {e:?}"));
    let l = v.lista();
    assert_eq!(l.questoes.len(), 2);
    assert_eq!(l.simulado, None);
    let tipos: Vec<_> = l.questoes.iter().map(|q| q.tipo()).collect();
    assert_eq!(tipos, [TipoQuestao::Objetiva, TipoQuestao::Discursiva]);
    let valores: Vec<_> = l.questoes.iter().map(|q| q.valor).collect();
    assert_eq!(valores, [1, 20]);
}

#[test]
fn minima_ida_e_volta() {
    let primeira = carregar(&banco_minima_texto()).expect("mínima");
    let json = serde_json::to_string_pretty(primeira.lista()).expect("serializar");
    let segunda =
        carregar(&json).unwrap_or_else(|e| panic!("a lista serializada deveria carregar: {e:?}"));
    assert_eq!(primeira.lista(), segunda.lista());
}

#[test]
fn cada_invalida_da_exatamente_o_erro_esperado() {
    let n = conferir_invalidas("banco-invalidas", &banco_minima_valor(), erros_de);
    assert!(n >= 28, "faltam fixtures: {n}");
}

/// A regra que só sai de `conferir_banco` (testada à parte).
const SO_DO_CRUZAMENTO: [RegraBanco; 1] = [RegraBanco::TopicoInexistente];

#[test]
fn cada_regra_tem_fixture() {
    let cobertas = regras_cobertas("banco-invalidas");
    for e in &cobertas {
        assert!(
            RegraBanco::de_codigo(e).is_some(),
            "fixture usa o código `{e}`, que não existe"
        );
    }
    let sem: Vec<_> = RegraBanco::TODAS
        .iter()
        .filter(|r| !SO_DO_CRUZAMENTO.contains(r))
        .filter(|r| !cobertas.contains(r.codigo()))
        .map(|r| r.codigo())
        .collect();
    assert!(sem.is_empty(), "regras sem fixture: {sem:?}");
    assert_eq!(RegraBanco::TODAS.len(), 21);
    assert_eq!(
        RegraBanco::TODAS.len() - SO_DO_CRUZAMENTO.len(),
        20,
        "o validador tem 20 regras"
    );
}

#[test]
fn fixtures_com_a_regra_principal_no_nome() {
    conferir_nomes_das_fixtures("banco-invalidas");
}

#[test]
fn simulado_completo_e_valido() {
    // OBMEP 1ª fase: 20 questões de 1 ponto.
    let vinte: Vec<Value> = (1..=20)
        .map(|i| objetiva(&format!("sim-q{i:02}")))
        .collect();
    assert_eq!(erros_de(&lista(Some("obmep-f1"), vinte.clone())), vec![]);
    assert_eq!(
        erros_de(&lista(Some("obmep-f1"), vinte[..19].to_vec())),
        [par("simulado", "questoes")]
    );
    // Sem a marca de simulado, a mesma lista de 19 é só uma lista.
    assert_eq!(erros_de(&lista(None, vinte[..19].to_vec())), vec![]);

    // Canguru: 24 questões, 8 de 3, 8 de 4 e 8 de 5 pontos.
    let valor_do = |i: usize| 3 + (i / 8) as u32;
    let mut vinte_e_quatro: Vec<Value> = (0..24).map(|i| canguru(i + 1, valor_do(i))).collect();
    assert_eq!(
        erros_de(&lista(Some("canguru"), vinte_e_quatro.clone())),
        vec![]
    );
    vinte_e_quatro[7]["valor"] = json!(4);
    vinte_e_quatro[8]["valor"] = json!(3);
    assert_eq!(
        erros_de(&lista(Some("canguru"), vinte_e_quatro)),
        [par("simulado", "questoes[7].valor")]
    );
}

#[test]
fn opm_aceita_valores_crescentes_de_2_a_6() {
    let opm = |valores: &[u32]| {
        valores
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                discursiva(
                    &format!("sim-q{}", i + 1),
                    "opm",
                    "OPM",
                    "Categoria do 6º ano",
                    v,
                )
            })
            .collect::<Vec<_>>()
    };
    for ok in [[2, 3, 3, 3, 3, 4, 4], [2, 2, 3, 3, 4, 4, 6]] {
        assert_eq!(erros_de(&lista(Some("opm"), opm(&ok))), vec![], "{ok:?}");
    }
    assert_eq!(
        erros_de(&lista(Some("opm"), opm(&[2, 4, 3, 3, 3, 4, 4]))),
        [par("simulado", "questoes[2].valor")]
    );
    assert_eq!(
        erros_de(&lista(Some("opm"), opm(&[2, 3, 3, 3, 3, 4]))),
        [par("simulado", "questoes")]
    );
    // Uma questão solta de 7 pontos não existe na OPM; as de 2 e 6 existem.
    assert_eq!(
        erros_de(&lista(None, opm(&[7]))),
        [par("valor-do-estilo", "questoes[0].valor")]
    );
    assert_eq!(erros_de(&lista(None, opm(&[2, 6]))), vec![]);
}

#[test]
fn conferir_banco_acusa_topico_e_ids_repetidos() {
    let mapa = curriculo::carregar(&curriculo_minimo_texto()).expect("o mapa mínimo é válido");
    let minima = carregar(&banco_minima_texto()).expect("mínima");
    assert_eq!(conferir_banco(std::slice::from_ref(&minima), &mapa), vec![]);

    let valor = aplicar_remendos(
        banco_minima_valor(),
        &[Remendo {
            op: "trocar".into(),
            caminho: "/questoes/0/topico".into(),
            valor: json!("nao-existe"),
        }],
    );
    let sem_topico = carregar(&valor.to_string()).expect("o tópico só é conferido no cruzamento");
    let erros = conferir_banco(&[sem_topico], &mapa);
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert_eq!(erros[0].regra, RegraBanco::TopicoInexistente);
    assert_eq!(erros[0].caminho, "minima/questoes[0].topico");

    let erros = conferir_banco(&[minima.clone(), minima], &mapa);
    let obtido: Vec<_> = erros
        .iter()
        .map(|e| (e.regra.codigo(), e.caminho.as_str()))
        .collect();
    assert_eq!(
        obtido,
        [
            ("id-duplicado", "minima/id"),
            ("id-duplicado", "minima/questoes[0].id"),
            ("id-duplicado", "minima/questoes[1].id"),
        ]
    );
}

#[test]
fn banco_do_repositorio_e_valido() {
    let listas = listas_da_pasta(Path::new(PASTA_BANCO)).unwrap_or_else(|e| panic!("{e}"));
    for (arquivo, v) in &listas {
        assert_eq!(
            arquivo.file_stem().and_then(|s| s.to_str()),
            Some(v.lista().id.as_str()),
            "o nome do arquivo {} tem de ser o id da lista",
            arquivo.display()
        );
    }
    let so_listas: Vec<_> = listas.into_iter().map(|(_, v)| v).collect();
    let erros = conferir_banco(&so_listas, &mapa_curricular());
    assert!(
        erros.is_empty(),
        "o banco não bate com o mapa curricular: {erros:#?}"
    );
}

/// A mínima com `figura` na questão 1 (`aplicar_remendos` troca o valor no caminho).
fn com_figura(figura: &str) -> String {
    aplicar_remendos(
        banco_minima_valor(),
        &[Remendo {
            op: "trocar".into(),
            caminho: "/questoes/1/figura".into(),
            valor: json!(figura),
        }],
    )
    .to_string()
}

#[test]
fn figura_de_40_caracteres_passa_e_de_41_nao_mesmo_com_caixa() {
    // Conta caracteres, não bytes: '─' e '│' têm 3 bytes cada.
    let caixa = |n: usize| format!("┌{}┐\n│{}│", "─".repeat(n - 2), " ".repeat(n - 2));
    assert_eq!(erros_de(&com_figura(&caixa(40))), vec![]);
    assert_eq!(
        erros_de(&com_figura(&caixa(41))),
        // As duas linhas da caixa passam do limite.
        [
            par("figura-larga", "questoes[1].figura"),
            par("figura-larga", "questoes[1].figura")
        ]
    );
    assert_eq!(erros_de(&com_figura(&"x".repeat(40))), vec![]);
}

#[test]
fn sintaxe_quebrada_e_texto_sobrando() {
    let erros = carregar("{\"versao_formato\": 1,").expect_err("JSON quebrado");
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert_eq!(erros[0].regra, RegraBanco::Json);
    assert!(erros[0].mensagem.starts_with("JSON malformado"));

    let erros =
        carregar(&format!("{} {{}}", banco_minima_texto().trim_end())).expect_err("texto sobrando");
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert_eq!(erros[0].regra, RegraBanco::Json);
    assert!(
        erros[0].mensagem.contains("sobrando"),
        "{}",
        erros[0].mensagem
    );
}

#[test]
fn estilos_do_json_sao_os_codigos_do_formato() {
    for e in Estilo::TODOS {
        let questao = json!(e.codigo());
        assert_eq!(serde_json::from_value::<Estilo>(questao).unwrap(), e);
    }
}

#[test]
fn referencia_repetida_entre_listas_e_acusada() {
    // Duas listas cujas questões `a-q01` e `b-q01` citam a mesma questão oficial (a das fixtures).
    let carregada = |questoes: Vec<Value>| carregar(&lista(None, questoes)).expect("lista válida");
    let a = carregada(vec![objetiva("a-q01")]);
    let b = carregada(vec![objetiva("b-q01")]);
    let juntas = referencias_repetidas([a.lista(), b.lista()]);
    assert_eq!(juntas.len(), 1, "{juntas:?}");
    assert!(
        juntas[0].contains("a-q01") && juntas[0].contains("b-q01"),
        "a mensagem cita as duas questões: {}",
        juntas[0]
    );
    // Na mesma lista também vale; e cada lista sozinha está limpa.
    let duas = carregada(vec![objetiva("c-q01"), objetiva("c-q02")]);
    assert_eq!(referencias_repetidas([duas.lista()]).len(), 1);
    assert_eq!(referencias_repetidas([a.lista()]), Vec::<String>::new());
    // Com a referência de `b-q01` em outra questão oficial, não há repetição.
    let mut outra = objetiva("b-q01");
    outra["referencia"]["questao"] = json!(3);
    let b = carregada(vec![outra]);
    assert_eq!(
        referencias_repetidas([a.lista(), b.lista()]),
        Vec::<String>::new()
    );
}

#[test]
fn repeticao_entre_outras_listas_nao_acusa_a_lista_conferida() {
    // `a-q01` e `b-q01` citam a mesma questão oficial; `c-q01` cita outra.
    let carregada = |questao: Value| carregar(&lista(None, vec![questao])).expect("lista válida");
    let (a, b) = (carregada(objetiva("a-q01")), carregada(objetiva("b-q01")));
    let mut outra = objetiva("c-q01");
    outra["referencia"]["questao"] = json!(3);
    let c = carregada(outra);
    // A repetição é só entre `a` e `b`: a lista `c` está limpa, mas `a` e `b` são acusadas.
    confere_ineditas_no_banco(c.lista(), &[a.lista(), b.lista()]);
    for (acusada, outras) in [(a.lista(), b.lista()), (b.lista(), a.lista())] {
        let acusacao = std::panic::catch_unwind(|| {
            confere_ineditas_no_banco(acusada, &[outras, c.lista()]);
        });
        assert!(acusacao.is_err(), "{} deveria ser acusada", acusada.id);
    }
}
