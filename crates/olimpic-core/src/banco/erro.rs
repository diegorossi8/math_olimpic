//! Erros de validação do banco: as regras do validador e o tipo do erro (as peças comuns vêm de `validacao`).

use super::{ERROS_PREVISTOS_MIN, FIGURA_COLUNAS_MAX, VERSAO_FORMATO};
use crate::aula::ALTERNATIVAS;
use crate::aula::resposta::RegrasDeResposta;
use crate::validacao::{ErroValidacao, RegrasComuns, regras};

regras! {
    RegraBanco;
    Json => "json", "sintaxe quebrada, campo ausente, desconhecido ou de tipo errado, número inválido, texto sobrando";
    VersaoFormato => "versao-formato", format!("versao_formato diferente da suportada ({VERSAO_FORMATO})");
    IdInvalido => "id-invalido", "id fora do padrão kebab-case (minúsculas, dígitos e hífens)";
    IdDuplicado => "id-duplicado", "id repetido (a lista e as questões dividem um espaço; cada questão tem o seu para a referência, os erros, os itens e os critérios; entre listas, só em conferir_banco)";
    TextoVazio => "texto-vazio", "texto obrigatório vazio ou só com espaços";
    ReferenciaInexistente => "referencia-inexistente", "erro de alternativa, de resposta numérica ou de critério que não está em erros_previstos";
    ReferenciaProva => "referencia-prova", "prova fora das provas-alvo, nível diferente do da prova ou ano fora da faixa";
    ReferenciaEstilo => "referencia-estilo", "referência de outra prova que não a do estilo, fase diferente da do estilo (ou presente em prova de fase única) ou questão ausente";
    GabaritoDoEstilo => "gabarito-do-estilo", "gabarito objetivo em estilo discursivo, ou o contrário";
    ValorDoEstilo => "valor-do-estilo", "valor da questão que o formato oficial do estilo não admite";
    Alternativas => "alternativas", format!("múltipla escolha sem {ALTERNATIVAS} alternativas ou com textos repetidos");
    AlternativaCorretaComErro => "alternativa-correta-com-erro", "alternativa correta que aponta para um erro previsto";
    RespostaNumerica => "resposta-numerica", "tolerância negativa, erro que o gabarito aceita ou valores de erro repetidos";
    ErrosPrevistosQuantidade => "erros-previstos-quantidade", format!("menos de {ERROS_PREVISTOS_MIN} erro(s) previsto(s) na questão");
    ErroPrevistoSemUso => "erro-previsto-sem-uso", "erro previsto que nenhuma alternativa, valor numérico ou critério aponta";
    SolucaoAusente => "solucao-ausente", "solução comentada sem nenhum passo";
    Rubrica => "rubrica", "discursiva sem itens, item sem critérios, critério com 0 ponto, item sem critério de justificativa, critério de resposta sem resposta (ou mais de um, ou faltando) ou soma dos pontos diferente do valor da questão";
    FiguraLarga => "figura-larga", format!("linha da figura com mais de {FIGURA_COLUNAS_MAX} caracteres");
    ListaVazia => "lista-vazia", "lista sem nenhuma questão";
    Simulado => "simulado", "simulado com questão de outro estilo, número de questões diferente do da prova ou valores fora da ordem oficial";
    TopicoInexistente => "topico-inexistente", "tópico que não é id de tópico do mapa curricular (só em conferir_banco)";
}

impl RegrasComuns for RegraBanco {
    const VERSAO_FORMATO: Self = RegraBanco::VersaoFormato;
    const ID_INVALIDO: Self = RegraBanco::IdInvalido;
    const ID_DUPLICADO: Self = RegraBanco::IdDuplicado;
    const TEXTO_VAZIO: Self = RegraBanco::TextoVazio;
}

impl RegrasDeResposta for RegraBanco {
    const REFERENCIA_INEXISTENTE: Self = RegraBanco::ReferenciaInexistente;
    const ALTERNATIVAS: Self = RegraBanco::Alternativas;
    const ALTERNATIVA_CORRETA_COM_ERRO: Self = RegraBanco::AlternativaCorretaComErro;
    const RESPOSTA_NUMERICA: Self = RegraBanco::RespostaNumerica;
    const ERROS_PREVISTOS_QUANTIDADE: Self = RegraBanco::ErrosPrevistosQuantidade;
}

/// Uma violação das regras do banco: onde (caminho do campo), qual regra e a mensagem em português.
pub type ErroBanco = ErroValidacao<RegraBanco>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn codigos_unicos_e_ida_e_volta() {
        assert_eq!(RegraBanco::TODAS.len(), 21);
        let codigos: HashSet<_> = RegraBanco::TODAS.iter().map(|r| r.codigo()).collect();
        assert_eq!(codigos.len(), 21);
        for &r in RegraBanco::TODAS {
            assert_eq!(RegraBanco::de_codigo(r.codigo()), Some(r));
            assert!(!r.descricao().is_empty());
        }
        assert_eq!(RegraBanco::de_codigo("nao-existe"), None);
    }

    #[test]
    fn descricoes_usam_as_constantes() {
        let tem = |r: RegraBanco, n: &dyn std::fmt::Display| {
            assert!(
                r.descricao().contains(&n.to_string()),
                "{}: {}",
                r.codigo(),
                r.descricao()
            );
        };
        tem(RegraBanco::VersaoFormato, &VERSAO_FORMATO);
        tem(RegraBanco::ErrosPrevistosQuantidade, &ERROS_PREVISTOS_MIN);
        tem(RegraBanco::FiguraLarga, &FIGURA_COLUNAS_MAX);
        tem(RegraBanco::Alternativas, &ALTERNATIVAS);
    }
}
