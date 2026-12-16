//! `aulas/estimativa-e-limites.json`: cercar o menor e o maior total. Os totais possíveis saem de uma enumeração
//! (todas as formas de repartir as caixas entre os valores permitidos) e do método da aula (extremos).

// As contas da tabela mostram a estrutura (`2 × 8 + 3 × 3`, `5 × 1`), mesmo com fator 1.
#![allow(clippy::identity_op)]

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "estimativa-e-limites";

/// Condição sobre quantas caixas têm um valor: "exatamente k" ou "pelo menos k".
#[derive(Clone, Copy)]
enum Restr {
    Exato(i64),
    PeloMenos(i64),
}
use Restr::{Exato, PeloMenos};

/// `n` caixas (potes, páginas...) com de `lo` a `hi` itens cada, e condições sobre quantas têm certos valores.
#[derive(Clone)]
struct Modelo {
    n: i64,
    lo: i64,
    hi: i64,
    restr: Vec<(i64, Restr)>,
}

impl Modelo {
    fn novo(n: i64, lo: i64, hi: i64, restr: &[(i64, Restr)]) -> Self {
        Self {
            n,
            lo,
            hi,
            restr: restr.to_vec(),
        }
    }

    /// Quantas caixas podem ter o valor `v` (mínimo e máximo).
    fn limites(&self, v: i64) -> (i64, i64) {
        match self.restr.iter().find(|(x, _)| *x == v) {
            Some((_, Exato(k))) => (*k, *k),
            Some((_, PeloMenos(k))) => (*k, self.n),
            None => (0, self.n),
        }
    }

    /// Todas as repartições possíveis: para cada valor de `lo` a `hi`, quantas caixas o têm. Devolve (total, contagens).
    fn reparticoes(&self) -> Vec<(i64, Vec<i64>)> {
        fn rec(
            m: &Modelo,
            v: i64,
            restam: i64,
            contagens: &mut Vec<i64>,
            saida: &mut Vec<(i64, Vec<i64>)>,
        ) {
            if v > m.hi {
                if restam == 0 {
                    let total = (m.lo..=m.hi)
                        .zip(contagens.iter())
                        .map(|(valor, c)| valor * c)
                        .sum();
                    saida.push((total, contagens.clone()));
                }
                return;
            }
            let (minimo, maximo) = m.limites(v);
            for c in minimo..=maximo.min(restam) {
                contagens.push(c);
                rec(m, v + 1, restam - c, contagens, saida);
                contagens.pop();
            }
        }
        let mut saida = Vec::new();
        rec(self, self.lo, self.n, &mut Vec::new(), &mut saida);
        saida
    }

    /// Os totais possíveis, por enumeração.
    fn totais(&self) -> BTreeSet<i64> {
        self.reparticoes().into_iter().map(|(t, _)| t).collect()
    }

    fn menor(&self) -> i64 {
        *self.totais().first().expect("há repartição")
    }

    fn maior(&self) -> i64 {
        *self.totais().last().expect("há repartição")
    }

    /// O método da aula, só com condições "exatamente": o que já está decidido mais as caixas livres no mínimo e no
    /// máximo **permitidos** (fora dos valores exatos). Devolve (menor, maior).
    fn cerco(&self) -> (i64, i64) {
        let exatos: Vec<(i64, i64)> = self
            .restr
            .iter()
            .map(|(v, r)| match r {
                Exato(k) => (*v, *k),
                PeloMenos(_) => panic!("o cerco da aula só vale com `exatamente`"),
            })
            .collect();
        let fixos: i64 = exatos.iter().map(|(v, k)| v * k).sum();
        let livres = self.n - exatos.iter().map(|(_, k)| k).sum::<i64>();
        let permitidos: Vec<i64> = (self.lo..=self.hi)
            .filter(|v| exatos.iter().all(|(e, _)| e != v))
            .collect();
        (
            fixos + livres * permitidos.first().expect("há valor livre"),
            fixos + livres * permitidos.last().expect("há valor livre"),
        )
    }

    /// Os totais formam um intervalo sem buracos, do menor ao maior.
    fn intervalo_sem_buracos(&self) -> bool {
        let t = self.totais();
        (self.menor()..=self.maior()).all(|x| t.contains(&x))
    }
}

