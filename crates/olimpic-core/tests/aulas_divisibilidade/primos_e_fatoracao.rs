//! `aulas/primos-e-fatoracao.json`: fatorar em primos e usar a fatoração (quadrado perfeito, cubo, número de divisores).
//! O gabarito sai de busca direta (`menor_para_quadrado` testa os múltiplos, `divisores` testa cada número) e do método
//! da aula: os **expoentes** da fatoração (`por_primos_sem_par`, `divisores_pela_fatoracao`). A fatoração e os divisores
//! vêm de `main.rs`.

use std::collections::BTreeMap;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{RegraDeErro, com_erros, contagem_de_divisores, e_quadrado};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "primos-e-fatoracao";

fn e_primo(n: i64) -> bool {
    n >= 2 && divisores(n).len() == 2
}

fn e_cubo(n: i64) -> bool {
    (0..).take_while(|k| k * k * k <= n).any(|k| k * k * k == n)
}

/// Quantas vezes cada primo aparece numa lista de fatores, em ordem crescente do primo.
fn expoentes(fatores: &[i64]) -> Vec<(i64, i64)> {
    let mut vezes: BTreeMap<i64, i64> = BTreeMap::new();
    for f in fatores {
        *vezes.entry(*f).or_default() += 1;
    }
    vezes.into_iter().collect()
}

/// O menor `k` (de 1 a 1.000) tal que `n × k` é quadrado perfeito, testando um a um.
fn menor_para_quadrado(n: i64) -> i64 {
    (1..=1000).find(|k| e_quadrado(n * k)).expect("existe")
}

/// Os primos que aparecem um número ímpar de vezes na fatoração de `n`.
fn primos_sem_par(n: i64) -> Vec<i64> {
    expoentes(&fatoracao(n))
        .into_iter()
        .filter(|(_, e)| e % 2 == 1)
        .map(|(p, _)| p)
        .collect()
}

/// O método da aula para o quadrado: o produto dos primos sem par.
fn por_primos_sem_par(n: i64) -> i64 {
    primos_sem_par(n).iter().product()
}

/// O número de divisores pelo método da aula: o produto de (vezes + 1).
fn divisores_pela_fatoracao(n: i64) -> i64 {
    expoentes(&fatoracao(n))
        .iter()
        .map(|(_, e)| e + 1)
        .product()
}

// As regras de origem dos erros: cada uma devolve (id do erro, o número que a resposta errada diz).

/// `e-esquece-o-zero`: multiplica as vezes sem somar 1.
fn so_as_vezes(n: i64) -> (&'static str, i64) {
    (
        "e-esquece-o-zero",
        expoentes(&fatoracao(n)).iter().map(|(_, e)| e).product(),
    )
}

/// `e-soma-as-escolhas`: soma as escolhas (vezes + 1) em vez de multiplicar.
fn soma_das_escolhas(n: i64) -> (&'static str, i64) {
    (
        "e-soma-as-escolhas",
        expoentes(&fatoracao(n)).iter().map(|(_, e)| e + 1).sum(),
    )
}

/// A pergunta "quantos divisores tem `n`": o método da aula multiplica (vezes + 1).
fn divisores_de(n: i64, regras: &[RegraDeErro]) -> Caso<Especifico> {
    contagem_de_divisores(n, divisores_pela_fatoracao(n), regras)
}

/// O produto dos fatores de uma alternativa, e o erro que a regra dá a ela para a fatoração de `n`.
fn erro_da_fatoracao(n: i64, fatores: &[i64]) -> Option<&'static str> {
    let produto: i64 = fatores.iter().product();
    if produto == n && fatores.iter().any(|f| !e_primo(*f)) {
        Some("e-fator-nao-primo")
    } else if fatores.iter().all(|f| e_primo(*f)) && produto != n && n % produto == 0 {
        Some("e-perde-um-fator")
    } else {
        None
    }
}

