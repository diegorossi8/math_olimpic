//! `aulas/tabelas-e-ordens.json`: cruzar pistas. Os puzzles de distribuição (pessoas e opções) e de ordem são
//! **enumerados por inteiro** (todas as permutações) com as pistas como dados; o gabarito é o que sobra, e cada pergunta
//! confere que a solução é única quando o texto diz que é. O segundo caminho é o método da aula: marcar os não, achar a
//! linha ou a coluna com uma casa livre e testar um caso.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{Item, Pessoa, Resp, alternativa_de, com, com_artigo, de, estatico, serve_resp};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "tabelas-e-ordens";

// ---------------------------------------------------------------------------------------------------------------
// Distribuir opções entre pessoas
// ---------------------------------------------------------------------------------------------------------------

/// Cada pessoa fica com uma opção diferente. As pistas são "a pessoa não pode ter estas opções" (`nao`) e "a opção só
/// pode ser de uma destas pessoas" (`so_de`).
#[derive(Clone)]
struct Tabela {
    pessoas: Vec<Pessoa>,
    opcoes: Vec<&'static str>,
    nao: Vec<(usize, Vec<usize>)>,
    so_de: Vec<(usize, Vec<usize>)>,
}

impl Tabela {
    fn novo(pessoas: &[Pessoa], opcoes: &[&'static str]) -> Self {
        Self {
            pessoas: pessoas.to_vec(),
            opcoes: opcoes.to_vec(),
            nao: vec![],
            so_de: vec![],
        }
    }

    fn nao(mut self, pessoa: usize, opcoes: &[usize]) -> Self {
        self.nao.push((pessoa, opcoes.to_vec()));
        self
    }

    fn so_de(mut self, opcao: usize, pessoas: &[usize]) -> Self {
        self.so_de.push((opcao, pessoas.to_vec()));
        self
    }

    /// A pista proíbe a opção `o` para a pessoa `p`.
    fn proibido(&self, p: usize, o: usize) -> bool {
        self.nao.iter().any(|(q, os)| *q == p && os.contains(&o))
    }

    /// `s[pessoa]` é a opção de cada pessoa: obedece a todas as pistas?
    fn serve(&self, s: &[usize]) -> bool {
        (0..s.len()).all(|p| !self.proibido(p, s[p]))
            && self
                .so_de
                .iter()
                .all(|(o, quem)| quem.contains(&Self::dono(s, *o)))
    }

    /// Todas as distribuições que obedecem às pistas.
    fn solucoes(&self) -> Vec<Vec<usize>> {
        let opcoes: Vec<usize> = (0..self.opcoes.len()).collect();
        permutacoes(&opcoes)
            .into_iter()
            .filter(|s| self.serve(s))
            .collect()
    }

    /// Quem tem a opção `o` na distribuição `s`.
    fn dono(s: &[usize], o: usize) -> usize {
        s.iter()
            .position(|x| *x == o)
            .expect("toda opção é de alguém")
    }

    /// As opções que as pistas "não" deixam livres para a pessoa `p` (antes de qualquer eliminação).
    fn livres(&self, p: usize) -> BTreeSet<usize> {
        (0..self.opcoes.len())
            .filter(|o| !self.proibido(p, *o))
            .collect()
    }

    /// Quem já tem uma só opção livre.
    fn decididos(&self) -> Vec<usize> {
        (0..self.pessoas.len())
            .filter(|p| self.livres(*p).len() == 1)
            .collect()
    }

    /// A mesma tabela sem a proibição de `opcoes` para a pessoa `p` (a parte da pista que o aluno esquece).
    fn sem_proibir(&self, p: usize, opcoes: &[usize]) -> Self {
        let mut t = self.clone();
        for (q, os) in &mut t.nao {
            if *q == p {
                os.retain(|o| !opcoes.contains(o));
            }
        }
        t
    }

    /// As distribuições que obedecem às pistas e dão a opção `o` à pessoa `p`.
    fn com(&self, p: usize, o: usize) -> Vec<Vec<usize>> {
        self.solucoes().into_iter().filter(|s| s[p] == o).collect()
    }

    /// Fixa `o` para `p`: quem já estava decidido (e `p`) fica com a opção, e os outros perdem essas opções. Devolve as
    /// opções que sobram para cada um.
    fn apos_fixar(&self, p: usize, o: usize) -> Vec<BTreeSet<usize>> {
        let n = self.pessoas.len();
        let mut livres: Vec<BTreeSet<usize>> = (0..n).map(|q| self.livres(q)).collect();
        livres[p] = BTreeSet::from([o]);
        let decididos: Vec<(usize, usize)> = (0..n)
            .filter(|q| livres[*q].len() == 1)
            .map(|q| (q, *livres[q].iter().next().expect("uma opção")))
            .collect();
        for (q, sobra) in livres.iter_mut().enumerate() {
            if decididos.iter().all(|(d, _)| *d != q) {
                for (_, op) in &decididos {
                    sobra.remove(op);
                }
            }
        }
        livres
    }

    /// Este erro: o aluno esquece a proibição (`p`, `o`) e então `p` poderia ficar com `o`.
    fn esquecendo_a_pista(&self, p: usize, o: usize) -> bool {
        self.proibido(p, o)
            && self.com(p, o).is_empty()
            && !self.sem_proibir(p, &[o]).com(p, o).is_empty()
    }
}

// Instrumentos (aula: âncora e variações).
const LIA: usize = 0;
const RUI: usize = 1;
const TEO: usize = 2;
const VERA: usize = 3;
const PIANO: usize = 0;
const VIOLAO: usize = 1;
const FLAUTA: usize = 2;
const BATERIA: usize = 3;

const PESSOAS_INSTRUMENTOS: [Pessoa; 4] = [("a", "Lia"), ("o", "Rui"), ("o", "Téo"), ("a", "Vera")];
const INSTRUMENTOS: [&str; 4] = ["piano", "violão", "flauta", "bateria"];

/// As pistas 1 e 2 da âncora.
fn pistas_1_e_2() -> Tabela {
    Tabela::novo(&PESSOAS_INSTRUMENTOS, &INSTRUMENTOS)
        .nao(LIA, &[PIANO, BATERIA])
        .nao(RUI, &[PIANO, VIOLAO])
}

/// As pistas 1 a 3 da âncora (só "não").
fn pistas_1_a_3() -> Tabela {
    pistas_1_e_2().nao(TEO, &[PIANO, FLAUTA])
}

/// A âncora: as pistas 1 a 3 e "quem toca violão é uma menina" (a Lia ou a Vera).
fn ancora() -> Tabela {
    pistas_1_a_3().so_de(VIOLAO, &[LIA, VERA])
}

/// Os esportes da exploração.
const GABI: usize = 0;
const HELIO: usize = 1;
const IVO: usize = 2;
const JULIA: usize = 3;
const NATACAO: usize = 0;
const JUDO: usize = 1;
const VOLEI: usize = 2;
const XADREZ: usize = 3;

fn esportes() -> Tabela {
    Tabela::novo(
        &[("a", "Gabi"), ("o", "Hélio"), ("o", "Ivo"), ("a", "Júlia")],
        &["natação", "judô", "vôlei", "xadrez"],
    )
    .nao(GABI, &[NATACAO, JUDO])
    .nao(HELIO, &[NATACAO, VOLEI, XADREZ])
    .nao(IVO, &[NATACAO, XADREZ])
    .nao(JULIA, &[JUDO, VOLEI])
}

/// Os bichos da saída.
fn bichos() -> Tabela {
    Tabela::novo(
        &[("o", "Caio"), ("o", "Davi"), ("o", "Enzo")],
        &["cachorro", "gato", "peixe"],
    )
    .nao(0, &[1])
    .nao(1, &[1, 2])
}

/// Os sorvetes da saída: o Rui não quer morango.
fn sorvetes() -> Tabela {
    Tabela::novo(
        &[("o", "Rui"), ("a", "Bel"), ("o", "Gui")],
        &["morango", "uva", "limão"],
    )
    .nao(0, &[0])
}

// ---------------------------------------------------------------------------------------------------------------
// Ordens
// ---------------------------------------------------------------------------------------------------------------

/// Uma pista de ordem entre itens (posições na lista de itens).
#[derive(Clone, Copy)]
enum Rel {
    /// `a` fica antes de `b`.
    Antes(usize, usize),
    /// `a` fica logo antes de `b`.
    Logo(usize, usize),
    /// `a` é o primeiro.
    Primeiro(usize),
}
use Rel::{Antes, Logo, Primeiro};

#[derive(Clone)]
struct Ordem {
    itens: Vec<Pessoa>,
    rels: Vec<Rel>,
}

impl Ordem {
    fn novo(itens: &[Pessoa], rels: &[Rel]) -> Self {
        Self {
            itens: itens.to_vec(),
            rels: rels.to_vec(),
        }
    }

