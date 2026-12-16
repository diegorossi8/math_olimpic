//! Questões 17 a 24 (5 pontos): símbolos com números, fila de casas, bonés numa fila, lâmpadas com interruptores,
//! quadriculado de moedas, formiga sobre pilhas de cubos, cubo de cubinhos e blocos montados com três peças.

use std::collections::{BTreeSet, VecDeque};

use crate::comum::aulas::*;
use crate::comum::figuras::{Pos, casas_cheias, figura_da, grade, pecas_cobrem};
use crate::{confere_erros_ligados, questao, sem_sufixo};

#[test]
fn q17_simbolos_com_numeros() {
    const NUMEROS: [i64; 4] = [8, 10, 17, 19];
    let (_, p) = questao(17);
    // Força bruta: cada atribuição de 8, 10, 17 e 19 a (Sol, Lua, Estrela, Nuvem) que cumpre as duas pistas.
    let valores = so_um(
        permutacoes(&NUMEROS)
            .into_iter()
            .filter(|v| v[0] + v[1] == v[2] + 1 && v[0] < v[1])
            .collect(),
    );
    let (sol, lua, estrela, nuvem) = (valores[0], valores[1], valores[2], valores[3]);
    let correta = lua + nuvem;
    // Segundo caminho (o da solução): só 8 + 10 é um a mais que outro número da lista (o 17).
    let pares: Vec<(i64, i64)> = combinacoes(&NUMEROS, 2)
        .iter()
        .filter(|c| NUMEROS.contains(&(c[0] + c[1] - 1)))
        .map(|c| (c[0], c[1]))
        .collect();
    assert_eq!(pares, [(sol, lua)]);
    // Regras dos erros: Sol + Lua, Lua + Estrela e a soma dos quatro.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (sol + lua, Some("e-responde-outra-soma")),
        (24, None),
        (lua + estrela, Some("e-troca-nuvem-por-estrela")),
        (correta, None),
        (NUMEROS.iter().sum(), Some("e-soma-os-quatro")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["8, 10, 17 e 19", "Sol + Lua = Estrela + 1"]);
}

/// Lê "[ ]30[ ]31[#]24..." : as casas (a pintada é a `#`) e os números escritos entre elas.
fn fila_de_casas(figura: &str) -> (Vec<i64>, usize) {
    let letras: Vec<char> = figura.chars().collect();
    let (mut somas, mut pintado, mut casas) = (Vec::new(), None, 0);
    let mut i = 0;
    while i < letras.len() {
        match letras[i] {
            '[' => {
                if letras[i + 1] == '#' {
                    pintado = Some(casas);
                }
                casas += 1;
                i += 3;
            }
            d if d.is_ascii_digit() => {
                let fim = (i..letras.len())
                    .find(|&k| !letras[k].is_ascii_digit())
                    .unwrap_or(letras.len());
                somas.push(
                    letras[i..fim]
                        .iter()
                        .collect::<String>()
                        .parse()
                        .expect("soma"),
                );
                i = fim;
            }
            outra => panic!("caractere inesperado `{outra}` na fila"),
        }
    }
    assert_eq!(casas, somas.len() + 1);
    (somas, pintado.expect("há uma casa pintada"))
}

