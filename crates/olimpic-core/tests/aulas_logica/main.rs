//! Testes das aulas do bloco 2 (`aulas-logica`): `verdade-e-mentira` e `tabelas-e-ordens`. Cada aula tem o seu módulo:
//! os **dados** de cada problema viram um modelo em Rust (frases e culpados, tabelas de pessoas e opções, ordens), o
//! gabarito sai de uma enumeração completa (todos os culpados, todas as permutações) e as alternativas erradas são
//! conferidas contra a mesma enumeração. Os auxiliares comuns estão em `tests/comum/aulas.rs`; o que as duas aulas
//! dividem (a resposta de "quem?", o nome com artigo) fica aqui.

#[path = "../comum/mod.rs"]
mod comum;

mod tabelas_e_ordens;
mod verdade_e_mentira;

/// Uma alternativa de texto: o texto, o dado que a conta usa para conferi-la e o erro previsto que ela representa.
pub type Item<T> = (&'static str, T, Option<&'static str>);

/// Uma pessoa dos enunciados: o artigo (`"o"` ou `"a"`) e o nome.
pub type Pessoa = (&'static str, &'static str);

/// O nome com o artigo, como no meio da frase: `a Lia`.
pub fn com_artigo(p: Pessoa) -> String {
    format!("{} {}", p.0, p.1)
}

/// `da` ou `do`, conforme o artigo da pessoa.
pub fn de(p: Pessoa) -> &'static str {
    if p.0 == "a" { "da" } else { "do" }
}

/// Um texto montado em tempo de teste, preso à memória pelo resto do processo: a tabela de casos guarda `&'static str`.
pub fn estatico(texto: String) -> &'static str {
    Box::leak(texto.into_boxed_str())
}

/// Os dados de um enunciado (`a`) seguidos de mais alguns (`b`).
pub fn com(mut a: Vec<&'static str>, b: &[&'static str]) -> Vec<&'static str> {
    a.extend_from_slice(b);
    a
}

/// O nome com o artigo no começo de uma alternativa: `A Lia`.
pub fn alternativa_de(p: Pessoa) -> String {
    let texto = com_artigo(p);
    let mut c = texto.chars();
    let primeira = c.next().expect("artigo").to_uppercase().to_string();
    primeira + c.as_str()
}

/// Uma alternativa de "qual é a resposta?" em lógica: um valor, "nenhum" (o problema não tem solução) ou "não dá para
/// saber" (há soluções com respostas diferentes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resp<R> {
    Valor(R),
    Nenhum,
    NaoSei,
}

/// A alternativa serve se bate com o que a enumeração achou: `respostas` tem **uma resposta por solução** do problema.
/// Só uma alternativa de cada pergunta passa: o valor que todas as soluções dão, "nenhum" se não há solução e "não dá
/// para saber" se as soluções discordam.
pub fn serve_resp<R: PartialEq>(alternativa: &Resp<R>, respostas: &[R]) -> bool {
    match alternativa {
        Resp::Valor(v) => !respostas.is_empty() && respostas.iter().all(|r| r == v),
        Resp::Nenhum => respostas.is_empty(),
        Resp::NaoSei => respostas.iter().any(|r| *r != respostas[0]),
    }
}

#[test]
fn serve_resp_distingue_as_tres_respostas() {
    let unica = [3, 3];
    assert!(serve_resp(&Resp::Valor(3), &unica));
    assert!(!serve_resp(&Resp::Valor(4), &unica));
    assert!(!serve_resp(&Resp::Nenhum, &unica));
    assert!(!serve_resp(&Resp::NaoSei, &unica));
    let varias = [1, 2];
    assert!(serve_resp(&Resp::NaoSei, &varias));
    assert!(!serve_resp(&Resp::Valor(1), &varias));
    let nenhuma: [i32; 0] = [];
    assert!(serve_resp(&Resp::Nenhum, &nenhuma));
    assert!(!serve_resp(&Resp::Valor(1), &nenhuma));
    assert!(!serve_resp(&Resp::NaoSei, &nenhuma));
    assert_eq!(alternativa_de(("a", "Lia")), "A Lia");
    assert_eq!(com_artigo(("o", "Rui")), "o Rui");
    assert_eq!((de(("a", "Lia")), de(("o", "Rui"))), ("da", "do"));
}
