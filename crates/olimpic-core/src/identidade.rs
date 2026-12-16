//! Identidade do produto: nome, subtítulo, versão e provas-alvo.

/// Nome do aplicativo.
pub const NOME_APP: &str = "Olimpic";

/// Subtítulo exibido na tela inicial.
pub const SUBTITULO: &str = "Preparatório para olimpíadas de matemática do 6º ano";

/// Versão única do workspace.
pub fn versao() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Rótulo da versão, no formato `"versão {versao}"`.
pub fn rotulo_versao() -> String {
    format!("versão {}", versao())
}

/// Título da janela, no formato `"{NOME_APP} {versao}"`.
pub fn titulo_janela() -> String {
    format!("{NOME_APP} {}", versao())
}

/// Uma prova para a qual o preparatório treina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvaAlvo {
    pub nome: &'static str,
    pub nivel: &'static str,
    /// As fases da prova (`[1, 2]` na OBMEP); vazio quando a prova tem fase única.
    pub fases: &'static [u8],
}

impl ProvaAlvo {
    /// Rótulo no formato `"nome — nível"`.
    pub fn rotulo(&self) -> String {
        format!("{} — {}", self.nome, self.nivel)
    }

    /// Sigla curta: a primeira palavra do nome (`OBMEP`, `Canguru`, `OBM`, `OPM`).
    pub fn sigla(&self) -> &'static str {
        self.nome.split_whitespace().next().unwrap_or(self.nome)
    }
}

/// Provas-alvo (mesma tabela do topo do `ROADMAP.md`).
pub const PROVAS_ALVO: [ProvaAlvo; 4] = [
    ProvaAlvo {
        nome: "OBMEP",
        nivel: "Nível 1",
        fases: &[1, 2],
    },
    ProvaAlvo {
        nome: "Canguru de Matemática Brasil",
        nivel: "Nível E",
        fases: &[],
    },
    ProvaAlvo {
        nome: "OBM",
        nivel: "Nível 1",
        fases: &[],
    },
    ProvaAlvo {
        nome: "OPM",
        nivel: "Categoria do 6º ano",
        fases: &[],
    },
];

/// Faixa de sanidade do ano da prova (não é data histórica).
pub const ANO_MIN: u16 = 1950;
pub const ANO_MAX: u16 = 2100;

/// A prova-alvo de nome `nome`, se houver.
pub fn prova_alvo(nome: &str) -> Option<&'static ProvaAlvo> {
    PROVAS_ALVO.iter().find(|p| p.nome == nome)
}

/// Campo de uma referência de prova com problema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampoProva {
    Prova,
    Nivel,
    Ano,
}

impl CampoProva {
    /// O nome do campo no JSON (`prova`, `nivel` ou `ano`), para montar o caminho do erro.
    pub fn campo(self) -> &'static str {
        match self {
            CampoProva::Prova => "prova",
            CampoProva::Nivel => "nivel",
            CampoProva::Ano => "ano",
        }
    }
}

