//! O cadastro da turma (item 16) com os guardados `v1` que já existem, pela API pública: renomear e remover não perdem
//! nem reescrevem nada, e um aluno novo nunca herda os registros de um id antigo. Os textos `v1` são escritos à mão (sem
//! `aluno_id`), no formato que `tests/turma.rs` usa.

use olimpic_core::alunos::{ID_ANA, ID_BRUNO, IdAluno};
use olimpic_core::cadastro::{Cadastro, maior_id_assinado};
use olimpic_core::caderno::{self, CadernoErros, NovoErro};
use olimpic_core::data::Data;
use olimpic_core::guardado::Leitura;
use olimpic_core::historico::{self, HistoricoDeProvas};
use olimpic_core::motor::Dominio;
use olimpic_core::sessao::Fase;
use olimpic_core::trilha::{self, AulaConcluida, ProgressoDaTrilha, TrilhaDaTurma};

const AGUARDANDO: Fase = Fase::Aguardando;

fn hoje() -> Data {
    Data::civil(2026, 12, 8).expect("data válida")
}

fn pagina(aluno: &str, pergunta: &str) -> String {
    format!(
        r#"{{"aluno":"{aluno}","aula_id":"aula-1","aula_titulo":"Soma e diferença","aula_topico":"Barras","pergunta_id":"{pergunta}","uso":"ancora","enunciado":"Qual é o maior?","resposta_dada":"10","resposta_certa":"12","explicacao":"20 − 4 = 16.","erro":null,"origem":"aula","ideia":null,"registrada_em":"2026-12-05","base_agenda":"2026-12-05","acertos_seguidos":0,"ocorrencias":1,"saiu_em":null}}"#
    )
}

fn caderno_v1() -> String {
    format!(
        r#"{{"versao":1,"entradas":[{},{},{},{}]}}"#,
        pagina("Ana", "a1"),
        pagina("Bruno", "b1"),
        pagina("Aluno", "x1"),
        pagina("Bruno", "b2"),
    )
}

fn prova(aluno: &str, data: &str) -> String {
    format!(
        r#"{{"aluno":"{aluno}","data":"{data}","origem":"treino","estilo":"obmep-f2","titulo":"Treino — OBMEP Nível 1 — 2ª fase","topico":"operacoes-e-calculo-esperto","questoes":["x-q1"],"nota":"60","nota_maxima":"120","segundos_usados":1234,"motivo":"entregue","pausas":0,"por_topico":[{{"topico":"operacoes-e-calculo-esperto","obtido":60,"total":120}}],"pendentes":0}}"#
    )
}

fn historico_v1() -> String {
    format!(
        r#"{{"versao":1,"provas":[{},{}]}}"#,
        prova("Ana", "2026-12-06"),
        prova("Bruno", "2026-12-07"),
    )
}

fn aula(aluno: &str, aula: &str) -> String {
    format!(
        r#"{{"aluno":"{aluno}","aula":"{aula}","tentativas":1,"ultima_em":"2026-12-05","melhor_acertos":2,"total_saida":3,"dominada_em":"2026-12-05"}}"#
    )
}

fn progresso_v1() -> String {
    format!(
        r#"{{"versao":1,"aulas":[{},{},{}]}}"#,
        aula("Ana", "calculo-esperto"),
        aula("Bruno", "calculo-esperto"),
        aula("Bruno", "estimativa-e-limites"),
    )
}

/// Os três guardados `v1` lidos.
fn guardados() -> (CadernoErros, HistoricoDeProvas, ProgressoDaTrilha) {
    let Leitura::Lido(c) = caderno::ler_guardado(Some(&caderno_v1())) else {
        panic!("o caderno v1 é legível");
    };
    let Leitura::Lido(h) = historico::ler_guardado(Some(&historico_v1())) else {
        panic!("o histórico v1 é legível");
    };
    let Leitura::Lido(p) = trilha::ler_guardado(Some(&progresso_v1())) else {
        panic!("o progresso v1 é legível");
    };
    (c, h, p)
}

/// Quantas páginas, provas e aulas `aluno` tem nos três guardados.
fn contagens(
    (c, h, p): &(CadernoErros, HistoricoDeProvas, ProgressoDaTrilha),
    aluno: IdAluno,
) -> (usize, usize, usize) {
    (
        c.do_aluno(aluno).entradas().len(),
        h.do_aluno(aluno).provas().len(),
        p.do_aluno(aluno).aulas().len(),
    )
}

