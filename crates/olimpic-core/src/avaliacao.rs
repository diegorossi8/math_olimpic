//! Avaliação da resposta do aluno: lê o que ele digitou, confere com o gabarito e liga a resposta errada ao erro
//! previsto da aula (regra 2 de [`crate::motor::atendimento`]). Sem estado: só funções puras.

use crate::aula::{
    Aula, ErroNumero, ErroPrevisto, Letra, MultiplaEscolha, Numero, Pergunta, Resposta, UsoPergunta,
};

/// Tentativas dos itens de saída (valem na 1ª tentativa).
pub const TENTATIVAS_SAIDA: u8 = 1;
/// Tentativas dos demais usos de pergunta.
pub const TENTATIVAS_PADRAO: u8 = 2;

/// Exemplos de resposta numérica, na dica do campo e na mensagem de texto que não é número.
pub const EXEMPLOS_NUMERO: &str = "8, -3, 3/4 ou 0,75";

/// Pergunta que o professor faz diante de um erro que a aula não previu (erro emergente, metodologia 2.4), no
/// diagnóstico e na fala.
pub const PERGUNTA_ERRO_EMERGENTE: &str = "Em que passo o raciocínio deixou de valer?";

/// Dica do campo de resposta numérica.
pub fn dica_entrada() -> String {
    format!("ex.: {EXEMPLOS_NUMERO}")
}

/// Quem deixou de prever o erro: a aula (pergunta de aula) ou a questão (prova ou treino do banco).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FonteDoErro {
    Aula,
    Questao,
}

impl FonteDoErro {
    /// Como o aluno lê a fonte: "aula" ou "questão".
    pub fn nome(self) -> &'static str {
        match self {
            FonteDoErro::Aula => "aula",
            FonteDoErro::Questao => "questão",
        }
    }
}

/// Linha de diagnóstico de uma resposta errada que a aula não previu (erro emergente, metodologia 2.4).
pub fn diagnostico_nao_previsto() -> String {
    diagnostico_nao_previsto_por(FonteDoErro::Aula)
}

/// Como [`diagnostico_nao_previsto`], dizendo quem não previu o erro.
pub fn diagnostico_nao_previsto_por(fonte: FonteDoErro) -> String {
    format!(
        "Diagnóstico: erro não previsto pela {}. {PERGUNTA_ERRO_EMERGENTE}",
        fonte.nome()
    )
}

/// Quantas tentativas o aluno tem numa pergunta de `uso` (regra 1).
pub fn tentativas(uso: UsoPergunta) -> u8 {
    match uso {
        UsoPergunta::Saida => TENTATIVAS_SAIDA,
        _ => TENTATIVAS_PADRAO,
    }
}

/// Por que o texto digitado não vale como resposta (e não gasta tentativa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroEntrada {
    Vazia,
    NaoENumero,
    DenominadorZero,
    GrandeDemais,
}

impl ErroEntrada {
    /// A mensagem para o aluno; `texto` é o que ele digitou.
    pub fn mensagem(&self, texto: &str) -> String {
        match self {
            ErroEntrada::Vazia => "Digite a sua resposta.".to_string(),
            ErroEntrada::NaoENumero => format!(
                "Não entendi “{}”. Escreva um número como {EXEMPLOS_NUMERO}.",
                texto.trim()
            ),
            ErroEntrada::DenominadorZero => "Não existe fração com denominador 0.".to_string(),
            ErroEntrada::GrandeDemais => {
                "Esse número é grande demais. Confira a conta.".to_string()
            }
        }
    }
}

impl std::fmt::Display for ErroEntrada {
    /// Uma frase curta, sem o texto digitado (para o log e para erros que embrulham este; a tela usa
    /// [`ErroEntrada::mensagem`]).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ErroEntrada::Vazia => "resposta vazia",
            ErroEntrada::NaoENumero => "o texto não é um número",
            ErroEntrada::DenominadorZero => "fração com denominador 0",
            ErroEntrada::GrandeDemais => "número grande demais",
        })
    }
}

impl From<ErroNumero> for ErroEntrada {
    fn from(e: ErroNumero) -> Self {
        match e {
            ErroNumero::Vazio => ErroEntrada::Vazia,
            ErroNumero::Invalido { .. } => ErroEntrada::NaoENumero,
            ErroNumero::DenominadorZero => ErroEntrada::DenominadorZero,
            ErroNumero::GrandeDemais => ErroEntrada::GrandeDemais,
        }
    }
}

