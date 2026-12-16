//! Integração da interação do aluno: a regência inteira (motor, atendimento e caderno), com a fixture mínima e um
//! relógio simulado. Quem responde é o teste; todo texto e toda regra vêm do core.

use std::sync::Arc;

use olimpic_core::alunos::{IdAluno, alunos_padrao};
use olimpic_core::aula::{AulaValida, Letra, Passo, carregar};
use olimpic_core::data::Data;
use olimpic_core::motor::{Comando, Dominio, EntradaAluno, Regencia, Situacao};
use olimpic_core::sala::IdCarteira;
use olimpic_core::sessao::EventoSessao;

mod comum;

const T: f64 = 100.0;

fn aula() -> Arc<AulaValida> {
    Arc::new(carregar(&comum::minima_texto()).expect("a mínima é válida"))
}

fn hoje() -> Data {
    Data::civil(2026, 12, 5).unwrap()
}

fn iniciada() -> EventoSessao {
    EventoSessao::AulaIniciada {
        aluno: IdAluno(1),
        carteira: IdCarteira(7),
    }
}

fn encerrada() -> EventoSessao {
    EventoSessao::AulaEncerrada {
        aluno: IdAluno(1),
        carteira: IdCarteira(7),
    }
}

/// O id da pergunta em que o motor está parado.
fn pergunta_atual(r: &Regencia) -> String {
    let motor = r.motor().expect("a aula roda");
    match motor.posicao().passo(motor.aula()) {
        Some(Passo::Pergunta(p)) => p.id.clone(),
        outro => panic!("não é pergunta: {outro:?}"),
    }
}

fn texto(t: &str) -> EntradaAluno {
    EntradaAluno::Texto(t.into())
}

/// Percorre a aula toda, de 0,25 em 0,25 s, e responde cada pergunta com as respostas de `como` (id → respostas, na
/// ordem das tentativas). Pergunta sem resposta na tabela é pulada.
fn percorrer(r: &mut Regencia, mut t: f64, como: &[(&str, &[EntradaAluno])]) -> f64 {
    for _ in 0..100_000 {
        let motor = r.motor().expect("a aula roda");
        match motor.situacao() {
            Situacao::Concluida => return t,
            Situacao::AguardandoResposta => {
                let id = pergunta_atual(r);
                match como.iter().find(|(i, _)| *i == id) {
                    Some((_, respostas)) => {
                        for resposta in respostas.iter() {
                            r.responder(resposta.clone(), t, hoje())
                                .unwrap_or_else(|e| panic!("{id}: {resposta:?}: {e:?}"));
                        }
                        assert!(r.atendimento().encerrada(), "{id} não encerrou");
                        r.seguir_aula(t);
                    }
                    None => r.executar(Comando::PularPergunta, t),
                }
            }
            _ => {
                t += 0.25;
                r.avancar(t);
            }
        }
    }
    panic!("a aula não terminou");
}

fn em_aula() -> Regencia {
    let mut r = Regencia::nova(aula());
    r.reagir(&[iniciada()], T, &alunos_padrao());
    r
}

