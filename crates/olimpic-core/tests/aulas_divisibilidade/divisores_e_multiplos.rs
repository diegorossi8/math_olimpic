//! `aulas/divisores-e-multiplos.json`: listar divisores em pares e contar múltiplos num intervalo. Os divisores saem
//! de `divisores` (testa cada número, em `main.rs`) e o método da aula, os **pares** `a × b = n` com `a ≤ b`, sai de
//! `pares_de` (dois laços, sem dividir). Os múltiplos num intervalo saem da contagem direta e dos quocientes
//! (último − primeiro + 1).

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{RegraDeErro, contagem_de_divisores, e_quadrado};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "divisores-e-multiplos";

/// Os pares (a, b) com a ≤ b e a × b = n, por dois laços (sem usar a divisão).
fn pares_de(n: i64) -> Vec<(i64, i64)> {
    (1..=n)
        .flat_map(|a| (a..=n).map(move |b| (a, b)))
        .filter(|(a, b)| a * b == n)
        .collect()
}

/// O número de divisores pelo método da aula: cada par dá 2, e o par do meio (um quadrado) dá 1.
fn contagem_por_pares(n: i64) -> i64 {
    2 * pares_de(n).len() as i64 - i64::from(e_quadrado(n))
}

/// Os jeitos de arrumar `n` carteiras em fileiras iguais com ao menos `minimo` carteiras por fileira e ao menos `minimo`
/// fileiras: os divisores `d` com `minimo ≤ d ≤ n ÷ minimo`.
fn jeitos(n: i64, minimo: i64) -> Vec<i64> {
    divisores(n)
        .into_iter()
        .filter(|d| *d >= minimo && *d <= n / minimo)
        .collect()
}

/// Quantos múltiplos de `k` há de `a` a `b`, contando um a um.
fn multiplos_entre(k: i64, a: i64, b: i64) -> i64 {
    (a..=b).filter(|n| n % k == 0).count() as i64
}

/// O primeiro e o último quociente `q` com `k × q` no intervalo de `a` a `b`.
fn quocientes(k: i64, a: i64, b: i64) -> (i64, i64) {
    ((a + k - 1) / k, b / k)
}

/// O mesmo número de múltiplos pelos quocientes: último − primeiro + 1.
fn pelos_quocientes(k: i64, a: i64, b: i64) -> i64 {
    let (primeiro, ultimo) = quocientes(k, a, b);
    ultimo - primeiro + 1
}

// As regras de origem dos erros: cada uma devolve (id do erro, o número que a resposta errada diz).

/// `e-conta-pares`: diz o número de pares.
fn so_pares(n: i64) -> (&'static str, i64) {
    ("e-conta-pares", pares_de(n).len() as i64)
}

/// `e-conta-o-par-duas-vezes`: cada par vale 2, inclusive o do meio de um quadrado.
fn par_do_meio_duas_vezes(n: i64) -> (&'static str, i64) {
    ("e-conta-o-par-duas-vezes", 2 * pares_de(n).len() as i64)
}

/// `e-esquece-o-1-e-o-numero`: lista sem o 1 e sem o próprio número.
fn sem_extremos(n: i64) -> (&'static str, i64) {
    let menos_dois = divisores(n).len().saturating_sub(2);
    ("e-esquece-o-1-e-o-numero", menos_dois as i64)
}

/// `e-para-cedo`: para antes do meio e perde o último par.
fn sem_o_ultimo_par(n: i64) -> (&'static str, i64) {
    ("e-para-cedo", 2 * (pares_de(n).len() as i64 - 1))
}

