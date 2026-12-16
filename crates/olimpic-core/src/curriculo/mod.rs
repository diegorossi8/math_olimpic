//! Mapa curricular: o que o curso ensina, em que ordem, e quanto cada assunto pesa nas provas-alvo. Um arquivo JSON
//! (`curriculo/mapa-curricular.json`), carregado em tipos Rust e validado.
//!
//! ```text
//! let mapa = olimpic_core::curriculo::carregar(texto)?;   // Result<MapaValido, Vec<ErroCurriculo>>
//! let mapa = olimpic_core::catalogo::mapa_curricular();   // o do repositório, já validado
//! ```
//!
//! O método, os critérios de classificação e a tabela de pesos estão em `docs/mapa-curricular.md`; as tabelas de lá
//! são geradas por [`doc::bloco_gerado`] e conferidas por teste, então mudar o JSON obriga a regenerar o doc.
//!
//! # Campos
//!
//! Todo objeto rejeita campo desconhecido. Ids são kebab-case e **não se repetem** entre áreas, tópicos, blocos,
//! fontes e evidências. O validador devolve **todas** as violações ([`RegraCurriculo`]), cada uma com o caminho do
//! campo.
//!
//! - `versao_formato`: `1`.
//! - `areas[]`: `id`, `nome`. Agrupam tópicos (só para leitura).
//! - `topicos[]`: `id`, `nome`, `area`, `descricao`, `pre_requisitos[]?` (ids de tópicos; o grafo não tem ciclo),
//!   `aulas_previstas` (quantas aulas o item 11 escreve; ao menos 1), `aulas[]?` (ids das aulas de `aulas/` que já
//!   existem; no máximo `aulas_previstas`) e `evidencias[]?`. Uma evidência é uma questão real, no mesmo tipo das
//!   referências de aula ([`Referencia`](crate::aula::Referencia): `id`, `prova`, `nivel`, `ano`, `fase?`, `questao`,
//!   `observacao`, que diz só a estrutura); só é necessária quando o tópico não tem questão classificada na amostra.
//! - `blocos[]`: `id`, `nome`, `topicos[]`. **A ordem de ensino é a dos blocos, e a dos tópicos dentro de cada um.**
//!   Não existe outra lista de ordem. Cada tópico está em exatamente um bloco, e vem depois dos seus pré-requisitos.
//!   Um bloco é uma feature `aulas-…` do item 11 e prevê no máximo [`AULAS_POR_BLOCO_MAX`] aulas.
//! - `fontes[]`: uma edição de prova da amostra. `id`, `prova` (nome de uma prova-alvo), `nivel` (o da prova-alvo),
//!   `ano`, `fase?`, `questoes` (o total da prova), `acesso` (`publico`, com `onde` em `http://` ou `https://`, ou
//!   `arquivo_do_usuario`, com `onde` apontando o arquivo em `provas/`, que fica fora do git) e `observacao` (o
//!   caderno ou o nível lido).
//! - `classificacao[]`: uma entrada por questão da amostra, com `fonte`, `questao` e **um tópico principal**. Toda
//!   fonte é classificada por inteiro: as questões de cada uma são exatamente `1..=questoes`, sem repetir. Uma
//!   questão discursiva com itens (a), (b), (c) conta uma vez.
//!
//! Toda prova-alvo ([`PROVAS_ALVO`](crate::identidade::PROVAS_ALVO)) tem ao menos uma fonte, e todo tópico tem ao menos
//! uma questão classificada ou uma evidência. Os pesos são sempre medidos na amostra (ver [`pesos`]); o formato não
//! aceita peso estimado.

pub mod doc;
mod erro;
pub mod pesos;
mod tipos;
mod validar;

pub use erro::{ErroCurriculo, RegraCurriculo};
pub use pesos::Peso;
pub use tipos::*;
pub use validar::validar;

/// Versão do formato que este código entende.
pub const VERSAO_FORMATO: u32 = 1;
/// Máximo de aulas previstas por bloco (um bloco é uma feature do item 11).
pub const AULAS_POR_BLOCO_MAX: usize = 4;

/// Um mapa que passou no validador: só nasce por [`carregar`] ou [`MapaValido::novo`].
#[derive(Debug, Clone, PartialEq)]
pub struct MapaValido(MapaCurricular);

/// Uma questão da amostra, com a fonte de onde veio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuestaoDaAmostra<'a> {
    pub fonte: &'a Fonte,
    pub questao: u32,
}

impl MapaValido {
    /// Valida o mapa montado em código.
    pub fn novo(mapa: MapaCurricular) -> Result<Self, Vec<ErroCurriculo>> {
        let erros = validar(&mapa);
        if erros.is_empty() {
            Ok(Self(mapa))
        } else {
            Err(erros)
        }
    }

    pub fn mapa(&self) -> &MapaCurricular {
        &self.0
    }

    /// Os tópicos na ordem de ensino: os dos blocos, em ordem, achatados.
    pub fn ordem_de_ensino(&self) -> Vec<&Topico> {
        self.0
            .blocos
            .iter()
            .flat_map(|b| b.topicos.iter())
            .filter_map(|id| self.topico(id))
            .collect()
    }

