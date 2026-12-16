//! O validador: confere uma [`Lista`] e devolve **todas** as violações, na ordem do documento.
//!
//! Ordem dos erros: raiz (versão, id, título); depois cada questão, na ordem: id, gabarito do estilo, valor,
//! referência (id, prova, nível, observação, estilo), enunciado, figura, erros previstos, gabarito (alternativas ou
//! rubrica), solução, ideia e uso dos erros previstos; por fim as regras da lista (vazia e simulado). Os conjuntos de
//! ids servem só para consulta; a saída nunca depende da ordem de iteração de um deles.

use super::erro::{ErroBanco, RegraBanco};
use super::tipos::*;
use super::{
    ERROS_PREVISTOS_MIN, FIGURA_COLUNAS_MAX, ID_EXEMPLO_LISTA, ID_EXEMPLO_QUESTAO,
    ID_REPETIDO_LISTA, VERSAO_FORMATO,
};
use crate::aula::resposta::{
    DeErrosPrevistos, ErrosApontados, conferir_erros_previstos, conferir_multipla_escolha,
    conferir_resposta,
};
use crate::identidade::prova_alvo;
use crate::validacao::{Coletor, EspacoDeIds};

/// Valida a lista. Lista vazia de erros = lista válida.
pub fn validar(lista: &Lista) -> Vec<ErroBanco> {
    let mut v = Validador {
        c: Coletor::novo(),
        ids: EspacoDeIds::novo(),
    };
    v.raiz(lista);
    for (i, q) in lista.questoes.iter().enumerate() {
        v.questao(i, q);
    }
    v.da_lista(lista);
    v.c.terminar()
}

struct Validador<'a> {
    c: Coletor<RegraBanco>,
    /// Espaço de ids da lista e das suas questões.
    ids: EspacoDeIds<'a>,
}

/// O que cada questão guarda de si: o espaço de ids (a referência, os erros, os itens e os critérios) e os erros
/// previstos já apontados.
struct DaQuestao<'a> {
    base: String,
    ids: EspacoDeIds<'a>,
    erros: ErrosApontados<'a>,
}

const ID_REPETIDO_QUESTAO: &str =
    "a referência, os erros previstos, os itens e os critérios de uma questão não repetem ids";

impl<'a> Validador<'a> {
    fn raiz(&mut self, l: &'a Lista) {
        self.c.versao(l.versao_formato, VERSAO_FORMATO);
        self.c.registrar_id(
            &mut self.ids,
            "id".into(),
            &l.id,
            ID_EXEMPLO_LISTA,
            ID_REPETIDO_LISTA,
        );
        self.c.texto(
            "titulo",
            &l.titulo,
            "o título da lista não pode ficar vazio",
        );
    }

    fn questao(&mut self, i: usize, q: &'a Questao) {
        let mut d = DaQuestao {
            base: format!("questoes[{i}]"),
            ids: EspacoDeIds::novo(),
            erros: ErrosApontados::novo(q.erros_previstos.iter().map(|e| e.id.as_str())),
        };
        let base = d.base.clone();
        self.c.registrar_id(
            &mut self.ids,
            format!("{base}.id"),
            &q.id,
            ID_EXEMPLO_QUESTAO,
            ID_REPETIDO_LISTA,
        );
        self.do_estilo(&base, q);
        self.referencia(&mut d, q);
        self.c.texto(
            format!("{base}.enunciado"),
            &q.enunciado,
            "o enunciado da questão não pode ficar vazio",
        );
        self.figura(&base, q);
        self.erros_previstos(&mut d, q);
        match &q.gabarito {
            Gabarito::Objetiva(m) => conferir_multipla_escolha(
                &mut self.c,
                &mut d.erros,
                &format!("{base}.gabarito.objetiva"),
                m,
            ),
            Gabarito::Discursiva(disc) => self.discursiva(&mut d, q, disc),
        }
        self.solucao(&base, q);
        for (k, e) in q.erros_previstos.iter().enumerate() {
            if !d.erros.usado(&e.id) {
                self.c.erro(
                    RegraBanco::ErroPrevistoSemUso,
                    format!("{base}.erros_previstos[{k}]"),
                    format!("o erro previsto `{}` não é apontado por nenhuma alternativa, valor numérico nem critério; ele existe para ser detectado (metodologia 2.4)", e.id),
                );
            }
        }
    }

    /// Gabarito e valor contra o formato oficial do estilo.
    fn do_estilo(&mut self, base: &str, q: &Questao) {
        let f = q.estilo.formato();
        if q.tipo() != f.tipo {
            self.c.erro(
                RegraBanco::GabaritoDoEstilo,
                format!("{base}.gabarito"),
                format!(
                    "o estilo `{}` é de questão {}, mas o gabarito é {}",
                    q.estilo.codigo(),
                    f.tipo.nome(),
                    q.tipo().nome()
                ),
            );
        }
        if !f.valores.aceita(q.valor) {
            self.c.erro(
                RegraBanco::ValorDoEstilo,
                format!("{base}.valor"),
                format!(
                    "o valor {} não existe na prova {} (estilo `{}`)",
                    q.valor,
                    f.rotulo,
                    q.estilo.codigo()
                ),
            );
        }
    }

