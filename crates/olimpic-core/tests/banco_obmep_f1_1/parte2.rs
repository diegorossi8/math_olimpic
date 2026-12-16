//! Questões 6 a 10: contas com fração, faixas e triângulo, fila de cinco, copos de suco e cadeiras em zigue-zague.

use crate::comum::aulas::*;
use crate::{confere_erros_ligados, questao, sem_sufixo};

#[test]
fn q06_conta_que_nao_serve() {
    let (_, p) = questao(6);
    let f = Fr::de;
    let valor_certo = Fr::novo(2, 3) * f(18);
    assert_eq!(valor_certo, f(12));
    // Cada alternativa: o texto, o valor da conta (refeito em Rust) e o erro de quem a escolhe sem calcular.
    let itens: Vec<(&str, Fr, Option<&str>)> = vec![
        ("18 ÷ 3 × 2", f(18) / f(3) * f(2), None),
        (
            "18 × 2 ÷ 3",
            f(18) * f(2) / f(3),
            Some("e-ordem-muda-o-valor"),
        ),
        ("2/3 × 18", Fr::novo(2, 3) * f(18), None),
        (
            "18 ÷ 3 + 18 ÷ 3",
            f(18) / f(3) + f(18) / f(3),
            Some("e-soma-nao-serve"),
        ),
        ("18 ÷ 2 × 3", f(18) / f(2) * f(3), None),
    ];
    // A que não serve é a única com valor diferente (e dá 3/2 de 18).
    confere_formulas(&p, &itens, |v| *v != valor_certo);
    assert_eq!(itens[4].1, Fr::novo(3, 2) * f(18));
    // As duas escolhidas por engano valem 12: a "ordem" tem os mesmos números da primeira, só em outra ordem, e a
    // "soma" é a única conta com "+".
    let numeros = |t: &str| {
        let mut n = numeros_do_texto(t);
        n.sort();
        n
    };
    assert_eq!(numeros(itens[1].0), numeros(itens[0].0));
    assert_eq!(itens[1].1, valor_certo);
    assert_eq!(itens[3].1, valor_certo);
    assert_eq!(itens.iter().filter(|i| i.0.contains('+')).count(), 1);
    assert!(itens[3].0.contains('+'));
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["2/3", "18 balas"]);
}

