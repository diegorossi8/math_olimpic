//! `aulas/listagem-organizada.json`: contar listando em ordem (fixar a centena, variar o resto), pelos formatos dos
//! algarismos e conferindo pelas bordas. O gabarito sai de busca direta (`tres_algarismos` testa de 100 a 999,
//! `somas_sem_ordem` testa cada trio) e do método da aula (somar as listas por centena, listar por menor parcela). A regra
//! de origem de cada erro está escrita à parte (`com_zero_na_frente`, `somas_com_ordem`...).

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::confere_nenhum;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "listagem-organizada";

/// Os números de três algarismos (de 100 a 999) com soma dos algarismos `s`, por busca.
fn tres_algarismos(s: i64) -> Vec<i64> {
    (100..=999)
        .filter(|n| soma_dos_algarismos(*n) == s)
        .collect()
}

/// A regra do erro `e-zero-na-frente`: as três casas valem de 0 a 9, e o primeiro algarismo pode ser 0 (000 a 999).
fn com_zero_na_frente(s: i64) -> Vec<i64> {
    (0..=999).filter(|n| soma_dos_algarismos(*n) == s).collect()
}

/// Os números de `tres_algarismos(s)` com a centena `c`.
fn da_centena(s: i64, c: i64) -> Vec<i64> {
    tres_algarismos(s)
        .into_iter()
        .filter(|n| n / 100 == c)
        .collect()
}

/// Quantos pares de algarismos (a, b), o primeiro de `de` a 9, somam `s`.
fn pares(de: i64, s: i64) -> i64 {
    (de..=9)
        .flat_map(|a| (0..=9).map(move |b| (a, b)))
        .filter(|(a, b)| a + b == s)
        .count() as i64
}

/// As somas de três números inteiros positivos com `a ≤ b ≤ c`, por laços (a ordem não importa).
fn somas_sem_ordem(n: i64) -> Vec<(i64, i64, i64)> {
    let mut v = Vec::new();
    for a in 1..=n {
        for b in a..=n {
            for c in b..=n {
                if a + b + c == n {
                    v.push((a, b, c));
                }
            }
        }
    }
    v
}

/// A regra do erro `e-repete-trocando-a-ordem`: todos os trios ordenados de positivos que somam `n`.
fn somas_com_ordem(n: i64) -> Vec<(i64, i64, i64)> {
    let mut v = Vec::new();
    for a in 1..=n {
        for b in 1..=n {
            for c in 1..=n {
                if a + b + c == n {
                    v.push((a, b, c));
                }
            }
        }
    }
    v
}

/// O método da aula para as somas sem ordem: para cada menor parcela `a`, o do meio vai de `a` até a metade do que sobra.
fn por_menor_parcela(n: i64) -> i64 {
    (1..=n / 3).map(|a| (n - a) / 2 - a + 1).sum()
}

/// Um número é "vaivém" (a questão real da OBM): o primeiro algarismo é maior que o segundo, o segundo é menor que o
/// terceiro, e assim por diante.
fn vaivem(n: i64) -> bool {
    let d = algarismos(n);
    d.windows(2).enumerate().all(|(i, par)| {
        if i % 2 == 0 {
            par[0] > par[1]
        } else {
            par[0] < par[1]
        }
    })
}

/// Um número de três algarismos é montanha: o do meio é maior que o da centena e maior que o da unidade.
fn montanha(n: i64) -> bool {
    let d = algarismos(n);
    d.len() == 3 && d[1] > d[0] && d[1] > d[2]
}

/// A escrita de um trio, como a aula fala: `1 + 2 + 9`.
fn soma_escrita((a, b, c): (i64, i64, i64)) -> String {
    format!("{a} + {b} + {c}")
}

/// Os dados de `p-fichas`: o valor da ficha pequena, o da grande e o total a juntar.
const FICHAS: (i64, i64, i64) = (4, 7, 60);

