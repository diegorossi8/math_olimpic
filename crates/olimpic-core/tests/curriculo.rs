//! Testes do mapa curricular: o mínimo passa, cada fixture inválida dá exatamente os erros esperados, toda regra do
//! validador tem fixture, e o mapa do repositório é válido, está completo e tem o doc em dia.

mod comum;

use comum::fixtures::{conferir_invalidas, conferir_nomes_das_fixtures, regras_cobertas};
use comum::{
    Remendo, aplicar_remendos, curriculo_minimo_texto, curriculo_minimo_valor, raiz_do_repositorio,
};
use olimpic_core::curriculo::{RegraCurriculo, carregar, conferir_aulas};

#[test]
fn minimo_e_valido() {
    let v = carregar(&curriculo_minimo_texto())
        .unwrap_or_else(|e| panic!("o mínimo deveria ser válido: {e:?}"));
    let m = v.mapa();
    assert_eq!((m.areas.len(), m.topicos.len(), m.blocos.len()), (2, 3, 2));
    assert_eq!(m.fontes.len(), 4);
    assert_eq!(m.classificacao.len(), 8);
    let ordem: Vec<_> = v.ordem_de_ensino().iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ordem, ["topico-a", "topico-b", "topico-c"]);
    assert_eq!(
        v.topico_da_aula("aula-a").map(|t| t.id.as_str()),
        Some("topico-a")
    );
    assert_eq!(v.topico_da_aula("outra"), None);
    assert_eq!(v.questoes_do_topico("topico-b").len(), 2);
    assert!(v.questoes_do_topico("topico-c").is_empty());
}

#[test]
fn minimo_ida_e_volta() {
    let primeiro = carregar(&curriculo_minimo_texto()).expect("mínimo");
    let json = serde_json::to_string_pretty(primeiro.mapa()).expect("serializar");
    let segundo =
        carregar(&json).unwrap_or_else(|e| panic!("o mapa serializado deveria carregar: {e:?}"));
    assert_eq!(primeiro.mapa(), segundo.mapa());
}

#[test]
fn cada_invalido_da_exatamente_o_erro_esperado() {
    let n =
        conferir_invalidas(
            "curriculos-invalidos",
            &curriculo_minimo_valor(),
            |texto| match carregar(texto) {
                Ok(_) => vec![],
                Err(erros) => erros
                    .iter()
                    .map(|e| (e.regra.codigo().to_string(), e.caminho.clone()))
                    .collect(),
            },
        );
    assert!(n >= 15, "faltam fixtures: {n}");
}

/// As duas regras que só saem de `conferir_aulas` (testadas à parte).
const SO_DO_CRUZAMENTO: [RegraCurriculo; 2] = [
    RegraCurriculo::AulaNaoMapeada,
    RegraCurriculo::AulaInexistente,
];

#[test]
fn cada_regra_tem_fixture() {
    let cobertas = regras_cobertas("curriculos-invalidos");
    for e in &cobertas {
        assert!(
            RegraCurriculo::de_codigo(e).is_some(),
            "fixture usa o código `{e}`, que não existe"
        );
    }
    let sem: Vec<_> = RegraCurriculo::TODAS
        .iter()
        .filter(|r| !SO_DO_CRUZAMENTO.contains(r))
        .filter(|r| !cobertas.contains(r.codigo()))
        .map(|r| r.codigo())
        .collect();
    assert!(sem.is_empty(), "regras sem fixture: {sem:?}");
    assert_eq!(RegraCurriculo::TODAS.len(), 17);
    assert_eq!(
        RegraCurriculo::TODAS.len() - SO_DO_CRUZAMENTO.len(),
        15,
        "o validador tem 15 regras"
    );
}

#[test]
fn fixtures_com_a_regra_principal_no_nome() {
    conferir_nomes_das_fixtures("curriculos-invalidos");
}

