//! `aulas/casa-dos-pombos.json`: ter certeza no pior caso. O gabarito sai da enumeração de **todas** as retiradas
//! possíveis de uma caixa (`tuplas`, uma casa por cor) e do método da aula: o azar (o maior grupo sem o pedido) mais 1.
//! Os erros saem da regra de origem de cada um: parar no azar, pensar na sorte, ignorar o limite de uma cor, esquecer
//! uma cor. Caixas com "muitas bolas de cada" valem K por cor (com K ou mais numa cor, o pedido de K iguais já vale).

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::i;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "casa-dos-pombos";

const SEM_MAIS_UM: &str = "e-sem-o-mais-um";
const MELHOR_CASO: &str = "e-melhor-caso";
const IGNORA_LIMITE: &str = "e-ignora-o-limite";
const ESQUECE_COR: &str = "e-esquece-uma-cor";

/// O saco da âncora: 6 meias azuis, 5 pretas e 4 brancas.
const SACO: [usize; 3] = [6, 5, 4];
/// A caixa da exploração: vermelhas, verdes, amarelas e azul.
const CAIXA: [usize; 4] = [10, 4, 3, 1];
/// As luvas de `v-luvas`: vermelhas, azuis, pretas, brancas e verdes.
const LUVAS: [usize; 5] = [10, 8, 7, 4, 3];
/// O saco da saída: brancas, cinza e pretas.
const MEIAS: [usize; 3] = [8, 6, 5];
/// O saco de `p-tres-sabores`: morango, uva, limão e menta (em ordem decrescente).
const SABORES: [usize; 4] = [10, 8, 3, 2];

/// Todas as retiradas possíveis de uma caixa: quantas bolas de cada cor saem (de 0 até o que a cor tem).
fn retiradas(caixa: &[usize]) -> Vec<Vec<usize>> {
    tuplas(&caixa.iter().map(|c| c + 1).collect::<Vec<_>>())
}

fn soma(r: &[usize]) -> usize {
    r.iter().sum()
}

fn maior(r: &[usize]) -> usize {
    *r.iter().max().expect("alguma cor")
}

/// O menor `n` tal que **toda** retirada de `n` bolas da caixa passa em `ok`; `None` se nenhum `n` serve.
fn garante(caixa: &[usize], ok: impl Fn(&[usize]) -> bool) -> Option<usize> {
    let todas = retiradas(caixa);
    (0..=soma(caixa)).find(|n| todas.iter().filter(|r| soma(r) == *n).all(|r| ok(r)))
}

/// O azar: a maior retirada (em bolas) que **não** passa em `ok`.
fn azar(caixa: &[usize], ok: impl Fn(&[usize]) -> bool) -> usize {
    retiradas(caixa)
        .iter()
        .filter(|r| !ok(r))
        .map(|r| soma(r))
        .max()
        .expect("alguma retirada falha")
}

/// A sorte: o menor `n` tal que **alguma** retirada de `n` bolas de uma caixa com `cores` cores, sem limite, passa em
/// `ok` (a regra de `e-melhor-caso`). Cada cor tem `n` bolas, o bastante para qualquer retirada de `n`.
fn melhor_caso(cores: usize, ok: impl Fn(&[usize]) -> bool) -> usize {
    (0..)
        .find(|n| {
            tuplas(&vec![n + 1; cores])
                .iter()
                .any(|r| soma(r) == *n && ok(r))
        })
        .expect("algum n")
}

/// A caixa com toda cor elevada a `k` bolas (a regra de `e-ignora-o-limite`: supõe bolas de sobra em toda cor).
fn com_sobra(caixa: &[usize], k: usize) -> Vec<usize> {
    caixa.iter().map(|c| *c.max(&k)).collect()
}

/// A caixa sem a cor `cor` (a regra de `e-esquece-uma-cor`).
fn sem_a_cor(caixa: &[usize], cor: usize) -> Vec<usize> {
    let mut resto = caixa.to_vec();
    resto.remove(cor);
    resto
}

