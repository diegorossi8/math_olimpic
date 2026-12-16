//! Questões 17 a 24 (5 pontos): folha dobrada e cortada, peças de estrada numa praça, pinos que deslizam, figurinhas de
//! duas pessoas, cubo visto de três lados, cordão dobrado em U, bolas num cesto e balas numa caixa.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::comum::aulas::*;
use crate::comum::banco::mesmo_valor;
use crate::comum::figuras::{figura_da, grade};
use crate::{
    Grade, alternativas_em_ordem, confere_erros_ligados, confere_numericas, espelha_colunas,
    espelha_linhas, grade_compacta, questao, vizinhas,
};

#[test]
fn q17_folha_dobrada_e_cortada() {
    const LADO: usize = 6;
    const METADE: usize = LADO / 2;
    let (_, p) = questao(17);
    // A folha 6 por 6 (casas de 0 a 5). A 1ª dobra põe a metade de cima sobre a de baixo (r → 5 − r nas linhas 0 a 2) e a
    // 2ª põe a metade da esquerda sobre a da direita (c → 5 − c nas colunas 0 a 2): sobra o quadrado de 3 por 3 das
    // linhas e colunas 3 a 5. `primeira` e `segunda` dizem se cada dobra ainda vale.
    let imagem = |(r, c): (usize, usize), primeira: bool, segunda: bool| -> (usize, usize) {
        (
            if primeira && r < METADE {
                LADO - 1 - r
            } else {
                r
            },
            if segunda && c < METADE {
                LADO - 1 - c
            } else {
                c
            },
        )
    };
    // O canto de baixo à esquerda do quadrado dobrado: a linha mais baixa e a coluna mais à esquerda dele.
    let quadrado: Vec<(usize, usize)> = (METADE..LADO)
        .flat_map(|r| (METADE..LADO).map(move |c| (r, c)))
        .collect();
    let canto = |baixo: bool, esquerda: bool| -> (usize, usize) {
        (
            if baixo { LADO - 1 } else { METADE },
            if esquerda { METADE } else { LADO - 1 },
        )
    };
    assert!(quadrado.contains(&canto(true, true)));
    // A folha depois de desdobrar: os buracos são as casas cujo lugar dobrado é a casa cortada.
    let aberta = |cortada: (usize, usize), primeira: bool, segunda: bool| -> Grade {
        let mut folha: Grade = vec![vec!['#'; LADO]; LADO];
        for (r, linha) in folha.iter_mut().enumerate() {
            for (c, casa) in linha.iter_mut().enumerate() {
                if imagem((r, c), primeira, segunda) == cortada {
                    *casa = '.';
                }
            }
        }
        folha
    };
    let certa = aberta(canto(true, true), true, true);
    // Segundo caminho (o da solução): reflete a casa cortada pela dobra da esquerda (coluna 2 ↔ 3) e depois pela de cima.
    let (rc, cc) = canto(true, true);
    let mut buracos: BTreeSet<(usize, usize)> = BTreeSet::from([(rc, cc)]);
    buracos.extend(buracos.clone().into_iter().map(|(r, c)| (r, LADO - 1 - c)));
    buracos.extend(buracos.clone().into_iter().map(|(r, c)| (LADO - 1 - r, c)));
    assert_eq!(buracos.len(), 4);
    for (r, linha) in certa.iter().enumerate() {
        for (c, &ch) in linha.iter().enumerate() {
            assert_eq!(ch == '.', buracos.contains(&(r, c)), "casa ({r}, {c})");
        }
    }
    // Regras dos erros: desfazer só a 2ª dobra; cortar o canto em que as duas dobras se encontram (cima, esquerda);
    // cortar o canto da folha (baixo, direita).
    let so_uma_vez = aberta(canto(true, true), false, true);
    let canto_das_dobras = aberta(canto(false, true), true, true);
    let canto_da_folha = aberta(canto(true, false), true, true);
    let itens: Vec<(&str, Grade, Option<&str>)> = [
        "######/######/######/######/######/##..##",
        "######/######/##..##/##..##/######/######",
        "##..##/######/######/######/######/##..##",
        "#..###/######/######/######/######/#..###",
        ".####./######/######/######/######/.####.",
    ]
    .iter()
    .map(|t| {
        let g = grade_compacta(t);
        let erro = if g == so_uma_vez {
            Some("e-desdobra-so-uma-vez")
        } else if g == canto_das_dobras {
            Some("e-canto-das-dobras")
        } else if g == canto_da_folha {
            Some("e-canto-da-folha")
        } else {
            None
        };
        (*t, g, erro)
    })
    .collect();
    confere_formulas(&p, &itens, |g| *g == certa);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "6 por 6 casas",
            "3 por 3 casas",
            "canto de baixo à esquerda",
        ],
    );
}

