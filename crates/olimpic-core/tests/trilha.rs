//! A trilha no mapa curricular real (`curriculo/mapa-curricular.json`): quais aulas abrem, qual é a próxima e a visão.
//! Os literais de sanidade são os números do mapa de 2026-12-08: atualizar se o mapa mudar.

use olimpic_core::catalogo::{mapa_curricular, titulos_das_aulas};
use olimpic_core::curriculo::MapaValido;
use olimpic_core::data::Data;
use olimpic_core::motor::atendimento::Dominio;
use olimpic_core::trilha::{AulaConcluida, ProgressoDaTrilha, SituacaoDaAula, Trilha, visao};

fn hoje() -> Data {
    Data::civil(2026, 12, 8).expect("data válida")
}

fn dominar(p: &mut ProgressoDaTrilha, aula: &str) {
    p.registrar(
        &AulaConcluida {
            aluno: "Ana".into(),
            aluno_id: None,
            aula_id: aula.into(),
            acertos: 3,
            total: 3,
            dominio: Dominio::Alcancado,
            nova_tentativa: true,
        },
        hoje(),
    );
}

/// As aulas que o aluno pode escolher (dominadas ou liberadas), na ordem do curso.
fn escolhiveis<'m>(p: &ProgressoDaTrilha, mapa: &'m MapaValido) -> Vec<&'m str> {
    mapa.aulas_em_ordem()
        .into_iter()
        .map(|(_, a)| a)
        .filter(|a| p.situacao(mapa, a).is_some_and(|s| s.escolhivel()))
        .collect()
}

#[test]
fn mapa_real_no_comeco_libera_4_aulas() {
    let mapa = mapa_curricular();
    let p = ProgressoDaTrilha::default();
    assert_eq!(
        escolhiveis(&p, &mapa),
        [
            "calculo-esperto",
            "verdade-e-mentira",
            "listagem-organizada",
            "angulos-numa-volta"
        ]
    );
    assert_eq!(p.proxima_aula(&mapa), Some("calculo-esperto"));
}

#[test]
fn aula_seguinte_do_topico_espera_a_anterior() {
    let mapa = mapa_curricular();
    let mut p = ProgressoDaTrilha::default();
    assert_eq!(
        p.situacao(&mapa, "estimativa-e-limites"),
        Some(SituacaoDaAula::BloqueadaPelaAnterior {
            anterior: "calculo-esperto".into()
        })
    );
    dominar(&mut p, "calculo-esperto");
    assert_eq!(escolhiveis(&p, &mapa).len(), 5);
    assert_eq!(
        p.situacao(&mapa, "estimativa-e-limites"),
        Some(SituacaoDaAula::Liberada {
            tentativas: 0,
            melhor: None
        })
    );
    assert_eq!(
        p.situacao(&mapa, "soma-dos-algarismos"),
        Some(SituacaoDaAula::BloqueadaPorTopico {
            falta: vec!["operacoes-e-calculo-esperto".into()]
        })
    );
    assert_eq!(p.proxima_aula(&mapa), Some("estimativa-e-limites"));
}

#[test]
fn primeiro_topico_dominado_libera_14_aulas() {
    let mapa = mapa_curricular();
    let mut p = ProgressoDaTrilha::default();
    for aula in ["calculo-esperto", "estimativa-e-limites"] {
        dominar(&mut p, aula);
    }
    assert_eq!(p.topicos_dominados(&mapa).len(), 1);
    // Números do mapa de 2026-12-08: atualizar se o mapa mudar.
    assert_eq!(escolhiveis(&p, &mapa).len(), 14);
    assert_eq!(p.proxima_aula(&mapa), Some("soma-dos-algarismos"));
}

#[test]
fn proxima_aula_sempre_liberada_no_mapa_real() {
    let mapa = mapa_curricular();
    let mut p = ProgressoDaTrilha::default();
    let total = mapa.aulas_em_ordem().len();
    for passo in 0..total {
        let proxima = p
            .proxima_aula(&mapa)
            .unwrap_or_else(|| panic!("passo {passo}: ainda há aulas a dominar"));
        assert!(
            matches!(
                p.situacao(&mapa, proxima),
                Some(SituacaoDaAula::Liberada { .. })
            ),
            "a próxima aula `{proxima}` não está liberada: {:?}",
            p.situacao(&mapa, proxima)
        );
        dominar(&mut p, proxima);
    }
    assert_eq!(p.proxima_aula(&mapa), None);
    assert_eq!(p.topicos_dominados(&mapa).len(), mapa.mapa().topicos.len());
}

#[test]
fn visao_real_no_comeco() {
    let mapa = mapa_curricular();
    let v = visao(&Trilha::default(), &mapa, &titulos_das_aulas());
    assert_eq!(
        v.resumo,
        "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50"
    );
    assert_eq!(
        v.proxima,
        "Próxima aula: Cálculo esperto: agrupar, distribuir e compensar"
    );
    assert_eq!(v.blocos.len(), 15);
    let escolhiveis = v
        .blocos
        .iter()
        .flat_map(|b| &b.topicos)
        .flat_map(|t| &t.aulas)
        .filter(|a| a.escolhivel)
        .count();
    assert_eq!(escolhiveis, 4);
}