#[test]
fn ciclo_mostra_o_caminho() {
    let valor = aplicar_remendos(
        curriculo_minimo_valor(),
        &[Remendo {
            op: "inserir".into(),
            caminho: "/topicos/0/pre_requisitos".into(),
            valor: serde_json::json!(["topico-b"]),
        }],
    );
    let erros = carregar(&valor.to_string()).expect_err("ciclo");
    let ciclo = erros
        .iter()
        .find(|e| e.regra == RegraCurriculo::PreRequisitoCiclo)
        .expect("erro de ciclo");
    assert!(
        ciclo.mensagem.contains("topico-a → topico-b → topico-a"),
        "{}",
        ciclo.mensagem
    );
}

/// A mensagem de edição repetida diz a fase quando a fonte tem fase, e não diz quando não tem.
#[test]
fn edicao_repetida_mostra_a_fase() {
    let minimo = curriculo_minimo_valor();
    // As duas primeiras fontes do mínimo: OBMEP 2025 fase 1 e Canguru 2025 (sem fase).
    let remendos: Vec<Remendo> = [("obmep-2025-f1-copia", 0), ("canguru-2025-copia", 1)]
        .into_iter()
        .map(|(id, original)| {
            let mut copia = minimo["fontes"][original].clone();
            copia["id"] = serde_json::json!(id);
            Remendo {
                op: "inserir".into(),
                caminho: "/fontes/-".into(),
                valor: copia,
            }
        })
        .collect();
    let valor = aplicar_remendos(minimo, &remendos);
    let erros = carregar(&valor.to_string()).expect_err("edições repetidas");
    let mensagens: Vec<&str> = erros
        .iter()
        .map(|e| e.mensagem.as_str())
        .filter(|m| m.starts_with("edição repetida"))
        .collect();
    assert_eq!(mensagens.len(), 2, "{mensagens:?}");
    assert!(
        mensagens
            .iter()
            .any(|m| m.contains("OBMEP 2025 fase 1 já está")),
        "{mensagens:?}"
    );
    assert!(
        mensagens
            .iter()
            .any(|m| m.contains("Canguru de Matemática Brasil 2025 já está")),
        "{mensagens:?}"
    );
}

#[test]
fn todos_os_erros_vem_juntos_e_em_ordem() {
    let valor = aplicar_remendos(
        curriculo_minimo_valor(),
        &[
            Remendo {
                op: "trocar".into(),
                caminho: "/versao_formato".into(),
                valor: serde_json::json!(9),
            },
            Remendo {
                op: "trocar".into(),
                caminho: "/topicos/0/descricao".into(),
                valor: serde_json::json!(""),
            },
            Remendo {
                op: "trocar".into(),
                caminho: "/blocos/0/topicos".into(),
                valor: serde_json::json!(["topico-b", "topico-a"]),
            },
        ],
    );
    let regras: Vec<_> = carregar(&valor.to_string())
        .expect_err("três problemas")
        .iter()
        .map(|e| e.regra.codigo())
        .collect();
    assert_eq!(regras, ["versao-formato", "texto-vazio", "ordem-de-ensino"]);
}

#[test]
fn sintaxe_quebrada_e_texto_sobrando() {
    let erros = carregar("{\"versao_formato\": 1,").expect_err("JSON quebrado");
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert_eq!(erros[0].regra, RegraCurriculo::Json);
    assert!(erros[0].mensagem.starts_with("JSON malformado"));
    let erros = carregar(&format!("{} {{}}", curriculo_minimo_texto().trim_end()))
        .expect_err("texto sobrando");
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert!(
        erros[0].mensagem.contains("sobrando"),
        "{}",
        erros[0].mensagem
    );
}

