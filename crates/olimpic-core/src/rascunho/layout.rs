//! Onde o rascunho aparece na sala. Regra pura, escolhida só pelo tamanho da tela ([`layout_rascunho`]):
//!
//! - **Lado a lado** (painel largo): o painel da pergunta se divide em pergunta à esquerda e folha à direita.
//! - **Empilhado** (painel alto e estreito): a pergunta em cima e a folha embaixo.
//! - **Frente** (painel baixo demais, como na tela mínima): a folha cobre a faixa da parede (lousa e professor).
//!   A pergunta continua no painel; fechar o rascunho mostra a lousa de novo.
//!
//! O botão de abrir/fechar o rascunho fica **sempre no mesmo lugar**: no canto superior direito do painel, numa coluna
//! com a largura de um botão da faixa da aula. Nos modos lado a lado e empilhado, as outras ferramentas ficam na
//! mesma coluna, logo abaixo; no modo frente, numa coluna à direita da folha.

use crate::sala::{LARGURA_ALTERNATIVA_MIN, LARGURA_BOTAO_AULA_MAX, LayoutSala, Retangulo};

/// Quantas ferramentas há além do botão de abrir/fechar: borracha/caneta, desfazer e limpar tudo.
pub const FERRAMENTAS: usize = 3;
/// Menor largura da folha.
pub const FOLHA_LARGURA_MIN: f32 = 200.0;
/// Menor altura da folha.
pub const FOLHA_ALTURA_MIN: f32 = 100.0;
/// Menor altura da pergunta no modo empilhado.
pub const PERGUNTA_ALTURA_MIN: f32 = 80.0;
/// Parte da largura que a pergunta ocupa no modo lado a lado.
pub const PROPORCAO_PERGUNTA_LADO: f32 = 0.45;
/// Parte da altura que a pergunta ocupa no modo empilhado.
pub const PROPORCAO_PERGUNTA_EMPILHADO: f32 = 0.4;

/// Recuo da folha dentro da região do modo frente: cobre a borda de 2 pt e o arredondamento de 8 pt dela, que o app
/// pinta por cima da folha.
pub const RECUO_BORDA_FRENTE: f32 = 3.0;

/// Onde a folha aparece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoRascunho {
    LadoALado,
    Empilhado,
    Frente,
}

/// A geometria do rascunho, em coordenadas da sala.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRascunho {
    pub modo: ModoRascunho,
    /// Abrir/fechar o rascunho: sempre no canto superior direito do painel.
    pub alternar: Retangulo,
    /// A pergunta com o rascunho fechado (o painel sem a coluna).
    pub pergunta_fechado: Retangulo,
    /// A pergunta com o rascunho aberto.
    pub pergunta_aberto: Retangulo,
    /// No modo frente, a área (com fundo e borda) que cobre a parede. Nos outros modos é só o menor retângulo que
    /// contém a folha e a coluna de ferramentas: não é desenhada e pode passar por trás da pergunta.
    pub regiao: Retangulo,
    pub folha: Retangulo,
    /// Borracha/caneta, desfazer e limpar tudo.
    pub ferramentas: [Retangulo; FERRAMENTAS],
}

/// Pilha de ferramentas de largura `largura` a partir de `(x, y)`, separadas por `vao`.
fn pilha(x: f32, y: f32, largura: f32, altura: f32, vao: f32) -> [Retangulo; FERRAMENTAS] {
    std::array::from_fn(|i| Retangulo {
        x,
        y: y + i as f32 * (altura + vao),
        largura,
        altura,
    })
}

/// Menor retângulo que contém a folha e as ferramentas.
fn uniao_com_coluna(folha: &Retangulo, ferramentas: &[Retangulo; FERRAMENTAS]) -> Retangulo {
    ferramentas.iter().fold(*folha, |u, f| u.uniao(f))
}