/// `e-fator-nao-primo` em `v-soma-51`: acha primo um número ímpar maior que 1 que não é (como o 49).
fn erro_do_par_de_primos(a: i64, b: i64) -> Option<&'static str> {
    let impar_composto = |x: i64| x > 1 && x % 2 == 1 && !e_primo(x);
    (impar_composto(a) || impar_composto(b)).then_some("e-fator-nao-primo")
}

/// `e-completa-um-so`: o erro de `ex-menor-quadrado` para uma alternativa que é `n` vezes um primo sem par.
fn erro_do_menor_quadrado(n: i64, valor: i64) -> Option<&'static str> {
    primos_sem_par(n)
        .iter()
        .any(|p| valor == n * p)
        .then_some("e-completa-um-so")
}

/// `e-perde-um-fator` em `s-quadrado-98`: tira um fator da fatoração e acha o menor número para o que sobrou.
fn perdendo_um_fator(n: i64) -> Vec<(&'static str, i64)> {
    let mut valores: Vec<i64> = expoentes(&fatoracao(n))
        .iter()
        .map(|(p, _)| menor_para_quadrado(n / p))
        .collect();
    valores.sort_unstable();
    valores.dedup();
    valores
        .into_iter()
        .map(|v| ("e-perde-um-fator", v))
        .collect()
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// A fatoração de `n` em primos, com as alternativas (textos) do JSON.
    Fatoracao(i64, &'static [&'static str]),
    /// `ex-menor-quadrado`: o menor quadrado perfeito múltiplo de `n`, com as alternativas numéricas.
    MenorQuadrado(i64, [i64; 5]),
    /// `v-soma-51`: dois primos que somam 51.
    SomaDeDoisPrimos,
    /// `v-regra`: quando um número é quadrado perfeito.
    Regra,
}
use Especifico::{Fatoracao, MenorQuadrado, Regra, SomaDeDoisPrimos};

/// O número do problema novo da exploração.
const NOVO: i64 = 240;
const SOMA: i64 = 51;

const FATORACAO_240: [&str; 5] = [
    "2 × 2 × 4 × 3 × 5",
    "2 × 2 × 2 × 3 × 5",
    "2 × 2 × 2 × 2 × 3 × 5",
    "2 × 2 × 2 × 2 × 15",
    "2 × 2 × 2 × 2 × 3 × 3 × 5",
];
const FATORACAO_150: [&str; 5] = [
    "2 × 3 × 25",
    "2 × 5 × 15",
    "2 × 3 × 5 × 5",
    "2 × 3 × 5",
    "3 × 5 × 5",
];
const PARES_DE_PRIMOS: [&str; 5] = [
    "2 e 49",
    "4 e 47",
    "Nenhum par: um deles teria de ser 2, e 49 = 7 × 7 não é primo",
    "13 e 38",
    "11 e 40",
];

/// Uma alternativa de `v-regra` é uma afirmação sobre quantas vezes cada primo aparece (`expoentes`).
type Afirmacao = fn(&[(i64, i64)]) -> bool;

/// `v-regra`, na ordem do JSON.
const REGRA: [(&str, Afirmacao, Option<&str>); 5] = [
    (
        "Cada primo aparece pelo menos duas vezes",
        |v| v.iter().all(|(_, e)| *e >= 2),
        None,
    ),
    (
        "Aparece o primo 2",
        |v| v.iter().any(|(p, _)| *p == 2),
        None,
    ),
    (
        "Todos os primos são diferentes",
        |v| v.iter().all(|(_, e)| *e == 1),
        None,
    ),
    (
        "Cada primo aparece um número par de vezes",
        |v| v.iter().all(|(_, e)| e % 2 == 0),
        None,
    ),
    (
        "Cada primo aparece um número ímpar de vezes",
        |v| v.iter().all(|(_, e)| e % 2 == 1),
        None,
    ),
];

/// Uma alternativa de `v-soma-51` para o teste: (texto, o par que ela diz ou `None`, erro).
type ItemPar = (&'static str, Option<(i64, i64)>, Option<&'static str>);

