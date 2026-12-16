//! `aulas/plantio-de-arvores.json`: contar os intervalos (comprimento ÷ distância) e decidir as pontas (fila com pontas,
//! fila sem pontas, volta, cantos). Tudo sai de `fila` e `volta`, que enumeram os pontos, e do método da aula: intervalos
//! mais 1, menos 1 ou iguais. Figuras com cantos (moldura, quadrado, retângulo, piso) são conjuntos de pontos `(x, y)`
//! contados com `BTreeSet`.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "plantio-de-arvores";

/// As posições `0, passo, 2 × passo, …` até `comp` (ou `None` se `comp` não é múltiplo de `passo`).
fn posicoes(comp: i64, passo: i64) -> Option<Vec<i64>> {
    (comp % passo == 0).then(|| (0..=comp).step_by(passo as usize).collect())
}

/// Os pontos de uma fila de `comp` de `passo` em `passo`, com ou sem as pontas; `None` se a divisão não é exata.
fn fila(comp: i64, passo: i64, pontas: bool) -> Option<usize> {
    posicoes(comp, passo).map(|p| {
        p.iter()
            .filter(|x| pontas || (**x != 0 && **x != comp))
            .count()
    })
}

/// Os pontos de uma volta fechada de `comp` metros, um a cada `passo`: a posição `comp` é a mesma que a `0`.
fn volta(comp: i64, passo: i64) -> Option<usize> {
    posicoes(comp, passo).map(|p| p.iter().map(|x| x % comp).collect::<BTreeSet<_>>().len())
}

/// Os intervalos entre vizinhos de uma lista de posições.
fn intervalos_de(posicoes: &[i64]) -> usize {
    posicoes.windows(2).count()
}

/// Os intervalos entre pontos vizinhos de uma fila de `comp` de `passo` em `passo`.
fn intervalos_da_fila(comp: i64, passo: i64) -> usize {
    intervalos_de(&posicoes(comp, passo).expect("divisão exata"))
}

/// Os pontos `(x, y)` do contorno de um retângulo `largura × altura`, um a cada `passo`.
fn contorno(largura: i64, altura: i64, passo: i64) -> usize {
    let mut pontos = BTreeSet::new();
    for x in posicoes(largura, passo).expect("divisão exata") {
        for y in posicoes(altura, passo).expect("divisão exata") {
            if x == 0 || x == largura || y == 0 || y == altura {
                pontos.insert((x, y));
            }
        }
    }
    pontos.len()
}

/// Os botões de uma moldura quadrada de lado `n` com 2 fileiras de espessura, contados por casa `(linha, coluna)`.
fn moldura(n: i64) -> usize {
    (0..n)
        .flat_map(|r| (0..n).map(move |c| (r, c)))
        .filter(|(r, c)| *r < 2 || *r >= n - 2 || *c < 2 || *c >= n - 2)
        .count()
}

/// Os pontos de encontro de 4 lajotas num piso `largura × altura`: os vértices de dentro, sem as bordas.
fn pinos(largura: i64, altura: i64) -> usize {
    (0..=largura)
        .flat_map(|x| (0..=altura).map(move |y| (x, y)))
        .filter(|(x, y)| 0 < *x && *x < largura && 0 < *y && *y < altura)
        .count()
}

/// Os espaços numa volta de `objetos` objetos: cada objeto tem o seguinte (o último volta ao primeiro).
fn espacos_em_volta(objetos: i64) -> usize {
    (0..objetos)
        .map(|i| (i, (i + 1) % objetos))
        .collect::<BTreeSet<_>>()
        .len()
}

/// O tempo entre o 1º e o último ponto de `pontos` badaladas (ou andares) com `por_intervalo` entre os vizinhos.
fn tempo(pontos: i64, por_intervalo: i64) -> i64 {
    (pontos - 1) * por_intervalo
}

