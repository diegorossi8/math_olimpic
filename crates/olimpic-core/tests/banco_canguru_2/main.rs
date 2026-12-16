//! Testes do lote `banco-canguru-2` (`banco/canguru-2.json`, simulado 2 do Canguru de Matemática Brasil, Nível E).
//! Aqui ficam os **dados** do simulado: 24 questões objetivas de 3, 4 e 5 pontos (8 de cada), a distribuição de tópicos,
//! a referência de cada questão, as letras do gabarito e os anos de prova permitidos. As conferências gerais (inclusive a
//! faixa de pontos da posição da referência) vêm de `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão
//! tem o seu `#[test]` em `faixa3.rs`, `faixa4.rs` e `faixa5.rs`: o teste guarda os **dados** do enunciado (ou lê a
//! figura do próprio JSON, quando a figura é o dado), **recalcula** o gabarito por força bruta e por um segundo
//! caminho, e calcula cada valor de erro previsto pela regra do erro. A leitura da figura em grade e a busca de peças
//! estão em `tests/comum/figuras.rs`; aqui ficam só os auxiliares que duas faixas usam (vizinhas, espelhos de grade,
//! ordem das alternativas e conferência das alternativas numéricas).

#[path = "../comum/mod.rs"]
mod comum;

mod faixa3;
mod faixa4;
mod faixa5;

use comum::aulas::{
    AlternativaNumerica, alternativas, confere_alternativas_por, erros_das_alternativas,
};
pub use comum::banco::{confere_erros_ligados, sem_sufixo};
use olimpic_core::aula::Pergunta;
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "canguru-2";

/// A questão `n` do lote e a mesma como [`Pergunta`] (para os `confere_*` das aulas).
pub fn questao(n: usize) -> (Questao, Pergunta) {
    comum::banco::questao(ID, n)
}

// ---------------------------------------------------------------------------------------------------------------
// Auxiliares usados por mais de uma faixa
// ---------------------------------------------------------------------------------------------------------------

/// Uma grade de caracteres (uma `Vec` por linha).
pub type Grade = Vec<Vec<char>>;

/// As casas vizinhas de lado comum de `(linha, coluna)` numa grade de `linhas` por `colunas` (só as que existem).
pub fn vizinhas(pos: (usize, usize), linhas: usize, colunas: usize) -> Vec<(usize, usize)> {
    let (r, c) = (pos.0 as i32, pos.1 as i32);
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .map(|&(dr, dc)| (r + dr, c + dc))
        .filter(|&(vr, vc)| vr >= 0 && vc >= 0 && (vr as usize) < linhas && (vc as usize) < colunas)
        .map(|(vr, vc)| (vr as usize, vc as usize))
        .collect()
}

/// A grade com cada linha lida da direita para a esquerda (o espelho das colunas).
pub fn espelha_colunas(g: &Grade) -> Grade {
    g.iter()
        .map(|linha| linha.iter().rev().copied().collect())
        .collect()
}

/// A grade com as linhas na ordem inversa (o espelho das linhas).
pub fn espelha_linhas(g: &Grade) -> Grade {
    g.iter().rev().cloned().collect()
}

/// As linhas de uma figura escrita numa linha só, separadas por `/` (`"A V / V R"` dá `["A V", "V R"]`), ou em várias
/// linhas, como no campo `figura` do JSON.
pub fn linhas_da_alternativa(texto: &str) -> Vec<&str> {
    texto.split(['/', '\n']).map(str::trim).collect()
}

/// Uma alternativa de figura como grade, uma casa por caractere sem branco (`"##.. / .#.."` ou `"##../.#.."`).
pub fn grade_compacta(texto: &str) -> Grade {
    linhas_da_alternativa(texto)
        .iter()
        .map(|l| l.chars().collect())
        .collect()
}

