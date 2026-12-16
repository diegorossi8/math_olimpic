//! Auxiliares dos testes das aulas do curso (`aulas/*.json`): ler a aula, recalcular gabaritos e erros a partir dos
//! dados do problema e conferir exposição, quadro, variação e contagens. A aula piloto (`tests/aula_piloto.rs`) e cada
//! bloco (`tests/aulas_<bloco>/`) usam os mesmos auxiliares; o que é de **uma** aula (a tabela de casos e a regra de
//! origem de cada erro) fica no teste dela. Nenhum gabarito é copiado do JSON: o teste guarda os dados e refaz a conta.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use olimpic_core::aula::{
    Alternativa, Aula, AulaValida, CategoriaVariacao, FormatoVariacao, Letra, Numero, PadraoMarton,
    Passo, Pergunta, Resposta, TipoEtapa, carregar,
};
use olimpic_core::catalogo::PASTA_AULAS;
use olimpic_core::voz::tirar_milhar;

// ---------------------------------------------------------------------------------------------------------------
// Ler a aula
// ---------------------------------------------------------------------------------------------------------------

/// O caminho de `aulas/<id>.json`.
pub fn caminho_da_aula(id: &str) -> PathBuf {
    Path::new(PASTA_AULAS).join(format!("{id}.json"))
}

/// O texto de `aulas/<id>.json`.
pub fn texto_da_aula(id: &str) -> String {
    let caminho = caminho_da_aula(id);
    std::fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não li {}: {e}", caminho.display()))
}

/// A aula `id`, já validada. Se for inválida, o teste para com a lista das violações.
pub fn aula_do_curso(id: &str) -> AulaValida {
    carregar(&texto_da_aula(id)).unwrap_or_else(|erros| {
        panic!(
            "a aula `{id}` é inválida: {}",
            erros
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        )
    })
}

/// As perguntas da aula pelo id.
pub fn perguntas_por_id(aula: &Aula) -> BTreeMap<&str, &Pergunta> {
    aula.perguntas()
        .map(|(_, _, p)| (p.id.as_str(), p))
        .collect()
}

/// As alternativas de uma múltipla escolha e a letra da correta.
pub fn alternativas(p: &Pergunta) -> (&[Alternativa], Letra) {
    match &p.resposta {
        Resposta::MultiplaEscolha(m) => (&m.alternativas, m.correta),
        Resposta::Numerica(_) => panic!("{} não é múltipla escolha", p.id),
    }
}

/// Os textos das alternativas de `p`, na ordem, são exatamente `esperados` (a tabela de contas da pergunta).
pub fn textos_das_alternativas<'a>(
    p: &'a Pergunta,
    esperados: &[&str],
) -> (&'a [Alternativa], Letra) {
    let (alts, correta) = alternativas(p);
    let textos: Vec<&str> = alts.iter().map(|a| a.texto.as_str()).collect();
    assert_eq!(textos, esperados, "{}: alternativas fora da tabela", p.id);
    (alts, correta)
}

// ---------------------------------------------------------------------------------------------------------------
// Números
// ---------------------------------------------------------------------------------------------------------------

/// O inteiro `n` como [`Numero`].
pub fn inteiro(n: i64) -> Numero {
    Numero::inteiro(n).expect("inteiro válido")
}

/// `a / b` como [`Numero`] exato (o sinal do denominador passa para o numerador).
pub fn razao(a: i64, b: i64) -> Numero {
    let (a, b) = if b < 0 { (-a, -b) } else { (a, b) };
    Numero::ler(&format!("{a}/{b}")).expect("razão válida")
}

/// O inteiro como a aula o escreve na múltipla escolha: `1075` → `"1.075"`; abaixo de 1000, sem ponto.
pub fn com_milhar(n: i64) -> String {
    let digitos = n.unsigned_abs().to_string();
    let mut agrupado = String::new();
    for (i, d) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            agrupado.push('.');
        }
        agrupado.push(d);
    }
    if n < 0 {
        format!("−{agrupado}")
    } else {
        agrupado
    }
}

/// Lê o texto de uma alternativa como número: `−5` (menos tipográfico) e o milhar com ponto (`1.075`) também valem.
/// `None` se o texto não é um número ("7 e 9", "25 × 20 + 8", "Nenhum...").
pub fn numero_do_texto(texto: &str) -> Option<Numero> {
    Numero::ler(&tirar_milhar(&texto.replace('−', "-"))).ok()
}

/// Os números inteiros de um texto, na ordem em que aparecem (`1.000` dá 1 e 0).
pub fn numeros_do_texto(texto: &str) -> Vec<i64> {
    texto
        .split(|c: char| !c.is_ascii_digit())
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().expect("inteiro"))
        .collect()
}

/// A escrita de um **não inteiro** com vírgula e até 3 casas (`−3,5`, `0,75`), sem zeros no fim; `None` se `n` é
/// inteiro ou se a divisão não é exata em 3 casas decimais (`1/3`, `1/2000`).
pub fn escrita_decimal(n: &Numero) -> Option<String> {
    if n.denominador() == 1 {
        return None;
    }
    for casas in 1..=3_u32 {
        let escala = 10_i64.pow(casas);
        if (n.numerador() * escala) % n.denominador() == 0 {
            let v = n.numerador().abs() * escala / n.denominador();
            let inteira = v / escala;
            let sinal = if n.numerador() < 0 { "−" } else { "" };
            let frac = format!("{:0>width$}", v % escala, width = casas as usize);
            return Some(format!("{sinal}{inteira},{}", frac.trim_end_matches('0')));
        }
    }
    None
}

