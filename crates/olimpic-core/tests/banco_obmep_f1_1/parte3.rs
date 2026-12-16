//! Questões 11 a 15: pilha de caixas, segmentos do visor de uma calculadora, furos na folha dobrada, bancos de dois lugares e colar de contas.

use std::collections::BTreeSet;

use crate::comum::aulas::*;
use crate::{confere_erros_ligados, questao, sem_sufixo};

#[test]
fn q11_pilha_de_caixas() {
    // Alturas da pilha: P deitada e Q deitada, P deitada e Q em pé, P em pé e Q deitada.
    const DD: i64 = 11;
    const DE: i64 = 18;
    const ED: i64 = 19;
    let (_, p) = questao(11);
    // Força bruta: toda medida inteira de 1 a 30 das quatro posições que cumpre as três somas e é possível para uma
    // caixa de verdade (em pé ela é mais alta do que deitada).
    let mut respostas = BTreeSet::new();
    for pd in 1..=30 {
        for pe in pd + 1..=30 {
            for qd in 1..=30 {
                for qe in qd + 1..=30 {
                    if pd + qd == DD && pd + qe == DE && pe + qd == ED {
                        respostas.insert(pe + qe);
                    }
                }
            }
        }
    }
    assert!(!respostas.is_empty());
    let correta = so_um(respostas.into_iter().collect());
    // Segundo caminho (o da solução): as duas últimas somas trazem as quatro medidas, e tira-se a primeira.
    assert_eq!(correta, DE + ED - DD);
    // Regras dos erros.
    let so_a_diferenca = DE - DD;
    let tira_a_errada_1 = DD + ED - DE;
    let tira_a_errada_2 = DD + DE - ED;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (so_a_diferenca, Some("e-so-a-diferenca")),
        (correta, None),
        (tira_a_errada_1, Some("e-subtrai-a-errada")),
        (tira_a_errada_2, Some("e-subtrai-a-errada")),
        (13, None),
    ];
    let p = sem_sufixo(&p, " cm");
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["11 cm", "18 cm", "19 cm"]);
}

#[test]
fn q12_numeros_de_segmentos() {
    const TOTAL: usize = 9;
    let (q, p) = questao(12);
    // A tabela de segmentos é a da figura do JSON (é o que o aluno vê).
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let mut segmentos = [0_usize; 10];
    let mut lidos = 0;
    for ficha in figura
        .split_whitespace()
        .filter(|t| t.contains(':') && !t.ends_with(':'))
    {
        let (d, n) = ficha.split_once(':').expect("ficha d:n");
        segmentos[d.parse::<usize>().expect("algarismo")] = n.parse().expect("segmentos");
        lidos += 1;
    }
    assert_eq!(lidos, 10);
    let gasto = |n: i64| {
        algarismos(n)
            .iter()
            .map(|d| segmentos[*d as usize])
            .sum::<usize>()
    };
    // Força bruta: os números de 3 algarismos que acendem exatamente 9 segmentos no visor da calculadora.
    let correta = (100..=999).filter(|n| gasto(*n) == TOTAL).count() as i64;
    // Segundo caminho (o da solução): os grupos de algarismos e as ordens diferentes de cada um.
    let mut grupos = Vec::new();
    for a in 0..10 {
        for b in a..10 {
            for c in b..10 {
                if segmentos[a] + segmentos[b] + segmentos[c] == TOTAL {
                    grupos.push([a as i64, b as i64, c as i64]);
                }
            }
        }
    }
    let ordens = |g: &[i64; 3]| -> usize {
        permutacoes(g)
            .into_iter()
            .filter(|o| o[0] != 0)
            .collect::<BTreeSet<_>>()
            .len()
    };
    let por_grupos = grupos.iter().map(ordens).sum::<usize>() as i64;
    assert_eq!(correta, por_grupos);
    // Regras dos erros.
    let so_os_grupos = grupos.len() as i64;
    let seis_ordens = 6 * grupos.len() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (so_os_grupos, Some("e-esquece-a-ordem")),
        (12, None),
        (correta, None),
        (24, None),
        (seis_ordens, Some("e-seis-ordens")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["3 algarismos", "9 segmentos"]);
}