/// `texto` sem a `unidade` do fim (sem diferenciar maiúsculas) e sem espaços nas pontas.
fn sem_unidade<'a>(texto: &'a str, unidade: Option<&str>) -> &'a str {
    let t = texto.trim();
    let Some(u) = unidade.map(str::trim).filter(|u| !u.is_empty()) else {
        return t;
    };
    let n = u.chars().count();
    let total = t.chars().count();
    if total < n {
        return t;
    }
    let corte = t.char_indices().nth(total - n).map_or(t.len(), |(i, _)| i);
    if t[corte..].to_lowercase() == u.to_lowercase() {
        t[..corte].trim()
    } else {
        t
    }
}

/// Lê a resposta numérica digitada: tira a `unidade` do fim, troca "−" e "–" por "-", tira o "+" da frente e os
/// espaços internos ("3 / 4" é "3/4") e lê com [`Numero::ler`] (`8`, `-3`, `3/4`, `0,75`, `0.75`).
pub fn ler_resposta_numerica(texto: &str, unidade: Option<&str>) -> Result<Numero, ErroEntrada> {
    let t: String = sem_unidade(texto, unidade)
        .chars()
        .map(|c| {
            if matches!(c, '\u{2212}' | '\u{2013}') {
                '-'
            } else {
                c
            }
        })
        .filter(|c| !c.is_whitespace())
        .collect();
    let t = t.strip_prefix('+').unwrap_or(&t);
    Ok(Numero::ler(t)?)
}

/// O que o aluno respondeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RespostaDada {
    Alternativa(Letra),
    /// `texto` é o que ele digitou; `valor`, o que a leitura entendeu.
    Numero {
        valor: Numero,
        texto: String,
    },
}

/// "A) 10": a letra e o texto da alternativa.
pub fn rotulo_alternativa(letra: Letra, texto: &str) -> String {
    format!("{}) {texto}", letra.nome())
}

/// O rótulo da alternativa `letra` de `mc` ("A) 10"; sem texto se a letra não existe).
pub fn rotulo_da_alternativa(mc: &MultiplaEscolha, letra: Letra) -> String {
    let texto = mc
        .alternativas
        .get(letra.indice())
        .map_or("", |a| a.texto.as_str());
    rotulo_alternativa(letra, texto)
}

fn com_unidade(valor: &str, unidade: Option<&str>) -> String {
    match unidade {
        Some(u) if !u.trim().is_empty() => format!("{valor} {}", u.trim()),
        _ => valor.to_string(),
    }
}

impl RespostaDada {
    /// A resposta como o aluno a lê: "A) 10", ou o texto digitado (com a unidade, se a pergunta tem).
    pub fn texto(&self, p: &Pergunta) -> String {
        self.texto_de(&p.resposta)
    }

    /// Como [`RespostaDada::texto`], para o gabarito `r` solto (o item de uma questão de prova, por exemplo).
    pub fn texto_de(&self, r: &Resposta) -> String {
        match (self, r) {
            (RespostaDada::Alternativa(letra), Resposta::MultiplaEscolha(mc)) => {
                rotulo_da_alternativa(mc, *letra)
            }
            (RespostaDada::Numero { texto, .. }, Resposta::Numerica(n)) => com_unidade(
                sem_unidade(texto, n.unidade.as_deref()),
                n.unidade.as_deref(),
            ),
            (RespostaDada::Alternativa(letra), _) => letra.nome().to_string(),
            (RespostaDada::Numero { texto, .. }, _) => texto.trim().to_string(),
        }
    }
}

/// A resposta certa como o aluno a lê: "E) Não existem dois inteiros assim" ou "12" (com a unidade, se houver).
pub fn resposta_certa(p: &Pergunta) -> String {
    resposta_certa_de(&p.resposta)
}

/// Como [`resposta_certa`], para o gabarito `r` solto.
pub fn resposta_certa_de(r: &Resposta) -> String {
    match r {
        Resposta::MultiplaEscolha(mc) => rotulo_da_alternativa(mc, mc.correta),
        Resposta::Numerica(n) => com_unidade(&n.valor.to_string(), n.unidade.as_deref()),
    }
}

/// A resposta não é do tipo da pergunta (letra numa numérica, número numa múltipla escolha).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Incompativel;

/// O resultado de conferir uma resposta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Avaliacao<'a> {
    pub correta: bool,
    /// O erro previsto que a resposta errada revela; `None` se acertou ou se o erro não foi previsto (emergente).
    pub erro: Option<&'a ErroPrevisto>,
}

