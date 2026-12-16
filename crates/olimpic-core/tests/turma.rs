//! A migração para a turma (item 14), pela API pública: os guardados `v1` que já estão no navegador, escritos à mão,
//! são lidos sem perda, nada é reescrito e cada registro cai no aluno certo.

use olimpic_core::alunos::{ID_ANA, ID_BRUNO, ID_CLARA, IdAluno};
use olimpic_core::caderno::{self, CadernoErros};
use olimpic_core::guardado::Leitura;
use olimpic_core::historico::{self, HistoricoDeProvas};
use olimpic_core::trilha::{self, ProgressoDaTrilha, TrilhaDaTurma};

const ANA: IdAluno = IdAluno(1);
const BRUNO: IdAluno = IdAluno(2);
const CLARA: IdAluno = IdAluno(3);

/// Uma página de aula do caderno `v1` (o formato de `CADERNO_V1_ANTIGO`, já com `origem` e `ideia`, como o app grava
/// hoje), de `aluno`.
fn pagina(aluno: &str, pergunta: &str) -> String {
    format!(
        r#"{{"aluno":"{aluno}","aula_id":"aula-1","aula_titulo":"Soma e diferença","aula_topico":"Barras","pergunta_id":"{pergunta}","uso":"ancora","enunciado":"Qual é o maior?","resposta_dada":"10","resposta_certa":"12","explicacao":"20 − 4 = 16.","erro":{{"id":"e-1","tipo":"conceito","descricao":"Divide a soma por 2","origem":"Ignora a diferença","reacao":"Testar 10 e 10"}},"origem":"aula","ideia":null,"registrada_em":"2026-12-05","base_agenda":"2026-12-05","acertos_seguidos":0,"ocorrencias":1,"saiu_em":null}}"#
    )
}

fn caderno_v1() -> String {
    format!(
        r#"{{"versao":1,"entradas":[{},{},{},{}]}}"#,
        pagina("Ana", "a1"),
        pagina("Bruno", "b1"),
        pagina("Aluno", "x1"),
        pagina("Ana", "a2"),
    )
}

/// Uma prova do histórico `v1` (o formato de `JSON_V1` de `historico.rs`), de `aluno`.
fn prova(aluno: &str, data: &str) -> String {
    format!(
        r#"{{"aluno":"{aluno}","data":"{data}","origem":"treino","estilo":"obmep-f2","titulo":"Treino — OBMEP Nível 1 — 2ª fase","topico":"operacoes-e-calculo-esperto","questoes":["x-q1","x-q2"],"nota":"141/2","nota_maxima":"120","segundos_usados":1234,"motivo":"tempo-esgotado","pausas":2,"por_topico":[{{"topico":"operacoes-e-calculo-esperto","obtido":71,"total":120}}],"pendentes":3}}"#
    )
}

fn historico_v1() -> String {
    format!(
        r#"{{"versao":1,"provas":[{},{},{}]}}"#,
        prova("Aluno", "2026-12-06"),
        prova("Bruno", "2026-12-07"),
        prova("Aluno", "2026-12-08"),
    )
}

/// Uma aula feita do progresso `v1` (o formato de `JSON` de `trilha/progresso.rs`), de `aluno`.
fn aula(aluno: &str, aula: &str) -> String {
    format!(
        r#"{{"aluno":"{aluno}","aula":"{aula}","tentativas":1,"ultima_em":"2026-12-05","melhor_acertos":2,"total_saida":3,"dominada_em":"2026-12-05"}}"#
    )
}

fn progresso_v1() -> String {
    format!(
        r#"{{"versao":1,"aulas":[{},{}]}}"#,
        aula("Ana", "calculo-esperto"),
        aula("Clara", "estimativa-e-limites"),
    )
}

fn caderno_lido(texto: &str) -> CadernoErros {
    let Leitura::Lido(c) = caderno::ler_guardado(Some(texto)) else {
        panic!("o caderno v1 é legível");
    };
    c
}

