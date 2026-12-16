//! `aulas/soma-e-razao.json`: soma e razão, diferença e razão e razão "a para b", pelo desenho de partes iguais. A força
//! bruta **varre**: `pares_na_razao` tenta todos os valores da menor quantidade, `diferenca_e_razao` também, e os problemas
//! da prática varrem a parte comum, a sacola dada e o par (Rui, Sol). O método da aula é `por_partes`: o total dividido
//! pela soma das partes. Cada erro previsto é uma função que faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "soma-e-razao";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// Os pares (menor, maior) de quantidades inteiras com soma `total` em que a maior é `n` vezes a menor, por força bruta:
/// varre o menor `m` de 0 a `total`, com o maior `total − m`. Vazio quando não há.
fn pares_na_razao(total: i64, n: i64) -> Vec<(i64, i64)> {
    (0..=total)
        .map(|m| (m, total - m))
        .filter(|(m, maior)| *maior == n * m)
        .collect()
}

/// As quantidades menores `m` (de 0 a 999) em que a maior é `n` vezes a menor e a maior passa a menor em `dif`.
fn diferenca_e_razao(dif: i64, n: i64) -> Vec<i64> {
    (0..1000).filter(|m| n * m - m == dif).collect()
}

/// O método da aula: o total dividido pela soma das partes (`None` se não é exato), vezes o peso de cada quantidade.
fn por_partes(total: i64, pesos: &[i64]) -> Option<Vec<i64>> {
    let partes: i64 = pesos.iter().sum();
    (total % partes == 0).then(|| pesos.iter().map(|p| total / partes * p).collect())
}

