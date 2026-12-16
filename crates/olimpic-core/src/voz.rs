//! Voz do professor, parte pura: escolha da voz pt-BR, aviso de voz ausente, tradução do texto da aula para o texto
//! que o sintetizador lê (símbolos e números por extenso) e corte do texto em trechos curtos (o navegador interrompe
//! uma fala longa demais). O app só entrega a lista de vozes do navegador e executa os pedidos.

/// Idioma da voz do navegador.
pub const VOZ_IDIOMA: &str = "pt-BR";

/// Tamanho máximo, em caracteres, de um trecho falado de uma vez.
pub const MAX_CARACTERES_TRECHO: usize = 100;

/// Aviso quando o navegador não tem nenhuma voz em português do Brasil.
pub const AVISO_SEM_VOZ_PT_BR: &str = "Este navegador não tem voz em português do Brasil. Para ouvir o professor, use o Edge ou o Chrome.";

/// Uma voz que o navegador oferece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VozDisponivel {
    pub nome: String,
    pub idioma: String,
    /// Voz instalada no aparelho (as da nuvem soam melhor, em geral, mas precisam de rede).
    pub local: bool,
}

fn eh_pt_br(voz: &VozDisponivel) -> bool {
    voz.idioma.trim().replace('_', "-").to_lowercase() == "pt-br"
}

/// A melhor voz pt-BR da lista (o índice dela), ou `None` sem nenhuma. Preferência pelo nome, sem diferenciar
/// maiúsculas: "natural" ou "neural"; "google"; "online", "premium", "enhanced" ou "aprimorada"; as demais. Empate:
/// a primeira da lista.
pub fn escolher_voz(vozes: &[VozDisponivel]) -> Option<usize> {
    let classe = |nome: &str| -> u8 {
        let n = nome.to_lowercase();
        let tem = |chaves: &[&str]| chaves.iter().any(|c| n.contains(c));
        if tem(&["natural", "neural"]) {
            0
        } else if tem(&["google"]) {
            1
        } else if tem(&["online", "premium", "enhanced", "aprimorada"]) {
            2
        } else {
            3
        }
    };
    vozes
        .iter()
        .enumerate()
        .filter(|(_, v)| eh_pt_br(v))
        .min_by_key(|(i, v)| (classe(&v.nome), *i))
        .map(|(i, _)| i)
}

/// O aviso de voz: `None` com a lista vazia (o navegador ainda não carregou as vozes) ou com alguma voz pt-BR;
/// [`AVISO_SEM_VOZ_PT_BR`] com vozes, mas nenhuma pt-BR.
pub fn aviso_de_voz(vozes: &[VozDisponivel]) -> Option<&'static str> {
    if vozes.is_empty() || escolher_voz(vozes).is_some() {
        None
    } else {
        Some(AVISO_SEM_VOZ_PT_BR)
    }
}

/// A letra ASCII em `c[i]` está sozinha (variável como o `g` de `2g`, o `f` de `2f(x)`, o `x` de `-x²`)? Vale se vem
/// no início, depois de espaço, de dígito, de abertura ou operador (`(`, `[`, `=`, `+`, `−`, `×`, `÷`, `·`,
/// comparações; `/` só depois de dígito, como em `1/f(x)`, nunca depois de letra, por causa de `km/h`) ou de um
/// sinal `-` que abre o termo, e não é seguida de letra ou dígito (os expoentes `²` e `³` não contam), de
/// apóstrofo, de hífen ou de `$`. Único predicado de "letra solta" do módulo.
fn letra_solta_em(c: &[char], i: usize) -> bool {
    if !c.get(i).is_some_and(char::is_ascii_alphabetic) {
        return false;
    }
    let antes_ok = i == 0
        || c[i - 1].is_whitespace()
        || c[i - 1].is_ascii_digit()
        || "([=+\u{2212}×÷·<>≤≥≠≈".contains(c[i - 1])
        || (c[i - 1] == '/' && i >= 2 && c[i - 2].is_ascii_digit())
        || (c[i - 1] == '-' && (i == 1 || c[i - 2].is_whitespace()));
    let depois_ok = c.get(i + 1).is_none_or(|x| {
        (!x.is_alphanumeric() || matches!(x, '²' | '³')) && !matches!(x, '\'' | '’' | '-' | '$')
    });
    antes_ok && depois_ok
}

