//! `aulas/escolhas-em-etapas.json`: o princípio multiplicativo (árvore, tabela e uma casa por etapa). O gabarito sai da
//! enumeração de todas as escolhas (`tuplas`, e `numeros` para os números de algarismos) e do método da aula: o produto
//! das opções de cada etapa. Os erros saem da regra de origem (a soma das opções, a etapa que falta, o caso "nenhum", a
//! repetição e o zero na frente).

use crate::comum::aulas::Caso::{Alts, Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{confere_nenhum, numeros, total};
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "escolhas-em-etapas";

const SOMA: &str = "e-soma-em-vez-de-multiplicar";
const ESQUECE_ETAPA: &str = "e-esquece-uma-etapa";
const ESQUECE_NENHUM: &str = "e-esquece-a-opcao-nenhum";
const REPETE: &str = "e-repete-quando-nao-pode";
const ZERO: &str = "e-zero-na-frente";

/// O produto das opções (o método da aula).
fn produto(opcoes: &[usize]) -> i64 {
    opcoes.iter().map(|o| *o as i64).product()
}

/// A soma das opções (a regra do erro `e-soma-em-vez-de-multiplicar`).
fn soma(opcoes: &[usize]) -> i64 {
    opcoes.iter().map(|o| *o as i64).sum()
}

/// Os dados de `p-predio`: o andar da Lia contando de baixo e de cima, o apartamento contando da esquerda e da direita.
const PREDIO: [i64; 4] = [5, 3, 4, 6];

/// Os dados do problema novo: 5 camisetas, 3 bermudas e 2 bonés.
const LOJA: [usize; 3] = [5, 3, 2];
/// A lanchonete da âncora: 3 pães, 4 recheios e 2 sucos.
const LANCHES: [usize; 3] = [3, 4, 2];
/// A placa de `v-placas`: 2 letras de 26 e 2 algarismos de 0 a 9.
const PLACA: [usize; 4] = [26, 26, 10, 10];
/// O cardápio de `sv-cardapio` (entradas, pratos e sobremesas) e as roupas de `s-roupas` (blusas, calças e tênis).
const CARDAPIO: [usize; 3] = [4, 5, 3];
const ROUPAS: [usize; 3] = [6, 2, 3];
/// `v-quantos-recheios`: 3 tipos de pão, 2 sucos e 42 lanches no total.
const PAES_E_SUCOS: [usize; 2] = [3, 2];
const LANCHES_PEDIDOS: i64 = 42;
/// Os números de `v-sem-repetir`: os algarismos 1, 2, 3 e 4 em 3 casas.
const ALGARISMOS: [i64; 4] = [1, 2, 3, 4];
const CASAS: usize = 3;
/// O código de `p-codigos`: 2 letras entre 5 e 2 algarismos ímpares (os ímpares de 0 a 9).
const LETRAS: usize = 5;

/// As opções de cada casa de um número sem repetir `casas` algarismos de um conjunto com `n`: n, n − 1, n − 2...
fn opcoes_sem_repetir(n: usize, casas: usize) -> Vec<usize> {
    (0..casas).map(|i| n - i).collect()
}

/// As opções de cada casa do código de `p-codigos`.
fn opcoes_do_codigo() -> [usize; 4] {
    [LETRAS, LETRAS, impares_de_0_a_9(), impares_de_0_a_9()]
}

/// Quantos algarismos ímpares há de 0 a 9.
fn impares_de_0_a_9() -> usize {
    (0..=9).filter(|d| d % 2 == 1).count()
}

/// O erro de cada alternativa de `v-placas` a partir da regra de origem: a soma das opções ou uma etapa que falta.
fn erro_da_placa(valor: i64) -> Option<&'static str> {
    let opcoes = PLACA;
    if valor == soma(&opcoes) {
        Some(SOMA)
    } else if (1..opcoes.len()).any(|n| valor == total(&opcoes[..n])) {
        Some(ESQUECE_ETAPA)
    } else {
        None
    }
}