#[test]
fn q18_pecas_de_estrada() {
    // Saídas da praça: 0 oeste (cidade A), 1 norte (B), 2 leste (C), 3 sul (D); 4 é o centro da peça.
    const OESTE: usize = 0;
    const NORTE: usize = 1;
    const LESTE: usize = 2;
    const SUL: usize = 3;
    const CENTRO: usize = 4;
    const PECAS: [&[(usize, usize)]; 5] = [
        &[(NORTE, SUL)],                                      // 1: reta de norte a sul
        &[(OESTE, NORTE), (LESTE, SUL)],                      // 2: duas curvas separadas
        &[(OESTE, CENTRO), (NORTE, CENTRO), (LESTE, CENTRO)], // 3: três estradas no centro
        &[
            (OESTE, CENTRO),
            (NORTE, CENTRO),
            (LESTE, CENTRO),
            (SUL, CENTRO),
        ], // 4: cruz
        &[(NORTE, LESTE)],                                    // 5: curva de norte a leste
    ];
    let (q, p) = questao(18);
    // A figura: A a oeste, B a norte, C a leste e D ao sul da praça (o ?), e a estrada de fora de A até B.
    let g = grade(figura_da(&q));
    let acha = |ch: char| -> (usize, usize) {
        so_um(
            (0..g.len())
                .flat_map(|r| (0..g[r].len()).map(move |c| (r, c)))
                .filter(|&(r, c)| g[r][c] == ch)
                .collect(),
        )
    };
    let (a, b, c, d, praca) = (acha('A'), acha('B'), acha('C'), acha('D'), acha('?'));
    assert!(a.0 == praca.0 && c.0 == praca.0 && a.1 < praca.1 && praca.1 < c.1);
    assert!(b.1 == praca.1 && d.1 == praca.1 && b.0 < praca.0 && praca.0 < d.0);
    // As quatro saídas são marcadas com + no meio de cada lado da praça, e as estradas ligam cada cidade a uma saída.
    let (oeste, leste) = ((praca.0, praca.1 - 4), (praca.0, praca.1 + 4));
    let (norte, sul) = ((praca.0 - 2, praca.1), (praca.0 + 2, praca.1));
    for saida in [oeste, leste, norte, sul] {
        assert_eq!(g[saida.0][saida.1], '+');
    }
    assert!((a.1 + 1..oeste.1).all(|k| g[a.0][k] == '-'));
    assert!((leste.1 + 1..c.1).all(|k| g[c.0][k] == '-'));
    assert!((b.0 + 1..norte.0).all(|k| g[k][b.1] == '|'));
    assert!((sul.0 + 1..d.0).all(|k| g[k][d.1] == '|'));
    // A estrada de fora sobe de A até a linha de B e vai para a direita até B.
    assert!((b.0 + 1..a.0).all(|k| g[k][a.1] == '|'));
    assert_eq!(g[b.0][a.1], '+');
    assert!((a.1 + 1..b.1).all(|k| g[b.0][k] == '-'));
    // A peça girada 90 graus no sentido horário: oeste → norte → leste → sul → oeste (o centro fica).
    let gira = |d: usize| if d == CENTRO { CENTRO } else { (d + 1) % 4 };
    // Uma peça serve quando, para alguma posição permitida, de A se chega a B e a C e (se `proibida`) não se chega a D.
    let serve = |peca: usize, girar: bool, fora: bool, proibida: bool| -> bool {
        let mut arestas: Vec<(usize, usize)> = PECAS[peca].to_vec();
        (0..if girar { 4 } else { 1 }).any(|_| {
            let mut ligacoes = arestas.clone();
            if fora {
                ligacoes.push((OESTE, NORTE));
            }
            // Busca em largura a partir de A (oeste).
            let mut alcancados: BTreeSet<usize> = BTreeSet::from([OESTE]);
            let mut fila = VecDeque::from([OESTE]);
            while let Some(x) = fila.pop_front() {
                for &(u, v) in &ligacoes {
                    for (de, para) in [(u, v), (v, u)] {
                        if de == x && alcancados.insert(para) {
                            fila.push_back(para);
                        }
                    }
                }
            }
            arestas = arestas.iter().map(|&(u, v)| (gira(u), gira(v))).collect();
            alcancados.contains(&NORTE)
                && alcancados.contains(&LESTE)
                && !(proibida && alcancados.contains(&SUL))
        })
    };
    let quantas = |girar: bool, fora: bool, proibida: bool| {
        (0..PECAS.len())
            .filter(|&k| serve(k, girar, fora, proibida))
            .count() as i64
    };
    let correta = quantas(true, true, true);
    // Servem as peças 1, 3 e 5.
    let servem: Vec<usize> = (0..PECAS.len())
        .filter(|&k| serve(k, true, true, true))
        .collect();
    assert_eq!(servem, [0, 2, 4]);
    // Regras dos erros: sem a estrada de fora; sem girar; sem a proibição de D.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (0, None),
        (
            quantas(true, false, true),
            Some("e-esquece-a-estrada-de-fora"),
        ),
        (quantas(false, true, true), Some("e-nao-gira")),
        (correta, None),
        (quantas(true, true, false), Some("e-esquece-a-proibida")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "quatro saídas",
            "estrada por fora",
            "Cinco peças",
            "não é possível chegar a D",
        ],
    );
}