/// Calcula onde o rascunho aparece na sala `l`.
pub fn layout_rascunho(l: &LayoutSala) -> LayoutRascunho {
    let painel = l.painel;
    let vao = l.margem() / 2.0;
    let alt = l.botoes_aula[0].altura;
    let col = l.botoes_aula[0].largura.min(LARGURA_BOTAO_AULA_MAX);

    let coluna_x = painel.direita() - vao - col;
    let altura_botao = alt.min(painel.altura);
    let alternar = Retangulo {
        x: coluna_x,
        y: painel.y + ((painel.altura - altura_botao) / 2.0).clamp(0.0, vao),
        largura: col,
        altura: altura_botao,
    };
    let esq = Retangulo {
        x: painel.x,
        y: painel.y,
        largura: coluna_x - vao - painel.x,
        altura: painel.altura,
    };
    let ferramentas_na_coluna = pilha(coluna_x, alternar.base() + vao, col, altura_botao, vao);
    let interno = painel.altura - 2.0 * vao;
    let cabem = 4.0 * alt + 3.0 * vao <= interno;

    let lado_a_lado = cabem
        && PROPORCAO_PERGUNTA_LADO * esq.largura >= LARGURA_ALTERNATIVA_MIN
        && (1.0 - PROPORCAO_PERGUNTA_LADO) * esq.largura - vao >= FOLHA_LARGURA_MIN
        && interno >= FOLHA_ALTURA_MIN;
    let empilhado = cabem
        && esq.largura - vao >= LARGURA_ALTERNATIVA_MIN.max(FOLHA_LARGURA_MIN)
        && interno >= PERGUNTA_ALTURA_MIN + vao + FOLHA_ALTURA_MIN;

    let modo = match (esq.largura >= esq.altura, lado_a_lado, empilhado) {
        (true, true, _) | (false, true, false) => ModoRascunho::LadoALado,
        (_, _, true) => ModoRascunho::Empilhado,
        _ => ModoRascunho::Frente,
    };

    let (pergunta_aberto, folha, ferramentas, regiao) = match modo {
        ModoRascunho::LadoALado => {
            let largura_pergunta = PROPORCAO_PERGUNTA_LADO * esq.largura;
            let pergunta = Retangulo {
                largura: largura_pergunta,
                ..esq
            };
            let folha = Retangulo {
                x: esq.x + largura_pergunta + vao,
                y: painel.y + vao,
                largura: esq.largura - largura_pergunta - vao,
                altura: interno,
            };
            let regiao = uniao_com_coluna(&folha, &ferramentas_na_coluna);
            (pergunta, folha, ferramentas_na_coluna, regiao)
        }
        ModoRascunho::Empilhado => {
            // A pergunta em cima, a folha embaixo; a folha nunca fica menor que o mínimo.
            let altura_pergunta = (PROPORCAO_PERGUNTA_EMPILHADO * interno)
                .max(PERGUNTA_ALTURA_MIN)
                .min(interno - vao - FOLHA_ALTURA_MIN);
            let pergunta = Retangulo {
                altura: vao + altura_pergunta,
                ..esq
            };
            let folha = Retangulo {
                x: esq.x + vao,
                y: pergunta.base() + vao,
                largura: esq.largura - vao,
                altura: painel.base() - vao - (pergunta.base() + vao),
            };
            let regiao = uniao_com_coluna(&folha, &ferramentas_na_coluna);
            (pergunta, folha, ferramentas_na_coluna, regiao)
        }
        ModoRascunho::Frente => {
            let margem = l.margem();
            let regiao = Retangulo {
                x: margem,
                y: l.lousa.y,
                largura: l.tela.largura - 2.0 * margem,
                altura: l.lousa.altura,
            };
            // A região já tem fundo e borda: a folha ocupa tudo, menos a coluna das ferramentas à direita e o recuo
            // `RECUO_BORDA_FRENTE` (a borda arredondada da região, pintada depois da folha, não fica coberta).
            let ferramentas = pilha(
                regiao.direita() - col,
                regiao.y + vao,
                col,
                altura_botao,
                vao,
            );
            let folha = Retangulo {
                x: regiao.x + RECUO_BORDA_FRENTE,
                y: regiao.y + RECUO_BORDA_FRENTE,
                largura: ferramentas[0].x - vao - regiao.x - RECUO_BORDA_FRENTE,
                altura: regiao.altura - 2.0 * RECUO_BORDA_FRENTE,
            };
            (esq, folha, ferramentas, regiao)
        }
    };

    LayoutRascunho {
        modo,
        alternar,
        pergunta_fechado: esq,
        pergunta_aberto,
        regiao,
        folha,
        ferramentas,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sala::{layout_sala, telas_testadas};

    fn layout_em(w: f32, h: f32) -> (LayoutSala, LayoutRascunho) {
        let l = layout_sala(w, h);
        let r = layout_rascunho(&l);
        (l, r)
    }

    #[test]
    fn modo_por_tela() {
        use ModoRascunho::{Empilhado, Frente, LadoALado};
        // Telas de referência e a mínima, e depois algumas extras (largura, altura, modo, folha aproximada).
        let esperado: [(f32, f32, ModoRascunho, f32, f32); 14] = [
            (1280.0, 720.0, LadoALado, 580.0, 271.0),
            (1366.0, 768.0, LadoALado, 625.0, 289.0),
            (1920.0, 1080.0, LadoALado, 916.0, 434.0),
            (2560.0, 1440.0, LadoALado, 1253.0, 620.0),
            (1280.0, 1024.0, LadoALado, 568.0, 405.0),
            (3840.0, 1080.0, LadoALado, 1972.0, 434.0),
            (720.0, 1280.0, Empilhado, 500.0, 301.0),
            (320.0, 360.0, Frente, 201.0, 114.0),
            (800.0, 600.0, LadoALado, 321.0, 158.0),
            (1024.0, 600.0, LadoALado, 463.0, 226.0),
            (412.0, 915.0, Empilhado, 254.0, 192.0),
            (360.0, 640.0, Empilhado, 222.0, 117.0),
            (640.0, 360.0, Frente, 449.0, 114.0),
            (1000.0, 360.0, Frente, 843.0, 114.0),
        ];
        // As 8 telas de `telas_testadas()` estão na tabela.
        for (w, h) in telas_testadas() {
            assert!(esperado.iter().any(|e| (e.0, e.1) == (w, h)), "{w}x{h}");
        }
        for (w, h, modo, largura, altura) in esperado {
            let (_, r) = layout_em(w, h);
            assert_eq!(r.modo, modo, "{w}x{h}");
            assert!((r.folha.largura - largura).abs() < 1.0, "{w}x{h}: {r:?}");
            assert!((r.folha.altura - altura).abs() < 1.0, "{w}x{h}: {r:?}");
        }
    }

    fn disjuntos(rs: &[Retangulo], tela: (f32, f32)) {
        for (i, a) in rs.iter().enumerate() {
            for b in &rs[i + 1..] {
                assert!(!a.sobrepoe(b), "{a:?} cobre {b:?} em {tela:?}");
            }
        }
    }

    fn confere(l: &LayoutSala, r: &LayoutRascunho, tela: (f32, f32)) {
        let ctx = format!("{tela:?}: {r:?}");
        // O botão de abrir/fechar fica no painel, sem cobrir a pergunta.
        assert!(l.painel.contem(&r.alternar), "{ctx}");
        assert!(!r.alternar.sobrepoe(&r.pergunta_fechado), "{ctx}");
        assert!(!r.alternar.sobrepoe(&r.pergunta_aberto), "{ctx}");
        assert!(l.painel.contem(&r.pergunta_fechado), "{ctx}");
        assert!(r.pergunta_fechado.contem(&r.pergunta_aberto), "{ctx}");
        assert!(
            r.pergunta_aberto.largura >= LARGURA_ALTERNATIVA_MIN,
            "{ctx}"
        );
        // Folha e ferramentas dentro da região, disjuntas, com os botões do tamanho do `alternar`.
        assert!(r.regiao.contem(&r.folha), "{ctx}");
        let mut pecas = vec![r.folha];
        for f in &r.ferramentas {
            assert!(r.regiao.contem(f), "{ctx}");
            assert_eq!(f.largura, r.alternar.largura, "{ctx}");
            assert_eq!(f.altura, r.alternar.altura, "{ctx}");
            pecas.push(*f);
        }
        disjuntos(&pecas, tela);
        assert!(r.folha.largura >= FOLHA_LARGURA_MIN, "{ctx}");
        assert!(r.folha.altura >= FOLHA_ALTURA_MIN, "{ctx}");
        match r.modo {
            ModoRascunho::LadoALado | ModoRascunho::Empilhado => {
                assert!(l.painel.contem(&r.regiao), "{ctx}");
                // A `regiao` é o menor retângulo que contém a folha e a coluna; no modo empilhado ele passa por
                // trás da pergunta (que fica em cima da folha, à esquerda da coluna). O que não pode cobrir a
                // pergunta são a folha e as ferramentas.
                for peca in std::iter::once(&r.folha).chain(&r.ferramentas) {
                    assert!(!peca.sobrepoe(&r.pergunta_aberto), "{ctx}");
                }
                // As ferramentas ficam abaixo do `alternar`, sem cobri-lo.
                for f in &r.ferramentas {
                    assert!(!f.sobrepoe(&r.alternar), "{ctx}");
                }
            }
            ModoRascunho::Frente => {
                assert!(l.frente.contem(&r.regiao), "{ctx}");
                for outro in [l.faixa_aula, l.painel, l.aviso, l.botao_caderno] {
                    assert!(!r.regiao.sobrepoe(&outro), "{ctx}");
                }
                assert_eq!(r.pergunta_aberto, r.pergunta_fechado, "{ctx}");
                // A folha recua da borda arredondada da região (que o app pinta por cima dela).
                assert_eq!(r.folha.x, r.regiao.x + RECUO_BORDA_FRENTE, "{ctx}");
                assert_eq!(r.folha.y, r.regiao.y + RECUO_BORDA_FRENTE, "{ctx}");
                assert_eq!(
                    r.folha.base(),
                    r.regiao.base() - RECUO_BORDA_FRENTE,
                    "{ctx}"
                );
            }
        }
        // Tudo dentro da tela.
        for peca in [
            r.alternar,
            r.pergunta_fechado,
            r.pergunta_aberto,
            r.regiao,
            r.folha,
        ] {
            assert!(l.tela.contem(&peca), "{ctx}");
        }
        for f in &r.ferramentas {
            assert!(l.tela.contem(f), "{ctx}");
        }
    }

    #[test]
    fn invariantes_em_varredura() {
        let mut telas = telas_testadas();
        let mut w = 320.0;
        while w <= 3840.0 {
            let mut h = 360.0;
            while h <= 1440.0 {
                telas.push((w, h));
                h += 40.0;
            }
            w += 40.0;
        }
        for (w, h) in telas {
            let (l, r) = layout_em(w, h);
            confere(&l, &r, (w, h));
        }
    }

    #[test]
    fn layout_deterministico() {
        for (w, h) in telas_testadas() {
            assert_eq!(layout_em(w, h).1, layout_em(w, h).1);
        }
    }
}