#[test]
fn q18_fila_de_casas() {
    let (q, p) = questao(18);
    let (somas, pintado) = fila_de_casas(figura_da(&q));
    assert_eq!(pintado, 4, "a pintada é a quinta");
    let n = somas.len() + 1;
    // Força bruta: toda ordem dos números de 11 a 16 cujas somas vizinhas são as da figura.
    let numeros: Vec<i64> = (11..=16).collect();
    assert_eq!(numeros.len(), n);
    let fila = so_um(
        permutacoes(&numeros)
            .into_iter()
            .filter(|f| (0..n - 1).all(|i| f[i] + f[i + 1] == somas[i]))
            .collect(),
    );
    let correta = fila[pintado];
    // Segundo caminho (o da solução): fixa o 1º número, as somas dão os outros; só um valor do 1º usa 11 a 16.
    let possiveis: Vec<i64> = (1..somas[0])
        .filter(|&x1| {
            let mut f = vec![x1];
            for s in &somas {
                f.push(s - f.last().expect("fila"));
            }
            let mut ordenada = f.clone();
            ordenada.sort_unstable();
            ordenada == numeros
        })
        .collect();
    assert_eq!(possiveis, [fila[0]]);
    // Regra do erro: a metade da soma escrita ao lado da casa pintada.
    let metade = somas[pintado] / 2;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (metade, Some("e-metade-da-soma")),
        (13, None),
        (14, None),
        (15, None),
    ];
    assert_eq!(somas[pintado] % 2, 0);
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["11 a 16", "seis casas", "a quinta da fila"]);
}

#[test]
fn q19_bones_na_fila() {
    const CRIANCAS: i64 = 15;
    const BONES: usize = 3;
    const JANELA: i64 = 4;
    let (_, p) = questao(19);
    let p = sem_sufixo(&p, "ª");
    let posicoes: Vec<i64> = (1..=CRIANCAS).collect();
    // Os bonés de uma fila servem se toda janela de 4 crianças seguidas tem exatamente um.
    let serve = |bones: &[i64]| -> bool {
        (1..=CRIANCAS - JANELA + 1).all(|inicio| {
            bones
                .iter()
                .filter(|&&b| (inicio..inicio + JANELA).contains(&b))
                .count()
                == 1
        })
    };
    let validos: Vec<Vec<i64>> = combinacoes(&posicoes, BONES)
        .into_iter()
        .filter(|b| serve(b))
        .collect();
    let bones = so_um(validos);
    // Segundo caminho (o da solução): o 1º boné está em p (de 1 a 4) e os outros a cada 4; só p = 4 dá 3 bonés.
    let primeiros: Vec<i64> = (1..=JANELA)
        .filter(|&p0| (p0..=CRIANCAS).step_by(JANELA as usize).count() == BONES)
        .collect();
    assert_eq!(primeiros, [bones[0]]);
    // Regras dos erros: o boné de início em 1 e de 4 em 4 (o do meio da fila não existe: dá o último dos 3), e as
    // crianças a cada 5 (que deixam janelas sem boné); em nenhum dos dois a fila serve.
    let do_inicio: Vec<i64> = (1..=CRIANCAS)
        .step_by(JANELA as usize)
        .take(BONES)
        .collect();
    let espacadas: Vec<i64> = (5..=CRIANCAS).step_by(5).collect();
    assert!(!serve(&do_inicio) && !serve(&espacadas));
    let (no_inicio, de_5_em_5) = (do_inicio[BONES - 1], espacadas[1]);
    let certa = so_um(
        [7, 8, 9, 10, 13]
            .into_iter()
            .filter(|b| bones.contains(b))
            .collect(),
    );
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (7, None),
        (certa, None),
        (no_inicio, Some("e-comeca-no-inicio")),
        (de_5_em_5, Some("e-espaco-errado")),
        (13, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == certa);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["15 crianças", "3 usam boné", "4 crianças seguidas"]);
}

/// Os interruptores de 6 lâmpadas: apertar o `i` troca a lâmpada `i` e as vizinhas (bits de 0 a 5).
fn aperta(estado: u32, i: usize, n: usize) -> u32 {
    (i.saturating_sub(1)..=(i + 1).min(n - 1)).fold(estado, |e, j| e ^ (1 << j))
}

