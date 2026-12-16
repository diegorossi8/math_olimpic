//! Questões 1 a 5: gráfico de barras, um terço dos outros, pacotes de lápis, carimbos e lajotas em fila.

use crate::comum::aulas::*;
use crate::{confere_erros_ligados, frases, questao, sem_sufixo};

#[test]
fn q01_tabela_de_livros() {
    const ESCALA: i64 = 5;
    const BARRAS: [(&str, i64); 4] = [("Ana", 6), ("Bia", 9), ("Caio", 4), ("Davi", 7)];
    let (q, p) = questao(1);
    // A figura é o gráfico que o aluno lê: o número de # de cada linha é o dado.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    for (nome, n) in BARRAS {
        let linha = figura
            .lines()
            .find(|l| l.starts_with(nome))
            .unwrap_or_else(|| panic!("a figura não tem a linha de {nome}"));
        assert_eq!(linha.matches('#').count() as i64, n, "barra de {nome}");
    }
    assert!(figura.contains(&format!("# = {ESCALA} livros")));
    let barras = |nome: &str| BARRAS.iter().find(|(n, _)| *n == nome).expect("nome").1;
    let (bia, caio) = (barras("Bia"), barras("Caio"));

    let correta = (bia - caio) * ESCALA;
    assert_eq!(correta, bia * ESCALA - caio * ESCALA, "segundo caminho");
    // Regras dos erros.
    let sem_escala = bia - caio;
    let so_caio = caio * ESCALA;
    let so_bia = bia * ESCALA;
    let soma = (bia + caio) * ESCALA;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (sem_escala, Some("e-sem-escala")),
        (so_caio, Some("e-uma-barra-so")),
        (correta, None),
        (so_bia, Some("e-uma-barra-so")),
        (soma, Some("e-soma-as-barras")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["5 livros", "Bia", "Caio"]);
}

