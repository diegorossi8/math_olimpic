//! Figuras em grade de caracteres (`#` e `*` são casas cheias, o resto é vazio) e a busca de peças que as cobrem. Os
//! lotes do banco que desenham figuras assim (Canguru, OBMEP 1ª fase) leem a grade do próprio JSON e provam por força
//! bruta que as peças se encaixam; as peças de leitura e de encaixe moram aqui, os testes de cada questão no lote.

use std::collections::BTreeSet;

use olimpic_core::banco::Questao;

/// Uma casa de uma grade: (linha, coluna), de 0.
pub type Pos = (i32, i32);

/// A figura da questão (a questão tem de ter figura).
pub fn figura_da(q: &Questao) -> &str {
    q.figura
        .as_deref()
        .unwrap_or_else(|| panic!("{}: a questão não tem figura", q.id))
}

/// A figura como linhas de caracteres (cada linha com os seus caracteres, sem completar com brancos).
pub fn grade(figura: &str) -> Vec<Vec<char>> {
    figura.lines().map(|l| l.chars().collect()).collect()
}

/// As casas com `#` (ou `*`, a casa marcada) de um trecho de linhas, como posições (linha, coluna) a partir de 0.
pub fn casas_cheias(linhas: &[&str]) -> BTreeSet<Pos> {
    let mut casas = BTreeSet::new();
    for (r, linha) in linhas.iter().enumerate() {
        for (c, ch) in linha.chars().enumerate() {
            if ch == '#' || ch == '*' {
                casas.insert((r as i32, c as i32));
            }
        }
    }
    casas
}

/// Uma peça normalizada: casas com a linha e a coluna mínimas em 0, em ordem.
pub fn normaliza(casas: impl IntoIterator<Item = Pos>) -> Vec<Pos> {
    let casas: Vec<Pos> = casas.into_iter().collect();
    let (rmin, cmin) = (
        casas.iter().map(|p| p.0).min().expect("peça vazia"),
        casas.iter().map(|p| p.1).min().expect("peça vazia"),
    );
    let mut v: Vec<Pos> = casas.iter().map(|&(r, c)| (r - rmin, c - cmin)).collect();
    v.sort_unstable();
    v
}

/// As posições distintas de uma peça: ela mesma; com `virar`, também a imagem no espelho; com `girar`, também as
/// rotações de 90 graus de cada uma.
pub fn orientacoes(peca: &[Pos], girar: bool, virar: bool) -> Vec<Vec<Pos>> {
    let mut formas = vec![normaliza(peca.iter().copied())];
    if virar {
        formas.push(normaliza(peca.iter().map(|&(r, c)| (r, -c))));
    }
    if girar {
        let mut todas = formas.clone();
        for forma in &formas {
            let mut atual = forma.clone();
            for _ in 0..3 {
                atual = normaliza(atual.iter().map(|&(r, c)| (c, -r)));
                todas.push(atual.clone());
            }
        }
        formas = todas;
    }
    formas.sort();
    formas.dedup();
    formas
}

/// Todas as maneiras de pôr a peça dentro da região (cada uma como o conjunto das casas que ela cobre).
pub fn colocacoes(
    regiao: &BTreeSet<Pos>,
    peca: &[Pos],
    girar: bool,
    virar: bool,
) -> Vec<BTreeSet<Pos>> {
    let mut achadas = BTreeSet::new();
    for forma in orientacoes(peca, girar, virar) {
        // A caixa da forma pode ter a quina fora da região (peça com casa vazia na quina): o deslocamento sai de
        // pôr cada casa da forma sobre cada casa da região, não da origem da caixa.
        for &(rf, cf) in &forma {
            for &(r0, c0) in regiao {
                let casas: BTreeSet<Pos> = forma
                    .iter()
                    .map(|&(r, c)| (r0 - rf + r, c0 - cf + c))
                    .collect();
                if casas.is_subset(regiao) {
                    achadas.insert(casas);
                }
            }
        }
    }
    achadas.into_iter().collect()
}

/// Todas as coberturas exatas da região usando **cada** peça uma vez: cada cobertura é a posição de cada peça, na
/// ordem de `pecas`. Sem cobertura, a lista é vazia.
pub fn pecas_cobrem(
    regiao: &BTreeSet<Pos>,
    pecas: &[Vec<Pos>],
    girar: bool,
    virar: bool,
) -> Vec<Vec<BTreeSet<Pos>>> {
    let posicoes: Vec<Vec<BTreeSet<Pos>>> = pecas
        .iter()
        .map(|p| colocacoes(regiao, p, girar, virar))
        .collect();
    let mut coberturas = Vec::new();
    let mut escolha: Vec<Option<BTreeSet<Pos>>> = vec![None; pecas.len()];
    completa(regiao.clone(), &posicoes, &mut escolha, &mut coberturas);
    coberturas
}

/// Passo da busca: cobre a primeira casa livre com cada peça ainda não usada que a cubra.
fn completa(
    livres: BTreeSet<Pos>,
    posicoes: &[Vec<BTreeSet<Pos>>],
    escolha: &mut Vec<Option<BTreeSet<Pos>>>,
    achadas: &mut Vec<Vec<BTreeSet<Pos>>>,
) {
    let Some(&primeira) = livres.iter().next() else {
        if escolha.iter().all(Option::is_some) {
            achadas.push(escolha.iter().map(|e| e.clone().expect("usada")).collect());
        }
        return;
    };
    for (k, opcoes) in posicoes.iter().enumerate() {
        if escolha[k].is_some() {
            continue;
        }
        for casas in opcoes {
            if casas.contains(&primeira) && casas.is_subset(&livres) {
                escolha[k] = Some(casas.clone());
                let resto: BTreeSet<Pos> = livres.difference(casas).copied().collect();
                completa(resto, posicoes, escolha, achadas);
                escolha[k] = None;
            }
        }
    }
}