/// O par de números de uma alternativa "X e Y"; `None` na que diz que não existe par.
fn par_do_texto(texto: &str) -> Option<(i64, i64)> {
    if texto.starts_with("Nenhum") {
        return None;
    }
    let n = numeros_do_texto(texto);
    Some((n[0], n[1]))
}

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão.
        (
            "r-18-vezes-10",
            vec!["18 × 10"],
            Conta {
                valor: (0..18).map(|_| 10).sum(),
                metodo: 18 * 10,
            },
        ),
        (
            "r-45-por-3",
            vec!["45 ÷ 3"],
            Conta {
                valor: (1..=45).find(|q| 3 * q == 45).expect("existe"),
                metodo: 45 / 3,
            },
        ),
        (
            "r-30-vezes-30",
            vec!["30 × 30"],
            Conta {
                valor: (0..30).map(|_| 30).sum(),
                metodo: 30 * 30,
            },
        ),
        // Exploração: o número 240.
        (
            "ex-fatoracao",
            vec![],
            Proprio(Fatoracao(NOVO, &FATORACAO_240)),
        ),
        (
            "ex-quadrado",
            vec!["240"],
            Num {
                valor: menor_para_quadrado(NOVO),
                metodo: por_primos_sem_par(NOVO),
                // Completa só um dos primos sem par, um de cada vez.
                erros: primos_sem_par(NOVO)
                    .into_iter()
                    .map(|p| ("e-completa-um-so", p))
                    .collect(),
            },
        ),
        (
            "ex-menor-quadrado",
            vec![],
            Proprio(MenorQuadrado(NOVO, [1200, 720, 2400, 3600, 57600])),
        ),
        (
            "ex-divisores",
            vec!["240"],
            divisores_de(NOVO, &[so_as_vezes, soma_das_escolhas]),
        ),
        // Variação.
        (
            "v-252",
            vec!["252"],
            Num {
                valor: menor_para_quadrado(252),
                metodo: por_primos_sem_par(252),
                erros: vec![],
            },
        ),
        (
            "v-cubo",
            vec!["12"],
            Num {
                valor: (1..=1000).find(|k| e_cubo(12 * k)).expect("existe"),
                // Cada primo precisa aparecer em trios: completa até o próximo múltiplo de 3 de vezes.
                metodo: expoentes(&fatoracao(12))
                    .iter()
                    .map(|(p, e)| p.pow(((3 - e % 3) % 3) as u32))
                    .product(),
                erros: vec![],
            },
        ),
        ("v-soma-51", vec!["51"], Proprio(SomaDeDoisPrimos)),
        (
            "v-um-primo-so",
            vec!["64"],
            divisores_de(64, &[so_as_vezes]),
        ),
        (
            "v-dez-divisores",
            vec!["10 divisores"],
            Num {
                valor: (1..=2000)
                    .find(|n| divisores(*n).len() == 10)
                    .expect("existe"),
                metodo: (1..=2000)
                    .find(|n| divisores_pela_fatoracao(*n) == 10)
                    .expect("existe"),
                erros: vec![],
            },
        ),
        ("v-regra", vec![], Proprio(Regra)),
        // Síntese.
        (
            "sv-divisores-de-72",
            vec!["72"],
            divisores_de(72, &[so_as_vezes, soma_das_escolhas]),
        ),
        // Saída.
        (
            "s-fatoracao-150",
            vec![],
            Proprio(Fatoracao(150, &FATORACAO_150)),
        ),
        (
            "s-quadrado-98",
            vec!["98"],
            Num {
                valor: menor_para_quadrado(98),
                metodo: por_primos_sem_par(98),
                erros: perdendo_um_fator(98),
            },
        ),
        (
            "s-divisores-108",
            vec!["108"],
            divisores_de(108, &[so_as_vezes, soma_das_escolhas]),
        ),
        // Prática.
        (
            "p-tabela-de-primos",
            vec!["21", "10", "14", "15"],
            Num {
                valor: casa_de_cima_a_esquerda(),
                // O primo que as fatorações de 21 e de 14 têm em comum.
                metodo: *fatoracao(21)
                    .iter()
                    .find(|p| fatoracao(14).contains(p))
                    .expect("existe"),
                erros: vec![],
            },
        ),
        (
            "p-produto-de-5-a-10",
            vec![],
            Num {
                valor: (1..)
                    .find(|n| e_quadrado(produto_de(DE, ATE) * n))
                    .expect("existe"),
                // Cada primo que aparece um número ímpar de vezes no produto precisa de mais um.
                metodo: primos_sem_par_no_produto(DE, ATE).iter().product(),
                // Completa só o primo que aparece uma única vez (o mais visível) e esquece os outros.
                erros: expoentes(&fatores_do_produto(DE, ATE))
                    .iter()
                    .filter(|(_, e)| *e == 1)
                    .map(|(p, _)| ("e-completa-um-so", *p))
                    .collect(),
            },
        ),
        (
            "p-soma-dos-fatores",
            vec!["144"],
            Num {
                // Cada troca leva a um termo novo: as trocas são os termos menos o primeiro.
                valor: sequencia(INICIO).len() as i64 - 1,
                metodo: sequencia_por_expoentes(INICIO).len() as i64 - 1,
                erros: vec![],
            },
        ),
    ]
}

