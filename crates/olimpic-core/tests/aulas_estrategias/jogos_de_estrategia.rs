//! `aulas/jogos-de-estrategia.json`: posições vencedoras e perdedoras. Quem ganha **sai da busca de trás para frente**
//! no próprio jogo (uma posição é vencedora se existe lance para uma perdedora), e a regra da aula ("perde quem fica com
//! múltiplo de M + 1") é conferida **contra** a busca, nunca copiada. Os erros saem da regra de origem de cada um: tirar o
//! máximo, usar o maior múltiplo do maior lance, usar a lista da outra regra e esvaziar a pilha em vez de copiar.

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::Caso::{Alts, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "jogos-de-estrategia";

const MAX: &str = "e-tira-o-maximo";
const DIV: &str = "e-divide-pelo-maior-lance";
const TROCA: &str = "e-troca-a-regra";
const SIM: &str = "e-quebra-a-simetria";

// ---------------------------------------------------------------------------------------------------------------
// A busca no jogo
// ---------------------------------------------------------------------------------------------------------------

/// Quem joga com `n` palitos, tirando de 1 a `m` por vez, tem estratégia vencedora? `ultimo_ganha = false` é o jogo em
/// que quem tira o último palito **perde**. Guarda a resposta de 0 a `n` num `Vec`: com 0 palitos, quem joga perdeu se
/// o último ganha (o outro acabou de tirá-lo) e ganhou se o último perde.
fn vence_palitos(n: usize, m: usize, ultimo_ganha: bool) -> bool {
    let mut vence = vec![!ultimo_ganha];
    for k in 1..=n {
        let ganha = (1..=m.min(k)).any(|t| !vence[k - t]);
        vence.push(ganha);
    }
    vence[n]
}

/// Os lances (quantos palitos tirar) que deixam uma posição perdedora para o outro.
fn lances_vencedores(n: usize, m: usize, ultimo_ganha: bool) -> Vec<usize> {
    (1..=m.min(n))
        .filter(|t| !vence_palitos(n - t, m, ultimo_ganha))
        .collect()
}

/// As posições perdedoras de 0 a `n` (a lista montada de baixo para cima).
fn perdedoras(n: usize, m: usize, ultimo_ganha: bool) -> Vec<usize> {
    (0..=n)
        .filter(|k| !vence_palitos(*k, m, ultimo_ganha))
        .collect()
}

/// Duas pilhas, `a` e `b`, e se tira quantas moedas quiser de uma pilha só; quem tira a última ganha.
fn vence_pilhas(a: usize, b: usize) -> bool {
    fn busca(a: usize, b: usize, memoria: &mut BTreeMap<(usize, usize), bool>) -> bool {
        let (a, b) = (a.min(b), a.max(b));
        if let Some(v) = memoria.get(&(a, b)) {
            return *v;
        }
        let ganha = (1..=a).any(|k| !busca(a - k, b, memoria))
            || (1..=b).any(|k| !busca(a, b - k, memoria));
        memoria.insert((a, b), ganha);
        ganha
    }
    busca(a, b, &mut BTreeMap::new())
}

/// Os lances (índice da pilha, quantas moedas) que deixam uma posição perdedora para o outro.
fn lances_pilhas(a: usize, b: usize) -> Vec<(usize, usize)> {
    let pilhas = [a, b];
    let mut lances = Vec::new();
    for (i, pilha) in pilhas.iter().enumerate() {
        for k in 1..=*pilha {
            let mut depois = pilhas;
            depois[i] -= k;
            if !vence_pilhas(depois[0], depois[1]) {
                lances.push((i, k));
            }
        }
    }
    lances
}

/// Todas as durações possíveis de uma partida em que cada jogada divide uma pilha em duas (cada uma com ao menos 1).
/// Busca em profundidade com memória; pilhas de 1 não entram na chave porque não se dividem.
fn jogadas_possiveis(pilhas: &[usize]) -> BTreeSet<usize> {
    fn duracoes(
        pilhas: &[usize],
        memoria: &mut BTreeMap<Vec<usize>, BTreeSet<usize>>,
    ) -> BTreeSet<usize> {
        let mut chave: Vec<usize> = pilhas.iter().copied().filter(|p| *p > 1).collect();
        chave.sort_unstable();
        if let Some(d) = memoria.get(&chave) {
            return d.clone();
        }
        let mut resultado = BTreeSet::new();
        if chave.is_empty() {
            resultado.insert(0);
        }
        for i in 0..chave.len() {
            for parte in 1..=chave[i] / 2 {
                let mut novo = chave.clone();
                let pilha = novo.remove(i);
                novo.push(parte);
                novo.push(pilha - parte);
                resultado.extend(duracoes(&novo, memoria).into_iter().map(|d| d + 1));
            }
        }
        memoria.insert(chave, resultado.clone());
        resultado
    }
    duracoes(pilhas, &mut BTreeMap::new())
}

/// Quem joga com `n` biscoitos, podendo tirar de 1 até `limite`, tem estratégia vencedora? Depois de tirar `t`, o outro
/// pode tirar até `2 × t`. Quem tira o último ganha.
fn vence_dobro(n: usize, limite: usize, memoria: &mut BTreeMap<(usize, usize), bool>) -> bool {
    if let Some(v) = memoria.get(&(n, limite)) {
        return *v;
    }
    let ganha = (1..=limite.min(n)).any(|t| t == n || !vence_dobro(n - t, 2 * t, memoria));
    memoria.insert((n, limite), ganha);
    ganha
}

/// As primeiras jogadas (de 1 a `n − 1`: não se tira tudo) que garantem a vitória.
fn primeiras_vencedoras(n: usize) -> Vec<usize> {
    let mut memoria = BTreeMap::new();
    (1..n)
        .filter(|t| !vence_dobro(n - t, 2 * t, &mut memoria))
        .collect()
}

/// O conjunto de números tem três com soma múltipla de 3 (quem o deixou assim perde).
fn perde(circulados: &BTreeSet<usize>) -> bool {
    let lista: Vec<usize> = circulados.iter().copied().collect();
    combinacoes(&lista, 3)
        .iter()
        .any(|trio| trio.iter().sum::<usize>().is_multiple_of(3))
}

/// Quem joga, com os números de `circulados` já virados dentre 1 a `n`, tem estratégia vencedora? Quem só tem jogada
/// que o faz perder (ou nenhuma jogada segura) perde. Só conjuntos seguros entram na memória.
fn vence_circulos(
    circulados: &BTreeSet<usize>,
    n: usize,
    memoria: &mut BTreeMap<BTreeSet<usize>, bool>,
) -> bool {
    if let Some(v) = memoria.get(circulados) {
        return *v;
    }
    let ganha = (1..=n).filter(|x| !circulados.contains(x)).any(|x| {
        let mut depois = circulados.clone();
        depois.insert(x);
        !perde(&depois) && !vence_circulos(&depois, n, memoria)
    });
    memoria.insert(circulados.clone(), ganha);
    ganha
}

#[test]
fn a_busca_acha_o_que_se_espera() {
    // 1 a 3 palitos, quem tira o último ganha: as perdedoras são os múltiplos de 4.
    assert_eq!(perdedoras(12, 3, true), [0, 4, 8, 12]);
    // Quem tira o último perde: 1, 5, 9...
    assert_eq!(perdedoras(10, 3, false), [1, 5, 9]);
    assert_eq!(lances_vencedores(3, 3, true), [3]);
    assert!(vence_pilhas(0, 1) && !vence_pilhas(3, 3));
    assert_eq!(jogadas_possiveis(&[2]), BTreeSet::from([1]));
    assert_eq!(jogadas_possiveis(&[3]), BTreeSet::from([2]));
    assert_eq!(jogadas_possiveis(&[1]), BTreeSet::from([0]));
    // Com 3 biscoitos e o primeiro tirando 1, o outro pode tirar 1 ou 2 e leva o último (2).
    assert_eq!(primeiras_vencedoras(2), Vec::<usize>::new());
    assert_eq!(primeiras_vencedoras(4), [1]);
}

// ---------------------------------------------------------------------------------------------------------------
// Dados das perguntas
// ---------------------------------------------------------------------------------------------------------------

/// Um jogo de palitos: quantos há e o maior lance (tira-se de 1 até ele).
#[derive(Clone, Copy)]
struct Palitos {
    n: usize,
    m: usize,
}

/// A âncora: 17 palitos, de 1 a 3.
const ANCORA: Palitos = Palitos { n: 17, m: 3 };
/// O problema novo da exploração: 27 palitos, de 1 a 4.
const NOVO: Palitos = Palitos { n: 27, m: 4 };
/// `ex-resposta`: o jogador deixou 25 e a Lia tirou 2 (jogo de 1 a 4).
const DEIXOU: usize = 25;
const LIA_TIROU: usize = 2;
/// `ex-maior-perdedora`: abaixo de 40.
const TETO: usize = 40;
const TRINTA: Palitos = Palitos { n: 30, m: 3 };
const ULTIMO_PERDE: Palitos = Palitos { n: 19, m: 3 };
const VINTE: Palitos = Palitos { n: 20, m: 3 };
const TRINTA_E_NOVE: Palitos = Palitos { n: 39, m: 5 };
const TRINTA_E_DOIS: Palitos = Palitos { n: 32, m: 6 };
/// `v-um-por-vez` e `s-perdedora`: o maior lance e as alternativas.
const UM_POR_VEZ: [usize; 5] = [13, 15, 16, 17, 19];
const PERDEDORA_M2: [usize; 5] = [10, 11, 12, 13, 14];
const ALTERNATIVAS_EX: [usize; 5] = [12, 14, 15, 16, 18];
/// `v-qual-maximo`: as perdedoras andam de 7 em 7.
const PERIODO: usize = 7;
/// As pilhas de `s-simetria` (duas de 6; a Lia deixou 2 numa delas) e a exposição (duas de 7).
const PILHA: usize = 6;
const LIA_DEIXOU: usize = 2;
const PILHA_EXEMPLO: usize = 7;
/// As barras de `p-barras`.
const BARRAS: [usize; 2] = [9, 6];
/// Os biscoitos de `p-dobro` e os cartões de `p-cartoes`.
const BISCOITOS: usize = 10;
const CARTOES: usize = 9;

/// A quantidade de palitos da regra de sempre que o aluno usaria no lugar certo: o resto da divisão por `m + 1`.
fn pelo_resto(j: Palitos) -> i64 {
    (j.n % (j.m + 1)) as i64
}

/// O único lance vencedor do jogo.
fn lance(j: Palitos) -> i64 {
    so_um(lances_vencedores(j.n, j.m, true)) as i64
}

/// O lance de `e-tira-o-maximo`: o maior permitido. Confere que **não** é vencedor.
fn lance_maximo(j: Palitos) -> i64 {
    assert!(
        !lances_vencedores(j.n, j.m, true).contains(&j.m),
        "tirar o máximo ({}) venceria com {} palitos",
        j.m,
        j.n
    );
    j.m as i64
}

/// O maior múltiplo de `m` entre 1 e `ate`: o que o erro `e-divide-pelo-maior-lance` quer deixar.
fn maior_multiplo(ate: usize, m: usize) -> usize {
    (1..=ate)
        .filter(|k| k.is_multiple_of(m))
        .max()
        .expect("múltiplo")
}

/// O lance de `e-divide-pelo-maior-lance`: deixar o maior múltiplo do maior lance. Confere que **não** é vencedor.
fn lance_por_multiplo(j: Palitos) -> i64 {
    let multiplo = maior_multiplo(j.n, j.m);
    let tira = j.n - multiplo;
    assert!((1..=j.m).contains(&tira), "o lance {tira} não é permitido");
    assert!(
        !lances_vencedores(j.n, j.m, true).contains(&tira),
        "deixar o múltiplo {multiplo} venceria"
    );
    tira as i64
}

/// O erro de uma alternativa que diz um número de palitos (a posição pedida): ser múltiplo do maior lance sem ser
/// perdedora, na regra de sempre.
fn erro_multiplo(x: usize, m: usize) -> Option<&'static str> {
    (x.is_multiple_of(m) && vence_palitos(x, m, true)).then_some(DIV)
}

