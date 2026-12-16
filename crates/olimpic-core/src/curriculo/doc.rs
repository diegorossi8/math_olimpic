//! Gera o bloco de tabelas de `docs/mapa-curricular.md`. Os números vêm de [`MapaValido`] e de [`super::pesos`]:
//! nada é copiado à mão. O teste `doc_do_mapa_em_dia` compara o bloco do arquivo com [`bloco_gerado`].

use std::fmt::Write as _;

use super::pesos::formatar_decimos;
use super::{Bloco, MapaValido, Topico};
use crate::identidade::{PROVAS_ALVO, prova_alvo};

/// Primeira linha do bloco gerado.
pub const MARCA_INICIO: &str =
    "<!-- início do bloco gerado por olimpic_core::curriculo::doc — não editar à mão -->";
/// Última linha do bloco gerado.
pub const MARCA_FIM: &str = "<!-- fim do bloco gerado -->";

/// Títulos das seções do bloco, na ordem em que aparecem.
pub const SECOES: [&str; 6] = [
    "### (a) Tópicos por área",
    "### (b) Peso por prova",
    "### (c) Tópicos do maior para o menor peso geral",
    "### (d) Ordem de ensino e blocos",
    "### (e) Questões da amostra por tópico",
    "### (f) Fontes",
];

/// Texto de uma célula de tabela Markdown (a barra vertical não quebra a tabela).
fn celula(texto: &str) -> String {
    texto.replace('|', "\\|").replace('\n', " ")
}

fn codigo(id: &str) -> String {
    format!("`{id}`")
}

/// `OBMEP 2025 F1 Q1`, `Canguru 2024 Q3`.
pub fn rotulo_questao(prova: &str, ano: u16, fase: Option<u8>, questao: u32) -> String {
    let sigla = prova_alvo(prova).map_or(prova, |p| p.sigla());
    match fase {
        Some(f) => format!("{sigla} {ano} F{f} Q{questao}"),
        None => format!("{sigla} {ano} Q{questao}"),
    }
}

/// `1. Números e algarismos (`aulas-numeros`)`: o rótulo do bloco `n` (0 é o primeiro) nas duas tabelas.
fn rotulo_bloco(n: usize, b: &Bloco) -> String {
    format!("{}. {} ({})", n + 1, celula(&b.nome), codigo(&b.id))
}

fn soma_aulas<'a>(topicos: impl Iterator<Item = &'a Topico>) -> (u32, usize) {
    topicos.fold((0, 0), |(p, f), t| {
        (p + t.aulas_previstas, f + t.aulas.len())
    })
}