/// `p-produto-de-5-a-10`: o produto dos números de `DE` a `ATE`.
const DE: i64 = 5;
const ATE: i64 = 10;
/// `p-soma-dos-fatores`: o primeiro número da sequência.
const INICIO: i64 = 144;
/// O exemplo do enunciado de `p-soma-dos-fatores`.
const EXEMPLO: i64 = 12;

/// O produto dos números de `de` a `ate`.
fn produto_de(de: i64, ate: i64) -> i64 {
    (de..=ate).product()
}

/// Os fatores primos do produto de `de` a `ate`, juntos e em ordem crescente.
fn fatores_do_produto(de: i64, ate: i64) -> Vec<i64> {
    let mut v: Vec<i64> = (de..=ate).flat_map(fatoracao).collect();
    v.sort_unstable();
    v
}

/// Os primos que aparecem um número ímpar de vezes no produto de `de` a `ate`.
fn primos_sem_par_no_produto(de: i64, ate: i64) -> Vec<i64> {
    expoentes(&fatores_do_produto(de, ate))
        .into_iter()
        .filter(|(_, e)| e % 2 == 1)
        .map(|(p, _)| p)
        .collect()
}

/// `p-tabela-de-primos`: os primos (a, b, c, d) até 30 com a × b = 21, c × d = 10, a × c = 14 e b × d = 15; o único.
fn casa_de_cima_a_esquerda() -> i64 {
    let primos: Vec<i64> = (2..=30).filter(|n| e_primo(*n)).collect();
    let mut solucoes = Vec::new();
    for a in &primos {
        for b in &primos {
            for c in &primos {
                for d in &primos {
                    if a * b == 21 && c * d == 10 && a * c == 14 && b * d == 15 {
                        solucoes.push((*a, *b, *c, *d));
                    }
                }
            }
        }
    }
    assert_eq!(
        solucoes.len(),
        1,
        "a tabela tem solução única: {solucoes:?}"
    );
    solucoes[0].0
}

/// A sequência de `p-soma-dos-fatores`: troca o número pela soma dos seus fatores primos (com repetição) até chegar a um
/// primo. Para num limite de termos para nunca girar sem fim.
fn sequencia(inicio: i64) -> Vec<i64> {
    let mut termos = vec![inicio];
    while !e_primo(*termos.last().expect("termo")) {
        let n = *termos.last().expect("termo");
        termos.push(fatoracao(n).iter().sum());
        assert!(termos.len() < 100, "a sequência de {inicio} não para");
    }
    termos
}

