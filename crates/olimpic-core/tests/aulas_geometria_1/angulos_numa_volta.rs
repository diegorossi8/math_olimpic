//! `aulas/angulos-numa-volta.json`: a volta inteira, a meia-volta e o ângulo reto, no relógio, em rodas com pontos
//! igualmente espaçados e em giros de um quarto de volta. Os ângulos **saem de pontos no plano** (o relógio e a roda são
//! pontos numa circunferência, e o ângulo é medido com `atan2`); a regra da aula (espaços × 30, `min(k, n − k) × 360 ÷
//! n`) é o segundo caminho. Os erros saem da regra de cada um: contar as marcas em vez dos espaços, tomar o lado maior e
//! tomar 180 como a volta.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use crate::{ORIGEM, angulo, angulo_medido, inteiro_exato, ponto_da_volta};
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "angulos-numa-volta";

const MARCAS: &str = "e-conta-marcas";
const MAIOR: &str = "e-lado-maior";
const MEIA: &str = "e-volta-de-180";
const TROCA: &str = "e-sentido-trocado";

// ---------------------------------------------------------------------------------------------------------------
// O relógio, a roda, os giros e o disco
// ---------------------------------------------------------------------------------------------------------------

/// O menor ângulo entre os ponteiros às `h` horas em ponto: o dos minutos aponta o 12 (em cima, a 90 graus) e o das
/// horas está `h` espaços de 30 graus adiante, no sentido dos ponteiros.
fn relogio(h: i64) -> i64 {
    let minutos = ponto_da_volta(90.0);
    let horas = ponto_da_volta(90.0 - 30.0 * h as f64);
    angulo(horas, ORIGEM, minutos)
}

/// A cabine `i` (de 1 a `n`, em ordem) de uma roda de `n` cabines igualmente espaçadas em volta da origem.
fn cabine(n: i64, i: i64) -> (f64, f64) {
    ponto_da_volta(360.0 * (i - 1) as f64 / n as f64)
}

/// O ângulo, no centro, entre as cabines `i` e `j` de uma roda de `n`, sem arredondar.
fn roda_medida(n: i64, i: i64, j: i64) -> f64 {
    angulo_medido(cabine(n, i), ORIGEM, cabine(n, j))
}

/// Como [`roda_medida`], inteiro: só vale quando o ângulo é inteiro.
fn roda(n: i64, i: i64, j: i64) -> i64 {
    angulo(cabine(n, i), ORIGEM, cabine(n, j))
}

/// Os espaços do menor e do maior lado entre as marcas `i` e `j` de `n` igualmente espaçadas (numeradas de 1 a `n`).
fn lados(n: i64, i: i64, j: i64) -> (i64, i64) {
    let d = (j - i).rem_euclid(n);
    (d.min(n - d), d.max(n - d))
}

/// O relógio é uma roda de 12 marcas: o 12 é a marca 12 e a hora `h` é a marca `h`.
fn marcas_do_relogio(h: i64) -> (i64, i64, i64) {
    (12, 12, h)
}

/// O que a regra de origem de cada erro diz para as marcas `i` e `j` de `n`.
fn erro_de(id: &str, n: i64, i: i64, j: i64) -> f64 {
    let (menor, maior) = lados(n, i, j);
    let espaco = 360.0 / n as f64;
    match id {
        // Conta as marcas do lado menor (os espaços mais 1) em vez dos espaços.
        MARCAS => (menor + 1) as f64 * espaco,
        // Fica com o lado maior.
        MAIOR => maior as f64 * espaco,
        // Toma 180 como a volta: cada espaço é 180 ÷ n.
        MEIA => menor as f64 * 180.0 / n as f64,
        _ => panic!("erro desconhecido: {id}"),
    }
}

