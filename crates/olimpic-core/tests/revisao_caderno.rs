//! A revisão do caderno de erros pela API pública, com o conteúdo real: uma pergunta da aula piloto, uma questão
//! objetiva e uma discursiva do banco embutido. Quem responde é o teste; as regras e os textos vêm do core.

use olimpic_core::alunos::{IdAluno, alunos_padrao};
use olimpic_core::aula::Letra;
use olimpic_core::banco::{Gabarito, Questao};
use olimpic_core::caderno::{
    AcaoDaRevisao, EntradaCaderno, GabaritoDaRevisao, ID_DO_BANCO, NovoErro, Origem,
    SessaoDeRevisao, gabarito_da_pagina,
};
use olimpic_core::catalogo;
use olimpic_core::data::Data;
use olimpic_core::motor::{EntradaAluno, Regencia, Situacao};
use olimpic_core::sala::IdCarteira;
use olimpic_core::sessao::EventoSessao;

const T: f64 = 100.0;

fn dia(d: u8) -> Data {
    Data::civil(2026, 12, d).expect("data válida")
}

/// A regência da aula piloto com a Ana sentada.
fn regencia() -> Regencia {
    let mut r = Regencia::nova(catalogo::aula_em_uso());
    r.reagir(
        &[EventoSessao::AulaIniciada {
            aluno: IdAluno(1),
            carteira: IdCarteira(7),
        }],
        T,
        &alunos_padrao(),
    );
    r
}

/// A sessão de revisão de `hoje`, com o gabarito vindo da piloto e do banco embutido.
fn sessao(r: &Regencia, hoje: Data) -> SessaoDeRevisao {
    let piloto = catalogo::aula_em_uso();
    let banco = catalogo::banco();
    SessaoDeRevisao::nova(r.atendimento().caderno(), hoje, |e: &EntradaCaderno| {
        gabarito_da_pagina(
            e,
            |id| (id == piloto.aula().id).then(catalogo::aula_em_uso),
            &banco,
        )
    })
}

fn questao(id: &str) -> Questao {
    catalogo::banco()
        .iter()
        .flat_map(|l| l.lista().questoes.clone())
        .find(|q| q.id == id)
        .unwrap_or_else(|| panic!("o banco não tem {id}"))
}

/// A página de `q` como o caderno a guarda para uma questão de simulado.
fn pagina_do_banco(q: &Questao) -> NovoErro {
    NovoErro {
        aluno: "Ana".into(),
        aula_id: ID_DO_BANCO.into(),
        aula_titulo: "Simulado de teste".into(),
        aula_topico: q.topico.clone(),
        pergunta_id: q.id.clone(),
        enunciado: q.enunciado.clone(),
        resposta_dada: "em branco".into(),
        resposta_certa: "ver a solução".into(),
        explicacao: q.solucao.join(" "),
        origem: Origem::Simulado,
        ideia: Some(q.ideia.clone()),
        ..Default::default()
    }
}

#[test]
fn revisa_pergunta_da_piloto() {
    let mut r = regencia();
    // A regência anda até a primeira pergunta e erra: a página nasce em 05/12.
    let mut t = T;
    while r.motor().expect("a aula roda").situacao() != Situacao::AguardandoResposta {
        t += 0.25;
        r.avancar(t);
    }
    let id = {
        let m = r.motor().unwrap();
        match m.posicao().passo(m.aula()) {
            Some(olimpic_core::aula::Passo::Pergunta(p)) => p.id.clone(),
            outro => panic!("não é pergunta: {outro:?}"),
        }
    };
    r.responder(EntradaAluno::Texto("7".into()), t, dia(5))
        .expect("resposta errada é tentativa");
    assert!(r.tomar_caderno_mudou());
    assert_eq!(r.atendimento().caderno().entradas()[0].pergunta_id, id);

    // Em 05/12 não vence; em 06/12 entra na fila, e a resposta certa conta.
    assert_eq!(sessao(&r, dia(5)).total(), 0);
    let mut s = sessao(&r, dia(6));
    assert_eq!(s.total(), 1);
    assert!(s.automatica(), "a pergunta da piloto é conferida pelo core");
    let revisada = s
        .responder(EntradaAluno::Texto("70".into()))
        .expect("tentativa");
    assert!(revisada.acertou);
    let rev = r.revisar(&revisada, dia(6));
    s.anotar(rev);
    assert!(r.tomar_caderno_mudou());
    let e = &r.atendimento().caderno().entradas()[0];
    assert_eq!(e.acertos_seguidos, 1);
    assert_eq!(e.proxima_revisao(), Some(dia(12)));
    let linhas = s.visao().linhas;
    assert_eq!(linhas[0], "Correto!");
    assert_eq!(
        linhas.last().map(String::as_str),
        Some("Revisão do caderno de erros: 1 de 3 acertos seguidos.")
    );
    assert!(s.proxima());
    assert_eq!(s.visao().linhas, ["Revisão concluída: 1 de 1 certas."]);
}