#[test]
fn q19_pinos_que_deslizam() {
    const LADO: usize = 4;
    const POR_LINHA: usize = 3;
    type Mov = ((usize, usize), (usize, usize));
    let (q, p) = questao(19);
    let tab = grade(figura_da(&q));
    let casas = |ch: char| -> Vec<(usize, usize)> {
        (0..LADO)
            .flat_map(|r| (0..LADO).map(move |c| (r, c)))
            .filter(|&(r, c)| tab[r][c] == ch)
            .collect()
    };
    let (pinos, vazias) = (casas('#'), casas('.'));
    assert_eq!((pinos.len(), vazias.len()), (12, 4));
    // `linhas` e `colunas`: o tabuleiro tem exatamente 3 pinos em cada linha (coluna).
    let regras = |t: &Grade| -> (bool, bool) {
        let n = |ch: &Vec<char>| ch.iter().filter(|&&x| x == '#').count();
        (
            t.iter().all(|l| n(l) == POR_LINHA),
            (0..LADO).all(|c| (0..LADO).filter(|&r| t[r][c] == '#').count() == POR_LINHA),
        )
    };
    assert_eq!(regras(&tab), (true, true));
    // Cada movimento: um pino para uma casa vizinha que estava vazia.
    let movimentos: Vec<Mov> = pinos
        .iter()
        .flat_map(|&de| {
            vizinhas(de, LADO, LADO)
                .into_iter()
                .filter(|&(r, c)| tab[r][c] == '.')
                .map(move |para| (de, para))
        })
        .collect();
    assert_eq!(movimentos.len(), 12);
    // Força bruta: todos os pares de movimentos de pinos diferentes para casas diferentes.
    let (mut pares, mut servem, mut so_linhas, mut so_colunas) = (0, Vec::new(), 0, 0);
    for i in 0..movimentos.len() {
        for j in i + 1..movimentos.len() {
            let (m1, m2) = (movimentos[i], movimentos[j]);
            if m1.0 == m2.0 || m1.1 == m2.1 {
                continue;
            }
            pares += 1;
            let mut depois = tab.clone();
            for (de, _) in [m1, m2] {
                depois[de.0][de.1] = '.';
            }
            for (_, para) in [m1, m2] {
                depois[para.0][para.1] = '#';
            }
            let (linhas, colunas) = regras(&depois);
            so_linhas += usize::from(linhas);
            so_colunas += usize::from(colunas);
            if linhas && colunas {
                servem.push((m1, m2));
            }
        }
    }
    assert_eq!(pares, 54);
    let correta = servem.len() as i64;
    // Segundo caminho (o da solução): os dois deslizes são horizontais (trocam um pino entre duas colunas vizinhas) ou
    // verticais (entre duas linhas vizinhas), e cada par de vizinhas dá um só jeito, porque cada coluna e cada linha
    // tem uma só casa vazia.
    let vazia_da_coluna = |c: usize| vazias.iter().find(|v| v.1 == c).expect("casa vazia").0;
    let vazia_da_linha = |r: usize| vazias.iter().find(|v| v.0 == r).expect("casa vazia").1;
    let mut jeitos: Vec<(Mov, Mov)> = Vec::new();
    for c in 0..LADO - 1 {
        let (rc, rd) = (vazia_da_coluna(c), vazia_da_coluna(c + 1));
        jeitos.push((((rd, c), (rd, c + 1)), ((rc, c + 1), (rc, c))));
    }
    for r in 0..LADO - 1 {
        let (cr, cs) = (vazia_da_linha(r), vazia_da_linha(r + 1));
        jeitos.push((((r, cs), (r + 1, cs)), ((r + 1, cr), (r, cr))));
    }
    assert_eq!(jeitos.len() as i64, correta);
    for (m1, m2) in &jeitos {
        assert!(
            servem.contains(&(*m1, *m2)) || servem.contains(&(*m2, *m1)),
            "o jeito {m1:?} e {m2:?} não está entre os 6"
        );
    }
    // Regras dos erros: contar cada maneira duas vezes (em cada ordem); conferir só as linhas (ou só as colunas).
    assert_eq!(so_linhas, so_colunas);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (8, None),
        (9, None),
        (2 * correta, Some("e-conta-a-ordem")),
        (so_linhas as i64, Some("e-confere-so-uma-regra")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "12 pinos",
            "4 casas vazias",
            "exatamente 3 pinos em cada linha e em cada coluna",
        ],
    );
}

