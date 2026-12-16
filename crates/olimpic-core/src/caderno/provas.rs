//! As questões de prova e de treino no caderno de erros (metodologia 6.2): quando uma questão entra, quem assina a
//! página e o que vai em cada campo. Só regras e textos; quem grava é a regência, e a data de hoje entra de fora.
//!
//! - **Chave:** `(aluno, ID_DO_BANCO, id da questão)`. O id da questão é único no banco inteiro, então a mesma questão
//!   errada num simulado e depois num treino é a mesma página.
//! - **Quando entra:** objetiva com [`Acerto::Errado`]; discursiva com ao menos um critério
//!   [`SituacaoCriterio::NaoCumprido`] (resposta final errada ou justificativa marcada "não cumpri"). Em branco e
//!   pendente **não** entram: só entram questões cujo erro revela algo (metodologia 6.2), e na OPM o aluno deixa 2 de
//!   7 em branco de propósito.
//! - **Diagnóstico:** objetiva, o erro previsto da alternativa marcada (ou nenhum). Discursiva, os erros da questão em
//!   [`ResultadoDiscursivo::erros`]: o 1º é o `erro` da página e os outros vão em `outros_erros`.
//! - **Resposta dada e certa:** objetiva, o rótulo da alternativa ("B) 84"). Discursiva, só os itens com resposta
//!   final, juntos com " · " ("a) 36 · c) em branco"); sem nenhum, [`SO_JUSTIFICATIVA`].
//! - **Quem assina:** o aluno em foco ([`crate::turma::AlunoEmFoco`]); [`ALUNO_SEM_CARTEIRA`] é a assinatura antiga, de
//!   antes do item 14.

use super::{NovoErro, Origem};
use crate::alunos::{Aluno, IdAluno};
use crate::aula::ErroPrevisto;
use crate::avaliacao::{resposta_certa_de, rotulo_da_alternativa};
use crate::banco::{Estilo, Gabarito, Questao};
use crate::curriculo::MapaValido;
use crate::discursiva::visao::{resposta_do_item, rubrica};
use crate::discursiva::{ResultadoDiscursivo, ResultadoQuestaoDiscursiva, SituacaoCriterio};
use crate::prova::{Acerto, Modo, Resultado};

/// O `aula_id` das questões do banco no caderno (nenhuma aula pode ter este id).
pub const ID_DO_BANCO: &str = "banco";
/// A assinatura antiga das páginas feitas sem ninguém sentado, de antes do item 14 (hoje assina o aluno em foco).
pub const ALUNO_SEM_CARTEIRA: &str = "Aluno";
/// A resposta dada e a certa de uma questão discursiva que não tem nenhum item com resposta final.
pub const SO_JUSTIFICATIVA: &str = "só justificativa, no papel";

/// Em que prova os erros aconteceram. A mesma identidade serve ao caderno (que lê `aluno`, `origem` e `titulo`) e ao
/// histórico de provas (que guarda também `lista` e `topico`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvaFeita<'a> {
    /// O nome do aluno no dia da prova.
    pub aluno: &'a str,
    /// O id do aluno (regra R1).
    pub aluno_id: Option<IdAluno>,
    pub origem: Origem,
    /// O título da prova: o da lista do simulado, ou [`titulo_do_treino`].
    pub titulo: &'a str,
    /// O id da lista do simulado (`None` no treino).
    pub lista: Option<&'a str>,
    /// O tópico pedido no treino (`None`: todos, e sempre no simulado).
    pub topico: Option<&'a str>,
}

impl<'a> ProvaFeita<'a> {
    /// A prova feita no `modo`, assinada por `aluno`, com o `titulo` das páginas; sem lista nem tópico.
    pub fn nova(aluno: &'a Aluno, modo: Modo, titulo: &'a str) -> Self {
        ProvaFeita {
            aluno: &aluno.nome,
            aluno_id: Some(aluno.id),
            origem: Origem::de_modo(modo),
            titulo,
            lista: None,
            topico: None,
        }
    }

    /// Esta prova é o simulado da lista `lista`.
    pub fn da_lista(self, lista: &'a str) -> Self {
        ProvaFeita {
            lista: Some(lista),
            ..self
        }
    }

    /// Este treino foi pedido só do `topico` (ou de todos, com `None`).
    pub fn do_topico(self, topico: Option<&'a str>) -> Self {
        ProvaFeita { topico, ..self }
    }
}

impl Origem {
    /// A origem das questões de uma prova feita no `modo`.
    pub fn de_modo(modo: Modo) -> Origem {
        match modo {
            Modo::Simulado => Origem::Simulado,
            Modo::Treino => Origem::Treino,
        }
    }
}

