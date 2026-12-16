//! Formato de aula: um arquivo JSON por aula, carregado em tipos Rust e validado contra a metodologia
//! (`metodologia.md`, seções 2.2, 2.4, 4.2, 6.2 e 6.3).
//!
//! ```text
//! let aula = olimpic_core::aula::carregar(texto)?;   // Result<AulaValida, Vec<ErroAula>>
//! ```
//!
//! O validador devolve **todas** as violações, em português, cada uma com o caminho do campo
//! (`etapas[3].passos[2].pergunta.variacao.funcao: ...`) e o código da regra. No terminal:
//! `cargo run -p olimpic-core --bin validar-aula -- <arquivo|pasta>...` (`--regras` lista as regras). O `cargo test`
//! valida todas as aulas de `aulas/`. Uma aula mínima e válida, para copiar, está em
//! `crates/olimpic-core/tests/fixtures/aulas/minima.json`.
//!
//! # Campos
//!
//! Todo objeto rejeita campo desconhecido (um `"funçao"` com erro de digitação é acusado). Os campos opcionais podem
//! faltar. Ids (aula, referências, erros, regiões, entradas e perguntas) são kebab-case (`q-ancora-1`) e os de
//! referências, erros, regiões, entradas e perguntas **não se repetem entre si**.
//!
//! - `versao_formato`: `1`. `id`, `titulo`, `topico`.
//! - `plano`: `ponto_central`, `ponto_dificil`, `ponto_chave`, `pre_requisito` (todos com texto).
//! - `referencias[]`: `id`, `prova` (um dos nomes de [`PROVAS_ALVO`](crate::identidade::PROVAS_ALVO)), `nivel`, `ano`,
//!   `fase?`, `questao?`, `observacao` (o que foi aproveitado: a estrutura, nunca o enunciado).
//! - `erros_previstos[]` (ao menos 2): `id`, `tipo` (`leitura`, `conceito`, `estrategia`, `execucao`, `verificacao`),
//!   `descricao`, `origem`, `reacao`. Cada erro tem de ser apontado por uma alternativa ou resposta numérica. O formato
//!   exige ao menos [`ERROS_PREVISTOS_MIN`]; a metodologia 6.3 pede de 2 a 3 e o formato aceita mais de propósito.
//! - `quadro.regioes[]`: `id`, `titulo`, `entradas[]` (`id`, `texto`). O quadro é desenhado de antemão; a posição de
//!   cada entrada é a ordem declarada. O texto é só texto (com `\n`).
//! - `etapas[]`: exatamente as 6 de [`ORDEM_ETAPAS`], nesta ordem (`revisao`, `ancora`, `exploracao`, `variacao`,
//!   `sintese`, `pratica_individual`), cada uma com `minutos` e `passos[]`. A soma dos `minutos` fica entre
//!   [`AULA_MINUTOS_MIN`] e [`AULA_MINUTOS_MAX`] (metodologia 4.2: aula de 40 a 45 minutos).
//!   A âncora escreve o problema no quadro e tem 0 ou 1 pergunta de uso `ancora`: a metodologia 4.2 pede um problema
//!   que torne o conceito necessário, não que o aluno o tente antes de o professor resolvê-lo.
//!
//! # Passos (como o motor os percorre)
//!
//! | Passo | O motor ([`crate::motor`]) |
//! |---|---|
//! | `{"fala": "…"}` | mostra a legenda e fala a frase; dura `max(`[`FALA_MIN_S`](crate::motor::FALA_MIN_S)`, palavras ×` [`SEGUNDOS_POR_PALAVRA`](crate::motor::SEGUNDOS_POR_PALAVRA)`)` |
//! | `{"escrever": "<id da entrada>"}` | revela a entrada, letra a letra, na posição planejada do quadro (cada entrada, uma vez); dura `max(`[`ESCREVER_MIN_S`](crate::motor::ESCREVER_MIN_S)`, caracteres ×` [`SEGUNDOS_POR_CARACTERE`](crate::motor::SEGUNDOS_POR_CARACTERE)`)` |
//! | `{"pausa": <segundos>}` | espera (de 1 a [`PAUSA_MAX_S`]) |
//! | `{"pergunta": {…}}` | **para** e espera: o motor só segue quando o aluno responde ou pula (`seguir`); não tem duração |
//! | `{"apagar": "<id da entrada>"}` | só no fim da aula; remove a entrada e dura [`APAGAR_S`](crate::motor::APAGAR_S) |
//!
//! Antes do 1º passo há uma abertura de [`ABERTURA_S`](crate::motor::ABERTURA_S) s, em que a lousa mostra a
//! saudação. Os `minutos` das etapas são o tempo planejado da aula (com as respostas); o motor não os usa.
//!
//! Pergunta: `id`, `uso` (`verificacao`, `ancora`, `variacao`, `saida`, `pratica`; cada etapa aceita só alguns, ver
//! [`TipoEtapa::usos_permitidos`]), `enunciado`, `resposta`, `explicacao`, e conforme o uso `referencia` (obrigatória em
//! `ancora` e `pratica`), `variacao` (obrigatório em `variacao`) e `nivel` (`base`, `variacao` ou `extensao`;
//! obrigatório em `pratica`). A tarefa individual cobre os três níveis (metodologia 6.3): ao menos uma pergunta de
//! `pratica` em cada um.
//!
//! - `resposta`: `{"numerica": {"valor": "12", "tolerancia?": "0,5", "unidade?": "…", "erros?": [{"valor": "10", "erro": "<id>"}]}}`
//!   (o número é **texto**: `"12"`, `"4,5"`, `"9/2"`; ver [`Numero`]) ou
//!   `{"multipla_escolha": {"alternativas": [{"texto": "…", "erro?": "<id>"}, …], "correta": "C"}}` (sempre
//!   [`ALTERNATIVAS`] alternativas).
//! - `variacao`: `funcao`, `muda`, `permanece`, `categorias[]`, `padrao` (`contraste`, `separacao`, `generalizacao`,
//!   `fusao`) e `formato` (`um_problema_muitas_variacoes`, `um_problema_muitas_solucoes`,
//!   `muitos_problemas_uma_solucao`). A sequência tem de ter de [`VARIACAO_MIN`] a [`VARIACAO_MAX`] itens (a
//!   metodologia 6.3 pede de 4 a 6; o formato aceita até [`VARIACAO_MAX`] por causa da aula piloto, ROADMAP), cobrir
//!   `nao_padrao`, `contraexemplo` ou `impossibilidade`, `caso_limite`, `inversao` e `generalizacao`, e terminar em
//!   `generalizacao`. `impossibilidade` conta como contraexemplo: é o caso em que a afirmação "sempre tem solução"
//!   falha, e mostra por que a condição importa; o `caso_limite` (metodologia 2.2 e 6.2) é outra categoria e não
//!   é substituído por ela.
//!
//! O limite dos caminhos de erro de estrutura (campo ausente, desconhecido, tipo errado) é o do `serde_path_to_error`:
//! para dentro de um passo ou de uma resposta o caminho inclui o nome da variante (`...passos[2].pergunta.resposta`).
//!
//! # Como o aluno responde
//!
//! Quando o professor para numa pergunta, o aluno responde (alternativa de A a E, ou número: `8`, `-3`, `3/4`, `0,75`) e
//! vê o feedback na hora. As regras completas estão em [`crate::motor::atendimento`]; o que importa a quem escreve aulas:
//!
//! - **Tentativas:** o item de `saida` vale na 1ª tentativa; os demais usos têm 2. Entre as tentativas o aluno vê o
//!   diagnóstico e a reação do professor, mas não a resposta certa; ao fim, vê a resposta certa e a `explicacao`.
//! - **`reacao`:** aparece como **fala do professor** (legenda e voz) quando o aluno comete o erro. Escreva-a como fala
//!   dirigida ao aluno ("Teste 10 e 10: a diferença dá 0, e não 4. Volte ao diagrama."), não como nota sobre ele.
//! - **`erro`** de uma alternativa, ou de um item de `erros` numérico, liga a resposta errada ao erro previsto: o
//!   painel mostra o tipo, a `descricao` e a `origem` dele. Resposta errada sem esse vínculo é um erro **emergente**
//!   (*shēngchéng*, metodologia 2.4): o painel diz "erro não previsto pela aula".
//! - **Caderno de erros:** toda pergunta errada entra no caderno do aluno, com revisões em +1 dia, +1 semana e +1 mês;
//!   a `explicacao` vai junto, então escreva-a pensando em quem a relê dias depois.

