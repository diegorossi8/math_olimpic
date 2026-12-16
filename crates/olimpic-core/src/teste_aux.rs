//! Auxiliares compartilhados pelos testes do core.

/// O gerador de números do sorteio, reexportado para os testes que já o usavam.
pub(crate) use crate::sorteio::Lcg;

/// O texto da aula mínima (fixture de teste, lida do disco; o catálogo da sala é outra coisa e muda com a aula
/// piloto).
pub(crate) fn minima_texto() -> String {
    let caminho = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/aulas/minima.json"
    );
    std::fs::read_to_string(caminho).unwrap_or_else(|e| panic!("não li {caminho}: {e}"))
}

/// A aula mínima, já validada.
pub(crate) fn minima() -> std::sync::Arc<crate::aula::AulaValida> {
    std::sync::Arc::new(crate::aula::carregar(&minima_texto()).expect("a mínima é válida"))
}

/// A aula mínima como dados soltos (sem validar), para os testes mudarem um campo e validarem depois.
pub(crate) fn minima_aula() -> crate::aula::Aula {
    serde_json::from_str(&minima_texto()).expect("a mínima é JSON válido")
}

/// A lista mínima do banco (fixture de teste: uma objetiva e uma discursiva), já validada.
pub(crate) fn banco_minima() -> crate::banco::ListaValida {
    let caminho = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/banco/minima.json"
    );
    let texto =
        std::fs::read_to_string(caminho).unwrap_or_else(|e| panic!("não li {caminho}: {e}"));
    crate::banco::carregar(&texto).expect("a mínima do banco é válida")
}

/// Os valores das 7 questões do simulado de teste da OPM (a faixa oficial é "2 a 6, não decrescente", sem sequência
/// única; estes cobrem pesos diferentes e deixam `a-conta` com ao menos 1 ponto).
pub(crate) const VALORES_OPM_DE_TESTE: [u32; 7] = [3, 3, 4, 4, 5, 5, 6];

/// Ajusta a `referencia` de `q` à prova do `estilo`: nome da prova, nível da prova-alvo e fase (removida se a prova
/// tem fase única).
fn referencia_do_estilo(q: &mut serde_json::Value, estilo: crate::banco::Estilo) {
    use serde_json::json;

    let formato = estilo.formato();
    let r = q["referencia"].as_object_mut().expect("referencia");
    r.insert("prova".into(), json!(formato.prova));
    r.insert(
        "nivel".into(),
        json!(
            crate::identidade::prova_alvo(formato.prova)
                .expect("a prova do formato é prova-alvo")
                .nivel
        ),
    );
    match formato.fase {
        Some(f) => r.insert("fase".into(), json!(f)),
        None => r.remove("fase"),
    };
}

/// A 2ª questão da mínima (discursiva) com a rubrica do simulado de teste: `valor` pontos em `a-resposta` 1,
/// `a-conta` `valor − 2` (erro `e-x`) e `b-prova` 1; a resposta 36 do item `a` revela `e-x` (6 × 6, o quadrado no lugar
/// do dobro).
fn rubrica_de_teste(q: &mut serde_json::Value, valor: u32) {
    use serde_json::json;

    let itens = &mut q["gabarito"]["discursiva"]["itens"];
    itens[0]["resposta"]["numerica"]["erros"] = json!([{ "valor": "36", "erro": "e-x" }]);
    itens[0]["criterios"][0]["pontos"] = json!(1);
    itens[0]["criterios"][1]["pontos"] = json!(valor - 2);
    itens[1]["criterios"][0]["pontos"] = json!(1);
}

/// Um simulado completo do `estilo`: `formato().questoes` cópias da questão da mínima do tipo do formato (a
/// objetiva, ou a discursiva), com ids `sim-<estilo>-q01`…, os valores oficiais (na OPM, [`VALORES_OPM_DE_TESTE`]),
/// referência da prova do estilo e tópicos alternando `topico-a` (índice par) e `topico-b`. Objetiva: a correta é a
/// `A`; a `B` revela o erro previsto `e-ordem`. Discursiva: a rubrica de `rubrica_de_teste` (`a-resposta` 1, `a-conta`
/// `valor − 2`, `b-prova` 1; a resposta `12` certa, a `36` revela `e-x`).
pub(crate) fn simulado_de_teste(estilo: crate::banco::Estilo) -> crate::banco::ListaValida {
    use serde_json::json;

    let formato = estilo.formato();
    let discursiva = formato.tipo == crate::banco::TipoQuestao::Discursiva;
    let minima: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/banco/minima.json"
        ))
        .expect("ler a mínima do banco"),
    )
    .expect("a mínima do banco é JSON");
    let id = format!("sim-{}", estilo.codigo());
    let valores = formato
        .valores
        .do_simulado(formato.questoes)
        .unwrap_or_else(|| VALORES_OPM_DE_TESTE.to_vec());
    assert_eq!(valores.len(), formato.questoes, "valores do simulado");
    let questoes: Vec<serde_json::Value> = (0..formato.questoes)
        .map(|i| {
            let mut q = minima["questoes"][usize::from(discursiva)].clone();
            q["id"] = json!(format!("{id}-q{:02}", i + 1));
            q["estilo"] = json!(estilo.codigo());
            q["topico"] = json!(if i % 2 == 0 { "topico-a" } else { "topico-b" });
            q["valor"] = json!(valores[i]);
            referencia_do_estilo(&mut q, estilo);
            if discursiva {
                rubrica_de_teste(&mut q, valores[i]);
            }
            q
        })
        .collect();
    let lista = json!({
        "versao_formato": 1, "id": id, "titulo": "Simulado de teste",
        "simulado": estilo.codigo(), "questoes": questoes
    });
    crate::banco::carregar(&lista.to_string()).expect("o simulado de teste é válido")
}

/// A fixture mínima do mapa curricular (tópicos A → B → C; só `topico-a` tem aula, `aula-a`).
pub(crate) fn mapa_minimo() -> crate::curriculo::MapaValido {
    let mapa = serde_json::from_str(include_str!("../tests/fixtures/curriculo/minimo.json"))
        .expect("fixture mínima");
    crate::curriculo::MapaValido::novo(mapa).expect("fixture válida")
}

/// O dia `d` de dezembro de 2026.
pub(crate) fn dia(d: u8) -> crate::data::Data {
    crate::data::Data::civil(2026, 12, d).expect("data válida")
}

/// Uma conclusão de `aula` por `aluno` com o domínio alcançado (3 de 3).
pub(crate) fn dominada(aluno: &str, aula: &str) -> crate::trilha::AulaConcluida {
    concluida(
        aluno,
        aula,
        3,
        crate::motor::atendimento::Dominio::Alcancado,
    )
}

/// Uma conclusão de aula de `aluno`, com 3 itens de saída e `nova_tentativa`.
pub(crate) fn concluida(
    aluno: &str,
    aula: &str,
    acertos: u32,
    dominio: crate::motor::atendimento::Dominio,
) -> crate::trilha::AulaConcluida {
    crate::trilha::AulaConcluida {
        aluno: aluno.into(),
        aluno_id: None,
        aula_id: aula.into(),
        acertos,
        total: 3,
        dominio,
        nova_tentativa: true,
    }
}

/// Um aluno de teste com o nome dado: o id é o do aluno padrão de mesmo nome (ou o de Ana, como na regra R2).
pub(crate) fn aluno_de_teste(nome: &str) -> crate::alunos::Aluno {
    crate::alunos::Aluno {
        id: crate::alunos::dono_do_registro(None, nome),
        nome: nome.to_string(),
        cor: 0,
    }
}
