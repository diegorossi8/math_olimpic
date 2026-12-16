//! `aulas/paridade.json`: achar o que não muda de par para ímpar e provar que um fim é impossível. O invariante
//! ensinado (a paridade da soma, a paridade das coroas) é conferido contra **buscas completas**, e não contra ele mesmo:
//! `finais` enumera todos os números que podem sobrar na lousa, `jogadas` faz busca em largura das moedas, `trocas`
//! enumera as ordens de três pessoas, e as demais contas saem de subconjuntos e de totais alcançáveis.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use crate::com_erros;
use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "paridade";

// ---------------------------------------------------------------------------------------------------------------
// Buscas completas
// ---------------------------------------------------------------------------------------------------------------

/// Todos os números que podem sobrar quando se apaga dois números da lista e se escreve a diferença entre o maior e o
/// menor, até sobrar um só. Tenta todas as jogadas, com memória por lista ordenada.
fn finais(numeros: &[i64]) -> BTreeSet<i64> {
    fn busca(lista: Vec<i64>, memoria: &mut HashMap<Vec<i64>, BTreeSet<i64>>) -> BTreeSet<i64> {
        if lista.len() == 1 {
            return lista.into_iter().collect();
        }
        if let Some(achado) = memoria.get(&lista) {
            return achado.clone();
        }
        let mut todos = BTreeSet::new();
        for i in 0..lista.len() {
            for j in i + 1..lista.len() {
                let mut resto: Vec<i64> = lista
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| *k != i && *k != j)
                    .map(|(_, x)| *x)
                    .collect();
                resto.push((lista[i] - lista[j]).abs());
                resto.sort_unstable();
                todos.extend(busca(resto, memoria));
            }
        }
        memoria.insert(lista, todos.clone());
        todos
    }
    let mut ordenada = numeros.to_vec();
    ordenada.sort_unstable();
    busca(ordenada, &mut HashMap::new())
}

/// Os números de 1 a `ate`.
fn de_1_a(ate: i64) -> Vec<i64> {
    (1..=ate).collect()
}

/// A lista depois de uma sequência de jogadas `(a, b)`: apaga os dois e escreve a diferença. Os números têm de estar lá.
fn simula(inicio: &[i64], jogadas: &[(i64, i64)]) -> Vec<i64> {
    let mut lista = inicio.to_vec();
    for (a, b) in jogadas {
        for x in [a, b] {
            let posicao = lista
                .iter()
                .position(|y| y == x)
                .unwrap_or_else(|| panic!("o {x} não está em {lista:?}"));
            lista.remove(posicao);
        }
        lista.push((a - b).abs());
    }
    lista.sort_unstable();
    lista
}

/// Busca em largura das moedas: com `moedas` moedas, `coroas` delas com coroa e `vira` moedas viradas por jogada, o menor
/// número de jogadas até cada número de coroas.
fn jogadas(moedas: usize, coroas: usize, vira: usize) -> BTreeMap<usize, usize> {
    let mut menor = BTreeMap::from([(coroas, 0)]);
    let mut fila = VecDeque::from([coroas]);
    while let Some(c) = fila.pop_front() {
        // `j` das moedas viradas estavam com coroa e as outras `vira − j`, com cara.
        for j in 0..=vira.min(c) {
            if vira - j > moedas - c {
                continue;
            }
            let novo = c - j + (vira - j);
            if !menor.contains_key(&novo) {
                menor.insert(novo, menor[&c] + 1);
                fila.push_back(novo);
            }
        }
    }
    menor
}

/// Vira as moedas de `indices` (`true` = coroa) e devolve quantas ficam com coroa.
fn vira(moedas: &mut [bool], indices: &[usize]) -> usize {
    for i in indices {
        moedas[*i] = !moedas[*i];
    }
    moedas.iter().filter(|c| **c).count()
}

const PESSOAS: [&str; 3] = ["Rui", "Sol", "Téo"];

/// As ordens de fila (Rui, Sol e Téo, nessa ordem no começo) que aparecem depois de exatamente `k` trocas de dois.
fn trocas(k: usize) -> BTreeSet<Vec<&'static str>> {
    let mut agora: BTreeSet<Vec<&str>> = BTreeSet::from([PESSOAS.to_vec()]);
    for _ in 0..k {
        let mut depois = BTreeSet::new();
        for ordem in &agora {
            for (i, j) in [(0, 1), (0, 2), (1, 2)] {
                let mut nova = ordem.clone();
                nova.swap(i, j);
                depois.insert(nova);
            }
        }
        agora = depois;
    }
    agora
}

