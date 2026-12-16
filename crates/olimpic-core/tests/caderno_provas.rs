//! Os erros das provas no caderno de erros pela API pública: uma questão discursiva com dois diagnósticos numa página
//! só, todos os simulados do banco embutido mandando as questões erradas, e o id `banco` livre de aulas.

mod comum;

use std::path::Path;

use comum::banco_minima_valor;
use comum::fixtures::lista;
use olimpic_core::aula::{Letra, aulas_da_pasta};
use olimpic_core::banco::{Gabarito, ListaValida, TipoCriterio, TipoQuestao, carregar};
use olimpic_core::caderno::{
    CadernoErros, ID_DO_BANCO, Origem, ProvaFeita, erros_da_prova_discursiva,
    erros_da_prova_objetiva, visao,
};
use olimpic_core::catalogo::{self, PASTA_AULAS};
use olimpic_core::data::Data;
use olimpic_core::discursiva::{Marca, ProvaDiscursiva};
use olimpic_core::prova::Prova;
use serde_json::{Value, json};

fn hoje() -> Data {
    Data::civil(2026, 12, 8).expect("data válida")
}

fn feita(titulo: &str) -> ProvaFeita<'_> {
    ProvaFeita {
        aluno: "Aluno",
        aluno_id: None,
        origem: Origem::Simulado,
        titulo,
        lista: None,
        topico: None,
    }
}

/// Seis cópias da 2ª questão da mínima do banco (ids trocados) como simulado `obmep-f2`, com um 2º erro previsto
/// `e-y` (estratégia) revelado pelo critério `b-prova`. Na mínima crua o "36" não é valor de erro previsto: o
/// `a-resposta` errado não revela erro.
fn simulado_com_dois_erros() -> ListaValida {
    let mut molde = banco_minima_valor()["questoes"][1].clone();
    molde["erros_previstos"]
        .as_array_mut()
        .expect("erros previstos")
        .push(json!({
            "id": "e-y", "tipo": "estrategia", "descricao": "Não prova a afirmação.",
            "origem": "Confia no exemplo.", "reacao": "Pense em qualquer número par."
        }));
    molde["gabarito"]["discursiva"]["itens"][1]["criterios"][0]["erro"] = json!("e-y");
    let questoes: Vec<Value> = (1..=6)
        .map(|i| {
            let mut q = molde.clone();
            q["id"] = json!(format!("sim-q{i:02}"));
            q
        })
        .collect();
    carregar(&lista(Some("obmep-f2"), questoes)).expect("simulado válido")
}

#[test]
fn dois_diagnosticos_na_mesma_pagina() {
    use Marca::{Cumprido as Sim, NaoCumprido as Nao};
    let l = simulado_com_dois_erros();
    let mut prova = ProvaDiscursiva::simulado(&l).expect("abre");
    for (q, r) in ["36", "12", "", "12", "7", "12"].iter().enumerate() {
        if !r.is_empty() {
            prova.responder(q, "a", r).unwrap();
        }
    }
    prova.entregar().unwrap();
    // A q3 (índice 2) fica em branco e sem nada marcado.
    for q in [0, 1, 3, 4, 5] {
        prova.ver_solucao(q).unwrap();
    }
    for (q, c, m) in [
        (0, "a-conta", Nao),
        (0, "b-prova", Nao),
        (1, "a-conta", Sim),
        (1, "b-prova", Sim),
        (3, "a-conta", Sim),
        (3, "b-prova", Nao),
        (4, "a-conta", Sim),
        (4, "b-prova", Sim),
        (5, "a-conta", Sim),
        (5, "b-prova", Sim),
    ] {
        prova.marcar(q, c, m).unwrap();
    }
    let r = prova.concluir().unwrap();

    let mapa = catalogo::mapa_curricular();
    let paginas = erros_da_prova_discursiva(&r, prova.questoes(), &feita("Simulado"), &mapa);
    let ids: Vec<&str> = paginas.iter().map(|p| p.pergunta_id.as_str()).collect();
    assert_eq!(ids, ["sim-q01", "sim-q04", "sim-q05"]);
    let erro_id = |i: usize| paginas[i].erro.as_ref().map(|e| e.id.as_str());
    assert_eq!(erro_id(0), Some("e-x"));
    let outros: Vec<&str> = paginas[0]
        .outros_erros
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(outros, ["e-y"]);
    assert_eq!(erro_id(1), Some("e-y"));
    assert!(paginas[1].outros_erros.is_empty());
    assert_eq!(erro_id(2), None, "o 7 não revela erro previsto");
    assert_eq!(paginas[2].resposta_dada, "a) 7");

    let mut caderno = CadernoErros::default();
    for p in paginas {
        assert!(caderno.registrar_erro(p, hoje()));
    }
    assert_eq!(
        visao(&caderno, hoje(), "Aluno").por_tipo,
        ["Conceito: 1", "Estratégia: 1", "Não previsto: 1"]
    );
}

