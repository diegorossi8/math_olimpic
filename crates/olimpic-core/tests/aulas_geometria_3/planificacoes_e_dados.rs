//! `aulas/planificacoes-e-dados.json`: faces opostas de um cubo planificado e do dado comum. A planificação é uma lista
//! de casas (posição na folha e número) e o cubo é montado de verdade: `montar_cubo` rola um cubo sobre a folha, e as
//! faces opostas saem da orientação final. A regra da aula ("pule uma casa na fileira; as duas abas são opostas") é o
//! segundo caminho. Os erros saem da regra de cada um: tomar a vizinha por oposta, tomar a outra ponta da fileira,
//! esquecer a face de baixo, juntar faces opostas num canto e responder a oposta da face pedida.

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M, Pergunta,
};

const ID: &str = "planificacoes-e-dados";

const LADO_A_LADO: &str = "e-lado-a-lado";
const PONTAS_OPOSTAS: &str = "e-pontas-opostas";
const ESQUECE_A_DE_BAIXO: &str = "e-esquece-a-de-baixo";
const IGNORA_OPOSTAS: &str = "e-ignora-opostas";
const OPOSTA_EM_VEZ_DA_FACE: &str = "e-oposta-em-vez-da-face";

// ---------------------------------------------------------------------------------------------------------------
// Montar o cubo rolando sobre a folha
// ---------------------------------------------------------------------------------------------------------------

/// Uma posição na folha: (coluna, linha), a coluna cresce para a direita e a linha, para baixo.
type Posicao = (i64, i64);
/// Uma casa da planificação: onde está e o número escrito nela.
type Casa = (Posicao, i64);
/// Para cada número, o número da face oposta a ele.
type Opostos = BTreeMap<i64, i64>;
/// A face do cubo que está em cada posição: baixo, cima, norte, sul, leste, oeste. As faces são numeradas pela
/// posição que ocupam no início, de modo que a oposta da face `f` é a `f ^ 1`.
type Orientacao = [usize; 6];

const INICIAL: Orientacao = [0, 1, 2, 3, 4, 5];
/// Os quatro passos do cubo sobre a folha: leste, oeste, sul e norte.
const PASSOS: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// O cubo tomba um quarto de volta sobre a aresta do lado `passo`: a face daquele lado passa a ser a de baixo.
fn rolar(o: Orientacao, passo: (i64, i64)) -> Orientacao {
    let (lado, contrario) = match passo {
        (1, 0) => (4, 5),
        (-1, 0) => (5, 4),
        (0, 1) => (3, 2),
        (0, -1) => (2, 3),
        outro => panic!("{outro:?} não é um passo"),
    };
    let mut nova = o;
    nova[0] = o[lado];
    nova[contrario] = o[0];
    nova[1] = o[contrario];
    nova[lado] = o[1];
    nova
}

/// As 24 posições do cubo, geradas por quartos de volta em dois eixos.
fn rotacoes() -> Vec<Orientacao> {
    let mut achadas = BTreeSet::from([INICIAL]);
    let mut pendentes = vec![INICIAL];
    while let Some(o) = pendentes.pop() {
        for passo in [PASSOS[0], PASSOS[2]] {
            let nova = rolar(o, passo);
            if achadas.insert(nova) {
                pendentes.push(nova);
            }
        }
    }
    achadas.into_iter().collect()
}

/// Monta o cubo: parte da primeira casa com o cubo apoiado nela e, em busca em profundidade, rola o cubo para cada casa
/// vizinha; a face que fica embaixo recebe o número da casa. `None` se a folha não fecha um cubo: não tem seis casas
/// ligadas, duas casas caem na mesma face ou duas rotas até uma casa dão posições diferentes.
fn montar_cubo(casas: &[Casa]) -> Option<Opostos> {
    let numero: BTreeMap<Posicao, i64> = casas.iter().copied().collect();
    if casas.len() != 6 || numero.len() != 6 {
        return None;
    }
    let primeira = casas[0].0;
    let mut orientacao = BTreeMap::from([(primeira, INICIAL)]);
    let mut pendentes = vec![primeira];
    while let Some(p) = pendentes.pop() {
        for passo in PASSOS {
            let q = (p.0 + passo.0, p.1 + passo.1);
            if !numero.contains_key(&q) {
                continue;
            }
            let rolada = rolar(orientacao[&p], passo);
            match orientacao.get(&q) {
                Some(ja) if *ja != rolada => return None,
                Some(_) => {}
                None => {
                    orientacao.insert(q, rolada);
                    pendentes.push(q);
                }
            }
        }
    }
    if orientacao.len() != 6 {
        return None;
    }
    let mut da_face: [Option<i64>; 6] = [None; 6];
    for (p, o) in &orientacao {
        if da_face[o[0]].replace(numero[p]).is_some() {
            return None;
        }
    }
    (0..6)
        .map(|f| Some((da_face[f]?, da_face[f ^ 1]?)))
        .collect()
}

/// Os cantos do cubo: as trincas de faces duas a duas não opostas (três faces que se encontram num vértice).
fn cantos(opostos: &Opostos) -> Vec<Vec<i64>> {
    let numeros: Vec<i64> = opostos.keys().copied().collect();
    combinacoes(&numeros, 3)
        .into_iter()
        .filter(|trinca| {
            trinca
                .iter()
                .all(|a| trinca.iter().all(|b| opostos[a] != *b))
        })
        .collect()
}

fn menor_canto(opostos: &Opostos) -> Vec<i64> {
    cantos(opostos)
        .into_iter()
        .min_by_key(|c| c.iter().sum::<i64>())
        .expect("todo cubo tem cantos")
}

