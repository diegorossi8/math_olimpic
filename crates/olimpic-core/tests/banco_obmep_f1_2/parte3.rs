//! Questões 11 a 15: peça que completa a folha, robô que repete passos, carrinhos nos trilhos, roteiro pela rua da feira
//! e construção de cubos.

use std::collections::BTreeSet;

use crate::comum::aulas::*;
use crate::comum::banco::mesmo_valor;
use crate::comum::figuras::*;
use crate::{Ponto, confere_erros_ligados, questao};

/// A figura de uma peça como texto de `#` e pontos, uma linha depois da outra separadas por `/` (as alternativas da
/// q11 escrevem assim), no menor retângulo que a contém.
fn peca_em_texto(casas: &[Pos]) -> String {
    let altura = casas.iter().map(|p| p.0).max().expect("peça") + 1;
    let largura = casas.iter().map(|p| p.1).max().expect("peça") + 1;
    (0..altura)
        .map(|r| {
            (0..largura)
                .map(|c| if casas.contains(&(r, c)) { '#' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// A peça escrita como as alternativas da q11 (`###/#.#`): as casas com `#`, normalizadas.
fn peca_do_texto(texto: &str) -> Vec<Pos> {
    let linhas: Vec<&str> = texto.split('/').collect();
    normaliza(casas_cheias(&linhas))
}

#[test]
fn q11_peca_que_completa_a_folha() {
    let (q, p) = questao(11);
    let figura: Vec<&str> = figura_da(&q).lines().collect();
    let peca_p = normaliza(casas_cheias(&figura));
    assert_eq!(peca_p.len(), 8);
    // A folha é 4 × 5 (ou 5 × 4, com a folha girada).
    let folha = |h: i32, l: i32| -> BTreeSet<Pos> {
        (0..h).flat_map(|r| (0..l).map(move |c| (r, c))).collect()
    };
    let folhas = [folha(4, 5), folha(5, 4)];
    assert!(folhas.iter().all(|f| f.len() == 20));
    // As alternativas lidas do JSON, na ordem; todas têm as 12 casas que faltam, então só o encaixe decide.
    let (alts, _) = alternativas(&p);
    let textos: Vec<String> = alts.iter().map(|a| a.texto.clone()).collect();
    let mut em_ordem = textos.clone();
    em_ordem.sort();
    assert_eq!(
        textos, em_ordem,
        "alternativas em ordem alfabética do texto"
    );
    let pecas: Vec<Vec<Pos>> = textos.iter().map(|t| peca_do_texto(t)).collect();
    assert!(pecas.iter().all(|c| c.len() == 12));
    assert!(
        textos
            .iter()
            .zip(&pecas)
            .all(|(t, c)| peca_em_texto(c) == *t)
    );
    // Força bruta: todas as posições das duas peças em cada folha. A peça encaixa se as duas cobrem a folha sem
    // sobrepor (girando, sem virar); `virando` deixa virar a alternativa do avesso. A menor sobreposição mede o
    // quanto uma alternativa se afasta do encaixe.
    let encaixa = |c: &Vec<Pos>, virar: bool| {
        folhas
            .iter()
            .any(|f| !pecas_cobrem(f, &[peca_p.clone(), c.clone()], true, virar).is_empty())
    };
    let menor_sobreposicao = |c: &Vec<Pos>| -> usize {
        folhas
            .iter()
            .flat_map(|f| {
                let da_p = colocacoes(f, &peca_p, true, false);
                let da_c = colocacoes(f, c, true, false);
                da_p.into_iter()
                    .flat_map(move |a| {
                        da_c.clone()
                            .into_iter()
                            .map(move |b| a.intersection(&b).count())
                    })
                    .collect::<Vec<_>>()
            })
            .min()
            .expect("há posições")
    };
    let giradas: Vec<bool> = pecas.iter().map(|c| encaixa(c, false)).collect();
    let viradas: Vec<bool> = pecas.iter().map(|c| encaixa(c, true)).collect();
    assert_eq!(giradas, [true, false, false, false, false]);
    assert_eq!(viradas, [true, false, false, true, false]);
    let sobreposicoes: Vec<usize> = pecas.iter().map(menor_sobreposicao).collect();
    assert_eq!(sobreposicoes, [0, 1, 2, 2, 1]);
    // Segundo caminho (o da solução): P no canto de cima à esquerda; as 12 casas que sobram formam uma figura que é
    // a alternativa certa girada um quarto de volta no sentido horário.
    let certa = so_um(
        giradas
            .iter()
            .enumerate()
            .filter(|&(_, &g)| g)
            .map(|(i, _)| i)
            .collect(),
    );
    let sobra: Vec<Pos> = normaliza(folhas[0].iter().copied().filter(|c| !peca_p.contains(c)));
    let girada_um_quarto = normaliza(pecas[certa].iter().map(|&(r, c)| (c, -r)));
    assert_eq!(sobra, girada_um_quarto);
    assert_eq!(peca_em_texto(&sobra), "..##/#.##/####/.###");
    confere_explicacao_da(&p, peca_em_texto(&sobra));
    // Regras dos erros: quase encaixa = só uma casa sobreposta; só encaixa virando.
    let itens: Vec<(&str, usize, Option<&str>)> = textos
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let erro = if !giradas[i] && viradas[i] {
                Some("e-vira-a-peca")
            } else if !giradas[i] && sobreposicoes[i] == 1 {
                Some("e-quase-encaixa")
            } else {
                None
            };
            (t.as_str(), i, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 3);
    confere_formulas(&p, &itens, |&i| giradas[i]);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &["4 × 5 casas", "a peça P da figura", "não viradas do avesso"],
    );
}

type Passo = (i64, i64);

#[test]
fn q12_robo_que_repete() {
    // Vira à esquerda (-1), à esquerda, à direita (+1), à direita, depois de cada metro. Norte para cima.
    const GIROS: [i64; 4] = [-1, -1, 1, 1];
    const METROS: i64 = 250;
    const DIRECOES: [Passo; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let (_, p) = questao(12);
    let posicao_apos = |metros: i64| -> Passo {
        let (mut x, mut y, mut direcao) = (0, 0, 0_i64);
        for k in 0..metros {
            x += DIRECOES[direcao as usize].0;
            y += DIRECOES[direcao as usize].1;
            direcao = (direcao + GIROS[(k % 4) as usize]).rem_euclid(4);
        }
        (x, y)
    };
    // Força bruta: anda os 250 m, um a um.
    let correta = posicao_apos(METROS);
    assert_eq!(correta, (-125, 1));
    // Segundo caminho (o da solução): cada repetição de 4 m desloca 2 m para oeste e deixa o robô virado para o
    // norte; 250 = 4 × 62 + 2.
    let (voltas, resto) = (METROS / 4, METROS % 4);
    assert_eq!((voltas, resto), (62, 2));
    let uma_repeticao = posicao_apos(4);
    assert_eq!(uma_repeticao, (-2, 0));
    let sobra = posicao_apos(resto);
    assert_eq!(
        (
            voltas * uma_repeticao.0 + sobra.0,
            voltas * uma_repeticao.1 + sobra.1
        ),
        correta
    );
    // Regras dos erros.
    let esquece_o_deslocamento = posicao_apos(resto);
    let um_metro_por_repeticao = (
        voltas * (uma_repeticao.0 / 2) + sobra.0,
        voltas * (uma_repeticao.1 / 2) + sobra.1,
    );
    let esquece_o_resto = posicao_apos(4 * voltas);
    let conta_a_partida = posicao_apos(METROS + 1);
    let texto = |(x, y): Passo| {
        let a_oeste = format!("{} m a oeste", -x);
        let completo = if y == 0 {
            a_oeste
        } else {
            format!("{a_oeste} e {y} m ao norte")
        };
        format!("{completo} do ponto O")
    };
    let dados: [(Passo, Option<&str>); 5] = [
        (esquece_o_deslocamento, Some("e-esquece-o-deslocamento")),
        (um_metro_por_repeticao, Some("e-um-metro-por-repeticao")),
        (esquece_o_resto, Some("e-esquece-o-resto")),
        (conta_a_partida, Some("e-conta-a-partida")),
        (correta, None),
    ];
    let todas: BTreeSet<Passo> = dados.iter().map(|d| d.0).collect();
    assert_eq!(todas.len(), 5, "as cinco posições são diferentes");
    assert!(
        dados
            .windows(2)
            .all(|j| (-j[0].0.0, j[0].0.1) < (-j[1].0.0, j[1].0.1)),
        "alternativas em ordem crescente"
    );
    let textos: Vec<String> = dados.iter().map(|d| texto(d.0)).collect();
    let itens: Vec<(&str, Passo, Option<&str>)> = dados
        .iter()
        .zip(&textos)
        .map(|(d, t)| (t.as_str(), d.0, d.1))
        .collect();
    confere_formulas(&p, &itens, |&posicao| posicao == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &[
            "250 m",
            "sai de um ponto O",
            "o norte para cima",
            "anda 1 m e vira à esquerda; anda 1 m e vira à esquerda; anda 1 m e vira à direita; anda 1 m e vira à direita",
        ],
    );
}

/// A borda da região de casas, no sentido horário (y para baixo), a partir do ponto `inicio` da borda: os pontos da
/// malha, um por metro, voltando ao ponto de partida.
fn borda_da_regiao(casas: &BTreeSet<Pos>, inicio: Ponto) -> Vec<Ponto> {
    let cheia = |r: i32, c: i32| casas.contains(&(r, c));
    let mut arestas: std::collections::BTreeMap<Ponto, Ponto> = Default::default();
    for &(r, c) in casas {
        let (x, y) = (i64::from(c), i64::from(r));
        if !cheia(r - 1, c) {
            arestas.insert((x, y), (x + 1, y));
        }
        if !cheia(r, c + 1) {
            arestas.insert((x + 1, y), (x + 1, y + 1));
        }
        if !cheia(r + 1, c) {
            arestas.insert((x + 1, y + 1), (x, y + 1));
        }
        if !cheia(r, c - 1) {
            arestas.insert((x, y + 1), (x, y));
        }
    }
    let mut caminho = vec![inicio];
    while let Some(&proximo) = arestas.get(caminho.last().expect("caminho")) {
        caminho.push(proximo);
        if proximo == inicio {
            break;
        }
    }
    assert_eq!(caminho.len() - 1, arestas.len(), "a borda é uma volta só");
    caminho
}

#[test]
fn q13_carrinhos_nos_trilhos() {
    let (q, p) = questao(13);
    // A ilha de ladrilhos sai do desenho do JSON.
    let desenho = grade(figura_da(&q));
    assert_eq!((desenho.len(), desenho[0].len()), (4, 6));
    let ilha: BTreeSet<Pos> = casas_cheias(&figura_da(&q).lines().collect::<Vec<_>>());
    let por_linha: Vec<usize> = (0..4)
        .map(|r| ilha.iter().filter(|p| p.0 == r).count())
        .collect();
    assert_eq!(
        por_linha,
        [5, 6, 5, 4],
        "todos menos o 4º, todos, os 5 da direita e os 4 da direita"
    );
    assert!(!ilha.contains(&(0, 3)));
    assert!((1..6).all(|c| ilha.contains(&(2, c))) && !ilha.contains(&(2, 0)));
    assert!((2..6).all(|c| ilha.contains(&(3, c))) && !ilha.contains(&(3, 1)));
    // O 1º carrinho anda pelo contorno do piso; o 2º, pelo da ilha; os dois saem do canto de baixo à direita, um ponto
    // por minuto.
    let canto: Ponto = (6, 4);
    let piso: BTreeSet<Pos> = (0..4).flat_map(|r| (0..6).map(move |c| (r, c))).collect();
    let primeiro = borda_da_regiao(&piso, canto);
    let segundo = borda_da_regiao(&ilha, canto);
    assert_eq!((primeiro.len() - 1, segundo.len() - 1), (20, 22));
    // Força bruta: minuto a minuto. As duas andam juntas no minuto em que as duas ainda andam e percorrem o mesmo
    // trecho, saindo do mesmo ponto.
    let ponto = |caminho: &Vec<Ponto>, t: usize| caminho[t.min(caminho.len() - 1)];
    let anda = |caminho: &Vec<Ponto>, t: usize| t + 1 < caminho.len();
    let juntas: Vec<bool> = (0..22)
        .map(|t| {
            anda(&primeiro, t)
                && anda(&segundo, t)
                && ponto(&primeiro, t) == ponto(&segundo, t)
                && ponto(&primeiro, t + 1) == ponto(&segundo, t + 1)
        })
        .collect();
    assert_eq!(
        juntas.len(),
        22,
        "minutos percorridos até o 2º carrinho terminar"
    );
    let correta = juntas.iter().filter(|&&j| j).count() as i64;
    // Segundo caminho (o da solução): juntos nos minutos 0 a 4 e 8 a 13; no minuto 8 e no 13 estão no mesmo ponto; do
    // 14 em diante o 2º chega a cada ponto 2 minutos depois do 1º.
    let esperado: Vec<bool> = (0..22).map(|t| t < 4 || (8..13).contains(&t)).collect();
    assert_eq!(juntas, esperado);
    assert_eq!(ponto(&primeiro, 8), (0, 2));
    assert_eq!(ponto(&segundo, 8), (0, 2));
    assert_eq!(ponto(&primeiro, 13), ponto(&segundo, 13));
    assert!((14..=18).all(|t| ponto(&segundo, t + 2) == ponto(&primeiro, t)));
    assert_eq!(correta, 4 + 5);
    // Regras dos erros: só até a primeira separação; o contorno que os dois têm em comum; a volta inteira do 1º carrinho.
    let ate_separar = juntas.iter().take_while(|&&j| j).count() as i64;
    let trechos = |caminho: &Vec<Ponto>| -> BTreeSet<(Ponto, Ponto)> {
        caminho
            .windows(2)
            .map(|j| (j[0].min(j[1]), j[0].max(j[1])))
            .collect()
    };
    let contorno_comum = trechos(&primeiro).intersection(&trechos(&segundo)).count() as i64;
    let todo_o_caminho = (primeiro.len() - 1) as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (ate_separar, Some("e-ate-separar")),
        (8, None),
        (correta, None),
        (contorno_comum, Some("e-conta-o-contorno-comum")),
        (todo_o_caminho, Some("e-todo-o-caminho")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &[
            "6 m por 4 m",
            "Na 1ª linha, a ilha tem todos os ladrilhos menos o 4º; na 2ª, todos; na 3ª, os 5 da direita; e, na 4ª, os 4 da direita",
            "canto de baixo à direita",
            "1 m por minuto",
        ],
    );
}

#[test]
fn q14_roteiro_do_padeiro() {
    const TOTAL_M: i64 = 2400;
    const PASSO_M: i64 = 50;
    let (_, p) = questao(14);
    // A padaria é o ponto 0 da rua e as outras posições (feira `e`, posto `pr`, banca `b`) são múltiplos de 50 m, nessa
    // ordem. O roteiro é padaria → posto → feira → banca → padaria.
    let unidades = TOTAL_M / PASSO_M;
    let percurso = |e: i64, pr: i64, b: i64| pr + (pr - e) + (b - e) + b;
    let mut cenarios = Vec::new();
    let mut espaco = 0;
    // A banca fica a, no máximo, metade do percurso (ida e volta), ou seja, 1200 m = 24 passos.
    let alcance = unidades / 2;
    for e in 1..=alcance {
        for pr in 1..=alcance {
            for b in 1..=alcance {
                if e < pr && pr < b {
                    espaco += 1;
                    if percurso(e, pr, b) * PASSO_M == TOTAL_M {
                        cenarios.push((e, pr, b));
                    }
                }
            }
        }
    }
    assert_eq!(espaco, 2024, "ternas com feira < posto < banca, até 1200 m");
    assert_eq!(
        cenarios.len(),
        121,
        "o cenário do enunciado existe, e são muitos"
    );
    // Distância entre o ponto do meio de padaria-feira (e/2) e o do meio de posto-banca ((pr + b)/2), em metros.
    let distancia = |&(e, pr, b): &(i64, i64, i64)| (pr + b) * PASSO_M / 2 - e * PASSO_M / 2;
    let correta = mesmo_valor(cenarios.iter().map(distancia));
    // Segundo caminho (o da solução): o 1º e o 3º trechos são andados 2 vezes, e o 2º, 4 vezes.
    for &(e, pr, b) in &cenarios {
        let trechos = [(0, e), (e, pr), (pr, b)];
        let pernas = [(0, pr), (pr, e), (e, b), (b, 0)];
        let vezes: Vec<i64> = trechos
            .iter()
            .map(|&(ini, fim)| {
                pernas
                    .iter()
                    .filter(|&&(de, para)| de.min(para) <= ini && fim <= de.max(para))
                    .count() as i64
            })
            .collect();
        assert_eq!(vezes, [2, 4, 2]);
    }
    assert_eq!(correta, TOTAL_M / 4);
    // Regras dos erros.
    let divide_por_tres = TOTAL_M / 3;
    let divide_por_dois = TOTAL_M / 2;
    let total_e_a_distancia = TOTAL_M;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (300, None),
        (correta, None),
        (divide_por_tres, Some("e-divide-por-tres")),
        (divide_por_dois, Some("e-divide-por-dois")),
        (total_e_a_distancia, Some("e-total-e-a-distancia")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &[
            "2400 m",
            "nesta ordem a padaria, a feira, o posto e a banca",
            "1) saiu da padaria; 2) parou no posto; 3) parou na feira; 4) parou na banca; 5) voltou à padaria",
        ],
    );
}

#[test]
fn q15_cubos_todos_amarelos() {
    let (q, p) = questao(15);
    // Os números de cubos saem do desenho do JSON.
    let alturas: Vec<Vec<i64>> = figura_da(&q)
        .lines()
        .map(|l| {
            l.split_whitespace()
                .map(|n| n.parse().expect("número de cubos"))
                .collect()
        })
        .collect();
    assert_eq!(alturas.len(), 4);
    assert!(alturas.iter().all(|l| l.len() == 4));
    let altura = |r: i64, c: i64| -> i64 {
        usize::try_from(r)
            .ok()
            .zip(usize::try_from(c).ok())
            .and_then(|(r, c)| alturas.get(r)?.get(c).copied())
            .unwrap_or(0)
    };
    let total: i64 = alturas.iter().flatten().sum();
    assert_eq!(total, 43);
    // Força bruta: cada um dos 43 cubos (pilha, nível). Um lado do cubo está à mostra se a pilha vizinha, ou a borda,
    // tem menos cubos do que o nível dele; a face de cima está à mostra no topo da pilha. Serve o cubo sem lado à
    // mostra (o de cima, com a face de cima amarela, também serve).
    let vizinhas = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut cubos = 0;
    let (mut so_escondidos, mut vistos_so_de_cima, mut do_meio) = (0, 0, 0);
    for r in 0..4 {
        for c in 0..4 {
            for nivel in 1..=altura(r, c) {
                cubos += 1;
                let lado_a_mostra = vizinhas
                    .iter()
                    .any(|&(dr, dc)| altura(r + dr, c + dc) < nivel);
                let no_topo = nivel == altura(r, c);
                if (1..=2).contains(&r) && (1..=2).contains(&c) {
                    do_meio += 1;
                }
                if !lado_a_mostra {
                    if no_topo {
                        vistos_so_de_cima += 1;
                    } else {
                        so_escondidos += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cubos, 43);
    let correta = so_escondidos + vistos_so_de_cima;
    // Segundo caminho (o da solução): em cada pilha servem tantos cubos quanto a menor altura entre ela e as vizinhas.
    let por_pilha: i64 = (0..4)
        .flat_map(|r| (0..4).map(move |c| (r, c)))
        .map(|(r, c)| {
            let menor_vizinha = vizinhas
                .iter()
                .map(|&(dr, dc)| altura(r + dr, c + dc))
                .min()
                .expect("vizinhas");
            altura(r, c).min(menor_vizinha)
        })
        .sum();
    assert_eq!(correta, por_pilha);
    assert_eq!(correta, 5);
    // As pilhas do meio, como a solução diz: 1, 4, 4 e 2 cubos, e as vizinhas delas.
    let meio: Vec<i64> = [(1, 1), (1, 2), (2, 1), (2, 2)]
        .iter()
        .map(|&(r, c)| altura(r, c))
        .collect();
    assert_eq!(meio, [1, 4, 4, 2]);
    // Regras dos erros.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (vistos_so_de_cima, Some("e-esquece-os-escondidos")),
        (so_escondidos, Some("e-so-os-escondidos")),
        (4, None),
        (correta, None),
        (do_meio, Some("e-todos-os-do-meio")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["4 × 4 casas", "43 cubos", "as seis faces amarelas"]);
}