/// Os erros de uma pergunta sobre as marcas `i` e `j` de `n`: cada id com o valor que a regra dá.
fn erros_das_marcas(ids: &[&'static str], n: i64, i: i64, j: i64) -> Erros {
    ids.iter()
        .map(|id| (*id, inteiro_exato(erro_de(id, n, i, j))))
        .collect()
}

/// O método da aula: o menor lado, em espaços, vezes os graus de um espaço.
fn pelos_espacos(n: i64, i: i64, j: i64) -> i64 {
    inteiro_exato(lados(n, i, j).0 as f64 * 360.0 / n as f64)
}

/// Uma pergunta de hora: o ângulo medido e o método `min(30 × h, 360 − 30 × h)`.
fn caso_relogio(h: i64, ids: &[&'static str]) -> Caso<Especifico> {
    let (n, i, j) = marcas_do_relogio(h);
    Num {
        valor: relogio(h),
        metodo: (30 * h).min(360 - 30 * h),
        erros: erros_das_marcas(ids, n, i, j),
    }
}

/// Uma pergunta de ângulo entre as cabines `i` e `j` de uma roda de `n`.
fn caso_roda(n: i64, i: i64, j: i64, ids: &[&'static str]) -> Caso<Especifico> {
    Num {
        valor: roda(n, i, j),
        metodo: pelos_espacos(n, i, j),
        erros: erros_das_marcas(ids, n, i, j),
    }
}

/// Uma ordem de giro: um quarto de volta para a direita (sentido dos ponteiros) ou para a esquerda.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ordem {
    Direita,
    Esquerda,
}
use Ordem::{Direita as D, Esquerda as E};

const DIRECOES: [&str; 4] = ["norte", "leste", "sul", "oeste"];
const NORTE: usize = 0;
const LESTE: usize = 1;
const SUL: usize = 2;
const OESTE: usize = 3;

/// Gira o vetor de direção (norte = (0, 1)) com (x, y) → (y, −x) para a direita e (−y, x) para a esquerda; devolve o
/// índice em `DIRECOES`.
fn virar(inicio: usize, ordens: &[Ordem]) -> usize {
    let vetores: [(i64, i64); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let mut v = vetores[inicio];
    for ordem in ordens {
        v = match ordem {
            D => (v.1, -v.0),
            E => (-v.1, v.0),
        };
    }
    vetores.iter().position(|w| *w == v).expect("direção")
}

/// O método da aula: (direitas − esquerdas) módulo 4.
fn virar_pelas_contas(inicio: usize, ordens: &[Ordem]) -> usize {
    let direitas = ordens.iter().filter(|o| **o == D).count() as i64;
    let esquerdas = ordens.len() as i64 - direitas;
    (inicio as i64 + direitas - esquerdas).rem_euclid(4) as usize
}

/// As mesmas ordens com direita e esquerda trocadas: a regra de origem de `e-sentido-trocado`.
fn trocadas(ordens: &[Ordem]) -> Vec<Ordem> {
    ordens.iter().map(|o| if *o == D { E } else { D }).collect()
}

/// Os pares de posições que dois pontos de uma volta de 12 marcas podem ocupar depois de girar juntos de 0 a 11 marcas
/// (o 12 é a marca 12), partindo das marcas `a` e `b`.
fn disco(a: i64, b: i64) -> BTreeSet<(i64, i64)> {
    (0..12)
        .map(|k| ((a - 1 + k) % 12 + 1, (b - 1 + k) % 12 + 1))
        .collect()
}

/// O par (primeiro, segundo) pode ser a nova posição de duas pessoas que começaram em `inicio` e andaram juntas.
fn aparece_na_mesa(inicio: (i64, i64), par: (i64, i64)) -> bool {
    disco(inicio.0, inicio.1).contains(&par)
}

/// Alguma fatia de `abertura` graus, com a ponta no centro e uma borda num raio, de uma roda de `n` raios igualmente
/// espaçados mostra exatamente `raios` raios, um em cada borda. O raio `j` fica a `j × 360 ÷ n` graus; escala-se tudo
/// por `n` para ficar em inteiros: o raio `j` a `j × 360` e a outra borda a `abertura × n`.
fn janela(n: i64, abertura: i64, raios: i64) -> bool {
    let borda = abertura * n;
    let dentro: Vec<i64> = (0..n).filter(|j| j * 360 <= borda).collect();
    let raio_na_borda = (0..n).any(|j| j * 360 == borda);
    raio_na_borda && dentro.len() as i64 == raios
}

#[test]
fn as_medidas_e_as_buscas_acham_o_que_se_espera() {
    assert_eq!(relogio(3), 90);
    assert_eq!(relogio(6), 180);
    assert_eq!(relogio(12 - 1), 30);
    assert_eq!(roda(12, 1, 2), 30);
    assert_eq!(roda(20, 1, 8), 126);
    assert_eq!(roda(20, 1, 15), 108);
    // A roda de 7 não tem ângulo inteiro entre vizinhas: a medida sem arredondar mostra isso.
    assert!((roda_medida(7, 1, 2) - 360.0 / 7.0).abs() < 1e-9);
    assert_eq!(lados(12, 12, 4), (4, 8));
    assert_eq!(virar(NORTE, &[D]), LESTE);
    assert_eq!(virar(NORTE, &[E]), OESTE);
    assert_eq!(virar(SUL, &[D, D]), NORTE);
    assert_eq!(disco(1, 5).len(), 12);
    assert!(janela(12, 120, 5) && !janela(12, 120, 4) && !janela(10, 120, 4));
}

// ---------------------------------------------------------------------------------------------------------------
// Dados das perguntas
// ---------------------------------------------------------------------------------------------------------------

/// A roda-gigante da exploração.
const CABINES: i64 = 20;
/// A roda-gigante do segundo exemplo e o carrossel da saída.
const CABINES_EXEMPLO: i64 = 24;
const CAVALINHOS: i64 = 36;
/// A âncora: às 4 horas em ponto; o caminho inverso pede 150 graus.
const ANCORA: i64 = 4;
const INVERSO: i64 = 150;
/// A fatia de `p-raios`: 120 graus com 5 raios.
const FATIA: i64 = 120;
const RAIOS_NA_FATIA: i64 = 5;
/// As cadeiras de Bia e de Caio em `p-mesa`.
const BIA_E_CAIO: (i64, i64) = (2, 9);

const ROBO: [Ordem; 3] = [D, D, D];
const GIROS: [Ordem; 7] = [D, E, E, D, E, E, E];

/// Uma alternativa de giro: o texto, a direção que ela diz (`None` para "Para o nordeste") e o erro.
type ItemDeGiro = (&'static str, Option<usize>, Option<&'static str>);

/// `v-robo`, na ordem do JSON.
const ALTERNATIVAS_DO_ROBO: [ItemDeGiro; 5] = [
    ("Para o leste", Some(LESTE), Some(TROCA)),
    ("Para o sul", Some(SUL), None),
    ("Para o oeste", Some(OESTE), None),
    ("Para o norte", Some(NORTE), None),
    ("Para o nordeste", None, None),
];

/// `p-giros`, na ordem do JSON: "Para o mesmo lado do começo" é o leste.
const ALTERNATIVAS_DOS_GIROS: [ItemDeGiro; 5] = [
    ("Para o norte", Some(NORTE), Some(TROCA)),
    ("Para o oeste", Some(OESTE), None),
    ("Para o mesmo lado do começo", Some(LESTE), None),
    ("Para o nordeste", None, None),
    ("Para o sul", Some(SUL), None),
];

/// `v-quarenta-e-cinco`, na ordem do JSON: (texto, a hora que diz ou `None` para "Nenhuma...", erro).
const ALTERNATIVAS_DOS_45: [ItemSemSolucao; 5] = [
    ("1 hora", Some(1), None),
    ("2 horas", Some(2), None),
    ("3 horas", Some(3), None),
    (
        "Nenhuma: em hora em ponto o ângulo é múltiplo de 30",
        None,
        None,
    ),
    ("9 horas", Some(9), None),
];

/// `p-mesa`, na ordem do JSON: (texto, o par, erro). "3 e 11" tem 8 espaços: as 8 cadeiras de 2 a 9.
const ALTERNATIVAS_DA_MESA: [(&str, (i64, i64), Option<&str>); 5] = [
    ("Bia na 4 e Caio na 11", (4, 11), None),
    ("Bia na 3 e Caio na 11", (3, 11), Some(MARCAS)),
    ("Bia na 5 e Caio na 11", (5, 11), None),
    ("Bia na 6 e Caio na 11", (6, 11), None),
    ("Bia na 1 e Caio na 10", (1, 10), None),
];

/// A fórmula de uma alternativa de `v-regra`: o ângulo, dados `n` e `k`.
type FormulaDaRoda = fn(f64, f64) -> f64;

/// `v-regra`, na ordem do JSON: (texto, a fórmula, erro).
const REGRA: [(&str, FormulaDaRoda, Option<&str>); 5] = [
    (
        "360 ÷ N × (K + 1)",
        |n, k| 360.0 / n * (k + 1.0),
        Some(MARCAS),
    ),
    ("360 ÷ N × K", |n, k| 360.0 / n * k, None),
    ("360 × K", |_, k| 360.0 * k, None),
    ("180 ÷ N × K", |n, k| 180.0 / n * k, Some(MEIA)),
    (
        "360 − 360 ÷ N × K",
        |n, k| 360.0 - 360.0 / n * k,
        Some(MAIOR),
    ),
];

/// A direção que o texto "Para o ..." diz (`None` se não é uma das quatro).
fn direcao_do_texto(texto: &str) -> Option<usize> {
    DIRECOES.iter().position(|d| texto == format!("Para o {d}"))
}

/// O menor `k` de 1 a `n − 1` com ângulo reto entre a cabine 1 e a cabine `1 + k` de uma roda de `n`. Há dois, um de
/// cada lado da volta (`k` e `n − k`), e o teste confere que são só esses.
fn espacos_do_angulo_reto(n: i64) -> i64 {
    let ks: Vec<i64> = (1..n).filter(|k| roda(n, 1, 1 + k) == 90).collect();
    assert_eq!(ks.len(), 2, "um ângulo reto de cada lado: {ks:?}");
    assert_eq!(ks[0] + ks[1], n);
    ks[0]
}

/// O único `n` de 3 a 100 com o ângulo entre as cabines vizinhas igual a `graus`.
fn cabines_do_angulo_entre_vizinhas(graus: f64) -> i64 {
    so_um(
        (3..=100)
            .filter(|n| (roda_medida(*n, 1, 2) - graus).abs() < 1e-9)
            .collect(),
    )
}

/// O único `n` de 3 a 100 que serve a `janela(n, FATIA, RAIOS_NA_FATIA)`.
fn raios_da_roda() -> i64 {
    so_um(
        (3..=100)
            .filter(|n| janela(*n, FATIA, RAIOS_NA_FATIA))
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: as múltiplas escolhas de texto.
enum Especifico {
    /// `v-robo`: o robô vira à direita 3 vezes.
    Robo,
    /// `v-quarenta-e-cinco`: nenhuma hora em ponto dá 45 graus.
    QuarentaECinco,
    /// `v-regra`: o ângulo entre cabines separadas por K espaços.
    Regra,
    /// `p-giros`: as 7 ordens da Lia.
    Giros,
    /// `p-mesa`: onde Bia e Caio podem estar depois de andar juntos.
    Mesa,
}
use Especifico::{Giros, Mesa, QuarentaECinco, Regra, Robo};

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão: as peças da exposição. O segundo caminho é uma medida no relógio ou na roda.
        (
            "r-360-por-12",
            vec!["360 ÷ 12"],
            Caso::Conta {
                valor: 360 / 12,
                metodo: roda(12, 1, 2),
            },
        ),
        (
            "r-8-vezes-30",
            vec!["8 × 30"],
            Caso::Conta {
                valor: 8 * 30,
                // Os 8 espaços do outro lado do 4 completam o que falta para a volta.
                metodo: 360 - relogio(ANCORA),
            },
        ),
        (
            "r-360-por-24",
            vec!["360 ÷ 24"],
            Caso::Conta {
                valor: 360 / CABINES_EXEMPLO,
                metodo: roda(CABINES_EXEMPLO, 1, 2),
            },
        ),
        // Exploração: uma roda-gigante de 20 cabines.
        (
            "ex-entre-vizinhas",
            vec!["duas cabines vizinhas"],
            caso_roda(CABINES, 1, 2, &[MEIA]),
        ),
        (
            "ex-cabine-8",
            vec!["cabine 1", "cabine 8"],
            caso_roda(CABINES, 1, 8, &[MARCAS]),
        ),
        (
            "ex-cabine-15",
            vec!["cabine 1", "cabine 15"],
            caso_roda(CABINES, 1, 15, &[MAIOR, MARCAS]),
        ),
        (
            "ex-angulo-reto",
            vec!["cabine 1", "menor número de espaços", "ângulo reto"],
            {
                let k = espacos_do_angulo_reto(CABINES);
                Num {
                    valor: k,
                    // O método: 90 ÷ 18 espaços.
                    metodo: 90 / roda(CABINES, 1, 2),
                    // Contar as cabines de 1 até a 1 + k, e não os espaços.
                    erros: vec![(MARCAS, (1..=1 + k).count() as i64)],
                }
            },
        ),
        // Variação.
        (
            "v-duas-horas",
            vec!["2 horas"],
            caso_relogio(2, &[MARCAS, MAIOR]),
        ),
        ("v-robo", vec!["norte", "3 vezes"], Proprio(Robo)),
        (
            "v-quarenta-e-cinco",
            vec!["45 graus"],
            Proprio(QuarentaECinco),
        ),
        ("v-seis-horas", vec!["6 horas"], caso_relogio(6, &[MARCAS])),
        ("v-dez-cabines", vec!["36 graus"], {
            let graus = 36;
            Num {
                valor: cabines_do_angulo_entre_vizinhas(graus as f64),
                metodo: 360 / graus,
                // Toma 180 como a volta: 180 ÷ 36 cabines.
                erros: vec![(MEIA, 180 / graus)],
            }
        }),
        ("v-regra", vec!["N cabines", "K espaços"], Proprio(Regra)),
        // Síntese.
        (
            "sv-onze-horas",
            vec!["11 horas"],
            caso_relogio(11, &[MARCAS, MAIOR]),
        ),
        // Saída.
        (
            "s-nove-horas",
            vec!["9 horas"],
            caso_relogio(9, &[MARCAS, MAIOR]),
        ),
        (
            "s-carrossel",
            vec!["36 cavalinhos"],
            caso_roda(CAVALINHOS, 1, 2, &[MEIA]),
        ),
        (
            "s-cavalinho-30",
            vec!["36 cavalinhos", "cavalinho 1", "cavalinho 30"],
            caso_roda(CAVALINHOS, 1, 30, &[MAIOR, MARCAS]),
        ),
        // Prática.
        (
            "p-raios",
            vec!["120 graus", "5 raios"],
            Num {
                valor: raios_da_roda(),
                // O método: 5 raios nas bordas são 4 espaços; cada espaço tem 120 ÷ 4 graus; a volta tem 360 ÷ isso.
                metodo: 360 / (FATIA / (RAIOS_NA_FATIA - 1)),
                // Conta os raios da fatia como se fossem de um só pedaço: 5 raios em cada um dos 3 pedaços.
                erros: vec![(MARCAS, RAIOS_NA_FATIA * (360 / FATIA))],
            },
        ),
        ("p-giros", vec!["leste", "7 ordens"], Proprio(Giros)),
        ("p-mesa", vec!["cadeira 2", "Caio na 9"], Proprio(Mesa)),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Robo => erros_da_tabela(&ALTERNATIVAS_DO_ROBO),
        QuarentaECinco => erros_dos_itens_sem_solucao(&ALTERNATIVAS_DOS_45),
        Regra => erros_da_tabela(&REGRA),
        Giros => erros_da_tabela(&ALTERNATIVAS_DOS_GIROS),
        Mesa => erros_da_tabela(&ALTERNATIVAS_DA_MESA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

/// Uma pergunta de giro: só a alternativa da direção certa passa; o texto diz a direção do dado; o erro de trocar direita
/// e esquerda é a direção das ordens trocadas.
fn confere_giros(
    p: &olimpic_core::aula::Pergunta,
    itens: &[ItemDeGiro],
    inicio: usize,
    ordens: &[Ordem],
) {
    let certa = virar(inicio, ordens);
    assert_eq!(certa, virar_pelas_contas(inicio, ordens), "{}", p.id);
    let invertida = virar(inicio, &trocadas(ordens));
    assert_ne!(certa, invertida, "{}: trocar os lados não muda nada", p.id);
    confere_formulas(p, itens, |direcao| *direcao == Some(certa));
    for (texto, direcao, erro) in itens {
        if let Some(i) = direcao_do_texto(texto) {
            assert_eq!(*direcao, Some(i), "{}: `{texto}`", p.id);
        }
        if *erro == Some(TROCA) {
            assert_eq!(*direcao, Some(invertida), "{}: `{texto}`", p.id);
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Robo => confere_giros(p, &ALTERNATIVAS_DO_ROBO, NORTE, &ROBO),
        Giros => confere_giros(p, &ALTERNATIVAS_DOS_GIROS, LESTE, &GIROS),
        QuarentaECinco => {
            // Nenhuma hora em ponto dá 45 graus: todas dão múltiplos de 30.
            assert!((1..=12).all(|h| relogio(h) % 30 == 0));
            let existe = (1..=12).any(|h| relogio(h) == 45);
            confere_sem_solucao(p, &ALTERNATIVAS_DOS_45, existe, |h| relogio(h) == 45);
        }
        Regra => {
            // Só a fórmula certa dá o ângulo medido para toda roda de 3 a 12 cabines e todo K até a metade.
            confere_formulas(p, &REGRA, |formula| {
                (3..=12).all(|n| {
                    (1..=n / 2).all(|k| {
                        (formula(n as f64, k as f64) - roda_medida(n, 1, 1 + k)).abs() < 1e-9
                    })
                })
            });
            // E cada fórmula errada é a regra do erro que ela representa.
            for (texto, formula, erro) in REGRA {
                let Some(erro) = erro else { continue };
                for n in 3..=12_i64 {
                    for k in 1..=n / 2 {
                        let regra = erro_de(erro, n, 1, 1 + k);
                        assert!(
                            (formula(n as f64, k as f64) - regra).abs() < 1e-9,
                            "`{texto}` não é a regra de {erro} para n = {n} e k = {k}"
                        );
                    }
                }
            }
        }
        Mesa => {
            confere_formulas(p, &ALTERNATIVAS_DA_MESA, |par| {
                aparece_na_mesa(BIA_E_CAIO, *par)
            });
            // O texto de cada alternativa diz o par do dado.
            for (texto, (a, b), _) in ALTERNATIVAS_DA_MESA {
                assert_eq!(texto, format!("Bia na {a} e Caio na {b}"));
            }
            // "3 e 11" é a contagem de marcas: separa as duas pessoas pelas 8 cadeiras de 2 a 9, e não pelos 7 espaços.
            let cadeiras_de_2_a_9 = (BIA_E_CAIO.0..=BIA_E_CAIO.1).count() as i64;
            let (a, b) = ALTERNATIVAS_DA_MESA[1].1;
            assert_eq!((b - a).rem_euclid(12), cadeiras_de_2_a_9);
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let graus = |n| roda(n, 1, 2);
    confere_explicacao(
        aula,
        "ex-entre-vizinhas",
        format!("360 ÷ {CABINES} = {}", graus(CABINES)),
    );
    let (menor8, _) = lados(CABINES, 1, 8);
    confere_explicacao(
        aula,
        "ex-cabine-8",
        format!(
            "{menor8} espaços, e {menor8} × {} = {}",
            graus(CABINES),
            roda(CABINES, 1, 8)
        ),
    );
    let (menor15, maior15) = lados(CABINES, 1, 15);
    let lado_maior = maior15 * graus(CABINES);
    confere_explicacao(
        aula,
        "ex-cabine-15",
        format!(
            "{maior15} espaços e {maior15} × {} = {lado_maior}",
            graus(CABINES)
        ),
    );
    confere_explicacao(
        aula,
        "ex-cabine-15",
        format!(
            "pelo outro lado, 360 − {lado_maior} = {}",
            roda(CABINES, 1, 15)
        ),
    );
    assert_eq!(menor15 * graus(CABINES), roda(CABINES, 1, 15));
    confere_explicacao(
        aula,
        "ex-angulo-reto",
        format!(
            "90 ÷ {} = {}",
            graus(CABINES),
            espacos_do_angulo_reto(CABINES)
        ),
    );
    confere_explicacao(aula, "v-duas-horas", format!("2 × 30 = {}", relogio(2)));
    confere_explicacao(
        aula,
        "v-robo",
        format!(
            "levam do {} ao {}, depois ao {} e ao {}",
            DIRECOES[NORTE],
            DIRECOES[virar(NORTE, &ROBO[..1])],
            DIRECOES[virar(NORTE, &ROBO[..2])],
            DIRECOES[virar(NORTE, &ROBO)]
        ),
    );
    confere_explicacao(aula, "v-quarenta-e-cinco", {
        format!(
            "1 hora dá {}, 2 dão {} e 3 dão {}",
            relogio(1),
            relogio(2),
            relogio(3)
        )
    });
    confere_explicacao(
        aula,
        "v-seis-horas",
        format!("6 espaços, e 6 × 30 = {}", relogio(6)),
    );
    confere_explicacao(
        aula,
        "v-dez-cabines",
        format!("360 ÷ 36 = {}", cabines_do_angulo_entre_vizinhas(36.0)),
    );
    confere_explicacao(
        aula,
        "v-regra",
        "cada espaço tem 360 ÷ N graus, e o ângulo é de K espaços",
    );
    confere_explicacao(
        aula,
        "sv-onze-horas",
        format!(
            "1 × 30 = {} graus; pelo outro lado seriam {}",
            relogio(11),
            11 * 30
        ),
    );
    let (menor9, _) = lados(12, 12, 9);
    confere_explicacao(
        aula,
        "s-nove-horas",
        format!(
            "9 espaços, {} graus; pelo outro lado são {menor9} espaços, e {menor9} × 30 = {}",
            9 * 30,
            relogio(9)
        ),
    );
    confere_explicacao(
        aula,
        "s-carrossel",
        format!("360 ÷ {CAVALINHOS} = {}", graus(CAVALINHOS)),
    );
    let (menor30, maior30) = lados(CAVALINHOS, 1, 30);
    confere_explicacao(
        aula,
        "s-cavalinho-30",
        format!(
            "{maior30} espaços, mais que a metade; pelo outro lado são {menor30} espaços, e {menor30} × {} = {}",
            graus(CAVALINHOS),
            roda(CAVALINHOS, 1, 30)
        ),
    );
    let espacos = RAIOS_NA_FATIA - 1;
    confere_explicacao(
        aula,
        "p-raios",
        format!(
            "{espacos} espaços em {FATIA} graus; cada espaço tem {FATIA} ÷ {espacos} = {} graus, e 360 ÷ {} = {}",
            FATIA / espacos,
            FATIA / espacos,
            raios_da_roda()
        ),
    );
    let direitas = GIROS.iter().filter(|o| **o == D).count();
    let esquerdas = GIROS.len() - direitas;
    let a_esquerda = esquerdas - direitas;
    let caminho: Vec<&str> = (1..=a_esquerda)
        .map(|k| DIRECOES[virar(LESTE, &vec![E; k])])
        .collect();
    confere_explicacao(
        aula,
        "p-giros",
        format!(
            "são {direitas} direitas e {esquerdas} esquerdas, e sobram {a_esquerda} viradas à esquerda; do {}, para a esquerda, vêm {}, {} e {}",
            DIRECOES[LESTE], caminho[0], caminho[1], caminho[2]
        ),
    );
    let entre = (BIA_E_CAIO.1 - BIA_E_CAIO.0).rem_euclid(12);
    let (a, b) = ALTERNATIVAS_DA_MESA[0].1;
    confere_explicacao(
        aula,
        "p-mesa",
        format!(
            "Bia na {a} e Caio na {b}: da cadeira {} à {} são {entre} cadeiras, e da {a} à {b} também; os dois andam juntos {} cadeiras",
            BIA_E_CAIO.0,
            BIA_E_CAIO.1,
            a - BIA_E_CAIO.0
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 23);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: às 4 horas, 4 espaços de 30 graus; o outro lado tem 8; e a volta tira o que sobra.
    let (menor, maior) = lados(12, 12, ANCORA);
    let espaco = roda(12, 1, 2);
    let resposta = relogio(ANCORA);
    assert_eq!((menor, maior), (4, 8));
    assert_eq!(menor * espaco, resposta);
    let do_outro_lado = maior * espaco;
    assert_eq!(360 - do_outro_lado, resposta);
    // O ângulo reto: do 12 ao 3 são 90 graus, e o 4 está mais um espaço adiante.
    let reto = relogio(3);
    assert_eq!(reto, 90);
    assert_eq!(reto + espaco, resposta);
    // Cuidado: do 12 ao 4 aparecem 5 números (o 12, o 1, o 2, o 3 e o 4) e só 4 espaços.
    let numeros = (1..=ANCORA).count() + 1;
    assert_eq!(numeros as i64, menor + 1);
    // O caminho inverso: as horas em ponto de 150 graus.
    let horas: Vec<i64> = (1..=12).filter(|h| relogio(*h) == INVERSO).collect();
    assert_eq!(horas, [5, 7]);
    assert_eq!(INVERSO / espaco, horas[0]);
    // O segundo exemplo: 24 cabines, 15 graus entre vizinhas, e 6 espaços dão um quarto de volta.
    let entre_vizinhas = roda(CABINES_EXEMPLO, 1, 2);
    let seis_espacos = roda(CABINES_EXEMPLO, 1, 7);
    assert_eq!(6 * entre_vizinhas, seis_espacos);
    assert_eq!(seis_espacos, 90);
    // Quatro quartos de volta completam a volta.
    assert_eq!(4 * seis_espacos, 360);
    assert_eq!(virar(NORTE, &[D, D, D, D]), NORTE);

    confere_falas(
        &falas,
        &[
            format!("360 ÷ 12 = {espaco}"),
            format!("{menor} espaços: {menor} × {espaco} = {resposta}"),
            format!("{maior} espaços: {maior} × {espaco} = {do_outro_lado}"),
            format!("360 − {do_outro_lado} = {resposta}"),
            format!("{reto} graus"),
            format!("{reto} + {espaco} = {resposta}"),
            format!("aparecem {numeros} números"),
            format!("só {menor} espaços"),
            format!("{resposta} graus"),
            format!("{INVERSO} graus"),
            format!("{INVERSO} ÷ {espaco} = {} espaços", horas[0]),
            format!("{} horas, ou {} horas", horas[0], horas[1]),
            format!("{CABINES_EXEMPLO} cabines"),
            format!("360 ÷ {CABINES_EXEMPLO} = {entre_vizinhas}"),
            format!(
                "{} espaços adiante: 6 × {entre_vizinhas} = {seis_espacos}",
                6
            ),
            format!("{CABINES} cabines"),
        ],
    );
    // A revisão guarda as peças: 360 ÷ 12 = 30, 8 × 30 = 240 e 360 ÷ 24 = 15 aparecem nas falas da exposição.
    confere_falas(
        &falas,
        &[
            format!("360 ÷ 12 = {}", 360 / 12),
            format!("8 × 30 = {}", 8 * 30),
            format!("360 ÷ 24 = {}", 360 / 24),
        ],
    );

    confere_quadro(aula, "q-ancora-1", &format!("{ANCORA} horas"));
    confere_quadro(aula, "q-ancora-2", &format!("{resposta}°"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{INVERSO}°: {INVERSO} ÷ {espaco} = {} espaços → {} h ou {} h",
            horas[0], horas[0], horas[1]
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{CABINES_EXEMPLO} cabines: 360 ÷ {CABINES_EXEMPLO} = {entre_vizinhas}°; 6 × {entre_vizinhas} = {seis_espacos}°"
        ),
    );
    confere_quadro(
        aula,
        "q-espacos",
        &format!("360 ÷ 12 = {espaco}; {menor} espaços: {menor} × {espaco} = {resposta}"),
    );
    confere_quadro(
        aula,
        "q-outro-lado",
        &format!("{maior} × {espaco} = {do_outro_lado}; 360 − {do_outro_lado} = {resposta}"),
    );
    confere_quadro(
        aula,
        "q-reto",
        &format!("12 a 3: {reto}°; {reto} + {espaco} = {resposta}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{numeros} números, mas {menor} espaços"),
    );
    // Três viradas à direita valem uma à esquerda.
    assert_eq!(virar(NORTE, &ROBO), virar(NORTE, &[E]));
    confere_quadro(aula, "q-var-robo", "3 viradas à direita = 1 à esquerda");
    assert!((1..=12).all(|h| relogio(h) % 30 == 0));
    confere_quadro(aula, "q-var-45", "hora em ponto: múltiplo de 30; 45 não dá");
    confere_quadro(
        aula,
        "q-sint-1",
        "volta 360°; N partes iguais: 360 ÷ N cada",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "conte espaços, não marcas; fique com o lado até 180°",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-duas-horas",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-robo",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quarenta-e-cinco",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-seis-horas",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dez-cabines",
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
            ("p-raios", "ref-obmep-2024-n1-q5"),
            ("p-giros", "ref-obmep-2019-n1-q3"),
            ("p-mesa", "ref-canguru-2023-e-q3"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2024 F1 Q5: uma janela mostra um quarto da roda, com 7 cabines, uma em cada ponta; só a roda de 24 serve.
    let rodas: Vec<i64> = (3..=100).filter(|n| janela(*n, 90, 7)).collect();
    assert_eq!(rodas, [24]);
    // Canguru 2023 E Q3: furos no 1 e no 5 (4 espaços); girando o disco, o par 5 e 9 pode aparecer.
    assert!(disco(1, 5).contains(&(5, 9)));
    // OBMEP 2019 F1 Q3: duas ordens opostas se anulam; 8 ordens quaisquer deixam a formiga em uma de quatro direções.
    assert_eq!(virar(NORTE, &[D, E]), NORTE);
}