/// A menor soma de um canto pelo método da aula: de cada par de opostas, a menor.
fn menor_canto_por_pares(opostos: &Opostos) -> i64 {
    opostos.iter().filter(|(a, b)| a < b).map(|(a, _)| *a).sum()
}

/// A soma de todos os números do cubo.
fn soma_das_faces(opostos: &Opostos) -> i64 {
    opostos.keys().sum()
}

/// Os números das casas que têm lado comum com a casa de `n` na folha.
fn vizinhas(casas: &[Casa], n: i64) -> Vec<i64> {
    let (pos, _) = casas.iter().find(|(_, m)| *m == n).expect("casa");
    casas
        .iter()
        .filter(|((c, l), _)| {
            PASSOS
                .iter()
                .any(|p| (pos.0 + p.0, pos.1 + p.1) == (*c, *l))
        })
        .map(|(_, m)| *m)
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------
// As planificações da aula
// ---------------------------------------------------------------------------------------------------------------

/// Uma fileira de 4 casas e duas abas, uma em cima e outra embaixo, cada uma como (coluna da fileira, número).
#[derive(Clone, Copy)]
struct Fileira {
    numeros: [i64; 4],
    cima: (usize, i64),
    baixo: (usize, i64),
}

impl Fileira {
    fn casas(&self) -> Vec<Casa> {
        let mut casas: Vec<Casa> = self
            .numeros
            .iter()
            .enumerate()
            .map(|(c, n)| ((c as i64, 0), *n))
            .collect();
        casas.push(((self.cima.0 as i64, -1), self.cima.1));
        casas.push(((self.baixo.0 as i64, 1), self.baixo.1));
        casas
    }

    fn cubo(&self) -> Opostos {
        montar_cubo(&self.casas()).expect("a fileira fecha um cubo")
    }

    /// O método da aula: na fileira, pular uma casa; as duas abas são opostas entre si.
    fn pular_uma(&self, n: i64) -> i64 {
        if n == self.cima.1 {
            return self.baixo.1;
        }
        if n == self.baixo.1 {
            return self.cima.1;
        }
        let i = self.numeros.iter().position(|m| *m == n).expect("número");
        self.numeros[(i + 2) % 4]
    }

    /// A outra ponta da fileira, para quem está numa ponta.
    fn outra_ponta(&self, n: i64) -> i64 {
        let [primeiro, .., ultimo] = self.numeros;
        match n {
            _ if n == primeiro => ultimo,
            _ if n == ultimo => primeiro,
            _ => panic!("{n} não está numa ponta"),
        }
    }

    fn fileira_dita(&self) -> String {
        let [a, b, c, d] = self.numeros;
        format!("uma fileira de 4 casas com {a}, {b}, {c} e {d}")
    }

    /// Como o enunciado descreve a fileira, na ordem em que o diz.
    fn trechos(&self) -> Vec<String> {
        vec![
            format!("{}, da esquerda para a direita", self.fileira_dita()),
            format!(
                "O {} fica encostado em cima do {}, e o {}, encostado embaixo do {}",
                self.cima.1, self.numeros[self.cima.0], self.baixo.1, self.numeros[self.baixo.0]
            ),
        ]
    }

    /// Como o enunciado dos quatro dados descreve a mesma fileira (as abas vêm ligadas por "com").
    fn trechos_do_bloco(&self) -> Vec<String> {
        vec![
            self.fileira_dita(),
            format!(
                "com o {} encostado em cima do {} e o {}, encostado embaixo do {}",
                self.cima.1, self.numeros[self.cima.0], self.baixo.1, self.numeros[self.baixo.0]
            ),
        ]
    }
}

/// A âncora: o 3 sobre o 2 e o 4 sob o 6, em colunas diferentes.
const ANCORA: Fileira = Fileira {
    numeros: [1, 2, 6, 5],
    cima: (1, 3),
    baixo: (2, 4),
};
const EXPLORACAO: Fileira = Fileira {
    numeros: [2, 6, 3, 1],
    cima: (1, 4),
    baixo: (1, 5),
};
const V_CRUZ: Fileira = Fileira {
    numeros: [3, 5, 4, 2],
    cima: (2, 1),
    baixo: (2, 6),
};
const V_PONTAS: Fileira = Fileira {
    numeros: [2, 4, 5, 3],
    cima: (1, 1),
    baixo: (1, 6),
};
const V_TAMPAS: Fileira = Fileira {
    numeros: [1, 2, 3, 4],
    cima: (0, 5),
    baixo: (3, 6),
};
const S_OPOSTO: Fileira = Fileira {
    numeros: [6, 2, 1, 5],
    cima: (2, 3),
    baixo: (2, 4),
};
const P_DADOS: Fileira = Fileira {
    numeros: [1, 3, 2, 6],
    cima: (1, 4),
    baixo: (2, 5),
};

/// Cada pergunta cujo enunciado descreve uma fileira (a âncora é dita nas falas), com a fileira que ele descreve.
const FILEIRAS: [(&str, Fileira); 9] = [
    ("ex-oposto-do-2", EXPLORACAO),
    ("ex-oposto-do-4", EXPLORACAO),
    ("ex-lados", EXPLORACAO),
    ("ex-canto", EXPLORACAO),
    ("v-cruz", V_CRUZ),
    ("v-pontas", V_PONTAS),
    ("v-tampas-nas-pontas", V_TAMPAS),
    ("s-oposto", S_OPOSTO),
    ("p-quatro-dados", P_DADOS),
];

/// A escada de 6 casas do enunciado: o 1 e o 2 lado a lado; embaixo do 2, o 3, e à direita do 3, o 4; embaixo do 4, o 5,
/// e à direita do 5, o 6.
fn escada() -> Vec<Casa> {
    let mut casas: Vec<Casa> = vec![((0, 0), 1), ((1, 0), 2)];
    for n in 3..=6 {
        let (c, l) = casas.last().expect("casas").0;
        // Os números ímpares descem; os pares vão para a direita.
        casas.push((if n % 2 == 1 { (c, l + 1) } else { (c + 1, l) }, n));
    }
    casas
}

/// Quantas casas adiante, na sequência da escada, fica a face oposta.
const PASSO_DA_ESCADA: i64 = 3;

// ---------------------------------------------------------------------------------------------------------------
// O dado comum
// ---------------------------------------------------------------------------------------------------------------

/// No dado comum as faces opostas somam isto.
const SOMA_DE_OPOSTAS: i64 = 7;

fn dado_comum() -> Opostos {
    (1..=6).map(|f| (f, SOMA_DE_OPOSTAS - f)).collect()
}

/// A soma das quatro faces dos lados de um cubo apoiado na face `em_cima`: tudo menos a de cima e a de baixo.
fn soma_dos_lados(opostos: &Opostos, em_cima: i64) -> i64 {
    opostos
        .keys()
        .filter(|f| **f != em_cima && **f != opostos[&em_cima])
        .sum()
}

/// O número como trecho de enunciado (`Linha` pede `&'static str`; o teste vaza poucos bytes).
fn fixo(n: i64) -> &'static str {
    Box::leak(n.to_string().into_boxed_str())
}