#[test]
fn q20_figurinhas_de_joca_e_malu() {
    const CADA_UM: i64 = 24;
    const FUTEBOL: i64 = 17;
    const ANIMAIS: i64 = 31;
    const TRIPLO: i64 = 3;
    let (_, p) = questao(20);
    assert_eq!(
        2 * CADA_UM,
        FUTEBOL + ANIMAIS,
        "os totais por tipo fecham com os totais das pessoas"
    );
    // Força bruta: figurinhas de futebol de Malu de 0 a 24; as de animais são o resto e valem o triplo.
    let futebol_de_malu = so_um(
        (0..=CADA_UM)
            .filter(|&f| CADA_UM - f == TRIPLO * f)
            .collect(),
    );
    let animais_de_malu = CADA_UM - futebol_de_malu;
    let correta = FUTEBOL - futebol_de_malu;
    // Os totais de Joca fecham (24 figurinhas).
    let animais_de_joca = ANIMAIS - animais_de_malu;
    assert_eq!(correta + animais_de_joca, CADA_UM);
    // Segundo caminho (o da solução): 1 parte de futebol e 3 de animais, 4 partes iguais.
    assert_eq!(CADA_UM / (1 + TRIPLO), futebol_de_malu);
    assert_eq!(CADA_UM % (1 + TRIPLO), 0);
    // Regras dos erros: Malu com 24 ÷ 3 de futebol; as figurinhas de animais de Joca.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (7, None),
        (
            FUTEBOL - CADA_UM / TRIPLO,
            Some("e-divide-o-total-por-tres"),
        ),
        (10, None),
        (correta, None),
        (animais_de_joca, Some("e-responde-os-animais")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "Joca e Malu",
            "o triplo",
            "24 figurinhas",
            "17 de futebol e 31 de animais",
        ],
    );
}

