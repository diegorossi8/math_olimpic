//! A trilha em texto, pronta para a tela de estudo: o resumo, a próxima aula, a instrução e a lista de blocos,
//! tópicos e aulas. Todos os textos da trilha moram aqui (nenhum no app).

use std::collections::BTreeMap;

use super::{ProgressoDaTrilha, SituacaoDaAula, Trilha};
use crate::curriculo::{MapaValido, Topico};

/// O que a trilha diz quando todas as aulas estão dominadas.
pub const TRILHA_CONCLUIDA: &str =
    "Todas as aulas da trilha foram dominadas. Continue com a revisão do caderno e os simulados.";
/// Como a aula da vez começa.
pub const COMO_COMECAR: &str = "Para começar a aula, arraste um aluno até uma carteira.";

/// Quanto de um total já foi feito (aulas dominadas, tópicos dominados, cobertura da turma): o número por trás de uma
/// barra de progresso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progresso {
    pub feitos: u32,
    pub total: u32,
}

impl Progresso {
    /// A fração de 0 a 1 (0 se o total é 0).
    pub fn fracao(self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.feitos as f32 / self.total as f32
        }
    }
}

/// A situação de uma aula na lista, só o que o selo da linha precisa (a [`SituacaoDaAula`] sem os detalhes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoNaLista {
    Dominada,
    Liberada,
    Bloqueada,
}

impl From<&SituacaoDaAula> for SituacaoNaLista {
    fn from(s: &SituacaoDaAula) -> Self {
        match s {
            SituacaoDaAula::Dominada { .. } => Self::Dominada,
            SituacaoDaAula::Liberada { .. } => Self::Liberada,
            SituacaoDaAula::BloqueadaPorTopico { .. }
            | SituacaoDaAula::BloqueadaPelaAnterior { .. } => Self::Bloqueada,
        }
    }
}