#[test]
fn revisa_questao_objetiva_do_banco() {
    let q = questao("obmep-f1-1-q01");
    let Gabarito::Objetiva(mc) = &q.gabarito else {
        panic!("obmep-f1-1-q01 é objetiva")
    };
    assert_eq!(mc.correta, Letra::C, "sanidade do gabarito real");
    let mut r = regencia();
    assert_eq!(r.registrar_no_caderno(vec![pagina_do_banco(&q)], dia(5)), 1);
    r.tomar_caderno_mudou();

    let mut s = sessao(&r, dia(6));
    assert_eq!(s.total(), 1);
    let visao = s.visao();
    assert_eq!(visao.alternativas.len(), 5);
    assert_eq!(visao.progresso.as_deref(), Some("Questão 1 de 1"));
    // A letra A é uma alternativa errada da questão: o caderno zera e reagenda para amanhã.
    let revisada = s
        .responder(EntradaAluno::Letra(Letra::A))
        .expect("tentativa");
    assert!(!revisada.acertou);
    let rev = r.revisar(&revisada, dia(6));
    s.anotar(rev);
    let e = &r.atendimento().caderno().entradas()[0];
    assert_eq!(e.acertos_seguidos, 0);
    assert_eq!(e.proxima_revisao(), Some(dia(7)));
    let linhas = s.visao().linhas;
    assert_eq!(linhas[0], "Não foi desta vez.");
    assert!(
        linhas
            .iter()
            .any(|l| l.starts_with("A resposta certa é C)")),
        "{linhas:?}"
    );
    assert_eq!(
        linhas.last().map(String::as_str),
        Some("Revisão do caderno de erros: a contagem voltou a 0; nova revisão em +1 dia.")
    );
}

#[test]
fn discursiva_do_banco_e_autoavaliacao() {
    let q = questao("obmep-f2-1-q1");
    assert!(matches!(q.gabarito, Gabarito::Discursiva(_)));
    let mut r = regencia();
    r.registrar_no_caderno(vec![pagina_do_banco(&q)], dia(5));
    let mut s = sessao(&r, dia(6));
    assert_eq!(s.total(), 1);
    assert!(!s.automatica());
    let v = s.visao();
    assert!(
        v.instrucao
            .is_some_and(|i| i.starts_with("Resolva no papel"))
    );
    assert_eq!(v.botoes, [(AcaoDaRevisao::VerSolucao, "Ver a solução")]);
    assert!(v.alternativas.is_empty() && v.numerica.is_none());
    assert_eq!(
        s.responder(EntradaAluno::Letra(Letra::A)),
        Err(olimpic_core::motor::ErroResposta::Descartada)
    );
    assert!(s.ver_solucao());
    let revisada = s.marcar(true).expect("depois de ver a solução");
    let rev = r.revisar(&revisada, dia(6));
    assert_eq!(rev.map(|x| x.acertos_seguidos), Some(1));
    // O gabarito conferível não existe para ela.
    let banco = catalogo::banco();
    let e = r.atendimento().caderno().entradas()[0].clone();
    assert_eq!(
        gabarito_da_pagina(&e, |_| None, &banco),
        None::<GabaritoDaRevisao>
    );
}