/// O bloco Markdown completo, de [`MARCA_INICIO`] a [`MARCA_FIM`] (sem quebra de linha no fim).
pub fn bloco_gerado(mapa: &MapaValido) -> String {
    let m = mapa.mapa();
    let ordem = mapa.ordem_de_ensino();
    let mut s = String::new();
    let _ = writeln!(s, "{MARCA_INICIO}\n");

    // (a) Tópicos por área.
    let _ = writeln!(s, "{}\n", SECOES[0]);
    for area in &m.areas {
        let _ = writeln!(s, "**{}** ({})\n", celula(&area.nome), codigo(&area.id));
        let _ = writeln!(
            s,
            "| Tópico | Descrição | Pré-requisitos | Aulas previstas |\n|---|---|---|---|"
        );
        for t in m.topicos.iter().filter(|t| t.area == area.id) {
            let pre = if t.pre_requisitos.is_empty() {
                "—".to_string()
            } else {
                t.pre_requisitos
                    .iter()
                    .map(|p| codigo(p))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let _ = writeln!(
                s,
                "| {} — {} | {} | {} | {} |",
                codigo(&t.id),
                celula(&t.nome),
                celula(&t.descricao),
                pre,
                t.aulas_previstas
            );
        }
        s.push('\n');
    }

    // (b) Peso por prova, em ordem de ensino.
    let _ = writeln!(s, "{}\n", SECOES[1]);
    let cabecalho: Vec<String> = PROVAS_ALVO.iter().map(|p| celula(&p.rotulo())).collect();
    let _ = writeln!(
        s,
        "Cada célula é `questões do tópico / questões da amostra da prova (percentual)`.\n"
    );
    let _ = writeln!(s, "| Tópico | {} | Geral |", cabecalho.join(" | "));
    let _ = writeln!(s, "|---|{}---|", "---|".repeat(PROVAS_ALVO.len()));
    for t in &ordem {
        let colunas: Vec<String> = PROVAS_ALVO
            .iter()
            .map(|p| {
                let w = mapa.peso(&t.id, p.nome);
                format!(
                    "{}/{} ({})",
                    w.questoes,
                    w.total,
                    formatar_decimos(w.decimos())
                )
            })
            .collect();
        let _ = writeln!(
            s,
            "| {} | {} | {} |",
            codigo(&t.id),
            colunas.join(" | "),
            formatar_decimos(mapa.peso_geral_decimos(&t.id))
        );
    }
    s.push('\n');

    // (c) Do maior para o menor peso geral (empate pelo id).
    let _ = writeln!(s, "{}\n", SECOES[2]);
    let mut por_peso: Vec<(&Topico, u32)> = m
        .topicos
        .iter()
        .map(|t| (t, mapa.peso_geral_decimos(&t.id)))
        .collect();
    por_peso.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.id.cmp(&b.0.id)));
    let _ = writeln!(
        s,
        "| # | Tópico | Peso geral | Questões da amostra |\n|---|---|---|---|"
    );
    for (n, (t, peso)) in por_peso.iter().enumerate() {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} |",
            n + 1,
            codigo(&t.id),
            formatar_decimos(*peso),
            mapa.questoes_do_topico(&t.id).len()
        );
    }
    s.push('\n');

    // (d) Ordem de ensino e blocos.
    let _ = writeln!(s, "{}\n", SECOES[3]);
    let _ = writeln!(
        s,
        "| Bloco | Tópicos, em ordem de ensino | Aulas previstas |\n|---|---|---|"
    );
    for (n, b) in m.blocos.iter().enumerate() {
        let (previstas, _) = soma_aulas(b.topicos.iter().filter_map(|id| mapa.topico(id)));
        let _ = writeln!(
            s,
            "| {} | {} | {} |",
            rotulo_bloco(n, b),
            b.topicos
                .iter()
                .map(|t| codigo(t))
                .collect::<Vec<_>>()
                .join(", "),
            previstas
        );
    }
    let (previstas, _) = soma_aulas(m.topicos.iter());
    let _ = writeln!(
        s,
        "| **Total** | {} tópicos | {previstas} |\n",
        m.topicos.len()
    );

    // (e) Questões da amostra por tópico.
    let _ = writeln!(s, "{}\n", SECOES[4]);
    let _ = writeln!(
        s,
        "| Tópico | Questões | Lista (prova ano fase questão) |\n|---|---|---|"
    );
    for t in &ordem {
        let questoes = mapa.questoes_do_topico(&t.id);
        let mut itens: Vec<String> = questoes
            .iter()
            .map(|q| rotulo_questao(&q.fonte.prova, q.fonte.ano, q.fonte.fase, q.questao))
            .collect();
        itens.extend(t.evidencias.iter().map(|e| {
            format!(
                "evidência: {}",
                rotulo_questao(&e.prova, e.ano, e.fase, e.questao.map_or(0, u32::from))
            )
        }));
        let lista = if itens.is_empty() {
            "—".to_string()
        } else {
            itens.join(", ")
        };
        let _ = writeln!(s, "| {} | {} | {} |", codigo(&t.id), questoes.len(), lista);
    }
    s.push('\n');

    // (f) Fontes.
    let _ = writeln!(s, "{}\n", SECOES[5]);
    let _ = writeln!(
        s,
        "| Fonte | Prova | Ano | Fase | Questões | Acesso | Onde |\n|---|---|---|---|---|---|---|"
    );
    for f in &m.fontes {
        let acesso = match f.acesso {
            super::Acesso::Publico => "público",
            super::Acesso::ArquivoDoUsuario => "arquivo do usuário",
        };
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} |",
            codigo(&f.id),
            celula(&format!("{} — {}", f.prova, f.nivel)),
            f.ano,
            f.fase.map_or("—".to_string(), |x| x.to_string()),
            f.questoes,
            acesso,
            celula(&f.onde)
        );
    }
    let _ = write!(s, "\n{MARCA_FIM}");
    s
}