#[test]
fn conferir_aulas_acusa_sobra_e_falta() {
    let mapa = carregar(&curriculo_minimo_texto()).expect("mínimo");
    assert_eq!(conferir_aulas(&mapa, &["aula-a"]), vec![]);

    // Aula na pasta que nenhum tópico lista.
    let erros = conferir_aulas(&mapa, &["aula-a", "aula-b"]);
    assert_eq!(erros.len(), 1);
    assert_eq!(erros[0].regra, RegraCurriculo::AulaNaoMapeada);
    assert_eq!(erros[0].caminho, "aulas/aula-b.json");

    // Aula do mapa sem arquivo.
    let erros = conferir_aulas(&mapa, &[]);
    assert_eq!(erros.len(), 1);
    assert_eq!(erros[0].regra, RegraCurriculo::AulaInexistente);
    assert_eq!(erros[0].caminho, "topicos[0].aulas[0]");

    // Os dois ao mesmo tempo: primeiro as aulas, depois os tópicos.
    let regras: Vec<_> = conferir_aulas(&mapa, &["outra"])
        .iter()
        .map(|e| e.regra.codigo())
        .collect();
    assert_eq!(regras, ["aula-nao-mapeada", "aula-inexistente"]);
}

// ---- O mapa do repositório ----

use std::path::Path;

use olimpic_core::aula::aulas_da_pasta;
use olimpic_core::catalogo::{MAPA_CURRICULAR_JSON, PASTA_AULAS, mapa_curricular};
use olimpic_core::curriculo::{Acesso, doc};
use olimpic_core::identidade::PROVAS_ALVO;

#[test]
fn mapa_do_repositorio_e_valido() {
    let v = carregar(MAPA_CURRICULAR_JSON)
        .unwrap_or_else(|e| panic!("o mapa do repositório é inválido: {e:#?}"));
    let m = v.mapa();
    // Toda fonte tem a classificação completa (o validador confere; aqui, os totais).
    let questoes: u32 = m.fontes.iter().map(|f| f.questoes).sum();
    assert_eq!(questoes as usize, m.classificacao.len());
    // A ordem de ensino cobre todos os tópicos.
    assert_eq!(v.ordem_de_ensino().len(), m.topicos.len());
    // O catálogo carrega o mesmo mapa.
    assert_eq!(mapa_curricular().mapa(), m);
}

#[test]
fn aulas_do_repositorio_estao_no_mapa() {
    let aulas = aulas_da_pasta(Path::new(PASTA_AULAS)).unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<&str> = aulas.iter().map(|(_, a)| a.aula().id.as_str()).collect();
    let erros = conferir_aulas(&mapa_curricular(), &ids);
    assert!(erros.is_empty(), "aulas e mapa não batem: {erros:#?}");
}

#[test]
fn aula_piloto_no_topico_galinhas_e_coelhos() {
    let mapa = mapa_curricular();
    let t = mapa
        .topico_da_aula("galinhas-e-coelhos")
        .expect("a aula piloto está no mapa");
    assert_eq!(t.id, "galinhas-e-coelhos");
    assert_eq!(t.area, "problemas-tipo");
}

#[test]
fn amostra_tem_as_edicoes_do_plano() {
    let mapa = mapa_curricular();
    let fontes = &mapa.mapa().fontes;
    assert_eq!(fontes.len(), 29);
    let da = |prova: &str| -> Vec<_> { fontes.iter().filter(|f| f.prova == prova).collect() };
    let nomes: Vec<&str> = PROVAS_ALVO.iter().map(|p| p.nome).collect();
    assert_eq!(
        nomes,
        ["OBMEP", "Canguru de Matemática Brasil", "OBM", "OPM"]
    );

    let obmep = da("OBMEP");
    assert_eq!(obmep.len(), 10);
    assert_eq!(obmep.iter().filter(|f| f.fase == Some(1)).count(), 5);
    assert_eq!(obmep.iter().filter(|f| f.fase == Some(2)).count(), 5);
    assert!(obmep.iter().all(|f| f.nivel == "Nível 1"));
    let q = |fase| -> Vec<u32> {
        obmep
            .iter()
            .filter(|f| f.fase == Some(fase))
            .map(|f| f.questoes)
            .collect()
    };
    assert_eq!(q(1), [20; 5]);
    assert_eq!(q(2), [6; 5]);
    let anos = |fase| -> Vec<u16> {
        obmep
            .iter()
            .filter(|f| f.fase == Some(fase))
            .map(|f| f.ano)
            .collect()
    };
    assert_eq!(anos(1), [2019, 2022, 2023, 2024, 2025]);
    assert_eq!(anos(2), [2021, 2022, 2023, 2024, 2025]);

    let obm = da("OBM");
    assert_eq!(obm.len(), 9);
    assert_eq!(
        obm.iter().map(|f| f.ano).collect::<Vec<_>>(),
        [2018, 2019, 2020, 2021, 2022, 2023, 2024, 2025, 2026]
    );
    assert!(obm.iter().all(|f| f.fase.is_none() && f.questoes == 5));

    let opm = da("OPM");
    assert_eq!(opm.len(), 5);
    assert_eq!(
        opm.iter().map(|f| f.ano).collect::<Vec<_>>(),
        [2020, 2021, 2022, 2023, 2024]
    );
    assert!(opm.iter().all(|f| f.fase.is_none() && f.questoes == 7));

    let canguru = da("Canguru de Matemática Brasil");
    assert_eq!(canguru.len(), 5);
    assert_eq!(
        canguru.iter().map(|f| f.ano).collect::<Vec<_>>(),
        [2022, 2023, 2024, 2025, 2026]
    );
    assert!(
        canguru
            .iter()
            .all(|f| f.questoes == 24 && f.acesso == Acesso::ArquivoDoUsuario)
    );
    // Nenhuma outra fonte guarda arquivo do usuário.
    assert_eq!(
        fontes
            .iter()
            .filter(|f| f.acesso == Acesso::ArquivoDoUsuario)
            .count(),
        5
    );
}

