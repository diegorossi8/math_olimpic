//! O painel de prontidão no mapa curricular real. Os literais de sanidade são os números da amostra de 2026-12-08:
//! atualizar se o mapa mudar.

use olimpic_core::caderno::{CadernoErros, NovoErro};
use olimpic_core::catalogo::{mapa_curricular, titulos_das_aulas};
use olimpic_core::curriculo::pesos::{Peso, formatar_decimos};
use olimpic_core::data::Data;
use olimpic_core::historico::HistoricoDeProvas;
use olimpic_core::identidade::PROVAS_ALVO;
use olimpic_core::motor::atendimento::Dominio;
use olimpic_core::prontidao::{ProximoPasso, prontidao, visao};
use olimpic_core::trilha::{AulaConcluida, Trilha};

fn hoje() -> Data {
    Data::civil(2026, 12, 8).expect("data válida")
}

fn trilha_com(aulas: &[&str]) -> Trilha {
    let mut t = Trilha::default();
    for aula in aulas {
        t.registrar(
            &AulaConcluida {
                aluno: "Ana".into(),
                aluno_id: None,
                aula_id: (*aula).into(),
                acertos: 3,
                total: 3,
                dominio: Dominio::Alcancado,
                nova_tentativa: true,
            },
            hoje(),
        );
    }
    t
}

#[test]
fn real_sem_progresso() {
    let mapa = mapa_curricular();
    let p = prontidao(
        &mapa,
        &Trilha::default(),
        &HistoricoDeProvas::default(),
        &CadernoErros::default(),
        hoje(),
    );
    assert_eq!(p.len(), 4);
    for (c, alvo) in p.iter().zip(PROVAS_ALVO.iter()) {
        assert_eq!(c.prova, alvo);
        assert_eq!(c.cobertura.questoes, 0);
        assert_eq!(c.cobertura.total, mapa.total_da_prova(alvo.nome));
        assert_eq!(formatar_decimos(c.cobertura.decimos()), "0,0%");
        assert_eq!(c.reforcar.len(), 3);
    }
    let v = visao(&p, &mapa, &titulos_das_aulas());
    assert_eq!(v.cartoes.len(), 4);
    let obmep = &v.cartoes[0].linhas;
    assert!(
        obmep
            .iter()
            .any(|l| l.starts_with("Pesam mais e ainda faltam: Lógica e dedução (13,8%)")),
        "{obmep:?}"
    );
    assert_eq!(
        obmep.last().unwrap(),
        "Próximo passo: estude Lógica e dedução (13,8% das questões desta prova) na aula \
         “Verdade e mentira: supor um caso e testar”."
    );
}

#[test]
fn real_com_operacoes_dominado() {
    let mapa = mapa_curricular();
    let trilha = trilha_com(&["calculo-esperto", "estimativa-e-limites"]);
    let p = prontidao(
        &mapa,
        &trilha,
        &HistoricoDeProvas::default(),
        &CadernoErros::default(),
        hoje(),
    );
    // Números da amostra de 2026-12-08: atualizar se o mapa mudar.
    let esperado = [
        ("3,8%", 5, 130),
        ("2,5%", 3, 120),
        ("2,2%", 1, 45),
        ("0,0%", 0, 35),
    ];
    let v = visao(&p, &mapa, &titulos_das_aulas());
    for ((c, cartao), (pct, q, t)) in p.iter().zip(&v.cartoes).zip(esperado) {
        // O mesmo número, vindo direto do mapa.
        let do_mapa = mapa.peso("operacoes-e-calculo-esperto", c.prova.nome);
        assert_eq!(c.cobertura, do_mapa);
        assert_eq!(
            c.cobertura,
            Peso {
                questoes: q,
                total: t
            }
        );
        assert_eq!(
            cartao.linhas[0],
            format!(
                "Domínio: os tópicos dominados cobrem {pct} das questões da amostra ({q} de {t})."
            )
        );
    }
}

#[test]
fn revisao_vencida_vem_primeiro() {
    let mapa = mapa_curricular();
    let mut caderno = CadernoErros::default();
    let ontem = Data::civil(2026, 12, 7).expect("data válida");
    caderno.registrar_erro(
        NovoErro {
            aluno: "Ana".into(),
            aluno_id: None,
            aula_id: "calculo-esperto".into(),
            pergunta_id: "p1".into(),
            ..NovoErro::default()
        },
        ontem,
    );
    let p = prontidao(
        &mapa,
        &Trilha::default(),
        &HistoricoDeProvas::default(),
        &caderno,
        hoje(),
    );
    assert!(
        p.iter()
            .all(|c| c.proximo_passo == ProximoPasso::RevisarCaderno { vencidas: 1 })
    );
    let v = visao(&p, &mapa, &titulos_das_aulas());
    for cartao in &v.cartoes {
        assert_eq!(
            cartao.linhas.last().unwrap(),
            "Próximo passo: revise a questão do caderno de erros marcada para hoje."
        );
    }
}