#[test]
fn q13_furos_na_folha() {
    // Cada furo, em coordenadas do centro da folha (as dobras são x = 0 e y = 0), visto no quadrante dobrado:
    // um longe das dobras, um sobre uma dobra e um no cruzamento das dobras.
    const FUROS: [(i64, i64); 3] = [(2, 3), (0, 2), (0, 0)];
    let (_, p) = questao(13);
    // Ao abrir, cada furo aparece refletido nas duas dobras: contam-se os pontos distintos.
    let abertos: BTreeSet<(i64, i64)> = FUROS
        .iter()
        .flat_map(|&(x, y)| [(x, y), (-x, y), (x, -y), (-x, -y)])
        .collect();
    let correta = abertos.len() as i64;
    // Segundo caminho (o da solução): 4 furos soltos, 2 sobre uma dobra e 1 no cruzamento.
    let contagem = |dobra_livre: bool, centro_livre: bool| -> i64 {
        FUROS
            .iter()
            .map(|&(x, y)| match (x == 0, y == 0) {
                (false, false) => 4,
                (true, true) if centro_livre => 4,
                (true, true) => 1,
                _ if dobra_livre => 4,
                _ => 2,
            })
            .sum()
    };
    assert_eq!(correta, contagem(false, false));
    // Regras dos erros.
    let nao_desdobra = FUROS.len() as i64;
    let dobra_como_livre = contagem(true, false);
    let centro_como_livre = contagem(false, true);
    let quatro_de_cada = 4 * FUROS.len() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (nao_desdobra, Some("e-nao-desdobra")),
        (dobra_como_livre, Some("e-dobra-como-livre")),
        (centro_como_livre, Some("e-centro-como-livre")),
        (quatro_de_cada, Some("e-quatro-de-cada")),
        (correta, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["4 camadas", "3 furos"]);
}