/// As cores `c` (de 1 a 10) para as quais o menor número que dá certeza de duas da mesma cor, com muitas bolas de cada
/// (2 por cor bastam), é `n`: o gabarito de `v-quantas-cores`.
fn cores_que_garantem(n: usize) -> i64 {
    so_um(
        (1..=10)
            .filter(|c| garante(&vec![2; *c], iguais(2)) == Some(n))
            .map(i)
            .collect(),
    )
}

/// O menor número de alunos nos dois grupos de uma turma de `total` com `a` e `b` em cada grupo, contando um a um.
fn minimo_em_ambos(total: usize, a: usize, b: usize) -> usize {
    (0..=a.min(b))
        .find(|k| a + b - k <= total)
        .expect("a turma existe")
}

fn g(caixa: &[usize], ok: impl Fn(&[usize]) -> bool) -> i64 {
    i(garante(caixa, ok).expect("a caixa garante"))
}

fn pelo_menos(cor: usize, k: usize) -> impl Fn(&[usize]) -> bool {
    move |r| r[cor] >= k
}

fn iguais(k: usize) -> impl Fn(&[usize]) -> bool {
    move |r| maior(r) >= k
}

fn todas_as_cores(r: &[usize]) -> bool {
    r.iter().all(|x| *x >= 1)
}

/// O pedido de `p-tres-sabores`: ao menos 3 sabores com 2 balas ou mais (2 de um, 2 de outro e 2 de um terceiro).
fn tres_sabores(r: &[usize]) -> bool {
    r.iter().filter(|x| **x >= 2).count() >= 3
}

/// O grupo 3, 2 e 2 da OBMEP 2017 Q20: o maior tem 3 ou mais e os dois seguintes, 2 ou mais.
fn grupo_3_2_2(r: &[usize]) -> bool {
    let mut ordem = r.to_vec();
    ordem.sort_unstable_by(|a, b| b.cmp(a));
    ordem[0] >= 3 && ordem[1] >= 2 && ordem[2] >= 2
}

/// `v-regra`: a conta da alternativa para K bolas da mesma cor e C cores.
type Conta2 = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, Conta2, Option<&str>); 5] = [
    ("(K − 1) × C", |k, c| (k - 1) * c, Some(SEM_MAIS_UM)),
    ("K × C", |k, c| k * c, None),
    ("(K − 1) × C + 1", |k, c| (k - 1) * c + 1, None),
    ("K + C", |k, c| k + c, None),
    ("K × C + 1", |k, c| k * c + 1, None),
];

/// O saquinho de `p-afirmacao`: balas de coco, leite e café; a Nina tira 9.
const SAQUINHO: [usize; 3] = [6, 4, 2];
const TIRADAS: usize = 9;

/// O menor número de balas da cor `cor` em **toda** retirada de `n` balas da caixa (o que a retirada mais azarada
/// deixa de ter da cor), contando as retiradas uma a uma.
fn minimo_da_cor(caixa: &[usize], n: usize, cor: usize) -> usize {
    retiradas(caixa)
        .iter()
        .filter(|r| soma(r) == n)
        .map(|r| r[cor])
        .min()
        .expect("alguma retirada")
}

/// As alternativas de `v-quatro-vermelhas`, na ordem do JSON: (texto, o número que dizem ou `None` para "Nenhum", erro).
/// Os números das alternativas com erro saem da regra do erro (`erros_quatro_vermelhas`).
fn quatro_vermelhas() -> Vec<(&'static str, Option<i64>, Option<&'static str>)> {
    let [sorte, limite] = erros_quatro_vermelhas();
    vec![
        ("4", Some(sorte), Some(MELHOR_CASO)),
        ("5", Some(5), None),
        ("Nenhum número: só há 3 vermelhas", None, None),
        ("6", Some(6), None),
        ("7", Some(limite), Some(IGNORA_LIMITE)),
    ]
}

