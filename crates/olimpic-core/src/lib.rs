//! Lógica pura do Olimpic: regras de negócio, números e textos do domínio.
//!
//! Regras deste crate (conferidas pelo portão):
//! - sem UI e sem dependências de interface (`egui`, `eframe`, `web-sys`, `wasm-bindgen`); só `serde`,
//!   `serde_json` e `serde_path_to_error` (Rust puro, compilam para WASM) para o formato das aulas;
//! - sem relógio nem aleatoriedade implícitos: tempo e semente entram como parâmetro.

pub mod alunos;
pub mod aula;
pub mod avaliacao;
pub mod banco;
pub mod cadastro;
pub mod caderno;
pub mod catalogo;
pub mod curriculo;
pub mod data;
pub mod discursiva;
pub mod guardado;
pub mod historico;
pub mod identidade;
pub mod motor;
pub mod ocupacao;
pub(crate) mod pasta_json;
pub mod prontidao;
pub mod prova;
pub mod rascunho;
pub(crate) mod relogio;
pub mod sala;
pub mod sessao;
pub(crate) mod sorteio;
#[cfg(test)]
pub(crate) mod teste_aux;
pub mod trilha;
pub mod turma;
pub(crate) mod validacao;
pub mod voz;