/// O título das páginas de um treino do `estilo`: "Treino — OPM — 6º e 7º anos".
pub fn titulo_do_treino(estilo: Estilo) -> String {
    format!("Treino — {}", estilo.formato().rotulo)
}

/// As questões da prova objetiva que vão para o caderno (índices, na ordem da prova): as erradas.
pub fn questoes_para_o_caderno_objetiva(r: &Resultado) -> Vec<usize> {
    indices_onde(r.questoes.iter().map(|q| q.acerto == Acerto::Errado))
}

/// As questões da prova discursiva que vão para o caderno (índices, na ordem da prova): as que têm ao menos um
/// critério não cumprido.
pub fn questoes_para_o_caderno_discursiva(r: &ResultadoDiscursivo) -> Vec<usize> {
    indices_onde(r.questoes.iter().map(tem_criterio_nao_cumprido))
}

fn indices_onde(entra: impl Iterator<Item = bool>) -> Vec<usize> {
    entra
        .enumerate()
        .filter_map(|(i, entra)| entra.then_some(i))
        .collect()
}

fn tem_criterio_nao_cumprido(q: &ResultadoQuestaoDiscursiva) -> bool {
    q.itens
        .iter()
        .flat_map(|i| &i.criterios)
        .any(|c| c.situacao == SituacaoCriterio::NaoCumprido)
}

/// As páginas das questões erradas de uma prova objetiva (`questoes` na ordem da prova).
pub fn erros_da_prova_objetiva(
    r: &Resultado,
    questoes: &[Questao],
    feita: &ProvaFeita,
    mapa: &MapaValido,
) -> Vec<NovoErro> {
    let mut paginas = Vec::new();
    for i in questoes_para_o_caderno_objetiva(r) {
        let (Some(q), Some(rq)) = (questoes.get(i), r.questoes.get(i)) else {
            continue;
        };
        let Gabarito::Objetiva(m) = &q.gabarito else {
            continue;
        };
        let dada = rq
            .resposta
            .map_or_else(String::new, |letra| rotulo_da_alternativa(m, letra));
        let erros = rq
            .erro
            .as_deref()
            .and_then(|id| q.erro_previsto(id))
            .cloned()
            .into_iter()
            .collect();
        paginas.push(pagina(
            q,
            feita,
            mapa,
            dada,
            rotulo_da_alternativa(m, rq.correta),
            erros,
        ));
    }
    paginas
}

/// As páginas das questões de uma prova discursiva com critério não cumprido (`questoes` na ordem da prova).
pub fn erros_da_prova_discursiva(
    r: &ResultadoDiscursivo,
    questoes: &[Questao],
    feita: &ProvaFeita,
    mapa: &MapaValido,
) -> Vec<NovoErro> {
    let revelados = r.erros();
    let mut paginas = Vec::new();
    for i in questoes_para_o_caderno_discursiva(r) {
        let (Some(q), Some(rq)) = (questoes.get(i), r.questoes.get(i)) else {
            continue;
        };
        let erros = revelados
            .iter()
            .filter(|e| e.questao == rq.id)
            .filter_map(|e| q.erro_previsto(&e.erro))
            .cloned()
            .collect();
        let (dada, certa) = respostas_dos_itens(q, rq);
        paginas.push(pagina(q, feita, mapa, dada, certa, erros));
    }
    paginas
}

/// A resposta dada e a certa dos itens com resposta final, juntas com " · ".
fn respostas_dos_itens(q: &Questao, rq: &ResultadoQuestaoDiscursiva) -> (String, String) {
    let mut dadas = Vec::new();
    let mut certas = Vec::new();
    for (item, resultado) in rubrica(q).iter().zip(&rq.itens) {
        let Some(gabarito) = &item.resposta else {
            continue;
        };
        let dada = resposta_do_item(resultado.resposta.as_ref(), gabarito);
        dadas.push(format!("{}) {dada}", item.id));
        certas.push(format!("{}) {}", item.id, resposta_certa_de(gabarito)));
    }
    if dadas.is_empty() {
        return (SO_JUSTIFICATIVA.to_string(), SO_JUSTIFICATIVA.to_string());
    }
    (dadas.join(" · "), certas.join(" · "))
}

/// O enunciado da questão e, na discursiva, cada item ("a) …").
fn enunciado_da_pagina(q: &Questao) -> String {
    let mut partes = vec![q.enunciado.clone()];
    partes.extend(
        rubrica(q)
            .iter()
            .map(|i| format!("{}) {}", i.id, i.enunciado)),
    );
    partes.join(" ")
}

