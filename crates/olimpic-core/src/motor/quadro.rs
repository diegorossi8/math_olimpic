//! O quadro (*bǎnshū*) da aula: o que está escrito em cada ponto e onde cada entrada fica. Tudo é função pura da
//! posição na aula e do plano do quadro; nada depende da ordem em que o aluno viu as coisas.

use super::Posicao;
use crate::aula::{Aula, EntradaQuadro, Passo, Quadro};
use crate::sala::Retangulo;

/// Fração da altura do quadro que o título da aula ocupa, no topo.
pub const PROPORCAO_TITULO_AULA: f32 = 0.15;
/// Fração da altura de uma região que o título dela ocupa.
pub const PROPORCAO_TITULO_REGIAO: f32 = 0.22;
/// Margem interna do quadro e entre as regiões, em fração da altura do quadro.
const PROPORCAO_MARGEM_QUADRO: f32 = 0.03;
/// Colunas de regiões num quadro largo (largura ≥ 2 × altura) e num quadro estreito.
const COLUNAS_QUADRO_LARGO: usize = 4;
const COLUNAS_QUADRO_ESTREITO: usize = 2;

/// Uma entrada visível: `texto` é o prefixo já escrito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntradaVisivel<'a> {
    /// Índice da entrada dentro da região.
    pub indice: usize,
    pub texto: &'a str,
    /// O texto inteiro já está escrito.
    pub completa: bool,
}

/// Uma região com ao menos uma entrada visível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegiaoVisivel<'a> {
    /// Índice da região no plano do quadro.
    pub indice: usize,
    pub titulo: &'a str,
    pub entradas: Vec<EntradaVisivel<'a>>,
}

/// O que o quadro mostra: regiões e entradas na ordem planejada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuadroVisivel<'a> {
    pub regioes: Vec<RegiaoVisivel<'a>>,
}

/// Quantos caracteres tem o texto da entrada `id` (0 se ela não existe).
pub(super) fn caracteres_da_entrada(aula: &Aula, id: &str) -> usize {
    entrada_por_id(aula, id).map_or(0, |(_, _, e)| e.texto.chars().count())
}

/// A entrada com este id: (índice da região, índice da entrada, entrada).
pub(super) fn entrada_por_id<'a>(
    aula: &'a Aula,
    id: &str,
) -> Option<(usize, usize, &'a EntradaQuadro)> {
    aula.quadro
        .regioes
        .iter()
        .enumerate()
        .find_map(|(r, regiao)| {
            regiao
                .entradas
                .iter()
                .enumerate()
                .find(|(_, e)| e.id == id)
                .map(|(e, entrada)| (r, e, entrada))
        })
}

/// O prefixo de `texto` com os primeiros `n` caracteres (corta numa fronteira de caractere).
fn prefixo(texto: &str, n: usize) -> &str {
    match texto.char_indices().nth(n) {
        Some((byte, _)) => &texto[..byte],
        None => texto,
    }
}