#[test]
fn q21_cubo_visto_de_tres_lados() {
    const LADO: usize = 3;
    const BRANCOS: usize = 7;
    // Colunas onde começa cada vista na figura (frente, cima, lado direito) e as linhas de desenho (1 a 3).
    const COLUNAS: [usize; 3] = [0, 9, 18];
    let (q, p) = questao(21);
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    assert_eq!(linhas.len(), 4);
    let vista = |ini: usize| -> Grade {
        (1..=LADO)
            .map(|l| linhas[l].chars().skip(ini).take(LADO).collect())
            .collect()
    };
    let (frente, cima, lado) = (vista(COLUNAS[0]), vista(COLUNAS[1]), vista(COLUNAS[2]));
    // Cada cubinho é (camada de cima para baixo, profundidade da frente para trás, coluna da esquerda para a direita).
    let mut visiveis: BTreeMap<(usize, usize, usize), char> = BTreeMap::new();
    let mut anota = |pos: (usize, usize, usize), ch: char| {
        let antes = visiveis.insert(pos, ch);
        assert!(
            antes.is_none_or(|a| a == ch),
            "as vistas discordam em {pos:?}"
        );
    };
    for l in 0..LADO {
        for c in 0..LADO {
            anota((l, 0, c), frente[l][c]); // de frente: a camada e a coluna
            anota((0, LADO - 1 - l, c), cima[l][c]); // de cima: a linha de baixo do desenho é a frente
            anota((l, c, LADO - 1), lado[l][c]); // do lado direito: a coluna da esquerda do desenho é a frente
        }
    }
    assert_eq!(visiveis.len(), 19);
    let brancos_visiveis = visiveis.values().filter(|&&c| c == '.').count();
    let escondidos: Vec<(usize, usize, usize)> = (0..LADO)
        .flat_map(|l| (0..LADO).flat_map(move |d| (0..LADO).map(move |c| (l, d, c))))
        .filter(|pos| !visiveis.contains_key(pos))
        .collect();
    assert_eq!(escondidos.len(), 8);
    // Força bruta: as 2^8 cores dos escondidos; só uma deixa o cubo com 7 brancos.
    let tuplas_dos_escondidos = tuplas(&[2; 8]);
    assert_eq!(tuplas_dos_escondidos.len(), 256);
    let servem: Vec<Vec<usize>> = tuplas_dos_escondidos
        .into_iter()
        .filter(|cores| brancos_visiveis + cores.iter().sum::<usize>() == BRANCOS)
        .collect();
    let cores_dos_escondidos = so_um(servem);
    assert!(
        cores_dos_escondidos.iter().all(|&c| c == 0),
        "os escondidos são cinza"
    );
    // Os cinza da face de trás (profundidade 2): os que aparecem e os escondidos (todos cinza).
    let cor = |pos: (usize, usize, usize)| visiveis.get(&pos).copied().unwrap_or('#');
    let cinza_atras = |so_visiveis: bool| -> i64 {
        (0..LADO)
            .flat_map(|l| (0..LADO).map(move |c| (l, LADO - 1, c)))
            .filter(|pos| (!so_visiveis || visiveis.contains_key(pos)) && cor(*pos) == '#')
            .count() as i64
    };
    let correta = cinza_atras(false);
    // Segundo caminho: a face de trás tem 9 cubinhos e o único branco dela é um dos visíveis.
    let brancos_atras = (0..LADO)
        .flat_map(|l| (0..LADO).map(move |c| (l, LADO - 1, c)))
        .filter(|pos| cor(*pos) == '.')
        .count() as i64;
    assert_eq!(correta, (LADO * LADO) as i64 - brancos_atras);
    // Regras dos erros: só os cinza que aparecem; os cinza da face da frente; os 8 escondidos somados aos que aparecem.
    let cinza_da_frente = frente.iter().flatten().filter(|&&c| c == '#').count() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (cinza_atras(true), Some("e-esquece-os-escondidos")),
        (cinza_da_frente, Some("e-copia-a-frente")),
        (6, None),
        (correta, None),
        (
            cinza_atras(true) + escondidos.len() as i64,
            Some("e-soma-os-oito-escondidos"),
        ),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "27 cubinhos",
            "exatamente 7 cubinhos brancos",
            "face de trás",
        ],
    );
}