/// A página de uma questão errada: o único lugar fora das aulas que monta um [`NovoErro`]. O 1º erro é o principal;
/// os outros vão em `outros_erros`.
fn pagina(
    q: &Questao,
    feita: &ProvaFeita,
    mapa: &MapaValido,
    resposta_dada: String,
    resposta_certa: String,
    erros: Vec<ErroPrevisto>,
) -> NovoErro {
    let mut erros = erros.into_iter();
    NovoErro {
        aluno: feita.aluno.to_string(),
        aluno_id: feita.aluno_id,
        aula_id: ID_DO_BANCO.to_string(),
        aula_titulo: feita.titulo.to_string(),
        aula_topico: mapa.nome_do_topico(&q.topico).to_string(),
        pergunta_id: q.id.clone(),
        uso: None,
        enunciado: enunciado_da_pagina(q),
        resposta_dada,
        resposta_certa,
        explicacao: q.solucao.join(" "),
        erro: erros.next(),
        origem: feita.origem,
        ideia: Some(q.ideia.clone()),
        outros_erros: erros.collect(),
    }
}

/// A linha do resultado da prova: quantas questões foram para o caderno de erros.
pub fn texto_do_caderno(n: usize) -> String {
    match n {
        0 => "Nenhuma questão foi para o caderno de erros.".to_string(),
        1 => "1 questão foi para o caderno de erros.".to_string(),
        n => format!("{n} questões foram para o caderno de erros."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::Letra;
    use crate::catalogo::mapa_curricular;
    use crate::discursiva::{Marca, ProvaDiscursiva};
    use crate::prova::Prova;
    use crate::teste_aux::simulado_de_teste;

    fn feita() -> ProvaFeita<'static> {
        ProvaFeita {
            aluno: ALUNO_SEM_CARTEIRA,
            aluno_id: None,
            origem: Origem::Simulado,
            titulo: "Simulado de teste",
            lista: None,
            topico: None,
        }
    }

    /// OBMEP 1ª fase de teste: q01 "B" (revela `e-ordem`), q02 "C" (errada sem erro previsto), q03 em branco, o resto
    /// certo ("A").
    fn objetiva_do_plano() -> (Resultado, Vec<Questao>) {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let mut p = Prova::simulado(&lista, 0.0).unwrap();
        for i in 3..p.questoes().len() {
            p.responder(i, Letra::A, 1.0).unwrap();
        }
        p.responder(0, Letra::B, 1.0).unwrap();
        p.responder(1, Letra::C, 1.0).unwrap();
        let r = p.entregar(2.0).unwrap();
        (r, p.questoes().to_vec())
    }

    /// OBMEP 2ª fase de teste, o cenário de `nota_por_criterios_com_numeros_fixos` da prova discursiva.
    fn discursiva_do_plano() -> (ResultadoDiscursivo, Vec<Questao>) {
        use Marca::{Cumprido as Sim, NaoCumprido as Nao};
        let lista = simulado_de_teste(Estilo::ObmepF2);
        let mut p = ProvaDiscursiva::simulado(&lista).unwrap();
        for (q, r) in ["12", "12", "36", "36", "", "12/1"].iter().enumerate() {
            if !r.is_empty() {
                p.responder(q, "a", r).unwrap();
            }
        }
        p.entregar().unwrap();
        for q in 0..6 {
            p.ver_solucao(q).unwrap();
        }
        for (q, c, m) in [
            (0, "a-conta", Sim),
            (0, "b-prova", Sim),
            (1, "a-conta", Nao),
            (1, "b-prova", Sim),
            (2, "a-conta", Sim),
            (3, "a-conta", Nao),
            (3, "b-prova", Nao),
            (5, "a-conta", Sim),
            (5, "b-prova", Sim),
        ] {
            p.marcar(q, c, m).unwrap();
        }
        let r = p.concluir().unwrap();
        (r, p.questoes().to_vec())
    }

    #[test]
    fn objetiva_errada_vai_com_o_erro_da_alternativa() {
        let (r, questoes) = objetiva_do_plano();
        assert_eq!(questoes_para_o_caderno_objetiva(&r), [0, 1]);
        let paginas = erros_da_prova_objetiva(&r, &questoes, &feita(), &mapa_curricular());
        assert_eq!(paginas.len(), 2);
        let p = &paginas[0];
        assert_eq!(
            p.chave(),
            crate::caderno::ChaveCaderno {
                aluno: "Aluno".into(),
                aluno_id: None,
                aula_id: "banco".into(),
                pergunta_id: "sim-obmep-f1-q01".into(),
            }
        );
        assert_eq!(p.resposta_dada, "B) 84");
        assert_eq!(p.resposta_certa, "A) 48");
        assert_eq!(p.erro.as_ref().map(|e| e.id.as_str()), Some("e-ordem"));
        assert!(p.outros_erros.is_empty());
        assert_eq!(
            p.ideia.as_deref(),
            Some("A multiplicação é feita antes da soma.")
        );
        assert_eq!(p.origem, Origem::Simulado);
        assert_eq!(p.aula_titulo, "Simulado de teste");
        assert_eq!(p.aula_topico, "topico-a", "o mapa não o conhece: vale o id");
        assert_eq!(p.uso, None);
        assert_eq!(p.enunciado, "Quanto é 6 + 6 × 7?");
        assert_eq!(
            p.explicacao,
            "Primeiro a multiplicação: 6 × 7 = 42. Depois a soma: 6 + 42 = 48."
        );
        assert_eq!(paginas[1].pergunta_id, "sim-obmep-f1-q02");
        assert_eq!(paginas[1].resposta_dada, "C) 42");
        assert_eq!(paginas[1].erro, None, "a alternativa C não revela erro");
    }

    #[test]
    fn discursiva_com_criterio_nao_cumprido() {
        let (r, questoes) = discursiva_do_plano();
        assert_eq!(questoes_para_o_caderno_discursiva(&r), [1, 2, 3]);
        let paginas = erros_da_prova_discursiva(&r, &questoes, &feita(), &mapa_curricular());
        let ids: Vec<&str> = paginas.iter().map(|p| p.pergunta_id.as_str()).collect();
        assert_eq!(
            ids,
            ["sim-obmep-f2-q02", "sim-obmep-f2-q03", "sim-obmep-f2-q04"]
        );
        for p in &paginas {
            assert_eq!(p.erro.as_ref().map(|e| e.id.as_str()), Some("e-x"));
            assert!(p.outros_erros.is_empty());
            assert_eq!(p.resposta_certa, "a) 12");
            assert_eq!(p.aula_id, ID_DO_BANCO);
        }
        assert_eq!(paginas[0].resposta_dada, "a) 12");
        assert_eq!(paginas[2].resposta_dada, "a) 36");
        assert_eq!(
            paginas[0].enunciado,
            "Uma figura de 3 linhas e dois itens. a) Quanto é o dobro de 6? b) Explique por que o dobro de um número par é par."
        );
        assert_eq!(
            paginas[0].explicacao,
            "O dobro de 6 é 6 × 2 = 12. O dobro de qualquer número é múltiplo de 2, então é par."
        );
        assert_eq!(
            paginas[0].ideia.as_deref(),
            Some("Dobrar é multiplicar por 2.")
        );
    }

    #[test]
    fn so_justificativa_e_item_em_branco_no_texto_da_resposta() {
        let (r, questoes) = discursiva_do_plano();
        let q = &questoes[3];
        // Sem item com resposta final, os dois campos dizem que só há justificativa.
        let mut sem = q.clone();
        if let Gabarito::Discursiva(d) = &mut sem.gabarito {
            for i in &mut d.itens {
                i.resposta = None;
            }
        }
        assert_eq!(
            respostas_dos_itens(&sem, &r.questoes[3]),
            (SO_JUSTIFICATIVA.to_string(), SO_JUSTIFICATIVA.to_string())
        );
        // A questão 5 (índice 4) ficou em branco: o item mostra "em branco".
        assert_eq!(
            respostas_dos_itens(&questoes[4], &r.questoes[4]).0,
            "a) em branco"
        );
    }

    #[test]
    fn titulo_e_origem_do_treino() {
        assert_eq!(Origem::de_modo(Modo::Treino), Origem::Treino);
        assert_eq!(Origem::de_modo(Modo::Simulado), Origem::Simulado);
        assert_eq!(titulo_do_treino(Estilo::Opm), "Treino — OPM — 6º e 7º anos");
        assert_eq!(Origem::Treino.fonte().nome(), "questão");
        assert_eq!(Origem::Aula.fonte().nome(), "aula");
    }

    #[test]
    fn texto_do_caderno_0_1_3() {
        assert_eq!(
            texto_do_caderno(0),
            "Nenhuma questão foi para o caderno de erros."
        );
        assert_eq!(
            texto_do_caderno(1),
            "1 questão foi para o caderno de erros."
        );
        assert_eq!(
            texto_do_caderno(3),
            "3 questões foram para o caderno de erros."
        );
    }
}
