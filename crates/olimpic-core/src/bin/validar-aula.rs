//! `validar-aula`: valida aulas (JSON) pelo terminal. Toda a lógica e os textos estão em `olimpic_core::aula`.

use std::path::Path;
use std::process::ExitCode;

use olimpic_core::aula::{
    USO_VALIDAR, carregar, descrever_resultado, jsons_da_pasta, listar_regras,
};

fn executar(args: &[String]) -> Result<bool, String> {
    let mut caminhos: Vec<&String> = Vec::new();
    for a in args {
        match a.as_str() {
            "--help" | "-h" => {
                println!("{USO_VALIDAR}");
                return Ok(true);
            }
            "--regras" => {
                println!("{}", listar_regras());
                return Ok(true);
            }
            outra if outra.starts_with('-') => {
                return Err(format!("opção desconhecida: {outra}\n{USO_VALIDAR}"));
            }
            _ => caminhos.push(a),
        }
    }
    if caminhos.is_empty() {
        return Err(format!("faltou o arquivo ou a pasta\n{USO_VALIDAR}"));
    }
    let mut tudo_ok = true;
    for c in caminhos {
        let caminho = Path::new(c);
        let arquivos = if caminho.is_dir() {
            let a = jsons_da_pasta(caminho)?;
            if a.is_empty() {
                println!("nenhuma aula (.json) em {c}");
            }
            a
        } else {
            vec![caminho.to_path_buf()]
        };
        for arq in arquivos {
            let texto = std::fs::read_to_string(&arq)
                .map_err(|e| format!("não consegui ler {}: {e}", arq.display()))?;
            let resultado = carregar(&texto);
            tudo_ok &= resultado.is_ok();
            println!(
                "{}",
                descrever_resultado(&arq.display().to_string(), &resultado)
            );
        }
    }
    Ok(tudo_ok)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}