    fn referencia(&mut self, d: &mut DaQuestao<'a>, q: &'a Questao) {
        let r = &q.referencia;
        let base = format!("{}.referencia", d.base);
        self.c.registrar_id(
            &mut d.ids,
            format!("{base}.id"),
            &r.id,
            "ref",
            ID_REPETIDO_QUESTAO,
        );
        self.c.prova(
            RegraBanco::ReferenciaProva,
            &base,
            &r.prova,
            &r.nivel,
            r.ano,
        );
        self.c.texto(
            format!("{base}.observacao"),
            &r.observacao,
            "diga o que foi aproveitado da questão: a estrutura, nunca o enunciado",
        );
        // Prova fora das provas-alvo já foi acusada acima: sem cascata.
        if prova_alvo(&r.prova).is_none() {
            return;
        }
        let f = q.estilo.formato();
        if r.prova != f.prova {
            self.c.erro(
                RegraBanco::ReferenciaEstilo,
                format!("{base}.prova"),
                format!(
                    "a referência é da prova `{}`, mas o estilo `{}` imita a prova `{}`",
                    r.prova,
                    q.estilo.codigo(),
                    f.prova
                ),
            );
        } else {
            match (f.fase, r.fase) {
                (Some(esperada), Some(atual)) if esperada == atual => {}
                (Some(esperada), atual) => self.c.erro(
                    RegraBanco::ReferenciaEstilo,
                    format!("{base}.fase"),
                    match atual {
                        Some(a) => format!(
                            "o estilo `{}` é da fase {esperada}, mas a referência é da fase {a}",
                            q.estilo.codigo()
                        ),
                        None => format!(
                            "o estilo `{}` é da fase {esperada}: a referência precisa de `fase`",
                            q.estilo.codigo()
                        ),
                    },
                ),
                (None, Some(atual)) => self.c.erro(
                    RegraBanco::ReferenciaEstilo,
                    format!("{base}.fase"),
                    format!(
                        "a prova `{}` tem fase única, mas a referência diz fase {atual}",
                        f.prova
                    ),
                ),
                (None, None) => {}
            }
        }
        if r.questao.is_none() {
            self.c.erro(
                RegraBanco::ReferenciaEstilo,
                format!("{base}.questao"),
                "diga o número da questão na prova que inspirou esta",
            );
        }
    }

    fn figura(&mut self, base: &str, q: &Questao) {
        let Some(figura) = &q.figura else { return };
        let caminho = format!("{base}.figura");
        self.c.texto(
            caminho.clone(),
            figura,
            "a figura, quando declarada, não pode ficar vazia",
        );
        for (n, linha) in figura.lines().enumerate() {
            let colunas = linha.chars().count();
            if colunas > FIGURA_COLUNAS_MAX {
                self.c.erro(
                    RegraBanco::FiguraLarga,
                    caminho.clone(),
                    format!("a linha {} da figura tem {colunas} caracteres; o máximo é {FIGURA_COLUNAS_MAX}", n + 1),
                );
            }
        }
    }

    fn erros_previstos(&mut self, d: &mut DaQuestao<'a>, q: &'a Questao) {
        conferir_erros_previstos(
            &mut self.c,
            &mut d.ids,
            &DeErrosPrevistos {
                caminho: &format!("{}.erros_previstos", d.base),
                exemplo_de_id: "e-ordem",
                repetido: ID_REPETIDO_QUESTAO,
                minimo: ERROS_PREVISTOS_MIN,
                sujeito: "a questão",
                complemento: "",
            },
            &q.erros_previstos,
        );
    }

    /// A rubrica: itens, respostas e critérios com pontos que somam o valor da questão.
    fn discursiva(&mut self, d: &mut DaQuestao<'a>, q: &'a Questao, disc: &'a Discursiva) {
        let base = format!("{}.gabarito.discursiva", d.base);
        if disc.itens.is_empty() {
            self.c.erro(
                RegraBanco::Rubrica,
                base,
                "a questão discursiva precisa de ao menos um item",
            );
            return;
        }
        for (j, item) in disc.itens.iter().enumerate() {
            self.item(d, &format!("{base}.itens[{j}]"), item);
        }
        let soma: u64 = disc
            .itens
            .iter()
            .flat_map(|i| &i.criterios)
            .map(|c| u64::from(c.pontos))
            .sum();
        if soma != u64::from(q.valor) {
            self.c.erro(
                RegraBanco::Rubrica,
                base,
                format!(
                    "os critérios somam {soma} ponto(s), mas a questão vale {}",
                    q.valor
                ),
            );
        }
    }