/// Um caso com um só lance vencedor, e os erros "máximo" e "múltiplo do maior lance" quando valem.
fn caso_palitos(j: Palitos, com_multiplo: bool) -> Caso<Especifico> {
    let mut erros = vec![(MAX, lance_maximo(j))];
    if com_multiplo {
        erros.push((DIV, lance_por_multiplo(j)));
    }
    Num {
        valor: lance(j),
        metodo: pelo_resto(j),
        erros,
    }
}

/// As alternativas numéricas, na ordem, cada uma com o erro que a regra de origem dá.
fn alternativas(xs: &[usize], m: usize, com_erro: bool) -> Vec<AlternativaNumerica> {
    xs.iter()
        .map(|x| {
            (
                *x as i64,
                if com_erro { erro_multiplo(*x, m) } else { None },
            )
        })
        .collect()
}

/// A única alternativa que é posição perdedora, pela busca.
fn a_perdedora(xs: &[usize], m: usize) -> i64 {
    so_um(
        xs.iter()
            .copied()
            .filter(|x| !vence_palitos(*x, m, true))
            .collect(),
    ) as i64
}

/// O método da aula: a perdedora é a única alternativa múltipla de `m + 1`.
fn pelo_multiplo(xs: &[usize], m: usize) -> i64 {
    so_um(
        xs.iter()
            .copied()
            .filter(|x| x.is_multiple_of(m + 1))
            .collect(),
    ) as i64
}