fn eh_digito(c: Option<&char>) -> bool {
    c.is_some_and(char::is_ascii_digit)
}

/// `R$ 3,00` → "3 reais"; `R$ 2,05` → "2 reais e 5 centavos"; `R$ 0,25` → "25 centavos"; `R$ 10` → "10 reais";
/// `R$ 1,5` → "1 real e 50 centavos". Espera o milhar já sem ponto (ver [`tirar_milhar`]).
fn trocar_moeda(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == 'R' && c.get(i + 1) == Some(&'$') {
            let mut j = i + 2;
            while c.get(j) == Some(&' ') {
                j += 1;
            }
            let inicio = j;
            while eh_digito(c.get(j)) {
                j += 1;
            }
            if j > inicio {
                let inteiro: String = c[inicio..j].iter().collect();
                let mut fim = j;
                let mut centavos: u32 = 0;
                if c.get(j) == Some(&',') && eh_digito(c.get(j + 1)) {
                    let mut k = j + 1;
                    while eh_digito(c.get(k)) && k < j + 3 {
                        k += 1;
                    }
                    if !eh_digito(c.get(k)) {
                        let casas: String = c[j + 1..k].iter().collect();
                        centavos = casas.parse().unwrap_or(0) * if k == j + 2 { 10 } else { 1 };
                        fim = k;
                    }
                }
                let reais = inteiro.trim_start_matches('0');
                let reais = if reais.is_empty() { "0" } else { reais };
                let moeda_inteira = if reais == "1" {
                    "1 real".to_string()
                } else {
                    format!("{reais} reais")
                };
                let cent = if centavos == 1 {
                    "1 centavo".to_string()
                } else {
                    format!("{centavos} centavos")
                };
                match (reais, centavos) {
                    (_, 0) => saida.push_str(&moeda_inteira),
                    ("0", _) => saida.push_str(&cent),
                    _ => saida.push_str(&format!("{moeda_inteira} e {cent}")),
                }
                i = fim;
                continue;
            }
        }
        saida.push(c[i]);
        i += 1;
    }
    saida
}

/// `1.500` → `1500`: o ponto entre um dígito e exatamente três dígitos (que não são seguidos de outro dígito).
pub fn tirar_milhar(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::new();
    for (i, &ch) in c.iter().enumerate() {
        let milhar = ch == '.'
            && i > 0
            && c[i - 1].is_ascii_digit()
            && (1..=3).all(|k| eh_digito(c.get(i + k)))
            && !eh_digito(c.get(i + 4));
        if !milhar {
            saida.push(ch);
        }
    }
    saida
}

/// Parênteses viram pausa: `(` depois de dígito vira ", "; colado a uma letra solta (`f(x)`) vira " de "; nos demais
/// casos some. `)` some antes de pontuação ou do fim e, nos demais casos, vira ",".
fn trocar_parenteses(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::new();
    for (i, &ch) in c.iter().enumerate() {
        match ch {
            '(' => {
                let anterior = c[..i].iter().rev().find(|x| !x.is_whitespace());
                let letra_solta = i > 0 && letra_solta_em(&c, i - 1);
                if anterior.is_some_and(char::is_ascii_digit) {
                    saida.push_str(", ");
                } else if letra_solta {
                    saida.push_str(" de ");
                }
            }
            ')' => {
                let seguinte = c[i + 1..].iter().find(|x| !x.is_whitespace());
                if seguinte.is_some_and(|x| !",.;:!?".contains(*x)) {
                    saida.push(',');
                }
            }
            _ => saida.push(ch),
        }
    }
    saida
}