// Os problemas da aula.
fn ancora() -> Modelo {
    Modelo::novo(10, 3, 8, &[(8, Exato(2)), (3, Exato(3))])
}
fn album() -> Modelo {
    Modelo::novo(8, 1, 5, &[(5, Exato(1)), (1, Exato(2))])
}
fn sacos() -> Modelo {
    Modelo::novo(6, 1, 5, &[(5, Exato(1))])
}
fn livros() -> Modelo {
    Modelo::novo(20, 1, 4, &[(4, Exato(3)), (1, Exato(5))])
}
fn pelo_menos() -> Modelo {
    Modelo::novo(10, 3, 8, &[(8, Exato(2)), (3, PeloMenos(3))])
}
fn clipes() -> Modelo {
    Modelo::novo(8, 2, 6, &[(6, Exato(1))])
}
fn potes() -> Modelo {
    Modelo::novo(12, 2, 9, &[(9, Exato(4)), (2, Exato(2))])
}
fn gols() -> Modelo {
    Modelo::novo(9, 1, 7, &[(7, Exato(2)), (1, Exato(1))])
}

/// Os casos que só esta aula tem; a conta de cabeça (`Conta`) vem de `comum::aulas::Caso`.
enum Especifico {
    /// O menor ou o maior total do modelo (numérica), com o método da aula (`metodo`) e os erros.
    Total {
        modelo: Modelo,
        maior: bool,
        metodo: i64,
        erros: Erros,
    },
    /// Qual total é possível? Só uma alternativa está entre os totais possíveis.
    Possivel {
        modelo: Modelo,
        alternativas: Vec<AlternativaNumerica>,
    },
    /// Qual total é impossível? Só uma alternativa fica fora dos totais possíveis.
    Impossivel {
        modelo: Modelo,
        alternativas: Vec<AlternativaNumerica>,
    },
    /// Com `total` dado, cada uma das caixas livres tem o mesmo valor (numérica).
    Cada {
        modelo: Modelo,
        total: i64,
        erros: Erros,
    },
    /// Com 3 caixas de 3 e k de 8, o menor total é 41: achar k.
    QuantasComOito,
    /// O maior total para n caixas (n de 5 a 9), em função de n.
    PorN,
    /// Resultado de `a × b` pelo cerco `baixo..=alto` e pelo último algarismo.
    Estimar {
        a: i64,
        b: i64,
        baixo: i64,
        alto: i64,
        alternativas: Vec<AlternativaNumerica>,
    },
    /// O maior resultado de a + b − c + d com os números dados, cada um uma vez.
    MaiorConta { numeros: [i64; 4], erros: Erros },
    /// Quantos conjuntos completos: `pecas` (por conjunto) e `estoque`.
    Kits {
        pecas: [i64; 3],
        estoque: [i64; 3],
        erros: Erros,
    },
}
use Especifico::{
    Cada, Estimar, Impossivel, Kits, MaiorConta, PorN, Possivel, QuantasComOito, Total,
};

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        (
            "r-fixas",
            vec!["2 × 8 + 3 × 3"],
            Conta {
                valor: 2 * 8 + 3 * 3,
                metodo: 16 + 9,
            },
        ),
        (
            "r-5-vezes-4",
            vec!["5 × 4"],
            Conta {
                valor: 5 * 4,
                metodo: 4 + 4 + 4 + 4 + 4,
            },
        ),
        (
            "r-5-vezes-7",
            vec!["5 × 7"],
            Conta {
                valor: 5 * 7,
                metodo: 10 * 7 / 2,
            },
        ),
        // Exploração: o álbum de 8 páginas.
        (
            "ex-menor",
            vec![
                "8 páginas",
                "de 1 a 5",
                "Exatamente 1 página",
                "exatamente 2 páginas",
            ],
            Proprio(Total {
                modelo: album(),
                maior: false,
                metodo: 5 + 2 * 1 + 5 * 2,
                erros: vec![
                    ("e-condicao-mal-lida", 5 + 2 * 1 + 5 * 1),
                    ("e-extremo-trocado", 5 + 2 * 1 + 5 * 4),
                ],
            }),
        ),
        (
            "ex-maior",
            vec!["maior total"],
            Proprio(Total {
                modelo: album(),
                maior: true,
                metodo: 5 + 2 * 1 + 5 * 4,
                erros: vec![
                    ("e-condicao-mal-lida", 5 + 2 * 1 + 5 * 5),
                    ("e-extremo-trocado", 5 + 2 * 1 + 5 * 2),
                ],
            }),
        ),
        (
            "ex-qual-pode",
            vec!["mesmo álbum"],
            Proprio(Possivel {
                modelo: album(),
                alternativas: vec![
                    (5 + 2 * 1 + 5 * 1, Some("e-condicao-mal-lida")),
                    (16, None),
                    (24, None),
                    (28, None),
                    (5 + 2 * 1 + 5 * 5, Some("e-condicao-mal-lida")),
                ],
            }),
        ),
        (
            "ex-estimar",
            vec!["49 × 21", "49 × 20", "50 × 21"],
            Proprio(Estimar {
                a: 49,
                b: 21,
                baixo: 49 * 20,
                alto: 50 * 21,
                alternativas: vec![
                    (929, None),
                    (50 * 20, Some("e-estimativa-como-resposta")),
                    (1021, None),
                    (1029, None),
                    (1129, None),
                ],
            }),
        ),
        // Variação.
        (
            "v-livros",
            vec!["20 alunos", "de 1 a 4", "Exatamente 3", "exatamente 5"],
            Proprio(Total {
                modelo: livros(),
                maior: true,
                metodo: 3 * 4 + 5 + 12 * 3,
                erros: vec![("e-condicao-mal-lida", 3 * 4 + 5 + 12 * 4)],
            }),
        ),
        (
            "v-pelo-menos",
            vec!["10 caixas", "Exatamente 2", "pelo menos 3"],
            Proprio(Total {
                modelo: pelo_menos(),
                maior: false,
                metodo: 2 * 8 + 8 * 3,
                erros: vec![("e-condicao-mal-lida", 25 + 5 * 4)],
            }),
        ),
        (
            "v-total-impossivel",
            vec![
                "10 caixas de 3 a 8",
                "exatamente 2 com 8",
                "exatamente 3 com 3",
            ],
            Proprio(Impossivel {
                modelo: ancora(),
                alternativas: vec![(45, None), (50, None), (55, None), (60, None), (62, None)],
            }),
        ),
        (
            "v-total-maximo",
            vec!["8 páginas", "de 1 a 5", "O total é 27"],
            Proprio(Cada {
                modelo: album(),
                total: 27,
                erros: vec![("e-extremo-trocado", 5)],
            }),
        ),
        (
            "v-quantas-com-8",
            vec![
                "10 caixas",
                "Exatamente 3 caixas têm 3",
                "número fixo de caixas tem 8",
                "41",
            ],
            Proprio(QuantasComOito),
        ),
        (
            "v-n-caixas",
            vec!["n caixas", "Exatamente 2", "exatamente 3"],
            Proprio(PorN),
        ),
        // Síntese.
        (
            "sv-8-caixas",
            vec!["8 caixas", "de 2 a 6", "exatamente 1 caixa tem 6"],
            Proprio(Total {
                modelo: clipes(),
                maior: true,
                metodo: 6 + 7 * 5,
                erros: vec![("e-condicao-mal-lida", 8 * 6)],
            }),
        ),
        // Saída.
        (
            "s-potes-menor",
            vec!["12 potes", "de 2 a 9", "Exatamente 4", "exatamente 2"],
            Proprio(Total {
                modelo: potes(),
                maior: false,
                metodo: 4 * 9 + 2 * 2 + 6 * 3,
                erros: vec![("e-condicao-mal-lida", 4 * 9 + 2 * 2 + 6 * 2)],
            }),
        ),
        (
            "s-potes-possivel",
            vec!["mesma loja"],
            Proprio(Possivel {
                modelo: potes(),
                alternativas: vec![
                    (4 * 9 + 2 * 2 + 6 * 2, Some("e-condicao-mal-lida")),
                    (56, None),
                    (70, None),
                    (89, None),
                    (4 * 9 + 2 * 2 + 6 * 9, Some("e-condicao-mal-lida")),
                ],
            }),
        ),
        (
            "s-31-vezes-29",
            vec!["31 × 29"],
            Proprio(Estimar {
                a: 31,
                b: 29,
                baixo: 30 * 29,
                alto: 31 * 30,
                alternativas: vec![
                    (839, None),
                    (891, None),
                    (899, None),
                    (30 * 30, Some("e-estimativa-como-resposta")),
                    (999, None),
                ],
            }),
        ),
        // Prática.
        (
            "p-gols",
            vec!["9 times", "de 1 a 7", "Exatamente 2", "exatamente 1"],
            Proprio(Possivel {
                modelo: gols(),
                alternativas: vec![
                    (20, None),
                    (26, None),
                    (40, None),
                    (52, None),
                    (9 * 7, Some("e-condicao-mal-lida")),
                ],
            }),
        ),
        (
            "p-maior-conta",
            vec![
                "1, 4, 6 e 9",
                "primeiro número mais segundo, menos terceiro, mais quarto",
            ],
            Proprio(MaiorConta {
                numeros: [1, 4, 6, 9],
                erros: vec![("e-extremo-trocado", 1 + 4 + 6 - 9)],
            }),
        ),
        (
            "p-kits",
            vec![
                "1 pão",
                "2 fatias de queijo",
                "3 rodelas de tomate",
                "9 pães",
                "16 fatias",
                "20 rodelas",
            ],
            Proprio(Kits {
                pecas: [1, 2, 3],
                estoque: [9, 16, 20],
                erros: vec![("e-extremo-trocado", 9)],
            }),
        ),
    ]
}

