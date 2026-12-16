//! `aulas/pilhas-e-camadas.json`: pilhas de caixas e de copos (o que precisa sair antes de pegar uma peça) e a ordem em
//! que cartões e adesivos foram colados. O gabarito de cada pilha sai da força bruta por subconjuntos (`minimo`) e a
//! ordem de colagem, de todas as permutações filtradas pelas regras "X cobre Y" (`ordens`); o segundo caminho é o
//! método da aula: subir pelos apoios (`acima`, um ponto fixo, e `niveis`). Os erros saem da regra de origem de cada um.

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M, Pergunta,
};

const ID: &str = "pilhas-e-camadas";

const SO_DE_CIMA: &str = "e-so-de-cima";
const CONTA_PROPRIA: &str = "e-conta-a-propria";
const MESMA_ORDEM: &str = "e-mesma-ordem";
const TIRA_TUDO: &str = "e-tira-tudo";

/// Uma pilha: cada peça com as peças em que ela se apoia (vazio: está no chão).
type Pilha = BTreeMap<String, BTreeSet<String>>;
/// A pilha escrita como a aula a conta: (peça, peças em que se apoia).
type Apoios = [(&'static str, &'static [&'static str])];

fn pilha(apoios: &Apoios) -> Pilha {
    apoios
        .iter()
        .map(|(peca, em)| {
            (
                (*peca).to_string(),
                em.iter().map(|e| (*e).to_string()).collect(),
            )
        })
        .collect()
}

/// As peças que se apoiam direto em alguma de `alvo`.
fn apoiadas_em(p: &Pilha, alvo: &BTreeSet<String>) -> BTreeSet<String> {
    p.iter()
        .filter(|(_, em)| em.iter().any(|a| alvo.contains(a)))
        .map(|(peca, _)| peca.clone())
        .collect()
}

/// Tudo o que está em cima de `x`, direta ou indiretamente: o ponto fixo de "quem se apoia em x ou em alguém do
/// conjunto" (o método 1 da aula).
fn acima(p: &Pilha, x: &str) -> BTreeSet<String> {
    let mut conjunto = BTreeSet::new();
    loop {
        let mut alvo = conjunto.clone();
        alvo.insert(x.to_string());
        let novo = apoiadas_em(p, &alvo);
        if novo == conjunto {
            return conjunto;
        }
        conjunto = novo;
    }
}

/// O que está em cima de `x` por níveis: primeiro quem se apoia direto em `x`; depois quem se apoia em alguém do nível
/// anterior e ainda não foi contado.
fn niveis(p: &Pilha, x: &str) -> Vec<BTreeSet<String>> {
    let mut vistas = BTreeSet::from([x.to_string()]);
    let mut atual = vistas.clone();
    let mut todos = Vec::new();
    loop {
        let proximo: BTreeSet<String> = apoiadas_em(p, &atual)
            .difference(&vistas)
            .cloned()
            .collect();
        if proximo.is_empty() {
            return todos;
        }
        vistas.extend(proximo.iter().cloned());
        todos.push(proximo.clone());
        atual = proximo;
    }
}

/// O tamanho de cada nível de `niveis`.
fn tamanhos(p: &Pilha, x: &str) -> Vec<usize> {
    niveis(p, x).iter().map(BTreeSet::len).collect()
}

/// O que sai antes de `x`, camada por camada: a cada rodada saem as peças que não têm mais nada em cima (o método 2).
fn camadas_de_retirada(p: &Pilha, x: &str) -> Vec<BTreeSet<String>> {
    let mut restam = acima(p, x);
    let mut camadas = Vec::new();
    while !restam.is_empty() {
        let livres: BTreeSet<String> = restam
            .iter()
            .filter(|q| !restam.iter().any(|o| p[o].contains(*q)))
            .cloned()
            .collect();
        assert!(!livres.is_empty(), "a pilha tem uma volta");
        restam = restam.difference(&livres).cloned().collect();
        camadas.push(livres);
    }
    camadas
}

/// As peças em que ninguém se apoia: as que dá para tirar já.
fn livres(p: &Pilha) -> BTreeSet<String> {
    p.keys()
        .filter(|q| !p.values().any(|em| em.contains(*q)))
        .cloned()
        .collect()
}

/// Quantas peças se apoiam direto em `x`.
fn diretas(p: &Pilha, x: &str) -> i64 {
    p.values().filter(|em| em.contains(x)).count() as i64
}

/// O menor número de peças a tirar antes de pegar `x`, por força bruta: percorre todos os subconjuntos `S` das outras
/// peças, fica com os que podem ser tirados (quem se apoia em alguém de `S` também está em `S`) e deixam `x` sem nada
/// em cima, e escolhe o menor.
fn minimo(p: &Pilha, x: &str) -> usize {
    let outras: Vec<&String> = p.keys().filter(|k| k.as_str() != x).collect();
    assert!(outras.len() <= 20, "subconjuntos demais");
    let indice = |nome: &str| outras.iter().position(|o| o.as_str() == nome);
    // Para cada outra peça: as outras em que ela se apoia (em bits) e se ela se apoia em `x`.
    let em_outras: Vec<u32> = outras
        .iter()
        .map(|q| {
            p[*q]
                .iter()
                .filter_map(|a| indice(a))
                .fold(0, |m, i| m | (1 << i))
        })
        .collect();
    let em_x: Vec<bool> = outras.iter().map(|q| p[*q].contains(x)).collect();
    (0..1_u32 << outras.len())
        .filter(|s| {
            (0..outras.len()).all(|i| {
                let sai = (s >> i) & 1 == 1;
                // Quem se apoia em alguém que sai tem de sair; quem fica não pode estar em cima de `x`.
                (sai || em_outras[i] & s == 0) && (sai || !em_x[i])
            })
        })
        .map(|s| s.count_ones() as usize)
        .min()
        .expect("tirar todas as outras sempre serve")
}

/// A pirâmide de `fileiras` fileiras: a de baixo tem `fileiras` copos; o copo (f, p) está apoiado em (f − 1, p) e
/// (f − 1, p + 1). Cada copo se chama "fileira,posição", contando de 0 a partir de baixo e da esquerda.
fn piramide(fileiras: usize) -> Pilha {
    let mut p = Pilha::new();
    for f in 0..fileiras {
        for q in 0..fileiras - f {
            let em: BTreeSet<String> = if f == 0 {
                BTreeSet::new()
            } else {
                [format!("{},{}", f - 1, q), format!("{},{}", f - 1, q + 1)].into()
            };
            p.insert(format!("{f},{q}"), em);
        }
    }
    p
}

/// A pilha de `n` pratos: o prato `k` foi o k-ésimo posto e está apoiado no prato `k − 1`.
fn pratos(n: usize) -> Pilha {
    (1..=n)
        .map(|k| {
            let em = if k == 1 {
                BTreeSet::new()
            } else {
                BTreeSet::from([(k - 1).to_string()])
            };
            (k.to_string(), em)
        })
        .collect()
}

/// Desempilha uma pilha de `n` pratos, sempre tirando o que está livre, e devolve em que posição de saída (a partir de
/// 1) o prato posto em `k`-ésimo lugar sai.
fn desempilhar(n: usize, k: usize) -> usize {
    let mut p = pratos(n);
    let mut saidas = Vec::new();
    while !p.is_empty() {
        let livre = livres(&p).into_iter().next().expect("há um prato livre");
        p.remove(&livre);
        for em in p.values_mut() {
            em.remove(&livre);
        }
        saidas.push(livre);
    }
    saidas
        .iter()
        .position(|prato| *prato == k.to_string())
        .expect("o prato k está na pilha")
        + 1
}

/// As ordens em que os `itens` podem ter sido colados: cada `(x, y)` de `cobre` diz que x cobre y, então y foi colado
/// antes de x.
fn ordens<'a>(itens: &[&'a str], cobre: &[(&str, &str)]) -> Vec<Vec<&'a str>> {
    permutacoes(itens)
        .into_iter()
        .filter(|ordem| {
            let lugar = |nome: &str| ordem.iter().position(|o| *o == nome).expect("item");
            cobre.iter().all(|(x, y)| lugar(y) < lugar(x))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------
// Os problemas da aula
// ---------------------------------------------------------------------------------------------------------------

/// A âncora: 8 caixas num armário.
const ARMARIO: [(&str, &[&str]); 8] = [
    ("botões", &[]),
    ("tesouras", &[]),
    ("linhas", &["botões"]),
    ("agulhas", &["botões"]),
    ("tecidos", &["linhas", "agulhas"]),
    ("fitas", &["agulhas"]),
    ("lãs", &["fitas"]),
    ("colas", &["tesouras"]),
];
/// A exploração: 10 caixotes numa feira.
const FEIRA: [(&str, &[&str]); 10] = [
    ("maçã", &[]),
    ("banana", &[]),
    ("coco", &[]),
    ("pera", &["maçã"]),
    ("uva", &["maçã", "banana"]),
    ("kiwi", &["banana", "coco"]),
    ("manga", &["pera", "uva"]),
    ("figo", &["uva", "kiwi"]),
    ("limão", &["manga", "figo"]),
    ("caju", &["kiwi"]),
];
/// `v-tres-caixas`: 6 caixas coloridas.
const CORES: [(&str, &[&str]); 6] = [
    ("azul", &[]),
    ("branca", &[]),
    ("vermelha", &["azul"]),
    ("verde", &["azul", "branca"]),
    ("preta", &["vermelha", "verde"]),
    ("roxa", &["branca"]),
];
/// `s-reguas` e `s-livres`: 7 caixas numa papelaria.
const LOJA: [(&str, &[&str]); 7] = [
    ("lápis", &[]),
    ("réguas", &[]),
    ("borrachas", &["lápis"]),
    ("gizes", &["lápis", "réguas"]),
    ("clipes", &["réguas"]),
    ("pincéis", &["borrachas", "gizes"]),
    ("grampos", &["pincéis"]),
];
/// `p-galpao`: 10 caixas num galpão, 3 no chão; 3 se apoiam direto na de tintas e a de sacos não está em cima dela.
const GALPAO: [(&str, &[&str]); 10] = [
    ("ferramentas", &[]),
    ("tintas", &[]),
    ("pregos", &[]),
    ("lonas", &["ferramentas", "tintas"]),
    ("cordas", &["tintas"]),
    ("telhas", &["tintas", "pregos"]),
    ("sacos", &["ferramentas"]),
    ("baldes", &["lonas", "cordas"]),
    ("vassouras", &["cordas", "telhas"]),
    ("escadas", &["baldes", "vassouras"]),
];
/// A pilha da Canguru E 2022, questão 4, só para a conferência de originalidade (nunca aparece na aula): 4 caixas no
/// chão, e a de TREM sustenta 2 direto.
const CANGURU_2022_Q4: [(&str, &[&str]); 10] = [
    ("meias", &[]),
    ("trem", &[]),
    ("cds", &[]),
    ("livros", &[]),
    ("roupas", &["meias", "trem"]),
    ("sapatos", &["trem", "cds"]),
    ("puzzles", &["livros"]),
    ("canetas", &["roupas"]),
    ("cadernos", &["roupas", "sapatos"]),
    ("jogos", &["sapatos", "puzzles"]),
];
/// Os apoios da feira, como o enunciado de cada pergunta sobre ela os conta.
const FEIRA_NO_ENUNCIADO: [&str; 8] = [
    "os caixotes de maçã, banana e coco estão no chão",
    "O de pera está apoiado no de maçã",
    "o de uva, nos de maçã e banana",
    "o de kiwi, nos de banana e coco",
    "o de manga, nos de pera e uva",
    "o de figo, nos de uva e kiwi",
    "o de limão, nos de manga e figo",
    "o de caju, no de kiwi",
];

/// Os três erros de contagem de uma pilha (`e-so-de-cima`, `e-conta-a-propria`, `e-tira-tudo`), cada um pela regra que
/// o produz, para a peça `x`.
fn erros_de_contagem(p: &Pilha, x: &str) -> Erros {
    vec![
        (SO_DE_CIMA, diretas(p, x)),
        (CONTA_PROPRIA, minimo(p, x) as i64 + 1),
        (TIRA_TUDO, p.len() as i64 - 1),
    ]
}

/// Um problema de "qual foi o k-ésimo colado": os itens, quem cobre quem, a posição pedida (a partir de 1) e as
/// alternativas (texto, o que ela diz, erro). O que a alternativa diz é o adesivo, ou `None` para "Não dá para saber".
struct Colagem {
    itens: &'static [&'static str],
    cobre: &'static [(&'static str, &'static str)],
    posicao: usize,
    alternativas: [(&'static str, Option<&'static str>, Option<&'static str>); 5],
}

/// `ex-segundo-adesivo`.
const ADESIVOS: Colagem = Colagem {
    itens: &["estrela", "lua", "nuvem", "sol", "raio"],
    cobre: &[
        ("lua", "estrela"),
        ("nuvem", "estrela"),
        ("nuvem", "lua"),
        ("sol", "lua"),
        ("sol", "nuvem"),
        ("raio", "sol"),
    ],
    posicao: 2,
    alternativas: [
        ("A lua", Some("lua"), None),
        ("O sol", Some("sol"), Some(MESMA_ORDEM)),
        ("A estrela", Some("estrela"), None),
        ("A nuvem", Some("nuvem"), None),
        ("Não dá para saber", None, None),
    ],
};
/// `s-segundo`.
const ADESIVOS_SAIDA: Colagem = Colagem {
    itens: &["barco", "peixe", "âncora", "gaivota"],
    cobre: &[
        ("peixe", "barco"),
        ("âncora", "barco"),
        ("âncora", "peixe"),
        ("gaivota", "peixe"),
        ("gaivota", "âncora"),
    ],
    posicao: 2,
    alternativas: [
        ("O peixe", Some("peixe"), None),
        ("A âncora", Some("âncora"), Some(MESMA_ORDEM)),
        ("O barco", Some("barco"), None),
        ("A gaivota", Some("gaivota"), None),
        ("Não dá para saber", None, None),
    ],
};
/// `p-cartoes`.
const CARTOES: Colagem = Colagem {
    itens: &["rosa", "vinho", "cinza", "branco", "lilás", "bege"],
    cobre: &[
        ("rosa", "cinza"),
        ("vinho", "bege"),
        ("cinza", "branco"),
        ("lilás", "rosa"),
        ("lilás", "branco"),
        ("bege", "lilás"),
        ("bege", "cinza"),
    ],
    posicao: 4,
    alternativas: [
        ("O lilás", Some("lilás"), None),
        ("O rosa", Some("rosa"), Some(MESMA_ORDEM)),
        ("O bege", Some("bege"), None),
        ("O cinza", Some("cinza"), None),
        ("Não dá para saber", None, None),
    ],
};

/// A ordem única de colagem, ou o pânico se houver mais de uma (ou nenhuma).
fn ordem_unica(c: &Colagem) -> Vec<&'static str> {
    so_um(ordens(c.itens, c.cobre))
}

/// O que `v-ciclo` pode dizer: um cartão foi o primeiro, qualquer um dos três pode ter sido, ou nenhum.
enum Dito {
    Cartao(&'static str),
    Qualquer,
    Nenhum,
}
const CICLO_ITENS: [&str; 3] = ["azul", "verde", "roxo"];
const CICLO_COBRE: [(&str, &str); 3] = [("azul", "verde"), ("verde", "roxo"), ("roxo", "azul")];
/// `v-ciclo`, na ordem do JSON: (texto, o que diz, erro).
const CICLO: [(&str, Dito, Option<&str>); 5] = [
    ("O azul", Dito::Cartao("azul"), None),
    ("O verde", Dito::Cartao("verde"), None),
    ("O roxo", Dito::Cartao("roxo"), None),
    ("Nenhum: as coberturas dão uma volta", Dito::Nenhum, None),
    ("Qualquer um dos três", Dito::Qualquer, None),
];

/// `v-regra`: a posição de saída em função de P e K.
type ContaPK = fn(i64, i64) -> i64;
/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, ContaPK, Option<&str>); 5] = [
    ("K", |_, k| k, Some(MESMA_ORDEM)),
    ("P − K", |p, k| p - k, None),
    ("P − K + 1", |p, k| p - k + 1, None),
    ("P + K", |p, k| p + k, None),
    ("P − K − 1", |p, k| p - k - 1, None),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// Qual foi o k-ésimo colado: a ordem de colagem é única.
    Colagem(&'static Colagem),
    /// `v-ciclo`: as coberturas dão uma volta e nenhuma ordem existe.
    Ciclo,
    /// `v-regra`: a posição de saída de um prato.
    Regra,
}
use Especifico::{Ciclo, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let armario = pilha(&ARMARIO);
    let feira = pilha(&FEIRA);
    let cores = pilha(&CORES);
    let loja = pilha(&LOJA);
    let galpao = pilha(&GALPAO);
    let latas = piramide(3);
    let copos = piramide(6);
    let tres_pecas = ["lua", "estrela", "nuvem"];
    let por_ultimo = ordens(&tres_pecas, &[("nuvem", "estrela")]).len() as i64;
    let raio_em_terceiro = ordens(&["lua", "estrela"], &[]).len() as i64;
    vec![
        // Revisão: as peças da exposição.
        (
            "r-8-menos-1",
            vec!["8 − 1"],
            Conta {
                valor: armario.len() as i64 - 1,
                metodo: 8 - 1,
            },
        ),
        (
            "r-1-mais-2",
            vec!["1 + 2"],
            Conta {
                // Ficam no lugar a de botões e as 2 que não estão em cima dela.
                valor: (armario.len() - minimo(&armario, "botões")) as i64,
                metodo: 1 + 2,
            },
        ),
        (
            "r-4-menos-3-mais-1",
            vec!["4 − 3 + 1"],
            Conta {
                valor: desempilhar(4, 3) as i64,
                metodo: 4 - 3 + 1,
            },
        ),
        // Exploração: a feira.
        (
            "ex-banana",
            [&FEIRA_NO_ENUNCIADO[..], &["de banana"]].concat(),
            Num {
                valor: minimo(&feira, "banana") as i64,
                metodo: acima(&feira, "banana").len() as i64,
                erros: erros_de_contagem(&feira, "banana"),
            },
        ),
        (
            "ex-livres",
            [&FEIRA_NO_ENUNCIADO[..], &["sem mexer em nenhum outro"]].concat(),
            Num {
                // Sai já a peça que não precisa de nenhuma outra tirada antes.
                valor: feira.keys().filter(|x| minimo(&feira, x) == 0).count() as i64,
                metodo: livres(&feira).len() as i64,
                erros: vec![],
            },
        ),
        (
            "ex-ficam-coco",
            [
                &FEIRA_NO_ENUNCIADO[..],
                &["de coco", "sem contar o de coco"],
            ]
            .concat(),
            Num {
                valor: feira.len() as i64 - 1 - minimo(&feira, "coco") as i64,
                metodo: feira.len() as i64 - 1 - acima(&feira, "coco").len() as i64,
                // Conta o de coco entre os que ficam.
                erros: vec![(
                    CONTA_PROPRIA,
                    feira.len() as i64 - minimo(&feira, "coco") as i64,
                )],
            },
        ),
        (
            "ex-segundo-adesivo",
            vec![
                "a lua cobre a estrela",
                "a nuvem cobre a estrela e a lua",
                "o sol cobre a lua e a nuvem",
                "o raio cobre o sol",
                "segundo adesivo colado",
            ],
            Proprio(Especifico::Colagem(&ADESIVOS)),
        ),
        // Variação.
        (
            "v-tres-caixas",
            vec![
                "A caixa azul e a branca estão no chão",
                "A vermelha está apoiada na azul",
                "a verde, na azul e na branca",
                "a preta, na vermelha e na verde",
                "a roxa, na branca",
                "antes de abrir a azul",
            ],
            Num {
                valor: minimo(&cores, "azul") as i64,
                metodo: acima(&cores, "azul").len() as i64,
                erros: erros_de_contagem(&cores, "azul"),
            },
        ),
        (
            "v-ordens",
            vec![
                "Quatro adesivos",
                "O raio cobre a lua e a estrela",
                "a nuvem cobre a estrela",
            ],
            Num {
                valor: ordens(
                    &["raio", "lua", "estrela", "nuvem"],
                    &[("raio", "lua"), ("raio", "estrela"), ("nuvem", "estrela")],
                )
                .len() as i64,
                // O raio por último (as outras três com a estrela antes da nuvem) ou em terceiro (a nuvem, última).
                metodo: por_ultimo + raio_em_terceiro,
                erros: vec![],
            },
        ),
        (
            "v-ciclo",
            vec![
                "o azul cobre o verde",
                "o verde cobre o roxo",
                "o roxo cobre o azul",
            ],
            Proprio(Ciclo),
        ),
        (
            "v-pratos",
            vec!["7 pratos", "um sobre o outro"],
            Num {
                valor: minimo(&pratos(7), "1") as i64,
                metodo: 7 - 1,
                erros: erros_de_contagem(&pratos(7), "1")
                    .into_iter()
                    .filter(|(e, _)| *e != TIRA_TUDO)
                    .collect(),
            },
        ),
        (
            "v-nono-prato",
            vec!["9 pratos", "terceiro a ser posto"],
            Num {
                valor: desempilhar(9, 3) as i64,
                metodo: 9 - 3 + 1,
                // Lê a ordem de pôr como se fosse a de sair: o terceiro posto, o terceiro a sair.
                erros: vec![(MESMA_ORDEM, 3)],
            },
        ),
        ("v-regra", vec!["P pratos", "posição K"], Proprio(Regra)),
        // Síntese.
        (
            "sv-latas",
            vec![
                "Seis latas",
                "3 embaixo, 2 no meio e 1 em cima",
                "do meio da fileira de baixo",
            ],
            Num {
                valor: minimo(&latas, "0,1") as i64,
                metodo: acima(&latas, "0,1").len() as i64,
                erros: erros_de_contagem(&latas, "0,1"),
            },
        ),
        // Saída.
        (
            "s-reguas",
            vec![
                "as caixas de lápis e de réguas estão no chão",
                "a de borrachas está apoiada na de lápis",
                "a de gizes, nas de lápis e de réguas",
                "a de clipes, na de réguas",
                "a de pincéis, nas de borrachas e de gizes",
                "a de grampos, na de pincéis",
                "antes de abrir a de réguas",
            ],
            Num {
                valor: minimo(&loja, "réguas") as i64,
                metodo: acima(&loja, "réguas").len() as i64,
                erros: erros_de_contagem(&loja, "réguas"),
            },
        ),
        (
            "s-livres",
            vec![
                "as caixas de lápis e de réguas estão no chão",
                "a de grampos, na de pincéis",
                "sem mexer em nenhuma outra",
            ],
            Num {
                valor: loja.keys().filter(|x| minimo(&loja, x) == 0).count() as i64,
                metodo: livres(&loja).len() as i64,
                erros: vec![],
            },
        ),
        (
            "s-segundo",
            vec![
                "o peixe cobre o barco",
                "a âncora cobre o barco e o peixe",
                "a gaivota cobre o peixe e a âncora",
                "segundo colado",
            ],
            Proprio(Especifico::Colagem(&ADESIVOS_SAIDA)),
        ),
        // Prática.
        (
            "p-copos",
            vec![
                "21 copos",
                "6 fileiras",
                "6 embaixo, depois 5, 4, 3, 2 e 1",
                "segundo da fileira de baixo, contando da esquerda",
            ],
            Num {
                valor: minimo(&copos, "0,1") as i64,
                metodo: acima(&copos, "0,1").len() as i64,
                erros: erros_de_contagem(&copos, "0,1"),
            },
        ),
        (
            "p-galpao",
            vec![
                "ferramentas, de tintas e de pregos estão no chão",
                "A de lonas está apoiada nas de ferramentas e de tintas",
                "a de cordas, na de tintas",
                "a de telhas, nas de tintas e de pregos",
                "a de sacos, na de ferramentas",
                "a de baldes, nas de lonas e de cordas",
                "a de vassouras, nas de cordas e de telhas",
                "a de escadas, nas de baldes e de vassouras",
                "antes de abrir a de tintas",
            ],
            Num {
                valor: minimo(&galpao, "tintas") as i64,
                metodo: acima(&galpao, "tintas").len() as i64,
                erros: erros_de_contagem(&galpao, "tintas"),
            },
        ),
        (
            "p-cartoes",
            vec![
                "Seis cartões",
                "O rosa cobre o cinza",
                "o vinho cobre o bege",
                "o cinza cobre o branco",
                "o lilás cobre o rosa e o branco",
                "o bege cobre o lilás e o cinza",
                "quarto cartão colado",
            ],
            Proprio(Especifico::Colagem(&CARTOES)),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Especifico::Colagem(c) => erros_da_tabela(&c.alternativas),
        Ciclo => erros_da_tabela(&CICLO),
        Regra => erros_da_tabela(&REGRA),
    }
}

/// `p` é uma pergunta de "qual foi o k-ésimo colado": a ordem é única, a correta é o k-ésimo dela, "Não dá para saber"
/// é errada e o erro `e-mesma-ordem` é o k-ésimo de cima para baixo.
fn confere_colagem(p: &Pergunta, c: &Colagem) {
    let todas = ordens(c.itens, c.cobre);
    let unica = ordem_unica(c);
    let colado = unica[c.posicao - 1];
    confere_formulas(p, &c.alternativas, |dito| match dito {
        Some(nome) => todas.iter().all(|o| o[c.posicao - 1] == *nome),
        None => todas.len() != 1,
    });
    // Quem lê a ordem de trás para frente responde o k-ésimo de cima para baixo.
    let de_cima = unica[unica.len() - c.posicao];
    assert_ne!(colado, de_cima);
    for (_, dito, erro) in &c.alternativas {
        if *erro == Some(MESMA_ORDEM) {
            assert_eq!(*dito, Some(de_cima), "{}: e-mesma-ordem", p.id);
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    confere_gabaritos(aula, &casos(), |p, _, caso| match caso {
        Especifico::Colagem(c) => confere_colagem(p, c),
        Ciclo => {
            // Nenhuma ordem serve: ninguém pode ter sido o primeiro.
            let todas = ordens(&CICLO_ITENS, &CICLO_COBRE);
            assert!(todas.is_empty());
            confere_gabarito(p, None);
            confere_formulas(p, &CICLO, |dito| match dito {
                Dito::Cartao(c) => !todas.is_empty() && todas.iter().all(|o| o[0] == *c),
                Dito::Qualquer => {
                    !todas.is_empty()
                        && CICLO_ITENS.iter().all(|c| todas.iter().any(|o| o[0] == *c))
                }
                Dito::Nenhum => todas.is_empty(),
            });
        }
        Regra => {
            // Só a correta acerta em toda pilha de até 8 pratos e todo prato dela.
            confere_formulas(p, &REGRA, |conta| {
                (1..=8_i64).all(|n| {
                    (1..=n).all(|k| conta(n, k) == desempilhar(n as usize, k as usize) as i64)
                })
            });
        }
    });
    explicacoes_das_contas(aula);
}

/// As explicações das contas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let feira = pilha(&FEIRA);
    let loja = pilha(&LOJA);
    let galpao = pilha(&GALPAO);
    let ex = |id: &str, trecho: String| confere_explicacao(aula, id, trecho);
    let soma = |p: &Pilha, x: &str| {
        let t = tamanhos(p, x);
        format!("{} = {}", unidos(&t, " + "), t.iter().sum::<usize>())
    };
    ex("r-8-menos-1", format!("tirando 1 de 8, sobram {}", 8 - 1));
    ex("r-1-mais-2", format!("1 + 2 = {}", 1 + 2));
    ex(
        "r-4-menos-3-mais-1",
        format!("4 − 3 = {} e {} + 1 = {}", 4 - 3, 4 - 3, 4 - 3 + 1),
    );
    ex("ex-banana", soma(&feira, "banana"));
    assert_eq!(livres(&feira), ["limão", "caju"].map(String::from).into());
    ex(
        "ex-livres",
        "só o de limão e o de caju não têm nada em cima".to_string(),
    );
    ex(
        "ex-ficam-coco",
        format!(
            "dos {} caixotes {} − 1 − {} = {} ficam",
            feira.len(),
            feira.len(),
            acima(&feira, "coco").len(),
            feira.len() - 1 - minimo(&feira, "coco")
        ),
    );
    ex("v-tres-caixas", soma(&pilha(&CORES), "azul"));
    let (por_ultimo, em_terceiro) = (
        ordens(&["lua", "estrela", "nuvem"], &[("nuvem", "estrela")]).len(),
        ordens(&["lua", "estrela"], &[]).len(),
    );
    ex(
        "v-ordens",
        format!(
            "há {por_ultimo} ordens; com o raio em terceiro, a nuvem é a última e há {em_terceiro} ordens; {por_ultimo} + {em_terceiro} = {}",
            por_ultimo + em_terceiro
        ),
    );
    ex(
        "v-pratos",
        format!("os {} pratos de cima saem", minimo(&pratos(7), "1")),
    );
    ex("v-nono-prato", format!("9 − 3 + 1 = {}", desempilhar(9, 3)));
    ex("sv-latas", soma(&piramide(3), "0,1"));
    ex("s-reguas", soma(&loja, "réguas"));
    assert_eq!(
        livres(&loja),
        ["clipes", "grampos"].map(String::from).into()
    );
    ex(
        "s-livres",
        "só a de clipes e a de grampos não têm nada em cima".to_string(),
    );
    ex("p-copos", soma(&piramide(6), "0,1"));
    ex("p-galpao", soma(&galpao, "tintas"));
    // As explicações de colagem citam o primeiro colado, que a busca achou.
    ex(
        "ex-segundo-adesivo",
        format!("a {} foi colada primeiro", ordem_unica(&ADESIVOS)[0]),
    );
    ex(
        "s-segundo",
        format!("o {} foi colado primeiro", ordem_unica(&ADESIVOS_SAIDA)[0]),
    );
    let cartoes = ordem_unica(&CARTOES);
    ex(
        "p-cartoes",
        format!(
            "{} e {}, e o quarto colado foi o {}",
            cartoes[..cartoes.len() - 1].join(", "),
            cartoes[cartoes.len() - 1],
            cartoes[3]
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 26);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: o armário de 8 caixas; abrir a de botões.
    let arm = pilha(&ARMARIO);
    let x = "botões";
    let n = arm.len();
    let total = minimo(&arm, x);
    let nomes = |lista: &[&str]| {
        lista
            .iter()
            .map(|s| (*s).to_string())
            .collect::<BTreeSet<_>>()
    };
    // Método 1: subir pelos apoios, nível a nível.
    let niv = niveis(&arm, x);
    assert_eq!(niv[0], nomes(&["linhas", "agulhas"]));
    assert_eq!(niv[1], nomes(&["tecidos", "fitas"]));
    assert_eq!(niv[2], nomes(&["lãs"]));
    let tam = tamanhos(&arm, x);
    assert_eq!(tam.iter().sum::<usize>(), total);
    assert_eq!(acima(&arm, x).len(), total);
    // Método 2: camada por camada.
    let camadas = camadas_de_retirada(&arm, x);
    assert_eq!(camadas[0], nomes(&["tecidos", "lãs"]));
    assert_eq!(camadas[1], nomes(&["linhas", "fitas"]));
    assert_eq!(camadas[2], nomes(&["agulhas"]));
    assert_eq!(camadas.iter().map(BTreeSet::len).sum::<usize>(), total);
    // Método 3: pelo que fica (a de botões e as que não estão em cima dela).
    let fora: BTreeSet<String> = arm
        .keys()
        .filter(|k| k.as_str() != x && !acima(&arm, x).contains(*k))
        .cloned()
        .collect();
    assert_eq!(fora, nomes(&["tesouras", "colas"]));
    let ficam = 1 + fora.len();
    assert_eq!(ficam, n - total);
    // O cuidado: a de tecidos se apoia nas duas que encostam na de botões.
    assert!(arm["tecidos"].is_superset(&nomes(&["linhas", "agulhas"])));
    assert!(tam[0] < total);
    // O outro extremo: as que dá para tirar já.
    let livres_ja = livres(&arm);
    assert_eq!(livres_ja, nomes(&["tecidos", "lãs", "colas"]));
    // O segundo exemplo: 4 cartões colados.
    let cobre_cartoes = [
        ("verde", "azul"),
        ("verde", "amarelo"),
        ("amarelo", "azul"),
        ("vermelho", "verde"),
    ];
    let unica = so_um(ordens(
        &["azul", "amarelo", "verde", "vermelho"],
        &cobre_cartoes,
    ));
    assert_eq!(unica, ["azul", "amarelo", "verde", "vermelho"]);
    let k = unica.iter().position(|c| *c == "verde").expect("verde") + 1;
    let de_cima = desempilhar(unica.len(), k);
    assert_eq!(de_cima, unica.len() - k + 1);
    // A feira: 10 caixotes, 3 no chão.
    let feira = pilha(&FEIRA);
    assert_eq!(feira.iter().filter(|(_, em)| em.is_empty()).count(), 3);

    confere_falas(
        &falas,
        &[
            format!("se apoiam a de linhas e a de agulhas: {} caixas", tam[0]),
            format!("a de tecidos e a de fitas: mais {}", tam[1]),
            format!("a de lãs: mais {}", tam[2]),
            format!("Então saem {} = {total} caixas", unidos(&tam, " + ")),
            "livres do caminho: tecidos e lãs".to_string(),
            "Depois saem linhas e fitas. Por fim sai a de agulhas".to_string(),
            format!("foram {total} caixas"),
            format!("Das {n} caixas, {n} − 1 = {} não são a de botões", n - 1),
            format!(
                "Dessas {}, a de tesouras e a de colas não estão em cima dela. Com a de botões, ficam 1 + {} = {ficam}",
                n - 1,
                fora.len()
            ),
            format!(
                "Se {ficam} caixas ficam no lugar, as outras saem: {n} − {ficam} = {total} caixas"
            ),
            format!("tirar só as {} que encostam na de botões não basta", tam[0]),
            format!("tecidos, lãs e colas, {} caixas", livres_ja.len()),
            format!(
                "é o segundo de cima para baixo: {} − {k} + 1 = {de_cima}",
                unica.len()
            ),
            format!("Ela tem {} caixotes", feira.len()),
            "Os de maçã, banana e coco estão no chão".to_string(),
        ],
    );
    // A revisão guarda as peças: 8 − 1, 1 + 2 e 4 − 3 + 1.
    confere_pecas_da_revisao(aula, "Essas contas aparecem já, já, num armário de caixas");

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{n} caixas: abrir a de botões"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{total} caixas antes"));
    confere_quadro(aula, "q-livres", "livres já: tecidos, lãs, colas");
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "azul, amarelo, verde, vermelho: {} − {k} + 1 = {de_cima}",
            unica.len()
        ),
    );
    confere_quadro(
        aula,
        "q-subir",
        &format!(
            "linhas, agulhas; tecidos, fitas; lãs: {} = {total}",
            unidos(&tam, " + ")
        ),
    );
    confere_quadro(
        aula,
        "q-camadas",
        "tecidos e lãs → linhas e fitas → agulhas",
    );
    confere_quadro(
        aula,
        "q-ficam",
        &format!(
            "{n} − 1 = {}; ficam 1 + {} = {ficam}; {n} − {ficam} = {total}",
            n - 1,
            fora.len()
        ),
    );
    confere_quadro(aula, "q-cuidado", "não só as que encostam");
    assert!(ordens(&CICLO_ITENS, &CICLO_COBRE).is_empty());
    confere_quadro(aula, "q-var-ciclo", "coberturas em volta: nenhuma ordem");
    confere_quadro(
        aula,
        "q-var-pratos",
        &format!("9 pratos: o 3º posto é o {}º a sair", desempilhar(9, 3)),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "para pegar: tudo o que está em cima, subindo pelos apoios",
    );
    confere_quadro(aula, "q-sint-2", "a ordem de pôr é a inversa da de tirar");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-tres-caixas",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-ordens",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-ciclo",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-pratos",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-nono-prato",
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
            ("p-copos", "ref-obmep-2023-n1-q1"),
            ("p-galpao", "ref-canguru-2022-e-q4"),
            ("p-cartoes", "ref-obmep-2023-n1-q4"),
        ],
        4,
    );
    // Os tamanhos citados no enunciado de p-copos: 21 copos em 6 fileiras.
    assert_eq!(piramide(6).len(), 21);
    assert_eq!(piramide(3).len(), 6);
}

