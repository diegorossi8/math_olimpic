//! As regras do validador do currículo e o tipo do erro (as peças comuns vêm de `validacao`).

use super::{AULAS_POR_BLOCO_MAX, VERSAO_FORMATO};
use crate::validacao::{ErroValidacao, RegrasComuns, regras};

regras! {
    RegraCurriculo;
    Json => "json", "sintaxe quebrada, campo ausente, desconhecido ou de tipo errado, texto sobrando";
    VersaoFormato => "versao-formato", format!("versao_formato diferente da suportada ({VERSAO_FORMATO})");
    IdInvalido => "id-invalido", "id fora do padrão kebab-case (minúsculas, dígitos e hífens)";
    IdDuplicado => "id-duplicado", "id repetido (áreas, tópicos, blocos, fontes e evidências dividem o mesmo espaço)";
    TextoVazio => "texto-vazio", "texto obrigatório vazio ou só com espaços";
    ReferenciaInexistente => "referencia-inexistente", "área, pré-requisito, tópico de bloco, fonte ou tópico da classificação que apontam para um id que não existe";
    PreRequisitoCiclo => "pre-requisito-ciclo", "tópico que é, direta ou indiretamente, pré-requisito de si mesmo";
    TopicoSemFonte => "topico-sem-fonte", "tópico sem nenhuma questão classificada e sem evidência";
    ProvaInvalida => "prova-invalida", "prova fora das provas-alvo, nível diferente do da prova, ano fora da faixa, fase que a prova não tem (ou faltando), edição repetida nas fontes, evidência sem questão ou fonte pública sem URL";
    ClassificacaoIncompleta => "classificacao-incompleta", "fonte sem questões, ou com questões classificadas diferentes de exatamente 1 até o total (falta, repetida ou fora da faixa)";
    ProvaSemAmostra => "prova-sem-amostra", "prova-alvo sem nenhuma fonte";
    BlocoCobertura => "bloco-cobertura", "tópico em nenhum bloco ou em dois blocos, ou bloco vazio";
    OrdemDeEnsino => "ordem-de-ensino", "tópico antes de um pré-requisito na ordem dos blocos";
    AulasPrevistas => "aulas-previstas", format!("aulas_previstas igual a 0, mais aulas do que as previstas, ou bloco com mais de {AULAS_POR_BLOCO_MAX} aulas previstas");
    AulaRepetida => "aula-repetida", "mesma aula em dois tópicos";
    AulaNaoMapeada => "aula-nao-mapeada", "aula da pasta aulas/ que nenhum tópico lista (só em conferir_aulas)";
    AulaInexistente => "aula-inexistente", "aula listada por um tópico que não existe na pasta aulas/ (só em conferir_aulas)";
}

impl RegrasComuns for RegraCurriculo {
    const VERSAO_FORMATO: Self = RegraCurriculo::VersaoFormato;
    const ID_INVALIDO: Self = RegraCurriculo::IdInvalido;
    const ID_DUPLICADO: Self = RegraCurriculo::IdDuplicado;
    const TEXTO_VAZIO: Self = RegraCurriculo::TextoVazio;
}

/// Uma violação das regras do currículo: onde (caminho do campo), qual regra e a mensagem em português.
pub type ErroCurriculo = ErroValidacao<RegraCurriculo>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn codigos_unicos_e_ida_e_volta() {
        assert_eq!(RegraCurriculo::TODAS.len(), 17);
        let codigos: HashSet<_> = RegraCurriculo::TODAS.iter().map(|r| r.codigo()).collect();
        assert_eq!(codigos.len(), 17);
        for &r in RegraCurriculo::TODAS {
            assert_eq!(RegraCurriculo::de_codigo(r.codigo()), Some(r));
            assert!(!r.descricao().is_empty());
        }
        assert_eq!(RegraCurriculo::de_codigo("nao-existe"), None);
    }

    #[test]
    fn descricoes_usam_as_constantes() {
        assert!(
            RegraCurriculo::AulasPrevistas
                .descricao()
                .contains(&AULAS_POR_BLOCO_MAX.to_string())
        );
        assert!(
            RegraCurriculo::VersaoFormato
                .descricao()
                .contains(&VERSAO_FORMATO.to_string())
        );
    }
}