#[test]
fn q20_lampadas_e_interruptores() {
    const N: usize = 6;
    let (q, p) = questao(20);
    // O estado inicial sai da figura (o * é acesa, o . apagada): linha "Estado".
    let linha = figura_da(&q)
        .lines()
        .find(|l| l.starts_with("Estado"))
        .expect("linha Estado");
    let acesas: Vec<bool> = linha["Estado".len()..]
        .split_whitespace()
        .map(|t| t == "*")
        .collect();
    assert_eq!(acesas.len(), N);
    let inicial: u32 = acesas
        .iter()
        .enumerate()
        .map(|(i, &a)| u32::from(a) << i)
        .sum();
    let todas = (1_u32 << N) - 1;
    // Força bruta: busca em largura sobre os 64 estados.
    let mut distancia = vec![None; 1 << N];
    distancia[inicial as usize] = Some(0_i64);
    let mut fila = VecDeque::from([inicial]);
    while let Some(e) = fila.pop_front() {
        for i in 0..N {
            let novo = aperta(e, i, N);
            if distancia[novo as usize].is_none() {
                distancia[novo as usize] = distancia[e as usize].map(|d| d + 1);
                fila.push_back(novo);
            }
        }
    }
    let correta = distancia[todas as usize].expect("alcança");
    // Segundo caminho (o da solução): varrendo da esquerda para a direita, cada aperto fica decidido pela lâmpada
    // anterior; só um valor do 1º aperto fecha a conta no fim.
    let varre = |primeiro: bool| -> Option<i64> {
        let mut aperto = [false; N + 1];
        aperto[0] = primeiro;
        for i in 0..N {
            let antes = if i == 0 { false } else { aperto[i - 1] };
            // a lâmpada `i` fica acesa se acesas[i] ^ antes ^ aperto[i] ^ aperto[i + 1]
            aperto[i + 1] = !(acesas[i] ^ antes ^ aperto[i]);
        }
        (!aperto[N]).then(|| aperto[..N].iter().filter(|&&a| a).count() as i64)
    };
    let varridas: Vec<i64> = [false, true].into_iter().filter_map(varre).collect();
    assert_eq!(varridas, [correta]);
    // Regras dos erros: um aperto por lâmpada apagada e um aperto por lâmpada.
    let apagadas = acesas.iter().filter(|&&a| !a).count() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (1, None),
        (apagadas, Some("e-uma-por-apagada")),
        (correta, None),
        (5, None),
        (N as i64, Some("e-conta-as-lampadas")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["Seis lâmpadas", "menor número de apertos"]);
}

#[test]
fn q21_moedas_no_quadriculado() {
    let (q, p) = questao(21);
    let numeros: Vec<Vec<i64>> = figura_da(&q)
        .lines()
        .map(|l| {
            l.split_whitespace()
                .map(|n| n.parse().expect("número"))
                .collect()
        })
        .collect();
    let (linhas, colunas) = (numeros.len(), numeros[0].len());
    let vizinhas = |r: usize, c: usize| -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        if r > 0 {
            v.push((r - 1, c));
        }
        if r + 1 < linhas {
            v.push((r + 1, c));
        }
        if c > 0 {
            v.push((r, c - 1));
        }
        if c + 1 < colunas {
            v.push((r, c + 1));
        }
        v
    };
    // Força bruta: toda escolha das casas com moeda cujas contagens de vizinhas são os números da figura.
    let cabem: Vec<Vec<bool>> = (0..1_u32 << (linhas * colunas))
        .map(|m| {
            (0..linhas * colunas)
                .map(|k| m >> k & 1 == 1)
                .collect::<Vec<bool>>()
        })
        .filter(|moeda| {
            (0..linhas).all(|r| {
                (0..colunas).all(|c| {
                    vizinhas(r, c)
                        .iter()
                        .filter(|&&(vr, vc)| moeda[vr * colunas + vc])
                        .count() as i64
                        == numeros[r][c]
                })
            })
        })
        .collect();
    let moedas = so_um(cabem);
    let correta = moedas.iter().filter(|&&m| m).count() as i64;
    // Segundo caminho (o da solução): a soma dos números conta cada moeda uma vez por casa vizinha dela.
    let soma: i64 = numeros.iter().flatten().sum();
    let graus: i64 = (0..linhas)
        .flat_map(|r| (0..colunas).map(move |c| (r, c)))
        .filter(|&(r, c)| moedas[r * colunas + c])
        .map(|(r, c)| vizinhas(r, c).len() as i64)
        .sum();
    assert_eq!(soma, graus);
    // Regras dos erros: a soma dos números e essa soma dividida por 4 (cada moeda contada 4 vezes).
    assert_eq!(soma % 4, 0);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (3, None),
        (soma / 4, Some("e-divide-por-quatro")),
        (correta, None),
        (12, None),
        (soma, Some("e-soma-os-numeros")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["quadriculado"]);
}

