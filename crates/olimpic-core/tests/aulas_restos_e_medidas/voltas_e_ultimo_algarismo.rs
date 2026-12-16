//! `aulas/voltas-e-ultimo-algarismo.json`: achar o ciclo certo (ida e volta, roda que pula lugares, último algarismo de
//! produtos de fatores iguais) e usar o resto. O gabarito sai de uma **simulação** (`final_do_produto` multiplica um fator
//! por vez guardando só o último algarismo, `roda` anda passe a passe, o barco anda porto a porto) e o método da aula
//! (o ciclo e o resto) é o segundo caminho, com `posicao_no_ciclo` (em `main.rs`).

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{
    AlternativaOuNenhum, Rotulo, confere_com_nenhum, confere_rotulo, conta, erros_do_rotulo,
    posicao_no_ciclo,
};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "voltas-e-ultimo-algarismo";

const CICLO: &str = "e-ciclo-errado";
const ZERO: &str = "e-resto-zero-primeiro";
const BASE: &str = "e-multiplica-a-base";
const INICIO: &str = "e-nao-acha-o-inicio";

/// O algarismo das unidades do produto de `fatores` fatores iguais a `base`: multiplica **um fator por vez**, guardando só
/// o último algarismo (só ele importa).
fn final_do_produto(base: i64, fatores: i64) -> i64 {
    (0..fatores).fold(1, |final_, _| final_ * base % 10)
}

/// Os finais dos primeiros `n` produtos de fatores iguais a `base` (1 fator, 2 fatores, …).
fn finais(base: i64, n: i64) -> Vec<i64> {
    (1..=n).map(|k| final_do_produto(base, k)).collect()
}

/// O final pelo método da aula: o ciclo dos 4 primeiros finais e o resto (`posicao_no_ciclo` do ciclo).
fn pelo_ciclo(base: i64, fatores: i64) -> i64 {
    posicao_no_ciclo(&finais(base, 4), fatores as usize)
}

/// O erro de trocar "N fatores iguais a base" por "base × N": o final desse produto.
fn final_da_multiplicacao(base: i64, n: i64) -> i64 {
    base * n % 10
}

/// A lista de ida e volta de uma fila de lugares, sem repetir as pontas: 1, 2, 3, 2 → ciclo de 4 para 3 lugares.
fn ida_e_volta<T: Clone>(lugares: &[T]) -> Vec<T> {
    let mut volta: Vec<T> = lugares[1..lugares.len() - 1].to_vec();
    volta.reverse();
    lugares.iter().cloned().chain(volta).collect()
}

/// O erro de repetir as pontas na volta: ida e volta inteiras, 1, 2, 3, 3, 2, 1.
fn ida_e_volta_com_pontas_repetidas<T: Clone>(lugares: &[T]) -> Vec<T> {
    let mut volta = lugares.to_vec();
    volta.reverse();
    lugares.iter().cloned().chain(volta).collect()
}

/// Quem está com a bola depois de `passes` passes numa roda de `r` crianças em que cada passe vai `p` lugares à frente
/// (a criança 1 começa), passe a passe.
fn roda(r: i64, p: i64, passes: i64) -> i64 {
    (0..passes).fold(1, |crianca, _| (crianca - 1 + p) % r + 1)
}

/// Em que passe a bola volta à criança 1 pela primeira vez, passe a passe. A bola sempre volta em até `r` passes (a
/// roda tem `r` crianças); a busca para aí.
fn primeira_volta(r: i64, p: i64) -> i64 {
    (1..=r)
        .find(|k| roda(r, p, *k) == 1)
        .expect("a bola volta em no máximo r passes")
}

/// O ciclo da bola: as crianças por onde ela passa, da 1 até antes de voltar à 1.
fn ciclo_da_bola(r: i64, p: i64) -> Vec<i64> {
    (0..primeira_volta(r, p)).map(|k| roda(r, p, k)).collect()
}

/// Quem deu o último passe: o jogo acaba quando alguém recebe a bola pela segunda vez (a criança 1 conta como tendo
/// recebido a bola no começo). Simula passe a passe.
fn ultimo_passe(r: i64, p: i64) -> i64 {
    let mut recebeu = vec![1];
    let mut com_a_bola = 1;
    loop {
        let proxima = (com_a_bola - 1 + p) % r + 1;
        if recebeu.contains(&proxima) {
            return com_a_bola;
        }
        recebeu.push(proxima);
        com_a_bola = proxima;
    }
}

/// O porto onde o barco está depois de `paradas` paradas, andando porto a porto: sai do porto `a` em direção ao vizinho
/// `b` e volta ao chegar a uma ponta. A parada número `k` é a posição depois de `k` movimentos.
fn porto_da_parada(portos: i64, a: i64, b: i64, paradas: i64) -> i64 {
    let (mut onde, mut passo) = (a, b - a);
    for _ in 0..paradas {
        if onde + passo < 1 || onde + passo > portos {
            passo = -passo;
        }
        onde += passo;
    }
    onde
}