/// Os pesos (de 1 a `n`) que podem ficar de fora de modo que os outros se dividam em dois pratos de mesma soma.
fn pesos_de_fora(n: i64) -> BTreeSet<i64> {
    let todos = de_1_a(n);
    todos
        .iter()
        .copied()
        .filter(|fora| {
            let outros: Vec<i64> = todos.iter().copied().filter(|p| p != fora).collect();
            let soma: i64 = outros.iter().sum();
            soma % 2 == 0
                && (0u32..1 << outros.len()).any(|mascara| {
                    let prato: i64 = outros
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| mascara >> i & 1 == 1)
                        .map(|(_, p)| *p)
                        .sum();
                    2 * prato == soma
                })
        })
        .collect()
}

/// Os totais de pedaços que aparecem na caixa, até `limite`, partindo de `inicio` e somando algum dos `acrescimos`.
fn totais_alcancaveis(inicio: i64, acrescimos: &[i64], limite: i64) -> BTreeSet<i64> {
    let mut vistos = BTreeSet::from([inicio]);
    let mut fila = VecDeque::from([inicio]);
    while let Some(t) = fila.pop_front() {
        for a in acrescimos {
            if t + a <= limite && vistos.insert(t + a) {
                fila.push_back(t + a);
            }
        }
    }
    vistos
}

/// O maior número de pares entre `quantidade` inteiros positivos que somam `total` (todas as maneiras, por conjuntos de
/// (soma, pares) depois de cada número).
fn maximo_de_pares(total: i64, quantidade: usize) -> i64 {
    let mut estados: BTreeSet<(i64, i64)> = BTreeSet::from([(0, 0)]);
    for _ in 0..quantidade {
        estados = estados
            .iter()
            .flat_map(|(s, e)| (1..=total - s).map(move |x| (s + x, e + i64::from(x % 2 == 0))))
            .collect();
    }
    estados
        .iter()
        .filter(|(s, _)| *s == total)
        .map(|(_, e)| *e)
        .max()
        .expect("há solução")
}

/// Quantos números ímpares há na lista.
fn impares(lousa: &[i64]) -> i64 {
    lousa.iter().filter(|x| *x % 2 == 1).count() as i64
}

/// A lousa de 1 a `ate` depois de apagar `a` e `b` e escrever a diferença entre eles.
fn apagando(ate: i64, a: i64, b: i64) -> Vec<i64> {
    let mut lousa = de_1_a(ate);
    lousa.retain(|x| *x != a && *x != b);
    lousa.push((a - b).abs());
    lousa
}

fn e_par(x: &i64) -> bool {
    x % 2 == 0
}

// ---------------------------------------------------------------------------------------------------------------
// Regras de origem dos erros
// ---------------------------------------------------------------------------------------------------------------

/// O erro de um valor que alguém diz que pode sobrar, na lousa de 1 a `ate` (`soma` é a soma dos números): `Some` do erro
/// que a regra dá ao valor, `None` se ele não tem erro.
fn erro_do_final(possiveis: &BTreeSet<i64>, soma: i64, valor: i64) -> Option<&'static str> {
    if valor == soma {
        // Escreve a soma dos dois em vez da diferença: o total nunca diminui.
        Some("e-confunde-soma-com-diferenca")
    } else if valor % 2 == 0 && !possiveis.contains(&valor) {
        // Um par que a paridade da soma não deixa sobrar: ignorou a paridade.
        Some("e-ignora-a-paridade")
    } else {
        None
    }
}

/// O erro de uma alternativa de moedas: `Some(k)` diz "k jogadas" e `None` diz que é impossível; `uma_por_jogada` é
/// quantas jogadas teria quem conta uma coroa por jogada; `alcancavel` diz se o alvo existe.
fn erro_das_moedas(
    dado: Option<usize>,
    uma_por_jogada: usize,
    alcancavel: bool,
) -> Option<&'static str> {
    let erra = match dado {
        Some(k) => k == uma_por_jogada,
        None => alcancavel,
    };
    erra.then_some("e-invariante-errado")
}

// ---------------------------------------------------------------------------------------------------------------
// Casos
// ---------------------------------------------------------------------------------------------------------------

/// Uma alternativa sobre o número que sobra: verdadeira se vale para o conjunto `finais` e a soma `s` dos números.
type Afirmacao = fn(&BTreeSet<i64>, i64) -> bool;
type ItemFinal = (&'static str, Afirmacao, Option<&'static str>);