#[test]
fn q22_cordao_dobrado() {
    const CONTAS: &str = "PBBCPCCB";
    let (_, p) = questao(22);
    let contas: Vec<char> = CONTAS.chars().collect();
    let metade = contas.len() / 2;
    let nome = |c: &char| match c {
        'P' => "preta",
        'B' => "branca",
        'C' => "cinza",
        outra => panic!("conta desconhecida {outra}"),
    };
    let descricao = contas.iter().map(nome).collect::<Vec<_>>().join(", ");
    // Primeiro caminho: a conta i fica na fileira de cima, coluna i, se for das primeiras; senão na de baixo, na coluna
    // `7 − i` (volta em sentido contrário). As outras posições são o giro de meia volta e os espelhos.
    let coloca = |gira: &dyn Fn((usize, usize)) -> (usize, usize)| -> String {
        let mut g: Grade = vec![vec!['.'; metade]; 2];
        for (i, &c) in contas.iter().enumerate() {
            let pos = if i < metade {
                (0, i)
            } else {
                (1, contas.len() - 1 - i)
            };
            let (r, k) = gira(pos);
            g[r][k] = c;
        }
        em_texto(&g)
    };
    let ultima = metade - 1;
    let posicoes: BTreeSet<String> = [
        coloca(&|pos| pos),
        coloca(&|(r, c)| (1 - r, ultima - c)),
        coloca(&|(r, c)| (r, ultima - c)),
        coloca(&|(r, c)| (1 - r, c)),
    ]
    .into_iter()
    .collect();
    assert_eq!(posicoes.len(), 4);
    // Segundo caminho: a figura de partida e os espelhos de grade.
    let base: Grade = vec![
        contas[..metade].to_vec(),
        contas[metade..].iter().rev().copied().collect(),
    ];
    let por_espelhos: BTreeSet<String> = [
        base.clone(),
        espelha_linhas(&espelha_colunas(&base)),
        espelha_colunas(&base),
        espelha_linhas(&base),
    ]
    .iter()
    .map(em_texto)
    .collect();
    assert_eq!(posicoes, por_espelhos);
    // Regras dos erros: a fileira de volta sem inverter; só uma fileira invertida (a de cima).
    let sem_inverter = format!(
        "{}/{}",
        contas[..metade].iter().collect::<String>(),
        contas[metade..].iter().collect::<String>()
    );
    let inverte_so_uma = format!(
        "{}/{}",
        contas[..metade].iter().rev().collect::<String>(),
        base[1].iter().collect::<String>()
    );
    let itens: Vec<(&str, String, Option<&str>)> = [
        "CBBP/BCCP",
        "PBBC/BCPC",
        "PBBC/PCCB",
        "PCBC/CBBP",
        "PCCB/CBBP",
    ]
    .iter()
    .map(|t| {
        let erro = if *t == sem_inverter {
            Some("e-sem-inverter")
        } else if *t == inverte_so_uma {
            Some("e-inverte-so-uma-fileira")
        } else {
            None
        };
        (*t, t.to_string(), erro)
    })
    .collect();
    confere_formulas(&p, &itens, |t| posicoes.contains(t));
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "8 contas",
            descricao.as_str(),
            "em forma de U",
            "4ª conta ao lado da 5ª",
        ],
    );
}