#[test]
fn q07_faixas_e_triangulo() {
    const FAIXAS: i64 = 5;
    const PINTADAS: i64 = 2; // as de baixo
    let (q, p) = questao(7);
    // A figura: 2 linhas de texto por faixa, e # só nas linhas das faixas de baixo.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let corpo: Vec<&str> = figura
        .lines()
        .filter(|l| l.starts_with('|') || l.starts_with('+'))
        .collect();
    assert_eq!(
        corpo.len() as i64,
        2 + 2 * FAIXAS,
        "bordas e 2 linhas por faixa"
    );
    let com_tinta: Vec<usize> = corpo
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains('#'))
        .map(|(i, _)| i)
        .collect();
    let primeira = (1 + 2 * (FAIXAS - PINTADAS)) as usize;
    assert_eq!(
        com_tinta,
        (primeira..primeira + 2 * PINTADAS as usize).collect::<Vec<_>>()
    );

    // Retângulo de lados 1 × 1; o triângulo tem vértice no topo e a largura cresce com a profundidade.
    let f = Fr::de;
    let metade = Fr::novo(1, 2);
    let triangulo = metade; // base 1 × altura 1 ÷ 2
    let altura = Fr::novo(1, FAIXAS);
    // Faixa k (de cima, a partir de 1): trapézio de larguras (k − 1)/n e k/n e altura 1/n.
    let faixa = |k: i64| (Fr::novo(k - 1, FAIXAS) + Fr::novo(k, FAIXAS)) / f(2) * altura;
    let pintada: Fr = (FAIXAS - PINTADAS + 1..=FAIXAS)
        .map(faixa)
        .fold(f(0), |a, b| a + b);
    let de_cima: Fr = (1..=PINTADAS).map(faixa).fold(f(0), |a, b| a + b);
    assert_eq!((1..=FAIXAS).map(faixa).fold(f(0), |a, b| a + b), triangulo);
    // Segundo caminho (o da solução, sem semelhança): o triângulo se divide em FAIXAS² triângulos pequenos iguais
    // e a faixa k tem 2k − 1 deles, ou seja, (2k − 1)/FAIXAS² do triângulo.
    let pequenos = FAIXAS * FAIXAS;
    let por_contagem = |k: i64| Fr::novo(2 * k - 1, pequenos);
    for k in 1..=FAIXAS {
        assert_eq!(faixa(k), triangulo * por_contagem(k), "faixa {k}");
    }
    assert_eq!((1..=FAIXAS).map(|k| 2 * k - 1).sum::<i64>(), pequenos);
    let contados: i64 = (FAIXAS - PINTADAS + 1..=FAIXAS).map(|k| 2 * k - 1).sum();
    assert_eq!(contados, 16, "7 + 9 triângulos pequenos de 25");
    assert_eq!(pintada, triangulo * Fr::novo(contados, pequenos));
    // Regras dos erros.
    let faixas_de_cima = de_cima;
    let faixas_de_area_igual = triangulo * Fr::novo(PINTADAS, FAIXAS);
    let faixas_inteiras = Fr::novo(PINTADAS, FAIXAS);
    let complemento = f(1) - pintada;
    let alts: Vec<AlternativaNumerica<Fr>> = vec![
        (faixas_de_cima, Some("e-faixas-de-cima")),
        (faixas_de_area_igual, Some("e-faixas-de-area-igual")),
        (pintada, None),
        (faixas_inteiras, Some("e-faixas-inteiras")),
        (complemento, Some("e-complemento")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == pintada);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["5 faixas", "2 faixas de baixo"]);
}

#[test]
fn q08_fila_de_cinco() {
    const NOMES: [&str; 5] = ["Rita", "Zeca", "Nina", "Otto", "Paulo"];
    let (rita, zeca, nina, otto, paulo) = (0, 1, 2, 3, 4);
    let (_, p) = questao(8);
    let posicao =
        |fila: &[usize], quem: usize| fila.iter().position(|x| *x == quem).expect("na fila");
    // Todas as filas que cumprem as pistas; `invertida` lê "logo atrás" como "logo à frente" e `ultima` diz se vale
    // a pista "Rita não fica no fim da fila".
    let filas = |ultima: bool, invertida: bool| -> Vec<Vec<usize>> {
        permutacoes(&[rita, zeca, nina, otto, paulo])
            .into_iter()
            .filter(|f| {
                let colado = if invertida {
                    posicao(f, zeca) + 1 == posicao(f, paulo)
                } else {
                    posicao(f, zeca) == posicao(f, paulo) + 1
                };
                colado
                    && posicao(f, otto) < posicao(f, nina)
                    && posicao(f, nina) < posicao(f, rita)
                    && (!ultima || f[4] != rita)
            })
            .collect()
    };
    let unica = so_um(filas(true, false));
    let correta = unica[4];
    // Segundo caminho: o bloco Paulo-Zeca entra em uma das 4 posições da ordem Otto, Nina, Rita.
    let base = [otto, nina, rita];
    let por_blocos: Vec<Vec<usize>> = (0..=3)
        .map(|i| {
            let mut f = base.to_vec();
            f.splice(i..i, [paulo, zeca]);
            f
        })
        .filter(|f| f[4] != rita)
        .collect();
    assert_eq!(so_um(por_blocos), unica);
    // Regras dos erros.
    let ultimos = |fs: Vec<Vec<usize>>| -> Vec<usize> {
        let mut u: Vec<usize> = fs.iter().map(|f| f[4]).collect();
        u.sort();
        u.dedup();
        u
    };
    let sem_a_pista = ultimos(filas(false, false));
    assert_eq!(sem_a_pista, [rita, zeca]);
    let esquece: Vec<usize> = sem_a_pista.into_iter().filter(|u| *u != correta).collect();
    let invertida = ultimos(filas(true, true));
    assert_eq!(invertida.len(), 1);
    let itens: Vec<(&str, usize, Option<&str>)> = NOMES
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let erro = if esquece.contains(&i) {
                Some("e-esquece-uma-pista")
            } else if invertida.contains(&i) {
                Some("e-atras-vira-frente")
            } else {
                None
            };
            (*n, i, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 2);
    confere_formulas(&p, &itens, |i| *i == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &NOMES);
}