const FINAL_DE_1_A_8: [ItemFinal; 5] = [
    (
        "Pode ser par ou ímpar",
        |f, _| f.iter().any(|x| x % 2 == 0) && f.iter().any(|x| x % 2 == 1),
        Some("e-testa-um-caso"),
    ),
    (
        "Sempre 36",
        |f, s| f.iter().all(|x| *x == s),
        Some("e-confunde-soma-com-diferenca"),
    ),
    ("Sempre par", |f, _| f.iter().all(e_par), None),
    ("Sempre ímpar", |f, _| f.iter().all(|x| x % 2 == 1), None),
    ("Sempre 0", |f, _| f.iter().all(|x| *x == 0), None),
];
const FINAL_DE_1_A_6: [ItemFinal; 5] = [
    ("Sempre par", |f, _| f.iter().all(e_par), None),
    (
        "Pode ser par ou ímpar",
        |f, _| f.iter().any(|x| x % 2 == 0) && f.iter().any(|x| x % 2 == 1),
        Some("e-testa-um-caso"),
    ),
    ("Sempre ímpar", |f, _| f.iter().all(|x| x % 2 == 1), None),
    (
        "Sempre 21",
        |f, s| f.iter().all(|x| *x == s),
        Some("e-confunde-soma-com-diferenca"),
    ),
    ("Sempre 1", |f, _| f.iter().all(|x| *x == 1), None),
];
/// `sv-1-a-9`: "o último número pode ser 8?".
const FINAL_DE_1_A_9: [ItemFinal; 5] = [
    (
        "Sim, se começar pelo 9",
        |f, _| f.contains(&8),
        Some("e-testa-um-caso"),
    ),
    (
        "Não: ele é sempre 45",
        |f, s| !f.contains(&8) && f.iter().all(|x| *x == s),
        Some("e-confunde-soma-com-diferenca"),
    ),
    (
        "Não: ele é sempre ímpar",
        |f, _| !f.contains(&8) && f.iter().all(|x| x % 2 == 1),
        None,
    ),
    ("Sim", |f, _| f.contains(&8), None),
    (
        "Não: ele é sempre 0",
        |f, _| !f.contains(&8) && f.iter().all(|x| *x == 0),
        None,
    ),
];

/// Uma alternativa de `v-regra`: afirmação sobre a queda da soma, dados `P`, `Q` e a queda, na troca de P e Q por P − Q.
type AfirmacaoQueda = fn(i64, i64, i64) -> bool;

/// `v-regra`, na ordem do JSON, com o erro de cada uma; a afirmação vale se for verdadeira para todos os pares.
const REGRA_DA_DIFERENCA: [(&str, AfirmacaoQueda, Option<&str>); 5] = [
    (
        "Fica igual",
        |_, _, queda| queda == 0,
        Some("e-confunde-soma-com-diferenca"),
    ),
    ("Diminui P − Q", |p, q, queda| queda == p - q, None),
    ("Diminui 2 × Q", |_, q, queda| queda == 2 * q, None),
    ("Diminui P + Q", |p, q, queda| queda == p + q, None),
    ("Pode aumentar", |_, _, queda| queda < 0, None),
];

/// As alternativas sobre o que se apagou ou o que fica de fora: (texto, conjunto de números que ela diz, erro).
type ItemConjunto = (&'static str, &'static [i64], Option<&'static str>);

/// `v-qual-apagou` (1 a 7, sobrou 2).
const QUAL_APAGOU: [ItemConjunto; 5] = [
    (
        "Qualquer um",
        &[1, 2, 3, 4, 5, 6, 7],
        Some("e-testa-um-caso"),
    ),
    ("O 1, o 3, o 5 ou o 7", &[1, 3, 5, 7], None),
    ("Só o 7", &[7], None),
    ("Nenhum: é impossível", &[], None),
    ("O 2, o 4 ou o 6", &[2, 4, 6], None),
];
/// `p-pesos` (1 a 7, um fica de fora).
const PESOS: [ItemConjunto; 5] = [
    ("Só o de 4 quilos", &[4], Some("e-testa-um-caso")),
    (
        "O de 1, o de 3, o de 5 ou o de 7 quilos",
        &[1, 3, 5, 7],
        None,
    ),
    ("O de 2, o de 4 ou o de 6 quilos", &[2, 4, 6], None),
    ("Só o de 7 quilos", &[7], None),
    ("Qualquer um", &[1, 2, 3, 4, 5, 6, 7], None),
];

/// Uma alternativa de `p-trocas` para o teste: (texto, a ordem que ela diz ou `None`, erro).
type ItemOrdem = (
    &'static str,
    Option<Vec<&'static str>>,
    Option<&'static str>,
);

const MOEDAS_TRES: [&str; 5] = ["3", "4", "5", "10", "Nenhum: é impossível"];
const MOEDAS_NOVE: [&str; 5] = [
    "1",
    "2",
    "3",
    "5",
    "Nenhum: o número de coroas fica sempre par",
];
const MOEDAS_SEIS: [&str; 5] = [
    "Sim, com 3 jogadas",
    "Sim, com 2 jogadas",
    "Não: o número de coroas é sempre par",
    "Sim, com 1 jogada",
    "Sim, com 4 jogadas",
];
const ORDENS: [&str; 5] = [
    "Rui, Sol, Téo",
    "Sol, Téo, Rui",
    "Téo, Rui, Sol",
    "Sol, Rui, Téo",
    "Nenhuma: é impossível",
];

const PEDACOS: [i64; 5] = [51, 75, 99, 100, 2025];

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// Múltipla escolha sobre o número que sobra na lousa de 1 a `ate`.
    Final {
        ate: i64,
        itens: &'static [ItemFinal],
    },
    /// Qual destes números pode sobrar na lousa de 1 a `ate`.
    PodeSobrar { ate: i64, valores: [i64; 5] },
    /// Moedas: `moedas`, `coroas` de partida, `vira` por jogada, `alvo` de coroas e as alternativas (textos).
    Moedas {
        moedas: usize,
        coroas: usize,
        vira: usize,
        alvo: usize,
        alternativas: &'static [&'static str],
    },
    /// `v-qual-apagou`: os números de 1 a `ate`, um apagado antes de começar, e no fim sobrou `sobrou`.
    Apagou { ate: i64, sobrou: i64 },
    /// `v-regra`: o que a troca faz com a soma.
    Regra,
    /// `p-pesos`.
    Pesos { n: i64 },
    /// `p-pedacos`.
    Pedacos,
    /// `p-trocas`: ordens depois de `k` trocas.
    Trocas { k: usize },
}
use Especifico::{Apagou, Final, Moedas, Pedacos, Pesos, PodeSobrar, Regra, Trocas};