/// Quantas partes iguais tem o total: a soma dos pesos.
fn partes(pesos: &[i64]) -> i64 {
    pesos.iter().sum()
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de fazer a conta.

/// `e-esquece-a-parte-menor` (nas partes): conta só as partes da maior, sem a parte da menor.
fn partes_sem_a_menor(pesos: &[i64]) -> i64 {
    partes(pesos) - 1
}

/// `e-esquece-a-parte-menor` (na divisão): divide o total pelas partes sem a menor.
fn divide_sem_a_menor(total: i64, pesos: &[i64]) -> Fr {
    Fr::novo(total, partes_sem_a_menor(pesos))
}

/// `e-partes-trocadas`: `N − 1` partes na soma (`total ÷ (n − 1)`).
fn partes_da_diferenca_na_soma(total: i64, n: i64) -> Fr {
    Fr::novo(total, n - 1)
}

/// `e-partes-trocadas`: `N + 1` partes na diferença (`dif ÷ (n + 1)`).
fn partes_da_soma_na_diferenca(dif: i64, n: i64) -> Fr {
    Fr::novo(dif, n + 1)
}

/// O que a pergunta pede de um par (menor, maior).
#[derive(Clone, Copy)]
enum Pedida {
    Menor,
    Maior,
    Total,
}

/// `e-da-a-parte`: responde a outra quantidade (a maior quando pede a menor ou o total; a menor quando pede a maior).
fn outra_quantidade((menor, maior): (i64, i64), pedida: Pedida) -> Fr {
    Fr::de(match pedida {
        Pedida::Maior => menor,
        Pedida::Menor | Pedida::Total => maior,
    })
}

// Os dados dos problemas, na ordem da aula.
/// A âncora: a corda de 48 metros, o maior é o triplo do menor.
const CORDA: (i64, i64) = (48, 3);
/// As tentativas da exposição: o menor de 10 e o menor de 12.
const TENTATIVAS: [i64; 2] = [10, 12];
/// O caminho inverso: o maior passa o menor em 24 metros, sendo o triplo.
const DIFERENCA_INVERSA: i64 = 24;
/// O aquário: 35 peixes, vermelhos e amarelos na razão 2 para 3.
const AQUARIO: (i64, (i64, i64)) = (35, (2, 3));
/// A escola da exploração: 60 alunos, música o quádruplo de teatro; a outra escola passa em 45.
const ESCOLA: (i64, i64) = (60, 4);
const OUTRA_ESCOLA: i64 = 45;
/// As balas de `v-50-balas`: 50 balas, uma criança com o triplo da outra.
const BALAS: (i64, i64) = (50, 3);

/// As cinco alternativas de `v-50-balas`, na ordem do JSON: o número que dizem (`None`: "Nenhum") e o erro.
const BALAS_ALTERNATIVAS: [ItemSemSolucao; 5] = [
    ("12", Some(12), None),
    ("13", Some(13), None),
    ("25", Some(25), None),
    (
        "Nenhum número: 50 não se divide em 4 partes iguais",
        None,
        None,
    ),
    ("16", Some(16), None),
];

/// `s-turma`: 32 alunos, meninos e meninas na razão 3 para 5.
const TURMA: (i64, (i64, i64)) = (32, (3, 5));
/// `s-gato`: o cachorro pesa 5 vezes o gato e 24 quilos a mais.
const GATO: (i64, i64) = (5, 24);
/// `p-folhas`: 84 folhas, 4 grupos, o maior com o triplo de cada um dos outros três.
const FOLHAS: (i64, usize, i64) = (84, 4, 3);
/// `p-sacolas`: as bolinhas de cada sacola e o triplo das verdes.
const SACOLAS: [i64; 4] = [7, 9, 13, 18];
const VERDES_VEZES: i64 = 3;
/// `p-macas`: a Sol tinha 6 a mais, o Rui deu 3 e a Sol ficou com o triplo.
const MACAS: (i64, i64, i64) = (6, 3, 3);

/// As partes de `p-folhas`: o tamanho `k` da parte comum (de 0 a 84) em que os três pequenos, de `k`, e o maior, do triplo
/// de `k`, somam o total (`so_um`).
fn folhas_do_maior() -> i64 {
    let (total, grupos, vezes) = FOLHAS;
    let k: i64 = so_um(
        (0..=total)
            .filter(|k| (grupos as i64 - 1) * k + vezes * k == total)
            .collect(),
    );
    vezes * k
}

/// As azuis de `p-sacolas`: para cada sacola dada, o resto e as azuis `a` em que as verdes, `VERDES_VEZES × a`, mais as
/// azuis fecham o resto; o par (sacola dada, azuis) é único.
fn azuis_que_sobram() -> i64 {
    let total: i64 = SACOLAS.iter().sum();
    let achados: Vec<(i64, i64)> = SACOLAS
        .iter()
        .flat_map(|dada| {
            let resto = total - dada;
            (0..=resto)
                .filter(move |a| VERDES_VEZES * a + a == resto)
                .map(move |a| (*dada, a))
        })
        .collect();
    so_um(achados).1
}

/// O método de `p-sacolas`: a sacola dada é a única que deixa um resto divisível pelas partes (azuis 1, verdes
/// `VERDES_VEZES`); as azuis são o resto dividido pelas partes.
fn azuis_pelas_partes() -> i64 {
    let total: i64 = SACOLAS.iter().sum();
    let partes = partes(&[1, VERDES_VEZES]);
    let dada: i64 = so_um(
        SACOLAS
            .iter()
            .copied()
            .filter(|s| (total - s) % partes == 0)
            .collect(),
    );
    (total - dada) / partes
}

/// As maçãs da Sol antes da troca (`p-macas`): o par (Rui, Sol) de 0 a 99 em que a Sol tinha `a_mais` a mais e, depois de
/// o Rui dar `dada`, a Sol ficou com `vezes` vezes as dele.
fn macas_da_sol() -> i64 {
    let (a_mais, dada, vezes) = MACAS;
    let (_, sol) = so_um(
        (0..100)
            .flat_map(|rui| (0..100).map(move |sol| (rui, sol)))
            .filter(|(rui, sol)| {
                *rui >= dada && *sol == rui + a_mais && sol + dada == vezes * (rui - dada)
            })
            .collect(),
    );
    sol
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-50-balas`: nenhum número de balas serve.
    Balas,
    /// `v-regra`: a menor quantidade como fórmula de S e N.
    Regra,
}
use Especifico::{Balas, Regra};

/// `v-regra`: cada alternativa como função de (S, N).
type Formula = fn(i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    (
        "S ÷ N",
        |s, n| divide_sem_a_menor(s, &[1, n]),
        Some("e-esquece-a-parte-menor"),
    ),
    (
        "S ÷ (N − 1)",
        partes_da_diferenca_na_soma,
        Some("e-partes-trocadas"),
    ),
    ("S ÷ (N + 1)", |s, n| Fr::novo(s, partes(&[1, n])), None),
    (
        "S × N ÷ (N + 1)",
        |s, n| Fr::novo(s * n, n + 1),
        Some("e-da-a-parte"),
    ),
    ("(S − N) ÷ 2", |s, n| Fr::novo(s - n, 2), None),
];

/// O par (menor, maior) do total e da razão: o único que a varredura acha.
fn par(total: i64, n: i64) -> (i64, i64) {
    so_um(pares_na_razao(total, n))
}

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let (escola, quadruplo) = ESCOLA;
    let (turma, (meninos_p, meninas_p)) = TURMA;
    let (cachorro, gato_dif) = GATO;
    let (a_mais, dada, vezes) = MACAS;
    let par_escola = par(escola, quadruplo);
    let pesos_escola = [1, quadruplo];
    vec![
        // Revisão: as peças da exposição.
        (
            "r-10-vezes-4",
            vec!["10 × 4"],
            Conta {
                valor: de(10) * de(4),
                metodo: soma_de(de(10), 4),
            },
        ),
        (
            "r-35-por-5",
            vec!["35 ÷ 5"],
            Conta {
                valor: de(35) / de(5),
                metodo: de(so_um((0..=35).filter(|q| q * 5 == 35).collect())),
            },
        ),
        (
            "r-7-vezes-3",
            vec!["7 × 3"],
            Conta {
                valor: de(7) * de(3),
                metodo: soma_de(de(7), 3),
            },
        ),
        // Exploração: 60 alunos, música o quádruplo de teatro.
        (
            "ex-partes",
            vec!["60 alunos", "quádruplo", "1 parte"],
            exato(
                de(escola / par_escola.0),
                de(partes(&pesos_escola)),
                &[(
                    "e-esquece-a-parte-menor",
                    de(partes_sem_a_menor(&pesos_escola)),
                )],
            ),
        ),
        (
            "ex-teatro",
            vec!["60 alunos", "quádruplo", "teatro"],
            exato(
                de(par_escola.0),
                de(escola / partes(&pesos_escola)),
                &[(
                    "e-esquece-a-parte-menor",
                    divide_sem_a_menor(escola, &pesos_escola),
                )],
            ),
        ),
        (
            "ex-musica",
            vec!["60 alunos", "quádruplo", "música"],
            exato(
                de(par_escola.1),
                de(por_partes(escola, &pesos_escola).expect("exato")[1]),
                &[("e-da-a-parte", outra_quantidade(par_escola, Pedida::Maior))],
            ),
        ),
        (
            "ex-diferenca",
            vec!["45", "quádruplo", "teatro"],
            exato(
                de(so_um(diferenca_e_razao(OUTRA_ESCOLA, quadruplo))),
                de(OUTRA_ESCOLA) / de(quadruplo - 1),
                &[(
                    "e-partes-trocadas",
                    partes_da_soma_na_diferenca(OUTRA_ESCOLA, quadruplo),
                )],
            ),
        ),
        // Variação.
        (
            "v-padrao",
            vec!["60 metros", "dobro", "menor"],
            exato(
                de(par(60, 2).0),
                de(por_partes(60, &[1, 2]).expect("exato")[0]),
                &[("e-esquece-a-parte-menor", divide_sem_a_menor(60, &[1, 2]))],
            ),
        ),
        (
            "v-tres-irmaos",
            vec!["72 figurinhas", "dobro do caçula", "triplo do caçula"],
            exato(
                de(so_um(
                    (0..=72).filter(|c| c + 2 * c + 3 * c == 72).collect(),
                )),
                de(por_partes(72, &[1, 2, 3]).expect("exato")[0]),
                &[(
                    "e-esquece-a-parte-menor",
                    divide_sem_a_menor(72, &[1, 2, 3]),
                )],
            ),
        ),
        ("v-50-balas", vec!["50 balas", "triplo"], Proprio(Balas)),
        (
            "v-iguais",
            vec!["48 metros", "mesmo tamanho", "1 vez"],
            exato(
                de(par(48, 1).0),
                de(por_partes(48, &[1, 1]).expect("exato")[0]),
                &[],
            ),
        ),
        (
            "v-total",
            vec!["9 bombons de morango", "quádruplo"],
            exato(
                de(so_um(
                    (0..1000)
                        .filter(|t| pares_na_razao(*t, 4).contains(&(9, 9 * 4)))
                        .collect(),
                )),
                de(9) * de(partes(&[1, 4])),
                &[("e-da-a-parte", outra_quantidade((9, 9 * 4), Pedida::Total))],
            ),
        ),
        ("v-regra", vec!["soma", "N vezes a menor"], Proprio(Regra)),
        // Síntese.
        (
            "sv-diferenca-30",
            vec!["diferem em 30", "quádruplo"],
            exato(
                de(so_um(diferenca_e_razao(30, 4))),
                de(30) / de(4 - 1),
                &[("e-partes-trocadas", partes_da_soma_na_diferenca(30, 4))],
            ),
        ),
        // Saída.
        (
            "s-dobro",
            vec!["72 lápis", "dobro", "caixa maior"],
            exato(
                de(par(72, 2).1),
                de(por_partes(72, &[1, 2]).expect("exato")[1]),
                &[
                    ("e-esquece-a-parte-menor", divide_sem_a_menor(72, &[1, 2])),
                    ("e-da-a-parte", outra_quantidade(par(72, 2), Pedida::Maior)),
                ],
            ),
        ),
        ("s-turma", vec!["32 alunos", "3 para 5", "meninas"], {
            let (meninos, meninas) = so_um(
                (0..=turma)
                    .map(|m| (m, turma - m))
                    .filter(|(m, f)| meninas_p * m == meninos_p * f)
                    .collect(),
            );
            exato(
                de(meninas),
                de(por_partes(turma, &[meninos_p, meninas_p]).expect("exato")[1]),
                &[("e-da-a-parte", de(meninos))],
            )
        }),
        (
            "s-gato",
            vec!["5 vezes", "24 quilos a mais", "gato"],
            exato(
                de(so_um(diferenca_e_razao(gato_dif, cachorro))),
                de(gato_dif) / de(cachorro - 1),
                &[(
                    "e-partes-trocadas",
                    partes_da_soma_na_diferenca(gato_dif, cachorro),
                )],
            ),
        ),
        // Prática.
        (
            "p-folhas",
            vec!["84 folhas", "4 grupos", "triplo"],
            exato(
                de(folhas_do_maior()),
                de(por_partes(FOLHAS.0, &[1, 1, 1, FOLHAS.2]).expect("exato")[3]),
                &[],
            ),
        ),
        (
            "p-sacolas",
            vec!["7, 9, 13 e 18 bolinhas", "triplo das azuis"],
            exato(de(azuis_que_sobram()), de(azuis_pelas_partes()), &[]),
        ),
        (
            "p-macas",
            vec!["6 maçãs a mais", "3 maçãs", "triplo"],
            exato(
                de(macas_da_sol()),
                // Depois da troca a Sol passa o Rui em 12 (6 + 3 + 3), que são 2 partes de 6; o Rui ficou com 6.
                de((a_mais + 2 * dada) / (vezes - 1) + dada + a_mais),
                &[],
            ),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Balas => erros_dos_itens_sem_solucao(&BALAS_ALTERNATIVAS),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// A varredura confere com o método, e os auxiliares fazem o que dizem.
fn confere_a_contagem() {
    // Para toda razão de 1 a 6 e todo total múltiplo de n + 1, o par é (total ÷ (n + 1), n vezes isso); senão, vazio.
    for n in 1..=6 {
        for total in 1..=120 {
            let esperado = por_partes(total, &[1, n]).map(|v| (v[0], v[1]));
            assert_eq!(
                pares_na_razao(total, n),
                esperado.into_iter().collect::<Vec<_>>(),
                "total {total}, razão {n}"
            );
        }
    }
    // A diferença: n × m − m == dif, isto é, m = dif ÷ (n − 1).
    for n in 2..=6 {
        for m in 1..=40 {
            assert_eq!(diferenca_e_razao((n - 1) * m, n), vec![m]);
        }
    }
    assert_eq!(diferenca_e_razao(7, 4), Vec::<i64>::new());
    // Os problemas de varredura da prática.
    assert_eq!(folhas_do_maior(), 3 * 14);
    assert_eq!(azuis_que_sobram(), 10);
    assert_eq!(macas_da_sol(), 15);
}

#[test]
fn gabaritos_recalculados() {
    confere_a_contagem();
    let valida = aula_do_curso(ID);
    // Para n de 2 a 6 e s múltiplo de n + 1 até 120: só a fórmula certa dá a menor quantidade em todas.
    let mut referencia: Vec<((i64, i64), Fr)> = Vec::new();
    for n in 2..=6 {
        for s in (n + 1..=120).step_by((n + 1) as usize) {
            referencia.push(((s, n), Fr::de(par(s, n).0)));
        }
    }
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Balas => {
            let (balas, n) = BALAS;
            // A varredura não acha par, e o método não divide: 50 não se divide em 4 partes iguais.
            let existe = !pares_na_razao(balas, n).is_empty();
            assert_eq!(por_partes(balas, &[1, n]), None);
            // As alternativas que dizem número vêm do total e da razão: o arredondamento para baixo e para cima, a metade
            // e o total dividido pela razão.
            let dizem: Vec<i64> = BALAS_ALTERNATIVAS
                .iter()
                .filter_map(|(_, dito, _)| *dito)
                .collect();
            assert_eq!(
                dizem,
                [balas / (n + 1), balas / (n + 1) + 1, balas / 2, balas / n]
            );
            confere_sem_solucao(p, &BALAS_ALTERNATIVAS, existe, |k| k + n * k == balas);
            confere_explicacao(
                valida.aula(),
                "v-50-balas",
                format!("{balas} ÷ {} não é exato", n + 1),
            );
        }
        Regra => confere_formulas(p, &REGRA, |formula| {
            referencia
                .iter()
                .all(|((s, n), certa)| formula(*s, *n) == *certa)
        }),
    });
}

/// Cada alternativa errada de texto de `v-regra` é exatamente o resultado do jeito errado de fazer a conta.
fn confere_os_erros_de_texto() {
    for (s, n) in [(48, 3), (60, 4), (35, 6)] {
        assert_eq!(
            REGRA[0].1(s, n),
            divide_sem_a_menor(s, &[1, n]),
            "`{}`",
            REGRA[0].0
        );
        assert_eq!(
            REGRA[1].1(s, n),
            partes_da_diferenca_na_soma(s, n),
            "`{}`",
            REGRA[1].0
        );
        assert_eq!(
            REGRA[3].1(s, n),
            outra_quantidade(par(s, n), Pedida::Menor),
            "`{}`",
            REGRA[3].0
        );
    }
}

#[test]
fn erros_recalculados() {
    confere_os_erros_de_texto();
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 3, 15);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: a corda de 48 metros, o maior é o triplo do menor, por três jeitos.
    let (corda, triplo) = CORDA;
    let pesos = [1, triplo];
    let n_partes = partes(&pesos);
    let (menor, maior) = par(corda, triplo);
    assert_eq!(corda / n_partes, menor);
    assert_eq!(por_partes(corda, &pesos), Some(vec![menor, maior]));
    // Tentativas organizadas: o menor de 10 e o de 12.
    let [tentou, certo] = TENTATIVAS;
    let (soma_tentada, soma_certa) = (tentou + triplo * tentou, certo + triplo * certo);
    assert_eq!(soma_tentada, tentou * n_partes);
    assert_eq!(soma_certa, corda);
    assert_eq!(certo, menor);
    // Proporção: com o menor de 1 o total é 1 + 3, e 48 é `menor` vezes isso.
    assert_eq!(n_partes * menor, corda);
    // O erro: 48 ÷ 3 = 16, mais que o menor.
    let errado = divide_sem_a_menor(corda, &pesos);
    assert_eq!(errado, Fr::novo(corda, triplo));
    // A diferença: 24 metros a mais, sendo o triplo.
    let partes_a_mais = triplo - 1;
    let da_diferenca = so_um(diferenca_e_razao(DIFERENCA_INVERSA, triplo));
    assert_eq!(DIFERENCA_INVERSA / partes_a_mais, da_diferenca);
    // O aquário: 35 peixes na razão 2 para 3.
    let (peixes, (vermelhos_p, amarelos_p)) = AQUARIO;
    let (vermelhos, amarelos) = so_um(
        (0..=peixes)
            .map(|v| (v, peixes - v))
            .filter(|(v, a)| amarelos_p * v == vermelhos_p * a)
            .collect(),
    );
    let partes_aquario = vermelhos_p + amarelos_p;
    let por_parte = peixes / partes_aquario;
    assert_eq!(
        por_partes(peixes, &[vermelhos_p, amarelos_p]),
        Some(vec![vermelhos, amarelos])
    );
    assert_eq!(por_parte * vermelhos_p, vermelhos);

    let esperadas = [
        format!("1 + {triplo} = {n_partes}"),
        format!("{corda} ÷ {n_partes} = {menor}"),
        format!("{menor} × {triplo} = {maior}"),
        format!("{tentou} × {n_partes} = {soma_tentada}"),
        format!("{tentou} + {} = {soma_tentada}", triplo * tentou),
        format!("Faltam {}", corda - soma_tentada),
        format!("{certo} + {maior} = {soma_certa}"),
        format!("{menor} × 1 = {menor}"),
        format!("{corda} ÷ {triplo} = {}", errado.inteiro()),
        format!(
            "Agora a diferença: o maior passa o menor em {DIFERENCA_INVERSA} metros e é o triplo dele."
        ),
        format!("O que passa são {triplo} − 1 = {partes_a_mais} partes."),
        format!("{DIFERENCA_INVERSA} ÷ {partes_a_mais} = {da_diferenca}"),
        format!("{vermelhos_p} + {amarelos_p} = {partes_aquario}"),
        format!("{peixes} ÷ {partes_aquario} = {por_parte}"),
        format!("{por_parte} × {vermelhos_p} = {vermelhos}"),
        format!("{por_parte} × {amarelos_p} = {amarelos}"),
        // Os termos são definidos antes de serem usados nas perguntas.
        "O dobro é 2 vezes".to_string(),
        "o triplo é 3 vezes".to_string(),
        "o quádruplo é 4 vezes".to_string(),
        format!("a razão {vermelhos_p} para {amarelos_p}"),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "corda");
    confere_pecas_da_revisao(aula, "aquário");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("corda de {corda} m; maior = {triplo} × menor"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{menor} m e {maior} m"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!("diferença {DIFERENCA_INVERSA} = {partes_a_mais} partes → {da_diferenca}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{peixes} peixes, {vermelhos_p} : {amarelos_p} → {peixes} ÷ {partes_aquario} = {por_parte}; {vermelhos} e {amarelos}"
        ),
    );
    confere_quadro(
        aula,
        "q-barras",
        &format!(
            "1 + {triplo} = {n_partes} partes; {corda} ÷ {n_partes} = {menor}; {menor} × {triplo} = {maior}"
        ),
    );
    confere_quadro(
        aula,
        "q-tentativas",
        &format!(
            "{tentou} + {} = {soma_tentada}; {certo} + {maior} = {soma_certa}",
            triplo * tentou
        ),
    );
    confere_quadro(
        aula,
        "q-proporcao",
        &format!("{corda} = {menor} × {n_partes} → {menor} × 1 e {menor} × {triplo}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{corda} ÷ {triplo} = {}: não", errado.inteiro()),
    );
    // Variações: três irmãos (1 + 2 + 3 partes) e 50 balas.
    let pesos_irmaos = [1, 2, 3];
    let (total_irmaos, caculas) = (
        72,
        so_um(
            (0..=72)
                .filter(|c| c + 2 * c + 3 * c == 72)
                .collect::<Vec<i64>>(),
        ),
    );
    assert_eq!(total_irmaos / partes(&pesos_irmaos), caculas);
    confere_quadro(
        aula,
        "q-var-tres",
        &format!(
            "1 + 2 + 3 = {} partes; {total_irmaos} ÷ {} = {caculas}",
            partes(&pesos_irmaos),
            partes(&pesos_irmaos)
        ),
    );
    let (balas, n_balas) = BALAS;
    confere_quadro(
        aula,
        "q-var-balas",
        &format!("{balas} ÷ {} não é exato", n_balas + 1),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "soma: N + 1 partes; divida e ache 1 parte",
    );
    confere_quadro(aula, "q-sint-2", "diferença: N − 1 partes");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-padrao",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tres-irmaos",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-50-balas",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-iguais",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-total",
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
            ("p-folhas", "ref-canguru-2025-e-q13"),
            ("p-sacolas", "ref-obmep-2012-n1-q17"),
            ("p-macas", "ref-obmep-2009-n1-q7"),
        ],
        3,
    );
}

#[test]
fn questoes_reais() {
    // Canguru 2025 Q13 (só a estrutura): 210 repartidos em 6 grupos, o menor com o dobro de cada um dos outros cinco: 7
    // partes, e a ovelha menor fica com 60.
    let ovelhas = por_partes(210, &[2, 1, 1, 1, 1, 1]).expect("exato");
    assert_eq!(ovelhas[0], 60);
    // OBMEP 2012 Q17: das cestas 8, 11, 13, 18 e 23, só tirar a de 13 deixa um total múltiplo de 3 (limões o dobro das
    // laranjas: 2 + 1 partes).
    let cestas = [8, 11, 13, 18, 23];
    let total: i64 = cestas.iter().sum();
    let servem: Vec<i64> = cestas
        .iter()
        .copied()
        .filter(|c| (total - c) % partes(&[1, 2]) == 0)
        .collect();
    assert_eq!(servem, [13]);
    // OBMEP 2009 Q7: Pedro e Carlos; (p + 1) = 2 × (c − 1) e (p − 1) = c; a varredura dá 5 e 4 peixes, e 9 ao todo.
    let (pedro, carlos) = so_um(
        (0..100)
            .flat_map(|p| (0..100).map(move |c| (p, c)))
            .filter(|(p, c)| p + 1 == 2 * (c - 1) && p - 1 == *c)
            .collect(),
    );
    assert_eq!((pedro, carlos, pedro + carlos), (5, 4, 9));
}
