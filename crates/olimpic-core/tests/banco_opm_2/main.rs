//! Testes do lote `banco-opm-2` (`banco/opm-2.json`, simulado 2 da OPM, Nível α, fase única). Aqui ficam os **dados** do
//! simulado: 7 questões discursivas de 2, 2, 3, 3, 3, 4 e 5 pontos (valem as 5 maiores notas, 18 no máximo), com 1, 1,
//! 2, 2, 2, 2 e 3 itens, a distribuição de tópicos, a referência de cada questão e a regra da rubrica (todo critério vale
//! 1 ponto, conferido questão a questão pelas tabelas de critérios). As conferências gerais (simulado oficial,
//! cobertura, tópicos, referências, ordem de dificuldade, solução por item, glifos, reações e banco com o mapa) vêm de
//! `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu `#[test]` em `parte1.rs` (q1 a q4) e
//! `parte2.rs` (q5 a q7): o teste guarda os **dados** do enunciado, percorre o espaço **inteiro** de casos (e afirma o
//! tamanho dele) para provar que o cenário existe e que cada resposta é a única, refaz cada resposta por um segundo
//! caminho, calcula cada valor de erro pela regra do erro e confere os critérios de cada item. Os auxiliares comuns
//! estão em `tests/comum/{aulas,banco,figuras,poligonos}.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;

use comum::banco::{itens, lista_do_banco, questao_discursiva};
use comum::poligonos::Ponto;
use olimpic_core::banco::{Estilo, Questao};
use olimpic_core::prova::nota::{maxima, texto_da_nota};

const ID: &str = "opm-2";

/// A questão `n` do lote.
pub fn questao(n: usize) -> Questao {
    questao_discursiva(ID, n)
}

/// O giro de um quarto de volta (no sentido anti-horário) de um vetor: `(x, y)` vira `(−y, x)`. Dois vetores em que um é
/// o giro do outro formam ângulo reto e têm o mesmo comprimento. Serve às questões 4 (o centro de um quadrado sobre um
/// lado, girando a ponta do lado em torno do meio dele) e 5 (o vértice do quadro que sai do giro do outro).
pub fn quarto_de_volta(v: Ponto) -> Ponto {
    (-v.1, v.0)
}

/// Os valores das 7 questões: a sequência da capa da prova de 2021 (2, 2, 3, 3, 3, 4 e 5), dentro da faixa que o formato
/// oficial da OPM aceita.
const VALORES: [u32; 7] = [2, 2, 3, 3, 3, 4, 5];

/// Distribuição: a do plano comum (`docs/planos/banco-lotes-2.md`), que completa a do lote 1 (união com pesos × 0,4):
/// `figuras-e-angulos` tem duas vagas seguidas (q4 e q5; o lote 1 tem uma), e os outros cinco tópicos, uma cada. Cada
/// linha é (tópico, quantas questões seguidas), na ordem da prova.
const TOPICOS: [(&str, usize); 6] = [
    ("tabelas-graficos-e-media", 1),
    ("equacoes-e-balancas", 1),
    ("divisao-e-restos", 1),
    ("figuras-e-angulos", 2),
    ("fracoes", 1),
    ("logica-e-deducao", 1),
];

/// O ano e a questão de referência de cada questão do lote (OPM, Nível α, fase única), na ordem do simulado.
const REFERENCIAS: [(u16, u16); 7] = [
    (2021, 1),
    (2022, 3),
    (2020, 4),
    (2023, 4),
    (2022, 5),
    (2021, 6),
    (2020, 7),
];

/// Os itens de cada questão: 1, 1, 2, 2, 2, 2 e 3.
const ITENS: [usize; 7] = [1, 1, 2, 2, 2, 2, 3];

// O simulado inteiro: 7 questões discursivas (`Estilo::Opm.formato()`) com 1, 1, 2, 2, 2, 2 e 3 itens. `TOPICOS` tem uma
// linha por tópico, com as questões seguidas dele (q4 e q5 são as duas de `figuras-e-angulos`).
testes_gerais_do_lote!(
    discursivo: ID,
    Estilo::Opm,
    TOPICOS,
    itens = ITENS,
    referencias = REFERENCIAS
);

#[test]
fn valores_e_nota_do_lote() {
    // O formato: os valores são os da capa da prova e valem as 5 maiores notas (3 + 3 + 3 + 4 + 5 = 18 de 22).
    let lista = lista_do_banco(ID);
    let valores: Vec<u32> = lista.lista().questoes.iter().map(|q| q.valor).collect();
    assert_eq!(valores, VALORES);
    assert_eq!(valores.iter().sum::<u32>(), 22);
    let formato = Estilo::Opm.formato();
    assert!(formato.calculadora, "a OPM permite calculadora");
    assert_eq!(texto_da_nota(&maxima(formato.nota, &valores, false)), "18");
    // Os itens sem resposta final são as provas: q3 (b), q4 (b), q5 (b) e q7 (c); os outros 9 têm resposta.
    let todos: Vec<(String, bool)> = lista
        .lista()
        .questoes
        .iter()
        .flat_map(|q| {
            itens(q)
                .iter()
                .map(|i| (format!("{}/{}", q.id, i.id), i.resposta.is_some()))
                .collect::<Vec<_>>()
        })
        .collect();
    let sem_resposta: Vec<&str> = todos
        .iter()
        .filter(|(_, com)| !com)
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(
        sem_resposta,
        [
            format!("{ID}-q3/b"),
            format!("{ID}-q4/b"),
            format!("{ID}-q5/b"),
            format!("{ID}-q7/c")
        ]
    );
    assert_eq!(todos.len(), 13);
    assert_eq!(todos.iter().filter(|(_, com)| *com).count(), 9);
}