/// Os dois erros de `v-quatro-vermelhas`: a sorte (as 2 cores, 4 vermelhas) e o limite ignorado (supõe 4 vermelhas na
/// caixa, como se ela tivesse o que o pedido exige: o azar de 3 azuis e 3 vermelhas, mais 1).
fn erros_quatro_vermelhas() -> [i64; 2] {
    let mut com_quatro = vec![3, 3];
    com_quatro[0] = 4;
    [
        i(melhor_caso(2, pelo_menos(0, 4))),
        g(&com_quatro, pelo_menos(0, 4)),
    ]
}

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-quatro-vermelhas`: a caixa não tem 4 vermelhas.
    QuatroVermelhas,
    /// `v-regra`: (K − 1) × C + 1.
    Regra,
}
use Especifico::{QuatroVermelhas, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let cores = |caixa: &[usize]| i(caixa.len());
    // O método do "tudo menos duas iguais": cada cor entra com no máximo K − 1 bolas, e mais 1.
    let por_cor =
        |caixa: &[usize], k: usize| i(caixa.iter().map(|c| *c.min(&(k - 1))).sum::<usize>() + 1);
    // Quando o pedido é de uma cor: as bolas de todas as outras, mais as K que faltam.
    let outras =
        |caixa: &[usize], cor: usize, k: usize| i(sem_a_cor(caixa, cor).iter().sum::<usize>() + k);
    vec![
        // Revisão: as peças da exposição.
        (
            "r-5-mais-4",
            vec!["5 + 4"],
            Conta {
                valor: i(5 + 4),
                metodo: i((0..5).chain(0..4).count()),
            },
        ),
        (
            "r-9-mais-2",
            vec!["9 + 2"],
            Conta {
                valor: i(9 + 2),
                metodo: i((0..9).chain(0..2).count()),
            },
        ),
        (
            "r-12-mais-1",
            vec!["12 + 1"],
            Conta {
                valor: i(12 + 1),
                metodo: i((0..12).chain(0..1).count()),
            },
        ),
        // Exploração: a caixa de 10, 4, 3 e 1.
        (
            "ex-duas-iguais",
            vec![
                "10 bolas vermelhas",
                "4 verdes",
                "3 amarelas",
                "1 azul",
                "duas da mesma cor",
            ],
            Num {
                valor: g(&CAIXA, iguais(2)),
                metodo: cores(&CAIXA) + 1,
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&CAIXA, iguais(2)))),
                    (MELHOR_CASO, i(melhor_caso(4, iguais(2)))),
                ],
            },
        ),
        (
            "ex-tres-iguais",
            vec![
                "10 bolas vermelhas",
                "4 verdes",
                "3 amarelas",
                "1 azul",
                "três da mesma cor",
            ],
            Num {
                valor: g(&CAIXA, iguais(3)),
                metodo: por_cor(&CAIXA, 3),
                erros: vec![(IGNORA_LIMITE, g(&com_sobra(&CAIXA, 3), iguais(3)))],
            },
        ),
        (
            "ex-duas-verdes",
            vec![
                "10 bolas vermelhas",
                "4 verdes",
                "3 amarelas",
                "1 azul",
                "duas verdes",
            ],
            Num {
                valor: g(&CAIXA, pelo_menos(1, 2)),
                metodo: outras(&CAIXA, 1, 2),
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&CAIXA, pelo_menos(1, 2)))),
                    (MELHOR_CASO, i(melhor_caso(4, pelo_menos(1, 2)))),
                ],
            },
        ),
        (
            "ex-uma-de-cada",
            vec![
                "10 bolas vermelhas",
                "4 verdes",
                "3 amarelas",
                "1 azul",
                "uma bola de cada cor",
            ],
            Num {
                valor: g(&CAIXA, todas_as_cores),
                // O azar deixa de fora a menor cor: todas as outras, e mais 1.
                metodo: i(CAIXA.iter().sum::<usize>() - CAIXA.iter().min().expect("cor") + 1),
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&CAIXA, todas_as_cores))),
                    (ESQUECE_COR, g(&sem_a_cor(&CAIXA, 2), todas_as_cores)),
                    (MELHOR_CASO, i(melhor_caso(4, todas_as_cores))),
                ],
            },
        ),
        // Variação.
        (
            "v-luvas",
            vec![
                "10 luvas vermelhas",
                "8 azuis",
                "7 pretas",
                "4 brancas",
                "3 verdes",
                "duas da mesma cor",
            ],
            Num {
                valor: g(&LUVAS, iguais(2)),
                metodo: cores(&LUVAS) + 1,
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&LUVAS, iguais(2)))),
                    (MELHOR_CASO, i(melhor_caso(5, iguais(2)))),
                ],
            },
        ),
        (
            "v-dias-da-semana",
            vec!["três delas", "mesmo dia da semana"],
            Num {
                // Sete dias, 3 pessoas por dia bastam (decisão 5 do plano).
                valor: g(&[3; 7], iguais(3)),
                metodo: 2 * 7 + 1,
                erros: vec![(SEM_MAIS_UM, i(azar(&[3; 7], iguais(3))))],
            },
        ),
        (
            "v-quatro-vermelhas",
            vec!["3 bolas vermelhas", "3 azuis", "4 bolas vermelhas"],
            Proprio(QuatroVermelhas),
        ),
        (
            "v-uma-cor",
            vec!["20 meias pretas", "um par"],
            Num {
                valor: g(&[20], iguais(2)),
                metodo: 1 + 1,
                erros: vec![(SEM_MAIS_UM, i(azar(&[20], iguais(2))))],
            },
        ),
        (
            "v-quantas-cores",
            vec!["várias cores", "duas da mesma cor", "9"],
            Num {
                // As cores C cujo menor número que garante é 9 (muitas bolas de cada: 2 por cor bastam).
                valor: cores_que_garantem(9),
                // O azar é 9 − 1, uma bola de cada cor.
                metodo: 9 - 1,
                erros: vec![],
            },
        ),
        ("v-regra", vec!["C cores", "K bolas"], Proprio(Regra)),
        // Síntese.
        (
            "sv-dez-cores",
            vec!["10 cores", "dois da mesma cor"],
            Num {
                valor: g(&[2; 10], iguais(2)),
                metodo: 10 + 1,
                erros: vec![(SEM_MAIS_UM, i(azar(&[2; 10], iguais(2))))],
            },
        ),
        // Saída.
        (
            "s-meias",
            vec!["8 meias brancas", "6 cinza", "5 pretas", "um par"],
            Num {
                valor: g(&MEIAS, iguais(2)),
                metodo: cores(&MEIAS) + 1,
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&MEIAS, iguais(2)))),
                    (MELHOR_CASO, i(melhor_caso(3, iguais(2)))),
                ],
            },
        ),
        (
            "s-duas-pretas",
            vec!["8 meias brancas", "6 cinza", "5 pretas", "duas pretas"],
            Num {
                valor: g(&MEIAS, pelo_menos(2, 2)),
                metodo: outras(&MEIAS, 2, 2),
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&MEIAS, pelo_menos(2, 2)))),
                    (ESQUECE_COR, g(&sem_a_cor(&MEIAS, 1), pelo_menos(1, 2))),
                ],
            },
        ),
        (
            "s-tres-iguais",
            vec![
                "5 bolas vermelhas",
                "5 azuis",
                "1 verde",
                "três da mesma cor",
            ],
            Num {
                valor: g(&[5, 5, 1], iguais(3)),
                metodo: por_cor(&[5, 5, 1], 3),
                erros: vec![(IGNORA_LIMITE, g(&com_sobra(&[5, 5, 1], 3), iguais(3)))],
            },
        ),
        // Prática.
        (
            "p-afirmacao",
            vec!["6 balas de coco", "4 de leite", "2 de café", "tira 9"],
            Num {
                valor: i(minimo_da_cor(&SAQUINHO, TIRADAS, 0)),
                // O método: as balas das outras cores são o máximo sem coco; o resto da retirada é de coco.
                metodo: i(TIRADAS - sem_a_cor(&SAQUINHO, 0).iter().sum::<usize>()),
                erros: vec![
                    // O limite ignorado: imagina o azar (nenhuma de coco) sem ver que leite e café só somam 6 balas;
                    // com balas de sobra nessas cores, as 9 tiradas poderiam não ter coco.
                    (
                        IGNORA_LIMITE,
                        i(minimo_da_cor(&com_sobra(&SAQUINHO, TIRADAS), TIRADAS, 0)),
                    ),
                    // Esquece o café no que não é coco: sobram só as de leite.
                    (
                        ESQUECE_COR,
                        i(minimo_da_cor(&sem_a_cor(&SAQUINHO, 2), TIRADAS, 0)),
                    ),
                ],
            },
        ),
        (
            "p-cachorro-e-gato",
            vec!["28 alunos", "17 têm cachorro", "15 têm gato"],
            Num {
                valor: i(minimo_em_ambos(28, 17, 15)),
                // O método: somar os dois grupos e tirar o total.
                metodo: 17 + 15 - 28,
                // A sorte: os grupos não se cruzam, como se a turma fosse grande.
                erros: vec![(MELHOR_CASO, i(minimo_em_ambos(17 + 15, 17, 15)))],
            },
        ),
        (
            "p-tres-sabores",
            vec![
                "10 balas de morango",
                "8 de uva",
                "3 de limão",
                "2 de menta",
                "duas de um sabor",
            ],
            Num {
                valor: g(&SABORES, tres_sabores),
                // O azar: os 2 sabores maiores cheios e 1 bala de cada um dos outros, mais 1.
                metodo: SABORES[0] as i64 + SABORES[1] as i64 + (SABORES.len() as i64 - 2) + 1,
                erros: vec![
                    (SEM_MAIS_UM, i(azar(&SABORES, tres_sabores))),
                    (MELHOR_CASO, i(melhor_caso(SABORES.len(), tres_sabores))),
                ],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        QuatroVermelhas => {
            let [sorte, limite] = erros_quatro_vermelhas();
            erros_com_valor(&[(MELHOR_CASO, sorte), (IGNORA_LIMITE, limite)])
        }
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        QuatroVermelhas => {
            // A caixa de 3 vermelhas e 3 azuis nunca dá 4 vermelhas, nem tirando tudo.
            assert_eq!(garante(&[3, 3], pelo_menos(0, 4)), None);
            confere_gabarito(p, None);
            let alternativas = quatro_vermelhas();
            for (texto, dito, _) in &alternativas {
                if let Some(n) = dito {
                    assert_eq!(*texto, n.to_string());
                }
            }
            confere_formulas(p, &alternativas, |dito| {
                *dito == garante(&[3, 3], pelo_menos(0, 4)).map(i)
            });
        }
        Regra => {
            // Só a correta dá o `garante` de K bolas de cada uma das C cores, para K de 1 a 3 e C de 1 a 4.
            confere_formulas(p, &REGRA, |conta| {
                (1..=3usize)
                    .all(|k| (1..=4usize).all(|c| conta(i(k), i(c)) == g(&vec![k; c], iguais(k))))
            });
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let soma_mais_um = |id: &str, azar_: usize, garante_: i64| {
        confere_explicacao(aula, id, format!("{azar_} + 1 = {garante_}"));
    };
    soma_mais_um(
        "ex-duas-iguais",
        azar(&CAIXA, iguais(2)),
        g(&CAIXA, iguais(2)),
    );
    soma_mais_um(
        "ex-tres-iguais",
        azar(&CAIXA, iguais(3)),
        g(&CAIXA, iguais(3)),
    );
    confere_explicacao(
        aula,
        "ex-tres-iguais",
        format!("2 + 2 + 2 + 1 = {}", azar(&CAIXA, iguais(3))),
    );
    soma_mais_um(
        "ex-duas-verdes",
        azar(&CAIXA, pelo_menos(1, 2)),
        g(&CAIXA, pelo_menos(1, 2)),
    );
    confere_explicacao(
        aula,
        "ex-duas-verdes",
        format!("10 + 3 + 1 + 1 = {}", azar(&CAIXA, pelo_menos(1, 2))),
    );
    soma_mais_um(
        "ex-uma-de-cada",
        azar(&CAIXA, todas_as_cores),
        g(&CAIXA, todas_as_cores),
    );
    confere_explicacao(
        aula,
        "ex-uma-de-cada",
        format!("10 + 4 + 3 = {}", azar(&CAIXA, todas_as_cores)),
    );
    soma_mais_um("v-luvas", azar(&LUVAS, iguais(2)), g(&LUVAS, iguais(2)));
    soma_mais_um(
        "v-dias-da-semana",
        azar(&[3; 7], iguais(3)),
        g(&[3; 7], iguais(3)),
    );
    confere_explicacao(aula, "v-dias-da-semana", format!("2 × 7 = {}", 2 * 7));
    confere_explicacao(
        aula,
        "v-uma-cor",
        format!("{} + 1 = {}", azar(&[20], iguais(2)), g(&[20], iguais(2))),
    );
    let oito = cores_que_garantem(9);
    confere_explicacao(
        aula,
        "v-quantas-cores",
        format!(
            "{oito}: o azar mais 1 é 9, então o azar é {}, uma bola de cada cor: são {oito} cores",
            9 - 1
        ),
    );
    soma_mais_um(
        "sv-dez-cores",
        azar(&[2; 10], iguais(2)),
        g(&[2; 10], iguais(2)),
    );
    soma_mais_um("s-meias", azar(&MEIAS, iguais(2)), g(&MEIAS, iguais(2)));
    soma_mais_um(
        "s-duas-pretas",
        azar(&MEIAS, pelo_menos(2, 2)),
        g(&MEIAS, pelo_menos(2, 2)),
    );
    confere_explicacao(
        aula,
        "s-duas-pretas",
        format!("8 + 6 + 1 = {}", azar(&MEIAS, pelo_menos(2, 2))),
    );
    soma_mais_um(
        "s-tres-iguais",
        azar(&[5, 5, 1], iguais(3)),
        g(&[5, 5, 1], iguais(3)),
    );
    confere_explicacao(
        aula,
        "s-tres-iguais",
        format!("2 + 2 + 1 = {}", azar(&[5, 5, 1], iguais(3))),
    );
    let sem_coco: usize = sem_a_cor(&SAQUINHO, 0).iter().sum();
    confere_explicacao(
        aula,
        "p-afirmacao",
        format!(
            "{} + {} = {sem_coco} balas, e a Nina tirou {TIRADAS}; as outras {TIRADAS} − {sem_coco} = {} são de coco",
            SAQUINHO[1],
            SAQUINHO[2],
            minimo_da_cor(&SAQUINHO, TIRADAS, 0)
        ),
    );
    confere_explicacao(aula, "p-cachorro-e-gato", format!("17 + 15 = {}", 17 + 15));
    confere_explicacao(
        aula,
        "p-cachorro-e-gato",
        format!("{} − 28 = {}", 17 + 15, minimo_em_ambos(28, 17, 15)),
    );
    confere_explicacao(
        aula,
        "p-tres-sabores",
        format!(
            "{} + {} + 1 + 1 = {}",
            SABORES[0],
            SABORES[1],
            azar(&SABORES, tres_sabores)
        ),
    );
    soma_mais_um(
        "p-tres-sabores",
        azar(&SABORES, tres_sabores),
        g(&SABORES, tres_sabores),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 26);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 6 azuis, 5 pretas e 4 brancas; duas da mesma cor.
    let cores = SACO.len();
    let certeza = g(&SACO, iguais(2));
    // O azar: uma meia de cada cor (a retirada [1, 1, 1], a maior sem par) e a quarta faz par.
    let sem_par = azar(&SACO, iguais(2));
    assert_eq!(sem_par, cores);
    assert!(retiradas(&SACO).contains(&vec![1, 1, 1]));
    assert_eq!(i(sem_par) + 1, certeza);
    // As gavetas: 4 meias em 3 gavetas deixam uma com 2; e 3 meias podem ficar uma em cada.
    let quatro = i(cores) + 1;
    assert!(
        tuplas(&vec![5; cores])
            .iter()
            .filter(|r| soma(r) as i64 == quatro)
            .all(|r| maior(r) >= 2)
    );
    assert!(
        tuplas(&vec![5; cores])
            .iter()
            .any(|r| soma(r) == cores && maior(r) < 2)
    );
    // O outro pedido: duas azuis. O azar é todas as pretas e brancas (5 + 4 = 9), mais 2.
    let sem_azul = SACO[1] + SACO[2];
    assert_eq!(i(sem_azul) + 2, g(&SACO, pelo_menos(0, 2)));
    // O segundo exemplo: 12 meses, 12 gavetas, e a 13ª pessoa repete um mês.
    let meses = 12;
    let pessoas = g(&vec![2; meses], iguais(2));
    assert_eq!(pessoas, i(meses) + 1);

    confere_falas(
        &falas,
        &[
            format!("São {sem_par} meias e nenhuma faz par"),
            format!("{sem_par} + 1 = {certeza}"),
            format!("As {cores} cores são {cores} gavetas"),
            format!(
                "{} meias em {cores} gavetas deixam uma gaveta com 2 meias",
                "Quatro"
            ),
            format!("Com {sem_par} meias, pode sair uma de cada cor, sem par"),
            format!(
                "{} + {} = {sem_azul} meias sem nenhuma azul",
                SACO[1], SACO[2]
            ),
            format!("{} + {} + 2 = {}", SACO[1], SACO[2], sem_azul + 2),
            format!("São {meses} meses, ou seja, {meses} gavetas"),
            format!("{meses} + 1 = {pessoas}"),
            format!(
                "{} bolas vermelhas, {} verdes, {} amarelas e {} azul",
                CAIXA[0], CAIXA[1], CAIXA[2], CAIXA[3]
            ),
        ],
    );
    // A revisão guarda as peças: 9 (5 + 4), 11 (9 + 2) e 13 (12 + 1).
    confere_pecas_da_revisao(
        aula,
        &format!(
            "Guarde {sem_azul}, {} e {pessoas}: esses números aparecem",
            sem_azul + 2
        ),
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "{} azuis, {} pretas, {} brancas: certeza de 2 iguais?",
            SACO[0], SACO[1], SACO[2]
        ),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{certeza} meias"));
    confere_quadro(
        aula,
        "q-duas-azuis",
        &format!(
            "certeza de 2 azuis: {} + {} + 2 = {}",
            SACO[1],
            SACO[2],
            sem_azul + 2
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{meses} meses: {meses} + 1 = {pessoas} pessoas"),
    );
    confere_quadro(
        aula,
        "q-pior-caso",
        &format!("azar: azul, preta, branca; a quarta faz par: {sem_par} + 1 = {certeza}"),
    );
    confere_quadro(
        aula,
        "q-gavetas",
        &format!("{cores} cores = {cores} gavetas; {quatro} meias → uma gaveta com 2"),
    );
    confere_quadro(
        aula,
        "q-um-a-menos",
        &format!("com {sem_par} pode sair uma de cada: {sem_par} não garante"),
    );
    confere_quadro(aula, "q-cuidado", "certeza = azar; com sorte, 2 bastam");
    // Com sorte, 2 meias bastam: a retirada [2, 0, 0] existe.
    assert_eq!(melhor_caso(cores, iguais(2)), 2);
    // q-var-limite e q-var-uma-cor.
    confere_quadro(aula, "q-var-limite", "4 vermelhas, mas só há 3: impossível");
    assert_eq!(garante(&[3, 3], pelo_menos(0, 4)), None);
    confere_quadro(
        aula,
        "q-var-uma-cor",
        &format!(
            "uma cor só: {} + 1 = {}",
            azar(&[20], iguais(2)),
            g(&[20], iguais(2))
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "pense no azar: o maior grupo sem o que você quer, mais 1",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "K iguais com C cores: (K − 1) × C + 1, se cada cor tiver ao menos K − 1",
    );
    // A condição do quadro: com uma cor abaixo de K − 1 (1 azul para K = 3), a regra passa do valor certo.
    assert!((g(&CAIXA, iguais(3))) < i((3 - 1) * CAIXA.len() + 1));
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-luvas",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dias-da-semana",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quatro-vermelhas",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-uma-cor",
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
            ("p-afirmacao", "ref-obmep-2015-n1-q12"),
            ("p-cachorro-e-gato", "ref-obmep-2025-n1-f2-q2"),
            ("p-tres-sabores", "ref-obmep-2017-n1-q20"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2017 Q20: 4 cores de 10 bolas e o grupo 3, 2 e 2 dão 23 (o azar é 10 + 10 + 1 + 1 = 22).
    assert_eq!(azar(&[10; 4], grupo_3_2_2), 22);
    assert_eq!(garante(&[10; 4], grupo_3_2_2), Some(23));
    // OBMEP 2025 Q2: dois grupos cuja soma passa do total têm quem esteja nos dois: 17 + 15 = 32 passa de 28.
    assert!(minimo_em_ambos(28, 17, 15) > 0);
    assert_eq!(minimo_em_ambos(28, 17, 15), 17 + 15 - 28);
}