/// A maior perdedora abaixo de `TETO` (jogo de 1 a 4), pela busca.
fn maior_perdedora() -> i64 {
    (1..TETO)
        .filter(|n| !vence_palitos(*n, NOVO.m, true))
        .max()
        .expect("perdedora") as i64
}

/// `v-vinte`, na ordem do JSON: (texto, o lance que diz ou `None` para "Nenhum...", erro).
fn alternativas_de_vinte() -> Vec<ItemSemSolucao> {
    let lance = |t: usize, texto: &'static str| {
        let erro = if t as i64 == lance_por_multiplo_sem_checar(VINTE) {
            Some(DIV)
        } else if t == VINTE.m {
            Some(MAX)
        } else {
            None
        };
        (texto, Some(t as i64), erro)
    };
    vec![
        lance(1, "1"),
        lance(2, "2"),
        (
            "Nenhum lance garante: 20 é múltiplo de 4, e a Lia sempre completa 4",
            None,
            None,
        ),
        lance(3, "3"),
        lance(4, "4"),
    ]
}

/// O lance que sobra ao deixar o maior múltiplo do maior lance (sem exigir que ele seja permitido ou vencedor: aqui
/// não há lance vencedor).
fn lance_por_multiplo_sem_checar(j: Palitos) -> i64 {
    let multiplo = maior_multiplo(j.n, j.m);
    (j.n - multiplo) as i64
}