/// `v-mesa`: o que as cinco faces à mostra somam.
const A_MOSTRA_V_MESA: i64 = 17;
/// `s-mesa`: o que as cinco faces à mostra somam.
const A_MOSTRA_S_MESA: i64 = 20;

/// A pilha de `p-pilha-dados`: (dados, soma de cada par encostado, (qual dado, número visível na lateral)).
const PILHA: (usize, i64, (usize, i64)) = (4, 8, (3, 4));

/// O cubo de `s-canto`: o 1 é oposto ao 2, o 3 ao 4 e o 5 ao 6.
fn cubo_da_saida() -> Opostos {
    [(1, 2), (3, 4), (5, 6)]
        .into_iter()
        .flat_map(|(a, b)| [(a, b), (b, a)])
        .collect()
}

/// A face de baixo de um dado comum na mesa cujas cinco faces à mostra somam `a_mostra`.
fn de_baixo(a_mostra: i64) -> i64 {
    let dado = dado_comum();
    so_um(
        dado.keys()
            .copied()
            .filter(|f| soma_das_faces(&dado) - f == a_mostra)
            .collect(),
    )
}

/// Dados comuns empilhados: as bases (faces de baixo) de cada dado, de baixo para cima, em toda pilha de `n` dados em
/// que cada par de faces encostadas (a de cima de um e a de baixo do seguinte) soma `soma` e o número `visivel` aparece
/// na lateral do dado `dado` (contado de baixo, a partir de 1).
fn pilhas(n: usize, soma: i64, (dado, visivel): (usize, i64)) -> Vec<Vec<i64>> {
    let comum = dado_comum();
    (1..=6)
        .filter_map(|primeira| {
            let mut bases = vec![primeira];
            for _ in 1..n {
                let proxima = soma - comum[bases.last().expect("bases")];
                if !(1..=6).contains(&proxima) {
                    return None;
                }
                bases.push(proxima);
            }
            let base = bases[dado - 1];
            (visivel != base && visivel != comum[&base]).then_some(bases)
        })
        .collect()
}

