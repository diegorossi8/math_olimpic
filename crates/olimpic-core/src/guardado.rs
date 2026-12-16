//! Leitura defensiva de um arquivo guardado e versionado (caderno de erros, histórico de provas).
//!
//! Regra 9 de [`crate::motor::atendimento`]: um guardado que não dá para ler (JSON quebrado ou de outra versão) **nunca
//! é apagado** — o app preserva o texto original, numa chave à parte, e começa vazio. Esta peça só decide o que se leu;
//! quem guarda é o app.

use serde::Deserialize;
use serde::de::DeserializeOwned;

/// O que se leu do guardado.
#[derive(Debug, Clone, PartialEq)]
pub enum Leitura<T> {
    /// Nada guardado ainda.
    Vazio,
    Lido(T),
    /// JSON quebrado ou de outra versão: o app preserva o texto original e começa vazio.
    Ilegivel {
        motivo: String,
    },
}

impl<T> Leitura<T> {
    /// Converte o que foi lido, sem mexer em `Vazio` e `Ilegivel`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Leitura<U> {
        match self {
            Leitura::Vazio => Leitura::Vazio,
            Leitura::Lido(t) => Leitura::Lido(f(t)),
            Leitura::Ilegivel { motivo } => Leitura::Ilegivel { motivo },
        }
    }
}

#[derive(Deserialize)]
struct CabecalhoLido {
    versao: u32,
}

/// Lê um arquivo `{"versao": N, ...}`. `nome` entra na mensagem de versão ("versão 2 do caderno; este app lê a
/// versão 1").
pub(crate) fn ler_versionado<A: DeserializeOwned>(
    texto: Option<&str>,
    versao: u32,
    nome: &str,
) -> Leitura<A> {
    let Some(texto) = texto else {
        return Leitura::Vazio;
    };
    match serde_json::from_str::<CabecalhoLido>(texto) {
        Err(e) => {
            return Leitura::Ilegivel {
                motivo: e.to_string(),
            };
        }
        Ok(c) if c.versao != versao => {
            return Leitura::Ilegivel {
                motivo: format!(
                    "versão {} do {nome}; este app lê a versão {versao}",
                    c.versao
                ),
            };
        }
        Ok(_) => {}
    }
    match serde_json::from_str::<A>(texto) {
        Ok(a) => Leitura::Lido(a),
        Err(e) => Leitura::Ilegivel {
            motivo: e.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize, Debug, PartialEq)]
    struct Arquivo {
        itens: Vec<u8>,
    }

    fn ler(texto: Option<&str>) -> Leitura<Arquivo> {
        ler_versionado(texto, 1, "teste")
    }

    #[test]
    fn vazio_quebrado_outra_versao_e_lido() {
        assert_eq!(ler(None), Leitura::Vazio);
        assert_eq!(
            ler(Some(r#"{"versao": 1, "itens": [1, 2]}"#)),
            Leitura::Lido(Arquivo { itens: vec![1, 2] })
        );
        for quebrado in ["{", "", "[]", r#"{"versao": 1}"#] {
            assert!(
                matches!(ler(Some(quebrado)), Leitura::Ilegivel { .. }),
                "{quebrado}"
            );
        }
        let Leitura::Ilegivel { motivo } = ler(Some(r#"{"versao": 2, "itens": []}"#)) else {
            panic!("a versão 2 não é legível");
        };
        assert_eq!(motivo, "versão 2 do teste; este app lê a versão 1");
    }

    #[test]
    fn map_converte_so_o_lido() {
        assert_eq!(Leitura::Lido(2).map(|n| n * 2), Leitura::Lido(4));
        assert_eq!(Leitura::<u8>::Vazio.map(|n| n * 2), Leitura::Vazio);
        let ruim: Leitura<u8> = Leitura::Ilegivel { motivo: "x".into() };
        assert_eq!(
            ruim.map(|n| n * 2),
            Leitura::Ilegivel { motivo: "x".into() }
        );
    }
}
