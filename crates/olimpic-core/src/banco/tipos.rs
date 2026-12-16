//! Tipos do JSON de uma lista do banco. A descrição do formato para quem escreve questões está em [`crate::banco`].

use serde::{Deserialize, Serialize};

use super::estilo::{Estilo, TipoQuestao};
use crate::aula::{ErroPrevisto, MultiplaEscolha, Referencia, Resposta, erro_por_id};

/// Um arquivo `banco/<id>.json`: uma lista de questões, que pode ser um simulado completo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lista {
    pub versao_formato: u32,
    pub id: String,
    pub titulo: String,
    /// Presente: a lista é um simulado completo deste estilo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulado: Option<Estilo>,
    pub questoes: Vec<Questao>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Questao {
    pub id: String,
    pub estilo: Estilo,
    /// Id de um tópico do mapa curricular (conferido por `conferir_banco`).
    pub topico: String,
    /// Pontos da questão na prova.
    pub valor: u32,
    pub referencia: Referencia,
    pub enunciado: String,
    /// Texto monoespaçado, uma linha por linha da figura.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figura: Option<String>,
    pub erros_previstos: Vec<ErroPrevisto>,
    pub gabarito: Gabarito,
    /// A solução comentada, um passo por texto.
    pub solucao: Vec<String>,
    /// A ideia-chave em uma frase (metodologia 6.2).
    pub ideia: String,
}

impl Questao {
    /// O tipo da questão, dado pelo gabarito.
    pub fn tipo(&self) -> TipoQuestao {
        match self.gabarito {
            Gabarito::Objetiva(_) => TipoQuestao::Objetiva,
            Gabarito::Discursiva(_) => TipoQuestao::Discursiva,
        }
    }

    /// O erro previsto da questão com este id.
    pub fn erro_previsto(&self, id: &str) -> Option<&ErroPrevisto> {
        erro_por_id(&self.erros_previstos, id)
    }

    /// A rubrica, se a questão é discursiva.
    pub fn discursiva(&self) -> Option<&Discursiva> {
        match &self.gabarito {
            Gabarito::Discursiva(d) => Some(d),
            Gabarito::Objetiva(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gabarito {
    Objetiva(MultiplaEscolha),
    Discursiva(Discursiva),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discursiva {
    pub itens: Vec<Item>,
}

/// Um item de questão discursiva, com os critérios de correção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub enunciado: String,
    /// A resposta final do item, conferida automaticamente (critério `resposta`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resposta: Option<Resposta>,
    pub criterios: Vec<Criterio>,
}

impl Item {
    /// O critério do item com este id.
    pub fn criterio(&self, id: &str) -> Option<&Criterio> {
        self.criterios.iter().find(|c| c.id == id)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterio {
    pub id: String,
    pub tipo: TipoCriterio,
    pub descricao: String,
    pub pontos: u32,
    /// O erro previsto revelado quando o aluno **não** cumpre o critério.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoCriterio {
    /// A resposta final do item (conferida com a `resposta` do item).
    Resposta,
    /// Uma etapa do raciocínio, que o aluno marca na autoavaliação.
    Justificativa,
}

#[cfg(test)]
mod tests {
    use crate::teste_aux::banco_minima;

    #[test]
    fn erro_previsto_da_questao() {
        let lista = banco_minima();
        let q = &lista.lista().questoes[1];
        assert_eq!(q.erro_previsto("e-x").map(|e| e.id.as_str()), Some("e-x"));
        assert!(q.erro_previsto("nao-existe").is_none());
        // O erro é da questão, não da lista: `e-ordem` é da 1ª.
        assert!(q.erro_previsto("e-ordem").is_none());
    }

    #[test]
    fn discursiva_e_criterio() {
        let lista = banco_minima();
        let questoes = &lista.lista().questoes;
        assert!(questoes[0].discursiva().is_none());
        let d = questoes[1].discursiva().expect("a 2ª é discursiva");
        let item = &d.itens[0];
        assert_eq!(item.id, "a");
        assert_eq!(item.criterio("a-conta").map(|c| c.pontos), Some(6));
        assert!(item.criterio("b-prova").is_none());
    }
}
