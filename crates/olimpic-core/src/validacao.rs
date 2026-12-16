//! Peças comuns dos validadores de JSON do domínio (aula, currículo e banco): o tipo do erro, a macro que declara
//! as regras, o coletor de erros com as checagens que todo validador repete, a leitura do JSON com mensagens em
//! português, o formato dos ids e a leitura de uma pasta de JSON.

use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

use crate::identidade::conferir_prova;

/// Declara, numa lista única, as regras de um validador: o enum (primeiro argumento), as variantes, o código
/// kebab-case e a descrição curta de cada uma.
macro_rules! regras {
    ($enum:ident; $($variante:ident => $codigo:literal, $descricao:expr;)+) => {
        /// Uma regra do validador.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $enum {
            $($variante),+
        }

        impl $enum {
            /// Todas as regras, na ordem da tabela.
            pub const TODAS: &'static [$enum] = &[$($enum::$variante),+];

            /// Código kebab-case, estável (aparece nas fixtures e na ajuda).
            pub fn codigo(self) -> &'static str {
                match self {
                    $($enum::$variante => $codigo),+
                }
            }

            /// O que a regra rejeita, em uma linha. Os limites vêm das constantes do módulo, nunca de literais.
            pub fn descricao(self) -> String {
                match self {
                    $($enum::$variante => String::from($descricao)),+
                }
            }

            pub fn de_codigo(codigo: &str) -> Option<$enum> {
                match codigo {
                    $($codigo => Some($enum::$variante),)+
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use regras;

/// Uma violação: onde (caminho do campo), qual regra (`R` é o enum declarado por [`regras!`]) e a mensagem em
/// português.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroValidacao<R> {
    pub caminho: String,
    pub regra: R,
    pub mensagem: String,
}

impl<R> ErroValidacao<R> {
    pub fn novo(regra: R, caminho: impl Into<String>, mensagem: impl Into<String>) -> Self {
        Self {
            caminho: caminho.into(),
            regra,
            mensagem: mensagem.into(),
        }
    }
}

impl<R> fmt::Display for ErroValidacao<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let caminho = if self.caminho.is_empty() {
            "(raiz)"
        } else {
            &self.caminho
        };
        write!(f, "{caminho}: {}", self.mensagem)
    }
}

/// As quatro regras que todo validador de JSON tem (versão, id inválido, id repetido e texto vazio): é o que o
/// [`Coletor`] precisa saber de cada enum de regras.
pub(crate) trait RegrasComuns: Copy {
    const VERSAO_FORMATO: Self;
    const ID_INVALIDO: Self;
    const ID_DUPLICADO: Self;
    const TEXTO_VAZIO: Self;
}

/// Os ids já vistos num espaço de ids. Fica fora do [`Coletor`] para um validador abrir mais de um espaço (o banco
/// abre um por questão).
pub(crate) struct EspacoDeIds<'a>(HashSet<&'a str>);

impl<'a> EspacoDeIds<'a> {
    pub(crate) fn novo() -> Self {
        Self(HashSet::new())
    }
}

/// Junta os erros de um validador, na ordem em que são achados, e faz as checagens comuns.
pub(crate) struct Coletor<R> {
    erros: Vec<ErroValidacao<R>>,
}

impl<R: RegrasComuns> Coletor<R> {
    pub(crate) fn novo() -> Self {
        Self { erros: Vec::new() }
    }

    pub(crate) fn erro(
        &mut self,
        regra: R,
        caminho: impl Into<String>,
        mensagem: impl Into<String>,
    ) {
        self.erros
            .push(ErroValidacao::novo(regra, caminho, mensagem));
    }

    /// Regra `texto-vazio`: `mensagem` diz por que o texto é obrigatório.
    pub(crate) fn texto(&mut self, caminho: impl Into<String>, valor: &str, mensagem: &str) {
        if valor.trim().is_empty() {
            self.erro(R::TEXTO_VAZIO, caminho, mensagem);
        }
    }

    /// Regra `versao-formato`.
    pub(crate) fn versao(&mut self, atual: u32, suportada: u32) {
        if atual != suportada {
            self.erro(
                R::VERSAO_FORMATO,
                "versao_formato",
                format!("versão do formato {atual} não suportada; use {suportada}"),
            );
        }
    }