/// Os erros dos casos próprios: valores numéricos de resposta ou de alternativa, e as fórmulas de `v-n-caixas`.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Total { erros, .. }
        | Cada { erros, .. }
        | MaiorConta { erros, .. }
        | Kits { erros, .. } => erros_com_valor(erros),
        Possivel { alternativas, .. }
        | Impossivel { alternativas, .. }
        | Estimar { alternativas, .. } => erros_das_alternativas(alternativas),
        QuantasComOito => vec![],
        PorN => erros_da_tabela(&POR_N),
    }
}

type ContaEmN = fn(i64) -> i64;
const POR_N: [(&str, ContaEmN, Option<&str>); 5] = [
    (
        "25 + 4 × (n − 5)",
        |n| 25 + 4 * (n - 5),
        Some("e-extremo-trocado"),
    ),
    ("25 + 7 × (n − 5)", |n| 25 + 7 * (n - 5), None),
    (
        "25 + 8 × (n − 5)",
        |n| 25 + 8 * (n - 5),
        Some("e-condicao-mal-lida"),
    ),
    ("7 × n", |n| 7 * n, None),
    ("8 × n", |n| 8 * n, Some("e-condicao-mal-lida")),
];

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, id, caso| {
        match caso {
            Total {
                modelo,
                maior,
                metodo,
                ..
            } => {
                let por_enumeracao = if *maior {
                    modelo.maior()
                } else {
                    modelo.menor()
                };
                assert_eq!(
                    por_enumeracao, *metodo,
                    "{id}: enumeração e método discordam"
                );
                if modelo.restr.iter().all(|(_, r)| matches!(r, Exato(_))) {
                    let (menor, maior_total) = modelo.cerco();
                    assert_eq!(
                        if *maior { maior_total } else { menor },
                        por_enumeracao,
                        "{id}: cerco da aula"
                    );
                    assert!(modelo.intervalo_sem_buracos(), "{id}: o total tem buraco");
                }
                confere_gabarito(p, Some(inteiro(por_enumeracao)));
                confere_distratores(p, |x| *x == inteiro(por_enumeracao));
            }
            Possivel {
                modelo,
                alternativas,
            }
            | Impossivel {
                modelo,
                alternativas,
            } => {
                let possiveis = modelo.totais();
                let procura_possivel = matches!(caso, Possivel { .. });
                confere_alternativas_por(p, alternativas, |valor| {
                    possiveis.contains(valor) == procura_possivel
                });
            }
            Cada { modelo, total, .. } => {
                let com_o_total: Vec<_> = modelo
                    .reparticoes()
                    .into_iter()
                    .filter(|(t, _)| t == total)
                    .collect();
                assert_eq!(com_o_total.len(), 1, "{id}: uma só repartição");
                // As caixas livres estão todas no valor máximo permitido (o do extremo).
                let livres = modelo.n
                    - modelo
                        .restr
                        .iter()
                        .map(|(_, r)| match r {
                            Exato(k) | PeloMenos(k) => *k,
                        })
                        .sum::<i64>();
                let (valor_livre, contagens) = (
                    (modelo.lo..=modelo.hi)
                        .zip(&com_o_total[0].1)
                        .filter(|(v, c)| **c == livres && modelo.restr.iter().all(|(e, _)| e != v))
                        .map(|(v, _)| v)
                        .collect::<Vec<_>>(),
                    &com_o_total[0].1,
                );
                assert_eq!(
                    valor_livre.len(),
                    1,
                    "{id}: as livres têm o mesmo valor ({contagens:?})"
                );
                confere_gabarito(p, Some(inteiro(valor_livre[0])));
                // O método: (total − fixos) ÷ livres.
                let fixos: i64 = modelo
                    .restr
                    .iter()
                    .map(|(v, r)| match r {
                        Exato(k) | PeloMenos(k) => v * k,
                    })
                    .sum();
                assert_eq!((total - fixos) / livres, valor_livre[0]);
                assert_eq!((total - fixos) % livres, 0);
            }
            QuantasComOito => {
                let k_por_menor: Vec<i64> = (0..=7)
                    .filter(|k| {
                        let m = Modelo::novo(10, 3, 8, &[(3, Exato(3)), (8, Exato(*k))]);
                        let menor = m.menor();
                        assert_eq!(menor, 37 + 4 * k, "{id}: fórmula da explicação com k = {k}");
                        menor == 41
                    })
                    .collect();
                assert_eq!(k_por_menor.len(), 1);
                confere_gabarito(p, Some(inteiro(k_por_menor[0])));
            }
            PorN => {
                confere_formulas(p, &POR_N, |f| {
                    (5..=9).all(|n| {
                        let m = Modelo::novo(n, 3, 8, &[(8, Exato(2)), (3, Exato(3))]);
                        m.maior() == f(n)
                    })
                });
            }
            Estimar {
                a,
                b,
                baixo,
                alto,
                alternativas,
            } => {
                let ultimo = (a % 10 * (b % 10)) % 10;
                let indice = confere_alternativas_por(p, alternativas, |valor| {
                    (*baixo..=*alto).contains(valor) && valor % 10 == ultimo
                });
                assert_eq!(alternativas[indice].0, a * b, "{id}");
            }
            MaiorConta { numeros, .. } => {
                let valores: Vec<i64> = permutacoes(numeros)
                    .iter()
                    .map(|q| q[0] + q[1] - q[2] + q[3])
                    .collect();
                assert_eq!(valores.len(), 24);
                let maior = *valores.iter().max().unwrap();
                // O método: subtrai o menor e soma os outros três.
                let soma: i64 = numeros.iter().sum();
                assert_eq!(maior, soma - 2 * numeros.iter().min().unwrap());
                confere_gabarito(p, Some(inteiro(maior)));
            }
            Kits { pecas, estoque, .. } => {
                let por_enumeracao = (0..=100)
                    .filter(|k| (0..3).all(|i| k * pecas[i] <= estoque[i]))
                    .max()
                    .unwrap();
                let metodo = (0..3).map(|i| estoque[i] / pecas[i]).min().unwrap();
                assert_eq!(por_enumeracao, metodo);
                confere_gabarito(p, Some(inteiro(metodo)));
            }
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 3, 21);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let m = ancora();
    let totais = m.totais();
    let (menor, maior) = (m.menor(), m.maior());
    let (n8, n3) = (2, 3);
    let fixos = n8 * 8 + n3 * 3;
    let livres = m.n - n8 - n3;
    // As outras caixas não podem ter 8 nem 3: de 4 a 7.
    let (min_livre, max_livre) = (4, 7);
    assert_eq!(m.cerco(), (menor, maior));
    assert_eq!(fixos + livres * min_livre, menor);
    assert_eq!(fixos + livres * max_livre, maior);
    assert!(m.intervalo_sem_buracos());
    assert_eq!(totais.len() as i64, maior - menor + 1);

    confere_falas(
        &falas,
        &[
            format!("{n8} × 8 + {n3} × 3 = {} + {} = {fixos}", n8 * 8, n3 * 3),
            format!("{fixos} + {livres} × {min_livre} = {menor}"),
            format!("{fixos} + {livres} × {max_livre} = {maior}"),
            format!("{maior} − {menor} + 1 = {} totais", totais.len()),
            format!(
                "{maior} − {fixos} = {} , que é {livres} × {max_livre}",
                maior - fixos
            )
            .replace(" ,", ","),
            format!("Com {menor}, cada uma tem {min_livre}"),
        ],
    );
    assert_eq!((maior - fixos) / livres, max_livre);
    assert_eq!((menor - fixos) / livres, min_livre);

    // Estimar 51 × 19.
    let (a, b) = (51, 19);
    let (baixo, alto) = (50 * b, a * 20);
    let produto = a * b;
    assert!((baixo..=alto).contains(&produto) && produto % 10 == (a % 10 * (b % 10)) % 10);
    let candidatos = [869, 969, 1069, 9690];
    let servem: Vec<i64> = candidatos
        .into_iter()
        .filter(|x| (baixo..=alto).contains(x) && x % 10 == 9)
        .collect();
    assert_eq!(servem, [produto]);
    confere_falas(
        &falas,
        &[
            format!("50 × {b} = {baixo}"),
            format!("{a} × 20 = {}", com_milhar(alto)),
            format!("entre {baixo} e {}", com_milhar(alto)),
            format!("{} × {} termina em {}", a % 10, b % 10, (a % 10) * (b % 10)),
            format!(
                "Entre {}, {produto}, {} e {}",
                candidatos[0],
                com_milhar(candidatos[2]),
                com_milhar(candidatos[3])
            ),
        ],
    );

    // Segundo exemplo: 6 sacos, de 1 a 5 balas, exatamente 1 com 5.
    let s = sacos();
    let (s_menor, s_maior) = s.cerco();
    assert_eq!((s.menor(), s.maior()), (s_menor, s_maior));
    confere_falas(
        &falas,
        &[format!(
            "Menor: 5 + 5 × 1 = {s_menor}. Maior: 5 + 5 × 4 = {s_maior}"
        )],
    );
    assert_eq!((s_menor, s_maior), (5 + 5 * 1, 5 + 5 * 4));

    // A revisão traz as peças: 25, 20 e 35 aparecem na exposição.
    assert_eq!([2 * 8 + 3 * 3, 5 * 4, 5 * 7], [25, 20, 35]);
    for peca in [fixos, livres * min_livre, livres * max_livre] {
        assert!(
            falas.iter().any(|f| f.contains(&peca.to_string())),
            "a exposição não usa {peca}"
        );
    }

    // Quadro.
    confere_quadro(
        aula,
        "q-menor",
        &format!("{fixos} + {livres} × {min_livre} = {menor}"),
    );
    confere_quadro(
        aula,
        "q-maior",
        &format!("{fixos} + {livres} × {max_livre} = {maior}"),
    );
    confere_quadro(
        aula,
        "q-entre",
        &format!("de {menor} a {maior}: {} totais", totais.len()),
    );
    confere_quadro(
        aula,
        "q-estimar",
        &format!(
            "{a} × {b}: entre {baixo} e {} → {produto}",
            com_milhar(alto)
        ),
    );
    confere_quadro(
        aula,
        "q-inversa",
        &format!("total {maior}: as outras têm {max_livre}; total {menor}: {min_livre}"),
    );
    confere_quadro(aula, "q-exemplo-2", &format!("de {s_menor} a {s_maior}"));
    confere_quadro(aula, "q-ancora-1", "10 caixas, de 3 a 8 bombons");
    confere_quadro(
        aula,
        "q-var-pelo-menos",
        &format!("menor total {}", pelo_menos().menor()),
    );
    confere_quadro(aula, "q-var-impossivel", &format!("62 passa de {maior}"));
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-livros",
            &[C::Padrao, C::MudancaDeContexto],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
        (
            "v-pelo-menos",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-total-impossivel",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-total-maximo",
            &[C::CasoLimite],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantas-com-8",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-n-caixas",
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
            ("p-gols", "ref-obmep-2023-n1-q14"),
            ("p-maior-conta", "ref-canguru-2025-e-q2"),
            ("p-kits", "ref-canguru-2026-e-q2"),
        ],
        3,
    );
}