#[test]
fn q02_um_terco_dos_outros() {
    const FIGURINHAS: [(&str, i64); 5] = [
        ("Ana", 25),
        ("Beto", 40),
        ("Caio", 12),
        ("Dora", 13),
        ("Eli", 30),
    ];
    let (_, p) = questao(2);
    let total: i64 = FIGURINHAS.iter().map(|(_, x)| x).sum();
    // Força bruta: quem tem um terço da soma dos outros quatro, 3x = total − x.
    let serve = |x: &i64| 3 * x == total - x;
    let quem = so_um(
        FIGURINHAS
            .iter()
            .filter(|(_, x)| serve(x))
            .map(|(n, _)| *n)
            .collect(),
    );
    // Segundo caminho: um terço do resto é um quarto do total.
    assert_eq!(total % 4, 0);
    let por_quarto = so_um(
        FIGURINHAS
            .iter()
            .filter(|(_, x)| *x == total / 4)
            .map(|(n, _)| *n)
            .collect(),
    );
    assert_eq!(quem, por_quarto);
    // Erro: toma um terço do total de todos (que inclui o próprio número).
    assert_eq!(total % 3, 0);
    let itens: Vec<(&str, i64, Option<&str>)> = FIGURINHAS
        .iter()
        .map(|&(nome, x)| {
            let erro = (x == total / 3).then_some("e-terco-do-total");
            (nome, x, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 1);
    confere_formulas(&p, &itens, serve);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_explicacao_da(&p, quem);
    let dados = frases(&FIGURINHAS, " tem ");
    confere_enunciado(&p, &dados.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn q03_pacotes_de_lapis() {
    // (lápis, reais) do pacote pequeno e do grande, e a quantidade exata.
    const PEQUENO: (i64, i64) = (6, 7);
    const GRANDE: (i64, i64) = (10, 11);
    const TOTAL: i64 = 38;
    let (_, p) = questao(3);
    let gasto = |pequenos: i64, grandes: i64| pequenos * PEQUENO.1 + grandes * GRANDE.1;
    // Força bruta: toda combinação que fecha exatamente a quantidade.
    let combos: Vec<(i64, i64)> = (0..=TOTAL)
        .flat_map(|a| (0..=TOTAL).map(move |b| (a, b)))
        .filter(|&(a, b)| a * PEQUENO.0 + b * GRANDE.0 == TOTAL)
        .collect();
    let (a, b) = so_um(combos);
    let correta = gasto(a, b);
    // Segundo caminho (o da solução): teste o número de pacotes grandes e veja se o resto fecha em pequenos.
    let por_grandes = so_um(
        (0..=TOTAL / GRANDE.0)
            .filter(|g| (TOTAL - g * GRANDE.0) % PEQUENO.0 == 0)
            .map(|g| gasto((TOTAL - g * GRANDE.0) / PEQUENO.0, g))
            .collect(),
    );
    assert_eq!(correta, por_grandes);
    // Regras dos erros.
    let teto = |n: i64, d: i64| (n + d - 1) / d;
    let so_grandes = teto(TOTAL, GRANDE.0) * GRANDE.1;
    let so_pequenos = teto(TOTAL, PEQUENO.0) * PEQUENO.1;
    let precos_trocados = a * GRANDE.1 + b * PEQUENO.1;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (41, None),
        (correta, None),
        (so_grandes, Some("e-arredonda-com-grandes")),
        (precos_trocados, Some("e-troca-os-precos")),
        (so_pequenos, Some("e-arredonda-com-pequenos")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &["6 lápis", "7 reais", "10 lápis", "11 reais", "38 lápis"],
    );
}

/// O carimbo ou a figura de 3 × 3: a linha `r`, coluna `c` é o bit `3 r + c`.
type Grade = u16;

fn grade_do_texto(linhas: &[&str]) -> Grade {
    assert_eq!(linhas.len(), 3);
    let mut g = 0;
    for (r, l) in linhas.iter().enumerate() {
        assert_eq!(l.len(), 3, "linha `{l}`");
        for (c, ch) in l.chars().enumerate() {
            match ch {
                '#' => g |= 1 << (3 * r + c),
                '.' => {}
                outro => panic!("caractere `{outro}` na figura"),
            }
        }
    }
    g
}

/// As linhas da grade que são iguais nas duas grades.
fn linhas_iguais(a: Grade, b: Grade) -> [bool; 3] {
    [0, 1, 2].map(|r| (a >> (3 * r)) & 0b111 == (b >> (3 * r)) & 0b111)
}

#[test]
fn q04_carimbos() {
    let (q, p) = questao(4);
    // Os seis carimbos e a figura saem do texto da figura do JSON (é o que o aluno vê).
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<&str> = figura.lines().collect();
    assert_eq!(
        linhas.len(),
        9,
        "cabeçalho, 3 linhas, espaço, título e 3 linhas"
    );
    let carimbos: Vec<Grade> = (0..6)
        .map(|k| {
            assert_eq!(
                linhas[0].chars().nth(4 * k + 1),
                char::from_digit(k as u32 + 1, 10)
            );
            let fatia = |r: usize| &linhas[1 + r][4 * k..4 * k + 3];
            grade_do_texto(&[fatia(0), fatia(1), fatia(2)])
        })
        .collect();
    assert_eq!(linhas[5], "Figura carimbada:");
    let alvo = grade_do_texto(&linhas[6..9]);
    let uniao = |trinca: &[usize]| trinca.iter().fold(0, |g, k| g | carimbos[k - 1]);
    // Força bruta: todas as trincas de carimbos.
    let numeros: Vec<usize> = (1..=6).collect();
    let trincas = combinacoes(&numeros, 3);
    assert_eq!(trincas.len(), 20);
    let achadas: Vec<Vec<usize>> = trincas.into_iter().filter(|t| uniao(t) == alvo).collect();
    assert_eq!(so_um(achadas), [1, 2, 5]);
    // Segundo caminho (o da solução): um carimbo que pinta um quadradinho vazio da figura está fora.
    let validos: Vec<usize> = numeros
        .iter()
        .copied()
        .filter(|k| carimbos[k - 1] & !alvo == 0)
        .collect();
    assert_eq!(validos, [1, 2, 5]);
    // Cada alternativa: a trinca, e o erro de quem acerta só as duas primeiras linhas.
    let dados: [[usize; 3]; 5] = [[1, 3, 5], [2, 5, 6], [1, 4, 5], [1, 2, 5], [1, 2, 4]];
    let textos: Vec<String> = dados
        .iter()
        .map(|t| format!("{}, {} e {}", t[0], t[1], t[2]))
        .collect();
    let itens: Vec<(&str, [usize; 3], Option<&str>)> = dados
        .iter()
        .zip(&textos)
        .map(|(t, texto)| {
            let parte = linhas_iguais(uniao(t), alvo) == [true, true, false];
            (texto.as_str(), *t, parte.then_some("e-confere-so-parte"))
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 1);
    confere_formulas(&p, &itens, |t| uniao(t) == alvo);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["Seis carimbos", "três carimbos"]);
}

#[test]
fn q05_lajotas_em_fila() {
    const LADOS: i64 = 8;
    const LAJOTAS: i64 = 50;
    let (_, p) = questao(5);
    // Força bruta: cada lajota mostra os lados que não encostam em uma vizinha (a anterior e a seguinte).
    let perimetro = |n: i64| -> i64 {
        (0..n)
            .map(|i| LADOS - i64::from(i > 0) - i64::from(i < n - 1))
            .sum()
    };
    assert_eq!(
        [1, 2, 3].map(perimetro),
        [LADOS, 2 * LADOS - 2, 3 * LADOS - 4],
        "conta explícita para 1, 2 e 3 lajotas"
    );
    let correta = perimetro(LAJOTAS);
    // Segundo caminho: as pontas mostram um lado a mais, então n lajotas de 6 lados mais 2.
    assert_eq!(correta, (LADOS - 2) * LAJOTAS + 2);
    // Regras dos erros.
    let esquece_as_pontas = (LADOS - 2) * LAJOTAS;
    let primeira_duas_vezes = LADOS + (LADOS - 2) * LAJOTAS;
    let desconta_um_lado = LADOS * LAJOTAS - (LAJOTAS - 1);
    let sem_desconto = LADOS * LAJOTAS;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (esquece_as_pontas, Some("e-esquece-as-pontas")),
        (primeira_duas_vezes, Some("e-primeira-duas-vezes")),
        (desconta_um_lado, Some("e-desconta-um-lado")),
        (sem_desconto, Some("e-sem-desconto")),
    ];
    let p = sem_sufixo(&p, " cm");
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["octógono regular", "lado 1 cm", "50 lajotas"]);
}