/// O quadro quando o passo em `posicao` está `progresso` (0 a 1) concluído (regra 10 de [`super`]).
pub fn quadro_em(aula: &Aula, posicao: Posicao, progresso: f64) -> QuadroVisivel<'_> {
    let progresso = if progresso.is_finite() {
        progresso.clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Caracteres visíveis de cada entrada (None: invisível).
    let mut visiveis: Vec<Vec<Option<usize>>> = aula
        .quadro
        .regioes
        .iter()
        .map(|r| vec![None; r.entradas.len()])
        .collect();
    for (etapa, passo, p) in aula.passos() {
        let aqui = Posicao { etapa, passo };
        if aqui > posicao {
            break;
        }
        let atual = aqui == posicao;
        match p {
            Passo::Escrever(id) => {
                if let Some((r, e, entrada)) = entrada_por_id(aula, id) {
                    let total = entrada.texto.chars().count();
                    if !atual {
                        visiveis[r][e] = Some(total);
                    } else {
                        let revelados = ((total as f64 * progresso).ceil() as usize).min(total);
                        if revelados > 0 {
                            visiveis[r][e] = Some(revelados);
                        }
                    }
                }
            }
            Passo::Apagar(id) => {
                if let Some((r, e, _)) = entrada_por_id(aula, id) {
                    visiveis[r][e] = None;
                }
            }
            Passo::Fala(_) | Passo::Pausa(_) | Passo::Pergunta(_) => {}
        }
    }
    let regioes = aula
        .quadro
        .regioes
        .iter()
        .enumerate()
        .filter_map(|(indice, regiao)| {
            let entradas: Vec<EntradaVisivel<'_>> = regiao
                .entradas
                .iter()
                .enumerate()
                .filter_map(|(i, entrada)| {
                    let n = visiveis[indice][i]?;
                    Some(EntradaVisivel {
                        indice: i,
                        texto: prefixo(&entrada.texto, n),
                        completa: n >= entrada.texto.chars().count(),
                    })
                })
                .collect();
            (!entradas.is_empty()).then_some(RegiaoVisivel {
                indice,
                titulo: &regiao.titulo,
                entradas,
            })
        })
        .collect();
    QuadroVisivel { regioes }
}

/// Uma região do plano: a posição na grade, a célula, o título e uma fatia para cada entrada.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRegiao {
    /// Linha da grade (de 0, de cima para baixo). Duas regiões lado a lado têm a mesma linha.
    pub linha: usize,
    /// Coluna da grade (de 0, da esquerda para a direita).
    pub coluna: usize,
    pub area: Retangulo,
    pub titulo: Retangulo,
    pub entradas: Vec<Retangulo>,
}

/// Onde cada coisa do plano do quadro fica.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutQuadro {
    /// Título da aula, no topo.
    pub titulo: Retangulo,
    /// Em paralelo a `Quadro::regioes`.
    pub regioes: Vec<LayoutRegiao>,
}