mod erro;
mod numero;
mod pasta;
pub(crate) mod resposta;
mod tipos;
mod validar;

pub use crate::validacao::jsons_da_pasta;
use crate::validacao::{descrever_erros, ler_json};
pub use erro::{ErroAula, Regra};
pub use numero::{ErroNumero, Numero};
pub use pasta::aulas_da_pasta;
pub use tipos::*;
pub use validar::validar;

/// Versão do formato que este código entende.
pub const VERSAO_FORMATO: u32 = 1;
/// Menor e maior número de itens da sequência de variação aceitos pelo formato. A metodologia 6.3 pede de 4 a
/// [`VARIACAO_PEDIDA_MAX`]; o ROADMAP (aula piloto) leva o teto a [`VARIACAO_MAX`].
pub const VARIACAO_MIN: usize = 4;
pub const VARIACAO_MAX: usize = 8;
/// Maior número de itens de variação que a metodologia 6.3 pede.
pub const VARIACAO_PEDIDA_MAX: usize = 6;
/// Menor número de itens de saída (metodologia 6.3).
pub const SAIDA_MIN: usize = 3;
/// Menor número de erros previstos (metodologia 6.3 pede de 2 a [`ERROS_PREVISTOS_PEDIDOS_MAX`]; mais é aceito).
pub const ERROS_PREVISTOS_MIN: usize = 2;
/// Maior número de erros previstos que a metodologia 6.3 pede.
pub const ERROS_PREVISTOS_PEDIDOS_MAX: usize = 3;
/// Soma dos minutos das etapas: a aula típica tem de 40 a 45 minutos (metodologia 4.2).
pub const AULA_MINUTOS_MIN: u32 = 40;
pub const AULA_MINUTOS_MAX: u32 = 45;
/// Alternativas de toda múltipla escolha.
pub const ALTERNATIVAS: usize = 5;
/// Maior pausa, em segundos.
pub const PAUSA_MAX_S: u16 = 600;
pub use crate::identidade::{ANO_MAX, ANO_MIN};