    /// `s[posição]` é o item que ocupa a posição.
    fn valida(&self, s: &[usize]) -> bool {
        let pos = |x: usize| s.iter().position(|i| *i == x).expect("item na linha");
        self.rels.iter().all(|r| match *r {
            Antes(a, b) => pos(a) < pos(b),
            Logo(a, b) => pos(b) == pos(a) + 1,
            Primeiro(a) => pos(a) == 0,
        })
    }

    /// Todas as linhas que obedecem às pistas.
    fn solucoes(&self) -> Vec<Vec<usize>> {
        let itens: Vec<usize> = (0..self.itens.len()).collect();
        permutacoes(&itens)
            .into_iter()
            .filter(|s| self.valida(s))
            .collect()
    }

    /// Quem ocupa a posição `k` (de 0), uma resposta por solução.
    fn na_posicao(&self, k: usize) -> Vec<usize> {
        self.solucoes().iter().map(|s| s[k]).collect()
    }

    /// As mesmas pistas com antes e depois trocados (o erro de ler a ordem ao contrário); o "primeiro" não muda.
    fn invertida(&self) -> Self {
        let rels = self
            .rels
            .iter()
            .map(|r| match *r {
                Antes(a, b) => Antes(b, a),
                Logo(a, b) => Logo(b, a),
                Primeiro(a) => Primeiro(a),
            })
            .collect();
        Self {
            itens: self.itens.clone(),
            rels,
        }
    }
}

/// Os pares de nomes da lista, na ordem da solução única: `Gil, Caio, Duda`.
fn nomes_na_ordem(o: &Ordem, s: &[usize]) -> String {
    virgulas(&s.iter().map(|i| o.itens[*i].1).collect::<Vec<_>>())
}

fn fila_do_lanche() -> Ordem {
    // Gil, Caio, Duda, Nina, Hugo: o Gil é o primeiro; o Caio logo à frente da Duda; a Nina atrás da Duda; o Hugo atrás da Nina.
    Ordem::novo(
        &[
            ("o", "Gil"),
            ("o", "Caio"),
            ("a", "Duda"),
            ("a", "Nina"),
            ("o", "Hugo"),
        ],
        &[Primeiro(0), Logo(1, 2), Antes(2, 3), Antes(3, 4)],
    )
}

fn alturas() -> Ordem {
    // Da mais alta para a mais baixa: Ana, Bia, Cris.
    Ordem::novo(
        &[("a", "Ana"), ("a", "Bia"), ("a", "Cris")],
        &[Antes(0, 1), Antes(1, 2)],
    )
}

fn corrida() -> Ordem {
    // Rita antes da Sol; o Téo logo depois da Rita; o Uri depois da Sol.
    Ordem::novo(
        &[("a", "Rita"), ("a", "Sol"), ("o", "Téo"), ("o", "Uri")],
        &[Antes(0, 1), Logo(0, 2), Antes(1, 3)],
    )
}

fn pilha() -> Ordem {
    // De cima para baixo: o branco no topo; o azul logo acima do verde; o vermelho abaixo do verde; o preto acima do azul.
    Ordem::novo(
        &[
            ("o", "branco"),
            ("o", "azul"),
            ("o", "verde"),
            ("o", "vermelho"),
            ("o", "preto"),
        ],
        &[Primeiro(0), Logo(1, 2), Antes(2, 3), Antes(4, 1)],
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Sucos e copos, mesa redonda, irmãos, pizza
// ---------------------------------------------------------------------------------------------------------------

/// Nina (0), Otto (1) e Pia (2): sucos (uva 0, caju 1, manga 2) e copos (pequeno 0, médio 1, grande 2). O caju veio no
/// copo pequeno; o copo do Otto é maior que o da Nina (ou menor, se `otto_maior` for falso); a Nina não pediu caju
/// (nem manga, se `nina_nao_manga`). Devolve (suco de cada um, copo de cada um).
fn sucos(nina_nao_manga: bool, otto_maior: bool) -> Vec<(Vec<usize>, Vec<usize>)> {
    let tres = [0_usize, 1, 2];
    let mut achadas = Vec::new();
    for suco in permutacoes(&tres) {
        for copo in permutacoes(&tres) {
            let do_caju = Tabela::dono(&suco, 1);
            let otto_ok = if otto_maior {
                copo[1] > copo[0]
            } else {
                copo[1] < copo[0]
            };
            if copo[do_caju] == 0 && otto_ok && suco[0] != 1 && !(nina_nao_manga && suco[0] == 2) {
                achadas.push((suco.clone(), copo));
            }
        }
    }
    achadas
}

/// Davi (0), Elis (1), Fred (2), Gina (3) e Hana (4) em volta de uma mesa redonda: a Elis ao lado do Davi, e o Fred
/// longe dos dois. `s[assento]` é quem senta ali. Devolve os vizinhos do Fred (ordenados), um par por solução.
fn vizinhos_do_fred() -> Vec<[usize; 2]> {
    let pessoas = [0_usize, 1, 2, 3, 4];
    let lado = |s: &[usize], a: usize, b: usize| {
        let (pa, pb) = (Tabela::dono(s, a), Tabela::dono(s, b));
        (pa + 5 - pb) % 5 == 1 || (pb + 5 - pa) % 5 == 1
    };
    permutacoes(&pessoas)
        .into_iter()
        .filter(|s| lado(s, 1, 0) && !lado(s, 2, 1) && !lado(s, 2, 0))
        .map(|s| {
            let mut v: Vec<usize> = (0..5).filter(|p| *p != 2 && lado(&s, 2, *p)).collect();
            v.sort_unstable();
            [v[0], v[1]]
        })
        .collect()
}

/// As irmãs Lu, Mia e Nara têm 2, 3 e 4 figurinhas. Oto ganha 1×, Pepe 3× e Quim 2× as da irmã dele.
const IRMAS: [i64; 3] = [2, 3, 4];
const MULTIPLOS: [i64; 3] = [1, 3, 2];

/// O que o irmão `i` ganha se a irmã dele é `irma[i]`.
fn ganho_do_irmao(irma: &[usize], i: usize) -> i64 {
    MULTIPLOS[i] * IRMAS[irma[i]]
}

/// Os jeitos de ligar irmão e irmã (`irma[irmão]`) em que o Pepe ganha menos que o Quim.
fn ligacoes_dos_irmaos() -> Vec<Vec<usize>> {
    permutacoes(&[0_usize, 1, 2])
        .into_iter()
        .filter(|irma| ganho_do_irmao(irma, 1) < ganho_do_irmao(irma, 2))
        .collect()
}

/// O total dos três irmãos para cada jeito de ligá-los às irmãs.
fn totais_dos_irmaos() -> Vec<i64> {
    ligacoes_dos_irmaos()
        .iter()
        .map(|irma| (0..3).map(|i| ganho_do_irmao(irma, i)).sum())
        .collect()
}

/// Dá para pintar o grafo com `k` cores, com cores diferentes nas pontas de cada aresta? (Força bruta em kⁿ.)
fn coloriveis(n: usize, arestas: &[(usize, usize)], k: usize) -> bool {
    (0..k.pow(n as u32)).any(|m| {
        let cor = |v: usize| (m / k.pow(v as u32)) % k;
        arestas.iter().all(|(a, b)| cor(*a) != cor(*b))
    })
}

fn menor_numero_de_cores(n: usize, arestas: &[(usize, usize)]) -> i64 {
    (1..=n)
        .find(|k| coloriveis(n, arestas, *k))
        .expect("n cores sempre bastam") as i64
}

/// O anel de 5 partes: cada parte toca as duas vizinhas.
fn anel() -> Vec<(usize, usize)> {
    (0..5).map(|i| (i, (i + 1) % 5)).collect()
}

/// A pizza: o círculo (vértice 0) toca as 5 partes do anel (vértices 1 a 5), e cada parte toca as duas vizinhas.
fn pizza() -> Vec<(usize, usize)> {
    let mut arestas: Vec<(usize, usize)> = (1..=5).map(|i| (0, i)).collect();
    arestas.extend(anel().into_iter().map(|(a, b)| (a + 1, b + 1)));
    arestas
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Uma alternativa de "quem?": texto, resposta que ela representa e erro previsto.
type Alt = Item<Resp<usize>>;
/// Uma afirmação sobre a distribuição de instrumentos de uma resposta (`s[pessoa]` = opção).
type Afirmacao = fn(&[usize]) -> bool;
/// Uma conta em `n`.
type ContaEmN = fn(i64) -> i64;

/// O que alguém pode afirmar depois de fixar uma opção.
enum Afirma {
    /// "A pessoa ficaria sem opção."
    SemOpcao(usize),
    /// "A escolha funciona (há distribuição que obedece às pistas)."
    Funciona,
    /// "Duas pessoas ficam com a mesma opção."
    Repete,
}

enum Especifico {
    /// "Quem tem a opção?" por enumeração das distribuições.
    QuemTem {
        tabela: Tabela,
        opcao: usize,
        itens: Vec<Alt>,
    },
    /// Quem já tem a opção decidida só pelas pistas "não". `ignora` é a parte da pista que o aluno esquece.
    Decidido {
        tabela: Tabela,
        ignora: (usize, Vec<usize>),
        itens: Vec<Alt>,
    },
    /// O que acontece ao fixar `fixa` (pessoa, opção).
    Teste {
        tabela: Tabela,
        fixa: (usize, usize),
        itens: Vec<(&'static str, Afirma, Option<&'static str>)>,
    },
    /// Quem ocupa a posição `posicao` (de 0) numa ordem.
    QuemNaOrdem {
        ordem: Ordem,
        posicao: usize,
        itens: Vec<Alt>,
    },
    /// A última casa da linha de uma pessoa que tem não em todas as outras casas: os valores possíveis (`true`: sim).
    Ultima {
        tabela: Tabela,
        pessoa: usize,
        itens: Vec<Item<Option<Vec<bool>>>>,
    },
    /// Qual frase é falsa na resposta da âncora?
    QualFalsa {
        itens: Vec<(&'static str, Afirmacao, Option<&'static str>)>,
    },
    /// Quantas casas viram não ao marcar um sim numa tabela n por n.
    RegraN {
        itens: Vec<(&'static str, ContaEmN, Option<&'static str>)>,
    },
    /// O suco do Otto.
    Sucos { itens: Vec<Alt> },
    /// Os vizinhos do Fred (par de pessoas).
    Roda { itens: Vec<Item<Resp<[usize; 2]>>> },
}
use Especifico::{Decidido, QualFalsa, QuemNaOrdem, QuemTem, RegraN, Roda, Sucos, Teste, Ultima};

fn pista_texto(t: &Tabela, p: usize) -> String {
    let nao: Vec<String> = t
        .nao
        .iter()
        .filter(|(q, _)| *q == p)
        .flat_map(|(_, os)| os.iter().map(|o| format!("não {}", t.opcoes[*o])))
        .collect();
    format!("{}: {}", t.pessoas[p].1, virgulas(&nao))
}

fn casos() -> Vec<Linha<Especifico>> {
    let anc = ancora();
    let esp = esportes();
    let solucao_da_ancora = anc.solucoes()[0].clone();
    // "Lia violão, Rui flauta, Téo bateria e Vera piano"
    let pares: Vec<String> = (0..anc.pessoas.len())
        .map(|p| format!("{} {}", anc.pessoas[p].1, anc.opcoes[solucao_da_ancora[p]]))
        .collect();
    let resposta_da_ancora = estatico(juntar(&pares, "e"));
    let pistas_do_esporte = vec![
        "Pista 1: a Gabi não faz natação nem judô",
        "Pista 2: o Hélio não faz natação, vôlei nem xadrez",
        "Pista 3: o Ivo não faz natação nem xadrez",
        "Pista 4: a Júlia não faz judô nem vôlei",
    ];
    let ancora_pistas = vec![
        "Pista 1: a Lia não toca piano nem bateria",
        "Pista 2: o Rui não toca piano nem violão",
        "Pista 3: o Téo não toca piano nem flauta",
    ];
    let violao_de_menino = pistas_1_a_3().so_de(VIOLAO, &[RUI, TEO]);
    let vera_sem_piano = ancora().nao(VERA, &[PIANO]);
    let so_1_e_2 = pistas_1_e_2();
    let pares_lia_rui: BTreeSet<(usize, usize)> = so_1_e_2
        .solucoes()
        .iter()
        .map(|s| (s[LIA], s[RUI]))
        .collect();
    let sem_pistas = Tabela::novo(&PESSOAS_INSTRUMENTOS, &INSTRUMENTOS);
    let sorv = sorvetes();
    let ligacoes = ligacoes_dos_irmaos();
    assert_eq!(ligacoes.len(), 1, "o jeito de ligar irmãos e irmãs é único");
    let ligacao = &ligacoes[0];
    let irmaos = totais_dos_irmaos();
    assert_eq!(irmaos.len(), 1, "o total dos irmãos é único");
    let na_ordem_dada: i64 = (0..3).map(|i| MULTIPLOS[i] * IRMAS[i]).sum();
    vec![
        (
            "r-casas-da-tabela",
            vec!["Quatro pessoas e quatro instrumentos"],
            Conta {
                valor: (anc.pessoas.len() * anc.opcoes.len()) as i64,
                metodo: anc.pessoas.iter().map(|_| anc.opcoes.len() as i64).sum(),
            },
        ),
        (
            "r-ultima-casa",
            vec!["três casas têm não"],
            Proprio(Ultima {
                tabela: esp.clone(),
                pessoa: HELIO,
                itens: vec![
                    ("Não, com certeza", Some(vec![false]), None),
                    ("Sim, com certeza", Some(vec![true]), None),
                    ("Pode ser sim ou não", Some(vec![false, true]), None),
                    ("Fica em branco", None, None),
                    ("Nenhum: a linha fica vazia", Some(vec![]), None),
                ],
            }),
        ),
        (
            "r-mais-baixa",
            vec![
                "A Ana é mais alta que a Bia",
                "a Bia é mais alta que a Cris",
            ],
            Proprio(QuemNaOrdem {
                ordem: alturas(),
                posicao: 2,
                itens: vec![
                    ("A Ana", Resp::Valor(0), Some("e-ordem-invertida")),
                    ("A Bia", Resp::Valor(1), None),
                    ("A Cris", Resp::Valor(2), None),
                    ("Não dá para saber", Resp::NaoSei, None),
                    ("Nenhum: é impossível", Resp::Nenhum, None),
                ],
            }),
        ),
        // Exploração: os esportes.
        (
            "ex-linha-unica",
            com(
                pistas_do_esporte.clone(),
                &["quem já tem o esporte decidido"],
            ),
            Proprio(Decidido {
                tabela: esp.clone(),
                ignora: (HELIO, vec![VOLEI, XADREZ]),
                itens: vec![
                    (
                        "Nenhum: ninguém tem uma só opção",
                        Resp::Nenhum,
                        Some("e-ignora-pista-negativa"),
                    ),
                    ("A Gabi", Resp::Valor(GABI), None),
                    ("O Hélio", Resp::Valor(HELIO), None),
                    ("O Ivo", Resp::Valor(IVO), None),
                    ("A Júlia", Resp::Valor(JULIA), None),
                ],
            }),
        ),
        (
            "ex-teste-de-caso",
            com(pistas_do_esporte.clone(), &["Se a Gabi fizesse vôlei"]),
            Proprio(Teste {
                tabela: esp.clone(),
                fixa: (GABI, VOLEI),
                itens: vec![
                    (
                        "Nada: a Gabi pode fazer vôlei",
                        Afirma::Funciona,
                        Some("e-chute-sem-caso"),
                    ),
                    ("A Júlia ficaria sem esporte", Afirma::SemOpcao(JULIA), None),
                    ("O Hélio ficaria sem esporte", Afirma::SemOpcao(HELIO), None),
                    ("O Ivo ficaria sem esporte", Afirma::SemOpcao(IVO), None),
                    ("Dois fariam xadrez", Afirma::Repete, None),
                ],
            }),
        ),
        (
            "ex-quem-faz-xadrez",
            com(pistas_do_esporte, &["Quem faz xadrez"]),
            Proprio(QuemTem {
                tabela: esp,
                opcao: XADREZ,
                itens: vec![
                    ("A Júlia", Resp::Valor(JULIA), None),
                    ("O Ivo", Resp::Valor(IVO), None),
                    ("A Gabi", Resp::Valor(GABI), None),
                    ("O Hélio", Resp::Valor(HELIO), None),
                    ("Nenhum: ninguém pode", Resp::Nenhum, None),
                ],
            }),
        ),
        (
            "ex-terceiro-na-corrida",
            vec![
                "a Rita chegou antes da Sol",
                "o Téo chegou logo depois da Rita",
                "o Uri chegou depois da Sol",
            ],
            Proprio(QuemNaOrdem {
                ordem: corrida(),
                posicao: 2,
                itens: vec![
                    ("O Téo", Resp::Valor(2), Some("e-ordem-invertida")),
                    ("A Rita", Resp::Valor(0), None),
                    ("O Uri", Resp::Valor(3), None),
                    ("A Sol", Resp::Valor(1), None),
                    ("Não dá para saber", Resp::NaoSei, None),
                ],
            }),
        ),
        // Variação.
        (
            "v-violao-de-menino",
            com(
                ancora_pistas.clone(),
                &["Pista 4: quem toca violão é um menino", "Quem toca bateria"],
            ),
            Proprio(QuemTem {
                tabela: violao_de_menino,
                opcao: BATERIA,
                itens: vec![
                    ("O Téo", Resp::Valor(TEO), None),
                    ("A Lia", Resp::Valor(LIA), None),
                    ("O Rui", Resp::Valor(RUI), None),
                    ("A Vera", Resp::Valor(VERA), None),
                    ("Nenhum: as pistas se contradizem", Resp::Nenhum, None),
                ],
            }),
        ),
        (
            "v-pizza",
            vec![
                "anel dividido em 5 partes",
                "O círculo toca as 5 partes",
                "cada parte do anel toca as duas vizinhas",
                "Partes que se tocam têm cores diferentes",
            ],
            Num {
                valor: menor_numero_de_cores(6, &pizza()),
                // O centro tem uma cor só dele, e o anel de 5 partes pede o seu próprio número de cores.
                metodo: 1 + menor_numero_de_cores(5, &anel()),
                // Alterna 2 cores no anel (que não fecham a volta) e põe o centro numa terceira.
                erros: vec![(
                    "e-chute-sem-caso",
                    menor_numero_de_cores(5, &anel()[..4]) + 1,
                )],
            },
        ),
        (
            "v-vera-sem-piano",
            com(
                ancora_pistas,
                &[
                    "Pista 4: quem toca violão é uma menina",
                    "Pista 5: a Vera não toca piano",
                    "Quem toca piano",
                ],
            ),
            Proprio(QuemTem {
                tabela: vera_sem_piano,
                opcao: PIANO,
                itens: vec![
                    ("A Lia", Resp::Valor(LIA), Some("e-ignora-pista-negativa")),
                    ("O Rui", Resp::Valor(RUI), None),
                    ("O Téo", Resp::Valor(TEO), None),
                    ("A Vera", Resp::Valor(VERA), None),
                    ("Nenhum: as pistas se contradizem", Resp::Nenhum, None),
                ],
            }),
        ),
        (
            "v-sem-pistas",
            vec![
                "Sem nenhuma pista",
                "Lia, Rui, Téo e Vera",
                "piano, violão, flauta e bateria",
            ],
            Num {
                valor: sem_pistas.solucoes().len() as i64,
                // Cada sim apaga uma linha e uma coluna: n escolhas, depois n − 1, e assim por diante.
                metodo: (1..=sem_pistas.pessoas.len() as i64).product(),
                // Cada pessoa escolhe sem apagar a coluna: n opções para cada uma.
                erros: vec![(
                    "e-so-a-linha",
                    (sem_pistas.opcoes.len() as i64).pow(sem_pistas.pessoas.len() as u32),
                )],
            },
        ),
        (
            "v-qual-pista-falsa",
            vec![resposta_da_ancora, "Qual destas frases é falsa"],
            Proprio(QualFalsa {
                itens: vec![
                    (
                        "O Rui não toca bateria",
                        (|s: &[usize]| s[RUI] != BATERIA) as Afirmacao,
                        None,
                    ),
                    (
                        "A Lia não toca flauta",
                        (|s: &[usize]| s[LIA] != FLAUTA) as Afirmacao,
                        None,
                    ),
                    (
                        "Quem toca piano é menina",
                        (|s: &[usize]| [LIA, VERA].contains(&Tabela::dono(s, PIANO))) as Afirmacao,
                        None,
                    ),
                    (
                        "O Téo toca flauta ou violão",
                        (|s: &[usize]| s[TEO] == FLAUTA || s[TEO] == VIOLAO) as Afirmacao,
                        None,
                    ),
                    (
                        "A Vera não toca violão",
                        (|s: &[usize]| s[VERA] != VIOLAO) as Afirmacao,
                        None,
                    ),
                ],
            }),
        ),
        (
            "v-regra",
            vec!["n pessoas e n opções", "ao marcar um sim"],
            Proprio(RegraN {
                itens: vec![
                    ("n − 1", (|n| n - 1) as ContaEmN, Some("e-so-a-linha")),
                    ("2 × n", (|n| 2 * n) as ContaEmN, None),
                    ("2 × (n − 1)", (|n| 2 * (n - 1)) as ContaEmN, None),
                    ("n × n − 1", (|n| n * n - 1) as ContaEmN, None),
                    ("n", (|n| n) as ContaEmN, None),
                ],
            }),
        ),
        // Síntese.
        (
            "sv-so-duas-pistas",
            vec![
                "Só com as pistas 1 e 2 da âncora",
                "a Lia não toca piano nem bateria",
                "o Rui não toca piano nem violão",
            ],
            Num {
                valor: so_1_e_2.solucoes().len() as i64,
                // 3 jeitos de escolher o instrumento da Lia e do Rui, e 2 jeitos de arrumar os outros dois.
                metodo: pares_lia_rui.len() as i64
                    * (1..=so_1_e_2.pessoas.len() as i64 - 2).product::<i64>(),
                // Para na primeira distribuição que serve.
                erros: vec![(
                    "e-para-antes-da-unica",
                    so_1_e_2.solucoes().iter().take(1).count() as i64,
                )],
            },
        ),
        // Saída.
        (
            "s-bichos",
            vec![
                "Pista 1: o Caio não tem gato",
                "Pista 2: o Davi não tem gato nem peixe",
                "Quem tem o peixe",
            ],
            Proprio(QuemTem {
                tabela: bichos(),
                opcao: 2,
                itens: vec![
                    ("O Davi", Resp::Valor(1), Some("e-ignora-pista-negativa")),
                    ("O Enzo", Resp::Valor(2), None),
                    ("O Caio", Resp::Valor(0), None),
                    ("Nenhum: as pistas se contradizem", Resp::Nenhum, None),
                    ("Não dá para saber", Resp::NaoSei, None),
                ],
            }),
        ),
        (
            "s-pilha",
            vec![
                "O branco está no topo",
                "O azul está logo acima do verde",
                "O vermelho está abaixo do verde",
                "O preto está acima do azul",
            ],
            Proprio(QuemNaOrdem {
                ordem: pilha(),
                posicao: 2,
                itens: vec![
                    ("O branco", Resp::Valor(0), None),
                    ("O preto", Resp::Valor(4), None),
                    ("O verde", Resp::Valor(2), Some("e-ordem-invertida")),
                    ("O azul", Resp::Valor(1), None),
                    ("O vermelho", Resp::Valor(3), None),
                ],
            }),
        ),
        (
            "s-sem-morango",
            vec![
                "Rui, Bel e Gui",
                "morango, uva e limão",
                "o Rui não quer morango",
            ],
            Num {
                valor: sorv.solucoes().len() as i64,
                // O Rui tem 2 opções e, para cada uma, os outros dois se arrumam de 2 jeitos.
                metodo: sorv.livres(0).len() as i64
                    * (1..sorv.pessoas.len() as i64).product::<i64>(),
                // Sem a pista: todas as arrumações.
                erros: vec![(
                    "e-ignora-pista-negativa",
                    Tabela::novo(&sorv.pessoas, &sorv.opcoes).solucoes().len() as i64,
                )],
            },
        ),
        // Prática.
        (
            "p-sucos",
            vec![
                "uva, caju e manga",
                "pequeno, médio e grande",
                "O suco de caju veio no copo pequeno",
                "O copo do Otto é maior que o da Nina",
                "A Nina não pediu caju nem manga",
            ],
            Proprio(Sucos {
                itens: vec![
                    ("Uva", Resp::Valor(0), Some("e-ignora-pista-negativa")),
                    ("Caju", Resp::Valor(1), Some("e-ordem-invertida")),
                    ("Manga", Resp::Valor(2), None),
                    ("Nenhum: as pistas se contradizem", Resp::Nenhum, None),
                    ("Não dá para saber", Resp::NaoSei, None),
                ],
            }),
        ),
        (
            "p-roda",
            vec![
                "em volta de uma mesa redonda",
                "A Elis está ao lado do Davi",
                "O Fred não está ao lado da Elis nem do Davi",
            ],
            Proprio(Roda {
                itens: vec![
                    ("O Davi e a Elis", Resp::Valor([0, 1]), None),
                    ("A Elis e a Gina", Resp::Valor([1, 3]), None),
                    ("A Gina e a Hana", Resp::Valor([3, 4]), None),
                    ("O Davi e a Hana", Resp::Valor([0, 4]), None),
                    ("Não dá para saber", Resp::NaoSei, None),
                ],
            }),
        ),
        (
            "p-irmaos",
            vec![
                "Lu, Mia e Nara",
                "2, 3 e 4 figurinhas",
                "o Oto ganhou tantas quanto a irmã dele",
                "o Pepe ganhou o triplo da irmã dele",
                "o Quim, o dobro da irmã dele",
                "O Pepe ganhou menos que o Quim",
            ],
            Num {
                valor: irmaos[0],
                // Cada irmão ganha o múltiplo dele da irmã a que está ligado; o total é a soma.
                metodo: (0..3).map(|i| ganho_do_irmao(ligacao, i)).sum(),
                // Liga cada irmão à irmã na ordem dada, sem testar a pista de que o Pepe ganhou menos.
                erros: vec![("e-chute-sem-caso", na_ordem_dada)],
            },
        ),
    ]
}

/// Os erros dos casos próprios: as alternativas são texto, sem valor numérico.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        QuemTem { itens, .. }
        | Decidido { itens, .. }
        | QuemNaOrdem { itens, .. }
        | Sucos { itens } => erros_da_tabela(itens),
        Teste { itens, .. } => erros_da_tabela(itens),
        Ultima { itens, .. } => erros_da_tabela(itens),
        QualFalsa { itens } => erros_da_tabela(itens),
        RegraN { itens } => erros_da_tabela(itens),
        Roda { itens } => erros_da_tabela(itens),
    }
}

/// O texto de cada alternativa de pessoa é o nome dela com o artigo (`A Lia`).
fn confere_nomes(id: &str, pessoas: &[Pessoa], itens: &[Alt]) {
    for (texto, resp, _) in itens {
        if let Resp::Valor(i) = resp {
            assert_eq!(
                *texto,
                alternativa_de(pessoas[*i]),
                "{id}: nome da alternativa"
            );
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, id, caso| match caso {
        QuemTem {
            tabela,
            opcao,
            itens,
        } => {
            let solucoes = tabela.solucoes();
            let donos: Vec<usize> = solucoes.iter().map(|s| Tabela::dono(s, *opcao)).collect();
            confere_formulas(p, itens, |r| serve_resp(r, &donos));
            confere_nomes(id, &tabela.pessoas, itens);
            for (texto, resp, erro) in itens {
                if erro.is_some() {
                    let Resp::Valor(i) = resp else {
                        panic!("{id}: `{texto}` deveria ser uma pessoa")
                    };
                    assert!(
                        tabela.esquecendo_a_pista(*i, *opcao),
                        "{id}: `{texto}` não vem de esquecer uma pista"
                    );
                }
            }
            if solucoes.is_empty() {
                confere_gabarito(p, None);
            } else {
                assert_eq!(solucoes.len(), 1, "{id}: a solução é única");
            }
        }
        Decidido {
            tabela,
            ignora,
            itens,
        } => {
            let decididos = tabela.decididos();
            assert_eq!(decididos, [HELIO], "{id}");
            confere_formulas(p, itens, |r| serve_resp(r, &decididos));
            confere_nomes(id, &tabela.pessoas, itens);
            // Sem a parte `vôlei nem xadrez` da pista 2, ninguém tem uma só opção.
            let esquecida = tabela.sem_proibir(ignora.0, &ignora.1);
            assert!(esquecida.decididos().is_empty(), "{id}");
            // O método: o decidido tem as três outras casas com não, e a distribuição inteira é única.
            assert_eq!(tabela.solucoes().len(), 1, "{id}");
        }
        Teste {
            tabela,
            fixa,
            itens,
        } => {
            let sobras = tabela.apos_fixar(fixa.0, fixa.1);
            let sem_opcao: Vec<usize> = (0..sobras.len())
                .filter(|q| sobras[*q].is_empty())
                .collect();
            let com_a_escolha = tabela.com(fixa.0, fixa.1);
            // Duas pessoas ficam com a mesma e única opção que sobrou.
            let repete = (0..sobras.len()).any(|q| {
                sobras[q].len() == 1 && (q + 1..sobras.len()).any(|r| sobras[r] == sobras[q])
            });
            confere_formulas(p, itens, |a| match a {
                Afirma::SemOpcao(q) => sem_opcao == [*q],
                Afirma::Funciona => !com_a_escolha.is_empty(),
                Afirma::Repete => repete,
            });
            for (texto, a, erro) in itens {
                if erro.is_some() {
                    // Chutar a escolha sem testar: a afirmação "funciona" é falsa, porque o caso trava.
                    assert!(
                        matches!(a, Afirma::Funciona) && com_a_escolha.is_empty(),
                        "{id}: `{texto}`"
                    );
                }
                if let Afirma::SemOpcao(q) = a {
                    assert_eq!(
                        *texto,
                        format!("{} ficaria sem esporte", alternativa_de(tabela.pessoas[*q])),
                        "{id}"
                    );
                }
            }
        }
        QuemNaOrdem {
            ordem,
            posicao,
            itens,
        } => {
            let respostas = ordem.na_posicao(*posicao);
            assert_eq!(ordem.solucoes().len(), 1, "{id}: a ordem é única");
            confere_formulas(p, itens, |r| serve_resp(r, &respostas));
            confere_nomes(id, &ordem.itens, itens);
            let invertida = ordem.invertida().na_posicao(*posicao);
            for (texto, resp, erro) in itens {
                if erro.is_some() {
                    // A ordem lida ao contrário dá justamente esta resposta, e ela não é a certa.
                    assert!(
                        serve_resp(resp, &invertida) && !serve_resp(resp, &respostas),
                        "{id}: `{texto}` não vem da ordem invertida"
                    );
                }
            }
        }
        Ultima {
            tabela,
            pessoa,
            itens,
        } => {
            // A linha tem exatamente um sim, e todas as casas menos uma têm não: só o sim da casa livre cabe.
            let n = tabela.opcoes.len();
            let nao: Vec<usize> = (0..n).filter(|o| tabela.proibido(*pessoa, *o)).collect();
            assert_eq!(nao.len(), 3, "{id}: três casas têm não");
            let linhas: Vec<Vec<bool>> = (0..n)
                .map(|sim| (0..n).map(|o| o == sim).collect::<Vec<bool>>())
                .filter(|l| (0..n).all(|o| !(l[o] && nao.contains(&o))))
                .collect();
            let livre = (0..n).find(|o| !nao.contains(o)).expect("sobra uma casa");
            let observado: Vec<bool> = linhas
                .iter()
                .map(|l| l[livre])
                .collect::<BTreeSet<bool>>()
                .into_iter()
                .collect();
            assert_eq!(observado, [true]);
            confere_formulas(p, itens, |d| d.as_ref() == Some(&observado));
        }
        QualFalsa { itens } => {
            let t = ancora();
            let solucoes = t.solucoes();
            assert_eq!(solucoes.len(), 1, "{id}");
            let resposta = &solucoes[0];
            confere_formulas(p, itens, |f| !f(resposta));
        }
        RegraN { itens } => {
            // Marca o sim na casa (0, 0) de uma tabela n por n: viram não as casas que nenhuma distribuição com esse
            // sim ocupa. `so_a_linha` conta só as da linha da pessoa (o erro de esquecer a coluna).
            let viram_nao = |n: i64, so_a_linha: bool| {
                let n = n as usize;
                let t = Tabela::novo(&PESSOAS_INSTRUMENTOS[..n], &INSTRUMENTOS[..n]);
                let com_o_sim = t.com(0, 0);
                (0..n)
                    .flat_map(|q| (0..n).map(move |o| (q, o)))
                    .filter(|&(q, o)| (q, o) != (0, 0) && (!so_a_linha || q == 0))
                    .filter(|&(q, o)| com_o_sim.iter().all(|s| s[q] != o))
                    .count() as i64
            };
            confere_formulas(p, itens, |f| (2..=4).all(|n| f(n) == viram_nao(n, false)));
            for (texto, f, erro) in itens {
                if erro.is_some() {
                    assert!(
                        (2..=4).all(|n| f(n) == viram_nao(n, true)),
                        "{id}: `{texto}`"
                    );
                }
            }
        }
        Sucos { itens } => {
            let certas = sucos(true, true);
            let donos: Vec<usize> = certas.iter().map(|(suco, _)| suco[1]).collect();
            assert_eq!(certas.len(), 1, "{id}: a solução é única");
            confere_formulas(p, itens, |r| serve_resp(r, &donos));
            for (texto, resp, erro) in itens {
                let Resp::Valor(suco) = resp else { continue };
                match erro {
                    // Sem o "nem manga", a Nina só não pede caju e o Otto poderia ter uva.
                    Some("e-ignora-pista-negativa") => {
                        assert!(
                            sucos(false, true).iter().any(|(s, _)| s[1] == *suco),
                            "{id}: `{texto}`"
                        );
                    }
                    // Lendo "maior" como "menor", o Otto poderia ter caju.
                    Some("e-ordem-invertida") => {
                        assert!(
                            sucos(true, false).iter().any(|(s, _)| s[1] == *suco),
                            "{id}: `{texto}`"
                        );
                    }
                    Some(outro) => panic!("{id}: erro `{outro}` sem regra de origem"),
                    None => {}
                }
                assert_eq!(*texto, ["Uva", "Caju", "Manga"][*suco], "{id}");
            }
        }
        Roda { itens } => {
            let pares = vizinhos_do_fred();
            assert!(!pares.is_empty());
            confere_formulas(p, itens, |r| serve_resp(r, &pares));
            let nomes = [
                ("o", "Davi"),
                ("a", "Elis"),
                ("o", "Fred"),
                ("a", "Gina"),
                ("a", "Hana"),
            ];
            for (texto, resp, _) in itens {
                if let Resp::Valor([a, b]) = resp {
                    assert_eq!(
                        *texto,
                        format!("{} e {}", alternativa_de(nomes[*a]), com_artigo(nomes[*b])),
                        "{id}"
                    );
                }
            }
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 15);
    // v-pizza: com 3 cores a pizza não fecha, e 2 cores não fecham o anel; sem pistas todas as arrumações servem.
    assert!(!coloriveis(6, &pizza(), 3));
    assert!(!coloriveis(5, &anel(), 2));
    // p-irmaos: a ordem dada viola a pista de que o Pepe ganhou menos que o Quim.
    assert!(MULTIPLOS[1] * IRMAS[1] >= MULTIPLOS[2] * IRMAS[2]);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let t = ancora();
    let t123 = pistas_1_a_3();
    let art = |p: usize| com_artigo(t.pessoas[p]);
    let nome = |p: usize| t.pessoas[p].1;

    // Primeiro jeito: as pistas 1 a 3 põem 6 não, e na coluna do piano sobra só a Vera.
    let nao: usize = t123.nao.iter().map(|(_, os)| os.len()).sum();
    let piano: Vec<usize> = (0..4).filter(|p| !t123.proibido(*p, PIANO)).collect();
    assert_eq!(piano, [VERA]);
    // O violão fica entre a Lia e o Téo (a Vera já tem o piano), e a pista 4 escolhe a Lia.
    let violao: Vec<usize> = (0..4)
        .filter(|p| *p != VERA && !t123.proibido(*p, VIOLAO))
        .collect();
    assert_eq!(violao, [LIA, TEO]);
    let meninas = [LIA, VERA];
    let violao_de_menina: Vec<usize> = violao
        .iter()
        .copied()
        .filter(|p| meninas.contains(p))
        .collect();
    assert_eq!(violao_de_menina, [LIA]);
    assert_eq!(t.so_de, [(VIOLAO, meninas.to_vec())]);
    // A flauta só pode ser do Rui (o Téo não toca flauta) e a bateria sobra para o Téo.
    let flauta: Vec<usize> = (0..4)
        .filter(|p| ![VERA, LIA].contains(p) && !t123.proibido(*p, FLAUTA))
        .collect();
    assert_eq!(flauta, [RUI]);
    let solucao = t.solucoes();
    assert_eq!(solucao.len(), 1);
    assert_eq!(
        solucao[0],
        [VIOLAO, FLAUTA, BATERIA, PIANO],
        "a resposta da âncora"
    );
    confere_falas(
        &falas,
        &[
            format!("põem {nao} não"),
            format!("só sobra {}", art(piano[0])),
            format!("{} toca piano", alternativa_de(t.pessoas[piano[0]])),
            format!("fica entre {} e {}", art(violao[0]), art(violao[1])),
            format!("então é {}", art(violao_de_menina[0])),
            format!(
                "só pode ser {} {}",
                de(t.pessoas[flauta[0]]),
                nome(flauta[0])
            ),
            format!("a bateria fica para {}", art(TEO)),
        ],
    );

    // Segundo jeito: testar a flauta para a Lia. O Rui fica com a bateria e o Téo com o violão, que é de menina: trava.
    let sem_pista_4 = t123.solucoes();
    let caso_testado: Vec<&Vec<usize>> = sem_pista_4.iter().filter(|s| s[LIA] == FLAUTA).collect();
    assert_eq!(caso_testado.len(), 1);
    let c = caso_testado[0];
    assert_eq!((c[RUI], c[TEO], c[VERA]), (BATERIA, VIOLAO, PIANO));
    assert!(!t.serve(c), "o caso trava na pista 4");
    confere_falas(
        &falas,
        &[format!(
            "Se {} toca flauta, {} toca bateria e {}, violão",
            art(LIA),
            art(RUI),
            art(TEO)
        )],
    );
    // Sem a pista 4 sobram 2 distribuições: a resposta e o caso testado.
    assert_eq!(sem_pista_4.len(), 2);
    assert!(sem_pista_4.contains(&solucao[0]) && sem_pista_4.contains(c));
    confere_falas(
        &falas,
        &[format!("sobram {} distribuições", sem_pista_4.len())],
    );

    // Segundo exemplo: a fila do lanche tem uma ordem só.
    let fila = fila_do_lanche();
    let linhas = fila.solucoes();
    assert_eq!(linhas.len(), 1);
    let ordem = nomes_na_ordem(&fila, &linhas[0]);
    confere_falas(&falas, &[format!("{ordem}. Só há uma ordem possível")]);

    // A revisão traz as peças: as 16 casas e o sim que sobra.
    assert_eq!(t.pessoas.len() * t.opcoes.len(), 16);

    // Quadro.
    let ancora_pistas = |p: usize| pista_texto(&t, p);
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{}. {}.", ancora_pistas(LIA), ancora_pistas(RUI)),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("{}. Violão: menina.", ancora_pistas(TEO)),
    );
    confere_quadro(
        aula,
        "q-sem-pista-4",
        &format!("sem a pista 4: {} respostas", sem_pista_4.len()),
    );
    confere_quadro(aula, "q-exemplo-2", &format!("fila: {ordem}"));
    confere_quadro(
        aula,
        "q-tabela-1",
        &format!("piano: só {} → {} piano", art(piano[0]), nome(piano[0])),
    );
    confere_quadro(
        aula,
        "q-tabela-2",
        &format!(
            "violão: {} ou {}; menina → {}",
            nome(violao[0]),
            nome(violao[1]),
            nome(violao_de_menina[0])
        ),
    );
    confere_quadro(
        aula,
        "q-tabela-3",
        &format!("flauta → {}; bateria → {}", nome(RUI), nome(TEO)),
    );
    confere_quadro(
        aula,
        "q-teste",
        &format!(
            "{} flauta → {} bateria → {} violão: trava",
            nome(LIA),
            nome(RUI),
            nome(TEO)
        ),
    );
    let cores_do_anel = (1..=5).find(|k| coloriveis(5, &anel(), *k)).expect("cores");
    assert_eq!(cores_do_anel, 3);
    confere_quadro(
        aula,
        "q-var-pizza",
        &format!(
            "anel de 5 partes: {} cores não fecham → {} cores",
            cores_do_anel - 1,
            menor_numero_de_cores(6, &pizza())
        ),
    );
    let sem_piano = ancora().nao(VERA, &[PIANO]);
    assert!(sem_piano.solucoes().is_empty());
    assert!(
        (0..4).all(|p| sem_piano.proibido(p, PIANO)),
        "a coluna do piano fica toda com não"
    );
    confere_quadro(
        aula,
        "q-var-sem-piano",
        "Vera sem piano: ninguém toca piano",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-violao-de-menino",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-pizza",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-vera-sem-piano",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sem-pistas",
            &[C::CasoLimite],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-qual-pista-falsa",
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
            ("p-sucos", "ref-canguru-2026-e-q16"),
            ("p-roda", "ref-canguru-2026-e-q19"),
            ("p-irmaos", "ref-obmep-2022-n1-q19"),
        ],
        5,
    );
}