/// O resultado de conferir uma resposta com o gabarito, sem saber de onde vêm os erros previstos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conferencia<'a> {
    pub correta: bool,
    /// O id do erro previsto que a resposta errada revela no gabarito; `None` se acertou ou se o gabarito não aponta.
    pub erro: Option<&'a str>,
}

/// Confere `dada` com o `gabarito` (a regra de acerto de [`crate::aula::RespostaNumerica::aceita`] e de múltipla escolha) e devolve
/// o id do erro que a resposta errada revela. Quem tem os erros previstos (aula ou questão do banco) busca o texto.
pub fn conferir<'a>(
    gabarito: &'a Resposta,
    dada: &RespostaDada,
) -> Result<Conferencia<'a>, Incompativel> {
    let (correta, erro) = match (gabarito, dada) {
        (Resposta::MultiplaEscolha(mc), RespostaDada::Alternativa(letra)) => {
            (*letra == mc.correta, mc.erro_de(*letra))
        }
        (Resposta::Numerica(n), RespostaDada::Numero { valor, .. }) => {
            (n.aceita(valor), n.erro_de(valor))
        }
        _ => return Err(Incompativel),
    };
    Ok(Conferencia {
        correta,
        erro: if correta { None } else { erro },
    })
}

/// Confere `r` com o gabarito de `p` e liga a resposta errada ao erro previsto de `aula` (regra 2).
pub fn avaliar<'a>(
    aula: &'a Aula,
    p: &Pergunta,
    r: &RespostaDada,
) -> Result<Avaliacao<'a>, Incompativel> {
    let c = conferir(&p.resposta, r)?;
    Ok(Avaliacao {
        correta: c.correta,
        erro: c.erro.and_then(|id| aula.erro_previsto(id)),
    })
}

/// As linhas de diagnóstico de uma resposta errada (a mesma no feedback e no caderno de erros): tipo, descrição e
/// origem do erro previsto, ou a pergunta do erro emergente.
pub fn texto_diagnostico(erro: Option<&ErroPrevisto>) -> Vec<String> {
    texto_diagnostico_por(erro, FonteDoErro::Aula)
}