    /// As aulas na ordem do curso: os tópicos de [`Self::ordem_de_ensino`] e, em cada um, as suas `aulas`, cada aula com
    /// o tópico a que pertence. É a única lista de ordem de aulas (a trilha e a próxima aula saem dela).
    pub fn aulas_em_ordem(&self) -> Vec<(&Topico, &str)> {
        self.ordem_de_ensino()
            .into_iter()
            .flat_map(|t| t.aulas.iter().map(move |a| (t, a.as_str())))
            .collect()
    }

    pub fn topico(&self, id: &str) -> Option<&Topico> {
        self.0.topicos.iter().find(|t| t.id == id)
    }

    /// O nome do tópico no mapa (o próprio id, se o mapa não o conhece).
    pub fn nome_do_topico<'a>(&'a self, id: &'a str) -> &'a str {
        self.topico(id).map_or(id, |t| t.nome.as_str())
    }

    pub fn fonte(&self, id: &str) -> Option<&Fonte> {
        self.0.fontes.iter().find(|f| f.id == id)
    }

    /// As questões da amostra cujo tópico principal é `id`, na ordem do arquivo.
    pub fn questoes_do_topico(&self, id: &str) -> Vec<QuestaoDaAmostra<'_>> {
        self.0
            .classificacao
            .iter()
            .filter(|c| c.topico == id)
            .filter_map(|c| {
                Some(QuestaoDaAmostra {
                    fonte: self.fonte(&c.fonte)?,
                    questao: c.questao,
                })
            })
            .collect()
    }

    /// O tópico que lista a aula `id_aula` em `aulas`.
    pub fn topico_da_aula(&self, id_aula: &str) -> Option<&Topico> {
        self.0
            .topicos
            .iter()
            .find(|t| t.aulas.iter().any(|a| a == id_aula))
    }
}

/// Lê o JSON do mapa e o valida. Erro de estrutura devolve um só erro `json` (a leitura para no primeiro); um mapa bem
/// formado devolve todas as violações das regras.
pub fn carregar(texto: &str) -> Result<MapaValido, Vec<ErroCurriculo>> {
    let mapa: MapaCurricular =
        crate::validacao::ler_json(texto).map_err(|(caminho, mensagem)| {
            vec![ErroCurriculo::novo(RegraCurriculo::Json, caminho, mensagem)]
        })?;
    MapaValido::novo(mapa)
}

/// Cruza o mapa com as aulas que existem em `aulas/` (`ids_das_aulas`): `aula-nao-mapeada` para a aula que nenhum
/// tópico lista e `aula-inexistente` para o id do mapa sem aula. Primeiro as aulas, na ordem recebida, depois os
/// tópicos, na ordem do mapa.
pub fn conferir_aulas(mapa: &MapaValido, ids_das_aulas: &[&str]) -> Vec<ErroCurriculo> {
    let mut erros = Vec::new();
    for id in ids_das_aulas {
        if mapa.topico_da_aula(id).is_none() {
            erros.push(ErroCurriculo::novo(
                RegraCurriculo::AulaNaoMapeada,
                format!("aulas/{id}.json"),
                format!(
                    "a aula `{id}` não está em `aulas` de nenhum tópico do mapa: acrescente-a ao tópico certo"
                ),
            ));
        }
    }
    for (i, t) in mapa.mapa().topicos.iter().enumerate() {
        for (j, a) in t.aulas.iter().enumerate() {
            if !ids_das_aulas.contains(&a.as_str()) {
                erros.push(ErroCurriculo::novo(
                    RegraCurriculo::AulaInexistente,
                    format!("topicos[{i}].aulas[{j}]"),
                    format!(
                        "o tópico `{}` lista a aula `{a}`, que não existe em aulas/",
                        t.id
                    ),
                ));
            }
        }
    }
    erros
}

#[cfg(test)]
mod tests {
    #[test]
    fn aulas_em_ordem_segue_blocos_e_topicos() {
        let mapa = crate::catalogo::mapa_curricular();
        let aulas = mapa.aulas_em_ordem();
        assert_eq!(aulas.len(), 50);
        let ids: Vec<(&str, &str)> = aulas.iter().map(|(t, a)| (t.id.as_str(), *a)).collect();
        assert_eq!(ids[0], ("operacoes-e-calculo-esperto", "calculo-esperto"));
        assert_eq!(ids[1].1, "estimativa-e-limites");
        assert_eq!(ids[2].1, "soma-dos-algarismos");

        let minimo = crate::teste_aux::mapa_minimo();
        let ordem: Vec<(&str, &str)> = minimo
            .aulas_em_ordem()
            .iter()
            .map(|(t, a)| (t.id.as_str(), *a))
            .collect();
        assert_eq!(ordem, [("topico-a", "aula-a")]);
    }

    #[test]
    fn nome_do_topico_ou_o_id() {
        let mapa = crate::catalogo::mapa_curricular();
        assert_eq!(
            mapa.nome_do_topico("operacoes-e-calculo-esperto"),
            "Operações e cálculo esperto"
        );
        assert_eq!(mapa.nome_do_topico("nao-existe"), "nao-existe");
    }
}
