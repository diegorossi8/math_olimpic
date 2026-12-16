//! Testes do lote `banco-opm-1` (`banco/opm-1.json`, simulado 1 da OPM, Nível α, fase única). Aqui ficam os **dados**
//! do simulado: 7 questões discursivas de 2, 2, 3, 3, 4, 4 e 6 pontos, com 1, 1, 2, 2, 2, 2 e 3 itens, a distribuição
//! de tópicos, a referência de cada questão, a rubrica (todo critério vale 1 ponto: o item com resposta final tem 2
//! critérios e o só de justificativa tem 1) e a regra que só a OPM tem: valem as 5 maiores notas. As conferências gerais
//! (simulado oficial, cobertura, tópicos, referências, ordem de dificuldade, solução comentada por item, glifos,
//! reações e banco com o mapa) vêm de `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu
//! `#[test]` em `parte1.rs` (q1 a q4) e `parte2.rs` (q5 a q7): o teste guarda os **dados** do enunciado, percorre o
//! espaço **inteiro** de casos (e afirma o tamanho dele) para provar que o cenário existe e que cada resposta é a
//! única, refaz cada resposta por um segundo caminho, calcula cada valor de erro pela regra do erro e confere os
//! critérios de cada item. Os auxiliares comuns estão em `tests/comum/{aulas,banco}.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;

use comum::banco::{itens, lista_do_banco, questao_discursiva};
use olimpic_core::aula::Resposta;
use olimpic_core::banco::{Estilo, Questao};
use olimpic_core::discursiva::{Marca, ProvaDiscursiva, ResultadoDiscursivo};
use olimpic_core::prova::nota::{maxima, texto_da_nota};

const ID: &str = "opm-1";

/// A questão `n` do lote.
pub fn questao(n: usize) -> Questao {
    questao_discursiva(ID, n)
}

/// Uma casa de um quadriculado, como (linha, coluna) a partir de 1.
pub type Casa = (i64, i64);

/// O comprimento da peça comprida das questões 4 e 5 (3 casas seguidas).
pub const COMPRIMENTO: i64 = 3;

/// As posições da peça comprida sobre `casas` (as casas que existem, na ordem das linhas): primeiro as deitadas (3 casas
/// seguidas de uma linha) e depois as em pé (3 casas seguidas de uma coluna), cada uma com as casas que ocupa. Só vale
/// a posição cujas 3 casas existem.
pub fn posicoes_comprimento_3(casas: &[Casa]) -> (Vec<Vec<Casa>>, Vec<Vec<Casa>>) {
    let existe = |c: &Casa| casas.contains(c);
    let (mut deitadas, mut em_pe) = (Vec::new(), Vec::new());
    for &(linha, coluna) in casas {
        let deitada: Vec<Casa> = (0..COMPRIMENTO).map(|k| (linha, coluna + k)).collect();
        let de_pe: Vec<Casa> = (0..COMPRIMENTO).map(|k| (linha + k, coluna)).collect();
        if deitada.iter().all(existe) {
            deitadas.push(deitada);
        }
        if de_pe.iter().all(existe) {
            em_pe.push(de_pe);
        }
    }
    (deitadas, em_pe)
}

/// Percorre **todos** os 2^n conjuntos de `pecas` e devolve quantos conjuntos viu (para o `assert_eq!` do tamanho do
/// espaço) e, dentre eles, os que não têm duas peças na mesma casa, cada um como a lista de índices das peças.
pub fn conjuntos_sem_sobreposicao(pecas: &[Vec<Casa>]) -> (usize, Vec<Vec<usize>>) {
    let mut vistos = 0;
    let mut validos = Vec::new();
    for mascara in 0_u32..(1 << pecas.len()) {
        vistos += 1;
        let escolhidas: Vec<usize> = (0..pecas.len()).filter(|i| mascara >> i & 1 == 1).collect();
        let mut usadas: Vec<Casa> = Vec::new();
        let mut sobrepoe = false;
        for &i in &escolhidas {
            for &casa in &pecas[i] {
                sobrepoe |= usadas.contains(&casa);
                usadas.push(casa);
            }
        }
        if !sobrepoe {
            validos.push(escolhidas);
        }
    }
    (vistos, validos)
}