/// `s-pares-no-maximo`: `QUANTIDADE` inteiros positivos que somam `TOTAL`.
const QUANTIDADE: usize = 5;
const TOTAL: i64 = 31;

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão.
        (
            "r-soma-1-a-10",
            vec!["1 a 10"],
            Conta {
                valor: de_1_a(10).iter().sum(),
                metodo: 10 / 2 * (10 + 1),
            },
        ),
        (
            "r-7-mais-3",
            vec!["7 + 3"],
            Conta {
                valor: (0..3).fold(7, |s, _| s + 1),
                metodo: 7 + 3,
            },
        ),
        (
            "r-7-menos-3",
            vec!["7 − 3"],
            Conta {
                valor: (0..3).fold(7, |s, _| s - 1),
                metodo: 7 - 3,
            },
        ),
        // Exploração: os números de 1 a 8.
        (
            "ex-soma-1-a-8",
            vec!["1 a 8"],
            Num {
                valor: de_1_a(8).iter().sum(),
                metodo: 8 / 2 * (8 + 1),
                erros: vec![],
            },
        ),
        (
            "ex-impares-depois",
            vec!["1 a 8", "3", "5"],
            Num {
                valor: impares(&apagando(8, 3, 5)),
                // Saem 2 ímpares e entra a diferença de dois ímpares, que não é ímpar.
                metodo: impares(&de_1_a(8)) - 2 + impares(&[(5 - 3_i64).abs()]),
                // Trata a diferença de dois ímpares como ímpar: entra mais um ímpar.
                erros: vec![("e-impar-menos-impar", impares(&de_1_a(8)) - 2 + 1)],
            },
        ),
        (
            "ex-paridade-final",
            vec![],
            Proprio(Final {
                ate: 8,
                itens: &FINAL_DE_1_A_8,
            }),
        ),
        (
            "ex-pode-sobrar",
            vec![],
            Proprio(PodeSobrar {
                ate: 8,
                valores: [1, 3, 0, 7, 36],
            }),
        ),
        // Variação.
        (
            "v-1-a-6",
            vec![],
            Proprio(Final {
                ate: 6,
                itens: &FINAL_DE_1_A_6,
            }),
        ),
        (
            "v-tres-moedas",
            vec![],
            Proprio(Moedas {
                moedas: 10,
                coroas: 0,
                vira: 3,
                alvo: 10,
                alternativas: &MOEDAS_TRES,
            }),
        ),
        (
            "v-nove-moedas",
            vec![],
            Proprio(Moedas {
                moedas: 9,
                coroas: 4,
                vira: 2,
                alvo: 9,
                alternativas: &MOEDAS_NOVE,
            }),
        ),
        (
            "v-maior-final",
            vec!["1 a 6"],
            Num {
                valor: *finais(&de_1_a(6)).iter().max().expect("há final"),
                // O último é ímpar (a soma é ímpar) e não passa do maior número da lousa.
                metodo: (1..=6).rev().find(|x| x % 2 == 1).expect("existe"),
                erros: vec![("e-confunde-soma-com-diferenca", de_1_a(6).iter().sum())],
            },
        ),
        (
            "v-qual-apagou",
            vec![],
            Proprio(Apagou { ate: 7, sobrou: 2 }),
        ),
        ("v-regra", vec!["P", "Q"], Proprio(Regra)),
        // Síntese.
        (
            "sv-1-a-9",
            vec![],
            Proprio(Final {
                ate: 9,
                itens: &FINAL_DE_1_A_9,
            }),
        ),
        // Saída.
        (
            "s-1-a-5",
            vec![],
            Proprio(PodeSobrar {
                ate: 5,
                valores: [0, 2, 3, 4, 15],
            }),
        ),
        (
            "s-seis-moedas",
            vec![],
            Proprio(Moedas {
                moedas: 6,
                coroas: 0,
                vira: 2,
                alvo: 3,
                alternativas: &MOEDAS_SEIS,
            }),
        ),
        (
            "s-pares-no-maximo",
            vec![],
            Num {
                valor: maximo_de_pares(TOTAL, QUANTIDADE),
                // A soma é ímpar: precisa de uma quantidade ímpar de ímpares entre os números.
                metodo: (0..=QUANTIDADE as i64)
                    .rev()
                    .find(|pares| (QUANTIDADE as i64 - pares) % 2 == TOTAL % 2)
                    .expect("existe"),
                // Ignora a paridade e põe todos pares.
                erros: vec![("e-ignora-a-paridade", QUANTIDADE as i64)],
            },
        ),
        // Prática.
        ("p-pesos", vec![], Proprio(Pesos { n: 7 })),
        ("p-pedacos", vec![], Proprio(Pedacos)),
        ("p-trocas", vec![], Proprio(Trocas { k: 7 })),
    ]
}