#[test]
fn q14_bancos_de_dois_lugares() {
    // Pessoas: meninos 0 a 2, meninas 3 a 5.
    const NOMES: [&str; 6] = ["Beto", "Caio", "Fábio", "Duda", "Gina", "Hana"];
    let (beto, caio, fabio, duda, gina, hana) = (0, 1, 2, 3, 4, 5);
    let (_, p) = questao(14);
    let menino = |x: usize| x < 3;
    // Com quem Gina senta, em cada distribuição que cumpre as regras ligadas (os lugares 2b e 2b + 1 são o banco b).
    let pares_de_gina = |misto: bool, com_hana: bool, vizinho: bool| -> BTreeSet<usize> {
        let ids: Vec<usize> = (0..6).collect();
        permutacoes(&ids)
            .into_iter()
            .filter(|lugares| {
                let banco = |x: usize| lugares.iter().position(|l| *l == x).expect("sentou") / 2;
                (!misto
                    || (0..3).all(|b| {
                        let meninos = (0..6).filter(|x| banco(*x) == b && menino(*x)).count();
                        meninos == 1
                    }))
                    && (!com_hana || banco(fabio) == banco(hana))
                    && (!vizinho || banco(beto).abs_diff(banco(gina)) == 1)
            })
            .map(|lugares| {
                let b = lugares.iter().position(|l| *l == gina).expect("sentou") / 2;
                *lugares[2 * b..2 * b + 2]
                    .iter()
                    .find(|x| **x != gina)
                    .expect("par")
            })
            .collect()
    };
    let correta = so_um(pares_de_gina(true, true, true).into_iter().collect());
    assert_eq!(correta, caio);
    // Regras dos erros: sem a regra esquecida, o par de Gina pode ser o do erro (e só ele, além da correta).
    let alem_da_correta =
        |s: BTreeSet<usize>| -> Vec<usize> { s.into_iter().filter(|x| *x != correta).collect() };
    let sem_misto = alem_da_correta(pares_de_gina(false, true, true));
    let sem_vizinho = alem_da_correta(pares_de_gina(true, true, false));
    let sem_hana = alem_da_correta(pares_de_gina(true, false, true));
    assert_eq!(
        (sem_misto.clone(), sem_vizinho.clone(), sem_hana.clone()),
        (vec![duda], vec![beto], vec![fabio])
    );
    let ordem = [duda, beto, fabio, caio, hana];
    let itens: Vec<(&str, usize, Option<&str>)> = ordem
        .iter()
        .map(|&x| {
            let erro = if sem_misto.contains(&x) {
                Some("e-esquece-menino-e-menina")
            } else if sem_vizinho.contains(&x) {
                Some("e-esquece-o-vizinho")
            } else if sem_hana.contains(&x) {
                Some("e-esquece-fabio-e-hana")
            } else {
                None
            };
            (NOMES[x], x, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 3);
    confere_formulas(&p, &itens, |x| *x == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &NOMES);
    confere_enunciado(
        &p,
        &["meninos Beto, Caio e Fábio", "meninas Duda, Gina e Hana"],
    );
    confere_enunciado(&p, &["3 bancos", "2 lugares"]);
}

/// Todas as maneiras de escrever `total` como soma de `partes` números positivos, na ordem.
fn composicoes(total: usize, partes: usize) -> Vec<Vec<usize>> {
    if partes == 1 {
        return vec![vec![total]];
    }
    (1..=total - (partes - 1))
        .flat_map(|primeira| {
            composicoes(total - primeira, partes - 1)
                .into_iter()
                .map(move |mut resto| {
                    resto.insert(0, primeira);
                    resto
                })
        })
        .collect()
}

#[test]
fn q15_colar_de_contas() {
    const CONTAS: usize = 38;
    const CLARAS: usize = 21;
    const CLARAS_COM_ESCURA: usize = 5;
    let (_, p) = questao(15);
    let escuras = CONTAS - CLARAS;
    // O colar é uma lista de `true` (clara) e `false` (escura); a conta `i` é seguida (no sentido horário) pela
    // conta `i + 1`.
    let seguinte = |colar: &[bool], i: usize| colar[(i + 1) % colar.len()];
    let contar = |colar: &[bool], clara: bool| -> usize {
        (0..colar.len())
            .filter(|&i| colar[i] == clara && !seguinte(colar, i))
            .count()
    };
    // Força bruta: colares com 5 grupos de escuras (todas as composições de 17 em 5 partes) e grupos de claras de
    // três formas diferentes: todo colar com 5 claras seguidas de escura tem 5 grupos de escuras.
    let k = CLARAS_COM_ESCURA;
    let uniforme: Vec<usize> = (0..k)
        .map(|i| CLARAS / k + usize::from(i < CLARAS % k))
        .collect();
    let grupos_de_claras = [
        uniforme,
        [vec![CLARAS - (k - 1)], vec![1; k - 1]].concat(),
        [vec![1; k - 1], vec![CLARAS - (k - 1)]].concat(),
    ];
    let mut respostas = BTreeSet::new();
    for grupos in composicoes(escuras, k) {
        for claras in &grupos_de_claras {
            assert_eq!(claras.iter().sum::<usize>(), CLARAS);
            let colar: Vec<bool> = grupos
                .iter()
                .zip(claras)
                .flat_map(|(e, c)| {
                    std::iter::repeat_n(false, *e).chain(std::iter::repeat_n(true, *c))
                })
                .collect();
            assert_eq!(colar.len(), CONTAS);
            assert_eq!(
                contar(&colar, true),
                CLARAS_COM_ESCURA,
                "claras com escura depois"
            );
            respostas.insert(contar(&colar, false) as i64);
        }
    }
    let correta = so_um(respostas.into_iter().collect());
    // Segundo caminho (o da solução): cada grupo de escuras tem uma só com clara depois.
    assert_eq!(correta, (escuras - CLARAS_COM_ESCURA) as i64);
    // Regras dos erros.
    let mesmo_numero = CLARAS_COM_ESCURA as i64;
    let conta_as_claras = (CLARAS - CLARAS_COM_ESCURA) as i64;
    let todas_as_escuras = escuras as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (mesmo_numero, Some("e-mesmo-numero")),
        (conta_as_claras, Some("e-conta-as-claras")),
        (todas_as_escuras, Some("e-todas-as-escuras")),
        (24, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["38 contas", "21 claras", "5 contas claras"]);
}