#[test]
fn q09_copos_de_suco() {
    let (_, p) = questao(9);
    let f = Fr::de;
    let litros = f(15);
    let copo = Fr::novo(3, 4);
    // Força bruta: o maior número de copos cheios que cabe nos 15 litros.
    let correta = (0..)
        .take_while(|n| f(*n) * copo <= litros)
        .last()
        .expect("ao menos um copo");
    assert_eq!(f(correta) * copo, litros, "cabe sem sobrar");
    // Segundo caminho (o da solução): 3 litros dão 4 copos; 15 litros são 5 grupos de 3 litros.
    let copos_em_3_litros = f(3) / copo;
    assert_eq!(copos_em_3_litros * (litros / f(3)), f(correta));
    // Regras dos erros.
    let so_o_denominador = litros / Fr::novo(1, 4);
    let multiplica = litros * copo;
    let so_o_numerador = litros / f(3);
    let alts: Vec<AlternativaNumerica<Fr>> = vec![
        (f(correta), None),
        (so_o_denominador, Some("e-esquece-o-numerador")),
        (multiplica, Some("e-multiplica")),
        (so_o_numerador, Some("e-divide-pelo-numerador")),
        (f(18), None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == f(correta));
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["15 litros", "3/4 de litro"]);
}

#[test]
fn q10_cadeiras_em_zigue_zague() {
    const POR_FILEIRA: i64 = 5;
    const CADEIRA: i64 = 87;
    let (_, p) = questao(10);
    // Força bruta: numera as cadeiras fileira a fileira, a 1ª da esquerda para a direita, a 2ª ao contrário...
    let coluna_numerando = |cadeira: i64| -> i64 {
        let mut n = 0;
        for fileira in 1.. {
            let cadeiras: Vec<i64> = (1..=POR_FILEIRA).map(|c| n + c).collect();
            n += POR_FILEIRA;
            if cadeira <= n {
                let da_esquerda = if fileira % 2 == 1 {
                    cadeiras
                } else {
                    cadeiras.into_iter().rev().collect()
                };
                return da_esquerda
                    .iter()
                    .position(|c| *c == cadeira)
                    .expect("na fileira") as i64
                    + 1;
            }
        }
        unreachable!()
    };
    let correta = coluna_numerando(CADEIRA);
    // Segundo caminho (o da solução): fileira e resto da divisão; fileira par volta.
    let (fileira, resto) = ((CADEIRA - 1) / POR_FILEIRA + 1, (CADEIRA - 1) % POR_FILEIRA);
    let pelo_resto = if fileira % 2 == 1 {
        resto + 1
    } else {
        POR_FILEIRA - resto
    };
    assert_eq!(correta, pelo_resto);
    // Regra do erro: conta sempre da esquerda para a direita.
    let sem_zigue_zague = resto + 1;
    // As alternativas saem fora de ordem (o aluno não acha a resposta pela posição).
    let ordem_das_colunas = [5, 2, 1, 4, 3];
    assert_eq!(
        ordem_das_colunas
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>(),
        (1..=POR_FILEIRA).collect()
    );
    let alts: Vec<AlternativaNumerica<i64>> = ordem_das_colunas
        .iter()
        .map(|&c| (c, (c == sem_zigue_zague).then_some("e-sem-zigue-zague")))
        .collect();
    let p = sem_sufixo(&p, "ª coluna");
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["87", "5 cadeiras", "a partir do 1"]);
}