#[test]
fn aula_inteira_respondida() {
    let mut r = em_aula();
    let certas: [(&str, &[EntradaAluno]); 12] = [
        ("r1", &[EntradaAluno::Texto("8".into())]),
        // Erra e acerta na 2ª tentativa: o erro vai para o caderno mesmo assim.
        (
            "a1",
            &[
                EntradaAluno::Texto("10".into()),
                EntradaAluno::Texto("12".into()),
            ],
        ),
        ("v1", &[EntradaAluno::Texto("8".into())]),
        ("v2", &[EntradaAluno::Letra(Letra::E)]),
        ("v3", &[EntradaAluno::Texto("6".into())]),
        ("v4", &[EntradaAluno::Letra(Letra::A)]),
        ("s1", &[EntradaAluno::Texto("18".into())]),
        // Item de saída errado: vale a 1ª tentativa.
        ("s2", &[EntradaAluno::Texto("8".into())]),
        ("s3", &[EntradaAluno::Letra(Letra::A)]),
        ("p1", &[EntradaAluno::Texto("12".into())]),
        ("p2", &[EntradaAluno::Texto("8".into())]),
        ("p3", &[EntradaAluno::Texto("16".into())]),
    ];
    percorrer(&mut r, T, &certas);
    assert_eq!(r.motor().unwrap().situacao(), Situacao::Concluida);
    let resumo = r.resumo().expect("aula concluída");
    assert_eq!(resumo.dominio, Dominio::Alcancado);
    assert_eq!(
        resumo.linhas,
        [
            "Itens de saída: 2 de 3 certos — domínio alcançado.",
            "Verificação: 1 de 1",
            "Problema-âncora: 1 de 1",
            "Variação: 4 de 4",
            "Item de saída: 2 de 3",
            "Prática: 3 de 3",
        ]
    );
    let caderno = r.atendimento().caderno();
    let ids: Vec<&str> = caderno
        .entradas()
        .iter()
        .map(|e| e.pergunta_id.as_str())
        .collect();
    assert_eq!(ids, ["a1", "s2"]);
    assert!(caderno.entradas().iter().all(|e| e.aluno == "Ana"));
    assert_eq!(caderno.quantidade_ativas(), 2);
    assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (2)");
    // A legenda da aula concluída volta a ser a do motor (o feedback já foi embora).
    assert_eq!(r.legenda().as_deref(), Some("Fim da aula. Bom trabalho!"));
}

#[test]
fn avancar_etapa_deixa_saida_incompleta() {
    let mut r = em_aula();
    r.avancar(T + 3.0);
    // Pula direto para a prática individual e responde só o s1.
    for _ in 0..5 {
        r.executar(Comando::AvancarEtapa, T + 3.0);
    }
    assert_eq!(pergunta_atual(&r), "s1");
    r.responder(texto("18"), T + 3.0, hoje()).unwrap();
    // `Avançar etapa` sai do s1 respondido, e depois da aula (os outros itens de saída ficam sem desfecho).
    r.executar(Comando::AvancarEtapa, T + 3.0);
    assert_eq!(r.motor().unwrap().situacao(), Situacao::Concluida);
    let resumo = r.resumo().expect("aula concluída");
    assert_eq!(resumo.dominio, Dominio::Incompleto);
    assert_eq!(
        resumo.linhas[0],
        "Itens de saída incompletos: 1 de 3 respondidos."
    );
    assert_eq!(resumo.linhas[4], "Item de saída: 1 de 3");
    assert_eq!(r.atendimento().caderno().entradas().len(), 0);
}

#[test]
fn caderno_sobrevive_a_nova_aula() {
    let mut r = em_aula();
    r.avancar(T + 6.5);
    assert_eq!(pergunta_atual(&r), "r1");
    r.responder(texto("7"), T + 6.5, hoje()).unwrap();
    r.responder(texto("9"), T + 6.5, hoje()).unwrap();
    assert_eq!(r.atendimento().caderno().entradas().len(), 1);
    assert_eq!(r.atendimento().registro().unwrap().resultados.len(), 1);
    // Encerrar e começar de novo: o caderno fica e o registro zera.
    r.reagir(&[encerrada()], T + 7.0, &alunos_padrao());
    assert!(r.motor().is_none());
    assert!(r.atendimento().registro().is_none());
    assert_eq!(r.atendimento().caderno().entradas().len(), 1);
    r.reagir(&[iniciada()], T + 8.0, &alunos_padrao());
    assert!(r.atendimento().registro().unwrap().resultados.is_empty());
    assert_eq!(r.atendimento().caderno().entradas().len(), 1);
    assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (1)");
    // Uma regência criada com esse caderno (o app ao reabrir) o enxerga igual.
    let guardado = r.atendimento().caderno().para_json();
    let olimpic_core::caderno::Leitura::Lido(lido) =
        olimpic_core::caderno::ler_guardado(Some(&guardado))
    else {
        panic!("o caderno guardado deveria ser lido");
    };
    let outra = Regencia::com_caderno(aula(), lido);
    assert_eq!(
        outra.botao_caderno(IdAluno(1)).rotulo,
        "Caderno de erros (1)"
    );
}
