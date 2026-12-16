//! Erros de validação das aulas: as regras do validador e o tipo do erro (as peças comuns vêm de `validacao`).

use super::resposta::RegrasDeResposta;
use super::{
    ALTERNATIVAS, AULA_MINUTOS_MAX, AULA_MINUTOS_MIN, ERROS_PREVISTOS_MIN, ORDEM_ETAPAS,
    PAUSA_MAX_S, SAIDA_MIN, VARIACAO_MAX, VARIACAO_MIN,
};
use crate::validacao::{ErroValidacao, RegrasComuns, regras};

regras! {
    Regra;
    Json => "json", "sintaxe quebrada, campo ausente, desconhecido ou de tipo errado, número inválido, texto sobrando";
    VersaoFormato => "versao-formato", "versao_formato diferente da suportada";
    IdInvalido => "id-invalido", "id fora do padrão kebab-case (minúsculas, dígitos e hífens)";
    IdDuplicado => "id-duplicado", "id repetido (referências, erros, regiões, entradas e perguntas dividem o mesmo espaço)";
    ReferenciaInexistente => "referencia-inexistente", "escrever, apagar, erro ou referencia que apontam para um id que não existe";
    TextoVazio => "texto-vazio", "texto obrigatório vazio ou só com espaços";
    EtapasOrdem => "etapas-ordem", format!("etapas diferentes das {} esperadas, nesta ordem", ORDEM_ETAPAS.len());
    EtapaVazia => "etapa-vazia", "etapa sem passos";
    EtapaMinutos => "etapa-minutos", "etapa com 0 minuto";
    AulaDuracao => "aula-duracao", format!("soma dos minutos das etapas fora de {AULA_MINUTOS_MIN} a {AULA_MINUTOS_MAX}");
    RevisaoSemPergunta => "revisao-sem-pergunta", "revisão sem nenhuma pergunta";
    EtapaSemQuadro => "etapa-sem-quadro", "âncora, exploração ou síntese sem nenhum escrever";
    AncoraUnica => "ancora-unica", "etapa âncora com mais de 1 pergunta de uso ancora";
    ReferenciaAusente => "referencia-ausente", "pergunta de uso ancora ou pratica sem referencia";
    UsoForaDaEtapa => "uso-fora-da-etapa", "pergunta com uso que a etapa não aceita";
    CampoDoUso => "campo-do-uso", "variacao ou nivel ausentes onde são obrigatórios, ou presentes onde não cabem";
    VariacaoQuantidade => "variacao-quantidade", format!("sequência de variação fora de {VARIACAO_MIN} a {VARIACAO_MAX} itens");
    VariacaoCobertura => "variacao-cobertura", "sequência sem não padrão, contraexemplo ou impossibilidade, caso-limite, inversão ou generalização";
    VariacaoFinal => "variacao-final", "sequência de variação que não termina em generalização";
    Alternativas => "alternativas", format!("múltipla escolha sem {ALTERNATIVAS} alternativas ou com textos repetidos");
    AlternativaCorretaComErro => "alternativa-correta-com-erro", "alternativa correta que aponta para um erro previsto";
    RespostaNumerica => "resposta-numerica", "tolerância negativa, erro que o gabarito aceita ou valores de erro repetidos";
    ErrosPrevistosQuantidade => "erros-previstos-quantidade", format!("menos de {ERROS_PREVISTOS_MIN} erros previstos");
    ErroPrevistoSemUso => "erro-previsto-sem-uso", "erro previsto que nenhuma alternativa nem resposta aponta";
    SaidaQuantidade => "saida-quantidade", format!("menos de {SAIDA_MIN} itens de saída");
    PraticaNiveis => "pratica-niveis", "tarefa individual que não cobre os três níveis: base, variação e extensão";
    ReferenciaSemUso => "referencia-sem-uso", "referência que nenhuma pergunta usa";
    ReferenciaProva => "referencia-prova", "prova fora das provas-alvo, nível diferente do da prova ou ano fora da faixa";
    RegiaoVazia => "regiao-vazia", "quadro sem regiões ou região sem entradas";
    QuadroReescrito => "quadro-reescrito", "mesma entrada do quadro escrita ou apagada duas vezes";
    QuadroIncompleto => "quadro-incompleto", "entrada planejada que não foi escrita antes do fim";
    QuadroApagadoNoMeio => "quadro-apagado-no-meio", "apagar seguido de outro passo (só se apaga no fim da aula)";
    PausaDuracao => "pausa-duracao", format!("pausa fora de 1 a {PAUSA_MAX_S} segundos");
}

impl RegrasComuns for Regra {
    const VERSAO_FORMATO: Self = Regra::VersaoFormato;
    const ID_INVALIDO: Self = Regra::IdInvalido;
    const ID_DUPLICADO: Self = Regra::IdDuplicado;
    const TEXTO_VAZIO: Self = Regra::TextoVazio;
}

impl RegrasDeResposta for Regra {
    const REFERENCIA_INEXISTENTE: Self = Regra::ReferenciaInexistente;
    const ALTERNATIVAS: Self = Regra::Alternativas;
    const ALTERNATIVA_CORRETA_COM_ERRO: Self = Regra::AlternativaCorretaComErro;
    const RESPOSTA_NUMERICA: Self = Regra::RespostaNumerica;
    const ERROS_PREVISTOS_QUANTIDADE: Self = Regra::ErrosPrevistosQuantidade;
}

/// Uma violação das regras de aula: onde (caminho do campo), qual regra e a mensagem em português.
pub type ErroAula = ErroValidacao<Regra>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn codigos_unicos_e_ida_e_volta() {
        assert_eq!(Regra::TODAS.len(), 33);
        let codigos: HashSet<_> = Regra::TODAS.iter().map(|r| r.codigo()).collect();
        assert_eq!(codigos.len(), 33);
        for &r in Regra::TODAS {
            assert_eq!(Regra::de_codigo(r.codigo()), Some(r));
            assert!(!r.descricao().is_empty());
        }
        assert_eq!(Regra::de_codigo("nao-existe"), None);
    }

    #[test]
    fn descricoes_usam_as_constantes() {
        use crate::aula::{
            ALTERNATIVAS, ERROS_PREVISTOS_MIN, PAUSA_MAX_S, SAIDA_MIN, VARIACAO_MAX, VARIACAO_MIN,
        };
        let tem = |r: Regra, n: &dyn std::fmt::Display| {
            assert!(
                r.descricao().contains(&n.to_string()),
                "{}: {}",
                r.codigo(),
                r.descricao()
            );
        };
        tem(Regra::VariacaoQuantidade, &VARIACAO_MIN);
        tem(Regra::VariacaoQuantidade, &VARIACAO_MAX);
        tem(Regra::Alternativas, &ALTERNATIVAS);
        tem(Regra::ErrosPrevistosQuantidade, &ERROS_PREVISTOS_MIN);
        tem(Regra::SaidaQuantidade, &SAIDA_MIN);
        tem(Regra::PausaDuracao, &PAUSA_MAX_S);
        tem(Regra::AulaDuracao, &crate::aula::AULA_MINUTOS_MAX);
        tem(Regra::EtapasOrdem, &ORDEM_ETAPAS.len());
    }

    #[test]
    fn display_com_caminho() {
        let e = ErroAula::novo(Regra::TextoVazio, "titulo", "texto vazio");
        assert_eq!(e.to_string(), "titulo: texto vazio");
        let raiz = ErroAula::novo(Regra::Json, "", "JSON malformado");
        assert_eq!(raiz.to_string(), "(raiz): JSON malformado");
    }
}
