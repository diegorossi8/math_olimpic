//! `aulas/restricoes-primeiro.json`: começar pela casa que tem regra, abrir casos quando a regra de uma casa muda as
//! opções de outra, e contar vizinhos de cores diferentes. O gabarito sai da enumeração (`numeros` para os números,
//! `pinturas` para bandeiras e círculos, `arrumacoes` para filas, pilhas e peças) e do método da aula (casos pela
//! unidade, todos menos os que não servem, escolha a escolha). Os erros saem da regra de origem de cada um.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{confere_nenhum, numeros, total};
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "restricoes-primeiro";

const ZERO: &str = "e-zero-na-frente";
const SEM_CASOS: &str = "e-sem-casos";
const IGNORA: &str = "e-ignora-a-regra";
const TIRA: &str = "e-tira-demais";

/// Os algarismos de 0 a 4 e de 0 a 5.
const DE_0_A_4: [i64; 5] = [0, 1, 2, 3, 4];
const DE_0_A_5: [i64; 6] = [0, 1, 2, 3, 4, 5];

/// Os números de três algarismos sem repetir com `digitos` que acabam num dos algarismos de `unidades`.
fn terminados_em(digitos: &[i64], unidades: &[i64], zero_na_frente: bool) -> Vec<i64> {
    numeros(digitos, 3, false, zero_na_frente)
        .into_iter()
        .filter(|n| unidades.contains(&(n % 10)))
        .collect()
}

/// Os pares e os ímpares entre os números de três algarismos sem repetir.
fn pares(digitos: &[i64], zero_na_frente: bool) -> Vec<i64> {
    numeros(digitos, 3, false, zero_na_frente)
        .into_iter()
        .filter(|n| n % 2 == 0)
        .collect()
}

fn impares(digitos: &[i64], zero_na_frente: bool) -> Vec<i64> {
    numeros(digitos, 3, false, zero_na_frente)
        .into_iter()
        .filter(|n| n % 2 == 1)
        .collect()
}

/// O método da aula, caso a caso: para cada unidade, a centena não pode ser 0 nem a unidade, e a dezena fica com o que
/// sobra. Devolve (unidade, opções da centena, opções da dezena, números do caso).
fn casos_da_unidade(digitos: &[i64], unidades: &[i64]) -> Vec<(i64, i64, i64, i64)> {
    unidades
        .iter()
        .map(|u| {
            let centena = digitos.iter().filter(|h| **h != 0 && *h != u).count() as i64;
            let dezena = digitos.len() as i64 - 2;
            (*u, centena, dezena, centena * dezena)
        })
        .collect()
}

/// O método dos casos, somado.
fn por_casos(digitos: &[i64], unidades: &[i64]) -> i64 {
    casos_da_unidade(digitos, unidades)
        .iter()
        .map(|(.., n)| *n)
        .sum()
}

/// A regra do erro `e-sem-casos`: escolhe a unidade e dá à centena e à dezena sempre o mesmo número de opções, como se
/// a unidade nunca fosse o 0 (centena sem o 0 e sem a unidade, dezena sem as duas).
fn sem_casos(unidades: usize, digitos: usize) -> i64 {
    (unidades * (digitos - 2) * (digitos - 2)) as i64
}

/// As ligações de uma fila de `n` listras: cada uma com a vizinha.
fn fila(n: usize) -> Vec<(usize, usize)> {
    (0..n - 1).map(|i| (i, i + 1)).collect()
}

/// Todas as pinturas de `n` figuras com `cores` cores, em que figuras ligadas têm cores diferentes.
fn pinturas(n: usize, cores: usize, ligacoes: &[(usize, usize)]) -> Vec<Vec<usize>> {
    tuplas(&vec![cores; n])
        .into_iter()
        .filter(|cor| ligacoes.iter().all(|(a, b)| cor[*a] != cor[*b]))
        .collect()
}

/// As arrumações diferentes de `pecas` (peças iguais não se distinguem) em fila.
fn arrumacoes<T: Ord + Clone>(pecas: &[T]) -> BTreeSet<Vec<T>> {
    permutacoes(pecas).into_iter().collect()
}