/// Símbolos matemáticos por extenso (com espaço em volta, que a limpeza depois acerta).
fn trocar_simbolos(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::new();
    for (i, &ch) in c.iter().enumerate() {
        let palavra = match ch {
            '×' => "vezes",
            '÷' => "dividido por",
            '\u{2212}' => "menos",
            '+' => "mais",
            '=' => "é igual a",
            '≠' => "é diferente de",
            '≤' => "é menor ou igual a",
            '≥' => "é maior ou igual a",
            '<' => "é menor que",
            '>' => "é maior que",
            '%' => "por cento",
            '→' => "então",
            '≈' => "é aproximadamente",
            '²' => "ao quadrado",
            '³' => "ao cubo",
            '/' if i > 0
                && c[i - 1].is_ascii_digit()
                && (eh_digito(c.get(i + 1)) || letra_solta_em(&c, i + 1)) =>
            {
                "sobre"
            }
            '-' => {
                let antes_branco = i == 0 || c[i - 1].is_whitespace();
                let depois_branco = c.get(i + 1).is_none_or(|x| x.is_whitespace());
                let letra_solta = letra_solta_em(&c, i + 1);
                if antes_branco && (depois_branco || eh_digito(c.get(i + 1)) || letra_solta) {
                    "menos"
                } else {
                    saida.push(ch);
                    continue;
                }
            }
            _ => {
                saida.push(ch);
                continue;
            }
        };
        saida.push(' ');
        saida.push_str(palavra);
        saida.push(' ');
    }
    saida
}

/// O nome falado de uma letra solta; `None` nas vogais a, e, i, o, u (que são palavras: "a", "e", "o").
fn nome_da_letra(letra: char) -> Option<&'static str> {
    Some(match letra.to_ascii_lowercase() {
        'b' => "bê",
        'c' => "cê",
        'd' => "dê",
        'f' => "efe",
        'g' => "gê",
        'h' => "agá",
        'j' => "jota",
        'k' => "cá",
        'l' => "ele",
        'm' => "eme",
        'n' => "ene",
        'p' => "pê",
        'q' => "quê",
        'r' => "erre",
        's' => "esse",
        't' => "tê",
        'v' => "vê",
        'w' => "dáblio",
        'x' => "xis",
        'y' => "ípsilon",
        'z' => "zê",
        _ => return None,
    })
}

/// Uma letra ASCII sozinha (variável, como o `g` de `2g`) vira o nome da letra.
fn ler_letras_soltas(texto: &str) -> String {
    let c: Vec<char> = texto.chars().collect();
    let mut saida = String::new();
    for (i, &ch) in c.iter().enumerate() {
        if letra_solta_em(&c, i)
            && let Some(nome) = nome_da_letra(ch)
        {
            if i > 0 && c[i - 1].is_ascii_digit() {
                saida.push(' ');
            }
            saida.push_str(nome);
            continue;
        }
        saida.push(ch);
    }
    saida
}

/// Espaços repetidos viram um, sai o espaço antes de `,.;:!?` e `,,` vira `,`.
fn limpar(texto: &str) -> String {
    let junto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut saida = String::new();
    for ch in junto.chars() {
        if ",.;:!?".contains(ch) && saida.ends_with(' ') {
            saida.pop();
        }
        saida.push(ch);
    }
    while saida.contains(",,") {
        saida = saida.replace(",,", ",");
    }
    saida.trim().to_string()
}

/// O texto da aula como o sintetizador deve lê-lo: milhar, moeda, parênteses, símbolos e letras soltas por extenso
/// ("35 × 2 = 70" → "35 vezes 2 é igual a 70"; "2g + 4c" → "2 gê mais 4 cê"; "1/2" → "1 sobre 2"; "x²" → "xis ao
/// quadrado"; "f(x)" → "efe de xis"). Texto comum não muda.
pub fn texto_falado(texto: &str) -> String {
    let t = tirar_milhar(texto);
    let t = trocar_moeda(&t);
    let t = trocar_parenteses(&t);
    let t = trocar_simbolos(&t);
    let t = ler_letras_soltas(&t);
    limpar(&t)
}