/// Uma aula que passou no validador: só nasce por [`carregar`] ou [`AulaValida::nova`].
#[derive(Debug, Clone, PartialEq)]
pub struct AulaValida(Aula);

impl AulaValida {
    /// Valida a aula montada em código.
    pub fn nova(aula: Aula) -> Result<Self, Vec<ErroAula>> {
        let erros = validar(&aula);
        if erros.is_empty() {
            Ok(Self(aula))
        } else {
            Err(erros)
        }
    }

    pub fn aula(&self) -> &Aula {
        &self.0
    }
}

/// Lê o JSON de uma aula e a valida. Erro de estrutura devolve um só erro `json` (a leitura para no primeiro);
/// uma aula bem formada devolve todas as violações das regras.
pub fn carregar(texto: &str) -> Result<AulaValida, Vec<ErroAula>> {
    let aula: Aula = ler_json(texto)
        .map_err(|(caminho, mensagem)| vec![ErroAula::novo(Regra::Json, caminho, mensagem)])?;
    AulaValida::nova(aula)
}

/// Texto de ajuda do `validar-aula`.
pub const USO_VALIDAR: &str = "\
uso: validar-aula [--regras] [--help] <arquivo.json|pasta>...

Valida aulas (JSON) contra o formato e a metodologia. Cada pasta vale pelos seus .json diretos, em ordem de nome.
  --regras   lista as regras do validador
  --help     esta ajuda
Saída: 0 se todas as aulas são válidas, 1 se alguma é inválida, 2 em uso errado ou arquivo ilegível.";

/// Uma linha por aula validada: `ok: ...` ou `ERRO: ...` seguido de uma linha por problema.
pub fn descrever_resultado(arquivo: &str, r: &Result<AulaValida, Vec<ErroAula>>) -> String {
    match r {
        Ok(v) => {
            let a = v.aula();
            format!(
                "ok: {arquivo} — {} ({} etapas, {} passos, {} perguntas)",
                a.titulo,
                a.etapas.len(),
                a.passos().count(),
                a.perguntas().count()
            )
        }
        Err(erros) => descrever_erros(arquivo, erros),
    }
}

/// Uma linha `"{codigo}  {descricao}"` por regra.
pub fn listar_regras() -> String {
    Regra::TODAS
        .iter()
        .map(|r| format!("{}  {}", r.codigo(), r.descricao()))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMA: &str = include_str!("../../tests/fixtures/aulas/minima.json");

    #[test]
    fn descrever_resultado_ok_e_erro() {
        let ok = carregar(MINIMA);
        assert_eq!(
            descrever_resultado("a.json", &ok),
            "ok: a.json — Soma e diferença (fixture mínima de teste) (6 etapas, 23 passos, 12 perguntas)"
        );
        let erros = vec![
            ErroAula::novo(Regra::TextoVazio, "titulo", "vazio"),
            ErroAula::novo(Regra::Json, "", "quebrou"),
        ];
        assert_eq!(
            descrever_resultado("b.json", &Err(erros)),
            "ERRO: b.json — 2 problema(s)\n  titulo: vazio\n  (raiz): quebrou"
        );
    }

    #[test]
    fn regras_listadas_uma_por_linha() {
        let l = listar_regras();
        assert_eq!(l.lines().count(), Regra::TODAS.len());
        assert!(l.lines().next().unwrap().starts_with("json  "));
    }

    #[test]
    fn nova_valida_a_aula_montada_em_codigo() {
        let mut aula: Aula = serde_json::from_str(MINIMA).unwrap();
        assert!(AulaValida::nova(aula.clone()).is_ok());
        aula.titulo.clear();
        assert_eq!(AulaValida::nova(aula).unwrap_err().len(), 1);
    }
}