/// Os fatores de `n` como `(primo, vezes)`: o termo seguinte é a soma de `primo × vezes`.
fn parcelas(n: i64) -> Vec<i64> {
    expoentes(&fatoracao(n))
        .iter()
        .map(|(p, e)| p * e)
        .collect()
}

/// A mesma sequência pelos expoentes: o seguinte é a soma de primo × vezes, e para quando só há um primo, uma vez.
fn sequencia_por_expoentes(inicio: i64) -> Vec<i64> {
    let mut termos = vec![inicio];
    loop {
        let n = *termos.last().expect("termo");
        if expoentes(&fatoracao(n)) == [(n, 1)] {
            return termos;
        }
        termos.push(parcelas(n).iter().sum());
        assert!(termos.len() < 100, "a sequência de {inicio} não para");
    }
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Fatoracao(n, alternativas) => erros_sem_valor(
            alternativas
                .iter()
                .filter_map(|t| erro_da_fatoracao(*n, &numeros_do_texto(t))),
        ),
        MenorQuadrado(n, valores) => {
            erros_das_alternativas(&com_erros(valores, |v| erro_do_menor_quadrado(*n, v)))
        }
        SomaDeDoisPrimos => erros_sem_valor(
            PARES_DE_PRIMOS
                .iter()
                .filter_map(|t| par_do_texto(t))
                .filter_map(|(a, b)| erro_do_par_de_primos(a, b)),
        ),
        Regra => vec![],
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Fatoracao(n, alternativas) => {
            confere_enunciado(p, &[&n.to_string()]);
            let itens: Vec<(&str, Vec<i64>, Option<&str>)> = alternativas
                .iter()
                .map(|t| {
                    let fatores = numeros_do_texto(t);
                    let erro = erro_da_fatoracao(*n, &fatores);
                    (*t, fatores, erro)
                })
                .collect();
            // Só a correta tem produto n e só primos, e é a fatoração por divisões sucessivas.
            confere_formulas(p, &itens, |fatores| {
                fatores.iter().product::<i64>() == *n && fatores.iter().all(|f| e_primo(*f))
            });
            let correta = itens.iter().find(|(_, f, _)| *f == fatoracao(*n));
            assert!(
                correta.is_some(),
                "{}: nenhuma alternativa é `fatoracao({n})`",
                p.id
            );
        }
        MenorQuadrado(n, valores) => {
            confere_enunciado(p, &[&n.to_string()]);
            let menor = (1..)
                .map(|k| n * k)
                .find(|m| e_quadrado(*m))
                .expect("existe");
            let alternativas = com_erros(valores, |v| erro_do_menor_quadrado(*n, v));
            confere_alternativas_por(p, &alternativas, |v| *v == menor);
            // O método da aula: n × (primos sem par).
            assert_eq!(menor, n * por_primos_sem_par(*n));
        }
        SomaDeDoisPrimos => {
            confere_gabarito(p, None);
            let itens: Vec<ItemPar> = PARES_DE_PRIMOS
                .iter()
                .map(|t| {
                    let par = par_do_texto(t);
                    (*t, par, par.and_then(|(a, b)| erro_do_par_de_primos(a, b)))
                })
                .collect();
            // Todo par de alternativa soma 51 e tem um número que não é primo; e nenhum par de primos soma 51.
            confere_formulas(p, &itens, |par| match par {
                Some((a, b)) => a + b == SOMA && e_primo(*a) && e_primo(*b),
                None => (2..SOMA).all(|a| !(e_primo(a) && e_primo(SOMA - a))),
            });
            for (a, b) in itens.iter().filter_map(|(_, par, _)| *par) {
                assert_eq!(a + b, SOMA);
                assert!(!(e_primo(a) && e_primo(b)));
            }
        }
        Regra => {
            // Ser quadrado perfeito equivale à afirmação, para todo n de 2 a 2.000; as outras falham em algum n.
            confere_formulas(p, &REGRA, |afirma| {
                (2..=2000).all(|n| afirma(&expoentes(&fatoracao(n))) == e_quadrado(n))
            });
        }
    });
}