/// O método da aula para os vizinhos diferentes: a primeira listra tem todas as `cores` e cada uma das outras, uma a menos.
fn opcoes_da_fila(listras: usize, cores: i64) -> Vec<i64> {
    std::iter::once(cores)
        .chain((1..listras).map(|_| cores - 1))
        .collect()
}

/// O método da aula para números sem o 0 na lista: a unidade tem os algarismos da `paridade` (0 par, 1 ímpar), a centena
/// tem os outros menos um (nenhum é 0) e a dezena, os que sobram. Devolve (unidade, centena, dezena).
fn opcoes_sem_zero(digitos: &[i64], paridade: i64) -> Vec<i64> {
    let n = digitos.len() as i64;
    let unidades = digitos.iter().filter(|d| *d % 2 == paridade).count() as i64;
    vec![unidades, n - 1, n - 2]
}

/// A regra do erro `e-tira-demais`: da segunda listra em diante, `cores − 2` opções.
fn tira_demais(listras: u32, cores: i64) -> i64 {
    cores * (cores - 2).pow(listras - 1)
}

/// Quantas bandeiras de `n` listras em fila se pintam com `cores` cores, vizinhas diferentes.
fn bandeiras(n: usize, cores: usize) -> i64 {
    pinturas(n, cores, &fila(n)).len() as i64
}

/// O erro de cada alternativa de `v-triangulo` a partir da regra de origem: ignorar as ligações (2 cores em 3 círculos
/// soltos) ou pintar como uma fila (sem a ligação entre o primeiro e o terceiro).
fn erro_do_triangulo(valor: i64) -> Option<&'static str> {
    (valor == total(&[2; 3]) || valor == bandeiras(3, 2)).then_some(IGNORA)
}

/// As alternativas de `v-triangulo`, na ordem do JSON (o `None` é a "Nenhum").
fn triangulo() -> Vec<ItemSemSolucao> {
    let numero = |v: i64, texto: &'static str| (texto, Some(v), erro_do_triangulo(v));
    vec![
        numero(2, "2"),
        numero(4, "4"),
        (
            "Nenhum: com 2 cores, dois dos três círculos ficam iguais, e eles estão ligados",
            None,
            None,
        ),
        numero(6, "6"),
        numero(8, "8"),
    ]
}