/// As formas em que a explicação pode citar `n`: `1075` e `1.075`; um não inteiro, como fração (`9/2`) ou decimal com
/// vírgula (`4,5`) quando a divisão é exata em casas decimais.
fn formas_de_citar(n: &Numero) -> Vec<String> {
    if n.denominador() == 1 {
        let v = n.numerador();
        return vec![v.to_string(), com_milhar(v)];
    }
    let mut formas = vec![format!("{}/{}", n.numerador(), n.denominador())];
    formas.extend(escrita_decimal(n));
    formas
}

/// O texto cita o número inteiro (`1075` ou `1.075`; um não inteiro, como `9/2` ou `4,5`).
pub fn cita(texto: &str, n: &Numero) -> bool {
    formas_de_citar(n)
        .iter()
        .any(|f| texto.contains(f.as_str()))
}

// ---------------------------------------------------------------------------------------------------------------
// Texto das falas, listas e revisão
// ---------------------------------------------------------------------------------------------------------------

/// Itens escritos com um separador entre eles (`" × "`, `" + "`), números ou textos.
pub fn unidos<T: ToString>(itens: &[T], separador: &str) -> String {
    itens
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(separador)
}

/// Itens escritos com vírgulas, sem conjunção: `1, 2, 3`.
pub fn virgulas<T: ToString>(itens: &[T]) -> String {
    unidos(itens, ", ")
}

/// Textos ligados como a aula os fala: `a, b e c` (com `conjuncao` "e") ou `a, b ou c`; um só item, sem conjunção;
/// nenhum item, texto vazio.
pub fn juntar(textos: &[String], conjuncao: &str) -> String {
    match textos {
        [] => String::new(),
        [so] => so.clone(),
        [resto @ .., ultimo] => format!("{} {conjuncao} {ultimo}", resto.join(", ")),
    }
}

/// Uma lista de números escrita como a aula a fala: `1, 2 e 3` (com `conjuncao` "e") ou `1, 2 ou 3`.
pub fn lista(numeros: &[i64], conjuncao: &str) -> String {
    let textos: Vec<String> = numeros.iter().map(ToString::to_string).collect();
    juntar(&textos, conjuncao)
}

/// As falas da revisão, na ordem.
pub fn falas_da_revisao(aula: &Aula) -> Vec<&str> {
    falas_da_etapa(aula, TipoEtapa::Revisao)
}

/// A única guarda de trecho vazio: um trecho em branco está em qualquer texto, então conferi-lo não prova nada.
fn exigir_trecho(trecho: &str, onde: &str) {
    assert!(!trecho.trim().is_empty(), "{onde}: trecho vazio");
}

/// A revisão guarda as peças da exposição: alguma fala dela diz `pecas` (montado a partir dos dados).
pub fn confere_pecas_da_revisao(aula: &Aula, pecas: &str) {
    exigir_trecho(pecas, "revisão");
    assert!(
        falas_da_revisao(aula).iter().any(|f| f.contains(pecas)),
        "nenhuma fala da revisão diz `{pecas}`"
    );
}

/// A explicação da pergunta `id` cita `trecho` (montado a partir dos dados da tabela de casos).
pub fn confere_explicacao(aula: &Aula, id: &str, trecho: impl AsRef<str>) {
    confere_explicacao_da(perguntas_por_id(aula)[id], trecho);
}

/// A explicação da pergunta `p` cita `trecho` (o mesmo que [`confere_explicacao`], para quem já tem a pergunta
/// à mão). Pânico se o trecho é vazio ou só espaços.
pub fn confere_explicacao_da(p: &Pergunta, trecho: impl AsRef<str>) {
    let trecho = trecho.as_ref();
    exigir_trecho(trecho, &p.id);
    assert!(
        p.explicacao.contains(trecho),
        "{}: falta `{trecho}` em `{}`",
        p.id,
        p.explicacao
    );
}

// ---------------------------------------------------------------------------------------------------------------
// Algarismos
// ---------------------------------------------------------------------------------------------------------------

/// Os algarismos de `n` (≥ 0), da esquerda para a direita, direto da escrita decimal.
pub fn algarismos(n: i64) -> Vec<i64> {
    n.to_string().bytes().map(|b| i64::from(b - b'0')).collect()
}

/// O número que se escreve com `digitos` (da esquerda para a direita): o inverso de [`algarismos`].
pub fn numero_de(digitos: &[i64]) -> i64 {
    digitos.iter().fold(0, |n, d| n * 10 + d)
}

/// Soma dos algarismos de `n` (≥ 0), direto da escrita decimal.
pub fn soma_dos_algarismos(n: i64) -> i64 {
    algarismos(n).iter().sum()
}

/// Quantos algarismos tem `n` (≥ 0) na escrita decimal.
pub fn quantidade_de_algarismos(n: i64) -> usize {
    n.to_string().len()
}

/// Os algarismos de `n` (≥ 0) são todos diferentes.
pub fn algarismos_diferentes(n: i64) -> bool {
    let s = n.to_string();
    let conjunto: BTreeSet<char> = s.chars().collect();
    conjunto.len() == s.len()
}

// ---------------------------------------------------------------------------------------------------------------
// Gabaritos, distratores e erros
// ---------------------------------------------------------------------------------------------------------------