/// Dado o texto de uma alternativa de moedas: `Some(k)` se diz "k jogadas", `None` se diz que não dá.
fn jogadas_do_texto(texto: &str) -> Option<usize> {
    if texto.starts_with("Nenhum") || texto.starts_with("Não") {
        None
    } else {
        Some(numeros_do_texto(texto)[0] as usize)
    }
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Final { itens, .. } => erros_da_tabela(itens),
        PodeSobrar { ate, valores } => {
            let lousa = de_1_a(*ate);
            let (possiveis, soma) = (finais(&lousa), lousa.iter().sum());
            erros_das_alternativas(&com_erros(valores, |v| erro_do_final(&possiveis, soma, v)))
        }
        Moedas {
            moedas,
            coroas,
            vira,
            alvo,
            alternativas,
        } => {
            let alcancavel = jogadas(*moedas, *coroas, *vira).contains_key(alvo);
            alternativas
                .iter()
                .filter_map(|t| {
                    let erro = erro_das_moedas(jogadas_do_texto(t), alvo - coroas, alcancavel)?;
                    Some((erro.to_string(), numero_do_texto(t)))
                })
                .collect()
        }
        Apagou { .. } => erros_da_tabela(&QUAL_APAGOU),
        Regra => erros_da_tabela(&REGRA_DA_DIFERENCA),
        Pesos { .. } => erros_da_tabela(&PESOS),
        Pedacos => vec![],
        Trocas { k } => {
            let possivel = !trocas(*k).is_empty();
            erros_sem_valor(
                ORDENS
                    .iter()
                    .filter(|t| t.starts_with("Nenhuma") && possivel)
                    .map(|_| "e-testa-um-caso"),
            )
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Final { ate, itens } => {
            confere_enunciado(p, &[&format!("1 a {ate}")]);
            let lousa = de_1_a(*ate);
            let (possiveis, soma) = (finais(&lousa), lousa.iter().sum::<i64>());
            confere_formulas(p, itens, |afirma| afirma(&possiveis, soma));
        }
        PodeSobrar { ate, valores } => {
            confere_enunciado(p, &[&format!("1 a {ate}")]);
            let lousa = de_1_a(*ate);
            let (possiveis, soma) = (finais(&lousa), lousa.iter().sum::<i64>());
            let alternativas = com_erros(valores, |v| erro_do_final(&possiveis, soma, v));
            confere_alternativas_por(p, &alternativas, |v| possiveis.contains(v));
        }
        Moedas {
            moedas,
            coroas,
            vira,
            alvo,
            alternativas,
        } => {
            confere_enunciado(p, &[&format!("exatamente {vira} moedas")]);
            let menor = jogadas(*moedas, *coroas, *vira);
            let alcancavel = menor.contains_key(alvo);
            let itens: Vec<(&str, Option<usize>, Option<&str>)> = alternativas
                .iter()
                .map(|t| {
                    let dado = jogadas_do_texto(t);
                    (*t, dado, erro_das_moedas(dado, alvo - coroas, alcancavel))
                })
                .collect();
            // "k jogadas" vale se k é o menor número de jogadas até o alvo; "não dá" vale se o alvo não é alcançável.
            confere_formulas(p, &itens, |dado| match dado {
                Some(k) => menor.get(alvo) == Some(k),
                None => !alcancavel,
            });
            if alcancavel {
                confere_gabarito(p, Some(inteiro(menor[alvo] as i64)));
            } else {
                // O alvo tem a paridade errada: nenhuma jogada muda as coroas por um número ímpar.
                assert!(menor.keys().all(|c| c % 2 == coroas % 2));
                assert_ne!(alvo % 2, coroas % 2);
            }
        }
        Apagou { ate, sobrou } => {
            confere_enunciado(p, &[&format!("1 a {ate}"), &sobrou.to_string()]);
            // O que pode ter sido apagado: os x tais que, sem o x, o número que sobra pode ser `sobrou`.
            let possiveis: BTreeSet<i64> = de_1_a(*ate)
                .into_iter()
                .filter(|x| {
                    let resto: Vec<i64> = de_1_a(*ate).into_iter().filter(|y| y != x).collect();
                    finais(&resto).contains(sobrou)
                })
                .collect();
            confere_formulas(p, &QUAL_APAGOU, |dado| {
                possiveis == dado.iter().copied().collect()
            });
        }
        Regra => {
            // A queda da soma na troca de P e Q (P ≥ Q) por P − Q, para todos os pares de 0 a 40: a soma antes menos a soma
            // depois, jogando na lousa de verdade.
            let quedas: Vec<(i64, i64, i64)> = (0..=40)
                .flat_map(|q| (q..=40).map(move |p| (p, q)))
                .map(|(p, q)| {
                    let depois = simula(&[p, q], &[(p, q)]);
                    (p, q, (p + q) - depois.iter().sum::<i64>())
                })
                .collect();
            confere_formulas(p, &REGRA_DA_DIFERENCA, |afirma| {
                quedas.iter().all(|(p, q, queda)| afirma(*p, *q, *queda))
            });
        }
        Pesos { n } => {
            let de_fora = pesos_de_fora(*n);
            confere_formulas(p, &PESOS, |dado| de_fora == dado.iter().copied().collect());
        }
        Pedacos => {
            // Começa com 4; rasgar em 3 soma 2 e rasgar em 7 soma 6.
            let totais = totais_alcancaveis(4, &[3 - 1, 7 - 1], 3000);
            let alternativas = com_erros(&PEDACOS, |_| None);
            confere_alternativas_por(p, &alternativas, |v| totais.contains(v));
            assert!(totais.iter().all(|t| t % 2 == 0), "o total é sempre par");
        }
        Trocas { k } => {
            let depois = trocas(*k);
            let itens: Vec<ItemOrdem> = ORDENS
                .iter()
                .map(|t| {
                    let ordem =
                        (!t.starts_with("Nenhuma")).then(|| t.split(", ").collect::<Vec<_>>());
                    let erro = (ordem.is_none() && !depois.is_empty()).then_some("e-testa-um-caso");
                    (*t, ordem, erro)
                })
                .collect();
            confere_formulas(p, &itens, |ordem| match ordem {
                Some(o) => depois.contains(o),
                None => depois.is_empty(),
            });
            // Cada troca inverte a paridade: com 7 trocas só aparecem as ordens de 1 (ou 3) troca.
            assert_eq!(depois, trocas(1));
        }
    });
}