/// Os valores das 7 questões: a sequência da capa da prova de 2024 (2, 2, 3, 3, 4, 4 e 6), dentro da faixa que o formato
/// oficial da OPM aceita.
const VALORES: [u32; 7] = [2, 2, 3, 3, 4, 4, 6];

/// Distribuição: as 35 questões da OPM (Nível α) na amostra do mapa (2020 a 2024) vezes 0,2, maior resto. Com 7 vagas:
/// `figuras-e-angulos` (1,0) tem a sua, `razao-e-proporcao` (0,8) e `multiplos-e-divisores` (0,6) levam os maiores
/// restos, e os nove tópicos empatados em 0,4 disputam as 4 vagas que sobram. Desempate: fica fora o tópico sem questão
/// da OPM inédita nas aulas (`principio-multiplicativo`, `porcentagem`), e entre os restantes vale o maior peso geral
/// (tabela (c) do mapa): `quebra-cabecas-visuais`, `contagem-por-listagem`, `sistema-decimal-e-algarismos` e
/// `areas-por-decomposicao`. Na ordem da prova.
const TOPICOS: [(&str, usize); 7] = [
    ("razao-e-proporcao", 1),
    ("figuras-e-angulos", 1),
    ("multiplos-e-divisores", 1),
    ("quebra-cabecas-visuais", 1),
    ("contagem-por-listagem", 1),
    ("areas-por-decomposicao", 1),
    ("sistema-decimal-e-algarismos", 1),
];

/// O ano e a questão de referência de cada questão do lote (OPM, Nível α, fase única), na ordem do simulado.
const REFERENCIAS: [(u16, u16); 7] = [
    (2022, 2),
    (2024, 2),
    (2024, 3),
    (2024, 4),
    (2023, 6),
    (2020, 6),
    (2022, 7),
];

// O simulado inteiro: 7 questões discursivas (`Estilo::Opm.formato()`) com 1, 1, 2, 2, 2, 2 e 3 itens.
testes_gerais_do_lote!(
    discursivo: ID,
    Estilo::Opm,
    TOPICOS,
    itens = [1, 1, 2, 2, 2, 2, 3],
    referencias = REFERENCIAS
);

#[test]
fn itens_e_rubrica_do_lote() {
    // Os itens de cada questão são os da chamada da macro acima.
    let v = lista_do_banco(ID);
    let mut sem_resposta = Vec::new();
    let mut com_unidade = Vec::new();
    for q in &v.lista().questoes {
        for i in itens(q) {
            // Todo critério vale 1 ponto; o item com resposta final tem a resposta mais uma justificativa (2 critérios) e
            // o item só de justificativa tem uma (1 critério).
            assert!(
                i.criterios.iter().all(|c| c.pontos == 1),
                "{}/{}",
                q.id,
                i.id
            );
            let tipos: Vec<&str> = i
                .criterios
                .iter()
                .map(|c| {
                    if c.tipo == comum::banco::R {
                        "resposta"
                    } else {
                        "justificativa"
                    }
                })
                .collect();
            match &i.resposta {
                Some(Resposta::Numerica(n)) => {
                    assert_eq!(tipos, ["resposta", "justificativa"], "{}/{}", q.id, i.id);
                    if let Some(u) = &n.unidade {
                        com_unidade.push((format!("{}/{}", q.id, i.id), u.clone()));
                    }
                }
                Some(Resposta::MultiplaEscolha(_)) => {
                    panic!("{}/{}: múltipla escolha numa discursiva da OPM", q.id, i.id)
                }
                None => {
                    assert_eq!(tipos, ["justificativa"], "{}/{}", q.id, i.id);
                    sem_resposta.push(format!("{}/{}", q.id, i.id));
                }
            }
        }
    }
    let total: usize = v.lista().questoes.iter().map(|q| itens(q).len()).sum();
    assert_eq!(total, 13);
    assert_eq!(total - sem_resposta.len(), 11);
    // Os itens sem resposta final são provas: q3 (b) e q4 (b).
    assert_eq!(sem_resposta, [format!("{ID}-q3/b"), format!("{ID}-q4/b")]);
    // Só estes itens têm unidade (o campo da resposta mostra a unidade ao lado).
    let unidades: Vec<(String, String)> = [
        (1, "a", "pontos"),
        (2, "a", "graus"),
        (6, "a", "metros quadrados"),
        (6, "b", "metros"),
    ]
    .iter()
    .map(|(n, i, u)| (format!("{ID}-q{n}/{i}"), (*u).to_string()))
    .collect();
    assert_eq!(com_unidade, unidades);
}

