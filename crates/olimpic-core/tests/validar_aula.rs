//! Testes do binário `validar-aula` (e da validação das aulas do repositório, que põe isso no portão).

mod comum;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use comum::{Remendo, aplicar_remendos, minima_valor, pasta_fixtures};
use olimpic_core::aula::Regra;

fn rodar(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_validar-aula"))
        .args(args)
        .output()
        .expect("rodar validar-aula")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn codigo(o: &Output) -> i32 {
    o.status.code().expect("saiu com código")
}

fn gravar(nome: &str, texto: &str) -> PathBuf {
    let pasta = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("validar-aula");
    std::fs::create_dir_all(&pasta).expect("criar pasta temporária");
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, texto).expect("gravar");
    caminho
}

fn minima() -> PathBuf {
    pasta_fixtures().join("aulas").join("minima.json")
}

fn s(p: &Path) -> &str {
    p.to_str().expect("caminho UTF-8")
}

#[test]
fn valida_a_minima() {
    let o = rodar(&[s(&minima())]);
    assert_eq!(codigo(&o), 0, "{}{}", stdout(&o), stderr(&o));
    assert!(stdout(&o).starts_with("ok: "), "{}", stdout(&o));
    assert!(
        stdout(&o).contains("Soma e diferença (fixture mínima de teste) (6 etapas, "),
        "{}",
        stdout(&o)
    );
}

#[test]
fn rejeita_invalida_com_caminho() {
    let remendo = Remendo {
        op: "trocar".into(),
        caminho: "/erros_previstos/0/reacao".into(),
        valor: "".into(),
    };
    let aula = aplicar_remendos(minima_valor(), &[remendo]);
    let arq = gravar("sem-reacao.json", &aula.to_string());
    let o = rodar(&[s(&arq)]);
    assert_eq!(codigo(&o), 1);
    let saida = stdout(&o);
    assert!(saida.starts_with("ERRO: "), "{saida}");
    assert!(saida.contains("1 problema(s)"), "{saida}");
    assert!(saida.contains("  erros_previstos[0].reacao: "), "{saida}");
}

#[test]
fn json_quebrado() {
    let arq = gravar("quebrado.json", "{\"versao_formato\": 1,");
    let o = rodar(&[s(&arq)]);
    assert_eq!(codigo(&o), 1);
    assert!(stdout(&o).contains("JSON malformado"), "{}", stdout(&o));
}

#[test]
fn sem_argumentos() {
    let o = rodar(&[]);
    assert_eq!(codigo(&o), 2);
    assert!(stderr(&o).contains("uso"), "{}", stderr(&o));
}

#[test]
fn opcao_desconhecida() {
    let o = rodar(&["--nada"]);
    assert_eq!(codigo(&o), 2);
    assert!(stderr(&o).contains("opção desconhecida"), "{}", stderr(&o));
}

#[test]
fn ajuda() {
    let o = rodar(&["--help"]);
    assert_eq!(codigo(&o), 0);
    assert!(
        stdout(&o).starts_with("uso: validar-aula"),
        "{}",
        stdout(&o)
    );
}

#[test]
fn caminho_inexistente() {
    let o = rodar(&["/nao/existe/aula.json"]);
    assert_eq!(codigo(&o), 2);
    assert!(stderr(&o).contains("não consegui ler"), "{}", stderr(&o));
}

#[test]
fn regras_lista_todas() {
    let o = rodar(&["--regras"]);
    assert_eq!(codigo(&o), 0);
    assert_eq!(
        stdout(&o).lines().count(),
        Regra::TODAS.len(),
        "{}",
        stdout(&o)
    );
    assert_eq!(Regra::TODAS.len(), 33);
}

#[test]
fn pasta_valida_so_os_json_diretos_em_ordem_de_nome() {
    let pasta = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("validar-aula-mista");
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(pasta.join("sub")).expect("criar pasta");
    let sem_reacao = aplicar_remendos(
        minima_valor(),
        &[Remendo {
            op: "trocar".into(),
            caminho: "/erros_previstos/0/reacao".into(),
            valor: "".into(),
        }],
    );
    let minima = std::fs::read_to_string(minima()).expect("ler a mínima");
    // `b` é escrita antes de `a`: a ordem da saída é por nome, não pela ordem de criação.
    std::fs::write(pasta.join("b.json"), minima).expect("gravar b");
    std::fs::write(pasta.join("a.json"), sem_reacao.to_string()).expect("gravar a");
    std::fs::write(pasta.join("notas.txt"), "isto não é uma aula").expect("gravar notas");
    std::fs::write(pasta.join("sub").join("c.json"), "{ quebrado").expect("gravar c");

    let o = rodar(&[s(&pasta)]);
    assert_eq!(codigo(&o), 1, "{}{}", stdout(&o), stderr(&o));
    let saida = stdout(&o);
    let arquivos: Vec<&str> = saida.lines().filter(|l| !l.starts_with("  ")).collect();
    assert_eq!(arquivos.len(), 2, "{saida}");
    assert!(
        arquivos[0].starts_with("ERRO: ") && arquivos[0].contains("a.json"),
        "{saida}"
    );
    assert!(
        arquivos[1].starts_with("ok: ") && arquivos[1].contains("b.json"),
        "{saida}"
    );
    assert!(
        !saida.contains("c.json") && !saida.contains("notas.txt"),
        "{saida}"
    );
}

#[test]
fn pasta_sem_json() {
    let pasta = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("validar-aula-vazia");
    std::fs::create_dir_all(&pasta).expect("criar pasta");
    let o = rodar(&[s(&pasta)]);
    assert_eq!(codigo(&o), 0);
    assert_eq!(
        stdout(&o).trim(),
        format!("nenhuma aula (.json) em {}", s(&pasta))
    );
}

#[test]
fn aulas_do_repositorio_sao_validas() {
    let raiz = comum::raiz_do_repositorio();
    let pasta = raiz.join("aulas");
    assert!(
        pasta.join("LEIA-ME.md").is_file(),
        "a pasta {} deveria existir (com LEIA-ME.md)",
        pasta.display()
    );
    let o = rodar(&[s(&pasta)]);
    assert_eq!(codigo(&o), 0, "{}{}", stdout(&o), stderr(&o));
}