    /// Regra `id-invalido`; `exemplo` é um id bom para a mensagem.
    pub(crate) fn id(&mut self, caminho: impl Into<String>, id: &str, exemplo: &str) {
        if !id_valido(id) {
            self.erro(
                R::ID_INVALIDO,
                caminho,
                format!("id `{id}` inválido: use minúsculas, dígitos e hífens, como `{exemplo}`"),
            );
        }
    }

    /// Regras `id-invalido` e `id-duplicado` (a duplicata é apontada na segunda ocorrência); `repetido` diz o que
    /// o espaço não admite.
    pub(crate) fn registrar_id<'a>(
        &mut self,
        espaco: &mut EspacoDeIds<'a>,
        caminho: String,
        id: &'a str,
        exemplo: &str,
        repetido: &str,
    ) {
        self.id(caminho.clone(), id, exemplo);
        if !espaco.0.insert(id) {
            self.erro(
                R::ID_DUPLICADO,
                caminho,
                format!("id `{id}` repetido: {repetido}"),
            );
        }
    }

    /// Referência a uma prova: acusa prova, nível e ano com `regra` (`identidade::conferir_prova`, em `{base}.prova`,
    /// `.nivel` e `.ano`) e depois o nível em branco como `texto-vazio`.
    pub(crate) fn prova(&mut self, regra: R, base: &str, prova: &str, nivel: &str, ano: u16) {
        for (campo, mensagem) in conferir_prova(prova, nivel, ano) {
            self.erro(regra, format!("{base}.{}", campo.campo()), mensagem);
        }
        self.texto(
            format!("{base}.nivel"),
            nivel,
            "o nível da prova não pode ficar vazio",
        );
    }

    pub(crate) fn terminar(self) -> Vec<ErroValidacao<R>> {
        self.erros
    }
}

pub use crate::pasta_json::jsons_da_pasta;

/// Os problemas de um arquivo, no formato do terminal: `"ERRO: {arquivo} — {n} problema(s)"` e uma linha por erro.
pub fn descrever_erros<R>(arquivo: &str, erros: &[ErroValidacao<R>]) -> String {
    let mut s = format!("ERRO: {arquivo} — {} problema(s)", erros.len());
    for e in erros {
        s.push_str(&format!("\n  {e}"));
    }
    s
}

/// Carrega cada `.json` de uma pasta com `carregar`, na ordem de nome do arquivo. Para no primeiro arquivo ilegível
/// ou inválido; a mensagem cita o arquivo e as violações.
pub fn carregar_pasta<T, R>(
    pasta: &Path,
    carregar: impl Fn(&str) -> Result<T, Vec<ErroValidacao<R>>>,
) -> Result<Vec<(PathBuf, T)>, String> {
    let mut itens = Vec::new();
    for arquivo in jsons_da_pasta(pasta)? {
        let texto = std::fs::read_to_string(&arquivo)
            .map_err(|e| format!("não consegui ler {}: {e}", arquivo.display()))?;
        match carregar(&texto) {
            Ok(item) => itens.push((arquivo, item)),
            Err(erros) => return Err(descrever_erros(&arquivo.display().to_string(), &erros)),
        }
    }
    Ok(itens)
}

