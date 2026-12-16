//! A aplicação e a correção da prova discursiva pela API pública: a regra das cinco maiores da OPM, a soma da OBM, a
//! OBMEP 2ª fase com resposta final automática, a recusa de simulado objetivo e a abertura de todo simulado
//! discursivo (os montados aqui e os do banco embutido).

mod comum;

use comum::banco_minima_valor;
use comum::fixtures::{discursiva, lista, objetiva};
use olimpic_core::banco::{ListaValida, TipoQuestao, carregar};
use olimpic_core::catalogo::banco;
use olimpic_core::discursiva::{
    ErroDaProva, ErroDiscursiva, EtapaDiscursiva, Marca, ProvaDiscursiva, ResultadoDiscursivo,
};
use olimpic_core::prova::Modo;
use olimpic_core::prova::nota::{leva_bonus, maxima, texto_da_nota};
use serde_json::{Value, json};

/// Um simulado de `estilo` com uma questão discursiva de um só critério (`a-j`) para cada valor de `valores`.
fn simulado(estilo: &str, prova: &str, nivel: &str, valores: &[u32]) -> ListaValida {
    let questoes = valores
        .iter()
        .enumerate()
        .map(|(i, &v)| discursiva(&format!("sim-q{:02}", i + 1), estilo, prova, nivel, v))
        .collect();
    carregar(&lista(Some(estilo), questoes)).unwrap_or_else(|e| panic!("simulado {estilo}: {e:?}"))
}

/// Entrega em branco e, para cada questão, abre a solução e marca `a-j` com a marca de `marcas` (na ordem).
fn corrigir(lista: &ListaValida, marcas: &[Marca]) -> ResultadoDiscursivo {
    let mut prova = ProvaDiscursiva::simulado(lista).expect("abre");
    prova.entregar().expect("entrega");
    for (q, &m) in marcas.iter().enumerate() {
        prova.ver_solucao(q).unwrap();
        prova.marcar(q, "a-j", m).unwrap();
    }
    prova.concluir().expect("conclui")
}

fn erro(questao: &str, erro: &str) -> ErroDaProva {
    ErroDaProva {
        questao: questao.into(),
        erro: erro.into(),
    }
}

#[test]
fn opm_soma_as_cinco_maiores() {
    let l = simulado("opm", "OPM", "Categoria do 6º ano", &[2, 2, 3, 3, 4, 4, 6]);
    let r = corrigir(&l, &[Marca::Cumprido; 7]);
    // As cinco maiores: 6 + 4 + 4 + 3 + 3.
    assert_eq!(texto_da_nota(&r.nota), "20");
    assert_eq!(texto_da_nota(&r.nota_maxima), "20");
    assert!(r.erros().is_empty());

    let mut marcas = [Marca::Cumprido; 7];
    marcas[6] = Marca::NaoCumprido;
    let r = corrigir(&l, &marcas);
    // Sem a de 6: 4 + 4 + 3 + 3 + 2.
    assert_eq!(texto_da_nota(&r.nota), "16");
    assert_eq!(texto_da_nota(&r.nota_maxima), "20");
    assert_eq!(r.erros(), [erro("sim-q07", "e-x")]);
}

#[test]
fn obm_cinco_problemas_de_50() {
    let l = simulado("obm", "OBM", "Nível 1", &[50; 5]);
    let marcas = [
        Marca::Cumprido,
        Marca::NaoCumprido,
        Marca::Cumprido,
        Marca::NaoCumprido,
        Marca::Cumprido,
    ];
    let r = corrigir(&l, &marcas);
    assert_eq!(texto_da_nota(&r.nota), "150");
    assert_eq!(texto_da_nota(&r.nota_maxima), "250");
    assert_eq!(r.erros(), [erro("sim-q02", "e-x"), erro("sim-q04", "e-x")]);
}