/// Os pares (notas de `grande`, notas de `pequena`) que pagam `total` exatamente.
fn pagamentos(pequena: i64, grande: i64, total: i64) -> Vec<(i64, i64)> {
    (0..=total / pequena)
        .flat_map(|a| (0..=total / grande).map(move |b| (a, b)))
        .filter(|(a, b)| pequena * a + grande * b == total)
        .collect()
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-soma-28`: nenhum número tem soma 28.
    Soma28,
    /// `v-regra`: quantos números de três algarismos têm soma S.
    Regra,
}
use Especifico::{Regra, Soma28};

/// As alternativas de `v-soma-28`, na ordem do JSON.
const SOMA_28: [ItemSemSolucao; 5] = [
    ("1", Some(1), None),
    ("Nenhum: a maior soma é 9 + 9 + 9 = 27", None, None),
    ("3", Some(3), None),
    ("6", Some(6), None),
    ("10", Some(10), None),
];

/// Uma alternativa de `v-regra`: quantos números de três algarismos têm soma S, segundo ela.
type Contagem = fn(i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a conta que a alternativa diz, erro).
const REGRA: [(&str, Contagem, Option<&str>); 5] = [
    ("S × S", |s| s * s, None),
    ("S + 1", |s| s + 1, None),
    ("A soma dos números de 1 até S", |s| (1..=s).sum(), None),
    ("3 × S", |s| 3 * s, None),
    (
        "A soma dos números de 1 até o número seguinte a S",
        |s| (1..=s + 1).sum(),
        Some("e-zero-na-frente"),
    ),
];

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão.
        (
            "r-dois-soma-3",
            vec!["somam 3", "primeiro ser 0"],
            Conta {
                valor: pares(0, 3),
                // O primeiro algarismo vai de 0 a 3 e o segundo é o que falta para 3.
                metodo: (0..=3).filter(|a| (0..=9).contains(&(3 - a))).count() as i64,
            },
        ),
        (
            "r-pares-soma-4",
            vec!["somam 4", "primeiro ser 0"],
            Conta {
                valor: pares(0, 4),
                // O primeiro algarismo vai de 0 a 4 e o segundo é o que falta para 4.
                metodo: (0..=4).filter(|a| (0..=9).contains(&(4 - a))).count() as i64,
            },
        ),
        (
            "r-soma-1-a-5",
            vec!["1 + 2 + 3 + 4 + 5"],
            Conta {
                valor: (1..=5).sum(),
                metodo: 5 * 6 / 2,
            },
        ),
        // Exploração: soma 4.
        (
            "ex-comeca-com-2",
            vec!["soma dos algarismos 4", "começam com 2"],
            Num {
                valor: da_centena(4, 2).len() as i64,
                // O resto soma 4 − 2 = 2: os pares (dezena, unidade).
                metodo: pares(0, 4 - 2),
                // Esquece a ponta da lista (o último número).
                erros: vec![("e-esquece-a-borda", da_centena(4, 2).len() as i64 - 1)],
            },
        ),
        (
            "ex-total",
            vec!["soma dos algarismos 4"],
            Num {
                valor: tres_algarismos(4).len() as i64,
                // O método da aula: somar as listas por centena.
                metodo: (1..=4).map(|c| pares(0, 4 - c)).sum(),
                erros: vec![
                    ("e-zero-na-frente", com_zero_na_frente(4).len() as i64),
                    (
                        "e-esquece-a-borda",
                        tres_algarismos(4).iter().filter(|n| **n != 400).count() as i64,
                    ),
                ],
            },
        ),
        (
            "ex-formato-211",
            vec!["2, 1 e 1"],
            Num {
                valor: tres_algarismos(4)
                    .into_iter()
                    .filter(|n| {
                        let mut d = algarismos(*n);
                        d.sort_unstable();
                        d == [1, 1, 2]
                    })
                    .count() as i64,
                // O método da aula: as ordens dos algarismos, sem contar duas vezes a mesma.
                metodo: permutacoes(&[1, 1, 2])
                    .into_iter()
                    .collect::<BTreeSet<_>>()
                    .len() as i64,
                // Trata os dois 1 como diferentes: todas as ordens de três itens.
                erros: vec![(
                    "e-repete-trocando-a-ordem",
                    permutacoes(&[1, 2, 3]).len() as i64,
                )],
            },
        ),
        (
            "ex-menor",
            vec!["soma dos algarismos 4"],
            Num {
                valor: *tres_algarismos(4).iter().min().expect("existe"),
                // O método da aula: centena 1, e a menor dezena que deixa a unidade possível.
                metodo: (0..=9)
                    .find(|b| (0..=9).contains(&(4 - 1 - b)))
                    .map(|b| 100 + 10 * b + (4 - 1 - b))
                    .expect("existe"),
                // Aceita o 0 na frente: o menor é 004.
                erros: vec![(
                    "e-zero-na-frente",
                    *com_zero_na_frente(4).iter().min().expect("existe"),
                )],
            },
        ),
        // Variação.
        (
            "v-soma-6",
            vec!["soma dos algarismos 6"],
            Num {
                valor: tres_algarismos(6).len() as i64,
                // Por centena: a centena c deixa 6 − c para os outros dois.
                metodo: (1..=6).map(|c| pares(0, 6 - c)).sum(),
                erros: vec![
                    ("e-zero-na-frente", com_zero_na_frente(6).len() as i64),
                    // Para na centena 5, sem o 600.
                    (
                        "e-para-cedo",
                        tres_algarismos(6).iter().filter(|n| **n / 100 <= 5).count() as i64,
                    ),
                ],
            },
        ),
        (
            "v-dez-em-tres",
            vec!["10", "três números", "sem importar a ordem"],
            Num {
                valor: somas_sem_ordem(10).len() as i64,
                metodo: por_menor_parcela(10),
                erros: vec![(
                    "e-repete-trocando-a-ordem",
                    somas_com_ordem(10).len() as i64,
                )],
            },
        ),
        ("v-soma-28", vec!["soma dos algarismos 28"], Proprio(Soma28)),
        (
            "v-soma-27",
            vec!["soma dos algarismos 27"],
            Num {
                valor: tres_algarismos(27).len() as i64,
                // Só um número tem todos os algarismos no máximo (9).
                metodo: (100..=999)
                    .filter(|n| n.to_string().chars().all(|c| c == '9'))
                    .count() as i64,
                erros: vec![],
            },
        ),
        (
            "v-menor-soma-com-10",
            vec!["exatamente 10", "menor soma"],
            Num {
                valor: (1..=27)
                    .find(|s| tres_algarismos(*s).len() == 10)
                    .expect("existe"),
                // O método da aula: 1 + 2 + ... + S = 10.
                metodo: (1..).find(|s| s * (s + 1) / 2 == 10).expect("existe"),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["soma S"], Proprio(Regra)),
        // Síntese.
        (
            "sv-soma-2",
            vec!["soma dos algarismos 2"],
            Num {
                valor: tres_algarismos(2).len() as i64,
                metodo: (1..=2).map(|c| pares(0, 2 - c)).sum(),
                erros: vec![("e-zero-na-frente", com_zero_na_frente(2).len() as i64)],
            },
        ),
        // Saída.
        (
            "s-soma-7",
            vec!["soma dos algarismos 7"],
            Num {
                valor: tres_algarismos(7).len() as i64,
                metodo: (1..=7).sum(),
                erros: vec![("e-zero-na-frente", com_zero_na_frente(7).len() as i64)],
            },
        ),
        (
            "s-nove-em-tres",
            vec!["9", "três números", "sem importar a ordem"],
            Num {
                valor: somas_sem_ordem(9).len() as i64,
                metodo: por_menor_parcela(9),
                erros: vec![("e-repete-trocando-a-ordem", somas_com_ordem(9).len() as i64)],
            },
        ),
        (
            "s-moedas",
            vec!["10", "25", "1 real"],
            Num {
                valor: pagamentos(10, 25, 100).len() as i64,
                // O método da aula: a quantidade de moedas de 25 (a maior), de zero até o máximo, que deixa o resto
                // pago em moedas de 10.
                metodo: (0..=100 / 25).filter(|b| (100 - 25 * b) % 10 == 0).count() as i64,
                // Esquece o caso sem moedas de 25.
                erros: vec![(
                    "e-esquece-a-borda",
                    pagamentos(10, 25, 100)
                        .iter()
                        .filter(|(_, b)| *b > 0)
                        .count() as i64,
                )],
            },
        ),
        // Prática.
        (
            "p-fichas",
            vec!["4 pontos", "7 pontos", "60 pontos"],
            Num {
                valor: pagamentos(FICHAS.0, FICHAS.1, FICHAS.2).len() as i64,
                // O método da aula: a quantidade de fichas de 7 (a maior), de zero até o máximo, que deixa o resto
                // pago em fichas de 4.
                metodo: (0..=FICHAS.2 / FICHAS.1)
                    .filter(|b| (FICHAS.2 - FICHAS.1 * b) % FICHAS.0 == 0)
                    .count() as i64,
                // Esquece o caso sem fichas de 7.
                erros: vec![(
                    "e-esquece-a-borda",
                    pagamentos(FICHAS.0, FICHAS.1, FICHAS.2)
                        .iter()
                        .filter(|(_, b)| *b > 0)
                        .count() as i64,
                )],
            },
        ),
        (
            "p-tres-precos",
            vec!["12", "três brinquedos", "diferentes"],
            Num {
                valor: somas_sem_ordem(12)
                    .into_iter()
                    .filter(|(a, b, c)| a < b && b < c)
                    .count() as i64,
                // O método da aula: listar com o primeiro menor que o segundo, e o segundo menor que o terceiro.
                metodo: (1..=12)
                    .flat_map(|a| ((a + 1)..=12).map(move |b| (a, b)))
                    .filter(|(a, b)| 12 - a - b > *b)
                    .count() as i64,
                // Deixa os preços se repetirem.
                erros: vec![("e-ignora-uma-regra", somas_sem_ordem(12).len() as i64)],
            },
        ),
        (
            "p-montanha",
            vec!["montanha", "200 a 399"],
            Num {
                valor: (200..=399).filter(|n| montanha(*n)).count() as i64,
                // O método da aula: fixar a centena; o algarismo do meio é maior que ela e a unidade tem tantas
                // opções quanto o do meio (0 até o do meio menos 1).
                metodo: (2..=3).map(|c| ((c + 1)..=9).sum::<i64>()).sum(),
                // Para em 299.
                erros: vec![(
                    "e-para-cedo",
                    (200..=299).filter(|n| montanha(*n)).count() as i64,
                )],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Soma28 => erros_dos_itens_sem_solucao(&SOMA_28),
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Soma28 => confere_nenhum(p, &SOMA_28, tres_algarismos(28).len()),
        Regra => {
            // A contagem por centena é a alternativa certa para toda soma S de 1 a 9; as outras falham em alguma.
            confere_formulas(p, &REGRA, |conta| {
                (1..=9).all(|s| conta(s) == tres_algarismos(s).len() as i64)
            });
            // A regra do erro: "mais 1" é a contagem com o 0 na frente.
            for (texto, conta, erro) in REGRA {
                if erro == Some("e-zero-na-frente") {
                    assert!(
                        (1..=9).all(|s| conta(s) == com_zero_na_frente(s).len() as i64),
                        "`{texto}` não é a contagem com o 0 na frente"
                    );
                }
            }
        }
    });
    // As somas com exatamente 10 números são 4 e 24: a pergunta pede a menor.
    let com_dez: Vec<i64> = (1..=27)
        .filter(|s| tres_algarismos(*s).len() == 10)
        .collect();
    assert_eq!(com_dez, [4, 24]);
    // Ninguém tem soma 0 nem 28, e a soma 27 tem um só número.
    assert!(tres_algarismos(0).is_empty());
    assert_eq!(tres_algarismos(27), [999]);
    explicacoes_das_contas(valida.aula());
    // As questões reais, só para conferir a estrutura citada nas observações.
    // OBMEP 2025 F1 Q1: notas de 2 e de 5, 20 reais: 3 jeitos.
    assert_eq!(pagamentos(2, 5, 20).len(), 3);
    // OBM 2023 Q4: de 2000 a 2100 os números vaivém são 45.
    assert_eq!((2000..=2100).filter(|n| vaivem(*n)).count(), 45);
    // Canguru 2024 Q6: três preços diferentes com soma 7 só podem ser 1, 2 e 4.
    assert_eq!(
        somas_sem_ordem(7)
            .into_iter()
            .filter(|(a, b, c)| a < b && b < c)
            .collect::<Vec<_>>(),
        [(1, 2, 4)]
    );
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    // ex-total: as parcelas por centena.
    let por_centena =
        |s: i64| -> Vec<i64> { (1..=s).map(|c| da_centena(s, c).len() as i64).collect() };
    let c4 = por_centena(4);
    confere_explicacao(
        aula,
        "ex-total",
        format!("{} = {}", unidos(&c4, " + "), tres_algarismos(4).len()),
    );
    confere_explicacao(aula, "ex-comeca-com-2", lista(&da_centena(4, 2), "e"));
    // r-dois-soma-3: os pares, na ordem.
    let pares_3: Vec<String> = (0..=3).map(|a| format!("{a} e {}", 3 - a)).collect();
    confere_explicacao(aula, "r-dois-soma-3", unidos(&pares_3, ", "));
    // v-dez-em-tres, s-nove-em-tres: a lista inteira, na ordem.
    for (id, n) in [("v-dez-em-tres", 10), ("s-nove-em-tres", 9)] {
        let escritas: Vec<String> = somas_sem_ordem(n).into_iter().map(soma_escrita).collect();
        confere_explicacao(aula, id, juntar(&escritas, "e"));
    }
    // p-tres-precos: os sete trios.
    let trios: Vec<String> = somas_sem_ordem(12)
        .into_iter()
        .filter(|(a, b, c)| a < b && b < c)
        .map(|(a, b, c)| format!("{a}, {b} e {c}"))
        .collect();
    confere_explicacao(aula, "p-tres-precos", unidos(&trios, "; "));
    // p-montanha: a centena 2 e a centena 3.
    let por_centena_montanha =
        |c: i64| -> i64 { (200..=399).filter(|n| montanha(*n) && n / 100 == c).count() as i64 };
    let (da_2, da_3) = (por_centena_montanha(2), por_centena_montanha(3));
    confere_explicacao(
        aula,
        "p-montanha",
        format!(
            "com a centena 2, o do meio vai de 3 a 9 e a unidade tem tantas opções quanto ele, {da_2} no total; com a 3, o do meio vai de 4 a 9, {da_3}. {da_2} + {da_3} = {}",
            da_2 + da_3
        ),
    );
    // s-moedas: os três jeitos (moedas de 25, moedas de 10), do que usa mais moedas de 25 ao que usa menos.
    let mut jeitos = pagamentos(10, 25, 100);
    jeitos.sort_by_key(|(_, b)| std::cmp::Reverse(*b));
    assert_eq!(jeitos, [(0, 4), (5, 2), (10, 0)]);
    for (a, b) in jeitos {
        let texto = match (a, b) {
            (0, b) => format!("{b} moedas de 25"),
            (a, 0) => format!("{a} moedas de 10"),
            (a, b) => format!("{b} de 25 e {a} de 10"),
        };
        confere_explicacao(aula, "s-moedas", texto);
    }
    // p-fichas: as quantidades de fichas de 7 e o que sobra para as de 4.
    let (pequena, grande, total) = FICHAS;
    let mut fichas = pagamentos(pequena, grande, total);
    fichas.sort_by_key(|(_, b)| *b);
    let de_7: Vec<String> = fichas.iter().map(|(_, b)| b.to_string()).collect();
    let sobras: Vec<String> = fichas
        .iter()
        .map(|(_, b)| (total - grande * b).to_string())
        .collect();
    let de_4: Vec<String> = fichas.iter().map(|(a, _)| a.to_string()).collect();
    confere_explicacao(
        aula,
        "p-fichas",
        format!(
            "com {} fichas de {grande} pontos sobram {} pontos, e as fichas de {pequena} completam com {} fichas",
            juntar(&de_7, "ou"),
            juntar(&sobras, "ou"),
            juntar(&de_4, "ou")
        ),
    );
    // s-soma-7: as parcelas por centena.
    let c7 = por_centena(7);
    confere_explicacao(
        aula,
        "s-soma-7",
        format!("{} = {}", unidos(&c7, " + "), tres_algarismos(7).len()),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 16);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: soma 5. A lista da centena 1 e a contagem por centena.
    let s = 5;
    let lista_centena_1 = lista(&da_centena(s, 1), "e");
    let contagens: Vec<i64> = (1..=s).map(|c| da_centena(s, c).len() as i64).collect();
    let total = tres_algarismos(s).len() as i64;
    assert_eq!(contagens.iter().sum::<i64>(), total);
    // A lista cai de 1 em 1 (é o sinal de que não falta caso).
    assert!(contagens.windows(2).all(|p| p[0] == p[1] + 1));
    let parcelas = unidos(&contagens, " + ");
    // Os formatos: os algarismos em ordem decrescente e os números de cada grupo, também em ordem decrescente.
    let mut formatos: BTreeMap<Vec<i64>, Vec<i64>> = BTreeMap::new();
    for n in tres_algarismos(s) {
        let mut d = algarismos(n);
        d.sort_unstable_by(|a, b| b.cmp(a));
        formatos.entry(d).or_default().push(n);
    }
    let grupos: Vec<(Vec<i64>, Vec<i64>)> = formatos
        .into_iter()
        .rev()
        .map(|(d, mut ns)| {
            ns.sort_unstable_by(|a, b| b.cmp(a));
            (d, ns)
        })
        .collect();
    let tamanhos: Vec<i64> = grupos.iter().map(|(_, ns)| ns.len() as i64).collect();
    assert_eq!(tamanhos, [1, 4, 4, 3, 3]);
    assert_eq!(tamanhos.iter().sum::<i64>(), total);
    let soma_grupos = unidos(&tamanhos, " + ");
    let digitos = |i: usize| lista(&grupos[i].0, "e");
    let numeros = |i: usize| lista(&grupos[i].1, "e");
    // Bordas.
    let menor = *tres_algarismos(s).iter().min().expect("existe");
    let maior = *tres_algarismos(s).iter().max().expect("existe");
    // O zero na frente.
    let com_zero = com_zero_na_frente(s).len();
    assert!(com_zero_na_frente(s).contains(&14) && !tres_algarismos(s).contains(&14));
    // Segundo exemplo: o 12 em três partes.
    let sem_ordem = somas_sem_ordem(12);
    assert!(somas_com_ordem(12).contains(&(1, 2, 9)) && somas_com_ordem(12).contains(&(2, 1, 9)));
    let escritas = |a: i64| -> String {
        let v: Vec<String> = sem_ordem
            .iter()
            .filter(|(p, ..)| *p == a)
            .copied()
            .map(soma_escrita)
            .collect();
        juntar(&v, "e")
    };
    let de_3 = escritas(3);
    let de_4 = escritas(4);
    assert_eq!(sem_ordem.iter().filter(|(p, ..)| *p == 4).count(), 1);

    confere_falas(
        &falas,
        &[
            format!("Com centena 1, os outros dois somam {}", s - 1),
            format!("Saem {lista_centena_1}: cinco números"),
            format!("os outros dois somam {}: são {}", s - 2, contagens[1]),
            format!(
                "Com a centena 3, são {} números. Com a 4, são {}. Com a 5, só o {}",
                contagens[2],
                contagens[3],
                da_centena(s, 5)[0]
            ),
            format!("{parcelas} = {total} números"),
            format!("Podem ser {}: só o {}", digitos(0), numeros(0)),
            format!("Com {} saem {}", digitos(1), numeros(1)),
            format!("Com {} saem outros {} números", digitos(2), tamanhos[2]),
            format!("Com {} saem {}", digitos(3), numeros(3)),
            format!("Com {} saem {}", digitos(4), numeros(4)),
            format!("{soma_grupos} = {total}"),
            format!("O menor número é {menor} e o maior é {maior}"),
            format!("cai de 1 em 1: {}", unidos(&contagens, ", ")),
            format!("014 não tem três algarismos. Se valesse, seriam {com_zero}"),
            format!("Começando com 1: {}", escritas(1)),
            format!("Começando com 2: {}", escritas(2)),
            format!(
                "Com 3: {de_3}. Com 4: só {de_4}. São {} jeitos",
                sem_ordem.len()
            ),
        ],
    );
    // A revisão guarda as peças: 4 (a centena 2: os outros dois somam 3), 5 (a centena 1) e 15 (o total).
    assert_eq!(contagens[1], pares(0, 3));
    assert_eq!(contagens[0], pares(0, 4));
    confere_pecas_da_revisao(
        aula,
        &format!("Guarde {}, {} e {total}", contagens[1], contagens[0]),
    );

    confere_quadro(aula, "q-ancora-1", &format!("três algarismos, soma {s}"));
    confere_quadro(aula, "q-ancora-2", &format!("{total} números"));
    confere_quadro(aula, "q-extremos", &format!("menor {menor}; maior {maior}"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "12 como soma de três números, sem ordem: {} jeitos",
            sem_ordem.len()
        ),
    );
    confere_quadro(
        aula,
        "q-centena",
        &format!("centena 1, 2, 3, 4, 5: {parcelas} = {total}"),
    );
    confere_quadro(
        aula,
        "q-formatos",
        &format!(
            "{} | {} | {} | {} | {}: {soma_grupos} = {total}",
            grupos[0]
                .0
                .iter()
                .map(ToString::to_string)
                .collect::<String>(),
            grupos[1]
                .0
                .iter()
                .map(ToString::to_string)
                .collect::<String>(),
            grupos[2]
                .0
                .iter()
                .map(ToString::to_string)
                .collect::<String>(),
            grupos[3]
                .0
                .iter()
                .map(ToString::to_string)
                .collect::<String>(),
            grupos[4]
                .0
                .iter()
                .map(ToString::to_string)
                .collect::<String>(),
        ),
    );
    confere_quadro(
        aula,
        "q-bordas",
        &format!(
            "a lista por centena cai de 1 em 1: {}",
            unidos(&contagens, ", ")
        ),
    );
    confere_quadro(
        aula,
        "q-zero",
        &format!("sem 0 na frente: 014 não vale (com ele seriam {com_zero})"),
    );
    // Variações.
    let dez = somas_sem_ordem(10);
    confere_quadro(
        aula,
        "q-var-ordem",
        &format!(
            "10 = {} = {} = ... → {} jeitos",
            soma_escrita(dez[0]),
            soma_escrita(dez[1]),
            dez.len()
        ),
    );
    confere_quadro(
        aula,
        "q-var-28",
        &format!(
            "maior soma {} = {} → soma 28: nenhum",
            unidos(&[9, 9, 9], " + "),
            9 * 3
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "fixe o primeiro, varie o resto, em ordem crescente; pare quando a ordem acaba",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "antes de contar: a ordem importa? o zero pode vir na frente? confira pelas bordas",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-soma-6",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dez-em-tres",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-soma-28",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-soma-27",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-menor-soma-com-10",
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
            ("p-fichas", "ref-obmep-2025-n1-q1"),
            ("p-tres-precos", "ref-canguru-2024-e-q6"),
            ("p-montanha", "ref-obm-2023-n1-q4"),
        ],
        5,
    );
}