#[test]
fn questoes_reais() {
    // Só para conferir a estrutura citada nas observações (nada disso aparece na aula).
    // OBMEP 2023 Q1: pirâmide de latas de 5 fileiras; para pegar a quarta lata de baixo, saem 7.
    assert_eq!(minimo(&piramide(5), "0,3"), 7);
    // OBMEP 2023 Q4 (lido da figura): B cobre C e D, A cobre B, E cobre A e D. Há duas ordens (C e D trocam entre si) e
    // em ambas o terceiro cartão colado é o B, a alternativa (B) da prova.
    let da_prova = ordens(
        &["A", "B", "C", "D", "E"],
        &[("B", "C"), ("B", "D"), ("A", "B"), ("E", "A"), ("E", "D")],
    );
    assert_eq!(da_prova.len(), 2);
    assert!(da_prova.iter().all(|o| o[2] == "B"));
    // A prática tem seis cartões, ordem única e pede o quarto: nem a quantidade nem o pedido são os da prova.
    assert_eq!(ordem_unica(&CARTOES).len(), 6);
    assert_ne!(CARTOES.itens.len(), da_prova[0].len());
    assert_ne!(CARTOES.posicao, 3);
    // Canguru E 2022 Q4: para abrir a caixa de TREM, saem 5 caixas (roupas, sapatos, canetas, cadernos e jogos).
    let oficial = pilha(&CANGURU_2022_Q4);
    assert_eq!(minimo(&oficial, "trem"), 5);
    assert_eq!(acima(&oficial, "trem").len(), 5);
    // O galpão da aula não copia a disposição: outro número de caixas no chão, outros níveis e outra resposta.
    let galpao = pilha(&GALPAO);
    let no_chao = |p: &Pilha| p.values().filter(|em| em.is_empty()).count();
    assert_ne!(no_chao(&galpao), no_chao(&oficial));
    assert_ne!(tamanhos(&galpao, "tintas"), tamanhos(&oficial, "trem"));
    assert_ne!(minimo(&galpao, "tintas"), minimo(&oficial, "trem"));
    assert_ne!(
        diretas(&galpao, "tintas"),
        diretas(&oficial, "trem"),
        "a pergunta do galpão pede uma caixa com outro número de apoiadas diretas"
    );
}

