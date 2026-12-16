//! A checagem de uma [`Resposta`] (múltipla escolha ou numérica) e do uso dos erros previstos, igual para as aulas e
//! para o banco de questões: o que cada validador escolhe é só o enum de regras (`RegrasDeResposta`).

use std::collections::HashSet;

use super::{ALTERNATIVAS, ErroPrevisto, MultiplaEscolha, Resposta, RespostaNumerica};
use crate::validacao::{Coletor, EspacoDeIds, RegrasComuns};

/// As regras, além das comuns, que a checagem de resposta usa.
pub(crate) trait RegrasDeResposta: RegrasComuns {
    const REFERENCIA_INEXISTENTE: Self;
    const ALTERNATIVAS: Self;
    const ALTERNATIVA_CORRETA_COM_ERRO: Self;
    const RESPOSTA_NUMERICA: Self;
    const ERROS_PREVISTOS_QUANTIDADE: Self;
}

/// Os erros previstos de um espaço (uma aula, uma questão): os declarados e os que alguma resposta já apontou.
pub(crate) struct ErrosApontados<'a> {
    declarados: HashSet<&'a str>,
    usados: HashSet<&'a str>,
}

impl<'a> ErrosApontados<'a> {
    pub(crate) fn novo(ids: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            declarados: ids.into_iter().collect(),
            usados: HashSet::new(),
        }
    }

    /// Marca o erro `id` como apontado; se não foi declarado, acusa `referencia-inexistente` em `caminho`.
    pub(crate) fn usar<R: RegrasDeResposta>(
        &mut self,
        c: &mut Coletor<R>,
        caminho: String,
        id: &'a str,
    ) {
        if self.declarados.contains(id) {
            self.usados.insert(id);
        } else {
            c.erro(
                R::REFERENCIA_INEXISTENTE,
                caminho,
                format!("o erro previsto `{id}` não foi declarado em `erros_previstos`"),
            );
        }
    }

    /// O erro `id` já foi apontado por alguma resposta?
    pub(crate) fn usado(&self, id: &str) -> bool {
        self.usados.contains(id)
    }
}

/// Onde e como conferir os erros previstos de um espaço: o espaço de ids, o caminho da lista (`erros_previstos`),
/// o que diz a mensagem de `id-invalido` e `id-duplicado` e a de `erros-previstos-quantidade`.
pub(crate) struct DeErrosPrevistos<'c> {
    /// Caminho da lista, como `erros_previstos` ou `questoes[2].erros_previstos`.
    pub caminho: &'c str,
    pub exemplo_de_id: &'c str,
    pub repetido: &'c str,
    /// Quantos erros no mínimo.
    pub minimo: usize,
    /// Quem prevê (`a aula`, `a questão`), para a mensagem de quantidade.
    pub sujeito: &'c str,
    /// O que vem depois de `preveja ao menos N` na mensagem de quantidade (pode ser vazio).
    pub complemento: &'c str,
}

/// Confere cada erro previsto (id, descrição, origem e reação não vazios) e a quantidade mínima: o mesmo para as
/// aulas e para o banco.
pub(crate) fn conferir_erros_previstos<'a, R: RegrasDeResposta>(
    c: &mut Coletor<R>,
    ids: &mut EspacoDeIds<'a>,
    onde: &DeErrosPrevistos,
    erros: &'a [ErroPrevisto],
) {
    for (k, e) in erros.iter().enumerate() {
        let base = format!("{}[{k}]", onde.caminho);
        c.registrar_id(
            ids,
            format!("{base}.id"),
            &e.id,
            onde.exemplo_de_id,
            onde.repetido,
        );
        for (campo, valor, mensagem) in [
            (
                "descricao",
                &e.descricao,
                "descreva o erro previsto (metodologia 2.4)",
            ),
            (
                "origem",
                &e.origem,
                "diga de onde vem o erro previsto (metodologia 2.4)",
            ),
            (
                "reacao",
                &e.reacao,
                "diga como o professor reage ao erro previsto (metodologia 2.4)",
            ),
        ] {
            c.texto(format!("{base}.{campo}"), valor, mensagem);
        }
    }
    if erros.len() < onde.minimo {
        c.erro(
            R::ERROS_PREVISTOS_QUANTIDADE,
            onde.caminho,
            format!(
                "{} prevê {} erro(s); preveja ao menos {}{}",
                onde.sujeito,
                erros.len(),
                onde.minimo,
                onde.complemento
            ),
        );
    }
}