/// `^[a-z0-9]+(-[a-z0-9]+)*$`
pub(crate) fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.split('-').all(|parte| {
            !parte.is_empty()
                && parte
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Lê o JSON em `T`. O erro é `(caminho, mensagem)`, já traduzido para português, e quem chama o embrulha na regra
/// `json` do seu validador. A leitura para no primeiro erro de estrutura; texto sobrando depois do documento também
/// é erro.
pub(crate) fn ler_json<T: DeserializeOwned>(texto: &str) -> Result<T, (String, String)> {
    let mut de = serde_json::Deserializer::from_str(texto);
    let valor: T = serde_path_to_error::deserialize(&mut de).map_err(de_serde)?;
    de.end().map_err(|e| de_json_sobrando(&e))?;
    Ok(valor)
}

/// Separa o sufixo `" at line L column C"` que o `serde_json` põe no fim das mensagens.
fn separar_posicao(msg: &str) -> (&str, Option<(usize, usize)>) {
    if let Some(i) = msg.rfind(" at line ") {
        let resto = &msg[i + " at line ".len()..];
        if let Some((l, c)) = resto.split_once(" column ")
            && let (Ok(l), Ok(c)) = (l.parse(), c.parse())
        {
            return (&msg[..i], Some((l, c)));
        }
    }
    (msg, None)
}

fn aceitos(resto: &str) -> String {
    if resto == "there are no fields" || resto == "there are no variants" {
        return "nenhum".to_string();
    }
    resto
        .strip_prefix("one of ")
        .unwrap_or(resto)
        .replace("` or `", "`, `")
}

/// Traduz os textos de erro do `serde` para português. O que não for reconhecido passa como veio.
pub(crate) fn traduzir_serde(msg: &str) -> String {
    if let Some(x) = msg.strip_prefix("missing field ") {
        return format!("falta o campo {x}");
    }
    if let Some(x) = msg.strip_prefix("duplicate field ") {
        return format!("campo repetido {x}");
    }
    for (prefixo, rotulo) in [
        ("unknown field ", "campo desconhecido"),
        ("unknown variant ", "valor desconhecido"),
    ] {
        if let Some(x) = msg.strip_prefix(prefixo) {
            return match x.split_once(", expected ") {
                Some((nome, resto)) => format!("{rotulo} {nome}; aceitos: {}", aceitos(resto)),
                None => match x.split_once(", there are no ") {
                    Some((nome, _)) => format!("{rotulo} {nome}; aceitos: nenhum"),
                    None => format!("{rotulo} {x}"),
                },
            };
        }
    }
    if let Some(x) = msg.strip_prefix("invalid type: ") {
        return match x.split_once(", expected ") {
            Some((a, b)) => format!("tipo inválido: {a}; esperado: {b}"),
            None => format!("tipo inválido: {x}"),
        };
    }
    if let Some(x) = msg.strip_prefix("invalid length") {
        return format!("tamanho inválido{x}");
    }
    if let Some(x) = msg.strip_prefix("invalid value") {
        return format!("valor inválido{x}");
    }
    msg.to_string()
}

/// Traduz as mensagens de sintaxe mais comuns do `serde_json`; o resto passa como veio.
fn traduzir_sintaxe(msg: &str) -> String {
    if let Some(x) = msg.strip_prefix("EOF while parsing ") {
        return format!("o texto acabou antes do fim ({x})");
    }
    match msg {
        "expected value" => "esperava um valor".to_string(),
        "key must be a string" => "o nome do campo precisa estar entre aspas".to_string(),
        "trailing comma" => "vírgula sobrando antes do fechamento".to_string(),
        "expected `,` or `}`" => "esperava `,` ou `}`".to_string(),
        "expected `,` or `]`" => "esperava `,` ou `]`".to_string(),
        "expected `:`" => "esperava `:` depois do nome do campo".to_string(),
        _ => msg.to_string(),
    }
}

fn com_posicao(texto: String, pos: Option<(usize, usize)>) -> String {
    match pos {
        Some((l, c)) => format!("{texto} (linha {l}, coluna {c})"),
        None => texto,
    }
}

/// Erro do JSON fora de uma estrutura (texto sobrando depois do documento): `(caminho, mensagem)`.
fn de_json_sobrando(e: &serde_json::Error) -> (String, String) {
    let pos = Some((e.line(), e.column())).filter(|(l, _)| *l > 0);
    (
        String::new(),
        com_posicao(
            "JSON malformado: texto sobrando depois do JSON".to_string(),
            pos,
        ),
    )
}

/// Converte o erro do `serde_path_to_error`: caminho do campo, mensagem traduzida e posição (linha, coluna).
fn de_serde(e: serde_path_to_error::Error<serde_json::Error>) -> (String, String) {
    use serde_json::error::Category;
    let caminho = e.path().to_string();
    let caminho = if caminho == "." {
        String::new()
    } else {
        caminho
    };
    let texto = e.inner().to_string();
    let (msg, pos) = separar_posicao(&texto);
    match e.inner().classify() {
        Category::Syntax | Category::Eof | Category::Io => (
            String::new(),
            com_posicao(format!("JSON malformado: {}", traduzir_sintaxe(msg)), pos),
        ),
        Category::Data => (caminho, com_posicao(traduzir_serde(msg), pos)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    regras! {
        RegraDeTeste;
        Um => "um", "primeira";
        Dois => "dois", format!("segunda {}", 2);
    }

    /// Um enum de regras escrito à mão: o `Coletor` só precisa das quatro regras comuns.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum RegraComum {
        Versao,
        IdRuim,
        IdRepetido,
        Vazio,
    }

    impl RegraComum {
        fn codigo(self) -> &'static str {
            match self {
                RegraComum::Versao => "versao",
                RegraComum::IdRuim => "id-ruim",
                RegraComum::IdRepetido => "id-repetido",
                RegraComum::Vazio => "vazio",
            }
        }
    }

    impl RegrasComuns for RegraComum {
        const VERSAO_FORMATO: Self = RegraComum::Versao;
        const ID_INVALIDO: Self = RegraComum::IdRuim;
        const ID_DUPLICADO: Self = RegraComum::IdRepetido;
        const TEXTO_VAZIO: Self = RegraComum::Vazio;
    }

    fn pares(c: Coletor<RegraComum>) -> Vec<(&'static str, String)> {
        c.terminar()
            .into_iter()
            .map(|e| (e.regra.codigo(), e.caminho))
            .collect()
    }

    #[test]
    fn coletor_texto_vazio_so_com_espacos() {
        let mut c = Coletor::<RegraComum>::novo();
        c.texto("a", "ok", "obrigatório");
        c.texto("b", "  \t\n", "obrigatório");
        c.texto("c", "", "o c é obrigatório");
        let erros = c.terminar();
        assert_eq!(erros.len(), 2);
        assert_eq!(
            (erros[0].regra, erros[0].caminho.as_str()),
            (RegraComum::Vazio, "b")
        );
        assert_eq!(erros[1].mensagem, "o c é obrigatório");
    }

    #[test]
    fn registrar_id_acusa_invalido_e_repetido() {
        let mut c = Coletor::<RegraComum>::novo();
        let mut espaco = EspacoDeIds::novo();
        c.registrar_id(&mut espaco, "x[0]".into(), "um", "q-1", "só uma vez");
        c.registrar_id(&mut espaco, "x[1]".into(), "Um", "q-1", "só uma vez");
        c.registrar_id(&mut espaco, "x[2]".into(), "um", "q-1", "só uma vez");
        c.registrar_id(&mut espaco, "x[3]".into(), "Um", "q-1", "só uma vez");
        let erros = c.terminar();
        let regras: Vec<_> = erros
            .iter()
            .map(|e| (e.regra, e.caminho.as_str()))
            .collect();
        assert_eq!(
            regras,
            [
                (RegraComum::IdRuim, "x[1]"),
                (RegraComum::IdRepetido, "x[2]"),
                (RegraComum::IdRuim, "x[3]"),
                (RegraComum::IdRepetido, "x[3]"),
            ]
        );
        assert_eq!(
            erros[0].mensagem,
            "id `Um` inválido: use minúsculas, dígitos e hífens, como `q-1`"
        );
        assert_eq!(erros[1].mensagem, "id `um` repetido: só uma vez");
    }

    #[test]
    fn espacos_de_ids_separados_nao_se_misturam() {
        let mut c = Coletor::<RegraComum>::novo();
        let (mut a, mut b) = (EspacoDeIds::novo(), EspacoDeIds::novo());
        c.registrar_id(&mut a, "p".into(), "x", "q", "r");
        c.registrar_id(&mut b, "q".into(), "x", "q", "r");
        assert!(pares(c).is_empty());
    }

    #[test]
    fn versao_com_a_mensagem_comum() {
        let mut c = Coletor::<RegraComum>::novo();
        c.versao(1, 1);
        c.versao(7, 1);
        let erros = c.terminar();
        assert_eq!(erros.len(), 1);
        assert_eq!(erros[0].caminho, "versao_formato");
        assert_eq!(
            erros[0].mensagem,
            "versão do formato 7 não suportada; use 1"
        );
    }

    #[test]
    fn descrever_erros_lista_uma_linha_por_erro() {
        let erros = vec![
            ErroValidacao::novo(RegraComum::Vazio, "titulo", "texto vazio"),
            ErroValidacao::novo(RegraComum::Versao, "", "JSON malformado"),
        ];
        assert_eq!(
            descrever_erros("a.json", &erros),
            "ERRO: a.json — 2 problema(s)\n  titulo: texto vazio\n  (raiz): JSON malformado"
        );
    }

    #[test]
    fn macro_gera_codigo_descricao_e_ida_e_volta() {
        assert_eq!(RegraDeTeste::TODAS.len(), 2);
        assert_eq!(RegraDeTeste::Dois.codigo(), "dois");
        assert_eq!(RegraDeTeste::Dois.descricao(), "segunda 2");
        assert_eq!(RegraDeTeste::de_codigo("um"), Some(RegraDeTeste::Um));
        assert_eq!(RegraDeTeste::de_codigo("tres"), None);
    }

    #[test]
    fn display_com_caminho() {
        let e = ErroValidacao::novo(RegraDeTeste::Um, "titulo", "texto vazio");
        assert_eq!(e.to_string(), "titulo: texto vazio");
        let raiz = ErroValidacao::novo(RegraDeTeste::Um, "", "JSON malformado");
        assert_eq!(raiz.to_string(), "(raiz): JSON malformado");
    }

    #[test]
    fn ids_validos_e_invalidos() {
        for ok in ["a", "a1", "q-ancora-1", "9"] {
            assert!(id_valido(ok), "{ok}");
        }
        for ruim in ["", "A", "a_b", "-a", "a-", "a--b", "a b", "á"] {
            assert!(!id_valido(ruim), "{ruim}");
        }
    }

    #[test]
    fn ler_json_traduz_estrutura_e_sobra() {
        #[derive(Debug, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Simples {
            #[allow(dead_code)]
            a: u32,
        }
        let (c, m) = ler_json::<Simples>("{}").unwrap_err();
        assert_eq!(c, "");
        assert!(m.starts_with("falta o campo `a`"), "{m}");
        let (c, m) = ler_json::<Simples>("{\"a\": \"x\"}").unwrap_err();
        assert_eq!(c, "a");
        assert!(m.starts_with("tipo inválido"), "{m}");
        let (_, m) = ler_json::<Simples>("{\"a\": 1} {}").unwrap_err();
        assert!(m.contains("sobrando"), "{m}");
        let (c, m) = ler_json::<Simples>("{\"a\": 1,").unwrap_err();
        assert_eq!(c, "");
        assert!(m.starts_with("JSON malformado"), "{m}");
        assert!(ler_json::<Simples>("{\"a\": 1}").is_ok());
    }

    #[test]
    fn traduz_cada_prefixo() {
        let casos = [
            ("missing field `reacao`", "falta o campo `reacao`"),
            (
                "unknown field `funçao`, expected one of `funcao`, `muda`, `permanece`",
                "campo desconhecido `funçao`; aceitos: `funcao`, `muda`, `permanece`",
            ),
            (
                "unknown field `x`, expected `a` or `b`",
                "campo desconhecido `x`; aceitos: `a`, `b`",
            ),
            (
                "unknown field `x`, expected `a`",
                "campo desconhecido `x`; aceitos: `a`",
            ),
            (
                "unknown field `x`, there are no fields",
                "campo desconhecido `x`; aceitos: nenhum",
            ),
            (
                "unknown variant `foo`, expected one of `fala`, `pausa`",
                "valor desconhecido `foo`; aceitos: `fala`, `pausa`",
            ),
            (
                "invalid type: integer `12`, expected a string",
                "tipo inválido: integer `12`; esperado: a string",
            ),
            (
                "invalid length 3, expected a tuple",
                "tamanho inválido 3, expected a tuple",
            ),
            (
                "invalid value: integer `300`, expected u8",
                "valor inválido: integer `300`, expected u8",
            ),
            ("duplicate field `id`", "campo repetido `id`"),
            (
                "mensagem que ninguém conhece",
                "mensagem que ninguém conhece",
            ),
            (
                "número inválido `1/0`: denominador zero",
                "número inválido `1/0`: denominador zero",
            ),
        ];
        for (de, para) in casos {
            assert_eq!(traduzir_serde(de), para, "{de}");
        }
    }

    #[test]
    fn traduz_sintaxe() {
        assert_eq!(
            traduzir_sintaxe("EOF while parsing a value"),
            "o texto acabou antes do fim (a value)"
        );
        assert_eq!(traduzir_sintaxe("expected value"), "esperava um valor");
        assert_eq!(traduzir_sintaxe("outra coisa"), "outra coisa");
    }

    #[test]
    fn separa_a_posicao() {
        assert_eq!(
            separar_posicao("falta x at line 3 column 14"),
            ("falta x", Some((3, 14)))
        );
        assert_eq!(separar_posicao("sem posição"), ("sem posição", None));
    }
}
