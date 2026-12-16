//! O histórico de provas pela API pública, com o banco embutido: todo simulado e todo treino, feitos pela sala de
//! prova, deixam um registro; o arquivo guardado volta igual.

use std::collections::BTreeSet;

use olimpic_core::alunos::{Aluno, IdAluno};
use olimpic_core::aula::Letra;
use olimpic_core::banco::{Estilo, TipoQuestao};
use olimpic_core::caderno::Origem;
use olimpic_core::catalogo;
use olimpic_core::data::Data;
use olimpic_core::historico::{HistoricoDeProvas, Leitura, RegistroDeProva, ler_guardado};
use olimpic_core::prova::nota;
use olimpic_core::prova::treino::{duracao, quantidades, questoes_disponiveis};
use olimpic_core::prova::{Etapa, Modo, SalaDeProva};

const T0: f64 = 1000.0;

fn hoje() -> Data {
    Data::civil(2026, 12, 8).expect("data válida")
}

/// Entrega a prova que está na folha e, se for discursiva, vê as soluções e conclui a correção: a sala acaba no
/// resultado.
fn entregar_e_concluir(sala: &mut SalaDeProva, discursiva: bool) {
    sala.pedir_entrega();
    sala.confirmar(T0 + 60.0);
    if discursiva {
        assert_eq!(sala.etapa(), Etapa::Correcao);
        let total = sala
            .folha_discursiva()
            .expect("discursiva")
            .prova()
            .questoes()
            .len();
        for q in 0..total {
            sala.ir_para(q);
            sala.ver_solucao();
        }
        sala.pedir_conclusao();
        sala.confirmar(T0 + 120.0);
    }
    assert_eq!(sala.etapa(), Etapa::Resultado);
}

/// Quem assina as provas deste arquivo: o `"Aluno"` de antes do item 14, que é de Ana.
fn aluno_da_prova() -> Aluno {
    Aluno {
        id: IdAluno(1),
        nome: "Aluno".to_string(),
        cor: 0,
    }
}

fn registro_da_sala(sala: &mut SalaDeProva) -> RegistroDeProva {
    sala.tomar_conclusao(&aluno_da_prova(), hoje(), &catalogo::mapa_curricular())
        .expect("a prova chegou ao resultado")
        .registro
}

#[test]
fn todo_simulado_embutido_vai_ao_historico() {
    let banco = catalogo::banco();
    let mapa = catalogo::mapa_curricular();
    let mut historico = HistoricoDeProvas::default();
    let mut estilos_vistos = BTreeSet::new();
    let mut sala = SalaDeProva::nova(banco.clone());
    let simulados: Vec<_> = sala.simulados().into_iter().cloned().collect();
    assert!(!simulados.is_empty());
    for (i, lista) in simulados.iter().enumerate() {
        let l = lista.lista();
        let estilo = l.simulado.expect("a sala só lista simulados");
        let formato = estilo.formato();
        let discursiva = formato.tipo == TipoQuestao::Discursiva;
        sala.escolher(i);
        sala.comecar(T0);
        assert_eq!(sala.etapa(), Etapa::Folha, "{}", l.id);
        if !discursiva {
            for q in 0..l.questoes.len() {
                sala.ir_para(q);
                sala.responder(Letra::A, T0 + 1.0);
            }
        }
        entregar_e_concluir(&mut sala, discursiva);
        let conclusao = sala
            .tomar_conclusao(&aluno_da_prova(), hoje(), &mapa)
            .unwrap_or_else(|| panic!("{}: sem conclusão", l.id));
        let registro = conclusao.registro;
        assert_eq!(registro.lista.as_deref(), Some(l.id.as_str()));
        assert_eq!(registro.origem, Origem::Simulado);
        assert_eq!(registro.estilo, estilo);
        assert_eq!(registro.topico, None);
        let valores: Vec<u32> = l.questoes.iter().map(|q| q.valor).collect();
        assert_eq!(
            registro.nota_maxima,
            nota::maxima(formato.nota, &valores, true),
            "{}",
            l.id
        );
        let ids: Vec<&str> = l.questoes.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(registro.questoes, ids, "{}", l.id);
        estilos_vistos.insert(estilo.codigo());
        historico.registrar(registro);
        sala.voltar();
    }
    assert_eq!(estilos_vistos.len(), 5, "os cinco estilos têm simulado");
    assert_eq!(historico.provas().len(), simulados.len());
    // O arquivo guardado volta igual.
    assert_eq!(
        ler_guardado(Some(&historico.para_json())),
        Leitura::Lido(historico)
    );
}

#[test]
fn treino_de_cada_estilo_tem_o_tempo_proporcional() {
    let banco = catalogo::banco();
    let mut sala = SalaDeProva::nova(banco.clone());
    let estilos = sala.treinos();
    assert_eq!(
        estilos.len(),
        Estilo::TODOS.len(),
        "todo estilo tem questão no banco"
    );
    for (i, estilo) in estilos.into_iter().enumerate() {
        let formato = estilo.formato();
        let disponiveis = questoes_disponiveis(&banco, estilo, None).len();
        let n = quantidades(formato, disponiveis)[0];
        sala.escolher_treino(i);
        assert_eq!(sala.treino().map(|p| p.quantidade), Some(n), "{estilo:?}");
        sala.comecar_treino(T0, 42);
        assert_eq!(sala.etapa(), Etapa::Folha, "{estilo:?}");
        let esperado = duracao(estilo, Modo::Treino, n);
        let discursiva = formato.tipo == TipoQuestao::Discursiva;
        let restante = match (sala.prova(), sala.folha_discursiva()) {
            (Some(p), None) => p.restante(T0),
            (None, Some(f)) => f.restante(T0),
            _ => panic!("{estilo:?}: uma prova só"),
        };
        assert_eq!(restante, esperado, "{estilo:?}");
        entregar_e_concluir(&mut sala, discursiva);
        let registro = registro_da_sala(&mut sala);
        assert_eq!(registro.origem, Origem::Treino, "{estilo:?}");
        assert_eq!(registro.lista, None, "{estilo:?}");
        assert_eq!(registro.estilo, estilo);
        assert_eq!(registro.questoes.len(), n, "{estilo:?}");
        sala.voltar();
    }
}