/// Confere prova, nível e ano de uma referência a uma questão de prova (aulas e mapa curricular). Devolve um
/// problema por campo, com a mensagem em português, na ordem prova, nível e ano; vazio se está tudo certo. O nível
/// em branco não é acusado aqui (cada validador cobra o texto vazio à sua maneira).
pub fn conferir_prova(prova: &str, nivel: &str, ano: u16) -> Vec<(CampoProva, String)> {
    let mut problemas = Vec::new();
    let alvo = prova_alvo(prova);
    match alvo {
        None => {
            let nomes: Vec<_> = PROVAS_ALVO.iter().map(|p| p.nome).collect();
            problemas.push((
                CampoProva::Prova,
                format!(
                    "prova `{prova}` fora das provas-alvo; aceitas: {}",
                    nomes.join(", ")
                ),
            ));
        }
        Some(p) if !nivel.trim().is_empty() && nivel != p.nivel => problemas.push((
            CampoProva::Nivel,
            format!(
                "nível `{nivel}` não é o da prova-alvo {}; esperado: `{}`",
                p.nome, p.nivel
            ),
        )),
        Some(_) => {}
    }
    if !(ANO_MIN..=ANO_MAX).contains(&ano) {
        problemas.push((
            CampoProva::Ano,
            format!("ano {ano} fora da faixa {ANO_MIN} a {ANO_MAX}"),
        ));
    }
    problemas
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn titulo_janela_tem_nome_e_versao() {
        let titulo = titulo_janela();
        assert!(titulo.starts_with("Olimpic "));
        assert!(titulo.ends_with(versao()));
    }

    #[test]
    fn rotulo_versao_tem_a_versao() {
        let rotulo = rotulo_versao();
        assert!(rotulo.starts_with("versão "));
        assert!(rotulo.ends_with(versao()));
    }

    #[test]
    fn versao_tem_tres_partes_numericas() {
        let partes: Vec<&str> = versao().split('.').collect();
        assert_eq!(partes.len(), 3);
        assert!(
            partes
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        );
    }

    #[test]
    fn provas_alvo_sao_quatro_distintas_e_preenchidas() {
        assert_eq!(PROVAS_ALVO.len(), 4);
        let nomes: BTreeSet<&str> = PROVAS_ALVO.iter().map(|p| p.nome).collect();
        assert_eq!(nomes.len(), 4);
        assert!(
            PROVAS_ALVO
                .iter()
                .all(|p| !p.nome.is_empty() && !p.nivel.is_empty())
        );
    }

    #[test]
    fn siglas_das_provas() {
        let siglas: Vec<_> = PROVAS_ALVO.iter().map(|p| p.sigla()).collect();
        assert_eq!(siglas, ["OBMEP", "Canguru", "OBM", "OPM"]);
    }

    #[test]
    fn rotulos_das_provas() {
        assert_eq!(PROVAS_ALVO[0].rotulo(), "OBMEP — Nível 1");
        assert_eq!(
            PROVAS_ALVO[1].rotulo(),
            "Canguru de Matemática Brasil — Nível E"
        );
    }

    #[test]
    fn campo_prova_tem_o_nome_do_campo_json() {
        assert_eq!(CampoProva::Prova.campo(), "prova");
        assert_eq!(CampoProva::Nivel.campo(), "nivel");
        assert_eq!(CampoProva::Ano.campo(), "ano");
    }

    #[test]
    fn conferir_prova_aceita_a_certa() {
        assert_eq!(conferir_prova("OBMEP", "Nível 1", 2025), vec![]);
        assert_eq!(conferir_prova("OPM", "Categoria do 6º ano", 2024), vec![]);
    }

    #[test]
    fn conferir_prova_acusa_prova_nivel_e_ano() {
        let p = conferir_prova("Canguru", "Nível E", 2025);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].0, CampoProva::Prova);
        assert!(
            p[0].1
                .contains("aceitas: OBMEP, Canguru de Matemática Brasil")
        );

        let n = conferir_prova("OBM", "Nível 2", 2025);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].0, CampoProva::Nivel);
        assert!(n[0].1.contains("esperado: `Nível 1`"), "{}", n[0].1);

        let a = conferir_prova("OBM", "Nível 1", 1900);
        assert_eq!(
            a,
            vec![(
                CampoProva::Ano,
                "ano 1900 fora da faixa 1950 a 2100".to_string()
            )]
        );
    }

    #[test]
    fn conferir_prova_nivel_em_branco_nao_e_acusado_aqui() {
        assert_eq!(conferir_prova("OBM", "  ", 2025), vec![]);
        // Prova desconhecida e ano ruim juntos: dois problemas, na ordem prova, ano.
        let d = conferir_prova("X", "Nível 1", 3000);
        assert_eq!(
            d.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
            vec![CampoProva::Prova, CampoProva::Ano]
        );
    }

    #[test]
    fn so_a_obmep_tem_duas_fases() {
        assert_eq!(prova_alvo("OBMEP").map(|p| p.fases), Some(&[1u8, 2][..]));
        for nome in ["Canguru de Matemática Brasil", "OBM", "OPM"] {
            assert_eq!(prova_alvo(nome).map(|p| p.fases), Some(&[][..]), "{nome}");
        }
    }

    #[test]
    fn prova_alvo_por_nome() {
        assert_eq!(prova_alvo("OBM").map(|p| p.nivel), Some("Nível 1"));
        assert!(prova_alvo("obm").is_none());
    }
}