/// Uma alternativa de `v-regra`: o número de palitos `n` é perdedor para quem joga, segundo ela (maior lance `m`).
type RegraDeN = fn(usize, usize) -> bool;

/// `v-regra`, na ordem do JSON: (texto, a regra da alternativa, erro).
const REGRA: [(&str, RegraDeN, Option<&str>); 5] = [
    ("Múltiplo de M", |n, m| n.is_multiple_of(m), Some(DIV)),
    ("Ímpar", |n, _| n % 2 == 1, None),
    ("Múltiplo de M + 1", |n, m| n.is_multiple_of(m + 1), None),
    (
        "Um a mais que um múltiplo de M + 1",
        |n, m| n % (m + 1) == 1,
        Some(TROCA),
    ),
    ("Par", |n, _| n.is_multiple_of(2), None),
];

/// As perdedoras são os múltiplos de `PERIODO`, até 40, para qual maior lance? (`v-qual-maximo`)
fn maior_lance_do_periodo() -> i64 {
    so_um(
        (1..=9)
            .filter(|m| {
                perdedoras(40, *m, true)
                    == (0..=40)
                        .filter(|n: &usize| n.is_multiple_of(PERIODO))
                        .collect::<Vec<usize>>()
            })
            .collect(),
    ) as i64
}

/// A posição depois do lance do aluno em `s-simetria` (a Lia deixou `LIA_DEIXOU` numa pilha de `PILHA`).
fn lance_de_simetria() -> i64 {
    let (indice, quantas) = so_um(lances_pilhas(LIA_DEIXOU, PILHA));
    assert_eq!(indice, 1, "o lance vencedor é na pilha intacta");
    quantas as i64
}

/// O erro de `e-quebra-a-simetria`: esvaziar a pilha que a Lia mexeu. Confere que deixa posição vencedora para ela.
fn esvazia_a_pilha_mexida() -> i64 {
    assert!(
        vence_pilhas(0, PILHA),
        "esvaziar a pilha mexida não venceria"
    );
    LIA_DEIXOU as i64
}

/// O maior número de cartões virados sem ninguém perder: o maior subconjunto de 1 a `CARTOES` sem trio de soma
/// múltipla de 3.
fn maximo_de_cartoes() -> i64 {
    let todos: Vec<usize> = (1..=CARTOES).collect();
    (0..=CARTOES)
        .filter(|k| {
            combinacoes(&todos, *k)
                .iter()
                .any(|c| !perde(&c.iter().copied().collect()))
        })
        .max()
        .expect("subconjunto") as i64
}

/// O método da aula: por restos na divisão por 3 cabem no máximo 2 de cada resto, e só de dois restos.
fn cartoes_pelos_restos() -> i64 {
    let mut por_resto: Vec<usize> = (0..3)
        .map(|r| (1..=CARTOES).filter(|n| n % 3 == r).count().min(2))
        .collect();
    por_resto.sort_unstable_by(|a, b| b.cmp(a));
    por_resto.iter().take(2).sum::<usize>() as i64
}