#[test]
fn feira_do_enunciado_e_a_dos_dados() {
    // Os apoios que as perguntas da feira repetem são os de `FEIRA`: cada caixote aparece com os seus apoios.
    let aula = FEIRA_NO_ENUNCIADO;
    let no_chao: Vec<&str> = FEIRA
        .iter()
        .filter(|(_, em)| em.is_empty())
        .map(|(c, _)| *c)
        .collect();
    assert!(no_chao.iter().all(|c| aula[0].contains(c)));
    for (caixote, em) in FEIRA.iter().filter(|(_, em)| !em.is_empty()) {
        let frase = aula
            .iter()
            .find(|f| {
                f.to_lowercase().starts_with(&format!("o de {caixote},"))
                    || f.to_lowercase().starts_with(&format!("o de {caixote} "))
            })
            .unwrap_or_else(|| panic!("falta a frase de {caixote}"));
        for apoio in *em {
            assert!(frase.contains(apoio), "{caixote} em {apoio}");
        }
        // Nenhum apoio a mais: os nomes dos outros caixotes não aparecem depois do "nos de"/"no de".
        let citados = FEIRA
            .iter()
            .filter(|(c, _)| *c != *caixote && frase.contains(c))
            .count();
        assert_eq!(citados, em.len(), "{caixote}");
    }
}