/// O progresso das aulas, derivado de `topicos[].aulas` do mapa: uma linha por bloco (previstas, feitas e os ids das
/// aulas) e o total. É o que `doc-mapa-curricular --progresso` imprime; o doc não guarda esse número, para que uma aula
/// nova não mude `docs/mapa-curricular.md`.
pub fn progresso(mapa: &MapaValido) -> String {
    let m = mapa.mapa();
    let mut s =
        String::from("| Bloco | Aulas previstas | Aulas feitas | Aulas |\n|---|---|---|---|\n");
    for (n, b) in m.blocos.iter().enumerate() {
        let topicos: Vec<&Topico> = b.topicos.iter().filter_map(|id| mapa.topico(id)).collect();
        let (previstas, feitas) = soma_aulas(topicos.iter().copied());
        let ids: Vec<String> = topicos
            .iter()
            .flat_map(|t| t.aulas.iter())
            .map(|a| codigo(a))
            .collect();
        let ids = if ids.is_empty() {
            "—".to_string()
        } else {
            ids.join(", ")
        };
        let _ = writeln!(
            s,
            "| {} | {previstas} | {feitas} | {ids} |",
            rotulo_bloco(n, b)
        );
    }
    let (previstas, feitas) = soma_aulas(m.topicos.iter());
    let _ = write!(s, "| **Total** | {previstas} | {feitas} | |");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curriculo::carregar;

    const MINIMO: &str = include_str!("../../tests/fixtures/curriculo/minimo.json");

    #[test]
    fn rotulos_de_questao() {
        assert_eq!(
            rotulo_questao("OBMEP", 2025, Some(1), 1),
            "OBMEP 2025 F1 Q1"
        );
        assert_eq!(
            rotulo_questao("Canguru de Matemática Brasil", 2024, None, 3),
            "Canguru 2024 Q3"
        );
    }

    #[test]
    fn bloco_do_minimo_tem_as_seis_secoes_e_os_marcadores() {
        let bloco = bloco_gerado(&carregar(MINIMO).expect("mínimo"));
        assert!(bloco.starts_with(MARCA_INICIO));
        assert!(bloco.ends_with(MARCA_FIM));
        let mut ultimo = 0;
        for titulo in SECOES {
            let pos = bloco
                .find(titulo)
                .unwrap_or_else(|| panic!("falta a seção {titulo}"));
            assert!(pos > ultimo, "seção fora de ordem: {titulo}");
            ultimo = pos;
        }
    }

    #[test]
    fn bloco_tem_os_numeros_calculados() {
        let bloco = bloco_gerado(&carregar(MINIMO).expect("mínimo"));
        // topico-a: 2/2, 2/2, 1/2, 1/2 → média de 100, 100, 50 e 50 = 75%.
        assert!(
            bloco.contains(
                "| `topico-a` | 2/2 (100,0%) | 2/2 (100,0%) | 1/2 (50,0%) | 1/2 (50,0%) | 75,0% |"
            ),
            "{bloco}"
        );
        assert!(bloco.contains("OBMEP 2025 F1 Q1"));
        assert!(bloco.contains("evidência: OBM 2019 Q3"));
    }

    #[test]
    fn progresso_do_minimo() {
        let p = progresso(&carregar(MINIMO).expect("mínimo"));
        assert!(
            p.contains("| 1. Primeiro bloco (`bloco-1`) | 3 | 1 | `aula-a` |"),
            "{p}"
        );
        assert!(
            p.contains("| 2. Segundo bloco (`bloco-2`) | 1 | 0 | — |"),
            "{p}"
        );
        assert!(p.contains("| **Total** | 4 | 1 | |"), "{p}");
    }

    #[test]
    fn bloco_gerado_nao_tem_aulas_feitas() {
        let bloco = bloco_gerado(&carregar(MINIMO).expect("mínimo"));
        assert!(!bloco.contains("Aulas feitas"), "{bloco}");
        assert!(bloco.contains("| **Total** | 3 tópicos | 4 |"), "{bloco}");
    }

    #[test]
    fn duas_chamadas_dao_o_mesmo_texto() {
        let mapa = carregar(MINIMO).expect("mínimo");
        assert_eq!(bloco_gerado(&mapa), bloco_gerado(&mapa));
    }

    #[test]
    fn celula_escapa_a_barra() {
        assert_eq!(celula("a|b\nc"), "a\\|b c");
    }
}