/// Distribui o plano do quadro em `area`. Só depende do plano: o que já foi escrito não muda nenhuma posição.
pub fn layout_quadro(area: &Retangulo, quadro: &Quadro) -> LayoutQuadro {
    let margem = PROPORCAO_MARGEM_QUADRO * area.altura;
    let interna = area.encolhido(margem);
    let titulo = Retangulo {
        altura: PROPORCAO_TITULO_AULA * area.altura,
        ..interna
    };
    let grade = Retangulo {
        y: titulo.base() + margem,
        altura: interna.base() - titulo.base() - margem,
        ..interna
    };
    let n = quadro.regioes.len();
    let colunas_max = if area.largura >= 2.0 * area.altura {
        COLUNAS_QUADRO_LARGO
    } else {
        COLUNAS_QUADRO_ESTREITO
    };
    let linhas = n.div_ceil(colunas_max).max(1);
    let colunas = n.div_ceil(linhas).max(1);
    let largura_celula = (grade.largura - (colunas - 1) as f32 * margem) / colunas as f32;
    let altura_celula = (grade.altura - (linhas - 1) as f32 * margem) / linhas as f32;
    let regioes = quadro
        .regioes
        .iter()
        .enumerate()
        .map(|(i, regiao)| {
            let (linha, coluna) = (i / colunas, i % colunas);
            let celula = Retangulo {
                x: grade.x + coluna as f32 * (largura_celula + margem),
                y: grade.y + linha as f32 * (altura_celula + margem),
                largura: largura_celula,
                altura: altura_celula,
            };
            let titulo = Retangulo {
                altura: PROPORCAO_TITULO_REGIAO * celula.altura,
                ..celula
            };
            let resto = celula.altura - titulo.altura;
            let fatia = resto / regiao.entradas.len().max(1) as f32;
            let entradas = (0..regiao.entradas.len())
                .map(|j| Retangulo {
                    y: titulo.base() + j as f32 * fatia,
                    altura: fatia,
                    ..celula
                })
                .collect();
            LayoutRegiao {
                linha,
                coluna,
                area: celula,
                titulo,
                entradas,
            }
        })
        .collect();
    LayoutQuadro { titulo, regioes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::AulaValida;
    use crate::sala::{RESOLUCOES_DE_REFERENCIA, layout_sala};
    use crate::teste_aux::{minima, minima_aula};

    #[test]
    fn prefixo_respeita_utf8() {
        // "diferença": o "ç" ocupa 2 bytes e o corte no meio dele não pode dar pânico.
        assert_eq!(prefixo("diferença", 7), "diferen");
        assert_eq!(prefixo("diferença", 8), "diferenç");
        assert_eq!(prefixo("diferença", 9), "diferença");
        assert_eq!(prefixo("diferença", 99), "diferença");
        assert_eq!(prefixo("diferença", 0), "");
        let aula = minima_aula();
        // "Soma 20, diferença 4": ceil(20 × 0,75) = 15 caracteres.
        let q = quadro_em(&aula, Posicao { etapa: 1, passo: 1 }, 0.75);
        assert_eq!(q.regioes[0].entradas[0].texto, "Soma 20, difere");
    }

    #[test]
    fn apagar_remove_a_entrada() {
        let mut aula = minima_aula();
        let ultima = aula.etapas.len() - 1;
        aula.etapas[ultima]
            .passos
            .push(Passo::Apagar("q-ancora-1".into()));
        let validada = AulaValida::nova(aula).expect("apagar no fim é válido");
        let aula = validada.aula();
        let apagar = Posicao {
            etapa: ultima,
            passo: aula.etapas[ultima].passos.len() - 1,
        };
        // Antes de começar o passo `apagar` a entrada ainda existe; no passo, já foi removida.
        let anterior = Posicao {
            passo: apagar.passo - 1,
            ..apagar
        };
        assert!(
            quadro_em(aula, anterior, 1.0)
                .regioes
                .iter()
                .any(|r| r.titulo == "Problema-âncora")
        );
        let depois = quadro_em(aula, apagar, 0.0);
        assert!(depois.regioes.iter().all(|r| r.titulo != "Problema-âncora"));
        assert!(
            quadro_em(aula, Posicao::fim(aula), 1.0)
                .regioes
                .iter()
                .all(|r| r.titulo != "Problema-âncora")
        );
    }

    #[test]
    fn progresso_invalido_nao_revela_nada() {
        let aula = minima_aula();
        let q = quadro_em(&aula, Posicao { etapa: 1, passo: 1 }, f64::NAN);
        assert!(q.regioes.is_empty());
        let q = quadro_em(&aula, Posicao { etapa: 1, passo: 1 }, 7.0);
        assert!(q.regioes[0].entradas[0].completa);
    }

    /// Sem área em comum, ignorando o erro de arredondamento das bordas encostadas.
    fn disjuntos(a: &Retangulo, b: &Retangulo) -> bool {
        !a.encolhido(1e-3).sobrepoe(&b.encolhido(1e-3))
    }

    fn quadro_de(n: usize, entradas: usize) -> Quadro {
        use crate::aula::Regiao;
        Quadro {
            regioes: (0..n)
                .map(|i| Regiao {
                    id: format!("r{i}"),
                    titulo: format!("R{i}"),
                    entradas: (0..entradas)
                        .map(|j| EntradaQuadro {
                            id: format!("e{i}-{j}"),
                            texto: "x".into(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    fn quadros_de_teste() -> Vec<Retangulo> {
        let mut v: Vec<Retangulo> = RESOLUCOES_DE_REFERENCIA
            .iter()
            .map(|(w, h)| layout_sala(*w, *h).quadro)
            .collect();
        v.push(layout_sala(0.0, 0.0).quadro);
        v
    }

    #[test]
    fn regioes_dentro_e_disjuntas() {
        for area in quadros_de_teste() {
            for n in 1..=10 {
                for entradas in 1..=8 {
                    let q = quadro_de(n, entradas);
                    let l = layout_quadro(&area, &q);
                    assert_eq!(l.regioes.len(), n);
                    assert!(area.contem(&l.titulo));
                    for (i, a) in l.regioes.iter().enumerate() {
                        assert!(area.contem(&a.area), "{area:?} n={n}");
                        assert!(disjuntos(&l.titulo, &a.area), "título x região {i}");
                        assert!(a.area.contem(&a.titulo));
                        assert_eq!(a.entradas.len(), entradas);
                        for (j, e) in a.entradas.iter().enumerate() {
                            assert!(a.area.contem(e), "entrada {j} da região {i}");
                            assert!(disjuntos(&a.titulo, e), "entrada {j} sobre o título");
                            for f in &a.entradas[j + 1..] {
                                assert!(disjuntos(e, f), "entradas da região {i}");
                            }
                        }
                        for b in &l.regioes[i + 1..] {
                            assert!(disjuntos(&a.area, &b.area), "regiões se sobrepõem");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn ordem_de_leitura() {
        for area in quadros_de_teste() {
            let q = quadro_de(7, 4);
            let l = layout_quadro(&area, &q);
            for r in &l.regioes {
                for par in r.entradas.windows(2) {
                    assert!(par[0].base() <= par[1].y + 1e-3);
                }
            }
            for par in l.regioes.windows(2) {
                let (a, b) = (&par[0].area, &par[1].area);
                let a_direita = b.x >= a.direita() - 1e-3 && (b.y - a.y).abs() < 1e-3;
                let linha_abaixo = b.y >= a.base() - 1e-3;
                assert!(a_direita || linha_abaixo, "{a:?} -> {b:?}");
            }
        }
    }

    #[test]
    fn linha_e_coluna_batem_com_as_posicoes() {
        for area in quadros_de_teste() {
            for n in 1..=7 {
                let l = layout_quadro(&area, &quadro_de(n, 2));
                for (a, b) in l.regioes.iter().zip(l.regioes.iter().skip(1)) {
                    assert_eq!(a.linha == b.linha, (a.area.y - b.area.y).abs() < 1e-3);
                    assert_eq!(a.coluna == b.coluna, (a.area.x - b.area.x).abs() < 1e-3);
                    assert!(b.linha > a.linha || (b.linha == a.linha && b.coluna == a.coluna + 1));
                }
            }
        }
    }

    #[test]
    fn colunas_conforme_a_razao() {
        let q = quadro_de(4, 1);
        let largo = Retangulo {
            x: 0.0,
            y: 0.0,
            largura: 600.0,
            altura: 200.0,
        };
        let l = layout_quadro(&largo, &q);
        assert!(
            l.regioes
                .iter()
                .all(|r| (r.area.y - l.regioes[0].area.y).abs() < 1e-3)
        );
        let estreito = Retangulo {
            x: 0.0,
            y: 0.0,
            largura: 300.0,
            altura: 200.0,
        };
        let l = layout_quadro(&estreito, &q);
        assert!((l.regioes[0].area.y - l.regioes[1].area.y).abs() < 1e-3);
        assert!((l.regioes[2].area.y - l.regioes[3].area.y).abs() < 1e-3);
        assert!(l.regioes[2].area.y > l.regioes[0].area.base() - 1e-3);
        assert!((l.regioes[0].area.x - l.regioes[2].area.x).abs() < 1e-3);
    }

    #[test]
    fn posicoes_fixas() {
        // O layout só recebe a área e o plano: não há como depender do que já foi escrito.
        let aula = minima();
        let area = layout_sala(1280.0, 720.0).quadro;
        let a = layout_quadro(&area, &aula.aula().quadro);
        let b = layout_quadro(&area, &aula.aula().quadro);
        assert_eq!(a, b);
        assert_eq!(a.regioes.len(), aula.aula().quadro.regioes.len());
    }

    #[test]
    fn quadro_vazio_nao_quebra() {
        let q = Quadro { regioes: vec![] };
        let l = layout_quadro(&layout_sala(1280.0, 720.0).quadro, &q);
        assert!(l.regioes.is_empty());
    }
}