fn como_i64(n: usize) -> i64 {
    i64::try_from(n).expect("cabe em i64")
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-62-metros`: 62 não é múltiplo de 5, e as alternativas dizem números ou que não existe.
    Rua62,
    /// `v-regra`: o número de pontos de cada figura em função de n intervalos.
    Regra,
}
use Especifico::{Regra, Rua62};

/// `v-62-metros`: as alternativas na ordem do JSON, com o erro de cada uma.
const ALTERNATIVAS_62: [(&str, Option<&str>); 5] = [
    ("13", None),
    (
        "Nenhum: 62 não é múltiplo de 5, então não dá para ter árvore nas duas pontas",
        None,
    ),
    ("12", Some("e-intervalos-como-pontos")),
    ("14", None),
    ("12,4", None),
];

/// `v-regra`: cada alternativa como função de n para os três números (fila com pontas, fila sem pontas, volta).
type Triplo = fn(i64) -> (i64, i64, i64);
const REGRA: [(&str, Triplo, Option<&str>); 5] = [
    ("n, n e n", |n| (n, n, n), Some("e-intervalos-como-pontos")),
    (
        "n + 1, n + 1 e n + 1",
        |n| (n + 1, n + 1, n + 1),
        Some("e-pontas-sem-olhar"),
    ),
    ("n, n − 1 e n + 1", |n| (n, n - 1, n + 1), None),
    ("n + 1, n e n − 1", |n| (n + 1, n, n - 1), None),
    ("n + 1, n − 1 e n", |n| (n + 1, n - 1, n), None),
];

fn casos() -> Vec<Linha<Especifico>> {
    // `v-uma-so-distancia`: uma rua de 5 metros, uma árvore a cada 5 metros.
    let (comp, passo) = (5, 5);
    vec![
        // Revisão.
        (
            "r-60-por-5",
            vec!["60", "5"],
            Conta {
                valor: como_i64((1..).take_while(|k| 5 * k <= 60).count()),
                metodo: 60 / 5,
            },
        ),
        (
            "r-marcas-da-regua",
            vec!["0 ao 3"],
            Conta {
                valor: como_i64(fila(3, 1, true).expect("exata")),
                metodo: 3 + 1,
            },
        ),
        (
            "r-espacos-entre-postes",
            vec!["Quatro postes"],
            Conta {
                valor: como_i64(intervalos_de(&[1, 2, 3, 4])),
                metodo: 4 - 1,
            },
        ),
        // Exploração: cerca de 48 metros, um poste a cada 4 metros.
        (
            "ex-intervalos",
            vec!["48", "4"],
            Num {
                valor: como_i64(intervalos_da_fila(48, 4)),
                metodo: 48 / 4,
                erros: vec![],
            },
        ),
        (
            "ex-postes-com-pontas",
            vec!["48", "4", "duas pontas"],
            Num {
                valor: como_i64(fila(48, 4, true).expect("exata")),
                metodo: 48 / 4 + 1,
                erros: vec![("e-intervalos-como-pontos", 48 / 4)],
            },
        ),
        (
            "ex-postes-em-volta",
            vec!["48", "4", "volta"],
            Num {
                valor: como_i64(volta(48, 4).expect("exata")),
                metodo: 48 / 4,
                // Trata a volta como fila com as pontas.
                erros: vec![("e-pontas-sem-olhar", 48 / 4 + 1)],
            },
        ),
        (
            "ex-comprimento",
            vec!["9 postes", "4 metros"],
            Num {
                valor: (0..=200)
                    .filter(|c| fila(*c, 4, true) == Some(9))
                    .collect::<Vec<_>>()
                    .first()
                    .copied()
                    .expect("existe"),
                metodo: (9 - 1) * 4,
                erros: vec![("e-inverso-sem-menos-um", 9 * 4)],
            },
        ),
        // Variação.
        (
            "v-sem-pontas",
            vec!["60", "5", "sem árvores nas pontas"],
            Num {
                valor: como_i64(fila(60, 5, false).expect("exata")),
                metodo: 60 / 5 - 1,
                erros: vec![
                    ("e-pontas-sem-olhar", 60 / 5 + 1),
                    ("e-intervalos-como-pontos", 60 / 5),
                ],
            },
        ),
        (
            "v-quadrado",
            vec!["5 vasos", "cada canto"],
            Num {
                // Lado com 5 vasos: posições 0 a 4, os da borda de um quadrado 5 × 5.
                valor: como_i64(contorno(4, 4, 1)),
                metodo: 4 * 5 - 4,
                erros: vec![("e-canto-duas-vezes", 4 * 5)],
            },
        ),
        ("v-62-metros", vec!["62", "5"], Proprio(Rua62)),
        (
            "v-uma-so-distancia",
            vec!["5 metros", "sem árvores nas pontas"],
            Num {
                valor: como_i64(fila(comp, passo, false).expect("exata")),
                metodo: comp / passo - 1,
                erros: vec![
                    ("e-pontas-sem-olhar", comp / passo + 1),
                    ("e-intervalos-como-pontos", comp / passo),
                ],
            },
        ),
        (
            "v-badaladas",
            vec!["10 segundos", "2 segundos"],
            Num {
                valor: (1..=100)
                    .filter(|b| tempo(*b, 2) == 10)
                    .collect::<Vec<_>>()
                    .first()
                    .copied()
                    .expect("existe"),
                metodo: 10 / 2 + 1,
                erros: vec![("e-intervalos-como-pontos", 10 / 2)],
            },
        ),
        ("v-regra", vec!["n intervalos"], Proprio(Regra)),
        // Síntese.
        (
            "sv-pista-redonda",
            vec!["360", "24"],
            Num {
                valor: como_i64(volta(360, 24).expect("exata")),
                metodo: 360 / 24,
                erros: vec![("e-pontas-sem-olhar", 360 / 24 + 1)],
            },
        ),
        // Saída.
        (
            "s-ponte",
            vec!["91", "7"],
            Num {
                valor: como_i64(fila(91, 7, true).expect("exata")),
                metodo: 91 / 7 + 1,
                erros: vec![("e-intervalos-como-pontos", 91 / 7)],
            },
        ),
        (
            "s-andares-do-primeiro",
            vec![
                "primeiro ao terceiro andar",
                "primeiro ao nono andar",
                "30 segundos",
            ],
            Num {
                // Do 1º ao 3º andar são 3 andares (2 lances) em 30 segundos; do 1º ao 9º, 9 andares (8 lances).
                valor: (1..=30)
                    .filter(|k| tempo(3, *k) == 30)
                    .map(|k| tempo(9, k))
                    .collect::<Vec<_>>()
                    .first()
                    .copied()
                    .expect("existe"),
                metodo: 30 / (3 - 1) * (9 - 1),
                // Regra de três pelos andares: 30 ÷ 3 = 10 segundos por andar contado, vezes os 9 andares.
                erros: vec![("e-tempo-por-ponto", 30 / 3 * 9)],
            },
        ),
        (
            "s-retangulo",
            vec!["30 metros por 20 metros", "5 metros"],
            Num {
                valor: como_i64(contorno(30, 20, 5)),
                metodo: (30 + 20 + 30 + 20) / 5,
                // Soma os quatro lados com as pontas: 7 + 7 + 5 + 5.
                erros: vec![("e-canto-duas-vezes", 2 * (30 / 5 + 1) + 2 * (20 / 5 + 1))],
            },
        ),
        // Prática.
        (
            "p-moldura",
            vec!["duas fileiras", "9 botões"],
            Num {
                valor: como_i64(moldura(9)),
                metodo: 9 * 9 - 5 * 5,
                erros: vec![("e-canto-duas-vezes", 4 * 2 * 9)],
            },
        ),
        (
            "p-guardanapos",
            vec!["40 pratos"],
            Num {
                // 40 pratos e 40 copos: 80 objetos em volta.
                valor: como_i64(espacos_em_volta(40 + 40)),
                metodo: como_i64(volta(40 + 40, 1).expect("exata")),
                erros: vec![("e-pontas-sem-olhar", 40 + 40 - 1)],
            },
        ),
        (
            "p-pinos",
            vec!["12 metros por 8 metros", "4 lajotas"],
            Num {
                valor: como_i64(pinos(12, 8)),
                metodo: (12 - 1) * (8 - 1),
                // Conta também as bordas: 13 × 9.
                erros: vec![("e-pontas-sem-olhar", (12 + 1) * (8 + 1))],
            },
        ),
    ]
}

/// Os erros dos casos próprios: `v-62-metros` tem um valor com erro (12) e `v-regra`, alternativas sem valor.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        // 62 ÷ 5 = 12 (parte inteira), o número de intervalos tomado como pontos; o 13 é só um distrator.
        Rua62 => vec![(
            "e-intervalos-como-pontos".to_string(),
            Some(inteiro(62 / 5)),
        )],
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    // A regra da moldura também dá 32 para o lado 6 (a conta de lado menos o miolo: 36 − 4).
    assert_eq!(moldura(6), 6 * 6 - 2 * 2);
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Rua62 => {
            assert_eq!(fila(62, 5, true), None, "62 não é múltiplo de 5");
            let textos: Vec<&str> = ALTERNATIVAS_62.iter().map(|(t, _)| *t).collect();
            let (alts, _) = textos_das_alternativas(p, &textos);
            for (a, (texto, erro)) in alts.iter().zip(ALTERNATIVAS_62) {
                assert_eq!(a.erro.as_deref(), erro, "erro de `{texto}`");
            }
            confere_gabarito(p, None);
            // Nenhum número resolve: não existe fila de 62 metros de 5 em 5 com as duas pontas. E "12,4" é 62 ÷ 5.
            confere_distratores(p, |x| {
                x.denominador() == 1 && fila(62, 5, true) == usize::try_from(x.numerador()).ok()
            });
            assert_eq!(numero_do_texto("12,4"), Some(razao(62, 5)));
            confere_explicacao_da(p, "62 ÷ 5 = 12,4");
        }
        Regra => {
            // A conta certa dá os três números de toda figura com n intervalos, de 1 a 20; cada errada falha em
            // algum n.
            confere_formulas(p, &REGRA, |f| {
                (1..=20_i64).all(|n| {
                    let esperado = (
                        como_i64(fila(n, 1, true).expect("exata")),
                        como_i64(fila(n, 1, false).expect("exata")),
                        como_i64(volta(n, 1).expect("exata")),
                    );
                    f(n) == esperado
                })
            });
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 19);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 60 metros, uma árvore a cada 5 metros, com as pontas.
    let (comp, passo) = (60, 5);
    let intervalos = comp / passo;
    assert_eq!(como_i64(intervalos_da_fila(comp, passo)), intervalos);
    let arvores = como_i64(fila(comp, passo, true).expect("exata"));
    assert_eq!((intervalos, arvores), (12, 13));
    // A lista de posições: os múltiplos de 5 até 60, contando o zero.
    let lista = posicoes(comp, passo).expect("exata");
    assert_eq!((lista[0], lista[1], lista[2], lista[12]), (0, 5, 10, 60));
    assert_eq!(como_i64(lista.len()), arvores);
    let sem_pontas = como_i64(fila(comp, passo, false).expect("exata"));
    assert_eq!(sem_pontas, intervalos - 1);
    let em_volta = como_i64(volta(comp, passo).expect("exata"));
    assert_eq!(em_volta, intervalos);

    // Caso pequeno: 15 metros, árvores em 0, 5, 10 e 15.
    let pequeno = posicoes(15, 5).expect("exata");
    assert_eq!(pequeno, [0, 5, 10, 15]);
    assert_eq!(fila(15, 5, true), Some(4));
    let texto_pequeno = |separador_final: &str| {
        let (ultimo, resto) = pequeno.split_last().expect("há pontos");
        format!(
            "{}{separador_final}{ultimo}",
            resto
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    };

    // Caminho inverso: 13 árvores, a cada 5 metros, fila com as pontas.
    let comprimento = (0..=200)
        .find(|c| fila(*c, passo, true) == Some(13))
        .expect("existe");
    assert_eq!(comprimento, comp);
    assert_eq!((arvores - 1) * passo, comp);
    let errado = arvores * passo;
    assert_eq!(errado, 65);

    // Segundo exemplo (tempo): 4 badaladas em 6 segundos.
    let (badaladas, segundos) = (4, 6);
    let intervalos_do_relogio = badaladas - 1;
    let por_intervalo = segundos / intervalos_do_relogio;
    assert_eq!(tempo(badaladas, por_intervalo), segundos);
    assert_eq!(por_intervalo, 2);
    assert_eq!(tempo(7, por_intervalo), 12);
    // 6 ÷ 4 = 1,5: dividir pelos pontos dá um número que não fecha a conta.
    let por_ponto = razao(segundos, badaladas);
    assert_ne!(por_ponto, inteiro(por_intervalo));
    assert!(
        falas.iter().any(|f| cita(f, &por_ponto)),
        "a fala cita 6 ÷ 4"
    );

    confere_falas(
        &falas,
        &[
            format!("{comp} ÷ {passo} = {intervalos}"),
            format!("{intervalos} + 1 = {arvores}"),
            format!("{comp} ÷ {passo} + 1 = {arvores}"),
            format!("{intervalos} − 1 = {sem_pontas}"),
            format!("{em_volta} árvores"),
            format!("({arvores} − 1) × {passo} = {comp}"),
            format!("{arvores} × {passo} = {errado}"),
            format!(
                "São {} intervalos entre as árvores e {} árvores",
                intervalos_de(&pequeno),
                pequeno.len()
            ),
            texto_pequeno(" e "),
            format!("{segundos} ÷ {intervalos_do_relogio} = {por_intervalo}"),
            format!("{segundos} ÷ {badaladas} = "),
            format!("{} × {por_intervalo} = {}", 7 - 1, tempo(7, por_intervalo)),
        ],
    );
    assert_eq!(texto_pequeno(" e "), "0, 5, 10 e 15");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("rua de {comp} metros, árvore a cada {passo} metros, nas duas pontas"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("{comp} ÷ {passo} = {intervalos} intervalos → {arvores} árvores"),
    );
    confere_quadro(
        aula,
        "q-inverso",
        &format!("{arvores} árvores → ({arvores} − 1) × {passo} = {comp} metros"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{badaladas} badaladas, {segundos} segundos: {segundos} ÷ {intervalos_do_relogio} = {por_intervalo}; 7 badaladas: {}",
            tempo(7, por_intervalo)
        ),
    );
    confere_quadro(
        aula,
        "q-caso-pequeno",
        &format!(
            "15 metros: {} → {} intervalos, {} árvores",
            texto_pequeno(", "),
            intervalos_de(&pequeno),
            pequeno.len()
        ),
    );
    confere_quadro(
        aula,
        "q-fila",
        &format!("fila com as pontas: {intervalos} + 1 = {arvores}"),
    );
    confere_quadro(
        aula,
        "q-sem-pontas",
        &format!("sem as pontas: {intervalos} − 1 = {sem_pontas}"),
    );
    confere_quadro(aula, "q-volta", &format!("em volta: {em_volta} árvores"));
    // Variações: quadrado e rua de 62 metros.
    assert_eq!(4 * 5 - 4, como_i64(contorno(4, 4, 1)));
    confere_quadro(
        aula,
        "q-var-quadrado",
        &format!(
            "4 × 5 − 4 = {}: cada canto conta uma vez",
            contorno(4, 4, 1)
        ),
    );
    confere_quadro(aula, "q-var-62", "62 ÷ 5 não é exata: não dá");
    confere_quadro(
        aula,
        "q-sint-1",
        "conte os intervalos: comprimento ÷ distância",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "fila com pontas: +1; sem pontas: −1; volta: igual",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-sem-pontas",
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
            "v-62-metros",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-uma-so-distancia",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-badaladas",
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
            ("p-moldura", "ref-canguru-2022-e-q13"),
            ("p-guardanapos", "ref-obmep-2024-n1-q11"),
            ("p-pinos", "ref-obmep-2024-n1-q9"),
        ],
        5,
    );
}