#[test]
fn q22_formiga_sobre_pilhas() {
    const ARESTA: i64 = 4;
    const ALTURAS: [i64; 6] = [1, 3, 2, 2, 4, 1];
    let (q, p) = questao(22);
    // A figura é o dado: pilha `i` na coluna 2·i, com um # por cubo, de baixo para cima (a última linha é a mesa).
    let linhas = grade(figura_da(&q));
    let andares = linhas.len() - 1;
    let lidas: Vec<i64> = (0..ALTURAS.len())
        .map(|i| {
            (0..andares)
                .filter(|&r| linhas[r].get(2 * i) == Some(&'#'))
                .count() as i64
        })
        .collect();
    assert_eq!(lidas, ALTURAS);
    // Força bruta: anda de uma pilha à seguinte (de 0 = mesa, antes da 1ª, até 0 = mesa, depois da última).
    let perfil: Vec<i64> = std::iter::once(0)
        .chain(ALTURAS)
        .chain(std::iter::once(0))
        .collect();
    let horizontal = ALTURAS.len() as i64 * ARESTA;
    let vertical: i64 = perfil
        .windows(2)
        .map(|j| (j[1] - j[0]).abs() * ARESTA)
        .sum();
    let correta = horizontal + vertical;
    // Segundo caminho (o da solução): o que sobe é o que desce, e cada degrau mede 4 cm.
    let sobe: i64 = perfil.windows(2).map(|j| (j[1] - j[0]).max(0)).sum();
    let desce: i64 = perfil.windows(2).map(|j| (j[0] - j[1]).max(0)).sum();
    assert_eq!(sobe, desce);
    assert_eq!(correta, horizontal + 2 * sobe * ARESTA);
    // Regras dos erros: só o chão, só a parte vertical, sem as descidas e subir e descer cada pilha inteira.
    let todos: i64 = ALTURAS.iter().sum();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (horizontal, Some("e-so-o-chao")),
        (vertical, Some("e-so-vertical")),
        (horizontal + sobe * ARESTA, Some("e-esquece-as-descidas")),
        (correta, None),
        (
            horizontal + 2 * todos * ARESTA,
            Some("e-sobe-e-desce-cada-pilha"),
        ),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["4 cm", "1, 3, 2, 2, 4 e 1"]);
}

#[test]
fn q23_cubo_de_cubinhos() {
    const LADO: i64 = 3;
    let (_, p) = questao(23);
    // Força bruta: o cubinho (x, y, z), com z = 0 no chão, aparece se está em cima ou em alguma face lateral.
    let cubinhos: Vec<(i64, i64, i64)> = (0..LADO)
        .flat_map(|x| (0..LADO).flat_map(move |y| (0..LADO).map(move |z| (x, y, z))))
        .collect();
    assert_eq!(cubinhos.len() as i64, LADO * LADO * LADO);
    let de_lado = |&(x, y, _): &(i64, i64, i64)| [x, y].iter().any(|&v| v == 0 || v == LADO - 1);
    let em_cima = |&(_, _, z): &(i64, i64, i64)| z == LADO - 1;
    let correta = cubinhos.iter().filter(|c| de_lado(c) || em_cima(c)).count() as i64;
    // Segundo caminho (o da solução): escondidos são o do centro do cubo e o do centro do chão.
    let escondidos = cubinhos
        .iter()
        .filter(|c| !(de_lado(c) || em_cima(c)))
        .count() as i64;
    assert_eq!(escondidos, 2);
    assert_eq!(correta, LADO * LADO * LADO - 2);
    // Regras dos erros: só a face de cima, só o miolo escondido (como se a mesa também aparecesse) e as 6 faces.
    let so_o_de_cima = cubinhos.iter().filter(|c| em_cima(c)).count() as i64;
    let sem_a_mesa = LADO * LADO * LADO - 1;
    let faces = 6 * LADO * LADO - 9;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (so_o_de_cima, Some("e-so-o-de-cima")),
        (18, None),
        (correta, None),
        (sem_a_mesa, Some("e-esquece-a-mesa")),
        (faces, Some("e-conta-as-faces")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["3 por 3 por 3", "27 cubinhos"]);
}