fn historico_lido(texto: &str) -> HistoricoDeProvas {
    let Leitura::Lido(h) = historico::ler_guardado(Some(texto)) else {
        panic!("o histórico v1 é legível");
    };
    h
}

fn progresso_lido(texto: &str) -> ProgressoDaTrilha {
    let Leitura::Lido(p) = trilha::ler_guardado(Some(texto)) else {
        panic!("o progresso v1 é legível");
    };
    p
}

#[test]
fn v1_le_sem_perda() {
    let c = caderno_lido(&caderno_v1());
    assert_eq!(c.entradas().len(), 4);
    assert_eq!(c.para_json(), caderno_lido(&c.para_json()).para_json());
    assert_eq!(c.para_json(), caderno_v1(), "o caderno volta igual");
    assert!(c.entradas().iter().any(|e| e.aluno == "Aluno"));

    let h = historico_lido(&historico_v1());
    assert_eq!(h.provas().len(), 3);
    assert_eq!(h.para_json(), historico_lido(&h.para_json()).para_json());
    assert_eq!(h.para_json(), historico_v1(), "o histórico volta igual");
    assert_eq!(h.provas()[0].aluno, "Aluno");

    let p = progresso_lido(&progresso_v1());
    assert_eq!(p.aulas().len(), 2);
    assert_eq!(p.para_json(), progresso_lido(&p.para_json()).para_json());
    assert_eq!(p.para_json(), progresso_v1(), "o progresso volta igual");
}

#[test]
fn v1_se_reparte_entre_os_alunos() {
    let ids = [ID_ANA, ID_BRUNO, ID_CLARA];

    let c = caderno_lido(&caderno_v1());
    let por_aluno = ids.map(|a| c.do_aluno(a).entradas().len());
    assert_eq!(por_aluno, [3, 1, 0]);
    assert_eq!(por_aluno.iter().sum::<usize>(), c.entradas().len());
    let da_ana = c.do_aluno(ANA);
    let das_antigas: Vec<&str> = da_ana
        .entradas()
        .iter()
        .map(|e| e.pergunta_id.as_str())
        .collect();
    assert_eq!(
        das_antigas,
        ["a1", "x1", "a2"],
        "a página \"Aluno\" é de Ana, na mesma ordem"
    );

    let h = historico_lido(&historico_v1());
    let por_aluno = ids.map(|a| h.do_aluno(a).provas().len());
    assert_eq!(por_aluno, [2, 1, 0]);
    assert_eq!(por_aluno.iter().sum::<usize>(), h.provas().len());
    assert!(h.do_aluno(ANA).provas().iter().all(|p| p.aluno == "Aluno"));

    let p = progresso_lido(&progresso_v1());
    let por_aluno = ids.map(|a| p.do_aluno(a).aulas().len());
    assert_eq!(por_aluno, [1, 0, 1]);
    let turma = TrilhaDaTurma::nova(p);
    let clara = turma.do_aluno(CLARA);
    assert!(clara.progresso().aula_dominada("estimativa-e-limites"));
    assert!(!clara.progresso().aula_dominada("calculo-esperto"));
    for outro in [ANA, BRUNO] {
        assert!(
            !turma
                .do_aluno(outro)
                .progresso()
                .aula_dominada("estimativa-e-limites"),
            "a aula de Clara só aparece na trilha dela"
        );
    }
    assert!(
        turma
            .do_aluno(ANA)
            .progresso()
            .aula_dominada("calculo-esperto")
    );
}

#[test]
fn chaves_e_versao_iguais() {
    assert_eq!(caderno::CHAVE_CADERNO, "olimpic.caderno-de-erros.v1");
    assert_eq!(historico::CHAVE_HISTORICO, "olimpic.historico-de-provas.v1");
    assert_eq!(trilha::CHAVE_PROGRESSO, "olimpic.progresso-da-trilha.v1");
    assert_eq!(caderno::VERSAO_CADERNO, 1);
    assert_eq!(historico::VERSAO_HISTORICO, 1);
    assert_eq!(trilha::VERSAO_PROGRESSO, 1);
}