/// `s-pares-no-maximo`: o enunciado e a explicação citam os dados, e o exemplo com o máximo de pares sai dos dados.
#[test]
fn pares_no_maximo_nos_dados() {
    let valida = aula_do_curso(ID);
    let p = perguntas_por_id(valida.aula())["s-pares-no-maximo"];
    let maximo = maximo_de_pares(TOTAL, QUANTIDADE);
    confere_enunciado(p, &[&format!("{TOTAL}")]);
    // O exemplo: `maximo` pares (2, 4, 6, ...) e o ímpar que completa a soma.
    let mut exemplo: Vec<i64> = (1..=maximo).map(|i| 2 * i).collect();
    exemplo.push(TOTAL - exemplo.iter().sum::<i64>());
    assert_eq!(exemplo.len(), QUANTIDADE);
    assert_eq!(exemplo.iter().sum::<i64>(), TOTAL);
    assert_eq!(
        exemplo.iter().filter(|x| **x % 2 == 0).count() as i64,
        maximo
    );
    assert!(exemplo.iter().all(|x| *x > 0));
    let escrito = unidos(&exemplo, " + ");
    for trecho in [
        format!("Com {maximo} pares dá: {escrito} = {TOTAL}"),
        format!("O máximo é {maximo}"),
        format!("e {TOTAL} é ímpar"),
    ] {
        confere_explicacao_da(p, &trecho);
    }
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 22);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: de 1 a 10.
    let lousa = de_1_a(10);
    let soma: i64 = lousa.iter().sum();
    let possiveis = finais(&lousa);
    assert!(
        soma % 2 == 1 && possiveis.iter().all(|x| x % 2 == 1),
        "a soma e o último são ímpares"
    );
    assert!(!possiveis.contains(&4) && possiveis.contains(&1));
    // Casos pequenos: 1, 2 e 3.
    let pequena = de_1_a(3);
    let soma_pequena: i64 = pequena.iter().sum();
    let da_pequena: Vec<i64> = finais(&pequena).into_iter().collect();
    assert!(da_pequena.iter().all(e_par));
    // Um jeito de jogar: cinco pares dão cinco números 1; depois 1, 1 → 0 duas vezes; 0, 0 → 0; 0, 1 → 1.
    let cinco: Vec<(i64, i64)> = vec![(10, 9), (8, 7), (6, 5), (4, 3), (2, 1)];
    let depois_dos_cinco = simula(&lousa, &cinco);
    assert_eq!(depois_dos_cinco.iter().filter(|x| **x == 1).count(), 5);
    let resto = [(1, 1), (1, 1), (0, 0), (1, 0)];
    let jogo: Vec<(i64, i64)> = cinco.iter().chain(&resto).copied().collect();
    assert_eq!(simula(&lousa, &jogo), [1], "o jogo do quadro termina em 1");
    let pares_do_jogo: Vec<String> = cinco.iter().map(|(a, b)| format!("({a}, {b})")).collect();
    // A soma não muda de paridade: com 7 e 3 (e para todo par), a soma e a diferença têm a mesma paridade.
    let (a, b) = (7, 3);
    assert!((0..=40).all(|x| (0..=x).all(|y| (x + y) % 2 == (x - y) % 2)));
    // Trocar dois pela diferença tira da soma o dobro do menor.
    assert!((0..=40).all(|x| (0..=x).all(|y| (x + y) - (x - y) == 2 * y)));
    // Contar os ímpares: começa com 5; sai 2, ou nenhum, a cada jogada.
    let impares: Vec<i64> = lousa.iter().copied().filter(|x| x % 2 == 1).collect();
    let variacoes: BTreeSet<i64> = (0..=40)
        .flat_map(|x: i64| (0..=x).map(move |y| (x, y)))
        .map(|(x, y)| i64::from((x - y) % 2 == 1) - i64::from(x % 2 == 1) - i64::from(y % 2 == 1))
        .collect();
    assert!(
        variacoes.iter().all(|v| v % 2 == 0),
        "a quantidade de ímpares muda 0 ou 2"
    );
    // O segundo exemplo: 7 moedas, vira 2.
    let (moedas, vira) = (7, 2);
    let alcancaveis = jogadas(moedas, 0, vira);
    assert!(alcancaveis.keys().all(|c| c % 2 == 0) && !alcancaveis.contains_key(&moedas));
    let mudancas: BTreeSet<i64> = (0..=vira as i64)
        .map(|j| (vira as i64 - j) - j)
        .map(i64::abs)
        .collect();
    assert_eq!(mudancas, BTreeSet::from([0, 2]));

    confere_falas(
        &falas,
        &[
            format!(
                "a soma é {soma_pequena}, e o que sobra é sempre par: {}",
                lista(&da_pequena, "ou")
            ),
            format!("{} dão cinco números 1", juntar(&pares_do_jogo, "e")),
            format!(
                "a soma é {a} + {b} = {} e a diferença é {a} − {b} = {}",
                a + b,
                a - b
            ),
            format!("A soma começa em {soma}"),
            format!(
                "Começa com {} ímpares: {}",
                impares.len(),
                lista(&impares, "e")
            ),
            format!("{moedas} moedas, todas com cara"),
            format!("exatamente {vira} moedas"),
            format!("seriam {moedas} coroas"),
            format!("Com {}", lista(&pequena, "e")),
        ],
    );
    // A revisão traz as peças: a soma de 1 a 10, 7 + 3 e 7 − 3.
    confere_pecas_da_revisao(aula, &format!("Guarde {soma}, {} e {}", a + b, a - b));

    confere_quadro(
        aula,
        "q-ancora-1",
        "1 a 10: troca dois pela diferença; sobra 4?",
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("soma {soma}, ímpar → o último é ímpar → não"),
    );
    confere_quadro(
        aula,
        "q-um-jeito",
        &format!(
            "{} → cinco 1 → sobra {}",
            virgulas(&pares_do_jogo),
            simula(&lousa, &jogo)[0]
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{moedas} moedas, vira {vira}: coroas mudam {} → sempre par → {moedas} coroas: não",
            lista(&mudancas.iter().copied().collect::<Vec<_>>(), "ou")
        ),
    );
    confere_quadro(
        aula,
        "q-casos",
        &format!("1, 2, 3: soma {soma_pequena} → sobra par"),
    );
    confere_quadro(
        aula,
        "q-soma",
        &format!(
            "{a} + {b} = {} e {a} − {b} = {}: mesma paridade",
            a + b,
            a - b
        ),
    );
    confere_quadro(
        aula,
        "q-impares",
        &format!(
            "ímpares: mudam 0 ou 2; começam {} → ficam ímpares",
            impares.len()
        ),
    );
    confere_quadro(
        aula,
        "q-pode-sobrar",
        "pode sobrar: ímpar, como o 1; um par, nunca",
    );
    // Variações: virar 3 muda a paridade das coroas a cada jogada; 4 coroas e vira 2 não chega a 9.
    let tres = jogadas(10, 0, 3);
    let muda: BTreeSet<i64> = (0..=3_i64).map(|j| (3 - j) - j).collect();
    assert!(
        muda.iter().all(|m| m % 2 != 0),
        "virar 3 muda as coroas por um número ímpar"
    );
    confere_quadro(
        aula,
        "q-var-tres",
        &format!(
            "vira 3: a paridade muda a cada jogada → {} jogadas",
            tres[&10]
        ),
    );
    let nove = jogadas(9, 4, 2);
    assert!(!nove.contains_key(&9));
    confere_quadro(
        aula,
        "q-var-nove",
        "4 coroas, vira 2: sempre par → 9 coroas: não",
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "procure o que não muda: a paridade da soma, ou de quantas moedas têm coroa",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "se o fim pedido tem a outra paridade, é impossível; se tem a mesma, mostre um jeito",
    );
}