/// Seis cópias da 2ª questão da mínima do banco (item `a` com resposta 12; `a-resposta` 4, `a-conta` 6, `b-prova` 10).
fn simulado_obmep_f2() -> ListaValida {
    let molde = banco_minima_valor()["questoes"][1].clone();
    let questoes: Vec<Value> = (1..=6)
        .map(|i| {
            let mut q = molde.clone();
            q["id"] = json!(format!("sim-q{i:02}"));
            q
        })
        .collect();
    carregar(&lista(Some("obmep-f2"), questoes)).expect("simulado da OBMEP 2ª fase válido")
}

/// Responde `respostas[q]` ao item `a`, entrega, e cumpre toda justificativa de toda questão.
fn cumprir_tudo(respostas: &[&str]) -> ResultadoDiscursivo {
    let mut prova = ProvaDiscursiva::simulado(&simulado_obmep_f2()).expect("abre");
    for (q, r) in respostas.iter().enumerate() {
        prova.responder(q, "a", r).unwrap();
    }
    prova.entregar().unwrap();
    for q in 0..6 {
        prova.ver_solucao(q).unwrap();
        for c in ["a-conta", "b-prova"] {
            prova.marcar(q, c, Marca::Cumprido).unwrap();
        }
    }
    assert_eq!(prova.pendentes(), 0);
    prova.concluir().unwrap()
}

#[test]
fn obmep_f2_com_resposta_automatica() {
    let r = cumprir_tudo(&["12"; 6]);
    assert_eq!(texto_da_nota(&r.nota), "120");
    assert_eq!(texto_da_nota(&r.nota_maxima), "120");
    assert_eq!(r.pendentes, 0);

    let mut respostas = ["12"; 6];
    respostas[0] = "13";
    let r = cumprir_tudo(&respostas);
    // A 1ª perde os 4 pontos do `a-resposta`; a mínima não liga o 13 a nenhum erro previsto.
    assert_eq!(r.questoes[0].pontos, 16);
    assert_eq!(texto_da_nota(&r.nota), "116");
    assert!(r.erros().is_empty());
}

#[test]
fn objetiva_nao_abre_como_discursiva() {
    let questoes = (1..=20)
        .map(|i| objetiva(&format!("sim-q{i:02}")))
        .collect();
    let l = carregar(&lista(Some("obmep-f1"), questoes)).expect("simulado da OBMEP 1ª fase válido");
    assert_eq!(
        ProvaDiscursiva::simulado(&l).unwrap_err(),
        ErroDiscursiva::NaoDiscursiva {
            questao: "sim-q01".into()
        }
    );
}

#[test]
fn todo_simulado_discursivo_embutido_abre() {
    // Os montados aqui valem mesmo com o banco embutido sem simulado discursivo; os do banco entram no laço assim que
    // existirem (o `obmep-f2-1`).
    let mut listas: Vec<ListaValida> = banco().iter().cloned().collect();
    listas.extend([
        simulado("obm", "OBM", "Nível 1", &[50; 5]),
        simulado("opm", "OPM", "Categoria do 6º ano", &[2, 2, 3, 3, 4, 4, 6]),
        simulado_obmep_f2(),
    ]);
    let mut abertos = 0;
    for l in &listas {
        let Some(estilo) = l.lista().simulado else {
            continue;
        };
        let formato = estilo.formato();
        if formato.tipo != TipoQuestao::Discursiva {
            continue;
        }
        let id = &l.lista().id;
        let mut prova = ProvaDiscursiva::simulado(l).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(prova.questoes().len(), formato.questoes, "{id}");
        assert_eq!(prova.etapa(), EtapaDiscursiva::Resolvendo);
        prova.entregar().expect("entrega em branco");
        let r = prova.concluir().expect("conclui");
        assert_eq!(texto_da_nota(&r.nota), "0", "{id}");
        let valores: Vec<u32> = l.lista().questoes.iter().map(|q| q.valor).collect();
        assert_eq!(
            r.nota_maxima,
            maxima(formato.nota, &valores, leva_bonus(Modo::Simulado)),
            "{id}"
        );
        assert!(r.erros().is_empty(), "{id}: em branco não revela erro");
        abertos += 1;
    }
    assert!(abertos >= 3, "os simulados montados aqui precisam abrir");
}
