//! Testes do lote `banco-canguru-1` (`banco/canguru-1.json`, simulado 1 do Canguru de Matemática Brasil, Nível E).
//! Aqui ficam os **dados** do simulado: 24 questões objetivas de 3, 4 e 5 pontos (8 de cada), a distribuição de tópicos,
//! as letras do gabarito e os anos de prova permitidos. As conferências gerais (inclusive a faixa de pontos da posição
//! da referência) vêm de `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu `#[test]` em
//! `faixa3.rs`, `faixa4.rs` e `faixa5.rs`: o teste guarda os **dados** do enunciado (ou lê a figura do próprio JSON,
//! quando a figura é o dado), **recalcula** o gabarito por força bruta e por um segundo caminho, e calcula cada valor de
//! erro previsto pela regra do erro. Os auxiliares comuns estão em `tests/comum/{aulas,banco,figuras}.rs` (a leitura da
//! figura em grade e a busca de peças que cobrem uma região); aqui ficam os testes dessa busca.

#[path = "../comum/mod.rs"]
mod comum;

mod faixa3;
mod faixa4;
mod faixa5;

pub use comum::banco::{confere_erros_ligados, sem_sufixo};
use comum::figuras::{Pos, casas_cheias, colocacoes, pecas_cobrem};
use olimpic_core::aula::Pergunta;
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "canguru-1";

/// A questão `n` do lote e a mesma como [`Pergunta`] (para os `confere_*` das aulas).
pub fn questao(n: usize) -> (Questao, Pergunta) {
    comum::banco::questao(ID, n)
}

// ---------------------------------------------------------------------------------------------------------------
// Figuras em grade de caracteres: a leitura e a busca de peças estão em `tests/comum/figuras.rs`; aqui ficam só os
// testes da busca (um `#[test]` em `comum` rodaria em todo binário que inclui `comum`).
// ---------------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod busca_de_pecas {
    use super::*;

    /// Regressão: a caixa de uma peça pode ter a quina vazia (a forma `.#/##` não tem a casa (0, 0)). A busca antiga só
    /// deslocava a forma pela origem da caixa e perdia esses encaixes.
    #[test]
    fn colocacoes_acham_peca_com_a_quina_da_caixa_vazia() {
        let peca: Vec<Pos> = casas_cheias(&[".#", "##"]).into_iter().collect();
        let regiao = casas_cheias(&[".#", "##"]);
        let achadas = colocacoes(&regiao, &peca, false, false);
        assert_eq!(achadas, vec![regiao.clone()]);
        // Num quadrado de 2 por 2, a peça parada cabe de uma só maneira e, girando, de quatro.
        let quadrado = casas_cheias(&["##", "##"]);
        assert_eq!(colocacoes(&quadrado, &peca, false, false).len(), 1);
        assert_eq!(colocacoes(&quadrado, &peca, true, false).len(), 4);
    }

    /// Regressão: o bloco `.##/.##/.##/###` se monta com a peça de 2, a de 3 e a de 4 casas girando (sem virar), o que a
    /// busca antiga não achava.
    #[test]
    fn bloco_que_so_a_busca_antiga_perdia_se_monta_girando() {
        let pecas: Vec<Vec<Pos>> = [&["##"][..], &["#.", "##"], &["#.", "#.", "##"]]
            .iter()
            .map(|forma| casas_cheias(forma).into_iter().collect())
            .collect();
        let bloco = casas_cheias(&[".##", ".##", ".##", "###"]);
        assert!(pecas_cobrem(&bloco, &pecas, false, false).is_empty());
        assert!(!pecas_cobrem(&bloco, &pecas, true, false).is_empty());
    }
}

// ---------------------------------------------------------------------------------------------------------------
// O simulado inteiro
// ---------------------------------------------------------------------------------------------------------------

/// Distribuição: as 120 questões do Canguru E na amostra do mapa (2022 a 2026) vezes 0,2, arredondado pelo maior resto
/// (`divisao-e-restos`, `operacoes-e-calculo-esperto` e `contagem-por-casos-e-conjuntos` já são referência de aulas, e
/// as três vagas foram para os três maiores pesos que sobram).
const TOPICOS: [(&str, usize); 10] = [
    ("quebra-cabecas-visuais", 5),
    ("logica-e-deducao", 5),
    ("equacoes-e-balancas", 4),
    ("visao-espacial", 3),
    ("simetria-e-transformacoes", 2),
    ("galinhas-e-coelhos", 1),
    ("contagem-por-listagem", 1),
    ("sistema-decimal-e-algarismos", 1),
    ("tabelas-graficos-e-media", 1),
    ("padroes-e-sequencias", 1),
];

// O simulado inteiro: 24 questões objetivas de 3, 4 e 5 pontos, 8 de cada (`Estilo::Canguru.formato()`). A referência
// da posição *i* é da faixa de pontos de *i* (a "dificuldade crescente" do Canguru). 24 não divide por 5: A, B, C e D
// são a correta 5 vezes e E, 4 vezes. Só o Canguru Nível E de 2022, 2023, 2024 e 2026 (o PDF de 2025 é desenhado em
// curvas e o de 2021 está fora da amostra).
testes_gerais_do_lote!(
    objetivo: ID,
    Estilo::Canguru,
    TOPICOS,
    letras = [5, 5, 5, 5, 4],
    anos = [2022, 2023, 2024, 2026]
);