/// O ciclo de ida e volta do barco, girado para começar na parada 1, no porto `b` (subindo se `a < b`).
fn ciclo_do_barco(portos: i64, a: i64, b: i64) -> Vec<i64> {
    let ciclo = ida_e_volta(&(1..=portos).collect::<Vec<_>>());
    let inicio = if a < b {
        (b - 1) as usize
    } else {
        (portos - 1 + portos - b) as usize
    };
    (0..ciclo.len())
        .map(|i| ciclo[(inicio + i) % ciclo.len()])
        .collect()
}

/// O mesmo porto pelo ciclo de ida e volta.
fn porto_pelo_ciclo(portos: i64, a: i64, b: i64, parada: usize) -> i64 {
    posicao_no_ciclo(&ciclo_do_barco(portos, a, b), parada)
}

/// Em que parada o barco chega a `porto` pela `vez`-ésima vez, parada a parada (a parada 1 conta).
fn parada_da_visita(portos: i64, a: i64, b: i64, porto: i64, vez: usize) -> i64 {
    (1..)
        .filter(|k| porto_da_parada(portos, a, b, *k) == porto)
        .nth(vez - 1)
        .expect("o barco volta sempre")
}

/// Os dados de `p-portos`: quantos portos, o porto de onde o barco sai e o porto da parada 1 (o barco desce, 6 → 5).
const PORTOS: (i64, i64, i64) = (7, 6, 5);
/// Os dados de `p-roda-de-passes`: crianças na roda, lugares à frente que equivalem ao passe de 6 para trás (16 − 6) e a
/// criança que a pergunta segue.
const RODA: (i64, i64, i64) = (16, 16 - 6, 9);

/// Os portos de 1 a `portos` girados para começar em `primeiro` e andar de `passo` em `passo` (1 sobe, -1 desce): o
/// ciclo de quem não conta a volta.
fn portos_a_partir_de(portos: i64, primeiro: i64, passo: i64) -> Vec<i64> {
    (0..portos)
        .map(|i| (primeiro - 1 + passo * i).rem_euclid(portos) + 1)
        .collect()
}

/// Em que passe a bola chega à criança `crianca` pela `vez`-ésima vez, passe a passe (a bola começa na criança 1, que
/// não conta como recebida no começo).
fn passe_da_visita(r: i64, p: i64, crianca: i64, vez: usize) -> i64 {
    (1..)
        .filter(|k| roda(r, p, *k) == crianca)
        .nth(vez - 1)
        .expect("a bola volta sempre")
}

/// O poste onde o vigia conta `n`, andando poste a poste (ida e volta, sem repetir as pontas).
fn poste_da_contagem(postes: i64, n: i64) -> i64 {
    porto_da_parada(postes, 1, 2, n - 1)
}

/// As ordens de tamanhos (a primeira é a do Davi, que cola primeiro) em que a fila acaba exatamente em `total`, com
/// quantas fitas foram coladas.
fn ordens_e_fitas(tamanhos: &[i64], total: i64) -> Vec<(Vec<i64>, usize)> {
    let mut achados = Vec::new();
    for ordem in permutacoes(tamanhos) {
        let (mut soma, mut fitas) = (0, 0);
        while soma < total {
            soma += ordem[fitas % ordem.len()];
            fitas += 1;
        }
        if soma == total {
            achados.push((ordem, fitas));
        }
    }
    achados
}

/// As fitas coladas pelo método da aula, para uma `ordem` que fecha `total`: cada rodada junta a soma dos tamanhos, o
/// resto do total por essa soma sobra, e as fitas extras são o menor `k` cujas `k` primeiras fitas somam o resto.
/// Devolve (rodada em centímetros, rodadas completas, resto, fitas extras, fitas ao todo).
fn fitas_pelo_metodo(ordem: &[i64], total: i64) -> (i64, i64, i64, usize, i64) {
    let rodada: i64 = ordem.iter().sum();
    let resto = total % rodada;
    let extras = (0..=ordem.len())
        .find(|k| ordem[..*k].iter().sum::<i64>() == resto)
        .expect("o resto fecha com as primeiras fitas da rodada");
    let rodadas = total / rodada;
    (
        rodada,
        rodadas,
        resto,
        extras,
        rodadas * ordem.len() as i64 + extras as i64,
    )
}