/// A mesma pilha pela regra da aula: a base cresce `soma − 7` a cada dado, e a última tem de caber em 1 a 6.
fn base_da_pilha(n: usize, soma: i64, (dado, visivel): (usize, i64)) -> i64 {
    let passo = soma - SOMA_DE_OPOSTAS;
    let comum = dado_comum();
    let ultima_cabe = 6 - (n as i64 - 1) * passo;
    so_um(
        (1..=ultima_cabe)
            .filter(|primeira| {
                let base = primeira + (dado as i64 - 1) * passo;
                visivel != base && visivel != comum[&base]
            })
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------------------------------
// As fotos do cubo colorido
// ---------------------------------------------------------------------------------------------------------------

const CORES: [&str; 6] = ["azul", "verde", "roxa", "preta", "branca", "cinza"];

fn cor(nome: &str) -> usize {
    CORES.iter().position(|c| *c == nome).expect("cor")
}

/// Uma foto mostra a face de cima, a da frente e a da direita, nesta ordem.
type Foto = [usize; 3];

fn fotos() -> [Foto; 2] {
    [
        [cor("azul"), cor("verde"), cor("roxa")],
        [cor("azul"), cor("preta"), cor("branca")],
    ]
}

/// Uma foto é do cubo se, em alguma das 24 posições dele, as faces de cima (1), da frente (sul, 3) e da direita (leste,
/// 4) têm essas cores. `cores[f]` é a cor da face `f`.
fn mostra(cores: &[usize], foto: &Foto) -> Option<Orientacao> {
    rotacoes()
        .into_iter()
        .find(|r| cores[r[1]] == foto[0] && cores[r[3]] == foto[1] && cores[r[4]] == foto[2])
}

/// Todas as maneiras de pintar as faces com as 6 cores que mostram as duas fotos, cada uma com a posição que dá a
/// primeira foto: `(cores por face, posição da primeira foto)`.
fn pinturas(fotos: &[Foto]) -> Vec<(Vec<usize>, Orientacao)> {
    permutacoes(&(0..6).collect::<Vec<usize>>())
        .into_iter()
        .filter_map(|cores| {
            let primeira = mostra(&cores, &fotos[0])?;
            fotos[1..]
                .iter()
                .all(|f| mostra(&cores, f).is_some())
                .then_some((cores, primeira))
        })
        .collect()
}

/// As cores que podem ficar opostas a `cor`, em todas as pinturas que mostram as fotos.
fn opostas_de(fotos: &[Foto], cor: usize) -> BTreeSet<usize> {
    pinturas(fotos)
        .iter()
        .map(|(cores, _)| {
            let face = cores.iter().position(|c| *c == cor).expect("cor pintada");
            cores[face ^ 1]
        })
        .collect()
}

/// As quatro faces em volta da de cima da primeira foto, a partir da frente e girando para a direita, em toda pintura.
fn aneis(fotos: &[Foto]) -> BTreeSet<[usize; 4]> {
    pinturas(fotos)
        .iter()
        .map(|(cores, r)| [3, 4, 2, 5].map(|posicao| cores[r[posicao]]))
        .collect()
}

/// Uma cor aparece numa foto ao lado de `cor`.
fn aparece_junto(fotos: &[Foto], cor: usize, outra: usize) -> bool {
    fotos.iter().any(|f| f.contains(&cor) && f.contains(&outra))
}

// ---------------------------------------------------------------------------------------------------------------
// Erros: o valor de cada um sai da regra
// ---------------------------------------------------------------------------------------------------------------

/// `e-lado-a-lado`: a casa vizinha na folha no lugar da oposta.
fn vizinha_na_folha(casas: &[Casa], n: i64) -> i64 {
    so_um(vizinhas(casas, n))
}

/// `e-ignora-opostas`: as três menores faces, sem olhar quais são opostas.
fn tres_menores(opostos: &Opostos) -> i64 {
    opostos.keys().take(3).sum()
}

/// `e-esquece-a-de-baixo`: tira só a face de cima da soma das seis.
fn sem_so_a_de_cima(opostos: &Opostos, em_cima: i64) -> i64 {
    soma_das_faces(opostos) - em_cima
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: as duas múltiplas escolhas.
enum Especifico {
    /// `p-fotos`: a cor oposta à verde, em duas fotos.
    Fotos,
    /// `v-regra`: a soma das quatro faces dos lados do dado comum com o número N em cima.
    Regra,
}
use Especifico::{Fotos, Regra};

/// A alternativa de `v-regra`: (texto, a fórmula de N, erro), na ordem do JSON.
type FormulaDeN = fn(i64) -> i64;
const REGRA: [(&str, FormulaDeN, Option<&str>); 5] = [
    ("21 − 2 × N", |n| 21 - 2 * n, None),
    ("7 + N", |n| 7 + n, None),
    ("Sempre 14", |_| 14, None),
    ("21 − N", |n| 21 - n, Some(ESQUECE_A_DE_BAIXO)),
    ("14 − N", |n| 14 - n, None),
];

/// As cores das alternativas de `p-fotos`, na ordem do JSON.
const ALTERNATIVAS_DAS_FOTOS: [&str; 5] = ["roxa", "cinza", "azul", "preta", "branca"];

/// As alternativas de `p-fotos`: (texto, cor, erro). Quem aparece numa foto ao lado da verde e não é oposta a ela é o
/// erro `e-lado-a-lado`.
fn alternativas_das_fotos() -> Vec<(String, usize, Option<&'static str>)> {
    let (fotos, verde) = (fotos(), cor("verde"));
    ALTERNATIVAS_DAS_FOTOS
        .iter()
        .map(|nome| {
            let c = cor(nome);
            let junto = aparece_junto(&fotos, verde, c);
            (format!("A {nome}"), c, junto.then_some(LADO_A_LADO))
        })
        .collect()
}

/// A tabela de casos. Os trechos do enunciado que descrevem uma fileira são conferidos à parte (`FILEIRAS`).
fn casos() -> Vec<Linha<Especifico>> {
    let (ancora, dado) = (ANCORA.cubo(), dado_comum());
    let exploracao = EXPLORACAO.cubo();
    let escada = escada();
    let da_escada = montar_cubo(&escada).expect("a escada fecha um cubo");
    let saida = cubo_da_saida();
    let dados = P_DADOS.cubo();
    let n_dados = 2 * 2;
    let soma = soma_das_faces(&dado);
    let (n_pilha, soma_pilha, visivel_pilha) = PILHA;
    let base = so_um(pilhas(n_pilha, soma_pilha, visivel_pilha))[0];
    vec![
        // Revisão: as peças da exposição, cada uma com um segundo caminho.
        (
            "r-soma-de-1-a-6",
            vec!["1 + 2 + 3 + 4 + 5 + 6"],
            Caso::Conta {
                valor: 1 + 2 + 3 + 4 + 5 + 6,
                metodo: soma_das_faces(&ancora),
            },
        ),
        (
            "r-21-menos-7",
            vec!["21 − 7"],
            Caso::Conta {
                valor: 21 - 7,
                metodo: soma_dos_lados(&dado, 1),
            },
        ),
        (
            "r-7-menos-2",
            vec!["7 − 2"],
            Caso::Conta {
                valor: 7 - 2,
                metodo: dado[&2],
            },
        ),
        // Exploração: a fileira 2, 6, 3, 1 com o 4 e o 5 no 6.
        (
            "ex-oposto-do-2",
            vec![],
            Num {
                valor: exploracao[&2],
                metodo: EXPLORACAO.pular_uma(2),
                erros: vec![(LADO_A_LADO, vizinha_na_folha(&EXPLORACAO.casas(), 2))],
            },
        ),
        (
            "ex-oposto-do-4",
            vec![],
            Num {
                valor: exploracao[&4],
                metodo: EXPLORACAO.pular_uma(4),
                erros: vec![(LADO_A_LADO, vizinha_na_folha(&EXPLORACAO.casas(), 4))],
            },
        ),
        (
            "ex-lados",
            vec![],
            Num {
                valor: soma_dos_lados(&exploracao, 2),
                metodo: soma_das_faces(&exploracao) - 2 - exploracao[&2],
                erros: vec![(ESQUECE_A_DE_BAIXO, sem_so_a_de_cima(&exploracao, 2))],
            },
        ),
        (
            "ex-canto",
            vec![],
            Num {
                valor: menor_canto(&exploracao).iter().sum(),
                metodo: menor_canto_por_pares(&exploracao),
                erros: vec![(IGNORA_OPOSTAS, tres_menores(&exploracao))],
            },
        ),
        // Variação.
        (
            "v-cruz",
            vec![],
            Num {
                valor: V_CRUZ.cubo()[&5],
                metodo: V_CRUZ.pular_uma(5),
                erros: vec![],
            },
        ),
        (
            "v-escada",
            vec![],
            Num {
                valor: da_escada[&1],
                metodo: 1 + PASSO_DA_ESCADA,
                erros: vec![(LADO_A_LADO, vizinha_na_folha(&escada, 1))],
            },
        ),
        (
            "v-pontas",
            vec![],
            Num {
                valor: V_PONTAS.cubo()[&3],
                metodo: V_PONTAS.pular_uma(3),
                erros: vec![(PONTAS_OPOSTAS, V_PONTAS.outra_ponta(3))],
            },
        ),
        (
            "v-tampas-nas-pontas",
            vec![],
            Num {
                valor: V_TAMPAS.cubo()[&5],
                metodo: V_TAMPAS.pular_uma(5),
                erros: vec![(LADO_A_LADO, vizinha_na_folha(&V_TAMPAS.casas(), 5))],
            },
        ),
        (
            "v-mesa",
            vec![fixo(A_MOSTRA_V_MESA)],
            Num {
                valor: de_baixo(A_MOSTRA_V_MESA),
                metodo: soma - A_MOSTRA_V_MESA,
                erros: vec![(OPOSTA_EM_VEZ_DA_FACE, dado[&de_baixo(A_MOSTRA_V_MESA)])],
            },
        ),
        ("v-regra", vec!["N em cima"], Proprio(Regra)),
        // Síntese.
        (
            "sv-cinco-a-mostra",
            vec!["o 5 em cima"],
            Num {
                valor: soma_das_faces(&dado) - dado[&5],
                metodo: soma - (SOMA_DE_OPOSTAS - 5),
                erros: vec![],
            },
        ),
        // Saída.
        (
            "s-oposto",
            vec![],
            Num {
                valor: S_OPOSTO.cubo()[&6],
                metodo: S_OPOSTO.pular_uma(6),
                erros: vec![(LADO_A_LADO, vizinha_na_folha(&S_OPOSTO.casas(), 6))],
            },
        ),
        (
            "s-mesa",
            vec![fixo(A_MOSTRA_S_MESA)],
            Num {
                valor: dado[&de_baixo(A_MOSTRA_S_MESA)],
                metodo: SOMA_DE_OPOSTAS - (soma - A_MOSTRA_S_MESA),
                erros: vec![(OPOSTA_EM_VEZ_DA_FACE, de_baixo(A_MOSTRA_S_MESA))],
            },
        ),
        (
            "s-canto",
            vec!["o 1 é oposto ao 2, o 3 ao 4 e o 5 ao 6"],
            Num {
                valor: menor_canto(&saida).iter().sum(),
                metodo: menor_canto_por_pares(&saida),
                erros: vec![(IGNORA_OPOSTAS, tres_menores(&saida))],
            },
        ),
        // Prática.
        (
            "p-fotos",
            vec!["azul, verde, roxa, preta, branca e cinza"],
            Proprio(Fotos),
        ),
        (
            "p-quatro-dados",
            vec!["Quatro cubos", "2 por 2"],
            Num {
                valor: n_dados * menor_canto(&dados).iter().sum::<i64>(),
                metodo: n_dados * menor_canto_por_pares(&dados),
                erros: vec![(IGNORA_OPOSTAS, n_dados * tres_menores(&dados))],
            },
        ),
        (
            "p-pilha-dados",
            vec![
                "Quatro dados comuns",
                "a soma é 8",
                "terceiro dado",
                "aparece o 4",
            ],
            Num {
                valor: base,
                metodo: base_da_pilha(n_pilha, soma_pilha, visivel_pilha),
                erros: vec![(OPOSTA_EM_VEZ_DA_FACE, dado[&base])],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Fotos => erros_da_tabela(&alternativas_das_fotos()),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

fn confere_fotos(p: &Pergunta) {
    let (fotos, verde) = (fotos(), cor("verde"));
    let oposta = opostas_de(&fotos, verde);
    assert_eq!(oposta, BTreeSet::from([cor("preta")]), "só a preta");
    let itens = alternativas_das_fotos();
    let itens: Vec<(&str, usize, Option<&str>)> =
        itens.iter().map(|(t, c, e)| (t.as_str(), *c, *e)).collect();
    confere_formulas(p, &itens, |c| oposta.contains(c));
}

fn confere_regra(p: &Pergunta) {
    let dado = dado_comum();
    confere_formulas(p, &REGRA, |formula| {
        (1..=6).all(|n| formula(n) == soma_dos_lados(&dado, n))
    });
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    confere_gabaritos(aula, &casos(), |p, _, caso| match caso {
        Fotos => confere_fotos(p),
        Regra => confere_regra(p),
    });
    // Cada enunciado com uma fileira a descreve como a tabela `FILEIRAS`.
    let perguntas = perguntas_por_id(aula);
    for (id, fileira) in FILEIRAS {
        let trechos = if id == "p-quatro-dados" {
            fileira.trechos_do_bloco()
        } else {
            fileira.trechos()
        };
        let trechos: Vec<&str> = trechos.iter().map(String::as_str).collect();
        confere_enunciado(perguntas[id], &trechos);
    }
    confere_enunciados_das_fotos(perguntas["p-fotos"]);
    confere_enunciado_da_escada(perguntas["v-escada"]);
    explicacoes_das_contas(aula);
}

/// O enunciado de `p-fotos` diz as seis cores e as duas fotos como a tabela.
fn confere_enunciados_das_fotos(p: &Pergunta) {
    let [primeira, segunda] = fotos();
    let nome = |f: &Foto| f.map(|c| CORES[c]);
    let [cima, frente, direita] = nome(&primeira);
    let [cima2, frente2, direita2] = nome(&segunda);
    let dito = |cima: &str, frente: &str, direita: &str| {
        format!("a de cima é {cima}, a da frente é {frente} e a da direita é {direita}")
    };
    confere_enunciado(
        p,
        &[
            &format!(
                "Numa foto, a face {}",
                dito(cima, frente, direita).replacen("a de cima", "de cima", 1)
            ),
            &format!("Noutra, {}", dito(cima2, frente2, direita2)),
            &format!("Que cor fica oposta à {}?", CORES[cor("verde")]),
        ],
    );
}

/// O enunciado de `v-escada` descreve a escada que o teste monta.
fn confere_enunciado_da_escada(p: &Pergunta) {
    let casas = escada();
    let em = |n: i64| casas.iter().find(|(_, m)| *m == n).expect("casa").0;
    // O 1 e o 2 lado a lado; cada número ímpar de 3 a 5 está embaixo do anterior; cada par de 4 a 6, à direita.
    assert_eq!((em(2).0 - em(1).0, em(2).1 - em(1).1), (1, 0));
    let mut trechos = vec!["o 1 e o 2 lado a lado".to_string()];
    for n in 3..=6 {
        let (antes, agora) = (em(n - 1), em(n));
        let onde = match (agora.0 - antes.0, agora.1 - antes.1) {
            (0, 1) => "embaixo do",
            (1, 0) => "à direita do",
            outro => panic!("passo {outro:?}"),
        };
        trechos.push(format!("{onde} {}, o {n}", n - 1));
    }
    let trechos: Vec<&str> = trechos.iter().map(String::as_str).collect();
    confere_enunciado(p, &trechos);
}

/// As explicações citam o que o teste calcula dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let (dado, exploracao) = (dado_comum(), EXPLORACAO.cubo());
    let soma = soma_das_faces(&dado);
    let o = |f: &Fileira, n: i64| f.cubo()[&n];
    let sao_opostos = |a: i64, b: i64| format!("o {a} e o {b} são opostos");
    confere_explicacao(aula, "ex-oposto-do-2", sao_opostos(2, o(&EXPLORACAO, 2)));
    confere_explicacao(
        aula,
        "ex-oposto-do-4",
        format!(
            "o {} e o {} são as duas abas",
            EXPLORACAO.cima.1, EXPLORACAO.baixo.1
        ),
    );
    confere_explicacao(
        aula,
        "ex-lados",
        format!(
            "o 2 está em cima e o {}, oposto a ele, embaixo; {soma} − 2 − {} = {}",
            exploracao[&2],
            exploracao[&2],
            soma_dos_lados(&exploracao, 2)
        ),
    );
    let canto = menor_canto(&exploracao);
    confere_explicacao(
        aula,
        "ex-canto",
        format!("{} = {}", unidos(&canto, " + "), canto.iter().sum::<i64>()),
    );
    confere_explicacao(aula, "v-cruz", sao_opostos(5, o(&V_CRUZ, 5)));
    confere_explicacao(
        aula,
        "v-escada",
        sao_opostos(1, montar_cubo(&escada()).expect("escada")[&1]),
    );
    confere_explicacao(aula, "v-pontas", sao_opostos(3, o(&V_PONTAS, 3)));
    confere_explicacao(
        aula,
        "v-pontas",
        format!(
            "o {}, na outra ponta, encosta no 3",
            V_PONTAS.outra_ponta(3)
        ),
    );
    confere_explicacao(
        aula,
        "v-tampas-nas-pontas",
        format!("o 5 encosta no {}", vizinha_na_folha(&V_TAMPAS.casas(), 5)),
    );
    confere_explicacao(
        aula,
        "v-mesa",
        format!("{soma} − {A_MOSTRA_V_MESA} = {}", de_baixo(A_MOSTRA_V_MESA)),
    );
    confere_explicacao(
        aula,
        "v-regra",
        format!("{soma} − {SOMA_DE_OPOSTAS} = {}", soma_dos_lados(&dado, 1)),
    );
    confere_explicacao(
        aula,
        "sv-cinco-a-mostra",
        format!(
            "{SOMA_DE_OPOSTAS} − 5 = {}, e as cinco à mostra somam {soma} − {} = {}",
            dado[&5],
            dado[&5],
            soma - dado[&5]
        ),
    );
    confere_explicacao(aula, "s-oposto", sao_opostos(6, o(&S_OPOSTO, 6)));
    confere_explicacao(
        aula,
        "s-mesa",
        format!(
            "{soma} − {A_MOSTRA_S_MESA} = {}, e a de cima é a oposta a ela, {}",
            de_baixo(A_MOSTRA_S_MESA),
            dado[&de_baixo(A_MOSTRA_S_MESA)]
        ),
    );
    let saida = cubo_da_saida();
    let canto = menor_canto(&saida);
    confere_explicacao(
        aula,
        "s-canto",
        format!("{} = {}", unidos(&canto, " + "), canto.iter().sum::<i64>()),
    );
    let fotos = fotos();
    let abaixo = so_um(opostas_de(&fotos, fotos[0][0]).into_iter().collect());
    confere_explicacao(aula, "p-fotos", format!("a {} fica embaixo", CORES[abaixo]));
    let anel = so_um(aneis(&fotos).into_iter().collect());
    let [a, b, c, d] = anel.map(|c| CORES[c]);
    confere_explicacao(
        aula,
        "p-fotos",
        format!(
            "em volta da {}, em ordem, ficam {a}, {b}, {c} e {d}",
            CORES[fotos[0][0]]
        ),
    );
    let dados = P_DADOS.cubo();
    let canto = menor_canto(&dados);
    let soma_do_canto: i64 = canto.iter().sum();
    confere_explicacao(
        aula,
        "p-quatro-dados",
        format!("{} = {soma_do_canto}", unidos(&canto, " + ")),
    );
    confere_explicacao(
        aula,
        "p-quatro-dados",
        format!("4 × {soma_do_canto} = {}", 4 * soma_do_canto),
    );
    confere_explicacao(
        aula,
        "p-pilha-dados",
        format!("é {} a mais que a do anterior", PILHA.1 - SOMA_DE_OPOSTAS),
    );
    confere_explicacao(
        aula,
        "p-pilha-dados",
        format!(
            "só começando em {}",
            so_um(pilhas(PILHA.0, PILHA.1, PILHA.2))[0]
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 16);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_aula(aula);
    let [n0, n1, n2, n3] = ANCORA.numeros;
    let (cima, baixo) = (ANCORA.cima.1, ANCORA.baixo.1);
    let ancora = ANCORA.cubo();
    let dado = dado_comum();
    let soma = soma_das_faces(&dado);

    // Jeito 1: pular uma. Na fileira, o 1 é oposto ao 6 e o 2 ao 5; as abas são opostas entre si.
    assert_eq!((ancora[&n0], ancora[&n1], ancora[&cima]), (n2, n3, baixo));
    // Jeito 2: com o 2 de base, o teto é o 5; os dois do meio sobem dos lados, opostos entre si; as abas, frente e fundo.
    assert_eq!(ancora[&n1], n3);
    assert_eq!(ancora[&n0], n2);
    // Jeito 3: as vizinhas do 3 ao fechar são todas menos ele e o oposto, e o que sobra é o oposto.
    let encostam: Vec<i64> = ancora
        .keys()
        .copied()
        .filter(|f| *f != cima && *f != ancora[&cima])
        .collect();
    assert_eq!(encostam.len(), 4);
    // O 1 e o 5, nas pontas da fileira, se encostam ao fechar.
    assert_ne!(ancora[&n0], n3);
    // As abas ficam em colunas diferentes na âncora.
    assert_ne!(ANCORA.cima.0, ANCORA.baixo.0);
    // O dado comum: o 2 em cima, embaixo o 5, e os quatro lados somam 14.
    assert_eq!(soma_dos_lados(&dado, 2), soma - 2 - dado[&2]);

    // Caminho inverso: o oposto do 1 pula uma casa, e a face que está lá é a oposta pelo cubo montado.
    let casa_de = |n: i64| ANCORA.numeros.iter().position(|m| *m == n).expect("casa") + 1;
    let (p0, p2) = (casa_de(n0), casa_de(ancora[&n0]));
    assert_eq!(ancora[&n0], n2);
    assert_eq!(p2, p0 + 2);

    let [e0, e1, e2, e3] = EXPLORACAO.numeros;
    let mut dito = vec![
        // Âncora.
        format!("com {n0}, {n1}, {n2} e {n3}, da esquerda para a direita"),
        format!(
            "O {cima} fica encostado em cima do {}, e o {baixo}, encostado embaixo do {}",
            n1, n2
        ),
        format!("que número fica oposto ao {cima}?"),
        // Pular uma.
        format!("o {n0} é oposto ao {n2}, e o {n1}, ao {n3}"),
        format!("Sobram o {cima} e o {baixo}"),
        // Montar.
        format!("Com o {n1} como base, o {n0} e o {n2} sobem dos lados"),
        format!("O {} dobra e vira o teto", ancora[&n1]),
        format!("o {baixo} fica de frente para o {cima}"),
        // Eliminar.
        format!("O único que não encosta no {cima} é o {}", ancora[&cima]),
        format!("Então o {} é o oposto", ancora[&cima]),
        // Cuidado.
        format!("o {n0} e o {n3} estão nas pontas da fileira, mas se encostam ao fechar"),
        format!("o oposto do {cima} é o {}", ancora[&cima]),
        // Abas em colunas diferentes.
        format!("o {cima} sobre o {n1}, o {baixo} sob o {n2}"),
        // Caminho inverso: em que casa fica o oposto de n0.
        format!("em que casa da fileira o {n2} fica oposto ao {n0}?"),
        format!("O {n0} está na {p0}ª casa"),
        format!("a {p2}ª, a casa do {n2}"),
        // Dado comum.
        format!("as faces opostas somam {SOMA_DE_OPOSTAS}"),
        format!("{} = {soma}", unidos(&(1..=6).collect::<Vec<i64>>(), " + ")),
        format!("{} − 2 = {}", SOMA_DE_OPOSTAS, dado[&2]),
        format!("{soma} − 2 − {} = {}", dado[&2], soma_dos_lados(&dado, 2)),
        // Problema novo.
        format!("a fileira tem {e0}, {e1}, {e2} e {e3}"),
        format!(
            "O {} fica encostado em cima do {}, e o {}, encostado embaixo do {}",
            EXPLORACAO.cima.1,
            EXPLORACAO.numeros[EXPLORACAO.cima.0],
            EXPLORACAO.baixo.1,
            EXPLORACAO.numeros[EXPLORACAO.baixo.0]
        ),
    ];
    // Ao fechar, o 3 encosta em cada uma das quatro vizinhas.
    dito.extend(encostam.iter().map(|f| format!("no {f}")));
    confere_falas(&falas, &dito);

    // O quadro, com os mesmos números.
    let pares = |f: &Fileira| {
        let c = f.cubo();
        c.iter()
            .filter(|(a, b)| a < b)
            .map(|(a, b)| format!("{a}–{b}"))
            .collect::<Vec<_>>()
    };
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "fileira {} {} {} {}; {cima} sobre o {n1}; {baixo} sob o {n2}",
            n0, n1, n2, n3
        ),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("oposto do {cima}: {}", ancora[&cima]),
    );
    confere_quadro(aula, "q-pular", &unidos(&pares(&ANCORA), ", "));
    confere_quadro(
        aula,
        "q-montar",
        &format!(
            "base {n1}: teto {}; {cima} e {baixo} frente e fundo",
            ancora[&n1]
        ),
    );
    confere_quadro(
        aula,
        "q-inverso",
        &format!("{} oposto ao {n0}: casa {p2} = {p0} + 2", ancora[&n0]),
    );
    confere_quadro(
        aula,
        "q-eliminar",
        &format!("vizinhas do {cima}: {}, {}, {}, {}", n1, n0, n2, n3),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "2 em cima: {soma} − 2 − {} = {}",
            dado[&2],
            soma_dos_lados(&dado, 2)
        ),
    );
    let [p0, p1, p2, p3] = V_PONTAS.numeros;
    let c = V_PONTAS.cubo();
    confere_quadro(
        aula,
        "q-var-pontas",
        &format!("{p0} {p1} {p2} {p3}: {p0}–{}, {p1}–{}", c[&p0], c[&p1]),
    );
    confere_quadro(
        aula,
        "q-var-mesa",
        &format!(
            "{A_MOSTRA_V_MESA} → embaixo {soma} − {A_MOSTRA_V_MESA} = {}",
            de_baixo(A_MOSTRA_V_MESA)
        ),
    );
    confere_quadro(
        aula,
        "q-sint-2",
        &format!("opostas somam {SOMA_DE_OPOSTAS}; tudo soma {soma}"),
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-cruz",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-escada",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-pontas",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tampas-nas-pontas",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-mesa",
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
            ("p-fotos", "ref-obmep-2019-n1-q9"),
            ("p-quatro-dados", "ref-obmep-2022-n1-q16"),
            ("p-pilha-dados", "ref-obmep-2024-n1-q18"),
        ],
        5,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2024 Q18: com três dados, soma 5 e o 1 à mostra no dado de baixo, o topo é o 6 (e só ele).
    let pilha = so_um(pilhas(3, 5, (1, 1)));
    let comum = dado_comum();
    assert_eq!(comum[pilha.last().expect("dados")], 6);
}

#[test]
fn montar_cubo_fecha_so_planificacoes_de_cubo() {
    // A cruz da âncora: os pares (1, 6), (2, 5), (3, 4).
    let ancora = ANCORA.cubo();
    assert_eq!(
        ancora,
        Opostos::from([(1, 6), (6, 1), (2, 5), (5, 2), (3, 4), (4, 3)])
    );
    // Toda planificação de fileira com uma aba em cima e outra embaixo fecha, e as opostas são as de "pular uma".
    for (c1, c2) in tuplas(&[4, 4]).into_iter().map(|t| (t[0], t[1])) {
        let f = Fileira {
            numeros: [1, 2, 3, 4],
            cima: (c1, 5),
            baixo: (c2, 6),
        };
        for n in 1..=6 {
            assert_eq!(f.cubo()[&n], f.pular_uma(n), "abas nas colunas {c1} e {c2}");
        }
    }
    // A escada 2-2-2 fecha, e a oposta fica 3 casas adiante na sequência.
    let escada = montar_cubo(&escada()).expect("a escada fecha");
    for n in 1..=3 {
        assert_eq!(escada[&n], n + PASSO_DA_ESCADA);
    }
    // Cinco casas em fila com uma aba: a 5ª cai na face da 1ª.
    let fila: Vec<Casa> = (0..5)
        .map(|c| ((c, 0), c + 1))
        .chain([((1, -1), 6)])
        .collect();
    assert_eq!(montar_cubo(&fila), None);
    // Duas abas do mesmo lado fecham no mesmo teto: nas pontas, no meio, ou lado a lado (um quadrado 2 por 2).
    for (a, b) in [(0, 3), (0, 2), (1, 2)] {
        let casas: Vec<Casa> = (0..4)
            .map(|c| ((c, 0), c + 1))
            .chain([((a, -1), 5), ((b, -1), 6)])
            .collect();
        assert_eq!(
            montar_cubo(&casas),
            None,
            "abas em cima nas colunas {a} e {b}"
        );
    }
    // Seis casas soltas, ou menos de seis, não são planificação.
    let soltas: Vec<Casa> = (0..6).map(|c| ((2 * c, 0), c + 1)).collect();
    assert_eq!(montar_cubo(&soltas), None);
    assert_eq!(montar_cubo(&ANCORA.casas()[..5]), None);
    // O cubo tem 24 posições e 8 cantos.
    assert_eq!(rotacoes().len(), 24);
    assert_eq!(cantos(&ancora).len(), 8);
}
