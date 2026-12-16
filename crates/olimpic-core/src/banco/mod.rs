//! O banco de questões: listas de questões (`banco/<id>.json`, uma lista por arquivo) no estilo de cada prova-alvo,
//! carregadas em tipos Rust e validadas. Objetivas (OBMEP 1ª fase e Canguru) têm gabarito de múltipla escolha;
//! discursivas (OBMEP 2ª fase, OBM e OPM) têm itens com **critérios de correção** com pontos. Uma lista marcada como
//! `simulado` só é aceita se tem o número de questões, o estilo e a ordem de valores oficiais da prova.
//!
//! ```text
//! let lista = olimpic_core::banco::carregar(texto)?;     // Result<ListaValida, Vec<ErroBanco>>
//! let erros = olimpic_core::banco::conferir_banco(&listas, &mapa); // tópicos e ids entre listas
//! ```
//!
//! O validador devolve **todas** as violações, em português, cada uma com o caminho do campo
//! (`questoes[3].gabarito.discursiva.itens[0].criterios[1].pontos`) e o código da regra. `cargo test -p olimpic-core
//! --test banco` valida a pasta `banco/` do repositório. Uma lista mínima e válida, para copiar, está em
//! `crates/olimpic-core/tests/fixtures/banco/minima.json`. O procedimento dos lotes de conteúdo está em
//! `docs/planos/banco-e-simulados.md`.
//!
//! # Campos
//!
//! Todo objeto rejeita campo desconhecido. Ids são kebab-case. **Espaços de id:** a lista e as suas questões dividem
//! um espaço (e, entre listas, [`conferir_banco`] confere o mesmo); dentro de **cada questão**, a referência, os
//! erros previstos, os itens e os critérios têm um espaço próprio (por isso `a`, `b` e `ref` repetem entre questões).
//!
//! - Lista: `versao_formato` (`1`), `id` (igual ao nome do arquivo), `titulo`, `simulado?` (um [`Estilo`]: a lista é
//!   um simulado completo desse estilo) e `questoes[]` (ao menos uma).
//! - Questão: `id`, `estilo` (`obmep-f1`, `obmep-f2`, `canguru`, `obm`, `opm`), `topico` (id de tópico do mapa
//!   curricular), `valor` (os pontos na prova), `referencia`, `enunciado`, `figura?`, `erros_previstos[]` (ao menos
//!   [`ERROS_PREVISTOS_MIN`]), `gabarito`, `solucao[]` (a solução comentada, um passo por texto) e `ideia` (a
//!   ideia-chave em uma frase, metodologia 6.2).
//! - `referencia` é a [`Referencia`](crate::aula::Referencia) das aulas: `prova` (a do estilo), `nivel`, `ano`,
//!   `fase` (só na OBMEP, a do estilo), `questao` (obrigatória), `observacao` (o que foi aproveitado: a estrutura,
//!   nunca o enunciado). `erros_previstos[]` é o [`ErroPrevisto`](crate::aula::ErroPrevisto) das aulas.
//! - `figura`: texto monoespaçado, cada linha com até [`FIGURA_COLUNAS_MAX`] caracteres.
//! - `gabarito`: `{"objetiva": {"alternativas": [{"texto": "…", "erro?": "<id>"}, …], "correta": "A"}}` (sempre
//!   [`ALTERNATIVAS`](crate::aula::ALTERNATIVAS) alternativas, como nas aulas) ou
//!   `{"discursiva": {"itens": [...]}}`. O tipo do gabarito é o do estilo.
//! - Item de discursiva: `id`, `enunciado`, `resposta?` (numérica ou múltipla escolha, como nas aulas) e
//!   `criterios[]`: `id`, `tipo` (`resposta` ou `justificativa`), `descricao`, `pontos` (ao menos 1) e `erro?` (o erro
//!   previsto revelado quando o aluno **não** cumpre o critério). Cada item tem ao menos um critério `justificativa`
//!   (na OBMEP, resposta sem justificativa não conta); o critério `resposta` existe se, e só se, o item tem `resposta`,
//!   e é um só. A soma dos pontos de todos os critérios da questão é o `valor` dela.
//!
//! Todo erro previsto tem de ser apontado por uma alternativa, um valor numérico errado ou um critério.
//!
//! # Regras
//!
//! As 21 regras (código e o que rejeitam) estão em [`RegraBanco`]; `RegraBanco::TODAS` as lista com
//! `descricao()`. `topico-inexistente` e o `id-duplicado` entre listas só saem de [`conferir_banco`].
//!
//! # Formato oficial das provas
//!
//! [`FORMATOS_OFICIAIS`] é a tabela única de número de questões, tempo, valor de cada questão e regra da nota de
//! cada estilo, com a fonte e as suposições de cada entrada no campo `fonte` (pesquisados em 2026-12-07; mudar um
//! número de uma edição futura é mexer lá). Em resumo: OBMEP 1ª fase, 20 questões objetivas de 1 ponto em 2h30;
//! OBMEP 2ª fase, 6 discursivas de 20 pontos em 3h; Canguru E, 24 objetivas de 3, 4 e 5 pontos (8 de cada) em 1h40,
//! com desconto de 25% por erro e 24 pontos de bônus; OBM Nível 1, 5 discursivas de 50 pontos em 4h30; OPM, 7
//! discursivas de 2 a 6 pontos (não decrescentes) em 4h30, valendo as 5 maiores notas, com calculadora. Suposições: a
//! faixa de valores da OPM é a observada nas capas de 4 edições (não uma regra publicada); na OBMEP 2ª fase cada
//! questão vale 20 (o regulamento diz "até 20"); no Canguru só a resposta errada perde pontos (o app marca uma só
//! alternativa).