/// Uma alternativa de figura como grade, uma casa por palavra (`"A V / V R"` dá `[['A', 'V'], ['V', 'R']]`).
pub fn grade_separada(texto: &str) -> Grade {
    linhas_da_alternativa(texto)
        .iter()
        .map(|l| {
            l.split_whitespace()
                .map(|casa| {
                    let mut cs = casa.chars();
                    let c = cs.next().expect("casa vazia");
                    assert!(cs.next().is_none(), "casa de mais de um caractere: {casa}");
                    c
                })
                .collect()
        })
        .collect()
}

/// As alternativas de texto estão em ordem alfabética do próprio texto (regra do lote para figuras, blocos, mapas e
/// sequências), sem repetição.
pub fn alternativas_em_ordem(p: &Pergunta) {
    let (alts, _) = alternativas(p);
    let textos: Vec<&str> = alts.iter().map(|a| a.texto.as_str()).collect();
    assert!(
        textos.windows(2).all(|j| j[0] < j[1]),
        "{}: alternativas fora da ordem alfabética: {textos:?}",
        p.id
    );
}

/// Alternativas numéricas: em ordem crescente, só a correta passa em `serve`, o gabarito é o dela e os erros do JSON
/// são os da tabela (cada valor de erro vem da regra do erro, calculada no teste).
pub fn confere_numericas(
    p: &Pergunta,
    alts: &[AlternativaNumerica<i64>],
    serve: impl Fn(&i64) -> bool,
) {
    assert!(
        alts.windows(2).all(|j| j[0].0 < j[1].0),
        "{}: alternativas numéricas fora da ordem crescente",
        p.id
    );
    confere_alternativas_por(p, alts, serve);
    confere_erros_ligados(p, erros_das_alternativas(alts));
}

// ---------------------------------------------------------------------------------------------------------------
// O simulado inteiro
// ---------------------------------------------------------------------------------------------------------------

/// Distribuição: a união dos simulados 1 e 2 fica perto do peso da prova na amostra do mapa (Canguru E, 2022 a 2026);
/// este simulado leva os tópicos que faltavam ao lote 1 (lógica, quebra-cabeças e equações pesam mais).
const TOPICOS: [(&str, usize); 8] = [
    ("logica-e-deducao", 6),
    ("quebra-cabecas-visuais", 5),
    ("equacoes-e-balancas", 3),
    ("visao-espacial", 3),
    ("simetria-e-transformacoes", 3),
    ("galinhas-e-coelhos", 2),
    ("contagem-por-listagem", 1),
    ("tabelas-graficos-e-media", 1),
];

/// A referência de cada questão, `(ano, número)`, na ordem do simulado. A referência da posição *i* é da faixa de
/// pontos de *i* (1 a 8, 9 a 16, 17 a 24). As posições 3 e 15 usam reservas da mesma faixa e do mesmo tópico (lógica)
/// em vez de 2022 Q3 e 2023 Q15 (ver o plano da ficha).
const REFERENCIAS: [(u16, u16); 24] = [
    (2023, 1),
    (2024, 2),
    (2026, 7),
    (2026, 4),
    (2023, 6),
    (2023, 7),
    (2024, 7),
    (2023, 8),
    (2024, 9),
    (2026, 10),
    (2022, 11),
    (2026, 11),
    (2024, 13),
    (2026, 14),
    (2024, 11),
    (2024, 16),
    (2023, 18),
    (2022, 20),
    (2024, 21),
    (2023, 21),
    (2026, 22),
    (2022, 23),
    (2024, 23),
    (2026, 24),
];

// O simulado inteiro: 24 questões objetivas de 3, 4 e 5 pontos, 8 de cada (`Estilo::Canguru.formato()`). 24 não
// divide por 5: A fica 4 vezes e B, C, D e E, 5 (o lote 1 tem A a D 5 vezes e E 4 vezes; juntos, 9 ou 10 por letra).
// Só o Canguru Nível E de 2022, 2023, 2024 e 2026 (o PDF de 2025 é desenhado em curvas e o de 2021 está fora da
// amostra).
testes_gerais_do_lote!(
    objetivo: ID,
    Estilo::Canguru,
    TOPICOS,
    letras = [4, 5, 5, 5, 5],
    referencias = REFERENCIAS,
    anos = [2022, 2023, 2024, 2026]
);