/// A pergunta "quantos divisores tem `n`": o método da aula conta os pares.
fn divisores_de(n: i64, regras: &[RegraDeErro]) -> Caso<Especifico> {
    contagem_de_divisores(n, contagem_por_pares(n), regras)
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-cinco-fileiras`: 72 carteiras em 5 fileiras iguais.
    CincoFileiras,
    /// `v-regra`: quantos divisores tem um número que não é quadrado perfeito.
    Regra,
}
use Especifico::{CincoFileiras, Regra};

/// O número do problema novo da exploração.
const NOVO: i64 = 48;
const CARTEIRAS: i64 = 72;
const FILEIRAS: i64 = 5;
/// `p-liga`: os números da primeira e da última casa (primos).
const VIZINHO_ESQUERDO: i64 = 3;
const VIZINHO_DIREITO: i64 = 5;
/// `ex-com-pelo-menos-5`: no mínimo tantas fileiras e tantas carteiras por fileira.
const MINIMO: i64 = 5;
/// `p-monte-de-bolinhas`: o monte de bolinhas e o maior `n` que a Rita junta.
const MONTE: i64 = 240;
const MAIOR_N: i64 = 99;

/// `v-cinco-fileiras`: as alternativas, na ordem do JSON; `Some(k)` diz "k carteiras por fileira", `None` diz que não há.
const ALTERNATIVAS_FILEIRAS: [(&str, Option<i64>, Option<&str>); 5] = [
    ("12", Some(12), None),
    ("13", Some(13), None),
    ("Nenhum número: 72 não termina em 0 nem em 5", None, None),
    ("14", Some(14), None),
    ("15", Some(15), None),
];

/// Uma alternativa de `v-regra` é uma afirmação sobre `n` e o número `d` dos seus divisores.
type Afirmacao = fn(i64, i64) -> bool;

/// `v-regra`, na ordem do JSON, com o erro de cada uma.
const REGRA: [(&str, Afirmacao, Option<&str>); 5] = [
    ("Ímpar", |_, d| d % 2 == 1, None),
    ("Sempre 2", |_, d| d == 2, None),
    ("Par", |_, d| d % 2 == 0, None),
    ("Igual a N ÷ 2", |n, d| 2 * d == n, None),
    ("Múltiplo de 4", |_, d| d % 4 == 0, None),
];

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão.
        (
            "r-8-vezes-9",
            vec!["8 × 9"],
            Conta {
                valor: (0..9).map(|_| 8).sum(),
                metodo: 8 * 9,
            },
        ),
        (
            "r-72-por-6",
            vec!["72 ÷ 6"],
            Conta {
                valor: (1..=72).find(|q| 6 * q == 72).expect("existe"),
                metodo: 72 / 6,
            },
        ),
        (
            "r-7-vezes-15",
            vec!["7 × 15"],
            Conta {
                valor: (0..15).map(|_| 7).sum(),
                metodo: 7 * 15,
            },
        ),
        // Exploração: o número 48.
        (
            "ex-pares",
            vec!["48"],
            Num {
                valor: pares_de(NOVO).len() as i64,
                metodo: divisores(NOVO)
                    .into_iter()
                    .filter(|d| d * d <= NOVO)
                    .count() as i64,
                erros: vec![],
            },
        ),
        (
            "ex-divisores-de-48",
            vec!["48"],
            divisores_de(NOVO, &[so_pares, sem_extremos]),
        ),
        (
            "ex-com-pelo-menos-5",
            vec!["48"],
            Num {
                valor: jeitos(NOVO, MINIMO).len() as i64,
                // Cada par com o menor ≥ 5 dá 2 jeitos (o menor ou o maior por fileira), e um par de iguais dá 1.
                metodo: pares_de(NOVO)
                    .iter()
                    .filter(|(a, _)| *a >= MINIMO)
                    .map(|(a, b)| if a == b { 1 } else { 2 })
                    .sum(),
                erros: vec![(
                    "e-conta-pares",
                    pares_de(NOVO).iter().filter(|(a, _)| *a >= MINIMO).count() as i64,
                )],
            },
        ),
        (
            "ex-multiplos-de-6",
            vec!["6", "50", "150"],
            Num {
                valor: multiplos_entre(6, 50, 150),
                metodo: pelos_quocientes(6, 50, 150),
                erros: vec![("e-esquece-o-mais-1", {
                    let (primeiro, ultimo) = quocientes(6, 50, 150);
                    ultimo - primeiro
                })],
            },
        ),
        // Variação.
        (
            "v-divisores-de-90",
            vec!["90"],
            divisores_de(90, &[so_pares]),
        ),
        (
            "v-quadrado",
            vec!["36"],
            divisores_de(36, &[par_do_meio_duas_vezes]),
        ),
        ("v-cinco-fileiras", vec!["72", "5"], Proprio(CincoFileiras)),
        ("v-primo", vec!["37"], divisores_de(37, &[sem_extremos])),
        (
            "v-seis-divisores",
            vec!["6 divisores"],
            Num {
                valor: (1..=500)
                    .find(|n| divisores(*n).len() == 6)
                    .expect("existe"),
                metodo: (1..=500)
                    .find(|n| contagem_por_pares(*n) == 6)
                    .expect("existe"),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["N"], Proprio(Regra)),
        // Síntese.
        (
            "sv-divisores-de-100",
            vec!["100"],
            divisores_de(100, &[par_do_meio_duas_vezes, so_pares]),
        ),
        // Saída.
        (
            "s-divisores-de-84",
            vec!["84"],
            divisores_de(84, &[so_pares, sem_o_ultimo_par]),
        ),
        (
            "s-multiplos-de-8",
            vec!["8", "30", "130"],
            Num {
                valor: multiplos_entre(8, 30, 130),
                metodo: pelos_quocientes(8, 30, 130),
                erros: vec![("e-esquece-o-mais-1", {
                    let (primeiro, ultimo) = quocientes(8, 30, 130);
                    ultimo - primeiro
                })],
            },
        ),
        (
            "s-64-mudas",
            vec!["64"],
            divisores_de(64, &[par_do_meio_duas_vezes]),
        ),
        // Prática.
        (
            "p-liga",
            vec![],
            Num {
                // O menor número, diferente dos vizinhos, que tem um divisor maior que 1 em comum com cada um.
                valor: (2..=100)
                    .filter(|n| *n != VIZINHO_ESQUERDO && *n != VIZINHO_DIREITO)
                    .find(|n| {
                        tem_divisor_comum(*n, VIZINHO_ESQUERDO)
                            && tem_divisor_comum(*n, VIZINHO_DIREITO)
                    })
                    .expect("existe"),
                // Os vizinhos são primos: o do meio é múltiplo dos dois, e o menor é o menor múltiplo comum diferente deles.
                metodo: (1..)
                    .map(|k| k * VIZINHO_ESQUERDO)
                    .find(|m| {
                        m % VIZINHO_DIREITO == 0 && *m != VIZINHO_ESQUERDO && *m != VIZINHO_DIREITO
                    })
                    .expect("existe"),
                erros: vec![],
            },
        ),
        (
            "p-encadeado",
            vec!["21"],
            Num {
                valor: encadeados(21).len() as i64,
                metodo: encadeados_por_multiplicadores(21),
                // Testa só o primeiro número igual a 1.
                erros: vec![(
                    "e-para-cedo",
                    encadeados(21).iter().filter(|(a, ..)| *a == 1).count() as i64,
                )],
            },
        ),
        (
            "p-monte-de-bolinhas",
            vec!["240", "99"],
            Num {
                // Juntar n ao monte e repartir o total em grupos de n, sem sobra.
                valor: (1..=MAIOR_N).filter(|n| (MONTE + n) % n == 0).count() as i64,
                // O total só se reparte se n dividir o monte (n divide n): os divisores do monte até o limite.
                metodo: divisores(MONTE)
                    .into_iter()
                    .filter(|d| *d <= MAIOR_N)
                    .count() as i64,
                // Esquece o divisor 1 (o n = 1 também divide).
                erros: vec![(
                    "e-esquece-o-1-e-o-numero",
                    divisores(MONTE)
                        .into_iter()
                        .filter(|d| *d > 1 && *d <= MAIOR_N)
                        .count() as i64,
                )],
            },
        ),
    ]
}

/// `a` e `b` têm um divisor comum maior que 1 (olhando as listas de divisores).
fn tem_divisor_comum(a: i64, b: i64) -> bool {
    let de_b = divisores(b);
    divisores(a).into_iter().any(|d| d > 1 && de_b.contains(&d))
}

/// As ternas (a, b, c) com a < b < c, a + b + c = soma, a divisor de b e b divisor de c, por força bruta.
fn encadeados(soma: i64) -> Vec<(i64, i64, i64)> {
    let mut ternas = Vec::new();
    for a in 1..soma {
        for b in a + 1..soma {
            for c in b + 1..soma {
                if a + b + c == soma && b % a == 0 && c % b == 0 {
                    ternas.push((a, b, c));
                }
            }
        }
    }
    ternas
}

/// O mesmo número de ternas por multiplicadores: b = a × m e c = b × r (m e r ≥ 2), com a × (1 + m + m × r) = soma.
fn encadeados_por_multiplicadores(soma: i64) -> i64 {
    let mut n = 0;
    for a in 1..=soma {
        for m in 2..=soma {
            for r in 2..=soma {
                if a * (1 + m + m * r) == soma {
                    n += 1;
                }
            }
        }
    }
    n
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        CincoFileiras => erros_da_tabela(&ALTERNATIVAS_FILEIRAS),
        Regra => erros_da_tabela(&REGRA),
    }
}

/// Os pares de `n` escritos como a aula os fala: `1 × 72, 2 × 36 e 8 × 9` (com `ultimo` "e") ou só com vírgulas (`""`).
fn pares_escritos(n: i64, ultimo: &str) -> String {
    let pares: Vec<String> = pares_de(n)
        .iter()
        .map(|(a, b)| format!("{a} × {b}"))
        .collect();
    if ultimo.is_empty() {
        virgulas(&pares)
    } else {
        juntar(&pares, ultimo)
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        CincoFileiras => {
            // 72 não é múltiplo de 5: nenhuma quantidade por fileira serve, e só "Nenhum" é correta.
            assert_ne!(CARTEIRAS % FILEIRAS, 0);
            confere_gabarito(p, None);
            let itens: Vec<(&str, Option<i64>, Option<&str>)> = ALTERNATIVAS_FILEIRAS.to_vec();
            confere_formulas(p, &itens, |por_fileira| match por_fileira {
                Some(k) => FILEIRAS * k == CARTEIRAS,
                None => (1..=CARTEIRAS).all(|k| FILEIRAS * k != CARTEIRAS),
            });
        }
        Regra => {
            // Vale para todo não quadrado de 2 a 500; cada errada falha em algum.
            confere_formulas(p, &REGRA, |afirma| {
                (2..=500)
                    .filter(|n| !e_quadrado(*n))
                    .all(|n| afirma(n, divisores(n).len() as i64))
            });
        }
    });
    // As explicações citam a lista de pares que o teste monta dos dados.
    let perguntas = perguntas_por_id(valida.aula());
    // `p-liga`: o enunciado cita os vizinhos (primos) e a explicação diz o múltiplo dos dois.
    assert!(divisores(VIZINHO_ESQUERDO).len() == 2 && divisores(VIZINHO_DIREITO).len() == 2);
    let liga = perguntas["p-liga"];
    confere_enunciado(
        liga,
        &[
            &format!("o número {VIZINHO_ESQUERDO}"),
            &format!("o número {VIZINHO_DIREITO}"),
        ],
    );
    for trecho in [
        format!("múltiplo de {VIZINHO_ESQUERDO} e de {VIZINHO_DIREITO}"),
        format!("O menor é {}.", VIZINHO_ESQUERDO * VIZINHO_DIREITO),
    ] {
        confere_explicacao_da(liga, &trecho);
    }
    // `p-monte-de-bolinhas`: a explicação lista os divisores do monte até o limite.
    let abaixo: Vec<i64> = divisores(MONTE)
        .into_iter()
        .filter(|d| *d <= MAIOR_N)
        .collect();
    let lista_do_monte = lista(&abaixo, "e");
    confere_explicacao_da(
        perguntas["p-monte-de-bolinhas"],
        format!("{lista_do_monte}: são {} valores", abaixo.len()),
    );
    // `ex-com-pelo-menos-5`: os jeitos que a explicação cita, com a quantidade de fileiras de cada um.
    let jeitos_5 = jeitos(NOVO, MINIMO);
    let fileiras: Vec<i64> = jeitos_5.iter().map(|d| NOVO / d).collect();
    let dito = format!(
        "Servem {} carteiras por fileira, que dão {} fileiras",
        lista(&jeitos_5, "e"),
        lista(&fileiras, "e")
    );
    confere_explicacao_da(perguntas["ex-com-pelo-menos-5"], &dito);
    for (id, n) in [
        ("ex-pares", NOVO),
        ("v-divisores-de-90", 90),
        ("v-quadrado", 36),
        ("sv-divisores-de-100", 100),
        ("s-divisores-de-84", 84),
        ("s-64-mudas", 64),
    ] {
        let esperado = pares_escritos(n, "e");
        confere_explicacao_da(perguntas[id], &esperado);
    }
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 15);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 72 carteiras.
    let n = CARTEIRAS;
    let pares = pares_de(n);
    let todos = divisores(n);
    assert_eq!(2 * pares.len(), todos.len(), "cada par dá dois divisores");
    // O meio: o maior menor-divisor cujo quadrado cabe em n; o seguinte já passa.
    let (ultimo_menor, par_do_ultimo) = *pares.last().expect("pares");
    assert!(ultimo_menor * ultimo_menor <= n && (ultimo_menor + 1) * (ultimo_menor + 1) > n);
    // Quem para no 6 (o penúltimo par) perde o par do fim e acha 2 divisores a menos.
    let (parou_em, _) = pares[pares.len() - 2];
    assert_eq!(parou_em, 6);
    let achados = 2 * (pares.len() as i64 - 1);
    assert_eq!(achados, 10);
    // Os pares ligam a revisão: 8 × 9 = 72 e 6 × 12 = 72, e 7 × 15 = 105 abre os múltiplos.
    assert!(pares.contains(&(8, 9)) && pares.contains(&(6, n / 6)));
    // A incógnita variada: no mínimo 3 fileiras e 3 carteiras por fileira.
    let servem = jeitos(n, 3);
    let fora: Vec<i64> = todos
        .iter()
        .copied()
        .filter(|d| !servem.contains(d))
        .collect();
    // Segundo exemplo: múltiplos de 7 de 100 a 200.
    let (k, a, b) = (7, 100, 200);
    let (primeiro, ultimo) = quocientes(k, a, b);
    let quantos = multiplos_entre(k, a, b);
    assert_eq!(quantos, ultimo - primeiro + 1);

    confere_falas(
        &falas,
        &[
            format!("Os pares são {}.", pares_escritos(n, "e")),
            format!("São {} pares, e cada par tem dois divisores", pares.len()),
            format!("{} × 2 = {}", pares.len(), todos.len()),
            format!(
                "{ultimo_menor} × {ultimo_menor} = {} ainda cabe em {n}",
                ultimo_menor * ultimo_menor
            ),
            format!(
                "{} × {} = {} já passa",
                ultimo_menor + 1,
                ultimo_menor + 1,
                (ultimo_menor + 1) * (ultimo_menor + 1)
            ),
            format!("Então testo de 1 a {ultimo_menor}"),
            format!("maior que {ultimo_menor} já apareceu"),
            format!(
                "quem para no {parou_em} perde o par {ultimo_menor} × {par_do_ultimo} e acha {achados} divisores, em vez de {}",
                todos.len()
            ),
            format!("Conferindo: {}", lista(&todos, "e")),
            format!("São {} números", todos.len()),
            format!("Servem {}", lista(&servem, "e")),
            format!("são {} jeitos", servem.len()),
            format!("Ficam de fora {}", lista(&fora, "e")),
            format!("múltiplos de {k} há de {a} a {b}"),
            format!(
                "O primeiro é {k} × {primeiro} = {}, e o último é {k} × {ultimo} = {}",
                k * primeiro,
                k * ultimo
            ),
            format!("Os quocientes vão de {primeiro} a {ultimo}"),
            format!("{ultimo} − {primeiro} + 1 = {quantos}"),
            format!("o {NOVO}"),
        ],
    );
    // A revisão guarda as peças: 72, 12 e 105.
    confere_pecas_da_revisao(aula, &format!("Guarde {n}, {} e {}", n / 6, k * primeiro));

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{n} carteiras em fileiras iguais: quantos jeitos?"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("{} divisores → {} jeitos", todos.len(), todos.len()),
    );
    confere_quadro(
        aula,
        "q-pelo-menos-3",
        &format!(
            "pelo menos 3 e 3: {} → {} jeitos",
            virgulas(&servem),
            servem.len()
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{k} × {primeiro} = {} até {k} × {ultimo} = {} → {ultimo} − {primeiro} + 1 = {quantos}",
            k * primeiro,
            k * ultimo
        ),
    );
    confere_quadro(aula, "q-pares", &pares_escritos(n, ""));
    confere_quadro(
        aula,
        "q-ate-8",
        &format!(
            "{ultimo_menor} × {ultimo_menor} = {} cabe; {} × {} = {} passa: teste de 1 a {ultimo_menor}",
            ultimo_menor * ultimo_menor,
            ultimo_menor + 1,
            ultimo_menor + 1,
            (ultimo_menor + 1) * (ultimo_menor + 1)
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "parar no {parou_em} perde {ultimo_menor} × {par_do_ultimo}: só {achados} divisores"
        ),
    );
    confere_quadro(
        aula,
        "q-conferir",
        &format!("{}: {} divisores", virgulas(&todos), todos.len()),
    );
    // Variações: o quadrado e o primo.
    let quadrado = 36;
    let (meio, _) = *pares_de(quadrado).last().expect("pares");
    assert_eq!(meio * meio, quadrado);
    confere_quadro(
        aula,
        "q-var-quadrado",
        &format!(
            "{quadrado}: {meio} × {meio} conta uma vez → {}",
            divisores(quadrado).len()
        ),
    );
    let primo = 37;
    assert_eq!(pares_de(primo), [(1, primo)]);
    confere_quadro(
        aula,
        "q-var-primo",
        &format!("{primo}: 1 × {primo} → {}", divisores(primo).len()),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "divisores em pares: pare quando o par se repete; no quadrado, o do meio conta uma vez",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "múltiplos num intervalo: último quociente − primeiro + 1",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-divisores-de-90",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quadrado",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cinco-fileiras",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-primo",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-seis-divisores",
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
            ("p-liga", "ref-obmep-2024-n1-f2-q4"),
            ("p-encadeado", "ref-opm-2022-q4"),
            ("p-monte-de-bolinhas", "ref-obm-2025-n1-q1"),
        ],
        5,
    );
}