mod erro;
mod estilo;
mod tipos;
mod validar;

use std::path::{Path, PathBuf};

pub use erro::{ErroBanco, RegraBanco};
pub use estilo::{
    Estilo, FORMATOS_OFICIAIS, FormatoOficial, RegraDaNota, TipoQuestao, Valores, rotulo_de_minutos,
};
pub use tipos::*;
pub use validar::validar;

use crate::curriculo::MapaValido;
use crate::validacao::{Coletor, carregar_pasta, ler_json};

/// Versão do formato que este código entende.
pub const VERSAO_FORMATO: u32 = 1;
/// Menor número de erros previstos por questão.
pub const ERROS_PREVISTOS_MIN: usize = 1;
/// Maior largura, em caracteres, de uma linha de figura.
pub const FIGURA_COLUNAS_MAX: usize = 40;

/// Ids de exemplo das mensagens de `id-invalido`, e o que o espaço de ids de lista e questão não admite.
pub(crate) const ID_EXEMPLO_LISTA: &str = "obmep-f1-1";
pub(crate) const ID_EXEMPLO_QUESTAO: &str = "obmep-f1-1-q01";
pub(crate) const ID_REPETIDO_LISTA: &str =
    "ids de lista e de questão não se repetem, nem na mesma lista nem entre listas";

/// Uma lista que passou no validador: só nasce por [`carregar`] ou [`ListaValida::nova`].
#[derive(Debug, Clone, PartialEq)]
pub struct ListaValida(Lista);

impl ListaValida {
    /// Valida a lista montada em código.
    pub fn nova(lista: Lista) -> Result<Self, Vec<ErroBanco>> {
        let erros = validar(&lista);
        if erros.is_empty() {
            Ok(Self(lista))
        } else {
            Err(erros)
        }
    }

    pub fn lista(&self) -> &Lista {
        &self.0
    }
}

/// Lê o JSON de uma lista e a valida. Erro de estrutura devolve um só erro `json` (a leitura para no primeiro); uma
/// lista bem formada devolve todas as violações das regras.
pub fn carregar(texto: &str) -> Result<ListaValida, Vec<ErroBanco>> {
    let lista: Lista = ler_json(texto).map_err(|(caminho, mensagem)| {
        vec![ErroBanco::novo(RegraBanco::Json, caminho, mensagem)]
    })?;
    ListaValida::nova(lista)
}

/// Todas as listas de uma pasta, já validadas, na ordem de nome do arquivo. Erro se algum arquivo for ilegível ou a
/// lista for inválida: a mensagem cita o arquivo e as violações. **Só para testes e ferramentas**.
pub fn listas_da_pasta(pasta: &Path) -> Result<Vec<(PathBuf, ListaValida)>, String> {
    carregar_pasta(pasta, carregar)
}

/// Confere o conjunto de listas contra o mapa curricular: `id-duplicado` de lista ou de questão que repete um id de
/// uma lista anterior e `topico-inexistente`. O caminho é `<id da lista>/<campo>`, como
/// `obmep-f1-1/questoes[3].topico`.
pub fn conferir_banco(listas: &[ListaValida], mapa: &MapaValido) -> Vec<ErroBanco> {
    let mut c = Coletor::novo();
    let mut ids = crate::validacao::EspacoDeIds::novo();
    for lista in listas.iter().map(ListaValida::lista) {
        let l = &lista.id;
        c.registrar_id(
            &mut ids,
            format!("{l}/id"),
            l,
            ID_EXEMPLO_LISTA,
            ID_REPETIDO_LISTA,
        );
        for (i, q) in lista.questoes.iter().enumerate() {
            c.registrar_id(
                &mut ids,
                format!("{l}/questoes[{i}].id"),
                &q.id,
                ID_EXEMPLO_QUESTAO,
                ID_REPETIDO_LISTA,
            );
            if mapa.topico(&q.topico).is_none() {
                c.erro(
                    RegraBanco::TopicoInexistente,
                    format!("{l}/questoes[{i}].topico"),
                    format!("o tópico `{}` não existe no mapa curricular", q.topico),
                );
            }
        }
    }
    c.terminar()
}