/// O gabarito do JSON é `esperado` (`None`: não existe resposta).
///
/// - Numérica: o valor é aceito, sem tolerância; a explicação cita a resposta.
/// - Múltipla escolha: o texto da correta lê o número `esperado` e nenhuma outra alternativa diz o mesmo número; a
///   explicação cita a resposta (`n` ou `com_milhar(n)`).
/// - `None` (problema sem solução): só múltipla escolha, com a correta começando por "Nenhum" e as outras não.
pub fn confere_gabarito(p: &Pergunta, esperado: Option<Numero>) {
    match (&p.resposta, esperado) {
        (Resposta::Numerica(r), Some(v)) => {
            assert!(r.aceita(&v), "{}: o gabarito não aceita {v}", p.id);
            assert!(
                r.tolerancia.is_none(),
                "{}: gabarito inteiro sem tolerância",
                p.id
            );
        }
        (Resposta::Numerica(_), None) => {
            panic!("{}: resposta numérica para problema sem solução", p.id)
        }
        (Resposta::MultiplaEscolha(m), Some(v)) => {
            let correta = &m.alternativas[m.correta.indice()].texto;
            assert_eq!(
                numero_do_texto(correta),
                Some(v),
                "{}: alternativa correta errada (`{correta}`)",
                p.id
            );
            for (i, a) in m.alternativas.iter().enumerate() {
                if i != m.correta.indice() {
                    assert_ne!(
                        numero_do_texto(&a.texto),
                        Some(v),
                        "{}: a alternativa {} diz a mesma resposta da correta",
                        p.id,
                        Letra::TODAS[i].nome()
                    );
                }
            }
        }
        (Resposta::MultiplaEscolha(m), None) => {
            let correta = &m.alternativas[m.correta.indice()].texto;
            assert!(
                correta.starts_with("Nenhum"),
                "{}: o problema não tem solução e a correta é `{correta}`",
                p.id
            );
            for (i, a) in m.alternativas.iter().enumerate() {
                assert!(
                    i == m.correta.indice() || !a.texto.starts_with("Nenhum"),
                    "{}: duas alternativas dizem que não existe",
                    p.id
                );
            }
        }
    }
    if let Some(v) = esperado {
        assert!(
            cita(&p.explicacao, &v),
            "{}: a explicação não cita a resposta {v}: {}",
            p.id,
            p.explicacao
        );
    }
}

/// Múltipla escolha cuja correta não é um número (um par, uma expressão): o texto da correta é `texto`, nenhuma outra
/// alternativa tem esse texto e a explicação o cita.
pub fn confere_gabarito_texto(p: &Pergunta, texto: &str) {
    let (alts, correta) = alternativas(p);
    assert_eq!(
        alts[correta.indice()].texto,
        texto,
        "{}: alternativa correta errada",
        p.id
    );
    let iguais = alts.iter().filter(|a| a.texto == texto).count();
    assert_eq!(iguais, 1, "{}: `{texto}` aparece mais de uma vez", p.id);
    confere_explicacao_da(p, texto);
}

/// Toda alternativa errada que diz um número tem de **falhar** na conta (`satisfaz` diz se o número resolve o problema).
pub fn confere_distratores(p: &Pergunta, satisfaz: impl Fn(&Numero) -> bool) {
    if let Resposta::MultiplaEscolha(m) = &p.resposta {
        for (i, a) in m.alternativas.iter().enumerate() {
            if i == m.correta.indice() {
                continue;
            }
            if let Some(x) = numero_do_texto(&a.texto) {
                assert!(
                    !satisfaz(&x),
                    "{}: a alternativa {} ({}) também resolve",
                    p.id,
                    Letra::TODAS[i].nome(),
                    a.texto
                );
            }
        }
    }
}

/// Os valores ligados a erros previstos: as respostas numéricas erradas e as alternativas que dizem um número e têm
/// `erro`. Cada item é (id do erro, valor).
pub fn valores_de_erro(p: &Pergunta) -> Vec<(String, Numero)> {
    match &p.resposta {
        Resposta::Numerica(r) => r.erros.iter().map(|e| (e.erro.clone(), e.valor)).collect(),
        Resposta::MultiplaEscolha(m) => m
            .alternativas
            .iter()
            .filter_map(|a| Some((a.erro.clone()?, numero_do_texto(&a.texto)?)))
            .collect(),
    }
}

/// Todo valor de erro de `p` sai da regra de origem do erro (`origem(id do erro, valor)`). Devolve quantos valores
/// conferiu.
pub fn confere_erros(p: &Pergunta, origem: impl Fn(&str, &Numero) -> bool) -> usize {
    let valores = valores_de_erro(p);
    for (erro, valor) in &valores {
        assert!(
            origem(erro, valor),
            "{}: o valor {valor} não vem de `{erro}`",
            p.id
        );
    }
    valores.len()
}

/// Um valor de uma tabela de casos: inteiro (`i64`, o caso comum dos blocos de contas) ou [`Numero`] exato (frações,
/// decimais). O auxiliar converte para [`Numero`] e compara sempre como número exato, sem truncar.
pub trait Valor: Copy + std::fmt::Debug {
    fn numero(self) -> Numero;
}

impl Valor for i64 {
    fn numero(self) -> Numero {
        inteiro(self)
    }
}

impl Valor for Numero {
    fn numero(self) -> Numero {
        self
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Frações exatas
// ---------------------------------------------------------------------------------------------------------------

/// Um número racional exato: `d > 0` e sempre reduzido (`n/d` na forma irredutível). Serve às contas dos testes das
/// aulas (força bruta, método, comparações) sem arredondar; as quatro operações e a comparação são as da matemática.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Fr {
    pub n: i64,
    pub d: i64,
}

impl Fr {
    /// O inteiro `n` (`n/1`).
    pub fn de(n: i64) -> Self {
        Self { n, d: 1 }
    }

    /// `n/d` reduzida; o sinal do denominador passa para o numerador. Pânico se `d` é zero.
    pub fn novo(n: i64, d: i64) -> Self {
        Self::de_i128(n.into(), d.into())
    }

    /// Lê `"3,125"`, `"9/2"`, `"−5"` ou `"40"` (como [`numero_do_texto`]); pânico se o texto não é número.
    pub fn ler(texto: &str) -> Self {
        let n = numero_do_texto(texto).unwrap_or_else(|| panic!("`{texto}` não é um número"));
        Self::novo(n.numerador(), n.denominador())
    }