/// O erro de cada alternativa de `v-cinco-e-sete`: repetir o algarismo.
fn erro_cinco_e_sete(valor: i64) -> Option<&'static str> {
    (valor == numeros(&[5, 7], 3, true, false).len() as i64).then_some(REPETE)
}

/// As alternativas de `v-cinco-e-sete`, na ordem do JSON (o `None` é a "Nenhum").
fn cinco_e_sete() -> Vec<ItemSemSolucao> {
    let numero = |v: i64, texto: &'static str| (texto, Some(v), erro_cinco_e_sete(v));
    vec![
        numero(2, "2"),
        numero(4, "4"),
        (
            "Nenhum: com só 2 algarismos não dá para ter 3 diferentes",
            None,
            None,
        ),
        numero(6, "6"),
        numero(8, "8"),
    ]
}

/// Uma alternativa de `v-regra`: quantas escolhas há com P, R e N opções, segundo ela.
type Conta3 = fn(i64, i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, Conta3, Option<&str>); 5] = [
    ("P + R + N", |p, r, n| p + r + n, Some(SOMA)),
    ("P × R", |p, r, _| p * r, Some(ESQUECE_ETAPA)),
    ("P × R × N", |p, r, n| p * r * n, None),
    ("P × R + N", |p, r, n| p * r + n, Some(SOMA)),
    ("P × R × N − 1", |p, r, n| p * r * n - 1, None),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-cinco-e-sete`: nenhum número de três algarismos diferentes só com 5 e 7.
    CincoESete,
    /// `v-regra`: o produto de P, R e N.
    Regra,
}
use Especifico::{CincoESete, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let um_a_quatro = ALGARISMOS;
    vec![
        // Revisão: as peças da exposição.
        (
            "r-3-vezes-4",
            vec!["3 × 4"],
            Conta {
                valor: total(&[3, 4]),
                metodo: 3 * 4,
            },
        ),
        (
            "r-12-vezes-3",
            vec!["12 × 3"],
            Conta {
                valor: total(&[12, 3]),
                metodo: 12 * 3,
            },
        ),
        (
            "r-4-vezes-4-vezes-4",
            vec!["4 × 4 × 4"],
            Conta {
                valor: total(&[4, 4, 4]),
                metodo: 4 * 4 * 4,
            },
        ),
        // Exploração: 5 camisetas, 3 bermudas e 2 bonés.
        (
            "ex-camiseta-e-bermuda",
            vec!["camiseta", "bermuda"],
            Num {
                valor: total(&LOJA[..2]),
                metodo: produto(&LOJA[..2]),
                erros: vec![(SOMA, soma(&LOJA[..2]))],
            },
        ),
        (
            "ex-fixada",
            vec!["uma das camisetas"],
            Num {
                // Com a camiseta 0 escolhida, sobram as outras duas etapas.
                valor: tuplas(&LOJA).iter().filter(|t| t[0] == 0).count() as i64,
                metodo: produto(&LOJA[1..]),
                erros: vec![(SOMA, soma(&LOJA[1..]))],
            },
        ),
        (
            "ex-conjuntos",
            vec!["uma camiseta, uma bermuda e um boné"],
            Num {
                valor: total(&LOJA),
                metodo: produto(&LOJA),
                erros: vec![(SOMA, soma(&LOJA)), (ESQUECE_ETAPA, total(&LOJA[..2]))],
            },
        ),
        (
            "ex-bone-opcional",
            vec!["sem boné"],
            Num {
                // A opção 2 da etapa do boné é "sem boné".
                valor: total(&[LOJA[0], LOJA[1], LOJA[2] + 1]),
                metodo: produto(&LOJA[..2]) * (LOJA[2] as i64 + 1),
                erros: vec![(ESQUECE_NENHUM, total(&LOJA))],
            },
        ),
        // Variação.
        (
            "v-placas",
            vec!["2 letras", "26", "2 algarismos", "0 a 9"],
            Alts {
                valor: total(&PLACA),
                metodo: produto(&PLACA),
                alternativas: [72, 676, 67_600, 6_760, 62_500]
                    .into_iter()
                    .map(|v| (v, erro_da_placa(v)))
                    .collect(),
            },
        ),
        (
            "v-sem-repetir",
            vec!["1, 2, 3 e 4", "sem repetir"],
            Num {
                valor: numeros(&um_a_quatro, CASAS, false, false).len() as i64,
                metodo: produto(&opcoes_sem_repetir(um_a_quatro.len(), CASAS)),
                erros: vec![(
                    REPETE,
                    numeros(&um_a_quatro, CASAS, true, false).len() as i64,
                )],
            },
        ),
        (
            "v-cinco-e-sete",
            vec!["algarismos 5 e 7", "diferentes"],
            Proprio(CincoESete),
        ),
        (
            "v-um-pao",
            vec!["1 tipo de pão", "4 recheios", "2 sucos"],
            Num {
                valor: total(&[1, 4, 2]),
                metodo: produto(&[1, 4, 2]),
                erros: vec![(SOMA, soma(&[1, 4, 2]))],
            },
        ),
        (
            "v-quantos-recheios",
            vec!["3 tipos de pão", "2 sabores de suco", "42 lanches"],
            Num {
                valor: so_um(
                    (1..=20)
                        .filter(|r| {
                            total(&[PAES_E_SUCOS[0], *r as usize, PAES_E_SUCOS[1]])
                                == LANCHES_PEDIDOS
                        })
                        .collect(),
                ),
                // O método da aula: o total dividido pelas outras etapas.
                metodo: LANCHES_PEDIDOS / produto(&PAES_E_SUCOS),
                erros: vec![
                    (SOMA, LANCHES_PEDIDOS - soma(&PAES_E_SUCOS)),
                    (ESQUECE_ETAPA, LANCHES_PEDIDOS / PAES_E_SUCOS[0] as i64),
                ],
            },
        ),
        (
            "v-regra",
            vec!["P opções", "R na segunda", "N na terceira"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-cardapio",
            vec!["4 entradas", "5 pratos", "3 sobremesas"],
            Num {
                valor: total(&CARDAPIO),
                metodo: produto(&CARDAPIO),
                erros: vec![(SOMA, soma(&CARDAPIO))],
            },
        ),
        // Saída.
        (
            "s-roupas",
            vec!["6 blusas", "2 calças", "3 pares de tênis"],
            Num {
                valor: total(&ROUPAS),
                metodo: produto(&ROUPAS),
                erros: vec![(SOMA, soma(&ROUPAS))],
            },
        ),
        (
            "s-pares",
            vec!["dois algarismos", "pares"],
            Num {
                valor: (10..=99)
                    .filter(|n| n / 10 % 2 == 0 && n % 10 % 2 == 0)
                    .count() as i64,
                // O método da aula: uma casa para cada algarismo, a primeira sem o 0.
                metodo: numeros(&[0, 2, 4, 6, 8], 2, true, false).len() as i64,
                erros: vec![(ZERO, numeros(&[0, 2, 4, 6, 8], 2, true, true).len() as i64)],
            },
        ),
        (
            "s-sorvete",
            vec![
                "5 sabores",
                "3 tipos",
                "ou sem cobertura",
                "casquinha ou no copinho",
            ],
            Num {
                // A cobertura tem 3 tipos e mais a opção "sem cobertura".
                valor: total(&[5, 3 + 1, 2]),
                metodo: 5 * (3 + 1) * 2,
                erros: vec![(ESQUECE_NENHUM, total(&[5, 3, 2]))],
            },
        ),
        // Prática.
        (
            "p-predio",
            vec![
                "quinto andar contando de baixo",
                "terceiro contando de cima",
                "quarto apartamento contando da esquerda",
                "sexto contando da direita",
            ],
            Num {
                // Monta o prédio: o andar da Lia é o quinto de baixo e o terceiro de cima, e o apartamento dela é o
                // quarto da esquerda e o sexto da direita; o número de andares e de apartamentos sai da busca.
                valor: total(&[
                    so_um(
                        (PREDIO[0]..=30)
                            .filter(|n| n - PREDIO[0] + 1 == PREDIO[1])
                            .collect(),
                    ) as usize,
                    so_um(
                        (PREDIO[2]..=30)
                            .filter(|n| n - PREDIO[2] + 1 == PREDIO[3])
                            .collect(),
                    ) as usize,
                ]),
                metodo: (PREDIO[0] + PREDIO[1] - 1) * (PREDIO[2] + PREDIO[3] - 1),
                erros: vec![],
            },
        ),
        (
            "p-sanduiche",
            vec![
                "6 itens",
                "alface, tomate, queijo, ovo, milho e cebola",
                "queijo",
                "ovo",
                "pelo menos 3",
            ],
            Num {
                valor: sanduiches(6, &[2], &[3], 3),
                // O método da aula: os 4 itens livres, de todos os jeitos, menos os que deixam menos de 3 no total.
                metodo: total(&[2; 4])
                    - combinacoes(&[0, 1, 2, 3], 0).len() as i64
                    - combinacoes(&[0, 1, 2, 3], 1).len() as i64,
                erros: vec![],
            },
        ),
        (
            "p-codigos",
            vec!["B, C, D, F e G", "2 algarismos", "ímpares"],
            Num {
                valor: tuplas(&[LETRAS, LETRAS, 10, 10])
                    .iter()
                    .filter(|t| t[2] % 2 == 1 && t[3] % 2 == 1)
                    .count() as i64,
                // Os algarismos ímpares são 5: 1, 3, 5, 7 e 9.
                metodo: produto(&opcoes_do_codigo()),
                erros: vec![
                    (SOMA, soma(&opcoes_do_codigo())),
                    (ESQUECE_ETAPA, total(&opcoes_do_codigo()[1..])),
                ],
            },
        ),
    ]
}

/// Quantos sanduíches de `itens` itens (cada um entra ou não) levam sempre os de `obrigatorios`, nunca os de `proibidos`
/// e pelo menos `minimo` itens no total.
fn sanduiches(itens: usize, obrigatorios: &[usize], proibidos: &[usize], minimo: usize) -> i64 {
    tuplas(&vec![2; itens])
        .iter()
        .filter(|t| obrigatorios.iter().all(|i| t[*i] == 1))
        .filter(|t| proibidos.iter().all(|i| t[*i] == 0))
        .filter(|t| t.iter().sum::<usize>() >= minimo)
        .count() as i64
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        CincoESete => erros_dos_itens_sem_solucao(&cinco_e_sete()),
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        CincoESete => {
            let quantas = numeros(&[5, 7], 3, false, false).len();
            confere_nenhum(p, &cinco_e_sete(), quantas);
        }
        Regra => {
            // O produto acerta para todo P, R e N de 1 a 5; as outras falham em algum.
            confere_formulas(p, &REGRA, |conta| {
                (1..=5).all(|a| {
                    (1..=5).all(|b| {
                        (1..=5)
                            .all(|c| conta(a, b, c) == total(&[a as usize, b as usize, c as usize]))
                    })
                })
            });
        }
    });
    explicacoes_das_contas(valida.aula());
    // A alternativa "62.500" de `v-placas` é o alfabeto de 25 letras, sem erro previsto.
    assert_eq!(total(&[25, 25, 10, 10]), 62_500);
    // As questões reais, só para conferir a estrutura citada nas observações.
    // Canguru 2022 Q15: 2 fileiras na frente, 1 atrás, 3 à esquerda e 5 à direita: 36 alunos (4 fileiras de 9).
    assert_eq!(total(&[2 + 1 + 1, 3 + 1 + 5]), 36);
    // OBMEP 2025 F1 Q13: 5 ingredientes, um obrigatório, um proibido e pelo menos 3: 4 sanduíches.
    assert_eq!(sanduiches(5, &[0], &[1], 3), 4);
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    confere_explicacao(
        aula,
        "ex-camiseta-e-bermuda",
        format!("{} × {} = {}", LOJA[0], LOJA[1], total(&LOJA[..2])),
    );
    confere_explicacao(
        aula,
        "ex-fixada",
        format!("{} × {} = {}", LOJA[1], LOJA[2], produto(&LOJA[1..])),
    );
    confere_explicacao(
        aula,
        "ex-conjuntos",
        format!("{} = {}", unidos(&LOJA, " × "), total(&LOJA)),
    );
    confere_explicacao(
        aula,
        "ex-bone-opcional",
        format!(
            "{} × {} × {} = {}",
            LOJA[0],
            LOJA[1],
            LOJA[2] + 1,
            total(&[LOJA[0], LOJA[1], LOJA[2] + 1])
        ),
    );
    confere_explicacao(
        aula,
        "v-placas",
        format!("{} = {}", unidos(&PLACA, " × "), com_milhar(total(&PLACA))),
    );
    let opcoes = opcoes_sem_repetir(ALGARISMOS.len(), CASAS);
    confere_explicacao(
        aula,
        "v-sem-repetir",
        format!(
            "{} = {}",
            unidos(&opcoes, " × "),
            numeros(&ALGARISMOS, CASAS, false, false).len()
        ),
    );
    let combinacoes_de_pao_e_suco = produto(&PAES_E_SUCOS);
    confere_explicacao(
        aula,
        "v-quantos-recheios",
        format!(
            "{} = {combinacoes_de_pao_e_suco} combinações, e {LANCHES_PEDIDOS} ÷ {combinacoes_de_pao_e_suco} = {}",
            unidos(&PAES_E_SUCOS, " × "),
            LANCHES_PEDIDOS / combinacoes_de_pao_e_suco
        ),
    );
    confere_explicacao(
        aula,
        "s-sorvete",
        format!(
            "3 + 1 (sem cobertura) = {} e o recipiente tem 2, e 5 × {} × 2 = {}",
            3 + 1,
            3 + 1,
            total(&[5, 4, 2])
        ),
    );
    // p-sanduiche: todos os jeitos dos 4 livres, o que não tem item algum e os que têm só um.
    let todos = total(&[2; 4]);
    let nenhum = combinacoes(&[0, 1, 2, 3], 0).len();
    let so_um_item = combinacoes(&[0, 1, 2, 3], 1).len();
    confere_explicacao(
        aula,
        "p-sanduiche",
        format!(
            "os outros 4 itens dão {todos} jeitos, e o mínimo pede ao menos 2 deles: {todos} − {nenhum} (nenhum) − {so_um_item} (só um) = {}",
            sanduiches(6, &[2], &[3], 3)
        ),
    );
    // p-predio: o andar e o apartamento da Lia entram nas duas contagens.
    let [
        andar_de_baixo,
        andar_de_cima,
        apto_da_esquerda,
        apto_da_direita,
    ] = PREDIO;
    let andares = andar_de_baixo + andar_de_cima - 1;
    let aptos = apto_da_esquerda + apto_da_direita - 1;
    confere_explicacao(
        aula,
        "p-predio",
        format!(
            "{andar_de_baixo} + {andar_de_cima} − 1 = {andares} andares, de {apto_da_esquerda} + {apto_da_direita} − 1 = {aptos} apartamentos cada, e {andares} × {aptos} = {}",
            total(&[andares as usize, aptos as usize])
        ),
    );
    confere_explicacao(aula, "s-pares", "4 opções (2, 4, 6 ou 8, sem o 0)");
    confere_explicacao(
        aula,
        "p-codigos",
        format!(
            "{} = {}",
            unidos(&opcoes_do_codigo(), " × "),
            produto(&opcoes_do_codigo())
        ),
    );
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

    // Âncora: 3 pães, 4 recheios e 2 sucos.
    let [paes, recheios, sucos] = LANCHES;
    let pontas = total(&[paes, recheios]);
    let lanches = total(&LANCHES);
    assert_eq!(pontas * sucos as i64, lanches);
    let itens = soma(&LANCHES);
    let com_suco_opcional = total(&[paes, recheios, sucos + 1]);
    // O segundo exemplo: números de 1, 2, 3 e 4, podendo repetir.
    let repetindo = numeros(&[1, 2, 3, 4], 3, true, false).len();
    let sem_repetir = numeros(&[1, 2, 3, 4], 3, false, false).len();

    confere_falas(
        &falas,
        &[
            format!("Do pão saem {paes} galhos"),
            format!(
                "De cada pão saem {recheios} galhos de recheio: {pontas} pontas. De cada ponta saem {sucos} de suco: {lanches}"
            ),
            format!(
                "São {paes} × {recheios} = {pontas} casas. Cada casa tem {sucos} sucos possíveis: {pontas} × {sucos} = {lanches}"
            ),
            format!(
                "Multiplico as casas: {} = {lanches} lanches",
                unidos(&LANCHES, " × ")
            ),
            format!(
                "{} = {itens} conta os itens do cardápio",
                unidos(&LANCHES, " + ")
            ),
            format!("A etapa do suco passa a ter {} opções", sucos + 1),
            format!(
                "Então são {paes} × {recheios} × {} = {com_suco_opcional} lanches",
                sucos + 1
            ),
            format!("Cada casa tem 4 opções: 4 × 4 × 4 = {repetindo} números"),
            "Ela tem 5 camisetas, 3 bermudas e 2 bonés".to_string(),
        ],
    );
    assert_eq!(repetindo, 64);
    assert_eq!(sem_repetir, 24);
    // A revisão guarda as peças: 12 (as pontas), 36 (com o suco opcional) e 64 (os números repetindo).
    confere_pecas_da_revisao(
        aula,
        &format!("Guarde {pontas}, {com_suco_opcional} e {repetindo}"),
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{paes} pães, {recheios} recheios, {sucos} sucos: quantos lanches?"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{lanches} lanches"));
    confere_quadro(
        aula,
        "q-opcional",
        &format!(
            "suco opcional: {paes} × {recheios} × {} = {com_suco_opcional}",
            sucos + 1
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("1, 2, 3, 4 podendo repetir: 4 × 4 × 4 = {repetindo}"),
    );
    confere_quadro(
        aula,
        "q-arvore",
        &format!("{paes} galhos → {pontas} pontas → {lanches} pontas"),
    );
    confere_quadro(
        aula,
        "q-tabela",
        &format!(
            "{paes} linhas × {recheios} colunas = {pontas} casas; {pontas} × {sucos} = {lanches}"
        ),
    );
    confere_quadro(
        aula,
        "q-casas",
        &format!(
            "pão, recheio, suco: {} = {lanches}",
            unidos(&LANCHES, " × ")
        ),
    );
    confere_quadro(
        aula,
        "q-soma-errada",
        &format!(
            "{} = {itens} conta os itens do cardápio, e não os lanches",
            unidos(&LANCHES, " + ")
        ),
    );
    confere_quadro(
        aula,
        "q-var-sem-repetir",
        &format!("sem repetir: 4 × 3 × 2 = {sem_repetir}"),
    );
    confere_quadro(aula, "q-var-5-e-7", "3 diferentes só com 5 e 7: nenhum");
    confere_quadro(
        aula,
        "q-sint-1",
        "etapas independentes: multiplique as opções de cada etapa",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "pode ficar de fora = mais uma opção; sem repetir, cada etapa tem uma opção a menos",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-placas",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sem-repetir",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cinco-e-sete",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-um-pao",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantos-recheios",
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
            ("p-predio", "ref-canguru-2022-e-q15"),
            ("p-sanduiche", "ref-obmep-2025-n1-q13"),
            ("p-codigos", "ref-opm-2020-q3"),
        ],
        5,
    );
}