#[test]
fn q24_blocos_com_tres_pecas() {
    const LARGURA_DA_PECA: usize = 5;
    const LARGURA_DO_BLOCO: usize = 6;
    let (q, p) = questao(24);
    let linhas = grade(figura_da(&q));
    let fatia = |linha: &Vec<char>, de: usize, largura: usize| -> String {
        linha.iter().skip(de).take(largura).collect()
    };
    // As peças saem da figura (3 linhas, casas de 5 em 5 colunas); os blocos, 4 linhas abaixo do cabeçalho.
    let pecas: Vec<Vec<Pos>> = (0..3)
        .map(|k| {
            let forma: Vec<String> = (1..=3)
                .map(|r| fatia(&linhas[r], k * LARGURA_DA_PECA, LARGURA_DA_PECA))
                .collect();
            casas_cheias(&forma.iter().map(String::as_str).collect::<Vec<_>>())
                .into_iter()
                .collect()
        })
        .collect();
    assert_eq!(pecas.iter().map(Vec::len).collect::<Vec<_>>(), [2, 3, 4]);
    let inicio_dos_blocos = linhas
        .iter()
        .position(|l| l.first() == Some(&'1'))
        .expect("cabeçalho dos blocos");
    let blocos: Vec<BTreeSet<Pos>> = (0..5)
        .map(|k| {
            let forma: Vec<String> = (1..=4)
                .map(|r| {
                    fatia(
                        &linhas[inicio_dos_blocos + r],
                        k * LARGURA_DO_BLOCO,
                        LARGURA_DO_BLOCO,
                    )
                })
                .collect();
            casas_cheias(&forma.iter().map(String::as_str).collect::<Vec<_>>())
        })
        .collect();
    assert!(blocos.iter().all(|b| b.len() == 9));
    // Força bruta: que blocos as três peças cobrem, sem girar, só girando e girando e virando.
    let monta = |girar: bool, virar: bool| -> Vec<usize> {
        (0..5)
            .filter(|&k| !pecas_cobrem(&blocos[k], &pecas, girar, virar).is_empty())
            .collect()
    };
    let sem_girar = monta(false, false);
    let girando = monta(true, false);
    let girando_e_virando = monta(true, true);
    assert_eq!(
        girando_e_virando, girando,
        "virar as peças não pode mudar quais blocos se montam"
    );
    // Sem girar, só os blocos 2, 3 e 4 se montam; girando, os blocos 1 a 4.
    assert_eq!(sem_girar, [1, 2, 3]);
    assert_eq!(girando, [0, 1, 2, 3]);
    let nao_monta = so_um(
        (0..5)
            .filter(|k| !girando.contains(k))
            .map(|k| k as i64 + 1)
            .collect(),
    );
    // Regra do erro: o bloco que só se monta girando (aparece como impossível a quem não gira as peças).
    let so_girando = so_um(
        girando
            .iter()
            .filter(|k| !sem_girar.contains(k))
            .map(|&k| k as i64 + 1)
            .collect(),
    );
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (so_girando, Some("e-nao-gira")),
        (2, None),
        (3, None),
        (4, None),
        (nao_monta, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == nao_monta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["2, 3 e 4 casas", "9 casas"]);
}