/// O método de `p-dobro`: deixar a maior posição perdedora (a primeira jogada do vencedor) abaixo de `n`.
fn dobro_pelas_perdedoras() -> i64 {
    let maior = (2..BISCOITOS)
        .filter(|k| primeiras_vencedoras(*k).is_empty())
        .max()
        .expect("perdedora");
    (BISCOITOS - maior) as i64
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-vinte`: nenhum lance garante a vitória.
    Vinte,
    /// `v-regra`: as perdedoras são os múltiplos de M + 1.
    Regra,
}
use Especifico::{Regra, Vinte};

fn casos() -> Vec<Linha<Especifico>> {
    let dobro = so_um(primeiras_vencedoras(BISCOITOS)) as i64;
    vec![
        // Revisão: as peças da exposição.
        (
            "r-4-vezes-4",
            vec!["4 × 4"],
            Caso::Conta {
                valor: (4 * 4) as i64,
                metodo: ((ANCORA.m + 1) * (ANCORA.m + 1)) as i64,
            },
        ),
        (
            "r-16-menos-4",
            vec!["16 − 4"],
            Caso::Conta {
                valor: 16 - 4,
                metodo: (ANCORA.n - 1 - (ANCORA.m + 1)) as i64,
            },
        ),
        (
            "r-12-menos-4",
            vec!["12 − 4"],
            Caso::Conta {
                valor: 12 - 4,
                metodo: (ANCORA.n - 1 - 2 * (ANCORA.m + 1)) as i64,
            },
        ),
        // Exploração: 27 palitos, de 1 a 4.
        (
            "ex-perdedora",
            vec!["quem vai jogar perde"],
            Alts {
                valor: a_perdedora(&ALTERNATIVAS_EX, NOVO.m),
                metodo: pelo_multiplo(&ALTERNATIVAS_EX, NOVO.m),
                alternativas: alternativas(&ALTERNATIVAS_EX, NOVO.m, true),
            },
        ),
        ("ex-primeira", vec!["27 palitos"], caso_palitos(NOVO, true)),
        (
            "ex-resposta",
            vec!["25", "tirou 2"],
            Num {
                valor: so_um(lances_vencedores(DEIXOU - LIA_TIROU, NOVO.m, true)) as i64,
                // O método: a rodada tira o maior lance mais 1, e o aluno completa o que a Lia tirou.
                metodo: (NOVO.m + 1 - LIA_TIROU) as i64,
                // Completar só o maior lance (e não mais 1) deixa uma posição vencedora para o outro.
                erros: vec![(DIV, {
                    let tira = NOVO.m - LIA_TIROU;
                    assert!(!lances_vencedores(DEIXOU - LIA_TIROU, NOVO.m, true).contains(&tira));
                    tira as i64
                })],
            },
        ),
        (
            "ex-maior-perdedora",
            vec!["menor que 40", "começa perde"],
            Num {
                valor: maior_perdedora(),
                // O método: os múltiplos de m + 1, e o maior abaixo do teto.
                metodo: ((TETO - 1) / (NOVO.m + 1) * (NOVO.m + 1)) as i64,
                // O maior múltiplo do maior lance abaixo do teto não é perdedora.
                erros: vec![(DIV, {
                    let multiplo = maior_multiplo(TETO - 1, NOVO.m);
                    assert!(vence_palitos(multiplo, NOVO.m, true));
                    multiplo as i64
                })],
            },
        ),
        // Variação.
        (
            "v-trinta",
            vec!["30 palitos", "de 1 a 3"],
            caso_palitos(TRINTA, false),
        ),
        (
            "v-ultimo-perde",
            vec!["19 palitos", "perde"],
            Num {
                valor: so_um(lances_vencedores(ULTIMO_PERDE.n, ULTIMO_PERDE.m, false)) as i64,
                // O método: quem tira o último perde, então se deixa 1 a mais que um múltiplo de m + 1.
                metodo: ((ULTIMO_PERDE.n - 1) % (ULTIMO_PERDE.m + 1)) as i64,
                // A regra de sempre (o último ganha) dá outro lance, que aqui deixa posição vencedora.
                erros: vec![(TROCA, {
                    let sempre = lance(ULTIMO_PERDE);
                    assert!(
                        !lances_vencedores(ULTIMO_PERDE.n, ULTIMO_PERDE.m, false)
                            .contains(&(sempre as usize))
                    );
                    sempre
                })],
            },
        ),
        ("v-vinte", vec!["20 palitos", "de 1 a 3"], Proprio(Vinte)),
        (
            "v-um-por-vez",
            vec!["1 palito por vez"],
            Alts {
                valor: a_perdedora(&UM_POR_VEZ, 1),
                metodo: pelo_multiplo(&UM_POR_VEZ, 1),
                alternativas: alternativas(&UM_POR_VEZ, 1, false),
            },
        ),
        (
            "v-qual-maximo",
            vec!["0, 7, 14, 21"],
            Num {
                valor: maior_lance_do_periodo(),
                // O método: cada rodada tira o maior lance mais 1.
                metodo: (PERIODO - 1) as i64,
                // O período inteiro, tomado como o maior lance, é o erro de confundir M com M + 1.
                erros: vec![(DIV, PERIODO as i64)],
            },
        ),
        ("v-regra", vec!["quem vai jogar perde"], Proprio(Regra)),
        // Síntese.
        (
            "sv-trinta-e-nove",
            vec!["39 palitos", "de 1 a 5"],
            caso_palitos(TRINTA_E_NOVE, true),
        ),
        // Saída.
        (
            "s-trinta-e-dois",
            vec!["32 palitos", "de 1 a 6"],
            caso_palitos(TRINTA_E_DOIS, true),
        ),
        (
            "s-simetria",
            vec!["6 moedas", "deixou 2"],
            Num {
                valor: lance_de_simetria(),
                // O método: tirar da outra pilha até as duas ficarem iguais.
                metodo: (PILHA - LIA_DEIXOU) as i64,
                erros: vec![(SIM, esvazia_a_pilha_mexida())],
            },
        ),
        (
            "s-perdedora",
            vec!["1 ou 2 palitos"],
            Alts {
                valor: a_perdedora(&PERDEDORA_M2, 2),
                metodo: pelo_multiplo(&PERDEDORA_M2, 2),
                alternativas: alternativas(&PERDEDORA_M2, 2, true),
            },
        ),
        // Prática.
        (
            "p-barras",
            vec!["9 quadradinhos", "6"],
            Num {
                valor: so_um(jogadas_possiveis(&BARRAS).into_iter().collect()) as i64,
                // O método: cada jogada soma uma barra, e no fim todas têm 1 quadradinho.
                metodo: (BARRAS.iter().sum::<usize>() - BARRAS.len()) as i64,
                erros: vec![],
            },
        ),
        (
            "p-dobro",
            vec!["10 biscoitos"],
            Num {
                valor: dobro,
                metodo: dobro_pelas_perdedoras(),
                erros: vec![],
            },
        ),
        (
            "p-cartoes",
            vec!["Nove cartões", "múltipla de 3"],
            Num {
                valor: maximo_de_cartoes(),
                metodo: cartoes_pelos_restos(),
                erros: vec![],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Vinte => erros_dos_itens_sem_solucao(&alternativas_de_vinte()),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Vinte => {
            let lances = lances_vencedores(VINTE.n, VINTE.m, true);
            // O método: 20 é múltiplo de m + 1, então quem começa perde.
            assert_eq!(VINTE.n % (VINTE.m + 1), 0);
            confere_sem_solucao(p, &alternativas_de_vinte(), !lances.is_empty(), |t| {
                lances.contains(&(t as usize))
            });
        }
        Regra => {
            // Só a regra correta coincide com a busca, para todo maior lance de 1 a 6 e todo n de 0 a 40.
            confere_formulas(p, &REGRA, |regra| {
                (1..=6).all(|m| (0..=40).all(|n| regra(n, m) == !vence_palitos(n, m, true)))
            });
            // "Um a mais que um múltiplo de M + 1" é a regra do jogo em que quem tira o último perde.
            let (_, outra, _) = REGRA[3];
            assert!((1..=6).all(|m| (0..=40).all(|n| outra(n, m) == !vence_palitos(n, m, false))));
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let ciclo = NOVO.m + 1;
    confere_explicacao(
        aula,
        "ex-perdedora",
        format!(
            "múltiplos de {ciclo} ({}), porque {} + 1 = {ciclo}",
            virgulas(&perdedoras(15, NOVO.m, true)),
            NOVO.m
        ),
    );
    confere_explicacao(
        aula,
        "ex-primeira",
        format!(
            "{} = {ciclo} × {} + {}; tirando o resto, {}, você deixa {}",
            NOVO.n,
            NOVO.n / ciclo,
            NOVO.n % ciclo,
            lance(NOVO),
            NOVO.n as i64 - lance(NOVO)
        ),
    );
    confere_explicacao(
        aula,
        "ex-resposta",
        format!(
            "saem {ciclo} palitos, então você tira {ciclo} − {LIA_TIROU} = {} e deixa {}",
            ciclo - LIA_TIROU,
            DEIXOU - LIA_TIROU - (ciclo - LIA_TIROU)
        ),
    );
    confere_explicacao(
        aula,
        "ex-maior-perdedora",
        format!("{} × {ciclo} = {}", (TETO - 1) / ciclo, maior_perdedora()),
    );
    let c = TRINTA.m + 1;
    confere_explicacao(
        aula,
        "v-trinta",
        format!(
            "{} = {c} × {} + {}; tirando {} você deixa {}",
            TRINTA.n,
            TRINTA.n / c,
            TRINTA.n % c,
            lance(TRINTA),
            TRINTA.n as i64 - lance(TRINTA)
        ),
    );
    confere_explicacao(
        aula,
        "v-ultimo-perde",
        format!(
            "as posições perdedoras são {}; tirando {} você deixa {}",
            virgulas(&perdedoras(ULTIMO_PERDE.n, ULTIMO_PERDE.m, false)),
            so_um(lances_vencedores(ULTIMO_PERDE.n, ULTIMO_PERDE.m, false)),
            ULTIMO_PERDE.n - so_um(lances_vencedores(ULTIMO_PERDE.n, ULTIMO_PERDE.m, false))
        ),
    );
    confere_explicacao(aula, "v-vinte", "a Lia sempre completa 4");
    confere_explicacao(
        aula,
        "v-um-por-vez",
        "perde quem começa com número par de palitos",
    );
    // E a afirmação da explicação vale pela busca: com 1 palito por vez, as posições perdedoras são os pares.
    assert_eq!(
        perdedoras(40, 1, true),
        (0..=40).filter(|n| n % 2 == 0).collect::<Vec<usize>>()
    );
    confere_explicacao(
        aula,
        "v-qual-maximo",
        format!(
            "de {PERIODO} em {PERIODO}, e cada rodada tira o maior lance mais 1, então o maior lance é {PERIODO} − 1 = {}",
            PERIODO - 1
        ),
    );
    let c = TRINTA_E_NOVE.m + 1;
    confere_explicacao(
        aula,
        "sv-trinta-e-nove",
        format!(
            "{} = {c} × {} + {}; tirando {} você deixa {}",
            TRINTA_E_NOVE.n,
            TRINTA_E_NOVE.n / c,
            TRINTA_E_NOVE.n % c,
            lance(TRINTA_E_NOVE),
            TRINTA_E_NOVE.n as i64 - lance(TRINTA_E_NOVE)
        ),
    );
    let c = TRINTA_E_DOIS.m + 1;
    confere_explicacao(
        aula,
        "s-trinta-e-dois",
        format!(
            "{} = {c} × {} + {}; tirando {} você deixa {}",
            TRINTA_E_DOIS.n,
            TRINTA_E_DOIS.n / c,
            TRINTA_E_DOIS.n % c,
            lance(TRINTA_E_DOIS),
            TRINTA_E_DOIS.n as i64 - lance(TRINTA_E_DOIS)
        ),
    );
    confere_explicacao(
        aula,
        "s-simetria",
        format!(
            "a Lia deixou {LIA_DEIXOU} numa pilha; tirando {PILHA} − {LIA_DEIXOU} = {} da outra",
            PILHA - LIA_DEIXOU
        ),
    );
    confere_explicacao(
        aula,
        "s-perdedora",
        format!(
            "múltiplos de 3 ({}), porque 2 + 1 = 3",
            virgulas(&perdedoras(12, 2, true))
        ),
    );
    let pedacos = BARRAS.iter().sum::<usize>();
    confere_explicacao(
        aula,
        "p-barras",
        format!(
            "{} + {} = {pedacos} pedaços de 1 quadradinho, e {pedacos} − {} = {}",
            BARRAS[0],
            BARRAS[1],
            BARRAS.len(),
            pedacos - BARRAS.len()
        ),
    );
    // p-dobro: a explicação diz que o aluno come 2 e deixa 8, e 8 é a maior perdedora abaixo de 10.
    let deixa = BISCOITOS - so_um(primeiras_vencedoras(BISCOITOS));
    confere_explicacao(
        aula,
        "p-dobro",
        format!(
            "comendo {} você deixa {deixa}",
            so_um(primeiras_vencedoras(BISCOITOS))
        ),
    );
    assert!(
        primeiras_vencedoras(deixa).is_empty(),
        "{deixa} é perdedora"
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 20);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let ciclo = ANCORA.m + 1;

    // Âncora: as perdedoras até 17, de baixo para cima e de cima para baixo.
    let perdedoras_ate_17 = perdedoras(ANCORA.n, ANCORA.m, true);
    assert_eq!(perdedoras_ate_17.last(), Some(&(ANCORA.n - 1)));
    let de_cima: Vec<usize> = perdedoras_ate_17.iter().rev().copied().collect();
    let lista_perdedoras = virgulas(&perdedoras_ate_17);
    let rodadas = virgulas(&de_cima);
    // Com 5, 6 ou 7 deixa-se 4; com 8 todo lance deixa 5, 6 ou 7 (todos vencedores para o outro).
    assert!((5..=7).all(|n| vence_palitos(n, ANCORA.m, true)));
    assert!((1..=ANCORA.m).all(|t| vence_palitos(2 * ciclo - t, ANCORA.m, true)));
    assert!(!vence_palitos(ciclo, ANCORA.m, true));
    // O cuidado: tirar o máximo deixa 14; o lance vencedor de 14 é 2, que deixa 12.
    let deixa_max = ANCORA.n - ANCORA.m;
    assert!(vence_palitos(deixa_max, ANCORA.m, true));
    let resposta_da_lia = so_um(lances_vencedores(deixa_max, ANCORA.m, true));
    // 16 palitos: todo lance deixa 13, 14 ou 15, todos vencedores para a Lia, que volta a 12.
    let dezesseis = ANCORA.n - 1;
    let deixados: Vec<i64> = (1..=ANCORA.m)
        .rev()
        .map(|t| (dezesseis - t) as i64)
        .collect();
    assert!(
        deixados
            .iter()
            .all(|d| vence_palitos(*d as usize, ANCORA.m, true))
    );
    assert!(
        (1..=ANCORA.m).all(|t| lances_vencedores(dezesseis - t, ANCORA.m, true) == [ciclo - t])
    );
    // O segundo exemplo: duas pilhas iguais.
    assert!(!vence_pilhas(PILHA_EXEMPLO, PILHA_EXEMPLO));

    let resto = ANCORA.n % ciclo;
    let conta = format!("{} = {ciclo} × {} + {resto}", ANCORA.n, ANCORA.n / ciclo);
    confere_falas(
        &falas,
        &[
            format!(
                "As posições perdedoras são {lista_perdedoras}. Tire {resto} e deixe {}",
                ANCORA.n - resto
            ),
            format!("São {rodadas}, e o último é seu"),
            format!("a cada rodada saem {ciclo} palitos"),
            format!("{conta}: tire o resto, {resto} palito"),
            format!(
                "deixa {deixa_max}. A Lia tira {resposta_da_lia}, deixa {}",
                deixa_max - resposta_da_lia
            ),
            format!("qualquer lance deixa {}", lista(&deixados, "ou")),
            format!("A Lia volta a {}", dezesseis - ciclo),
            format!("duas pilhas de {PILHA_EXEMPLO} moedas"),
            format!("{} palitos, e se tira de 1 a {} por vez", NOVO.n, NOVO.m),
        ],
    );
    // A revisão guarda as peças: as três primeiras perdedoras de cima para baixo (16, 12 e 8).
    let pecas: Vec<i64> = de_cima[..3].iter().map(|n| *n as i64).collect();
    confere_pecas_da_revisao(
        aula,
        &format!("Guarde estes números: {}", lista(&pecas, "e")),
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "{} palitos; tira 1, 2 ou {}; quem tira o último ganha",
            ANCORA.n, ANCORA.m
        ),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("tire {resto} e deixe {}", ANCORA.n - resto),
    );
    confere_quadro(
        aula,
        "q-dezesseis",
        &format!("com {dezesseis}, quem começa perde"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{PILHA_EXEMPLO} e {PILHA_EXEMPLO}: quem joga em segundo copia na outra pilha"),
    );
    confere_quadro(aula, "q-tras", &format!("perdedoras: {lista_perdedoras}"));
    confere_quadro(
        aula,
        "q-completa",
        &format!(
            "Lia tira 1, 2 ou {} → você tira {}, 2 ou 1",
            ANCORA.m, ANCORA.m
        ),
    );
    confere_quadro(aula, "q-resto", &format!("{conta}: tire {resto}"));
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "tirar {} deixa {deixa_max}: a Lia tira {resposta_da_lia} e deixa {}",
            ANCORA.m,
            deixa_max - resposta_da_lia
        ),
    );
    confere_quadro(
        aula,
        "q-var-ultimo-perde",
        &format!(
            "último perde: deixe {}",
            virgulas(&perdedoras(ULTIMO_PERDE.n, ULTIMO_PERDE.m, false))
        ),
    );
    assert!(lances_vencedores(VINTE.n, VINTE.m, true).is_empty());
    confere_quadro(
        aula,
        "q-var-vinte",
        &format!(
            "{} = {ciclo} × {}: quem começa perde",
            VINTE.n,
            VINTE.n / ciclo
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "deixe sempre uma posição perdedora para o outro",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "tirando de 1 a M: perde quem fica com múltiplo de M + 1; duas pilhas iguais: copie",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-trinta",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-ultimo-perde",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-vinte",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-um-por-vez",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-qual-maximo",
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
            ("p-barras", "ref-obm-2013-n1-f3-q2"),
            ("p-dobro", "ref-obm-2014-n1-f3-q5"),
            ("p-cartoes", "ref-obm-2025-n1-q3"),
        ],
        4,
    );
}

/// Todas as listas de pilhas (partições) de `total`, com partes não crescentes.
fn particoes(total: usize, maior: usize) -> Vec<Vec<usize>> {
    if total == 0 {
        return vec![vec![]];
    }
    let mut todas = Vec::new();
    for parte in (1..=total.min(maior)).rev() {
        for mut resto in particoes(total - parte, parte) {
            resto.insert(0, parte);
            todas.push(resto);
        }
    }
    todas
}

#[test]
fn questoes_reais() {
    // OBM 2013 F3 Q2: a duração de toda partida é (total de moedas) − (número de pilhas). Conferido contra a busca em
    // toda lista de pilhas com total até 10 (a real, 19 + 13 + 6, é grande demais para enumerar).
    for total in 1..=10 {
        for pilhas in particoes(total, total) {
            assert_eq!(
                jogadas_possiveis(&pilhas),
                BTreeSet::from([total - pilhas.len()]),
                "pilhas {pilhas:?}"
            );
        }
    }
    // OBM 2014 F3 Q5: com 11 moedas e a primeira tirando 2, a segunda ganha; com 15, a primeira tem lance vencedor.
    assert!(vence_dobro(11 - 2, 4, &mut BTreeMap::new()));
    assert!(!primeiras_vencedoras(15).is_empty());
    // OBM 2025 Q3: com os números de 1 a 25 e nenhum circulado, quem joga em segundo ganha.
    assert!(!vence_circulos(&BTreeSet::new(), 25, &mut BTreeMap::new()));
    // E, com 1 a 9 (a aula), também.
    assert!(!vence_circulos(
        &BTreeSet::new(),
        CARTOES,
        &mut BTreeMap::new()
    ));
}