/// Faz o simulado real: responde com o gabarito cada item numérico das questões fora de `em_branco` (índices de 0),
/// entrega, vê a solução e marca como cumpridos todos os critérios de justificativa delas, e conclui. As questões em
/// branco ficam sem resposta e sem marca.
fn corrigir(em_branco: &[usize]) -> ResultadoDiscursivo {
    let lista = lista_do_banco(ID);
    let mut prova = ProvaDiscursiva::simulado(&lista).expect("o simulado abre");
    let questoes = lista.lista().questoes.clone();
    for (q, questao) in questoes
        .iter()
        .enumerate()
        .filter(|(q, _)| !em_branco.contains(q))
    {
        for i in itens(questao) {
            if let Some(Resposta::Numerica(n)) = &i.resposta {
                prova
                    .responder(q, &i.id, &n.valor.to_string())
                    .unwrap_or_else(|e| panic!("{}/{}: {e}", questao.id, i.id));
            }
        }
    }
    prova.entregar().expect("entrega");
    for (q, questao) in questoes
        .iter()
        .enumerate()
        .filter(|(q, _)| !em_branco.contains(q))
    {
        prova.ver_solucao(q).expect("vê a solução");
        for i in itens(questao) {
            for c in i.criterios.iter().filter(|c| c.tipo == comum::banco::J) {
                prova.marcar(q, &c.id, Marca::Cumprido).expect("marca");
            }
        }
    }
    prova.concluir().expect("conclui")
}

#[test]
fn cinco_maiores_dao_a_nota() {
    // O formato: os valores das questões são os da capa da prova, a OPM permite calculadora e valem as 5 maiores notas
    // (6 + 4 + 4 + 3 + 3 = 20 de 24).
    let lista = lista_do_banco(ID);
    let valores: Vec<u32> = lista.lista().questoes.iter().map(|q| q.valor).collect();
    assert_eq!(valores, VALORES);
    let formato = Estilo::Opm.formato();
    assert!(formato.calculadora, "a OPM permite calculadora");
    assert_eq!(valores.iter().sum::<u32>(), 24);
    assert_eq!(texto_da_nota(&maxima(formato.nota, &valores, false)), "20");
    // (i) Tudo certo: a nota é a soma das 5 maiores, 6 + 4 + 4 + 3 + 3 = 20, de 20.
    let r = corrigir(&[]);
    assert_eq!(texto_da_nota(&r.nota), "20");
    assert_eq!(texto_da_nota(&r.nota_maxima), "20");
    assert_eq!(r.pendentes, 0);
    let pontos: Vec<u32> = r.questoes.iter().map(|q| q.pontos).collect();
    assert_eq!(pontos, VALORES);
    // (ii) As duas questões de 2 pontos em branco: sobram 3 + 3 + 4 + 4 + 6, e a nota não cai.
    let r = corrigir(&[0, 1]);
    let pontos: Vec<u32> = r.questoes.iter().map(|q| q.pontos).collect();
    assert_eq!(pontos, [0, 0, 3, 3, 4, 4, 6]);
    assert_eq!(texto_da_nota(&r.nota), "20");
    // (iii) Só a de 6 pontos em branco: 4 + 4 + 3 + 3 + 2 = 16.
    let r = corrigir(&[6]);
    assert_eq!(texto_da_nota(&r.nota), "16");
    assert_eq!(texto_da_nota(&r.nota_maxima), "20");
}