/// Uma aula na lista da trilha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AulaDaTrilha {
    pub id: String,
    /// Dominada, liberada ou bloqueada: o selo da linha.
    pub situacao: SituacaoNaLista,
    /// O texto da linha: título, situação e, na aula da vez, a marca.
    pub rotulo: String,
    /// Dominada ou liberada: o aluno pode escolhê-la.
    pub escolhivel: bool,
    /// É a aula da vez (a escolhida ou a próxima).
    pub da_vez: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicoDaTrilha {
    pub cabecalho: String,
    pub aulas: Vec<AulaDaTrilha>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlocoDaTrilha {
    pub titulo: String,
    pub topicos: Vec<TopicoDaTrilha>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoTrilha {
    pub resumo: String,
    /// As aulas dominadas sobre o total: a barra do resumo.
    pub progresso: Progresso,
    pub proxima: String,
    pub instrucao: &'static str,
    pub blocos: Vec<BlocoDaTrilha>,
}

fn titulo<'a>(titulos: &'a BTreeMap<String, String>, id: &'a str) -> &'a str {
    titulos.get(id).map_or(id, String::as_str)
}

fn cabecalho_do_topico(trilha: &Trilha, mapa: &MapaValido, topico: &Topico) -> String {
    let progresso = trilha.progresso();
    if progresso.topico_dominado(topico) {
        return format!("{} — dominado", topico.nome);
    }
    let falta = progresso.pre_requisitos_faltando(mapa, topico);
    if falta.is_empty() {
        return format!("{} — liberado", topico.nome);
    }
    let nomes: Vec<&str> = falta.iter().map(|id| mapa.nome_do_topico(id)).collect();
    format!(
        "{} — bloqueado: domine antes {}",
        topico.nome,
        nomes.join(", ")
    )
}

fn rotulo_da_aula(nome: &str, situacao: &SituacaoDaAula) -> String {
    match situacao {
        SituacaoDaAula::Dominada { em } => format!("{nome} — dominada em {em}"),
        SituacaoDaAula::Liberada {
            melhor: Some((acertos, total)),
            ..
        } => format!(
            "{nome} — melhor resultado: {acertos} de {total} nos itens de saída; refaça para dominar"
        ),
        SituacaoDaAula::Liberada { melhor: None, .. } => format!("{nome} — ainda não feita"),
        SituacaoDaAula::BloqueadaPorTopico { .. }
        | SituacaoDaAula::BloqueadaPelaAnterior { .. } => {
            format!("{nome} — bloqueada")
        }
    }
}

/// Os tópicos e as aulas dominados do `progresso` sobre o `mapa`: a contagem de que o texto do resumo e a barra saem.
fn contagem(progresso: &ProgressoDaTrilha, mapa: &MapaValido) -> (Progresso, Progresso) {
    let todas = mapa.aulas_em_ordem();
    let dominadas = todas
        .iter()
        .filter(|(_, a)| progresso.aula_dominada(a))
        .count();
    let conta = |feitos: usize, total: usize| Progresso {
        feitos: feitos as u32,
        total: total as u32,
    };
    (
        conta(
            progresso.topicos_dominados(mapa).len(),
            mapa.mapa().topicos.len(),
        ),
        conta(dominadas, todas.len()),
    )
}

/// As aulas dominadas sobre o total (a barra do resumo e a do cartão da turma): a mesma conta de [`linha_do_resumo`].
pub fn progresso_do_resumo(progresso: &ProgressoDaTrilha, mapa: &MapaValido) -> Progresso {
    contagem(progresso, mapa).1
}

/// "Tópicos dominados: 2 de 36 · Aulas dominadas: 2 de 50": o resumo do `progresso` sobre o `mapa` (usado pela trilha
/// e pelo cartão da turma).
pub fn linha_do_resumo(progresso: &ProgressoDaTrilha, mapa: &MapaValido) -> String {
    let (topicos, aulas) = contagem(progresso, mapa);
    format!(
        "Tópicos dominados: {} de {} · Aulas dominadas: {} de {}",
        topicos.feitos, topicos.total, aulas.feitos, aulas.total
    )
}

/// "Aula escolhida: …", "Próxima aula: …" ou [`TRILHA_CONCLUIDA`]: a aula da vez da `trilha` (usado pela trilha e
/// pelo cartão da turma).
pub fn linha_da_proxima(
    trilha: &Trilha,
    mapa: &MapaValido,
    titulos: &BTreeMap<String, String>,
) -> String {
    match (trilha.aula_da_vez(mapa), trilha.escolhida()) {
        (None, _) => TRILHA_CONCLUIDA.to_owned(),
        (Some(a), Some(_)) => format!("Aula escolhida: {}", titulo(titulos, a)),
        (Some(a), None) => format!("Próxima aula: {}", titulo(titulos, a)),
    }
}

/// A trilha para a tela. `titulos` é o id da aula → título (ver `catalogo::titulos_das_aulas`); sem título, o id.
pub fn visao(
    trilha: &Trilha,
    mapa: &MapaValido,
    titulos: &BTreeMap<String, String>,
) -> VisaoTrilha {
    let progresso = trilha.progresso();
    let resumo = linha_do_resumo(progresso, mapa);
    let dominadas = progresso_do_resumo(progresso, mapa);
    let da_vez = trilha.aula_da_vez(mapa);
    let proxima = linha_da_proxima(trilha, mapa, titulos);

    let blocos = mapa
        .mapa()
        .blocos
        .iter()
        .enumerate()
        .map(|(i, bloco)| BlocoDaTrilha {
            titulo: format!("{}. {}", i + 1, bloco.nome),
            topicos: bloco
                .topicos
                .iter()
                .filter_map(|id| mapa.topico(id))
                .map(|t| TopicoDaTrilha {
                    cabecalho: cabecalho_do_topico(trilha, mapa, t),
                    aulas: t
                        .aulas
                        .iter()
                        .filter_map(|id| {
                            let situacao = progresso.situacao(mapa, id)?;
                            let eh_da_vez = da_vez == Some(id.as_str());
                            let mut rotulo = rotulo_da_aula(titulo(titulos, id), &situacao);
                            if eh_da_vez {
                                rotulo.push_str(if trilha.escolhida().is_some() {
                                    " · escolhida"
                                } else {
                                    " · próxima aula"
                                });
                            }
                            Some(AulaDaTrilha {
                                id: id.clone(),
                                situacao: SituacaoNaLista::from(&situacao),
                                rotulo,
                                escolhivel: situacao.escolhivel(),
                                da_vez: eh_da_vez,
                            })
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();

    VisaoTrilha {
        resumo,
        progresso: dominadas,
        proxima,
        instrucao: COMO_COMECAR,
        blocos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::atendimento::Dominio;
    use crate::teste_aux::{concluida, dia, mapa_minimo};

    fn titulos() -> BTreeMap<String, String> {
        BTreeMap::from([("aula-a".to_owned(), "Aula A".to_owned())])
    }

    fn aula_a(v: &VisaoTrilha) -> &AulaDaTrilha {
        &v.blocos[0].topicos[0].aulas[0]
    }

    #[test]
    fn visao_vazia_textos_exatos() {
        let v = visao(&Trilha::default(), &mapa_minimo(), &titulos());
        assert_eq!(
            v.resumo,
            "Tópicos dominados: 0 de 3 · Aulas dominadas: 0 de 1"
        );
        assert_eq!(v.proxima, "Próxima aula: Aula A");
        assert_eq!(
            v.instrucao,
            "Para começar a aula, arraste um aluno até uma carteira."
        );
        assert_eq!(v.blocos[0].titulo, "1. Primeiro bloco");
        assert_eq!(v.blocos[1].titulo, "2. Segundo bloco");
        assert_eq!(v.blocos[0].topicos[0].cabecalho, "Tópico A — liberado");
        assert_eq!(
            v.blocos[0].topicos[1].cabecalho,
            "Tópico B — bloqueado: domine antes Tópico A"
        );
        let a = aula_a(&v);
        assert_eq!(a.rotulo, "Aula A — ainda não feita · próxima aula");
        assert!(a.escolhivel && a.da_vez);
        assert!(v.blocos[0].topicos[1].aulas.is_empty());
    }

    #[test]
    fn visao_com_tentativa_e_com_dominio() {
        let mapa = mapa_minimo();
        let mut t = Trilha::nova(ProgressoDaTrilha::default());
        t.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(4),
        );
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(
            aula_a(&v).rotulo,
            "Aula A — melhor resultado: 1 de 3 nos itens de saída; refaça para dominar · próxima aula"
        );
        t.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(aula_a(&v).rotulo, "Aula A — dominada em 05/12/2026");
        assert!(aula_a(&v).escolhivel && !aula_a(&v).da_vez);
        assert_eq!(v.blocos[0].topicos[0].cabecalho, "Tópico A — dominado");
        assert_eq!(v.blocos[0].topicos[1].cabecalho, "Tópico B — liberado");
        assert_eq!(v.proxima, TRILHA_CONCLUIDA);
        assert_eq!(
            v.resumo,
            "Tópicos dominados: 1 de 3 · Aulas dominadas: 1 de 1"
        );
    }

    #[test]
    fn cabecalho_com_mais_de_um_pre_requisito_faltando() {
        let mut dados = mapa_minimo().mapa().clone();
        dados.topicos[2].pre_requisitos = vec!["topico-a".into(), "topico-b".into()];
        let mapa = MapaValido::novo(dados).expect("C depende de A e de B");
        let v = visao(&Trilha::default(), &mapa, &titulos());
        assert_eq!(
            v.blocos[1].topicos[0].cabecalho,
            "Tópico C — bloqueado: domine antes Tópico A, Tópico B"
        );
        // Com A dominado, só B continua faltando.
        let mut t = Trilha::default();
        t.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(
            v.blocos[1].topicos[0].cabecalho,
            "Tópico C — bloqueado: domine antes Tópico B"
        );
    }

    #[test]
    fn progresso_bate_com_a_linha_do_resumo() {
        let mapa = mapa_minimo();
        let mut t = Trilha::default();
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(
            v.progresso,
            Progresso {
                feitos: 0,
                total: 1
            }
        );
        assert_eq!(v.progresso.fracao(), 0.0);
        t.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(
            v.progresso,
            Progresso {
                feitos: 1,
                total: 1
            }
        );
        assert_eq!(v.progresso.fracao(), 1.0);
        assert!(v.resumo.ends_with("Aulas dominadas: 1 de 1"));
        // A mesma conta, em números de 50 aulas: 2 de 50 é 4%.
        let dois = Progresso {
            feitos: 2,
            total: 50,
        };
        assert!((dois.fracao() - 0.04).abs() < 1e-6);
        assert_eq!(
            Progresso {
                feitos: 0,
                total: 0
            }
            .fracao(),
            0.0
        );
    }

    #[test]
    fn situacao_na_lista_de_cada_situacao() {
        let mapa = mapa_minimo();
        let mut t = Trilha::default();
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(aula_a(&v).situacao, SituacaoNaLista::Liberada);
        t.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(aula_a(&v).situacao, SituacaoNaLista::Dominada);
        for s in [
            SituacaoDaAula::BloqueadaPorTopico { falta: vec![] },
            SituacaoDaAula::BloqueadaPelaAnterior {
                anterior: "x".into(),
            },
        ] {
            assert_eq!(SituacaoNaLista::from(&s), SituacaoNaLista::Bloqueada);
        }
    }

    #[test]
    fn visao_com_escolha() {
        let mapa = mapa_minimo();
        let mut t = Trilha::default();
        t.escolher(&mapa, "aula-a").unwrap();
        let v = visao(&t, &mapa, &titulos());
        assert_eq!(v.proxima, "Aula escolhida: Aula A");
        assert_eq!(aula_a(&v).rotulo, "Aula A — ainda não feita · escolhida");
    }

    #[test]
    fn titulo_ausente_usa_o_id() {
        let v = visao(&Trilha::default(), &mapa_minimo(), &BTreeMap::new());
        assert_eq!(v.proxima, "Próxima aula: aula-a");
        assert_eq!(aula_a(&v).rotulo, "aula-a — ainda não feita · próxima aula");
    }
}