/// A figura de duas fileiras como a alternativa a escreve: `"PBBC/BCCP"`.
fn em_texto(g: &Grade) -> String {
    g.iter()
        .map(|l| l.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("/")
}

#[test]
fn q23_bolas_no_cesto() {
    // Cada bola: (cor, tamanho, estampa) com V vermelha / A azul, g grande / p pequena, l listrada / s lisa.
    const BOLAS: [(char, char, char); 10] = [
        ('V', 'p', 'l'),
        ('V', 'p', 's'),
        ('A', 'g', 'l'),
        ('A', 'g', 'l'),
        ('A', 'g', 's'),
        ('A', 'p', 'l'),
        ('A', 'p', 'l'),
        ('A', 'p', 's'),
        ('A', 'p', 's'),
        ('A', 'p', 's'),
    ];
    const NOMES: [&str; 3] = ["Pietra", "Caetano", "Nalu"]; // a ordem em que o enunciado cita os três
    const LEVARAM: [usize; 3] = [1, 2, 4];
    let (_, p) = questao(23);
    // A regra de cada pessoa: leva todas as bolas do cesto que combinam com ela.
    let leva = |quem: usize, bola: &(char, char, char)| match quem {
        0 => bola.0 == 'V',
        1 => bola.1 == 'g',
        _ => bola.2 == 'l',
    };
    // Quanto cada pessoa leva, indo ao cesto na `ordem` (devolve as quantidades na ordem das pessoas 0, 1 e 2).
    let quantidades = |ordem: &[usize]| -> Vec<usize> {
        let mut cesto: Vec<(char, char, char)> = BOLAS.to_vec();
        let mut levou = vec![0; 3];
        for &quem in ordem {
            levou[quem] = cesto.iter().filter(|b| leva(quem, b)).count();
            cesto.retain(|b| !leva(quem, b));
        }
        levou
    };
    let ordenadas = |v: &[usize]| {
        let mut v = v.to_vec();
        v.sort_unstable();
        v
    };
    // Força bruta: as 3! = 6 ordens; só uma leva 1, 2 e 4 bolas.
    let ordens = permutacoes(&[0_usize, 1, 2]);
    assert_eq!(ordens.len(), 6);
    let certa = so_um(
        ordens
            .iter()
            .filter(|o| ordenadas(&quantidades(o)) == LEVARAM)
            .cloned()
            .collect(),
    );
    // O que as outras ordens dão (para a solução): 2-3-2, 3-2-2, 3-3-1 e duas vezes 5-1-1.
    let mut outras: Vec<Vec<usize>> = ordens
        .iter()
        .filter(|o| **o != certa)
        .map(|o| ordenadas(&quantidades(o)))
        .collect();
    outras.sort();
    assert_eq!(
        outras,
        [
            vec![1, 1, 5],
            vec![1, 1, 5],
            vec![1, 3, 3],
            vec![2, 2, 3],
            vec![2, 2, 3]
        ]
    );
    // Regra do erro: a ordem em que o enunciado cita os três.
    let da_lista: Vec<usize> = vec![0, 1, 2];
    assert_ne!(ordenadas(&quantidades(&da_lista)), LEVARAM);
    let itens: Vec<(&str, Vec<usize>, Option<&str>)> = [
        "Caetano, Nalu, Pietra",
        "Caetano, Pietra, Nalu",
        "Nalu, Pietra, Caetano",
        "Pietra, Caetano, Nalu",
        "Pietra, Nalu, Caetano",
    ]
    .iter()
    .map(|t| {
        let ordem: Vec<usize> = t
            .split(", ")
            .map(|n| NOMES.iter().position(|x| *x == n).expect("nome"))
            .collect();
        let erro = (ordem == da_lista).then_some("e-ordem-da-lista");
        (*t, ordem, erro)
    })
    .collect();
    confere_formulas(&p, &itens, |o| *o == certa);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "10 bolas",
            "1 bola, 2 bolas e 4 bolas",
            "Pietra sempre leva todas as bolas vermelhas",
            "Caetano leva todas as grandes",
            "Nalu leva todas as listradas",
        ],
    );
}