/// Confere a `resposta` de `base` (o caminho do campo): mensagens e ordem iguais nas aulas e no banco.
pub(crate) fn conferir_resposta<'a, R: RegrasDeResposta>(
    c: &mut Coletor<R>,
    erros: &mut ErrosApontados<'a>,
    base: &str,
    r: &'a Resposta,
) {
    match r {
        Resposta::MultiplaEscolha(m) => {
            conferir_multipla_escolha(c, erros, &format!("{base}.multipla_escolha"), m)
        }
        Resposta::Numerica(n) => conferir_numerica(c, erros, &format!("{base}.numerica"), n),
    }
}

/// Confere uma múltipla escolha; `base` é o caminho do objeto `multipla_escolha`.
pub(crate) fn conferir_multipla_escolha<'a, R: RegrasDeResposta>(
    c: &mut Coletor<R>,
    erros: &mut ErrosApontados<'a>,
    base: &str,
    m: &'a MultiplaEscolha,
) {
    let alts = format!("{base}.alternativas");
    if m.alternativas.len() != ALTERNATIVAS {
        c.erro(
            R::ALTERNATIVAS,
            alts,
            format!(
                "a múltipla escolha tem {} alternativa(s); precisa de exatamente {ALTERNATIVAS}",
                m.alternativas.len()
            ),
        );
        // As demais checagens ficam puladas, mas o que as alternativas apontam ainda conta como uso.
        for a in &m.alternativas {
            if let Some(e) = a.erro.as_deref().filter(|e| erros.declarados.contains(e)) {
                erros.usados.insert(e);
            }
        }
        return;
    }
    let mut vistos: Vec<&str> = Vec::new();
    for (k, a) in m.alternativas.iter().enumerate() {
        let t = a.texto.trim();
        c.texto(
            format!("{alts}[{k}].texto"),
            t,
            "a alternativa não pode ficar vazia",
        );
        if !t.is_empty() && vistos.contains(&t) {
            c.erro(
                R::ALTERNATIVAS,
                format!("{alts}[{k}].texto"),
                format!("a alternativa `{t}` está repetida"),
            );
        }
        vistos.push(t);
        if let Some(e) = &a.erro {
            erros.usar(c, format!("{alts}[{k}].erro"), e);
        }
    }
    let k = m.correta.indice();
    if m.alternativas[k].erro.is_some() {
        c.erro(
            R::ALTERNATIVA_CORRETA_COM_ERRO,
            format!("{alts}[{k}].erro"),
            "a alternativa correta não pode apontar para um erro previsto",
        );
    }
}

/// Confere uma resposta numérica; `base` é o caminho do objeto `numerica`.
pub(crate) fn conferir_numerica<'a, R: RegrasDeResposta>(
    c: &mut Coletor<R>,
    erros: &mut ErrosApontados<'a>,
    base: &str,
    n: &'a RespostaNumerica,
) {
    if n.tolerancia.is_some_and(|t| t.numerador() < 0) {
        c.erro(
            R::RESPOSTA_NUMERICA,
            format!("{base}.tolerancia"),
            "a tolerância não pode ser negativa",
        );
    }
    if let Some(u) = &n.unidade {
        c.texto(
            format!("{base}.unidade"),
            u,
            "a unidade, quando declarada, não pode ficar vazia",
        );
    }
    for (k, r) in n.erros.iter().enumerate() {
        erros.usar(c, format!("{base}.erros[{k}].erro"), &r.erro);
        let caminho = format!("{base}.erros[{k}].valor");
        if n.aceita(&r.valor) {
            c.erro(
                R::RESPOSTA_NUMERICA,
                caminho,
                format!(
                    "o valor errado previsto {} é aceito pelo gabarito {}",
                    r.valor, n.valor
                ),
            );
        } else if n.erros[..k].iter().any(|o| o.valor == r.valor) {
            c.erro(
                R::RESPOSTA_NUMERICA,
                caminho,
                format!("o valor errado previsto {} está repetido", r.valor),
            );
        }
    }
}
