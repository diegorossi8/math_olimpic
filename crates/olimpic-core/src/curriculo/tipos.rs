//! Tipos do mapa curricular (o JSON de `curriculo/mapa-curricular.json`). Só dados: as regras estão em `validar`.

use serde::{Deserialize, Serialize};

use crate::aula::Referencia;

/// O mapa inteiro, como está no arquivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapaCurricular {
    pub versao_formato: u32,
    pub areas: Vec<Area>,
    pub topicos: Vec<Topico>,
    pub blocos: Vec<Bloco>,
    pub fontes: Vec<Fonte>,
    pub classificacao: Vec<Classificacao>,
}

/// Agrupamento de tópicos (só para leitura do mapa).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub id: String,
    pub nome: String,
}

/// Um assunto do curso: o que uma ou mais aulas ensinam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topico {
    pub id: String,
    pub nome: String,
    pub area: String,
    pub descricao: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pre_requisitos: Vec<String>,
    /// Quantas aulas o item 11 deve escrever para o tópico.
    pub aulas_previstas: u32,
    /// Ids das aulas de `aulas/` que já existem para o tópico.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aulas: Vec<String>,
    /// Questões reais que provam que o tópico é cobrado, para o tópico que não tem questão classificada na amostra.
    /// É o mesmo tipo das referências das aulas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidencias: Vec<Referencia>,
}

/// Um grupo de tópicos que vira uma feature `aulas-…` do item 11. A ordem dos blocos, e a dos tópicos dentro de cada
/// um, é a ordem de ensino.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bloco {
    pub id: String,
    pub nome: String,
    pub topicos: Vec<String>,
}

/// Como a prova pode ser lida de novo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acesso {
    /// Página pública (`onde` é uma URL `http://` ou `https://`).
    Publico,
    /// Arquivo que o usuário guarda em `provas/` (fora do git); `onde` diz o arquivo e a página de origem.
    ArquivoDoUsuario,
}

/// Uma edição de prova da amostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fonte {
    pub id: String,
    pub prova: String,
    pub nivel: String,
    pub ano: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fase: Option<u8>,
    /// Quantas questões a prova tem; todas são classificadas.
    pub questoes: u32,
    pub acesso: Acesso,
    pub onde: String,
    pub observacao: String,
}

/// O tópico principal de uma questão da amostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Classificacao {
    pub fonte: String,
    pub questao: u32,
    pub topico: String,
}
