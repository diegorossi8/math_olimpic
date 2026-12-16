//! `doc-mapa-curricular`: imprime o bloco de tabelas de `docs/mapa-curricular.md`, gerado do mapa curricular do
//! repositório. Para atualizar o doc, troque o que está entre as marcas (inclusive elas) pela saída deste comando.
//! Com `--progresso`, imprime a tabela de aulas previstas e feitas por bloco (que o doc não guarda).

use std::process::ExitCode;

use olimpic_core::catalogo::mapa_curricular;
use olimpic_core::curriculo::doc::{bloco_gerado, progresso};

const USO: &str = "\
uso: doc-mapa-curricular [--progresso] [--help]

Sem argumento, imprime o bloco de tabelas de docs/mapa-curricular.md.
  --progresso   imprime as aulas previstas e feitas por bloco (derivado de `aulas` do mapa)
  --help        esta ajuda";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => println!("{}", bloco_gerado(&mapa_curricular())),
        ["--progresso"] => println!("{}", progresso(&mapa_curricular())),
        ["--help"] | ["-h"] => println!("{USO}"),
        _ => {
            eprintln!("argumento inválido: {}\n{USO}", args.join(" "));
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