/// As práticas novas: o enunciado e a explicação citam o que o teste monta dos dados.
#[test]
fn praticas_nas_explicacoes() {
    let valida = aula_do_curso(ID);
    let perguntas = perguntas_por_id(valida.aula());

    // `p-produto-de-5-a-10`: o produto escrito, os primos contados e os que faltam.
    let p = perguntas["p-produto-de-5-a-10"];
    let numeros: Vec<i64> = (DE..=ATE).collect();
    confere_enunciado(
        p,
        &[
            &format!("os números de {DE} a {ATE}"),
            &unidos(&numeros, " × "),
        ],
    );
    let vezes: Vec<String> = expoentes(&fatores_do_produto(DE, ATE))
        .iter()
        .map(|(p, e)| {
            format!(
                "o {p} aparece {e} {}",
                if *e == 1 { "vez" } else { "vezes" }
            )
        })
        .collect();
    let faltam = primos_sem_par_no_produto(DE, ATE);
    let um_de_cada: Vec<String> = faltam.iter().map(|p| format!("um {p}")).collect();
    let n: i64 = faltam.iter().product();
    for trecho in [
        format!("Nos fatores, {}.", juntar(&vezes, "e")),
        format!(
            "Faltam {}: n = {} = {n}.",
            juntar(&um_de_cada, "e"),
            unidos(&faltam, " × ")
        ),
    ] {
        confere_explicacao_da(p, &trecho);
    }
    // O produto vezes n é mesmo um quadrado perfeito, e nenhum n menor serve.
    assert!(e_quadrado(produto_de(DE, ATE) * n));
    assert!((1..n).all(|m| !e_quadrado(produto_de(DE, ATE) * m)));

    // `ex-quadrado` não entrega o gabarito de `ex-menor-quadrado` (o menor quadrado múltiplo de `NOVO`), nem com
    // ponto de milhar nem sem ele.
    let menor_quadrado = NOVO * menor_para_quadrado(NOVO);
    let com_milhar = format!("{}.{:03}", menor_quadrado / 1000, menor_quadrado % 1000);
    let explicacao = &perguntas["ex-quadrado"].explicacao;
    assert!(
        !explicacao.contains(&menor_quadrado.to_string()) && !explicacao.contains(&com_milhar),
        "ex-quadrado: a explicação entrega {menor_quadrado}, o gabarito de ex-menor-quadrado"
    );

    // `p-soma-dos-fatores`: o exemplo do enunciado e cada passo da explicação.
    let p = perguntas["p-soma-dos-fatores"];
    let exemplo = fatoracao(EXEMPLO);
    confere_enunciado(
        p,
        &[&format!(
            "{EXEMPLO} = {} vira {} = {}",
            unidos(&exemplo, " × "),
            unidos(&exemplo, " + "),
            exemplo.iter().sum::<i64>()
        )],
    );
    let termos = sequencia(INICIO);
    assert_eq!(termos, sequencia_por_expoentes(INICIO), "dois caminhos");
    let mut trechos: Vec<String> = Vec::new();
    for (i, par) in termos.windows(2).enumerate() {
        let (n, seguinte) = (par[0], par[1]);
        let fatores = unidos(&fatoracao(n), " × ");
        if i == 0 {
            // O primeiro passo mostra as parcelas primo × vezes.
            trechos.push(format!(
                "{n} = {fatores} vira {} = {seguinte}",
                unidos(&parcelas(n), " + ")
            ));
        } else {
            trechos.push(format!("{n} = {fatores} vira {seguinte}"));
        }
    }
    let ultimo = *termos.last().expect("termo");
    assert!(e_primo(ultimo));
    trechos.push(format!("vira {ultimo}, que é primo"));
    // A explicação começa pelo gabarito e fecha contando as trocas de 144 até o último termo.
    trechos.push(format!("{} trocas: {} = ", termos.len() - 1, termos[0]));
    trechos.push(format!(
        "De {} até {ultimo} são {} trocas",
        termos[0],
        termos.len() - 1
    ));
    assert!(
        p.explicacao
            .starts_with(&format!("{} trocas:", termos.len() - 1))
    );
    for trecho in trechos {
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
    let produto = |fs: &[i64]| {
        fs.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" × ")
    };

    // Âncora: 180.
    let n = 180;
    let fatores = fatoracao(n);
    let primos = produto(&fatores);
    // A árvore: 180 = 18 × 10, e cada um abre pelo menor primo; o 9 que sobra ainda abre em 3 × 3.
    let (a, b) = (18, 10);
    assert_eq!(a * b, n);
    let (pa, pb) = (fatoracao(a)[0], fatoracao(b)[0]);
    let arvore = format!("{n} = {a} × {b} = {pa} × {} × {pb} × {}", a / pa, b / pb);
    let nove = fatoracao(a / pa);
    assert!(!e_primo(a / pa));
    let nove_em_primos = format!("{} = {}", a / pa, produto(&nove));
    // Os pares e o primo sozinho.
    let exps = expoentes(&fatores);
    let em_pares: Vec<String> = exps
        .iter()
        .filter(|(_, e)| e % 2 == 0)
        .map(|(p, _)| format!("({p} × {p})"))
        .collect();
    let sozinhos = primos_sem_par(n);
    assert_eq!(sozinhos.len(), 1);
    let falta = sozinhos[0];
    let quadrado = n * falta;
    let raiz = (0..).find(|r| r * r == quadrado).expect("quadrado");
    // A escada de divisões.
    let mut escada = Vec::new();
    let mut resto = n;
    while resto > 1 {
        let p = fatoracao(resto)[0];
        escada.push((resto, p, resto / p));
        resto /= p;
    }
    let passos: Vec<String> = escada
        .iter()
        .map(|(x, p, q)| format!("{x} ÷ {p} = {q}"))
        .collect();
    let usados: Vec<i64> = escada.iter().map(|(_, p, _)| *p).collect();
    assert_eq!(usados, fatores, "a escada usa os mesmos primos da árvore");
    let quocientes: Vec<String> = std::iter::once(n)
        .chain(escada.iter().map(|(.., q)| *q))
        .map(|x| x.to_string())
        .collect();
    // Testar os múltiplos: 360, 540 e 720 não são quadrados; o seguinte é.
    let nao_quadrados: Vec<i64> = (2..)
        .map(|k| n * k)
        .take_while(|m| !e_quadrado(*m))
        .collect();
    let primeiro_quadrado = n * (nao_quadrados.len() as i64 + 2);
    assert_eq!(primeiro_quadrado, quadrado);
    // Os divisores: de 0 até o número de vezes, para cada primo.
    let escolhas: Vec<(i64, i64)> = exps.clone();
    let total: i64 = escolhas.iter().map(|(_, e)| e + 1).product();
    assert_eq!(total, divisores(n).len() as i64);
    let entra = |p: i64, e: i64| {
        let vezes = (0..=e).collect::<Vec<_>>();
        format!(
            "O {p} entra {} {}: {} escolhas",
            lista(&vezes, "ou"),
            if e == 1 { "vez" } else { "vezes" },
            e + 1
        )
    };
    let (p2, e2) = escolhas[0];
    let (p3, e3) = escolhas[1];
    let (p5, e5) = escolhas[2];
    assert_eq!(e2 + 1, e3 + 1, "o 3 tem tantas escolhas quanto o 2");
    let produto_das_escolhas = escolhas
        .iter()
        .map(|(_, e)| (e + 1).to_string())
        .collect::<Vec<_>>()
        .join(" × ");
    // Segundo exemplo: 1.001.
    let mil_e_um = 1001;
    assert!([2, 3, 5].iter().all(|p| mil_e_um % p != 0));
    let f1001 = fatoracao(mil_e_um);
    assert_eq!(f1001.len(), 3);
    let (p7, resto_1001) = (f1001[0], mil_e_um / f1001[0]);
    assert_eq!(&f1001[1..], fatoracao(resto_1001));

    confere_falas(
        &falas,
        &[
            format!("{n} = {a} × {b} = {pa} × {} × {pb} × {}", a / pa, b / pb),
            nove_em_primos.clone(),
            format!("{n} = {primos}"),
            format!("Junto em pares: {}", em_pares.join(" e ")),
            format!("{n} × {falta} = {quadrado}, e {quadrado} = {raiz} × {raiz}"),
            format!("{}.", juntar(&passos, "e")),
            format!("foram {}", lista(&usados, "e")),
            format!("Tenho {}: nenhum", lista(&nao_quadrados, "e")),
            format!("{quadrado} = {raiz} × {raiz}, e {quadrado} ÷ {n} = {falta}"),
            entra(p2, e2),
            format!("O {p3} também: {}. O {p5} entra", e3 + 1),
            entra(p5, e5),
            format!("{produto_das_escolhas} = {total} divisores"),
            format!("fatorar {}", com_milhar(mil_e_um)),
            format!("{} ÷ {p7} = {resto_1001}", com_milhar(mil_e_um)),
            format!("{resto_1001} = {}", produto(&f1001[1..])),
            format!("{} = {}", com_milhar(mil_e_um), produto(&f1001)),
            format!("o {NOVO}"),
        ],
    );
    // A revisão traz as peças: 180, 15 (45 ÷ 3, da escada) e 900 (30 × 30).
    assert!(escada.contains(&(45, 3, 15)));
    confere_pecas_da_revisao(aula, &format!("Guarde {n}, {} e {quadrado}", 45 / 3));

    confere_quadro(aula, "q-ancora-1", &format!("{n} × ? = quadrado perfeito"));
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("{n} × {falta} = {quadrado} = {raiz} × {raiz}"),
    );
    confere_quadro(
        aula,
        "q-divisores",
        &format!("divisores de {n}: {produto_das_escolhas} = {total}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{} = {}", com_milhar(mil_e_um), produto(&f1001)),
    );
    confere_quadro(aula, "q-arvore", &format!("{arvore} = {primos}"));
    confere_quadro(
        aula,
        "q-pares",
        &format!("pares: {}; sobra o {falta}", em_pares.join(" e ")),
    );
    confere_quadro(
        aula,
        "q-escada",
        &format!(
            "{}: divide por {}",
            virgulas(&quocientes),
            virgulas(&usados)
        ),
    );
    confere_quadro(
        aula,
        "q-testar",
        &format!(
            "{}: não; {quadrado} = {raiz} × {raiz}",
            virgulas(&nao_quadrados)
        ),
    );
    // Variações: o cubo e a soma 51.
    let k = (1..=1000).find(|k| e_cubo(12 * k)).expect("existe");
    let cubo = 12 * k;
    let lado = (0..).find(|r| r * r * r == cubo).expect("cubo");
    confere_quadro(
        aula,
        "q-var-cubo",
        &format!("cubo: trios → 12 × {k} = {cubo} = {lado} × {lado} × {lado}"),
    );
    let outro = SOMA - 2;
    confere_quadro(
        aula,
        "q-var-51",
        &format!(
            "{SOMA} é ímpar: um primo seria 2, e {outro} = {}",
            produto(&fatoracao(outro))
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "fatore até sobrarem só primos; para quadrado, cada primo um número par de vezes",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "divisores: para cada primo, (vezes + 1) escolhas; multiplique",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-252",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cubo",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-soma-51",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-um-primo-so",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dez-divisores",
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
            ("p-tabela-de-primos", "ref-obmep-2019-n1-q7"),
            ("p-produto-de-5-a-10", "ref-obmep-2025-n1-q16"),
            ("p-soma-dos-fatores", "ref-obm-2024-n1-q4"),
        ],
        5,
    );
}