#[test]
fn doc_do_mapa_em_dia() {
    let caminho = raiz_do_repositorio()
        .join("docs")
        .join("mapa-curricular.md");
    let texto = std::fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não li {}: {e}", caminho.display()))
        .replace("\r\n", "\n");
    let esperado = doc::bloco_gerado(&mapa_curricular());
    let inicio = texto
        .find(doc::MARCA_INICIO)
        .unwrap_or_else(|| panic!("falta a marca de início no doc:\n{}", doc::MARCA_INICIO));
    let fim = texto
        .find(doc::MARCA_FIM)
        .unwrap_or_else(|| panic!("falta a marca de fim no doc:\n{}", doc::MARCA_FIM))
        + doc::MARCA_FIM.len();
    assert!(inicio < fim, "as marcas estão fora de ordem");
    assert_eq!(
        texto.matches(doc::MARCA_INICIO).count(),
        1,
        "o doc tem mais de um bloco gerado"
    );
    assert!(
        texto[inicio..fim] == esperado,
        "o bloco gerado do doc está desatualizado. Troque tudo entre as marcas (inclusive elas) por:\n\n{esperado}\n"
    );
}

#[test]
fn bin_doc_mapa_curricular_imprime_o_bloco_gerado() {
    let saida = std::process::Command::new(env!("CARGO_BIN_EXE_doc-mapa-curricular"))
        .output()
        .expect("rodar doc-mapa-curricular");
    assert!(saida.status.success());
    let texto = String::from_utf8(saida.stdout).expect("UTF-8");
    assert_eq!(
        texto,
        format!("{}\n", doc::bloco_gerado(&mapa_curricular()))
    );
}

#[test]
fn bin_doc_mapa_curricular_progresso() {
    let saida = std::process::Command::new(env!("CARGO_BIN_EXE_doc-mapa-curricular"))
        .arg("--progresso")
        .output()
        .expect("rodar doc-mapa-curricular --progresso");
    assert!(saida.status.success());
    let texto = String::from_utf8(saida.stdout).expect("UTF-8");
    assert_eq!(texto, format!("{}\n", doc::progresso(&mapa_curricular())));
}

#[test]
fn bin_doc_mapa_curricular_argumento_desconhecido() {
    let saida = std::process::Command::new(env!("CARGO_BIN_EXE_doc-mapa-curricular"))
        .arg("--nada")
        .output()
        .expect("rodar doc-mapa-curricular --nada");
    assert_eq!(saida.status.code(), Some(2));
    assert!(saida.stdout.is_empty());
    let erro = String::from_utf8(saida.stderr).expect("UTF-8");
    assert!(erro.contains("--nada") && erro.contains("uso:"), "{erro}");
}