fn json_dos_tres((c, h, p): &(CadernoErros, HistoricoDeProvas, ProgressoDaTrilha)) -> [String; 3] {
    [c.para_json(), h.para_json(), p.para_json()]
}

#[test]
fn renomear_nao_perde_progresso() {
    let g = guardados();
    let antes = json_dos_tres(&g);
    // Ana: 1 página, 1 prova, 1 aula. Bruno: 2 páginas, 1 prova, 2 aulas. "Aluno" conta para Ana.
    assert_eq!(contagens(&g, ID_ANA), (2, 1, 1));
    assert_eq!(contagens(&g, ID_BRUNO), (2, 1, 2));
    let mut cadastro = Cadastro::default();
    assert_eq!(cadastro.renomear(ID_ANA, "Marina", AGUARDANDO), Ok(true));
    assert_eq!(cadastro.aluno(ID_ANA).unwrap().nome, "Marina");
    assert_eq!(contagens(&g, ID_ANA), (2, 1, 1), "o id manda, não o nome");
    assert_eq!(contagens(&g, ID_BRUNO), (2, 1, 2));
    assert_eq!(json_dos_tres(&g), antes, "nada é reescrito");
}

#[test]
fn aluno_novo_com_nome_antigo_nao_herda() {
    let g = guardados();
    let mut cadastro = Cadastro::default();
    cadastro.reservar_ids(maior_id_assinado(g.0.entradas()));
    cadastro.remover(ID_BRUNO, AGUARDANDO).unwrap();
    let novo = cadastro.incluir("Bruno", AGUARDANDO).unwrap();
    assert_eq!(novo, IdAluno(4));
    assert_eq!(contagens(&g, novo), (0, 0, 0));
    assert_eq!(
        contagens(&g, ID_BRUNO),
        (2, 1, 2),
        "os de Bruno seguem dele"
    );
}

#[test]
fn remover_esconde_sem_apagar() {
    let g = guardados();
    let antes = json_dos_tres(&g);
    let mut cadastro = Cadastro::default();
    cadastro.remover(ID_BRUNO, AGUARDANDO).unwrap();
    assert_eq!(json_dos_tres(&g), antes);
    assert_eq!(contagens(&g, ID_BRUNO), (2, 1, 2));
    assert!(cadastro.aluno(ID_BRUNO).is_none());
    assert!(
        cadastro
            .para_json()
            .contains(r#""removidos":[{"id":2,"nome":"Bruno","cor":1}]"#)
    );
}

#[test]
fn registro_novo_vai_para_o_id() {
    let (mut c, h, p) = guardados();
    let mut trilha = TrilhaDaTurma::nova(p);
    trilha.registrar(
        &AulaConcluida {
            aluno: "Davi".into(),
            aluno_id: Some(IdAluno(4)),
            aula_id: "calculo-esperto".into(),
            acertos: 3,
            total: 3,
            dominio: Dominio::Alcancado,
            nova_tentativa: true,
        },
        hoje(),
    );
    c.registrar_erro(
        NovoErro {
            aluno: "Davi".into(),
            aluno_id: Some(IdAluno(4)),
            aula_id: "aula-1".into(),
            pergunta_id: "a1".into(),
            ..Default::default()
        },
        hoje(),
    );
    let davi = IdAluno(4);
    assert_eq!(trilha.progresso().do_aluno(davi).aulas().len(), 1);
    assert_eq!(c.do_aluno(davi).entradas().len(), 1);
    assert_eq!(h.do_aluno(davi).provas().len(), 0);
    for outro in [ID_ANA, ID_BRUNO] {
        assert!(
            trilha
                .progresso()
                .do_aluno(outro)
                .aulas()
                .iter()
                .all(|a| a.aluno != "Davi")
        );
    }
    assert_eq!(maior_id_assinado(trilha.progresso().aulas()), Some(davi));
    assert_eq!(maior_id_assinado(c.entradas()), Some(davi));
    assert_eq!(maior_id_assinado(h.provas()), None);
}

#[test]
fn v1_sem_aluno_id_volta_sem_a_chave() {
    let g = guardados();
    for json in json_dos_tres(&g) {
        assert!(!json.contains("aluno_id"), "{json}");
    }
    assert_eq!(g.0.para_json(), caderno_v1());
    assert_eq!(g.1.para_json(), historico_v1());
    assert_eq!(g.2.para_json(), progresso_v1());
}