#[test]
fn todo_simulado_embutido_manda_as_erradas() {
    let mapa = catalogo::mapa_curricular();
    let mut chaves: Vec<String> = Vec::new();
    let mut conferidos = 0;
    for l in catalogo::banco().iter() {
        let Some(estilo) = l.lista().simulado else {
            continue;
        };
        let id = &l.lista().id;
        let titulo = l.lista().titulo.as_str();
        let paginas = if estilo.formato().tipo == TipoQuestao::Objetiva {
            let mut p = Prova::simulado(l, 0.0).unwrap_or_else(|e| panic!("{id}: {e}"));
            let mut marcadas = Vec::new();
            for (i, q) in l.lista().questoes.iter().enumerate() {
                let Gabarito::Objetiva(m) = &q.gabarito else {
                    panic!("{id}: {} não é objetiva", q.id);
                };
                let errada = Letra::TODAS
                    .into_iter()
                    .find(|x| *x != m.correta && x.indice() < m.alternativas.len())
                    .expect("uma errada");
                p.responder(i, errada, 1.0).unwrap();
                marcadas.push(errada);
            }
            let r = p.entregar(2.0).unwrap();
            let paginas = erros_da_prova_objetiva(&r, p.questoes(), &feita(titulo), &mapa);
            assert_eq!(paginas.len(), l.lista().questoes.len(), "{id}");
            for ((pagina, q), letra) in paginas.iter().zip(&l.lista().questoes).zip(marcadas) {
                let Gabarito::Objetiva(m) = &q.gabarito else {
                    unreachable!();
                };
                assert_eq!(pagina.pergunta_id, q.id, "{id}");
                assert_eq!(
                    pagina.erro.as_ref().map(|e| e.id.as_str()),
                    m.erro_de(letra),
                    "{id}: {}",
                    q.id
                );
                assert!(pagina.outros_erros.is_empty());
            }
            paginas
        } else {
            let mut p = ProvaDiscursiva::simulado(l).unwrap_or_else(|e| panic!("{id}: {e}"));
            p.entregar().unwrap();
            for (i, q) in l.lista().questoes.iter().enumerate() {
                p.ver_solucao(i).unwrap();
                for item in &q.discursiva().expect("discursiva").itens {
                    for c in item
                        .criterios
                        .iter()
                        .filter(|c| c.tipo == TipoCriterio::Justificativa)
                    {
                        p.marcar(i, &c.id, Marca::NaoCumprido).unwrap();
                    }
                }
            }
            let r = p.concluir().unwrap();
            let revelados = r.erros();
            let paginas = erros_da_prova_discursiva(&r, p.questoes(), &feita(titulo), &mapa);
            assert_eq!(paginas.len(), l.lista().questoes.len(), "{id}");
            for (pagina, q) in paginas.iter().zip(&l.lista().questoes) {
                let esperados: Vec<&str> = revelados
                    .iter()
                    .filter(|e| e.questao == q.id)
                    .map(|e| e.erro.as_str())
                    .collect();
                let obtidos: Vec<&str> = pagina
                    .erro
                    .iter()
                    .chain(&pagina.outros_erros)
                    .map(|e| e.id.as_str())
                    .collect();
                assert_eq!(obtidos, esperados, "{id}: {}", q.id);
            }
            paginas
        };
        for p in paginas {
            assert_eq!(p.aula_id, ID_DO_BANCO);
            chaves.push(format!("{}/{}", p.aula_id, p.pergunta_id));
        }
        conferidos += 1;
    }
    assert!(conferidos >= 3, "o banco embutido tem ao menos 3 simulados");
    let total = chaves.len();
    chaves.sort();
    chaves.dedup();
    assert_eq!(chaves.len(), total, "ids de questão distintos no banco");
}

#[test]
fn nenhuma_aula_tem_o_id_do_banco() {
    let aulas = aulas_da_pasta(Path::new(PASTA_AULAS)).unwrap_or_else(|e| panic!("{e}"));
    assert!(!aulas.is_empty());
    assert!(
        aulas.iter().all(|(_, a)| a.aula().id != ID_DO_BANCO),
        "uma aula com o id `{ID_DO_BANCO}` dividiria a chave do caderno com as questões do banco"
    );
}