/// Como [`texto_diagnostico`], com a fonte do "não previsto" (a aula ou a questão).
pub fn texto_diagnostico_por(erro: Option<&ErroPrevisto>, fonte: FonteDoErro) -> Vec<String> {
    match erro {
        Some(e) => vec![
            format!("Diagnóstico — {}: {}", e.tipo.nome(), e.descricao),
            format!("Por quê: {}", e.origem),
        ],
        None => vec![diagnostico_nao_previsto_por(fonte)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::minima_aula;

    fn n(s: &str) -> Numero {
        Numero::ler(s).unwrap()
    }

    fn pergunta<'a>(aula: &'a Aula, id: &str) -> &'a Pergunta {
        aula.perguntas()
            .map(|(_, _, p)| p)
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("sem pergunta {id}"))
    }

    /// Resultado de responder `texto` à numérica `id`: se acertou e o id do erro ligado.
    fn numero(aula: &Aula, id: &str, texto: &str) -> (bool, Option<String>) {
        let valor = ler_resposta_numerica(texto, None).unwrap();
        let dada = RespostaDada::Numero {
            valor,
            texto: texto.into(),
        };
        let a = avaliar(aula, pergunta(aula, id), &dada).unwrap();
        (a.correta, a.erro.map(|e| e.id.clone()))
    }

    #[test]
    fn le_formatos_do_aluno() {
        for (texto, esperado) in [
            ("8", "8"),
            ("-3", "-3"),
            ("−3", "-3"),
            ("–3", "-3"),
            ("3/4", "3/4"),
            ("3 / 4", "3/4"),
            ("0,75", "3/4"),
            ("0.75", "3/4"),
            ("+8", "8"),
            ("  12  ", "12"),
            ("1 000", "1000"),
        ] {
            assert_eq!(
                ler_resposta_numerica(texto, None),
                Ok(n(esperado)),
                "{texto}"
            );
        }
        assert_eq!(ler_resposta_numerica("12 cm", Some("cm")), Ok(n("12")));
        assert_eq!(ler_resposta_numerica("12CM", Some("cm")), Ok(n("12")));
        assert_eq!(ler_resposta_numerica("12cm", Some("cm")), Ok(n("12")));
        assert_eq!(ler_resposta_numerica("12", Some("cm")), Ok(n("12")));
        assert_eq!(ler_resposta_numerica("12 m²", Some("m²")), Ok(n("12")));
    }

    #[test]
    fn rejeita_com_mensagem_clara() {
        let e = |t: &str| ler_resposta_numerica(t, None).unwrap_err();
        assert_eq!(e(""), ErroEntrada::Vazia);
        assert_eq!(e("   "), ErroEntrada::Vazia);
        assert_eq!(e("cm"), ErroEntrada::NaoENumero);
        assert_eq!(e("abc"), ErroEntrada::NaoENumero);
        assert_eq!(e("1/0"), ErroEntrada::DenominadorZero);
        assert_eq!(e("10000000000"), ErroEntrada::GrandeDemais);
        assert_eq!(
            ler_resposta_numerica("cm", Some("cm")),
            Err(ErroEntrada::Vazia)
        );
        assert_eq!(ErroEntrada::Vazia.mensagem(""), "Digite a sua resposta.");
        assert_eq!(
            ErroEntrada::NaoENumero.mensagem(" abc "),
            "Não entendi “abc”. Escreva um número como 8, -3, 3/4 ou 0,75."
        );
        assert_eq!(
            ErroEntrada::DenominadorZero.mensagem("1/0"),
            "Não existe fração com denominador 0."
        );
        assert_eq!(
            ErroEntrada::GrandeDemais.mensagem("1"),
            "Esse número é grande demais. Confira a conta."
        );
        assert_eq!(dica_entrada(), "ex.: 8, -3, 3/4 ou 0,75");
    }

    #[test]
    fn display_de_erro_entrada_em_portugues() {
        for (e, frase) in [
            (ErroEntrada::Vazia, "resposta vazia"),
            (ErroEntrada::NaoENumero, "o texto não é um número"),
            (ErroEntrada::DenominadorZero, "fração com denominador 0"),
            (ErroEntrada::GrandeDemais, "número grande demais"),
        ] {
            assert_eq!(e.to_string(), frase);
        }
    }

    #[test]
    fn mc_certa_e_errada_com_erro() {
        let aula = minima_aula();
        let p = pergunta(&aula, "v2");
        let a = avaliar(&aula, p, &RespostaDada::Alternativa(Letra::E)).unwrap();
        assert!(a.correta && a.erro.is_none());
        let a = avaliar(&aula, p, &RespostaDada::Alternativa(Letra::A)).unwrap();
        assert!(!a.correta);
        assert_eq!(a.erro.map(|e| e.id.as_str()), Some("e-soma-metade"));
        let a = avaliar(&aula, p, &RespostaDada::Alternativa(Letra::B)).unwrap();
        assert!(!a.correta && a.erro.is_none());
    }

    #[test]
    fn numerica_liga_ao_erro() {
        let aula = minima_aula();
        assert_eq!(numero(&aula, "a1", "12"), (true, None));
        assert_eq!(
            numero(&aula, "a1", "10"),
            (false, Some("e-soma-metade".into()))
        );
        assert_eq!(
            numero(&aula, "a1", "24"),
            (false, Some("e-esquece-dividir".into()))
        );
        assert_eq!(numero(&aula, "a1", "11"), (false, None));
        assert_eq!(numero(&aula, "a1", "24/2"), (true, None));
    }

    #[test]
    fn incompativel() {
        let aula = minima_aula();
        let letra = RespostaDada::Alternativa(Letra::A);
        let numero = RespostaDada::Numero {
            valor: n("1"),
            texto: "1".into(),
        };
        assert_eq!(
            avaliar(&aula, pergunta(&aula, "a1"), &letra),
            Err(Incompativel)
        );
        assert_eq!(
            avaliar(&aula, pergunta(&aula, "v2"), &numero),
            Err(Incompativel)
        );
    }

    #[test]
    fn tentativas_por_uso() {
        for uso in UsoPergunta::TODOS {
            let esperado = if uso == UsoPergunta::Saida { 1 } else { 2 };
            assert_eq!(tentativas(uso), esperado, "{uso:?}");
        }
    }

    #[test]
    fn textos_de_resposta() {
        let aula = minima_aula();
        let v2 = pergunta(&aula, "v2");
        assert_eq!(resposta_certa(v2), "E) Não existem dois inteiros assim");
        assert_eq!(RespostaDada::Alternativa(Letra::A).texto(v2), "A) 10");
        assert_eq!(resposta_certa(pergunta(&aula, "a1")), "12");
        let a1 = pergunta(&aula, "a1");
        let dada = RespostaDada::Numero {
            valor: n("10"),
            texto: " 10 ".into(),
        };
        assert_eq!(dada.texto(a1), "10");
        // Com unidade: aparece uma vez, mesmo se o aluno a digitou.
        let mut com_unidade = a1.clone();
        if let Resposta::Numerica(r) = &mut com_unidade.resposta {
            r.unidade = Some("cm".into());
        }
        assert_eq!(resposta_certa(&com_unidade), "12 cm");
        assert_eq!(dada.texto(&com_unidade), "10 cm");
        let digitada = RespostaDada::Numero {
            valor: n("10"),
            texto: "10CM".into(),
        };
        assert_eq!(digitada.texto(&com_unidade), "10 cm");
    }

    /// Gabarito numérico 12 (com `unidade`), com o erro `e-36` na resposta 36.
    fn gabarito_12(unidade: Option<&str>) -> Resposta {
        Resposta::Numerica(crate::aula::RespostaNumerica {
            valor: n("12"),
            tolerancia: None,
            unidade: unidade.map(str::to_string),
            erros: vec![crate::aula::RespostaErrada {
                valor: n("36"),
                erro: "e-36".into(),
            }],
        })
    }

    fn digitou(texto: &str) -> RespostaDada {
        RespostaDada::Numero {
            valor: ler_resposta_numerica(texto, None).unwrap(),
            texto: texto.into(),
        }
    }

    #[test]
    fn conferir_numerica_com_erro_previsto() {
        let g = gabarito_12(None);
        let c = conferir(&g, &digitou("36")).unwrap();
        assert_eq!((c.correta, c.erro), (false, Some("e-36")));
        let c = conferir(&g, &digitou("7")).unwrap();
        assert_eq!((c.correta, c.erro), (false, None));
        let c = conferir(&g, &digitou("12/1")).unwrap();
        assert_eq!((c.correta, c.erro), (true, None));
    }

    #[test]
    fn conferir_tipo_trocado_e_incompativel() {
        let g = gabarito_12(None);
        assert_eq!(
            conferir(&g, &RespostaDada::Alternativa(Letra::A)),
            Err(Incompativel)
        );
        let aula = minima_aula();
        let mc = &pergunta(&aula, "v2").resposta;
        assert_eq!(conferir(mc, &digitou("1")), Err(Incompativel));
        let c = conferir(mc, &RespostaDada::Alternativa(Letra::A)).unwrap();
        assert_eq!((c.correta, c.erro), (false, Some("e-soma-metade")));
    }

    #[test]
    fn resposta_certa_de_com_unidade() {
        assert_eq!(resposta_certa_de(&gabarito_12(None)), "12");
        assert_eq!(resposta_certa_de(&gabarito_12(Some("cm"))), "12 cm");
        let digitada = RespostaDada::Numero {
            valor: n("10"),
            texto: "10CM".into(),
        };
        assert_eq!(digitada.texto_de(&gabarito_12(Some("cm"))), "10 cm");
        let aula = minima_aula();
        let mc = &pergunta(&aula, "v2").resposta;
        assert_eq!(resposta_certa_de(mc), "E) Não existem dois inteiros assim");
        assert_eq!(RespostaDada::Alternativa(Letra::A).texto_de(mc), "A) 10");
    }

    #[test]
    fn diagnostico_previsto_e_emergente() {
        let aula = minima_aula();
        let e = aula.erro_previsto("e-soma-metade");
        assert_eq!(
            texto_diagnostico(e),
            [
                "Diagnóstico — Conceito: Divide a soma por 2 e acha os dois números iguais",
                "Por quê: Ignora a diferença"
            ]
        );
        assert_eq!(
            texto_diagnostico(None),
            [
                "Diagnóstico: erro não previsto pela aula. Em que passo o raciocínio deixou de valer?"
            ]
        );
    }

    #[test]
    fn nao_previsto_pela_questao() {
        assert_eq!(
            texto_diagnostico_por(None, FonteDoErro::Questao),
            [
                "Diagnóstico: erro não previsto pela questão. Em que passo o raciocínio deixou de valer?"
            ]
        );
        assert_eq!(FonteDoErro::Aula.nome(), "aula");
        let aula = minima_aula();
        let e = aula.erro_previsto("e-soma-metade");
        assert_eq!(
            texto_diagnostico_por(e, FonteDoErro::Questao),
            texto_diagnostico(e)
        );
    }
}