    /// O valor inteiro; pânico se não é inteiro.
    pub fn inteiro(self) -> i64 {
        assert_eq!(self.d, 1, "{self:?} não é inteiro");
        self.n
    }

    /// Como o texto da aula escreve o número em conta: `"7"` ou `"7/2"` (com `-` no sinal, como `to_string`).
    pub fn texto(self) -> String {
        if self.d == 1 {
            self.n.to_string()
        } else {
            format!("{}/{}", self.n, self.d)
        }
    }

    /// A escrita decimal: `"7"` para inteiros; senão a de [`escrita_decimal`] (`None` se não é exata em 3 casas).
    pub fn decimal(self) -> Option<String> {
        if self.d == 1 {
            let sinal = if self.n < 0 { "−" } else { "" };
            Some(format!("{sinal}{}", self.n.unsigned_abs()))
        } else {
            escrita_decimal(&self.numero())
        }
    }

    /// O mesmo valor como [`Numero`].
    pub fn numero(self) -> Numero {
        razao(self.n, self.d)
    }

    /// `n/d` em `i128`, reduzida, de volta em `i64`; pânico se não cabe (ou se `d` é zero). Único lugar da redução.
    fn de_i128(n: i128, d: i128) -> Self {
        assert!(d != 0, "divisão por zero");
        let g = mdc_i128(n, d).max(1);
        let sinal = if d < 0 { -1 } else { 1 };
        let cabe = |v: i128| i64::try_from(v).expect("fração não cabe em i64");
        Self {
            n: cabe(sinal * n / g),
            d: cabe(sinal * d / g),
        }
    }
}

/// `vezes` vezes o valor `u`, somado uma vez por vez (a força bruta da multiplicação por um número inteiro).
pub fn soma_de(u: Fr, vezes: i64) -> Fr {
    (0..vezes).fold(Fr::de(0), |soma, _| soma + u)
}

impl std::ops::Add for Fr {
    type Output = Fr;
    fn add(self, o: Fr) -> Fr {
        let (a, b, c, d) = (self.n as i128, self.d as i128, o.n as i128, o.d as i128);
        Fr::de_i128(a * d + c * b, b * d)
    }
}

impl std::ops::Sub for Fr {
    type Output = Fr;
    fn sub(self, o: Fr) -> Fr {
        let (a, b, c, d) = (self.n as i128, self.d as i128, o.n as i128, o.d as i128);
        Fr::de_i128(a * d - c * b, b * d)
    }
}

impl std::ops::Mul for Fr {
    type Output = Fr;
    fn mul(self, o: Fr) -> Fr {
        Fr::de_i128(self.n as i128 * o.n as i128, self.d as i128 * o.d as i128)
    }
}

impl std::ops::Div for Fr {
    type Output = Fr;
    fn div(self, o: Fr) -> Fr {
        assert!(o.n != 0, "divisão por zero");
        Fr::de_i128(self.n as i128 * o.d as i128, self.d as i128 * o.n as i128)
    }
}

impl Ord for Fr {
    /// Produto cruzado em `i128` (os denominadores são positivos).
    fn cmp(&self, o: &Fr) -> std::cmp::Ordering {
        (self.n as i128 * o.d as i128).cmp(&(o.n as i128 * self.d as i128))
    }
}

impl PartialOrd for Fr {
    fn partial_cmp(&self, o: &Fr) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl From<Fr> for Numero {
    fn from(f: Fr) -> Numero {
        f.numero()
    }
}

impl Valor for Fr {
    fn numero(self) -> Numero {
        Fr::numero(self)
    }
}

/// Os erros previstos de um caso, como (id do erro, valor que a resposta errada diz).
pub type Erros<V = i64> = Vec<(&'static str, V)>;

/// Uma alternativa de múltipla escolha que diz um número: (valor, id do erro que ela representa).
pub type AlternativaNumerica<V = i64> = (V, Option<&'static str>);

/// Um erro ligado a uma pergunta: o id e, quando a resposta errada é um número (resposta numérica ou alternativa
/// numérica), o valor; `None` para uma alternativa que não diz um número (uma expressão, um par).
pub type ErroLigado = (String, Option<Numero>);

/// A chave de ordenação de [`ErroLigado`] (`Numero` não é ordenável): o id e a escrita do valor.
fn chave(e: &ErroLigado) -> (String, Option<String>) {
    (e.0.clone(), e.1.map(|n| n.to_string()))
}

/// Os erros que o JSON liga a `p`, ordenados: para comparar com a tabela do teste. Nenhum valor é truncado.
pub fn erros_do_json(p: &Pergunta) -> Vec<ErroLigado> {
    let mut v: Vec<ErroLigado> = match &p.resposta {
        Resposta::Numerica(r) => r
            .erros
            .iter()
            .map(|e| (e.erro.clone(), Some(e.valor)))
            .collect(),
        Resposta::MultiplaEscolha(m) => m
            .alternativas
            .iter()
            .filter_map(|a| Some((a.erro.clone()?, numero_do_texto(&a.texto))))
            .collect(),
    };
    v.sort_by_key(chave);
    v
}

/// A tabela de erros de uma pergunta cujos valores são números (`("e-id", 7)`), no formato de [`erros_do_json`].
pub fn erros_com_valor<V: Valor>(erros: &[(&str, V)]) -> Vec<ErroLigado> {
    erros
        .iter()
        .map(|(e, v)| (e.to_string(), Some(v.numero())))
        .collect()
}

/// Os erros das alternativas numéricas de uma tabela (só as que têm erro), no formato de [`erros_do_json`].
pub fn erros_das_alternativas<V: Valor>(
    alternativas: &[AlternativaNumerica<V>],
) -> Vec<ErroLigado> {
    alternativas
        .iter()
        .filter_map(|(x, e)| Some((e.as_ref()?.to_string(), Some(x.numero()))))
        .collect()
}

/// Os ids dos erros de alternativas que não dizem número (`("e-id", sem valor)`), no formato de [`erros_do_json`].
pub fn erros_sem_valor<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<ErroLigado> {
    ids.into_iter().map(|e| (e.to_string(), None)).collect()
}

/// Os erros de uma tabela de alternativas `(texto, dado, erro)` que não dizem número (só as que têm erro), na ordem da
/// tabela. Genérico no 1º campo para servir a `&str` e a `String`.
pub fn erros_da_tabela<A, T>(itens: &[(A, T, Option<&str>)]) -> Vec<ErroLigado> {
    erros_sem_valor(itens.iter().filter_map(|(.., e)| *e))
}

/// Um caso numérico exato: a conta, o método e os erros em `Fr`, guardados no tipo de valor da tabela (`Fr`, ou
/// `Numero` nas tabelas do bloco 4).
pub fn exato<E, V: From<Fr>>(valor: Fr, metodo: Fr, erros: &[(&'static str, Fr)]) -> Caso<E, V> {
    Caso::Num {
        valor: valor.into(),
        metodo: metodo.into(),
        erros: erros.iter().map(|&(e, v)| (e, v.into())).collect(),
    }
}

/// As alternativas da múltipla escolha são, nesta ordem, exatamente os valores da tabela, com os mesmos erros.
/// Devolve o índice da correta.
pub fn confere_alternativas_numericas<V: Valor>(
    p: &Pergunta,
    esperadas: &[AlternativaNumerica<V>],
) -> usize {
    let (alts, correta) = alternativas(p);
    assert_eq!(alts.len(), esperadas.len(), "{}", p.id);
    for (a, (valor, erro)) in alts.iter().zip(esperadas) {
        assert_eq!(
            numero_do_texto(&a.texto),
            Some(valor.numero()),
            "{}: alternativa `{}`",
            p.id,
            a.texto
        );
        assert_eq!(a.erro.as_deref(), *erro, "{}: erro de `{}`", p.id, a.texto);
    }
    correta.indice()
}

/// Como [`confere_alternativas_numericas`] e, além disso, **só** a alternativa correta passa em `serve(valor)` (a conta
/// refeita a partir do valor da alternativa) e o gabarito do JSON é o valor dela. Devolve o índice da correta.
pub fn confere_alternativas_por<V: Valor>(
    p: &Pergunta,
    alternativas: &[AlternativaNumerica<V>],
    serve: impl Fn(&V) -> bool,
) -> usize {
    let indice = confere_alternativas_numericas(p, alternativas);
    for (i, (valor, _)) in alternativas.iter().enumerate() {
        assert_eq!(
            serve(valor),
            i == indice,
            "{}: alternativa {}",
            p.id,
            valor.numero()
        );
    }
    confere_gabarito(p, Some(alternativas[indice].0.numero()));
    indice
}

/// As alternativas de texto (fórmulas, pares, contas) são, nesta ordem, as da tabela `(texto, dado, erro)`; **só** a
/// alternativa correta passa em `serve(dado)` (a conta refeita a partir do dado); cada alternativa liga o erro da tabela;
/// a explicação cita o texto da correta.
pub fn confere_formulas<T>(
    p: &Pergunta,
    itens: &[(&str, T, Option<&str>)],
    serve: impl Fn(&T) -> bool,
) {
    let textos: Vec<&str> = itens.iter().map(|(t, ..)| *t).collect();
    let (alts, correta) = textos_das_alternativas(p, &textos);
    for (i, (texto, dado, erro)) in itens.iter().enumerate() {
        assert_eq!(serve(dado), i == correta.indice(), "{}: `{texto}`", p.id);
        assert_eq!(
            alts[i].erro.as_deref(),
            *erro,
            "{}: erro de `{texto}`",
            p.id
        );
    }
    confere_gabarito_texto(p, textos[correta.indice()]);
}

/// Uma alternativa de múltipla escolha de problema **sem solução**: (texto, o número que diz ou `None` para a
/// "Nenhum...", erro previsto que ela representa).
pub type ItemSemSolucao = (&'static str, Option<i64>, Option<&'static str>);

/// A pergunta não tem solução: a correta é a única que começa com "Nenhum" e cada alternativa que diz um número
/// **falha** em `serve` (a conta refeita a partir do número). `existe_solucao` é o que a busca achou: tem de ser falso.
pub fn confere_sem_solucao(
    p: &Pergunta,
    itens: &[ItemSemSolucao],
    existe_solucao: bool,
    serve: impl Fn(i64) -> bool,
) {
    assert!(
        !existe_solucao,
        "{}: a busca devia achar nenhuma solução",
        p.id
    );
    confere_gabarito(p, None);
    confere_formulas(p, itens, |dito| match dito {
        Some(n) => serve(*n),
        None => !existe_solucao,
    });
}

/// Os erros que a tabela de um [`ItemSemSolucao`] liga, no formato de [`erros_do_json`]: o valor quando a alternativa é
/// um número.
pub fn erros_dos_itens_sem_solucao(itens: &[ItemSemSolucao]) -> Vec<ErroLigado> {
    itens
        .iter()
        .filter_map(|(_, dito, erro)| Some((erro.as_ref()?.to_string(), dito.map(inteiro))))
        .collect()
}

/// O enunciado cita cada um dos `dados` da tabela de casos.
pub fn confere_enunciado(p: &Pergunta, dados: &[&str]) {
    for trecho in dados {
        assert!(
            p.enunciado.contains(trecho),
            "{}: o enunciado não cita `{trecho}`: {}",
            p.id,
            p.enunciado
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos comum aos blocos
// ---------------------------------------------------------------------------------------------------------------

/// Como uma pergunta é recalculada. Os três casos numéricos valem para qualquer bloco; o que é de **uma** aula (uma
/// enumeração, uma fórmula, um par de números) entra como `Proprio(E)`, com o `E` que o módulo da aula define. Os valores
/// de erro e os distratores são **contas de origem**: a regra do erro escrita em Rust, nunca o número copiado do JSON.
pub enum Caso<E, V = i64> {
    /// Revisão: a conta e um segundo caminho.
    Conta { valor: V, metodo: V },
    /// Um número (numérica, ou múltipla escolha cujas erradas são só os erros previstos) que sai de uma conta
    /// (`valor`) e do método da aula (`metodo`); `erros` são as respostas ligadas a erros previstos.
    Num {
        valor: V,
        metodo: V,
        erros: Erros<V>,
    },
    /// Múltipla escolha cujas alternativas são números, na ordem do JSON, cada uma com o erro que representa.
    Alts {
        valor: V,
        metodo: V,
        alternativas: Vec<AlternativaNumerica<V>>,
    },
    /// Um caso que só essa aula tem.
    Proprio(E),
}

/// Uma linha da tabela de casos: o id da pergunta, os trechos que o enunciado tem de citar e o caso.
pub type Linha<E, V = i64> = (&'static str, Vec<&'static str>, Caso<E, V>);

/// Recalcula o gabarito de um caso numérico comum.
fn confere_caso_numerico<E, V: Valor>(p: &Pergunta, caso: &Caso<E, V>) {
    match caso {
        Caso::Conta { valor, metodo } => {
            assert_eq!(valor.numero(), metodo.numero(), "{}: dois caminhos", p.id);
            confere_gabarito(p, Some(valor.numero()));
        }
        Caso::Num {
            valor,
            metodo,
            erros,
        } => {
            assert_eq!(
                valor.numero(),
                metodo.numero(),
                "{}: a conta e o método discordam",
                p.id
            );
            confere_gabarito(p, Some(valor.numero()));
            confere_distratores(p, |x| *x == valor.numero());
            if let Resposta::MultiplaEscolha(m) = &p.resposta {
                // Toda alternativa errada é um valor documentado: um erro previsto.
                let mut erradas: Vec<String> = m
                    .alternativas
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != m.correta.indice())
                    .map(|(_, a)| {
                        numero_do_texto(&a.texto)
                            .unwrap_or_else(|| panic!("{}: alternativa não numérica", p.id))
                            .to_string()
                    })
                    .collect();
                let mut documentadas: Vec<String> =
                    erros.iter().map(|(_, v)| v.numero().to_string()).collect();
                erradas.sort();
                documentadas.sort();
                assert_eq!(
                    erradas, documentadas,
                    "{}: alternativas erradas fora da tabela",
                    p.id
                );
            }
        }
        Caso::Alts {
            valor,
            metodo,
            alternativas,
        } => {
            assert_eq!(
                valor.numero(),
                metodo.numero(),
                "{}: a conta e o método discordam",
                p.id
            );
            confere_alternativas_por(p, alternativas, |x| x.numero() == valor.numero());
            confere_distratores(p, |x| *x == valor.numero());
        }
        Caso::Proprio(_) => unreachable!("o caso próprio é do módulo da aula"),
    }
}

/// Recalcula o gabarito de **toda** pergunta da tabela: cobertura (a tabela e a aula têm as mesmas perguntas), enunciado
/// com os dados, e a conta de cada caso. Os casos comuns saem daqui; `proprio(pergunta, id, caso)` cuida dos `Proprio`.
pub fn confere_gabaritos<E, V: Valor>(
    aula: &Aula,
    casos: &[Linha<E, V>],
    proprio: impl Fn(&Pergunta, &str, &E),
) {
    let ids: Vec<&str> = casos.iter().map(|(id, ..)| *id).collect();
    confere_cobertura(aula, &ids);
    let perguntas = perguntas_por_id(aula);
    for (id, dados, caso) in casos {
        let p = perguntas[id];
        confere_enunciado(p, dados);
        match caso {
            Caso::Proprio(e) => proprio(p, id, e),
            comum => confere_caso_numerico(p, comum),
        }
    }
}

/// Os erros que a tabela documenta para um caso, no formato de [`erros_do_json`]; `proprio` dá os de um `Proprio`.
pub fn erros_do_caso<E, V: Valor>(
    caso: &Caso<E, V>,
    proprio: &impl Fn(&E) -> Vec<ErroLigado>,
) -> Vec<ErroLigado> {
    let mut v: Vec<ErroLigado> = match caso {
        Caso::Conta { .. } => vec![],
        Caso::Num { erros, .. } => erros_com_valor(erros),
        Caso::Alts { alternativas, .. } => erros_das_alternativas(alternativas),
        Caso::Proprio(e) => proprio(e),
    };
    v.sort_by_key(chave);
    v
}

/// Os erros de **toda** a aula saem da regra de origem da tabela: os do JSON são exatamente os da tabela (id e valor,
/// sem truncar), cada valor numérico vem da regra do erro, e os ids usados são exatamente os `erros_previstos` da aula
/// (`previstos` ao todo). `conferidos` é a quantidade de erros ligados a perguntas. `erros_proprios` dá os erros de cada
/// caso `Proprio`.
pub fn confere_erros_da_aula<E, V: Valor>(
    aula: &Aula,
    casos: &[Linha<E, V>],
    erros_proprios: impl Fn(&E) -> Vec<ErroLigado>,
    previstos: usize,
    conferidos: usize,
) {
    let perguntas = perguntas_por_id(aula);
    let mut usados = BTreeSet::new();
    let mut total = 0;
    for (id, _, caso) in casos {
        let p = perguntas[id];
        let do_json = erros_do_json(p);
        let tabela = erros_do_caso(caso, &erros_proprios);
        assert_eq!(
            do_json, tabela,
            "{id}: erros do JSON fora da regra de origem"
        );
        confere_erros(p, |erro, valor| {
            tabela.contains(&(erro.to_string(), Some(*valor)))
        });
        total += do_json.len();
        usados.extend(do_json.into_iter().map(|(e, _)| e));
    }
    let da_aula: BTreeSet<String> = aula.erros_previstos.iter().map(|e| e.id.clone()).collect();
    assert_eq!(usados, da_aula, "erros usados e erros previstos divergem");
    assert_eq!(da_aula.len(), previstos);
    assert_eq!(total, conferidos, "quantidade de erros conferidos");
}

/// Os ids da tabela de casos são exatamente os das perguntas da aula: nenhuma pergunta escapa da conferência.
pub fn confere_cobertura(aula: &Aula, ids: &[&str]) {
    let da_tabela: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(da_tabela.len(), ids.len(), "id repetido na tabela de casos");
    let da_aula: BTreeSet<&str> = aula.perguntas().map(|(_, _, p)| p.id.as_str()).collect();
    assert_eq!(
        da_tabela, da_aula,
        "a tabela de casos e as perguntas da aula divergem"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// Exposição e quadro
// ---------------------------------------------------------------------------------------------------------------

/// O texto de cada entrada do quadro, pelo id.
pub fn textos_do_quadro(aula: &Aula) -> BTreeMap<&str, &str> {
    aula.quadro
        .regioes
        .iter()
        .flat_map(|r| &r.entradas)
        .map(|e| (e.id.as_str(), e.texto.as_str()))
        .collect()
}

/// A entrada `id` do quadro contém `trecho` (que o teste monta com `format!` a partir dos dados).
pub fn confere_quadro(aula: &Aula, id: &str, trecho: &str) {
    let quadro = textos_do_quadro(aula);
    let texto = quadro
        .get(id)
        .unwrap_or_else(|| panic!("sem a entrada `{id}`"));
    assert!(
        texto.contains(trecho),
        "`{id}`: falta `{trecho}` em `{texto}`"
    );
}

/// O texto de cada `Passo::Fala` entre `passos`, na ordem (o único filtro de falas dos testes).
pub fn falas_dos_passos<'a>(passos: impl IntoIterator<Item = &'a Passo>) -> Vec<&'a str> {
    passos
        .into_iter()
        .filter_map(|p| match p {
            Passo::Fala(f) => Some(f.as_str()),
            _ => None,
        })
        .collect()
}

/// A mensagem de pânico de quem pede a etapa `tipo` de uma aula que não a tem (a mesma nos testes e nos auxiliares).
pub fn sem_a_etapa(id: &str, tipo: TipoEtapa) -> String {
    format!("a aula `{id}` não tem a etapa {tipo:?}")
}

/// Os passos da etapa `tipo`; pânico se a aula não a tem.
pub fn passos_da_etapa(aula: &Aula, tipo: TipoEtapa) -> &[Passo] {
    &aula
        .etapas
        .iter()
        .find(|e| e.etapa == tipo)
        .unwrap_or_else(|| panic!("{}", sem_a_etapa(&aula.id, tipo)))
        .passos
}

/// As falas da etapa `tipo`, na ordem.
pub fn falas_da_etapa(aula: &Aula, tipo: TipoEtapa) -> Vec<&str> {
    falas_dos_passos(passos_da_etapa(aula, tipo))
}

/// Todas as falas da aula, na ordem dos passos.
pub fn falas_da_aula(aula: &Aula) -> Vec<&str> {
    falas_dos_passos(aula.passos().map(|(.., p)| p))
}

/// As falas da exposição (a exploração antes da primeira pergunta), na ordem.
pub fn falas_da_exposicao(aula: &Aula) -> Vec<&str> {
    falas_dos_passos(
        passos_da_etapa(aula, TipoEtapa::Exploracao)
            .iter()
            .take_while(|p| !matches!(p, Passo::Pergunta(_))),
    )
}

/// Cada trecho (montado a partir dos dados) está em alguma das falas.
pub fn confere_falas(falas: &[&str], trechos: &[String]) {
    for t in trechos {
        assert!(
            falas.iter().any(|f| f.contains(t.as_str())),
            "nenhuma fala da exposição diz `{t}`"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Variação e contagens
// ---------------------------------------------------------------------------------------------------------------

/// A sequência de variação é exatamente `esperado`: id, categorias, padrão de Marton e formato de cada item, na ordem.
pub fn confere_variacao(
    aula: &Aula,
    esperado: &[(&str, &[CategoriaVariacao], PadraoMarton, FormatoVariacao)],
) {
    use olimpic_core::aula::UsoPergunta;
    let sequencia: Vec<_> = aula
        .perguntas()
        .filter(|(_, _, p)| p.uso == UsoPergunta::Variacao)
        .map(|(_, _, p)| (p.id.as_str(), p.variacao.as_ref().expect("variação")))
        .collect();
    let ids: Vec<&str> = sequencia.iter().map(|(id, _)| *id).collect();
    let esperados: Vec<&str> = esperado.iter().map(|(id, ..)| *id).collect();
    assert_eq!(ids, esperados, "ids da sequência de variação");
    for ((id, v), (_, categorias, padrao, formato)) in sequencia.iter().zip(esperado) {
        assert_eq!(v.categorias, *categorias, "{id}: categorias");
        assert_eq!(v.padrao, *padrao, "{id}: padrão de Marton");
        assert_eq!(v.formato, *formato, "{id}: formato");
    }
}

/// Quantas perguntas há de cada uso (`verificacao`, `variacao`, `saida`, `pratica`).
pub fn contagem_por_uso(aula: &Aula) -> BTreeMap<String, usize> {
    let mut usos: BTreeMap<String, usize> = BTreeMap::new();
    for (_, _, p) in aula.perguntas() {
        *usos.entry(p.uso.codigo()).or_default() += 1;
    }
    usos
}

/// A estrutura padrão de uma aula do curso (metodologia 4.2): minutos por etapa, perguntas por uso, referências e as
/// entradas de cada região do quadro. Só as práticas e a quantidade de erros previstos mudam de aula para aula.
///
/// `praticas`: (id, referência) da prática de nível base, variação e extensão, nessa ordem.
pub fn confere_estrutura_padrao(aula: &Aula, praticas: [(&str, &str); 3], erros_previstos: usize) {
    use olimpic_core::aula::UsoPergunta;
    let minutos: Vec<u8> = aula.etapas.iter().map(|e| e.minutos).collect();
    assert_eq!(minutos, [4, 3, 12, 12, 3, 8]);
    assert_eq!(minutos.iter().map(|m| u32::from(*m)).sum::<u32>(), 42);

    let esperados: BTreeMap<String, usize> = [
        ("verificacao", 8),
        ("variacao", 6),
        ("saida", 3),
        ("pratica", 3),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    assert_eq!(contagem_por_uso(aula), esperados);
    assert_eq!(aula.perguntas().count(), 20);

    let da_aula: Vec<(&str, Option<String>, Option<&str>)> = aula
        .perguntas()
        .filter(|(_, _, p)| p.uso == UsoPergunta::Pratica)
        .map(|(_, _, p)| {
            (
                p.id.as_str(),
                p.nivel.map(|n| n.codigo()),
                p.referencia.as_deref(),
            )
        })
        .collect();
    let esperadas: Vec<(&str, Option<String>, Option<&str>)> = praticas
        .iter()
        .zip(["base", "variacao", "extensao"])
        .map(|((id, referencia), nivel)| (*id, Some(nivel.to_string()), Some(*referencia)))
        .collect();
    assert_eq!(da_aula, esperadas);

    assert_eq!(aula.erros_previstos.len(), erros_previstos);
    assert_eq!(aula.referencias.len(), 3);
    let regioes: Vec<usize> = aula
        .quadro
        .regioes
        .iter()
        .map(|r| r.entradas.len())
        .collect();
    assert_eq!(regioes, [4, 4, 2, 2]);
}

// ---------------------------------------------------------------------------------------------------------------
// Força bruta
// ---------------------------------------------------------------------------------------------------------------

/// Todas as permutações de `itens` (n! listas, em ordem lexicográfica dos índices). Serve para conferir por enumeração
/// os problemas de "use estes algarismos, cada um uma vez".
pub fn permutacoes<T: Clone>(itens: &[T]) -> Vec<Vec<T>> {
    if itens.len() <= 1 {
        return vec![itens.to_vec()];
    }
    let mut todas = Vec::new();
    for i in 0..itens.len() {
        let mut resto = itens.to_vec();
        let escolhido = resto.remove(i);
        for mut cauda in permutacoes(&resto) {
            cauda.insert(0, escolhido.clone());
            todas.push(cauda);
        }
    }
    todas
}

/// Os divisores de `n` (> 0), em ordem crescente, por busca de 1 a `n`.
pub fn divisores(n: i64) -> Vec<i64> {
    (1..=n).filter(|d| n % d == 0).collect()
}

/// A fatoração de `n` (> 1) em primos, em ordem crescente e com repetição, por divisões sucessivas.
pub fn fatoracao(mut n: i64) -> Vec<i64> {
    let mut fatores = Vec::new();
    let mut p = 2;
    while n > 1 {
        if n % p == 0 {
            fatores.push(p);
            n /= p;
        } else {
            p += 1;
        }
    }
    fatores
}

/// O máximo divisor comum em `i128` (Euclides); sempre não negativo.
fn mdc_i128(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { mdc_i128(b, a % b) }
}

/// O máximo divisor comum (Euclides); sempre não negativo.
pub fn mdc(a: i64, b: i64) -> i64 {
    i64::try_from(mdc_i128(a.into(), b.into())).expect("mdc não cabe em i64")
}

/// O mínimo múltiplo comum de `a` e `b` (> 0).
pub fn mmc(a: i64, b: i64) -> i64 {
    a / mdc(a, b) * b
}

/// O único elemento de `achados`: a busca por força bruta tem de dar exatamente uma resposta.
pub fn so_um<T: std::fmt::Debug>(mut achados: Vec<T>) -> T {
    assert_eq!(achados.len(), 1, "esperava uma só solução: {achados:?}");
    achados.remove(0)
}

/// O produto cartesiano dos intervalos `0..tamanhos[i]`: toda tupla `t` com `t[i] < tamanhos[i]`, em ordem
/// lexicográfica. Sem intervalos, uma só tupla, a vazia.
pub fn tuplas(tamanhos: &[usize]) -> Vec<Vec<usize>> {
    let mut todas = vec![Vec::new()];
    for &tamanho in tamanhos {
        todas = todas
            .into_iter()
            .flat_map(|t| {
                (0..tamanho).map(move |i| {
                    let mut nova = t.clone();
                    nova.push(i);
                    nova
                })
            })
            .collect();
    }
    todas
}

/// Os subconjuntos de `k` itens de `itens`, cada um na ordem de `itens` e sem repetir (C(n, k) listas).
pub fn combinacoes<T: Clone>(itens: &[T], k: usize) -> Vec<Vec<T>> {
    if k == 0 {
        return vec![Vec::new()];
    }
    let mut todas = Vec::new();
    for i in 0..itens.len() {
        for mut cauda in combinacoes(&itens[i + 1..], k - 1) {
            cauda.insert(0, itens[i].clone());
            todas.push(cauda);
        }
    }
    todas
}