#[test]
fn q24_balas_na_caixa() {
    const LINHAS: usize = 2;
    const COLUNAS: usize = 4;
    // A figura é o dado: os números escritos em 4 casas (as pistas); o ponto é casa sem número.
    let (q, p) = questao(24);
    let pistas: Vec<((usize, usize), i64)> = figura_da(&q)
        .lines()
        .enumerate()
        .flat_map(|(r, l)| {
            l.split_whitespace()
                .enumerate()
                .filter_map(move |(c, t)| t.parse().ok().map(|v| ((r, c), v)))
        })
        .collect();
    assert_eq!(pistas, [((0, 1), 5), ((0, 3), 2), ((1, 1), 5), ((1, 3), 2)]);
    // Força bruta: cada casa tem de 1 a 6 balas (6^8 = 1 679 616 casos); a pista diz a soma das casas vizinhas.
    let mut cenarios = Vec::new();
    let mut balas = [1_i64; LINHAS * COLUNAS];
    let mut examinados = 0_u64;
    loop {
        examinados += 1;
        let soma_das_vizinhas = |pos: (usize, usize)| -> i64 {
            vizinhas(pos, LINHAS, COLUNAS)
                .iter()
                .map(|&(r, c)| balas[r * COLUNAS + c])
                .sum()
        };
        if pistas.iter().all(|&(pos, v)| soma_das_vizinhas(pos) == v) {
            cenarios.push(balas);
        }
        // Próximo caso (como um contador de 8 algarismos de 1 a 6).
        let Some(k) = (0..balas.len()).find(|&k| balas[k] < 6) else {
            break;
        };
        balas[k] += 1;
        balas[..k].iter_mut().for_each(|b| *b = 1);
    }
    assert_eq!(examinados, 6_u64.pow(8));
    assert_eq!(cenarios.len(), 9);
    assert!(
        cenarios.iter().flatten().all(|&b| b <= 3),
        "nenhuma casa passa de 3 balas"
    );
    let correta = mesmo_valor(cenarios.iter().map(|c| c.iter().sum::<i64>()));
    // Segundo caminho (o da solução): as vizinhas dos dois 5 cobrem as 6 casas das três primeiras colunas, uma vez cada;
    // as vizinhas de cada 2 são 2 casas com ao menos 1 bala e soma 2, então cada uma tem 1.
    let mut cobertas: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for &(pos, _) in pistas.iter().filter(|pista| pista.1 == 5) {
        for v in vizinhas(pos, LINHAS, COLUNAS) {
            *cobertas.entry(v).or_default() += 1;
        }
    }
    assert_eq!(cobertas.len(), 6);
    assert!(cobertas.values().all(|&n| n == 1));
    assert!(cobertas.keys().all(|&(_, c)| c < 3));
    let soma_dos_cinco: i64 = pistas
        .iter()
        .filter(|pista| pista.1 == 5)
        .map(|pista| pista.1)
        .sum();
    for &(pos, _) in pistas.iter().filter(|pista| pista.1 == 2) {
        assert_eq!(vizinhas(pos, LINHAS, COLUNAS).len(), 2);
    }
    let ultima_coluna = LINHAS as i64; // 1 bala em cada uma das casas da última coluna
    assert_eq!(correta, soma_dos_cinco + ultima_coluna);
    // Regras dos erros: só as pistas dos 5 (sem a última coluna); a soma das quatro pistas.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (8, None),
        (soma_dos_cinco, Some("e-esquece-a-ultima-coluna")),
        (11, None),
        (correta, None),
        (
            pistas.iter().map(|pista| pista.1).sum(),
            Some("e-soma-as-pistas"),
        ),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "2 linhas e 4 colunas",
            "ao menos 1 bala",
            "sem contar as balas da própria casa",
        ],
    );
}
