//! Testes das aulas do bloco 6 (`aulas-restos-e-medidas`): `mmc-e-mdc`, `ciclos-e-calendario`,
//! `voltas-e-ultimo-algarismo` e `medidas-tempo-e-dinheiro`. Cada aula tem o seu módulo: uma tabela de casos com os
//! **dados** de cada pergunta, o gabarito recalculado por força bruta (varredura, simulação passo a passo) e por um
//! segundo caminho (o método da aula), os valores de erro refeitos a partir da regra de origem e as contas da exposição
//! montadas com `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`; aqui ficam só os que **este bloco**
//! usa em mais de uma aula (a primeira coincidência de ciclos e a posição num ciclo).

#[path = "../comum/mod.rs"]
mod comum;

mod ciclos_e_calendario;
mod medidas_tempo_e_dinheiro;
mod mmc_e_mdc;
mod voltas_e_ultimo_algarismo;

use comum::aulas::{ErroLigado, confere_formulas, confere_gabarito, erros_sem_valor};
use olimpic_core::aula::Pergunta;

/// A primeira vez, depois do começo (t = 0), em que todos os ciclos de `periodos` coincidem: varre t = 1, 2, … até todos
/// os períodos dividirem t. É a **busca** de que o teste parte; o `mmc` de `comum` é só o segundo caminho.
pub fn primeira_coincidencia(periodos: &[i64]) -> i64 {
    assert!(periodos.iter().all(|p| *p > 0), "períodos positivos");
    (1..)
        .find(|t| periodos.iter().all(|p| t % p == 0))
        .expect("existe")
}

/// Os dias da semana como as alternativas das aulas os escrevem, de segunda a domingo.
pub const SEMANA: [&str; 7] = [
    "Segunda-feira",
    "Terça-feira",
    "Quarta-feira",
    "Quinta-feira",
    "Sexta-feira",
    "Sábado",
    "Domingo",
];

/// O item da posição `n` (1, 2, 3, …) de um padrão que se repete: **simula** andando do primeiro item, `n − 1` passos,
/// voltando ao começo ao passar do último. É o que a regra "o resto de `n` por P" tem de reproduzir.
pub fn posicao_no_ciclo<T: Copy>(ciclo: &[T], n: usize) -> T {
    assert!(
        n >= 1 && !ciclo.is_empty(),
        "posição de 1 em diante, ciclo não vazio"
    );
    let mut indice = 0;
    for _ in 1..n {
        indice = (indice + 1) % ciclo.len();
    }
    ciclo[indice]
}

/// A divisão como a aula a escreve: `83 = 16 × 5 + 3` (total = quociente × divisor + resto).
pub fn conta(total: i64, divisor: i64) -> String {
    format!(
        "{total} = {} × {divisor} + {}",
        total / divisor,
        total % divisor
    )
}

/// O texto de uma alternativa de rótulo (cor, nome): a primeira letra maiúscula.
pub fn capitalizada(texto: &str) -> String {
    let mut letras = texto.chars();
    match letras.next() {
        Some(primeira) => primeira.to_uppercase().chain(letras).collect(),
        None => String::new(),
    }
}

/// Uma múltipla escolha cujas alternativas são rótulos de texto (um dia da semana, uma cor, um horário): o rótulo certo,
/// vindo da simulação ou da conta, e as alternativas na ordem do JSON, cada uma com o erro que representa. As erradas com
/// erro saem da **regra de origem** (escrita na tabela de casos do módulo da aula).
pub struct Rotulo {
    pub correta: String,
    pub alternativas: Vec<(String, Option<&'static str>)>,
}

/// Só a alternativa correta é o rótulo da conta, e cada alternativa liga o erro da tabela.
pub fn confere_rotulo(p: &Pergunta, r: &Rotulo) {
    let itens: Vec<(&str, String, Option<&str>)> = r
        .alternativas
        .iter()
        .map(|(texto, erro)| (texto.as_str(), texto.clone(), *erro))
        .collect();
    confere_formulas(p, &itens, |texto| *texto == r.correta);
}

/// Os erros das alternativas de rótulo (que não dizem número): só o id do erro.
pub fn erros_do_rotulo(r: &Rotulo) -> Vec<ErroLigado> {
    erros_sem_valor(r.alternativas.iter().filter_map(|(_, e)| *e))
}

/// Uma alternativa de número da múltipla escolha com "Nenhum...": o texto, `Some(k)` se diz o número `k` (`None` para o
/// "Nenhum...") e o erro que ela representa.
pub type AlternativaOuNenhum = (&'static str, Option<i64>, Option<&'static str>);

/// Problema **sem solução** com alternativas numéricas: nenhum número serve (`sem_solucao` vem de uma varredura do
/// teste), só o "Nenhum..." é correto, e cada alternativa numérica falha em `serve`.
pub fn confere_com_nenhum(
    p: &Pergunta,
    alternativas: &[AlternativaOuNenhum],
    serve: impl Fn(i64) -> bool,
    sem_solucao: bool,
) {
    assert!(sem_solucao, "{}: o problema tem solução", p.id);
    confere_gabarito(p, None);
    confere_formulas(p, alternativas, |alternativa| match alternativa {
        Some(k) => serve(*k),
        None => sem_solucao,
    });
}

#[test]
fn auxiliares_do_bloco() {
    assert_eq!(primeira_coincidencia(&[6, 8]), 24);
    assert_eq!(primeira_coincidencia(&[4, 6, 10]), 60);
    assert_eq!(primeira_coincidencia(&[5, 15]), 15);
    assert_eq!(primeira_coincidencia(&[7]), 7);
    assert_eq!(posicao_no_ciclo(&["a", "b", "c"], 1), "a");
    assert_eq!(posicao_no_ciclo(&["a", "b", "c"], 3), "c");
    assert_eq!(posicao_no_ciclo(&["a", "b", "c"], 4), "a");
    assert_eq!(posicao_no_ciclo(&["a", "b", "c"], 83), "b");
}

#[test]
#[should_panic(expected = "períodos positivos")]
fn primeira_coincidencia_nao_aceita_periodo_zero() {
    primeira_coincidencia(&[0, 4]);
}