/// O final do produto a cada multiplicação por `base`, a partir de um produto que termina em `inicio`, escrito como a
/// aula escreve (`3 × 3 = 9`, `9 × 3 = 27 → 7`): só o último algarismo segue para a próxima conta.
fn multiplicacoes_so_pelo_final(inicio: i64, base: i64, vezes: usize) -> Vec<String> {
    let mut final_ = inicio;
    (0..vezes)
        .map(|_| {
            let produto = final_ * base;
            let texto = if produto >= 10 {
                format!("{final_} × {base} = {produto} → {}", produto % 10)
            } else {
                format!("{final_} × {base} = {produto}")
            };
            final_ = produto % 10;
            texto
        })
        .collect()
}

const ANDARES: [&str; 5] = [
    "No térreo",
    "No primeiro andar",
    "No segundo andar",
    "No terceiro andar",
    "No quarto andar",
];

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-elevador`: a parada 50 do elevador de ida e volta.
    Elevador(Rotulo),
    /// `v-crianca-4`: a criança 4 numa roda de 6 com passe de 2 lugares.
    Crianca4,
    /// `v-regra`: o primeiro retorno da bola ao começo.
    Regra,
}
use Especifico::{Crianca4, Elevador, Regra};

/// `v-crianca-4`, na ordem do JSON: `Some(k)` diz "no passe k", `None` diz que nunca chega.
const CRIANCA_4: [AlternativaOuNenhum; 5] = [
    ("2", Some(2), None),
    ("3", Some(3), Some(CICLO)),
    (
        "Nenhum: a bola só passa pelas crianças 1, 3 e 5",
        None,
        None,
    ),
    ("6", Some(6), None),
    ("9", Some(9), None),
];

/// Uma alternativa de `v-regra`: depois de quantos passes a bola volta ao começo, para (R, P).
type Passes = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON, com o erro de cada uma. A correta usa o `mdc` de `comum` (o método da aula) e é comparada
/// com a simulação da roda.
const REGRA: [(&str, Passes, Option<&str>); 5] = [
    ("R passes", |r, _| r, Some(CICLO)),
    ("P passes", |_, p| p, None),
    (
        "R ÷ (o maior divisor comum de R e P) passes",
        |r, p| r / mdc(r, p),
        None,
    ),
    ("R × P passes", |r, p| r * p, None),
    ("R ÷ P passes", |r, p| r / p, None),
];

fn casos() -> Vec<Linha<Especifico>> {
    // `v-elevador`: as alternativas saem da simulação (o ciclo certo) e dos dois ciclos errados.
    let parada_50 = posicao_no_ciclo(&ida_e_volta(&ANDARES), 50);
    let rotulo_elevador = Rotulo {
        correta: parada_50.to_string(),
        alternativas: [
            // Ciclo de 5 (um andar por lugar, sem a volta).
            (posicao_no_ciclo(&ANDARES, 50), Some(CICLO)),
            (ANDARES[2], None),
            (ANDARES[1], None),
            // Ciclo de 10, repetindo as pontas na volta.
            (
                posicao_no_ciclo(&ida_e_volta_com_pontas_repetidas(&ANDARES), 50),
                Some(CICLO),
            ),
            (ANDARES[3], None),
        ]
        .map(|(texto, erro)| (texto.to_string(), erro))
        .to_vec(),
    };
    vec![
        // Revisão.
        (
            "r-quatro-dois",
            vec!["2 × 2 × 2 × 2"],
            Conta {
                valor: (0..4).fold(1, |acc, _| acc * 2),
                metodo: 2 * 2 * 2 * 2,
            },
        ),
        (
            "r-resto-50-por-4",
            vec!["50", "divisão por 4"],
            Conta {
                // O resto: o que sobra tirando 4 enquanto der.
                valor: (0..).map(|k| 50 - 4 * k).find(|r| *r < 4).expect("existe"),
                metodo: 50 % 4,
            },
        ),
        (
            "r-6-vezes-6",
            vec!["6 × 6"],
            Conta {
                valor: (0..6).map(|_| 6).sum(),
                metodo: 6 * 6,
            },
        ),
        // Exploração: produtos de fatores iguais a 3.
        (
            "ex-30-fatores",
            vec!["30 fatores", "iguais a 3"],
            Num {
                valor: final_do_produto(3, 30),
                metodo: pelo_ciclo(3, 30),
                erros: vec![(BASE, final_da_multiplicacao(3, 30))],
            },
        ),
        (
            "ex-so-o-ultimo",
            vec!["5 fatores", "243", "8 fatores"],
            Num {
                valor: final_do_produto(3, 8),
                // A partir de 243 (5 fatores): mais 3 multiplicações por 3, guardando só o final.
                metodo: (0..8 - 5).fold(243 % 10, |final_, _| final_ * 3 % 10),
                // Faz uma multiplicação a menos: o produto de 7 fatores.
                erros: vec![(INICIO, final_do_produto(3, 8 - 1))],
            },
        ),
        (
            "ex-40-fatores",
            vec!["4 fatores", "81", "40 fatores"],
            Num {
                valor: final_do_produto(3, 40),
                metodo: pelo_ciclo(3, 40),
                erros: vec![
                    // Resto 0 tratado como o primeiro do ciclo.
                    (ZERO, finais(3, 4)[0]),
                    (BASE, final_da_multiplicacao(3, 40)),
                ],
            },
        ),
        (
            "ex-menor-com-7",
            vec!["acima de 30", "terminando em 7"],
            Num {
                valor: (31..)
                    .find(|n| final_do_produto(3, *n) == 7)
                    .expect("existe"),
                // O 7 é o terceiro final do ciclo: o menor n acima de 30 com resto 3 na divisão por 4.
                metodo: (31..).find(|n| n % 4 == 3).expect("existe"),
                erros: vec![],
            },
        ),
        // Variação.
        (
            "v-fatores-7",
            vec!["26 fatores", "iguais a 7"],
            Num {
                valor: final_do_produto(7, 26),
                metodo: pelo_ciclo(7, 26),
                erros: vec![(BASE, final_da_multiplicacao(7, 26))],
            },
        ),
        (
            "v-elevador",
            vec!["parada número 50", "térreo"],
            Proprio(Elevador(rotulo_elevador)),
        ),
        (
            "v-crianca-4",
            vec!["Seis crianças", "2 lugares", "criança 4"],
            Proprio(Crianca4),
        ),
        (
            "v-48-fatores",
            vec!["48 fatores", "iguais a 2"],
            Num {
                valor: final_do_produto(2, 48),
                metodo: pelo_ciclo(2, 48),
                erros: vec![(ZERO, finais(2, 4)[0])],
            },
        ),
        (
            "v-quantos-fatores",
            vec!["N fatores", "iguais a 7", "menor que 50"],
            Num {
                valor: (1..50)
                    .rev()
                    .find(|n| final_do_produto(7, *n) == 3)
                    .expect("existe"),
                // O 3 é o terceiro final do ciclo de 7: o maior n abaixo de 50 com resto 3 na divisão por 4.
                metodo: (1..50).rev().find(|n| n % 4 == 3).expect("existe"),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["R crianças", "P lugares"], Proprio(Regra)),
        // Síntese.
        (
            "sv-fatores-8",
            vec!["22 fatores", "iguais a 8"],
            Num {
                valor: final_do_produto(8, 22),
                metodo: pelo_ciclo(8, 22),
                erros: vec![(BASE, final_da_multiplicacao(8, 22))],
            },
        ),
        // Saída.
        (
            "s-43-fatores",
            vec!["43 fatores", "iguais a 3"],
            Num {
                valor: final_do_produto(3, 43),
                metodo: pelo_ciclo(3, 43),
                erros: vec![(BASE, final_da_multiplicacao(3, 43))],
            },
        ),
        (
            "s-roda",
            vec!["Dez crianças", "4 lugares", "passe número 23"],
            Num {
                valor: roda(10, 4, 23),
                // O ciclo da bola e o resto: depois de `23` passes, a criança de posição 23 + 1 no ciclo.
                metodo: posicao_no_ciclo(&ciclo_da_bola(10, 4), 23 + 1),
                // Um passe a menos: conta a partida como passe.
                erros: vec![(INICIO, roda(10, 4, 23 - 1))],
            },
        ),
        (
            "s-postes",
            vec!["6 postes", "40"],
            Num {
                valor: poste_da_contagem(6, 40),
                metodo: posicao_no_ciclo(&ida_e_volta(&(1..=6).collect::<Vec<i64>>()), 40),
                erros: vec![
                    // Ciclo de 6 postes.
                    (CICLO, posicao_no_ciclo(&(1..=6).collect::<Vec<i64>>(), 40)),
                    // Resto 0 tratado como o primeiro do ciclo.
                    (ZERO, ida_e_volta(&(1..=6).collect::<Vec<i64>>())[0]),
                ],
            },
        ),
        // Prática.
        (
            "p-portos",
            vec![
                "Sete portos",
                "parada número 1",
                "porto 5",
                "porto 1",
                "terceira vez",
            ],
            Num {
                valor: parada_da_visita(PORTOS.0, PORTOS.1, PORTOS.2, 1, 3),
                // O porto 1 aparece uma vez por ciclo, na posição em que o ciclo girado o traz: a 1ª visita mais duas
                // voltas de ciclo.
                metodo: {
                    let ciclo = ciclo_do_barco(PORTOS.0, PORTOS.1, PORTOS.2);
                    let primeira = ciclo
                        .iter()
                        .position(|p| *p == 1)
                        .expect("o porto 1 está no ciclo")
                        + 1;
                    (primeira + 2 * ciclo.len()) as i64
                },
                erros: vec![
                    // Ciclo de 7 portos (sem a volta): os portos descendo a partir da parada 1 (o porto 5).
                    (
                        CICLO,
                        (1..)
                            .filter(|k| {
                                posicao_no_ciclo(
                                    &portos_a_partir_de(PORTOS.0, PORTOS.2, PORTOS.2 - PORTOS.1),
                                    *k,
                                ) == 1
                            })
                            .nth(2)
                            .expect("o porto 1 volta") as i64,
                    ),
                    // Conta a partida como parada 0: tudo uma parada antes.
                    (
                        INICIO,
                        parada_da_visita(PORTOS.0, PORTOS.1, PORTOS.2, 1, 3) - 1,
                    ),
                ],
            },
        ),
        (
            "p-roda-de-passes",
            vec![
                "Dezesseis crianças",
                "6 lugares atrás",
                "criança 9",
                "segunda vez",
            ],
            Num {
                // Passar 6 lugares atrás numa roda de 16 é passar 10 à frente.
                valor: passe_da_visita(RODA.0, RODA.1, RODA.2, 2),
                // O ciclo da bola: a criança 9 está na posição do 1º passe em que a recebe, e a 2ª vez vem um ciclo depois.
                metodo: {
                    let ciclo = ciclo_da_bola(RODA.0, RODA.1);
                    let primeiro = ciclo
                        .iter()
                        .position(|c| *c == RODA.2)
                        .expect("a 9 está no ciclo");
                    (primeiro + ciclo.len()) as i64
                },
                // Ciclo de 16 (o número de crianças) em vez de 8.
                erros: vec![(CICLO, passe_da_visita(RODA.0, RODA.1, RODA.2, 1) + RODA.0)],
            },
        ),
        (
            "p-fitas",
            vec!["2 centímetros", "3", "4", "58 centímetros"],
            Num {
                valor: so_um(
                    ordens_e_fitas(&[2, 3, 4], 58)
                        .into_iter()
                        .map(|(_, fitas)| fitas as i64)
                        .collect::<std::collections::BTreeSet<_>>()
                        .into_iter()
                        .collect(),
                ),
                // Rodadas completas e as fitas extras que fecham o resto, para a ordem que fecha 58.
                metodo: fitas_pelo_metodo(&ordens_e_fitas(&[2, 3, 4], 58)[0].0, 58).4,
                erros: vec![],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Elevador(r) => erros_do_rotulo(r),
        // Andando 1 lugar por passe (o ciclo seria o de 6), a bola chegaria à criança 4 no passe 3.
        Crianca4 => vec![(
            CICLO.to_string(),
            Some(inteiro(
                (1..=100).find(|k| roda(6, 1, *k) == 4).expect("existe"),
            )),
        )],
        Regra => erros_sem_valor([CICLO]),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Elevador(r) => {
            // A simulação andar a andar bate com o ciclo de ida e volta (8 paradas, e não 5 nem 10).
            let ciclo = ida_e_volta(&ANDARES);
            assert_eq!(ciclo.len(), 8);
            // Andando andar a andar (parada 1 no térreo, subindo), a parada 50 é a posição depois de 49 movimentos.
            let andar = porto_da_parada(5, 1, 2, 50 - 1);
            assert_eq!(ANDARES[(andar - 1) as usize], r.correta);
            confere_rotulo(p, r);
        }
        Crianca4 => {
            // A bola só passa pelas crianças 1, 3 e 5 (até 100 passes): a 4 nunca recebe.
            let mut por_onde: Vec<i64> = (0..=100).map(|k| roda(6, 2, k)).collect();
            por_onde.sort_unstable();
            por_onde.dedup();
            assert_eq!(por_onde, [1, 3, 5]);
            confere_com_nenhum(
                p,
                &CRIANCA_4,
                |k| roda(6, 2, k) == 4 && (1..k).all(|antes| roda(6, 2, antes) != 4),
                (0..=100).all(|k| roda(6, 2, k) != 4),
            );
        }
        Regra => {
            // Só a correta dá a primeira volta para toda roda de 2 a 20 crianças e todo passe de 1 a R − 1.
            confere_formulas(p, &REGRA, |passes| {
                (2..=20).all(|r| (1..r).all(|passe| passes(r, passe) == primeira_volta(r, passe)))
            });
        }
    });

    // As explicações citam o ciclo e a conta que o teste monta dos dados.
    let aula = valida.aula();
    let produtos_de_3: Vec<i64> = (1..=4).map(|k| 3_i64.pow(k)).collect();
    confere_explicacao(
        aula,
        "ex-30-fatores",
        format!(
            "os produtos {} terminam em {}, o ciclo tem 4 finais, e {}",
            lista(&produtos_de_3, "e"),
            lista(&finais(3, 4), "e"),
            conta(30, 4)
        ),
    );
    confere_explicacao(
        aula,
        "ex-so-o-ultimo",
        format!(
            "de 5 para 8 fatores faltam {} multiplicações por 3, e só o último algarismo importa: {}",
            8 - 5,
            juntar(
                &multiplicacoes_so_pelo_final(final_do_produto(3, 5), 3, 8 - 5),
                "e"
            )
        ),
    );
    confere_explicacao(aula, "ex-40-fatores", format!("40 = {} × 4", 40 / 4));
    confere_explicacao(
        aula,
        "ex-menor-com-7",
        format!("o ciclo {}, então", lista(&finais(3, 4), "e")),
    );
    confere_explicacao(aula, "ex-menor-com-7", conta(31, 4));
    confere_explicacao(
        aula,
        "v-fatores-7",
        format!(
            "os finais dos produtos de fatores 7 são {}, o ciclo tem 4 finais, e {}",
            lista(&finais(7, 4), "e"),
            conta(26, 4)
        ),
    );
    // O elevador: as paradas 1, 2, … andando andar a andar (o andar 0 é o térreo).
    let paradas_do_elevador: Vec<String> = (0..8)
        .map(|k| match porto_da_parada(5, 1, 2, k) - 1 {
            0 => "térreo".to_string(),
            andar => andar.to_string(),
        })
        .collect();
    assert_eq!(paradas_do_elevador.len(), ida_e_volta(&ANDARES).len());
    confere_explicacao(
        aula,
        "v-elevador",
        format!(
            "se repetem a cada {} ({}), e {}",
            paradas_do_elevador.len(),
            virgulas(&paradas_do_elevador),
            conta(50, paradas_do_elevador.len() as i64)
        ),
    );
    confere_explicacao(aula, "v-48-fatores", conta(48, 4));
    confere_explicacao(
        aula,
        "v-48-fatores",
        format!("o último do ciclo {}", lista(&finais(2, 4), "e")),
    );
    confere_explicacao(aula, "v-quantos-fatores", conta(47, 4));
    confere_explicacao(
        aula,
        "v-quantos-fatores",
        format!("o terceiro final de {}", lista(&finais(7, 4), "e")),
    );
    confere_explicacao(
        aula,
        "sv-fatores-8",
        format!(
            "os finais dos produtos de fatores 8 são {}, o ciclo tem 4 finais, e {}",
            lista(&finais(8, 4), "e"),
            conta(22, 4)
        ),
    );
    confere_explicacao(
        aula,
        "s-43-fatores",
        format!(
            "os finais dos produtos de fatores 3 são {}, e {}",
            lista(&finais(3, 4), "e"),
            conta(43, 4)
        ),
    );
    confere_explicacao(
        aula,
        "s-roda",
        format!(
            "a bola passa pelas crianças {} e volta à 1, então o ciclo tem {} passes, {}",
            lista(&ciclo_da_bola(10, 4), "e"),
            ciclo_da_bola(10, 4).len(),
            conta(23, ciclo_da_bola(10, 4).len() as i64)
        ),
    );
    // Os postes: as contagens 1, 2, … andando poste a poste (ida e volta, sem repetir as pontas).
    let ciclo_dos_postes = ida_e_volta(&(1..=6).collect::<Vec<i64>>());
    let contagens_dos_postes: Vec<i64> = (1..=ciclo_dos_postes.len() as i64)
        .map(|n| poste_da_contagem(6, n))
        .collect();
    assert_eq!(contagens_dos_postes, ciclo_dos_postes);
    confere_explicacao(
        aula,
        "s-postes",
        format!(
            "se repetem a cada {} ({}), e {}",
            ciclo_dos_postes.len(),
            virgulas(&contagens_dos_postes),
            conta(40, ciclo_dos_postes.len() as i64)
        ),
    );
    // Os portos: as paradas 1, 2, … andando porto a porto, até o ciclo fechar, e a 1ª parada no porto 1.
    let tamanho_do_ciclo = ida_e_volta(&(1..=PORTOS.0).collect::<Vec<i64>>()).len() as i64;
    let paradas_do_barco: Vec<i64> = (1..=tamanho_do_ciclo)
        .map(|k| porto_da_parada(PORTOS.0, PORTOS.1, PORTOS.2, k))
        .collect();
    assert_eq!(
        porto_da_parada(PORTOS.0, PORTOS.1, PORTOS.2, tamanho_do_ciclo + 1),
        paradas_do_barco[0]
    );
    let primeira_visita = parada_da_visita(PORTOS.0, PORTOS.1, PORTOS.2, 1, 1);
    assert_eq!(paradas_do_barco[primeira_visita as usize - 1], 1);
    confere_explicacao(
        aula,
        "p-portos",
        format!(
            "as paradas se repetem a cada {tamanho_do_ciclo} ({}) e o porto 1 é a {primeira_visita}ª: {primeira_visita} + 2 × {tamanho_do_ciclo} = {}",
            virgulas(&paradas_do_barco),
            parada_da_visita(PORTOS.0, PORTOS.1, PORTOS.2, 1, 3)
        ),
    );
    // As fitas: a rodada, o resto, e as fitas extras da ordem que fecha 58.
    let (ordem, _) = ordens_e_fitas(&[2, 3, 4], 58).remove(0);
    let (rodada, rodadas, _, extras, _) = fitas_pelo_metodo(&ordem, 58);
    assert_eq!(extras, 1);
    confere_explicacao(
        aula,
        "p-fitas",
        format!(
            "cada rodada junta {rodada} centímetros, e {}",
            conta(58, rodada)
        ),
    );
    confere_explicacao(
        aula,
        "p-fitas",
        format!(
            "são {} fitas e mais a do Davi, de {} centímetros",
            rodadas * ordem.len() as i64,
            ordem[0]
        ),
    );
    // A roda de trás para a frente: 6 atrás são 10 à frente; a bola não passa por todas as crianças.
    let ciclo_da_roda = ciclo_da_bola(RODA.0, RODA.1);
    let primeiro_passe = passe_da_visita(RODA.0, RODA.1, RODA.2, 1);
    confere_explicacao(
        aula,
        "p-roda-de-passes",
        format!(
            "a bola passa pelas crianças {} e volta à 1, o ciclo tem {} passes, a criança 9 chega no passe {primeiro_passe} e de novo em {primeiro_passe} + {} = {}",
            lista(&ciclo_da_roda, "e"),
            ciclo_da_roda.len(),
            ciclo_da_roda.len(),
            passe_da_visita(RODA.0, RODA.1, RODA.2, 2)
        ),
    );
    // As questões reais (que a aula não cita no enunciado): Canguru 2023 Q14 (6 estações, o trem está na estação B e a
    // parada 1 é na C, parada 96 → D), Canguru 2024 Q4 (11 jogadores, passe para o terceiro → 9) e Canguru 2026 Q21
    // (fitas de 1, 2 e 3 centímetros e 50 → o Davi, o primeiro a colar, tem a de 2).
    assert_eq!(porto_da_parada(6, 2, 3, 96), 4);
    assert_eq!(porto_pelo_ciclo(6, 2, 3, 96), 4);
    assert_eq!(ultimo_passe(11, 3), 9);
    // (nas duas ordens que fecham 50, o Davi tem a fita de 2).
    assert_eq!(
        so_um(
            ordens_e_fitas(&[1, 2, 3], 50)
                .iter()
                .map(|(ordem, _)| ordem[0])
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect()
        ),
        2
    );
    // `p-fitas`: só as ordens (4, 2, 3) e (4, 3, 2) fecham 58, o Davi tem a fita de 4 e são 19 fitas nas duas.
    assert_eq!(
        ordens_e_fitas(&[2, 3, 4], 58),
        [(vec![4, 2, 3], 19), (vec![4, 3, 2], 19)]
    );
    // `p-roda-de-passes`: 16 e 10 têm divisor comum 2, então a bola passa por 8 crianças, e só.
    assert_eq!(ciclo_da_bola(RODA.0, RODA.1).len(), 8);
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 18);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 50 fatores iguais a 2.
    let (base, fatores) = (2_i64, 50_i64);
    let produtos: Vec<i64> = (1..=6).map(|k| base.pow(k)).collect();
    assert_eq!(produtos, [2, 4, 8, 16, 32, 64]);
    let seis_finais = finais(base, 6);
    assert_eq!(seis_finais, [2, 4, 8, 6, 2, 4]);
    assert_eq!(seis_finais[..2], seis_finais[4..]);
    // O ciclo tem 4 finais: 2, 4, 8, 6; 50 = 12 × 4 + 2 e o segundo do ciclo é 4.
    assert_eq!(pelo_ciclo(base, fatores), 4);
    assert_eq!(final_do_produto(base, fatores), 4);
    // Só o último algarismo: 6 × 2 = 12 → 2 e 2 × 2 = 4.
    assert_eq!(12 % 10, seis_finais[4]);
    assert_eq!(2 * 2, seis_finais[5]);
    // Blocos de 4: 16 termina em 6, 6 × 6 = 36 termina em 6, 48 fatores terminam em 6; mais 2 fatores: 6 × 4 = 24 → 4.
    assert_eq!(final_do_produto(2, 4), 6);
    assert_eq!((6 * 6) % 10, 6);
    assert_eq!(final_do_produto(2, 48), 6);
    assert_eq!((6 * 4) % 10, final_do_produto(2, 50));
    // O cuidado: 2 × 50 = 100 termina em 0, que não é o final de 50 fatores.
    assert_eq!(base * fatores, 100);
    assert_ne!(
        final_da_multiplicacao(base, fatores),
        final_do_produto(base, fatores)
    );
    // Incógnita variada: acima de 50, o menor número de fatores 2 com final 8 é 51 (resto 3).
    let acima = (51..)
        .find(|n| final_do_produto(2, *n) == 8)
        .expect("existe");
    assert_eq!((acima, acima % 4), (51, 3));
    assert_eq!(finais(2, 4)[2], 8);
    // Segundo exemplo: a roda de 6 crianças com passe de 2.
    let primeiros: Vec<i64> = (0..=3).map(|k| roda(6, 2, k)).collect();
    assert_eq!(primeiros, [1, 3, 5, 1]);
    assert_eq!(ciclo_da_bola(6, 2).len(), 3);
    assert_eq!(roda(6, 2, 20), 5);

    confere_falas(
        &falas,
        &[
            format!("Os produtos são {} e assim por diante", virgulas(&produtos)),
            format!("Os finais são {}", virgulas(&seis_finais)),
            format!("{}. Sobram 2 passos no ciclo", conta(fatores, 4)),
            "o final é o segundo do ciclo: 4".to_string(),
            format!("{} × 2 = {}, então o final é {}", 6, 6 * 2, 2),
            format!("2 × 2 = {}", 2 * 2),
            "2 × 2 × 2 × 2 = 16, que termina em 6".to_string(),
            format!("6 × 6 = {} também termina em 6", 6 * 6),
            "Então 48 fatores terminam em 6, e faltam 2 fatores".to_string(),
            format!("6 × 4 = {}, que termina em 4", 6 * 4),
            format!("2 × 50 = {} não tem nada a ver", base * fatores),
            format!("O 50 tem resto 2, e o {acima} tem resto {}", acima % 4),
            "1, 3, 5 e de novo 1".to_string(),
            "O ciclo tem 3 crianças, e não 6".to_string(),
            format!("Depois de 20 passes: {}", conta(20, 3)),
            "mais 2 passes levam a bola à criança 5".to_string(),
        ],
    );
    // A revisão guarda as peças: 2 × 2 × 2 × 2 = 16, o resto de 50 por 4 = 2 e 6 × 6 = 36.
    assert_eq!((2 * 2 * 2 * 2, 50 % 4, 6 * 6), (16, 2, 36));
    confere_pecas_da_revisao(aula, "Guarde 16, 2 e 36");

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{fatores} fatores iguais a {base}: final?"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!(
            "{}, ... → {} → {}",
            virgulas(&seis_finais[..5]),
            conta(fatores, 4),
            final_do_produto(base, fatores)
        ),
    );
    confere_quadro(
        aula,
        "q-acima-de-50",
        &format!("final 8: resto 3 → {acima} fatores"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "roda de 6, passe 2: {} → ciclo {}; {} → criança {}",
            virgulas(&primeiros),
            ciclo_da_bola(6, 2).len(),
            conta(20, 3),
            roda(6, 2, 20)
        ),
    );
    confere_quadro(
        aula,
        "q-ciclo",
        &format!("finais {}: ciclo de 4", virgulas(&seis_finais[..4])),
    );
    confere_quadro(aula, "q-ultimo", "só o último: 6 × 2 = 12 → 2");
    confere_quadro(
        aula,
        "q-blocos",
        &format!(
            "2 × 2 × 2 × 2 = 16 → 6; 6 × 6 = {} → 6; 6 × 4 = {} → 4",
            6 * 6,
            6 * 4
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "2 × 50 = {}: não é 2 vezes 50, são 50 fatores",
            base * fatores
        ),
    );
    // Variações: o elevador (ciclo de 8) e a roda sem a criança 4.
    confere_quadro(
        aula,
        "q-var-elevador",
        &format!(
            "térreo, 1, 2, 3, 4, 3, 2, 1: ciclo de {}",
            ida_e_volta(&ANDARES).len()
        ),
    );
    confere_quadro(aula, "q-var-roda", "1, 3, 5: a criança 4 nunca recebe");
    confere_quadro(
        aula,
        "q-sint-1",
        "escreva os casos até repetir: o ciclo nem sempre é o número de lugares",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "último algarismo: só os finais importam; 2, 3, 7 e 8 repetem a cada 4 fatores; resto 0 = o quarto do ciclo",
    );
    // 2, 3, 7 e 8 repetem os finais a cada 4 fatores (e 4 e 9 a cada 2, 0, 1, 5 e 6 ficam fixos).
    for base in [2, 3, 7, 8] {
        let f = finais(base, 8);
        assert_eq!(f[..4], f[4..], "base {base}");
    }
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-fatores-7",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-elevador",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-crianca-4",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-48-fatores",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantos-fatores",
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
            ("p-portos", "ref-canguru-2023-e-q14"),
            ("p-roda-de-passes", "ref-canguru-2024-e-q4"),
            ("p-fitas", "ref-canguru-2026-e-q21"),
        ],
        4,
    );
}