/// Quantas opções cada listra depois da primeira tem, segundo a alternativa, com `cores` cores e `listras` listras.
type Opcoes = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, as opções da alternativa, erro).
const REGRA: [(&str, Opcoes, Option<&str>); 5] = [
    ("C opções", |c, _| c, Some(IGNORA)),
    ("C − 2 opções", |c, _| c - 2, Some(TIRA)),
    ("C − 1 opções", |c, _| c - 1, None),
    ("C − N opções", |c, n| c - n, None),
    ("1 opção", |_, _| 1, None),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-triangulo`: nenhuma pintura do triângulo com 2 cores.
    Triangulo,
    /// `v-regra`: as opções de cada listra.
    Regra,
}
use Especifico::{Regra, Triangulo};

/// Os nomes de uma fila de crianças.
fn criancas(n: usize) -> Vec<&'static str> {
    ["Bia", "Caio", "Davi", "Gil", "Lia"][..n].to_vec()
}

/// Os livros de `p-estante`: um dicionário, 2 de aventura e 4 de ciência.
const ESTANTE: [&str; 7] = ["D", "A", "A", "C", "C", "C", "C"];

/// Quantas posições, no começo e no fim da estante, o dicionário não pode ocupar (as duas primeiras e as duas últimas).
const MARGEM: usize = 2;

/// Os lugares da estante em que o dicionário pode ficar: fora das `MARGEM` primeiras e das `MARGEM` últimas posições.
fn lugares_do_dicionario() -> usize {
    (0..ESTANTE.len())
        .filter(|i| *i >= MARGEM && *i + MARGEM < ESTANTE.len())
        .count()
}

/// Quantos livros de aventura tem a `ESTANTE`.
fn livros_de_aventura() -> usize {
    ESTANTE.iter().filter(|l| **l == "A").count()
}

/// Os jeitos de pôr os livros de aventura nas posições que o dicionário deixa livres (os de ciência ocupam o resto).
fn jeitos_da_aventura() -> usize {
    let livres = (0..ESTANTE.len() as i64 - 1).collect::<Vec<i64>>();
    combinacoes(&livres, livros_de_aventura()).len()
}

/// Os círculos de `p-circulos`: um triângulo (0, 1, 2), o quarto ligado ao primeiro e o quinto ligado ao quarto.
const TRIANGULO: [(usize, usize); 3] = [(0, 1), (1, 2), (0, 2)];
const CIRCULOS: [(usize, usize); 5] = [(0, 1), (1, 2), (0, 2), (0, 3), (3, 4)];

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão: as peças da exposição.
        (
            "r-4-vezes-3",
            vec!["4 × 3"],
            Conta {
                valor: total(&[4, 3]),
                metodo: 4 * 3,
            },
        ),
        (
            "r-4-vezes-4-vezes-3",
            vec!["4 × 4 × 3"],
            Conta {
                valor: total(&[4, 4, 3]),
                metodo: 4 * 4 * 3,
            },
        ),
        (
            "r-3-vezes-2-vezes-2-vezes-2",
            vec!["3 × 2 × 2 × 2"],
            Conta {
                valor: total(&[3, 2, 2, 2]),
                metodo: 3 * 2 * 2 * 2,
            },
        ),
        // Exploração: algarismos de 0 a 5, sem repetir.
        (
            "ex-terminam-em-0",
            vec!["0, 1, 2, 3, 4 e 5", "terminam em 0"],
            Num {
                valor: terminados_em(&DE_0_A_5, &[0], false).len() as i64,
                metodo: por_casos(&DE_0_A_5, &[0]),
                // Ignora o "sem repetir".
                erros: vec![(
                    IGNORA,
                    numeros(&DE_0_A_5, 3, true, false)
                        .iter()
                        .filter(|n| *n % 10 == 0)
                        .count() as i64,
                )],
            },
        ),
        (
            "ex-pares",
            vec!["0, 1, 2, 3, 4 e 5", "são pares"],
            Num {
                valor: pares(&DE_0_A_5, false).len() as i64,
                metodo: por_casos(&DE_0_A_5, &[0, 2, 4]),
                erros: vec![
                    (ZERO, pares(&DE_0_A_5, true).len() as i64),
                    (SEM_CASOS, sem_casos(3, DE_0_A_5.len())),
                ],
            },
        ),
        (
            "ex-impares",
            vec!["0, 1, 2, 3, 4 e 5", "são ímpares"],
            Num {
                valor: impares(&DE_0_A_5, false).len() as i64,
                // O método da aula: todos os números menos os pares.
                metodo: total(&[5, 5, 4]) - por_casos(&DE_0_A_5, &[0, 2, 4]),
                erros: vec![(ZERO, impares(&DE_0_A_5, true).len() as i64)],
            },
        ),
        (
            "ex-multiplos-de-5",
            vec!["0, 1, 2, 3, 4 e 5", "múltiplos de 5"],
            Num {
                valor: terminados_em(&DE_0_A_5, &[0, 5], false).len() as i64,
                metodo: por_casos(&DE_0_A_5, &[0, 5]),
                erros: vec![
                    (SEM_CASOS, sem_casos(2, DE_0_A_5.len())),
                    (ZERO, terminados_em(&DE_0_A_5, &[0, 5], true).len() as i64),
                ],
            },
        ),
        // Variação.
        (
            "v-bandeira-5",
            vec!["5 listras", "4 cores"],
            Num {
                valor: bandeiras(5, 4),
                metodo: opcoes_da_fila(5, 4).iter().product(),
                erros: vec![(TIRA, tira_demais(5, 4))],
            },
        ),
        (
            "v-bia-no-meio",
            vec!["A Bia, o Caio, o Davi e o Gil", "nenhuma das pontas"],
            Num {
                valor: arrumacoes(&criancas(4))
                    .iter()
                    .filter(|fila| fila[0] != "Bia" && fila[3] != "Bia")
                    .count() as i64,
                // O método da aula: a Bia tem 2 lugares e os outros três se arrumam nos que sobram.
                metodo: 2 * permutacoes(&criancas(3)).len() as i64,
                erros: vec![(IGNORA, arrumacoes(&criancas(4)).len() as i64)],
            },
        ),
        (
            "v-triangulo",
            vec!["Três círculos", "2 cores", "ligados têm cores diferentes"],
            Proprio(Triangulo),
        ),
        (
            "v-sem-zero",
            vec!["1, 2, 3, 4 e 5", "pares"],
            Num {
                valor: pares(&[1, 2, 3, 4, 5], false).len() as i64,
                // Sem o 0, a unidade tem as opções pares e as outras casas ficam sempre com as que sobram.
                metodo: opcoes_sem_zero(&[1, 2, 3, 4, 5], 0).iter().product(),
                erros: vec![],
            },
        ),
        (
            "v-quantas-cores",
            vec!["3 listras", "150 jeitos"],
            Num {
                valor: so_um(
                    (2..=20)
                        .filter(|cores| bandeiras(3, *cores as usize) == 150)
                        .collect(),
                ),
                // O método da aula: cores × (cores − 1) × (cores − 1) = 150.
                metodo: (2..=20)
                    .find(|c| c * (c - 1) * (c - 1) == 150)
                    .expect("existe"),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["N listras", "C cores"], Proprio(Regra)),
        // Síntese.
        (
            "sv-impares-1-a-4",
            vec!["1, 2, 3 e 4", "ímpares"],
            Num {
                valor: impares(&[1, 2, 3, 4], false).len() as i64,
                metodo: opcoes_sem_zero(&[1, 2, 3, 4], 1).iter().product(),
                // Ignora o "sem repetir".
                erros: vec![(
                    IGNORA,
                    numeros(&[1, 2, 3, 4], 3, true, false)
                        .iter()
                        .filter(|n| *n % 2 == 1)
                        .count() as i64,
                )],
            },
        ),
        // Saída.
        (
            "s-pares-0-a-3",
            vec!["0, 1, 2 e 3", "pares"],
            Num {
                valor: pares(&[0, 1, 2, 3], false).len() as i64,
                metodo: por_casos(&[0, 1, 2, 3], &[0, 2]),
                erros: vec![
                    (ZERO, pares(&[0, 1, 2, 3], true).len() as i64),
                    (SEM_CASOS, sem_casos(2, 4)),
                ],
            },
        ),
        (
            "s-bandeira-4-cores",
            vec!["4 listras", "4 cores"],
            Num {
                valor: bandeiras(4, 4),
                metodo: opcoes_da_fila(4, 4).iter().product(),
                erros: vec![(IGNORA, total(&[4; 4])), (TIRA, tira_demais(4, 4))],
            },
        ),
        (
            "s-davi-na-ponta",
            vec!["Cinco crianças", "Davi", "pontas"],
            Num {
                valor: arrumacoes(&criancas(5))
                    .iter()
                    .filter(|fila| fila[0] == "Davi" || fila[4] == "Davi")
                    .count() as i64,
                metodo: 2 * permutacoes(&criancas(4)).len() as i64,
                erros: vec![(IGNORA, arrumacoes(&criancas(5)).len() as i64)],
            },
        ),
        // Prática.
        (
            "p-estante",
            vec![
                "7 livros",
                "1 dicionário",
                "2 de aventura iguais",
                "4 de ciência iguais",
                "nas duas primeiras nem nas duas últimas",
            ],
            Num {
                valor: arrumacoes(&ESTANTE)
                    .iter()
                    .filter(|estante| {
                        let lugar = estante.iter().position(|l| *l == "D").expect("dicionário");
                        (MARGEM..ESTANTE.len() - MARGEM).contains(&lugar)
                    })
                    .count() as i64,
                // O método da aula: o dicionário tem 3 lugares e as outras 6 posições se arrumam escolhendo quais
                // têm os 2 livros de aventura.
                metodo: lugares_do_dicionario() as i64 * jeitos_da_aventura() as i64,
                erros: vec![(IGNORA, arrumacoes(&ESTANTE).len() as i64)],
            },
        ),
        (
            "p-circulos",
            vec!["Cinco círculos", "3 cores"],
            Num {
                valor: pinturas(5, 3, &CIRCULOS).len() as i64,
                // O método da aula: o triângulo primeiro; cada círculo de fora tem as cores que sobram.
                metodo: pinturas(3, 3, &TRIANGULO).len() as i64 * 2 * 2,
                erros: vec![(IGNORA, total(&[3; 5]))],
            },
        ),
        (
            "p-xadrez",
            vec![
                "6 casas",
                "um rei, uma dama, duas torres iguais e dois cavalos iguais",
                "entre as duas torres",
            ],
            Num {
                valor: arrumacoes(&["R", "D", "T", "T", "C", "C"])
                    .iter()
                    .filter(|fila| {
                        let torres: Vec<usize> = (0..6).filter(|i| fila[*i] == "T").collect();
                        let rei = fila.iter().position(|p| *p == "R").expect("rei");
                        torres[0] < rei && rei < torres[1]
                    })
                    .count() as i64,
                // O método da aula: 3 casas para o rei e as torres (o rei no meio) e a dama e os cavalos nas outras 3.
                metodo: (combinacoes(&[0, 1, 2, 3, 4, 5], 3).len()
                    * arrumacoes(&["D", "C", "C"]).len()) as i64,
                erros: vec![(
                    IGNORA,
                    arrumacoes(&["R", "D", "T", "T", "C", "C"]).len() as i64,
                )],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Triangulo => erros_dos_itens_sem_solucao(&triangulo()),
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Triangulo => {
            let triangulo_com_2_cores = pinturas(3, 2, &TRIANGULO).len();
            confere_nenhum(p, &triangulo(), triangulo_com_2_cores);
        }
        Regra => {
            // Só "C − 1" dá o total de toda fila de N listras (2 a 5) com C cores (2 a 4).
            let total_de = |opcoes: Opcoes, n: i64, c: i64| c * opcoes(c, n).pow(n as u32 - 1);
            confere_formulas(p, &REGRA, |opcoes| {
                (2..=5).all(|n| {
                    (2..=4).all(|c| total_de(*opcoes, n, c) == bandeiras(n as usize, c as usize))
                })
            });
            // As regras de origem dos erros: ignorar a regra é C elevado a N, e tirar demais é C − 2.
            for (n, c) in [(3, 3), (4, 4), (5, 4)] {
                assert_eq!(
                    total_de(|c, _| c, n, c),
                    total(&vec![c as usize; n as usize])
                );
                assert_eq!(total_de(|c, _| c - 2, n, c), tira_demais(n as u32, c));
            }
        }
    });
    explicacoes_das_contas(valida.aula());
    // Com 2 cores o triângulo não se pinta, mas a fila de 3 listras, sim.
    assert!(pinturas(3, 2, &TRIANGULO).is_empty());
    // As questões reais, só para conferir a estrutura citada nas observações.
    // OBMEP 2024 F1 Q14: 6 cubos em três pares de cores, o par vermelho fora da base e do topo: 36.
    assert_eq!(
        arrumacoes(&["V", "V", "A", "A", "G", "G"])
            .iter()
            .filter(|pilha| pilha[0] != "V" && pilha[5] != "V")
            .count(),
        36
    );
    // OBMEP 2024 F1 Q17: o quadrado de 4 círculos, com 3 cores: 18 (os 4 círculos presos a pares vizinhos só têm
    // uma cor possível).
    let quadrado = [(0, 1), (1, 2), (2, 3), (3, 0)];
    assert_eq!(pinturas(4, 3, &quadrado).len(), 18);
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    // ex-pares: 20 (unidade 0) e 16 de cada (unidades 2 e 4).
    let caso = casos_da_unidade(&DE_0_A_5, &[0, 2, 4]);
    confere_explicacao(
        aula,
        "ex-pares",
        format!(
            "terminando em 0 são {}; terminando em 2 ou em 4, a centena tem {} opções e a dezena {}, são {} de cada, e {} + {} + {} = {}",
            caso[0].3,
            caso[1].1,
            caso[1].2,
            caso[1].3,
            caso[0].3,
            caso[1].3,
            caso[2].3,
            por_casos(&DE_0_A_5, &[0, 2, 4])
        ),
    );
    assert_eq!(caso[1].3, caso[2].3);
    // ex-impares: 16 de cada (1, 3 e 5), e 100 − 52 = 48.
    let impares_caso = casos_da_unidade(&DE_0_A_5, &[1, 3, 5]);
    assert!(impares_caso.iter().all(|c| c.3 == impares_caso[0].3));
    confere_explicacao(
        aula,
        "ex-impares",
        format!(
            "{} × {} = {} de cada, e 3 × {} = {}",
            impares_caso[0].1,
            impares_caso[0].2,
            impares_caso[0].3,
            impares_caso[0].3,
            impares(&DE_0_A_5, false).len()
        ),
    );
    let todos = numeros(&DE_0_A_5, 3, false, false).len();
    confere_explicacao(
        aula,
        "ex-impares",
        format!(
            "todos são {todos}, e {todos} − {} = {}",
            pares(&DE_0_A_5, false).len(),
            impares(&DE_0_A_5, false).len()
        ),
    );
    // ex-multiplos-de-5: 20 + 16 = 36.
    let c5 = casos_da_unidade(&DE_0_A_5, &[0, 5]);
    confere_explicacao(
        aula,
        "ex-multiplos-de-5",
        format!(
            "terminando em 0 são {}; terminando em 5 são {} × {} = {}, e {} + {} = {}",
            c5[0].3,
            c5[1].1,
            c5[1].2,
            c5[1].3,
            c5[0].3,
            c5[1].3,
            por_casos(&DE_0_A_5, &[0, 5])
        ),
    );
    // s-pares-0-a-3: 6 + 4 = 10.
    let c3 = casos_da_unidade(&[0, 1, 2, 3], &[0, 2]);
    confere_explicacao(
        aula,
        "s-pares-0-a-3",
        format!(
            "terminando em 0, a centena tem {} opções e a dezena {}, são {}; terminando em 2, a centena tem {} (1 ou 3) e a dezena {}, são {}. {} + {} = {}",
            c3[0].1,
            c3[0].2,
            c3[0].3,
            c3[1].1,
            c3[1].2,
            c3[1].3,
            c3[0].3,
            c3[1].3,
            por_casos(&[0, 1, 2, 3], &[0, 2])
        ),
    );
    // v-sem-zero e sv-impares-1-a-4.
    let sem_zero = opcoes_sem_zero(&[1, 2, 3, 4, 5], 0);
    confere_explicacao(
        aula,
        "v-sem-zero",
        format!(
            "{} = {}",
            unidos(&sem_zero, " × "),
            pares(&[1, 2, 3, 4, 5], false).len()
        ),
    );
    let impares_1_a_4 = opcoes_sem_zero(&[1, 2, 3, 4], 1);
    confere_explicacao(
        aula,
        "sv-impares-1-a-4",
        format!(
            "{} = {}",
            unidos(&impares_1_a_4, " × "),
            impares(&[1, 2, 3, 4], false).len()
        ),
    );
    // As bandeiras e os círculos.
    confere_explicacao(
        aula,
        "v-bandeira-5",
        format!(
            "{} = {}",
            unidos(&opcoes_da_fila(5, 4), " × "),
            bandeiras(5, 4)
        ),
    );
    confere_explicacao(
        aula,
        "s-bandeira-4-cores",
        format!(
            "{} = {}",
            unidos(&opcoes_da_fila(4, 4), " × "),
            bandeiras(4, 4)
        ),
    );
    confere_explicacao(
        aula,
        "v-quantas-cores",
        format!("6 × 5 × 5 = {}", bandeiras(3, 6)),
    );
    // Filas, pilhas e peças.
    confere_explicacao(
        aula,
        "v-bia-no-meio",
        format!("2 × {} = 12", permutacoes(&criancas(3)).len()),
    );
    let de_aventura = jeitos_da_aventura();
    let outros = ESTANTE.len() - 1;
    confere_explicacao(
        aula,
        "p-estante",
        format!(
            "o dicionário tem {} lugares e, nos outros {outros}, os {} livros de aventura entram de {de_aventura} jeitos (os de ciência ocupam o resto): {} × {de_aventura} = {}",
            lugares_do_dicionario(),
            livros_de_aventura(),
            lugares_do_dicionario(),
            lugares_do_dicionario() * de_aventura
        ),
    );
    confere_explicacao(
        aula,
        "p-circulos",
        format!(
            "o triângulo tem 3 × 2 × 1 = {} jeitos",
            pinturas(3, 3, &TRIANGULO).len()
        ),
    );
    confere_explicacao(
        aula,
        "p-xadrez",
        format!(
            "ocupam 3 das 6 casas ({} jeitos, o rei no meio); a dama e os cavalos, as outras 3 ({} jeitos). {} × {} = 60",
            combinacoes(&[0, 1, 2, 3, 4, 5], 3).len(),
            arrumacoes(&["D", "C", "C"]).len(),
            combinacoes(&[0, 1, 2, 3, 4, 5], 3).len(),
            arrumacoes(&["D", "C", "C"]).len()
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 21);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: algarismos de 0 a 4, sem repetir, números pares de três algarismos.
    let pares_ancora = pares(&DE_0_A_4, false);
    let total_pares = pares_ancora.len() as i64;
    let casos_u = casos_da_unidade(&DE_0_A_4, &[0, 2, 4]);
    assert_eq!(casos_u.iter().map(|c| c.3).sum::<i64>(), total_pares);
    let (c0, c2, c4) = (casos_u[0], casos_u[1], casos_u[2]);
    let todos = numeros(&DE_0_A_4, 3, false, false);
    let n_todos = todos.len() as i64;
    // Todos: a centena sem o 0 (4), a dezena (4) e a unidade (3).
    assert_eq!(n_todos, total(&[4, 4, 3]));
    let impares_ancora = impares(&DE_0_A_4, false).len() as i64;
    let por_unidade_impar = casos_da_unidade(&DE_0_A_4, &[1, 3]);
    assert!(
        por_unidade_impar
            .iter()
            .all(|c| c.3 == por_unidade_impar[0].3)
    );
    // Os terminados em 0, em ordem crescente.
    let em_0 = terminados_em(&DE_0_A_4, &[0], false);
    assert_eq!(em_0.len() as i64, c0.3);
    // O zero na frente.
    let com_zero = pares(&DE_0_A_4, true);
    assert!(com_zero.contains(&24) && !pares_ancora.contains(&24));
    // O segundo exemplo: bandeira de 4 listras, 3 cores.
    let bandeira = bandeiras(4, 3);

    confere_falas(
        &falas,
        &[
            format!(
                "Unidade {}: a centena tem {} opções e a dezena tem {}, então {} × {} = {}",
                c0.0, c0.1, c0.2, c0.1, c0.2, c0.3
            ),
            format!(
                "Unidade {}: a centena não pode ser 0 nem {}, são {} opções, e a dezena tem {}: {} × {} = {}",
                c2.0, c2.0, c2.1, c2.2, c2.1, c2.2, c2.3
            ),
            format!(
                "Unidade {}: também {} × {} = {}. Somando os casos: {} + {} + {} = {total_pares}",
                c4.0, c4.1, c4.2, c4.3, c0.3, c2.3, c4.3
            ),
            format!(
                "Na centena o 0 não vale: {} opções. Dezena: {}. Unidade: {}",
                4, 4, 3
            ),
            format!(
                "Todos os números sem repetir: {} = {n_todos}",
                unidos(&[4, 4, 3], " × ")
            ),
            format!(
                "{} × {} = {} para cada um, ou seja, {impares_ancora}. Então {n_todos} − {impares_ancora} = {total_pares}",
                por_unidade_impar[0].1, por_unidade_impar[0].2, por_unidade_impar[0].3
            ),
            format!(
                "São {}: {}, como no primeiro jeito",
                lista(&em_0, "e"),
                em_0.len()
            ),
            format!(
                "como em 024, os pares seriam {}. Mas 024 não tem três algarismos",
                com_zero.len()
            ),
            format!(
                "são {impares_ancora}, e {total_pares} + {impares_ancora} = {n_todos}, o total"
            ),
            format!("Então 3 × 2 × 2 × 2 = {bandeira} bandeiras"),
            "A primeira listra tem 3 cores. Cada seguinte tem 2".to_string(),
        ],
    );
    // A revisão guarda as peças: 12 (o caso da unidade 0), 48 (todos os números) e 24 (a bandeira).
    confere_pecas_da_revisao(aula, &format!("Guarde {}, {n_todos} e {bandeira}", c0.3));

    confere_quadro(
        aula,
        "q-ancora-1",
        "0, 1, 2, 3, 4 sem repetir: pares de 3 algarismos?",
    );
    confere_quadro(aula, "q-ancora-2", &format!("{total_pares} números"));
    confere_quadro(
        aula,
        "q-impares",
        &format!("ímpares: {n_todos} − {total_pares} = {impares_ancora}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("4 listras, 3 cores, vizinhas diferentes: 3 × 2 × 2 × 2 = {bandeira}"),
    );
    confere_quadro(
        aula,
        "q-casos",
        &format!(
            "unidade {}: {} × {} = {}; unidade {}: {} × {} = {}; unidade {}: {} → {total_pares}",
            c0.0, c0.1, c0.2, c0.3, c2.0, c2.1, c2.2, c2.3, c4.0, c4.3
        ),
    );
    confere_quadro(
        aula,
        "q-tirar",
        &format!(
            "todos: {} = {n_todos}; ímpares: {} + {} = {impares_ancora}; {n_todos} − {impares_ancora} = {total_pares}",
            unidos(&[4, 4, 3], " × "),
            por_unidade_impar[0].3,
            por_unidade_impar[1].3
        ),
    );
    confere_quadro(
        aula,
        "q-lista",
        &format!(
            "terminam em 0: {}, ... → {}",
            unidos(&em_0[..4], ", "),
            em_0.len()
        ),
    );
    confere_quadro(
        aula,
        "q-zero",
        &format!(
            "sem 0 na frente: 024 não vale (com ele seriam {})",
            com_zero.len()
        ),
    );
    confere_quadro(aula, "q-var-triangulo", "triângulo com 2 cores: impossível");
    confere_quadro(aula, "q-var-sem-zero", "sem o 0: 2 × 4 × 3 = 24, sem casos");
    confere_quadro(
        aula,
        "q-sint-1",
        "comece pela casa que tem regra; se o número de opções de outra casa mudar, abra casos",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "vizinhos diferentes: a primeira com todas as cores, cada seguinte com uma a menos",
    );
    // A lista dos terminados em 0 está em ordem crescente e só tem algarismos diferentes.
    assert!(em_0.windows(2).all(|p| p[0] < p[1]));
    assert!(em_0.iter().all(|n| algarismos_diferentes(*n)));
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-bandeira-5",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-bia-no-meio",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-triangulo",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sem-zero",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantas-cores",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-regra",
            &[C::Generalizacao],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
    ];
    confere_variacao(valida.aula(), &esperado);
}

#[test]
fn contagens() {
    let valida = aula_do_curso(ID);
    confere_estrutura_padrao(
        valida.aula(),
        [
            ("p-estante", "ref-obmep-2024-n1-q14"),
            ("p-circulos", "ref-obmep-2024-n1-q17"),
            ("p-xadrez", "ref-opm-2020-q5"),
        ],
        4,
    );
}