/// Corta `frase` (sem pontuação final no meio) em partes de até [`MAX_CARACTERES_TRECHO`] caracteres: depois da
/// última ", ", "; " ou ": " que cabe; senão, no último espaço que cabe.
fn quebrar_frase(frase: &str, saida: &mut Vec<String>) {
    let mut resto: Vec<char> = frase.chars().collect();
    while resto.len() > MAX_CARACTERES_TRECHO {
        let espaco_em = |k: &usize| resto.get(*k) == Some(&' ');
        let por_pontuacao = (1..=MAX_CARACTERES_TRECHO)
            .rev()
            .find(|k| espaco_em(k) && matches!(resto[k - 1], ',' | ';' | ':'));
        let por_espaco = (1..=MAX_CARACTERES_TRECHO).rev().find(|k| espaco_em(k));
        let Some(corte) = por_pontuacao.or(por_espaco) else {
            break;
        };
        saida.push(resto[..corte].iter().collect());
        resto.drain(..=corte);
    }
    if !resto.is_empty() {
        saida.push(resto.iter().collect());
    }
}

/// Corta o texto falado em trechos curtos: primeiro em frases (depois de `.`, `!` ou `?` seguidos de espaço), depois
/// as frases longas demais. `trechos(t).join(" ") == t` para `t` sem espaços repetidos; nunca há trecho vazio.
pub fn trechos(texto: &str) -> Vec<String> {
    let c: Vec<char> = texto.chars().collect();
    let mut frases: Vec<String> = Vec::new();
    let mut atual = String::new();
    for &ch in &c {
        if ch.is_whitespace() && atual.ends_with(['.', '!', '?']) {
            frases.push(std::mem::take(&mut atual));
        } else if !(atual.is_empty() && ch.is_whitespace()) {
            atual.push(ch);
        }
    }
    if !atual.is_empty() {
        frases.push(atual);
    }
    let mut saida = Vec::new();
    for frase in frases {
        quebrar_frase(&frase, &mut saida);
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::Passo;
    use crate::teste_aux::minima_aula;

    fn voz(nome: &str, idioma: &str) -> VozDisponivel {
        VozDisponivel {
            nome: nome.into(),
            idioma: idioma.into(),
            local: true,
        }
    }

    #[test]
    fn texto_falado_troca_simbolos_por_palavras() {
        assert_eq!(texto_falado("Quanto é 35 × 2?"), "Quanto é 35 vezes 2?");
        assert_eq!(
            texto_falado("Quanto é (94 − 70) ÷ 2?"),
            "Quanto é 94 menos 70, dividido por 2?"
        );
        assert_eq!(
            texto_falado("35 × 2 = 70: 30 × 2 = 60 e 5 × 2 = 10."),
            "35 vezes 2 é igual a 70: 30 vezes 2 é igual a 60 e 5 vezes 2 é igual a 10."
        );
        assert_eq!(texto_falado("−5"), "menos 5");
        assert_eq!(
            texto_falado(
                "No método de Sunzi, depois de dividir as 94 patas por 2 (47), por que 47 − 35 dá o número de coelhos?"
            ),
            "No método de Sunzi, depois de dividir as 94 patas por 2, 47, por que 47 menos 35 dá o número de coelhos?"
        );
    }

    #[test]
    fn texto_falado_le_letras_isoladas_e_moeda() {
        assert_eq!(
            texto_falado(
                "Em g + c = 35 e 2g + 4c = 94, qual passo é o mesmo que supor que todos são galinhas?"
            ),
            "Em gê mais cê é igual a 35 e 2 gê mais 4 cê é igual a 94, qual passo é o mesmo que supor que todos são galinhas?"
        );
        assert_eq!(
            texto_falado("coelhos = (p − 2n) ÷ 2"),
            "coelhos é igual a pê menos 2 ene, dividido por 2"
        );
        assert_eq!(
            texto_falado("2n ≤ p ≤ 4n"),
            "2 ene é menor ou igual a pê é menor ou igual a 4 ene"
        );
        assert_eq!(
            texto_falado("Soma S e diferença D: qual expressão dá o maior?"),
            "Soma esse e diferença dê: qual expressão dá o maior?"
        );
        assert_eq!(texto_falado("R$ 3,00 ao todo"), "3 reais ao todo");
        assert_eq!(texto_falado("R$ 1,00"), "1 real");
        assert_eq!(texto_falado("R$ 2,05"), "2 reais e 5 centavos");
        assert_eq!(texto_falado("R$ 0,25"), "25 centavos");
        assert_eq!(texto_falado("mais de 1.500 anos"), "mais de 1500 anos");
    }

    #[test]
    fn texto_falado_le_formatos_de_real() {
        assert_eq!(texto_falado("R$ 1.500,00"), "1500 reais");
        assert_eq!(texto_falado("R$ 10"), "10 reais");
        assert_eq!(texto_falado("R$10,50"), "10 reais e 50 centavos");
        assert_eq!(texto_falado("R$ 1"), "1 real");
        assert_eq!(texto_falado("R$ 1,5"), "1 real e 50 centavos");
        assert_eq!(
            texto_falado("custa R$ 10, não mais"),
            "custa 10 reais, não mais"
        );
        assert_eq!(
            texto_falado("R$ 1.250,75 no total"),
            "1250 reais e 75 centavos no total"
        );
        // Nunca lê o R de "R$" como letra.
        assert!(!texto_falado("R$ abc").contains("erre"));
    }

    #[test]
    fn texto_falado_le_fracao_potencia_aproximado_negativo_e_funcao() {
        assert_eq!(texto_falado("1/2 de 16"), "1 sobre 2 de 16");
        assert_eq!(texto_falado("x² + 1"), "xis ao quadrado mais 1");
        assert_eq!(texto_falado("5³"), "5 ao cubo");
        assert_eq!(texto_falado("π ≈ 3,14"), "π é aproximadamente 3,14");
        assert_eq!(texto_falado("-x + 3"), "menos xis mais 3");
        assert_eq!(texto_falado("f(x) = 2x"), "efe de xis, é igual a 2 xis");
        // Letra solta colada a um coeficiente: `2f(x)` não vira "2fx".
        assert_eq!(texto_falado("2f(x)"), "2 efe de xis");
        assert_eq!(texto_falado("3g(x) + 1"), "3 gê de xis, mais 1");
        // Letra de função depois de abertura ou operador (igual ao main, salvo `2·f(x)`, que agora lê a letra: "2·efe de xis").
        assert_eq!(texto_falado("y=f(x)"), "ípsilon é igual a efe de xis");
        assert_eq!(texto_falado("h=f(x)"), "agá é igual a efe de xis");
        assert_eq!(texto_falado("\u{2212}f(x)"), "menos efe de xis");
        assert_eq!(texto_falado("3\u{2212}f(x)"), "3 menos efe de xis");
        assert_eq!(texto_falado("g(f(x))"), "gê de efe de xis,");
        assert_eq!(texto_falado("(f(x))"), "efe de xis,");
        assert_eq!(texto_falado("f(x)+g(x)"), "efe de xis, mais gê de xis");
        assert_eq!(texto_falado("2·f(x)"), "2·efe de xis");
        // `²` não conta como alfanumérico na decisão do sinal.
        assert_eq!(texto_falado("-x²"), "menos xis ao quadrado");
        assert_eq!(texto_falado("x²"), "xis ao quadrado");
        assert_eq!(texto_falado("2x²"), "2 xis ao quadrado");
        assert_eq!(texto_falado("a - x²"), "a menos xis ao quadrado");
        // Barra depois de dígito, antes de letra solta, lê "sobre".
        assert_eq!(texto_falado("1/f(x)"), "1 sobre efe de xis");
        assert_eq!(texto_falado("2/x"), "2 sobre xis");
        // Hífen de palavra e "km/h" não mudam.
        assert_eq!(texto_falado("Contam-se 60 km/h"), "Contam-se 60 km/h");
        assert_eq!(texto_falado("vê-a"), "vê-a");
        // Hífen colado não solta a letra, por causa de ênclises como `vê-a`.
        assert_eq!(texto_falado("a-f(x)"), "a-fx");
        assert_eq!(texto_falado("[x]"), "[xis]");
    }

    #[test]
    fn texto_falado_nao_mexe_em_texto_comum() {
        for t in [
            "Antes de começar, vamos lembrar de metades.",
            "Numa gaiola há galinhas e coelhos. Contam-se 35 cabeças e 94 patas.",
            "A fórmula só vale se as patas forem pares.",
            "E se os números não fecharem?",
            "7,5 e 12,5",
        ] {
            assert_eq!(texto_falado(t), t);
        }
        let aula = minima_aula();
        let mut falas = 0;
        for (.., passo) in aula.passos() {
            if let Passo::Fala(t) = passo {
                assert_eq!(texto_falado(t), *t);
                falas += 1;
            }
        }
        assert!(falas > 3, "a fixture mínima tem falas: {falas}");
    }

    #[test]
    fn trechos_cortam_em_frases_e_no_limite() {
        assert_eq!(
            trechos("Isso mesmo! 35 vezes 2 é igual a 70."),
            ["Isso mesmo!", "35 vezes 2 é igual a 70."]
        );
        assert_eq!(
            trechos(
                "Num jogo de 30 rodadas sem empates, Caio ganha 3 figurinhas em cada rodada que vence e dá 2 figurinhas em cada rodada que perde."
            ),
            [
                "Num jogo de 30 rodadas sem empates,",
                "Caio ganha 3 figurinhas em cada rodada que vence e dá 2 figurinhas em cada rodada que perde."
            ]
        );
        assert_eq!(trechos("1500 anos. Fim."), ["1500 anos.", "Fim."]);
        let longo = vec!["palavra"; 31].join(" ");
        assert!(longo.chars().count() > 200);
        let partes = trechos(&longo);
        assert!(partes.len() >= 3);
        for p in &partes {
            assert!(p.chars().count() <= MAX_CARACTERES_TRECHO, "{p}");
            assert!(!p.is_empty());
        }
        assert_eq!(partes.join(" "), longo);
        for t in ["Olá.", "Um. Dois! Três? Quatro", "", "a, b; c: d"] {
            assert_eq!(trechos(t).join(" "), t);
        }
    }

    #[test]
    fn escolher_voz_prefere_natural_google_e_pt_br() {
        let maria = voz("Microsoft Maria - Portuguese (Brazil)", "pt-BR");
        let google = voz("Google português do Brasil", "pt-BR");
        let francisca = voz(
            "Microsoft Francisca Online (Natural) - Portuguese (Brazil)",
            "pt-BR",
        );
        let joana = voz("Joana", "pt-PT");
        let ingles = voz("Google US English", "en-US");
        let todas = [
            maria.clone(),
            google.clone(),
            francisca.clone(),
            joana.clone(),
            ingles.clone(),
        ];
        assert_eq!(escolher_voz(&todas), Some(2));
        assert_eq!(
            escolher_voz(&[maria.clone(), google, joana.clone(), ingles.clone()]),
            Some(1)
        );
        assert_eq!(escolher_voz(&[maria, joana.clone()]), Some(0));
        assert_eq!(escolher_voz(&[voz("Qualquer", "pt_BR")]), Some(0));
        assert_eq!(escolher_voz(&[joana, ingles]), None);
        assert_eq!(escolher_voz(&[]), None);
        let outra = voz("Antonio Neural", "pt-BR");
        assert_eq!(escolher_voz(&[outra, francisca]), Some(0));
    }

    #[test]
    fn aviso_so_sem_voz_pt_br() {
        assert_eq!(aviso_de_voz(&[]), None);
        assert_eq!(
            aviso_de_voz(&[voz("Google US English", "en-US")]),
            Some(AVISO_SEM_VOZ_PT_BR)
        );
        assert_eq!(
            aviso_de_voz(&[voz("Google US English", "en-US"), voz("Maria", "pt-BR")]),
            None
        );
        assert!(AVISO_SEM_VOZ_PT_BR.chars().count() <= 100);
    }
}