    fn item(&mut self, d: &mut DaQuestao<'a>, base: &str, item: &'a Item) {
        self.c.registrar_id(
            &mut d.ids,
            format!("{base}.id"),
            &item.id,
            "a",
            ID_REPETIDO_QUESTAO,
        );
        self.c.texto(
            format!("{base}.enunciado"),
            &item.enunciado,
            "o enunciado do item não pode ficar vazio",
        );
        if let Some(r) = &item.resposta {
            conferir_resposta(&mut self.c, &mut d.erros, &format!("{base}.resposta"), r);
        }
        if item.criterios.is_empty() {
            self.c.erro(
                RegraBanco::Rubrica,
                base,
                "o item precisa de critérios de correção",
            );
            return;
        }
        let mut respostas = 0;
        for (k, crit) in item.criterios.iter().enumerate() {
            let cb = format!("{base}.criterios[{k}]");
            self.c.registrar_id(
                &mut d.ids,
                format!("{cb}.id"),
                &crit.id,
                "a-resposta",
                ID_REPETIDO_QUESTAO,
            );
            self.c.texto(
                format!("{cb}.descricao"),
                &crit.descricao,
                "descreva o que o critério cobra",
            );
            if crit.pontos == 0 {
                self.c.erro(
                    RegraBanco::Rubrica,
                    format!("{cb}.pontos"),
                    "o critério precisa valer ao menos 1 ponto",
                );
            }
            if let Some(e) = &crit.erro {
                d.erros.usar(&mut self.c, format!("{cb}.erro"), e);
            }
            if crit.tipo == TipoCriterio::Resposta {
                respostas += 1;
                if item.resposta.is_none() {
                    self.c.erro(
                        RegraBanco::Rubrica,
                        &cb,
                        "critério de resposta num item sem `resposta`: declare a resposta do item ou troque o tipo para `justificativa`",
                    );
                } else if respostas > 1 {
                    self.c.erro(
                        RegraBanco::Rubrica,
                        &cb,
                        "o item tem mais de um critério de resposta; só um confere a resposta final",
                    );
                }
            }
        }
        if item.resposta.is_some() && respostas == 0 {
            self.c.erro(
                RegraBanco::Rubrica,
                base,
                "o item tem `resposta` mas nenhum critério de tipo `resposta` dá pontos por ela",
            );
        }
        if !item
            .criterios
            .iter()
            .any(|c| c.tipo == TipoCriterio::Justificativa)
        {
            self.c.erro(
                RegraBanco::Rubrica,
                base,
                "o item precisa de ao menos um critério de justificativa: resposta sem justificativa não vale",
            );
        }
    }

    fn solucao(&mut self, base: &str, q: &Questao) {
        if q.solucao.is_empty() {
            self.c.erro(
                RegraBanco::SolucaoAusente,
                format!("{base}.solucao"),
                "escreva a solução comentada, um passo por texto",
            );
        }
        for (k, passo) in q.solucao.iter().enumerate() {
            self.c.texto(
                format!("{base}.solucao[{k}]"),
                passo,
                "o passo da solução não pode ficar vazio",
            );
        }
        self.c.texto(
            format!("{base}.ideia"),
            &q.ideia,
            "escreva a ideia-chave da questão em uma frase (metodologia 6.2)",
        );
    }

    /// Regras da lista inteira: vazia e simulado.
    fn da_lista(&mut self, l: &Lista) {
        if l.questoes.is_empty() {
            self.c.erro(
                RegraBanco::ListaVazia,
                "questoes",
                "a lista não tem nenhuma questão",
            );
        }
        let Some(estilo) = l.simulado else { return };
        let f = estilo.formato();
        let mut estilos_certos = true;
        for (i, q) in l.questoes.iter().enumerate() {
            if q.estilo != estilo {
                estilos_certos = false;
                self.c.erro(
                    RegraBanco::Simulado,
                    format!("questoes[{i}].estilo"),
                    format!(
                        "o simulado é `{}`, mas a questão é `{}`",
                        estilo.codigo(),
                        q.estilo.codigo()
                    ),
                );
            }
        }
        if l.questoes.len() != f.questoes {
            self.c.erro(
                RegraBanco::Simulado,
                "questoes",
                format!(
                    "o simulado {} tem {} questões; a lista tem {}",
                    f.rotulo,
                    f.questoes,
                    l.questoes.len()
                ),
            );
        } else if estilos_certos {
            let valores: Vec<u32> = l.questoes.iter().map(|q| q.valor).collect();
            if let Err((i, motivo)) = f.valores.conferir_simulado(&valores) {
                self.c
                    .erro(RegraBanco::Simulado, format!("questoes[{i}].valor"), motivo);
            }
        }
    }
}