/// As jogadas que as explicações citam levam, de fato, ao número dito.
#[test]
fn jogos_das_explicacoes() {
    let valida = aula_do_curso(ID);
    let perguntas = perguntas_por_id(valida.aula());
    // `ex-pode-sobrar`: quatro pares dão quatro 1, e quatro 1 levam a 0.
    let quatro = [(8, 7), (6, 5), (4, 3), (2, 1)];
    assert_eq!(simula(&de_1_a(8), &quatro), [1, 1, 1, 1]);
    assert_eq!(
        simula(
            &de_1_a(8),
            &[quatro.as_slice(), &[(1, 1), (1, 1), (0, 0)]].concat()
        ),
        [0]
    );
    let escrito: Vec<String> = quatro.iter().map(|(a, b)| format!("({a}, {b})")).collect();
    confere_explicacao_da(perguntas["ex-pode-sobrar"], juntar(&escrito, "e"));
    // `v-maior-final`: o jogo que chega a 5.
    let ate_cinco = [(2, 1), (3, 1), (5, 2), (4, 3), (6, 1)];
    assert_eq!(simula(&de_1_a(6), &ate_cinco), [5]);
    let dadas: Vec<String> = ate_cinco
        .iter()
        .map(|(a, b)| format!("({a}, {b}) dá {}", a - b))
        .collect();
    confere_explicacao_da(perguntas["v-maior-final"], juntar(&dadas, "e"));
    // `s-1-a-5`: o jogo que sobra 3.
    let ate_tres = [(5, 2), (4, 1), (3, 3), (3, 0)];
    assert_eq!(simula(&de_1_a(5), &ate_tres), [3]);
    let dadas: Vec<String> = ate_tres
        .iter()
        .map(|(a, b)| format!("({a}, {b}) dá {}", a - b))
        .collect();
    confere_explicacao_da(perguntas["s-1-a-5"], juntar(&dadas, "e"));
    // `v-tres-moedas`: simula as jogadas. Dez moedas, todas com cara, 3 viradas por jogada: quatro jogadas levam a 10
    // coroas, e em três jogadas no máximo 9.
    let mut moedas = vec![false; 10];
    let jogadas_da_explicacao: [[usize; 3]; 4] = [[0, 1, 2], [3, 4, 5], [6, 7, 0], [0, 8, 9]];
    let mut ganhos = Vec::new();
    for virar in &jogadas_da_explicacao {
        let antes = moedas.iter().filter(|c| **c).count() as i64;
        let depois = vira(&mut moedas, virar) as i64;
        ganhos.push(depois - antes);
    }
    assert!(
        moedas.iter().all(|c| *c),
        "as quatro jogadas deixam todas com coroa"
    );
    assert_eq!(ganhos, [3, 3, 1, 3]);
    let tres = jogadas(10, 0, 3);
    assert_eq!(tres[&10], jogadas_da_explicacao.len(), "quatro é o menor");
    let em_tres = tres
        .iter()
        .filter(|(_, n)| **n < jogadas_da_explicacao.len())
        .map(|(c, _)| *c)
        .max();
    assert_eq!(em_tres, Some(9));
    let soma_dos_ganhos = format!(
        "{} = {}",
        unidos(&ganhos, " + "),
        ganhos.iter().sum::<i64>()
    );
    let dita = format!(
        "{} jogadas bastam: {soma_dos_ganhos} coroas",
        jogadas_da_explicacao.len()
    );
    confere_explicacao_da(perguntas["v-tres-moedas"], &dita);
    let limite = format!(
        "Em {} jogadas, no máximo {} coroas",
        jogadas_da_explicacao.len() - 1,
        em_tres.expect("há jogadas")
    );
    confere_explicacao_da(perguntas["v-tres-moedas"], &limite);
    // `p-pesos`: a soma de 1 a 7.
    confere_explicacao_da(
        perguntas["p-pesos"],
        format!("a soma {}", de_1_a(7).iter().sum::<i64>()),
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-1-a-6",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tres-moedas",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-nove-moedas",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-maior-final",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-qual-apagou",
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
            ("p-pesos", "ref-canguru-2023-e-q10"),
            ("p-pedacos", "ref-obmep-2024-n1-f2-q2"),
            ("p-trocas", "ref-opm-2023-q3"),
        ],
        5,
    );
}
