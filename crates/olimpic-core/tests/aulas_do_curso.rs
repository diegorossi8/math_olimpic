//! Teste genérico das aulas do curso: roda sobre **todas** as aulas de `aulas/`, sem nada a acrescentar por aula. As
//! regras de **conteúdo** moram aqui, e não no validador (que cuida do formato): valem para o curso, e a fixture mínima
//! não precisa cumpri-las. Cada regra é uma função `fn(&Entrada) -> Vec<String>` que devolve os problemas que achou, e
//! há um `#[test]` por regra. `cada_regra_acusa_o_defeito` estraga a aula piloto de um jeito por vez e confere que
//! **só** a regra certa reclama. O que é de uma aula só (contas, gabaritos, erros) é testado em `tests/aulas_<bloco>/`.

mod comum;

use std::path::{Path, PathBuf};

use comum::aulas::{
    Caso, Fr, algarismos, aula_do_curso, cita, com_milhar, combinacoes, confere_explicacao,
    confere_explicacao_da, confere_pecas_da_revisao, divisores, erros_com_valor, erros_da_tabela,
    erros_das_alternativas, erros_do_caso, escrita_decimal, exato, falas_da_aula, falas_da_etapa,
    falas_da_exposicao, falas_da_revisao, falas_dos_passos, fatoracao, inteiro, juntar, lista, mdc,
    mmc, numero_do_texto, passos_da_etapa, perguntas_por_id, permutacoes, razao, sem_a_etapa,
    so_um, soma_de, soma_dos_algarismos, tuplas, unidos, virgulas,
};
use comum::{PREFIXO_OBSERVACAO, referencia_na_amostra};
use olimpic_core::aula::{
    Aula, Etapa, Numero, Passo, Resposta, TipoEtapa, UsoPergunta, VARIACAO_PEDIDA_MAX,
    aulas_da_pasta,
};
use olimpic_core::catalogo::{PASTA_AULAS, mapa_curricular};
use olimpic_core::curriculo::MapaValido;
use olimpic_core::motor::textos_falados;
use olimpic_core::voz::{MAX_CARACTERES_TRECHO, texto_falado, trechos};

/// Antes da 1ª pergunta da exploração, a exposição tem ao menos estas falas e estes `escrever` (um por método).
const EXPOSICAO_FALAS_MIN: usize = 10;
const EXPOSICAO_ESCRITAS_MIN: usize = 2;
/// Siglas que a voz lê como palavra (as provas-alvo); toda outra sequência de maiúsculas é lida letra a letra.
const SIGLAS: [&str; 3] = ["OBMEP", "OBM", "OPM"];
/// A piloto tem 8 itens de variação (aprovados no ROADMAP); as demais aulas, no máximo `VARIACAO_PEDIDA_MAX`.
const EXCECOES_VARIACAO: [&str; 1] = ["galinhas-e-coelhos"];
/// Símbolos que a voz não pode deixar crus (o sintetizador os soletra ou engole).
const SIMBOLOS_CRUS: &str = "×÷−=+<>≤≥≠()%$→≈²³/";

/// Uma aula do curso com o que as regras precisam: o arquivo dela e o mapa curricular.
struct Entrada<'a> {
    arquivo: &'a Path,
    aula: &'a Aula,
    mapa: &'a MapaValido,
}

type Regra = fn(&Entrada) -> Vec<String>;

fn aulas() -> Vec<(PathBuf, Aula)> {
    let aulas = aulas_da_pasta(Path::new(PASTA_AULAS)).unwrap_or_else(|e| panic!("{e}"));
    assert!(!aulas.is_empty(), "nenhuma aula em {PASTA_AULAS}");
    aulas
        .into_iter()
        .map(|(p, a)| (p, a.aula().clone()))
        .collect()
}

fn nome_do_arquivo_e_o_id(e: &Entrada) -> Vec<String> {
    let nome = e.arquivo.file_stem().map(|n| n.to_string_lossy());
    if nome.as_deref() == Some(e.aula.id.as_str()) {
        vec![]
    } else {
        vec![format!(
            "o arquivo {} não tem o nome do id `{}`",
            e.arquivo.display(),
            e.aula.id
        )]
    }
}

fn minutos_na_faixa_da_metodologia(e: &Entrada) -> Vec<String> {
    e.aula
        .etapas
        .iter()
        .filter(|et| !et.etapa.minutos_da_metodologia().contains(&et.minutos))
        .map(|et| {
            format!(
                "{:?}: {} minutos fora de {:?}",
                et.etapa,
                et.minutos,
                et.etapa.minutos_da_metodologia()
            )
        })
        .collect()
}

fn ancora_sem_pergunta(e: &Entrada) -> Vec<String> {
    passos_da_etapa(e.aula, TipoEtapa::Ancora)
        .iter()
        .filter_map(|p| match p {
            Passo::Pergunta(q) => Some(format!("a âncora tem a pergunta `{}`", q.id)),
            _ => None,
        })
        .collect()
}

fn exposicao_antes_das_perguntas(e: &Entrada) -> Vec<String> {
    let passos = passos_da_etapa(e.aula, TipoEtapa::Exploracao);
    let Some(primeira) = passos.iter().position(|p| matches!(p, Passo::Pergunta(_))) else {
        return vec!["a exploração não tem pergunta".into()];
    };
    let (antes, depois) = passos.split_at(primeira);
    let mut problemas = Vec::new();
    let falas = falas_dos_passos(antes).len();
    let escritas = antes
        .iter()
        .filter(|p| matches!(p, Passo::Escrever(_)))
        .count();
    if falas < EXPOSICAO_FALAS_MIN {
        problemas.push(format!(
            "a exposição tem {falas} fala(s); precisa de ao menos {EXPOSICAO_FALAS_MIN}"
        ));
    }
    if escritas < EXPOSICAO_ESCRITAS_MIN {
        problemas.push(format!(
            "a exposição escreve {escritas} entrada(s); precisa de ao menos {EXPOSICAO_ESCRITAS_MIN}"
        ));
    }
    for p in depois {
        if let Passo::Escrever(id) = p {
            problemas.push(format!(
                "`{id}` é escrito depois da 1ª pergunta da exploração"
            ));
        }
    }
    problemas
}

fn falas_curtas_e_voz_sem_simbolo_cru(e: &Entrada) -> Vec<String> {
    let mut problemas = Vec::new();
    let falas = falas_da_aula(e.aula);
    let reacoes = e.aula.erros_previstos.iter().map(|x| x.reacao.as_str());
    for t in falas.into_iter().chain(reacoes) {
        let tamanho = t.chars().count();
        if tamanho > MAX_CARACTERES_TRECHO {
            problemas.push(format!("fala de {tamanho} caracteres: \"{t}\""));
        }
    }
    // Tudo o que a voz pode dizer sai do `texto_falado` sem símbolo cru e em trechos curtos.
    for t in textos_falados(e.aula) {
        let falado = texto_falado(&t);
        if let Some(c) = falado.chars().find(|c| SIMBOLOS_CRUS.contains(*c)) {
            problemas.push(format!("símbolo {c:?} em \"{falado}\" (de \"{t}\")"));
        }
        for trecho in trechos(&falado) {
            if trecho.chars().count() > MAX_CARACTERES_TRECHO {
                problemas.push(format!("trecho longo: \"{trecho}\""));
            }
        }
    }
    problemas
}

fn letras_e_siglas_na_voz(e: &Entrada) -> Vec<String> {
    let mut problemas = Vec::new();
    for t in textos_falados(e.aula) {
        let falado = texto_falado(&t);
        let chars: Vec<char> = falado.chars().collect();
        // Sequências de 2 ou mais maiúsculas ASCII: só as siglas das provas.
        for palavra in falado.split(|c: char| !c.is_ascii_alphabetic()) {
            if palavra.len() >= 2
                && palavra.chars().all(|c| c.is_ascii_uppercase())
                && !SIGLAS.contains(&palavra)
            {
                problemas.push(format!("`{palavra}` seria soletrada: \"{falado}\""));
            }
        }
        // Letra colada antes de dígito (`C7`): a voz não a separa.
        for par in chars.windows(2) {
            if par[0].is_ascii_alphabetic() && par[1].is_ascii_digit() {
                problemas.push(format!(
                    "letra colada ao dígito (`{}{}`): \"{falado}\"",
                    par[0], par[1]
                ));
            }
        }
        // Dígito seguido de duas ou mais letras (`20ab`): a voz lê "vinte ab" como palavra; as letras vão separadas
        // por espaço (`20 B C`).
        for palavra in t.split_whitespace() {
            let palavra = palavra.trim_end_matches(|c: char| !c.is_alphanumeric());
            let letras: &str = palavra.trim_start_matches(|c: char| c.is_ascii_digit());
            let colada = letras.len() < palavra.len()
                && letras.len() >= 2
                && letras.chars().all(|c| c.is_ascii_alphabetic());
            if colada {
                problemas.push(format!(
                    "dígito seguido de letras coladas (`{palavra}`): \"{t}\""
                ));
            }
        }
        // Vogal como variável (`a + b`): a voz lê a vogal como a palavra "a", "e" ou "o".
        let palavras: Vec<&str> = t.split_whitespace().collect();
        for (i, palavra) in palavras.iter().enumerate() {
            let vogal = matches!(
                palavra.trim_matches(|c: char| !c.is_alphanumeric()),
                "a" | "e" | "i" | "o" | "u" | "A" | "E" | "I" | "O" | "U"
            ) && palavra.chars().all(|c| c.is_alphabetic());
            let vizinho_de_conta = |j: Option<usize>| {
                j.and_then(|j| palavras.get(j)).is_some_and(|v| {
                    matches!(*v, "+" | "−" | "×" | "÷" | "=" | "<" | ">" | "≤" | "≥")
                })
            };
            if vogal && (vizinho_de_conta(i.checked_sub(1)) || vizinho_de_conta(Some(i + 1))) {
                problemas.push(format!("vogal `{palavra}` como variável: \"{t}\""));
            }
        }
    }
    problemas
}

fn gabaritos_coerentes(e: &Entrada) -> Vec<String> {
    let mut problemas = Vec::new();
    for (_, _, p) in e.aula.perguntas() {
        match &p.resposta {
            Resposta::Numerica(r) => {
                if r.valor.numerador().abs() >= 1000 * r.valor.denominador() {
                    problemas.push(format!(
                        "{}: resposta numérica {} passa de 999 (o ponto do milhar seria lido como decimal)",
                        p.id, r.valor
                    ));
                }
                if !cita(&p.explicacao, &r.valor) {
                    problemas.push(format!("{}: a explicação não cita {}", p.id, r.valor));
                }
            }
            Resposta::MultiplaEscolha(m) => {
                let correta = &m.alternativas[m.correta.indice()].texto;
                let Some(n) = numero_do_texto(correta) else {
                    continue;
                };
                for (i, a) in m.alternativas.iter().enumerate() {
                    if i != m.correta.indice() && numero_do_texto(&a.texto) == Some(n) {
                        problemas.push(format!(
                            "{}: a alternativa `{}` diz o mesmo número da correta",
                            p.id, a.texto
                        ));
                    }
                }
                if !cita(&p.explicacao, &n) {
                    problemas.push(format!("{}: a explicação não cita {correta}", p.id));
                }
            }
        }
    }
    problemas
}

fn referencias_reais_e_da_amostra(e: &Entrada) -> Vec<String> {
    let mut problemas = Vec::new();
    for r in &e.aula.referencias {
        if r.questao.is_none() {
            problemas.push(format!("a referência `{}` não diz a questão", r.id));
        }
        if !r.observacao.starts_with(PREFIXO_OBSERVACAO) {
            problemas.push(format!(
                "a observação de `{}` não começa com \"{PREFIXO_OBSERVACAO}\"",
                r.id
            ));
        }
    }
    let Some(topico) = e.mapa.topico_da_aula(&e.aula.id) else {
        return vec![format!(
            "a aula `{}` não está no mapa curricular",
            e.aula.id
        )];
    };
    let na_amostra = e
        .aula
        .referencias
        .iter()
        .any(|r| referencia_na_amostra(e.mapa, &topico.id, r));
    if !na_amostra {
        problemas.push(format!(
            "nenhuma referência é uma questão da amostra (ou evidência) do tópico `{}`",
            topico.id
        ));
    }
    problemas
}

fn variacao_no_tamanho_pedido(e: &Entrada) -> Vec<String> {
    let itens = e
        .aula
        .perguntas()
        .filter(|(_, _, p)| p.uso == UsoPergunta::Variacao)
        .count();
    if itens > VARIACAO_PEDIDA_MAX && !EXCECOES_VARIACAO.contains(&e.aula.id.as_str()) {
        vec![format!(
            "a sequência de variação tem {itens} itens; o máximo pedido é {VARIACAO_PEDIDA_MAX}"
        )]
    } else {
        vec![]
    }
}

/// Todas as regras, com o nome do teste que as roda.
const REGRAS: [(&str, Regra); 9] = [
    ("nome_do_arquivo_e_o_id", nome_do_arquivo_e_o_id),
    (
        "minutos_na_faixa_da_metodologia",
        minutos_na_faixa_da_metodologia,
    ),
    ("ancora_sem_pergunta", ancora_sem_pergunta),
    (
        "exposicao_antes_das_perguntas",
        exposicao_antes_das_perguntas,
    ),
    (
        "falas_curtas_e_voz_sem_simbolo_cru",
        falas_curtas_e_voz_sem_simbolo_cru,
    ),
    ("letras_e_siglas_na_voz", letras_e_siglas_na_voz),
    ("gabaritos_coerentes", gabaritos_coerentes),
    (
        "referencias_reais_e_da_amostra",
        referencias_reais_e_da_amostra,
    ),
    ("variacao_no_tamanho_pedido", variacao_no_tamanho_pedido),
];

/// Roda a regra `nome` sobre todas as aulas do curso; o teste falha com a lista de problemas de cada aula.
fn roda_em_todas(nome: &str) {
    let (_, regra) = REGRAS
        .iter()
        .find(|(n, _)| *n == nome)
        .unwrap_or_else(|| panic!("regra `{nome}` desconhecida"));
    let mapa = mapa_curricular();
    let mut achados = Vec::new();
    for (arquivo, aula) in aulas() {
        let entrada = Entrada {
            arquivo: &arquivo,
            aula: &aula,
            mapa: &mapa,
        };
        for problema in regra(&entrada) {
            achados.push(format!("{}: {problema}", aula.id));
        }
    }
    assert!(achados.is_empty(), "{nome}:\n{}", achados.join("\n"));
}

#[test]
fn nome_do_arquivo_e_o_id_de_toda_aula() {
    roda_em_todas("nome_do_arquivo_e_o_id");
}

#[test]
fn minutos_de_toda_aula_na_faixa_da_metodologia() {
    roda_em_todas("minutos_na_faixa_da_metodologia");
}

#[test]
fn ancora_de_toda_aula_sem_pergunta() {
    roda_em_todas("ancora_sem_pergunta");
}

#[test]
fn exposicao_de_toda_aula_antes_das_perguntas() {
    roda_em_todas("exposicao_antes_das_perguntas");
}

#[test]
fn falas_de_toda_aula_curtas_e_voz_sem_simbolo_cru() {
    roda_em_todas("falas_curtas_e_voz_sem_simbolo_cru");
}

#[test]
fn letras_e_siglas_de_toda_aula_na_voz() {
    roda_em_todas("letras_e_siglas_na_voz");
}

#[test]
fn gabaritos_de_toda_aula_coerentes() {
    roda_em_todas("gabaritos_coerentes");
}

#[test]
fn referencias_de_toda_aula_reais_e_da_amostra() {
    roda_em_todas("referencias_reais_e_da_amostra");
}

#[test]
fn variacao_de_toda_aula_no_tamanho_pedido() {
    roda_em_todas("variacao_no_tamanho_pedido");
}

/// A etapa `tipo` da aula, para estragá-la (só este arquivo muda aulas); pânico se a aula não a tem.
fn etapa_mut(aula: &mut Aula, tipo: TipoEtapa) -> &mut Etapa {
    let Aula { id, etapas, .. } = aula;
    etapas
        .iter_mut()
        .find(|e| e.etapa == tipo)
        .unwrap_or_else(|| panic!("{}", sem_a_etapa(id, tipo)))
}

/// Estraga a piloto de um jeito por vez e confere que **só** a regra certa reclama.
#[test]
fn cada_regra_acusa_o_defeito() {
    let mapa = mapa_curricular();
    let piloto = aula_do_curso("galinhas-e-coelhos").aula().clone();
    let arquivo_certo = PathBuf::from(PASTA_AULAS).join("galinhas-e-coelhos.json");
    let primeira_pergunta = piloto
        .perguntas()
        .map(|(_, _, p)| p.clone())
        .next()
        .expect("a piloto tem perguntas");

    // Quais regras reclamam de `aula`, com o arquivo dado.
    let reclamam = |aula: &Aula, arquivo: &Path| -> Vec<&'static str> {
        let entrada = Entrada {
            arquivo,
            aula,
            mapa: &mapa,
        };
        REGRAS
            .iter()
            .filter(|(_, r)| !r(&entrada).is_empty())
            .map(|(n, _)| *n)
            .collect()
    };
    assert_eq!(
        reclamam(&piloto, &arquivo_certo),
        Vec::<&str>::new(),
        "a piloto intacta tem de passar em tudo"
    );

    // Troca a 1ª fala do passo `etapa` por `texto`.
    let com_fala = |tipo: TipoEtapa, texto: &str| -> Aula {
        let mut a = piloto.clone();
        let passos = &mut etapa_mut(&mut a, tipo).passos;
        let fala = passos
            .iter_mut()
            .find(|p| matches!(p, Passo::Fala(_)))
            .expect("a etapa tem fala");
        *fala = Passo::Fala(texto.to_string());
        a
    };

    let mut casos: Vec<(&str, Aula, PathBuf)> = Vec::new();
    let mut caso =
        |regra: &'static str, aula: Aula| casos.push((regra, aula, arquivo_certo.clone()));

    // Pergunta na âncora.
    let mut a = piloto.clone();
    etapa_mut(&mut a, TipoEtapa::Ancora)
        .passos
        .push(Passo::Pergunta(primeira_pergunta));
    caso("ancora_sem_pergunta", a);

    // Exploração com 9 minutos.
    let mut a = piloto.clone();
    etapa_mut(&mut a, TipoEtapa::Exploracao).minutos = 9;
    caso("minutos_na_faixa_da_metodologia", a);

    // Fala de 101 caracteres.
    let longa = format!("{}x", "abcdefghi ".repeat(10));
    assert_eq!(longa.chars().count(), 101);
    caso(
        "falas_curtas_e_voz_sem_simbolo_cru",
        com_fala(TipoEtapa::Revisao, &longa),
    );

    // Fala com "C7".
    caso(
        "letras_e_siglas_na_voz",
        com_fala(TipoEtapa::Revisao, "Some o C7 ao total."),
    );

    // Fala com "20ab" e fala com a vogal como variável ("a + b").
    caso(
        "letras_e_siglas_na_voz",
        com_fala(TipoEtapa::Revisao, "Nos números 20ab, some os dois."),
    );
    caso(
        "letras_e_siglas_na_voz",
        com_fala(TipoEtapa::Revisao, "Some a + b e veja o total."),
    );

    // Observação sem o prefixo.
    let mut a = piloto.clone();
    a.referencias[0].observacao = "A estrutura é de dois tipos de moeda".into();
    caso("referencias_reais_e_da_amostra", a);

    // Referências trocadas por uma questão fora da amostra do tópico.
    let mut a = piloto.clone();
    let mut fora = a.referencias[0].clone();
    (fora.ano, fora.questao, fora.fase) = (2001, Some(99), Some(2));
    a.referencias = vec![fora];
    caso("referencias_reais_e_da_amostra", a);

    // Resposta numérica 1200.
    let mut a = piloto.clone();
    let numerica = a
        .etapas
        .iter_mut()
        .flat_map(|e| e.passos.iter_mut())
        .find_map(|p| match p {
            Passo::Pergunta(q) => match &mut q.resposta {
                Resposta::Numerica(r) => Some(r),
                Resposta::MultiplaEscolha(_) => None,
            },
            _ => None,
        })
        .expect("a piloto tem resposta numérica");
    numerica.valor = inteiro(1200);
    numerica.erros.clear();
    caso("gabaritos_coerentes", a);

    // `escrever` depois da 1ª pergunta da exploração.
    let mut a = piloto.clone();
    etapa_mut(&mut a, TipoEtapa::Exploracao)
        .passos
        .push(Passo::Escrever("q-ancora-1".into()));
    caso("exposicao_antes_das_perguntas", a);

    // Seis itens de variação sobram para a 7ª (a exceção da piloto não vale para outro id).
    let mut a = piloto.clone();
    a.id = "outra-aula".into();
    caso("variacao_no_tamanho_pedido", a);

    let mut esperados_por_caso = Vec::new();
    for (regra, aula, arquivo) in &casos {
        esperados_por_caso.push((*regra, reclamam(aula, arquivo)));
    }
    for (regra, achadas) in &esperados_por_caso {
        // O caso do id trocado também quebra a regra do nome do arquivo e a do mapa: eles são o mesmo defeito.
        let esperado: &[&str] = if *regra == "variacao_no_tamanho_pedido" {
            &[
                "nome_do_arquivo_e_o_id",
                "referencias_reais_e_da_amostra",
                "variacao_no_tamanho_pedido",
            ]
        } else {
            &[*regra]
        };
        assert_eq!(achadas, esperado, "defeito de `{regra}`");
    }

    // Arquivo com outro nome.
    assert_eq!(
        reclamam(&piloto, Path::new("aulas/outro-nome.json")),
        ["nome_do_arquivo_e_o_id"]
    );
}

#[test]
fn auxiliares_de_texto() {
    let textos = |itens: &[&str]| itens.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(juntar(&textos(&["a"]), "e"), "a");
    assert_eq!(juntar(&textos(&["a", "b"]), "e"), "a e b");
    assert_eq!(juntar(&textos(&["a", "b", "c"]), "ou"), "a, b ou c");
    assert_eq!(juntar(&[], "e"), "");
    assert_eq!(lista(&[9], "e"), "9");
    assert_eq!(lista(&[2, 6], "ou"), "2 ou 6");
    assert_eq!(lista(&[3, 4, 6], "e"), "3, 4 e 6");
    assert_eq!(virgulas(&[3, 4, 6]), "3, 4, 6");
    assert_eq!(virgulas(&["a", "b"]), "a, b");
    assert_eq!(unidos(&[2, 3, 7], " × "), "2 × 3 × 7");
    assert_eq!(unidos(&["1 + 2", "3 + 4"], " e "), "1 + 2 e 3 + 4");
    assert_eq!(algarismos(0), [0]);
    assert_eq!(algarismos(907), [9, 0, 7]);
    for n in [0, 7, 907, 123_456] {
        assert_eq!(soma_dos_algarismos(n), algarismos(n).iter().sum::<i64>());
    }
    assert_eq!(soma_dos_algarismos(907), 16);
}

#[test]
fn auxiliares_de_numero() {
    let n = |t: &str| numero_do_texto(t);
    assert_eq!(n("1.075"), Some(inteiro(1075)));
    assert_eq!(n("1.001.000"), Some(inteiro(1_001_000)));
    assert_eq!(n("4,5"), Some(razao(9, 2)));
    assert_eq!(n("−5"), Some(inteiro(-5)));
    assert_eq!(n("7 e 9"), None);
    assert_eq!(com_milhar(999), "999");
    assert_eq!(com_milhar(1075), "1.075");
    assert_eq!(com_milhar(1_001_000), "1.001.000");
    assert_eq!(com_milhar(-2500), "−2.500");
}

#[test]
fn fracoes_exatas_fazem_as_quatro_operacoes() {
    let f = Fr::novo;
    assert_eq!(f(1, 3) + f(1, 4), f(7, 12));
    assert_eq!(f(3, 4) - f(2, 3), f(1, 12));
    assert_eq!(f(2, 3) * f(3, 8), f(1, 4));
    assert_eq!(f(3, 4) / f(3, 8), Fr::de(2));
    assert!(f(5, 9) < f(5, 7));
    assert!(f(4, 7) > f(5, 9));
    assert!(f(-1, 2) < f(-1, 3));
    assert!(f(1, -2) < Fr::de(0));
    assert_eq!(f(6, -8), f(-3, 4));
    assert_eq!(Fr::ler("3,125"), f(25, 8));
    assert_eq!(Fr::ler("9/2"), f(9, 2));
    assert_eq!(f(3, 4).decimal().as_deref(), Some("0,75"));
    assert_eq!(f(7, 2).decimal().as_deref(), Some("3,5"));
    assert_eq!(Fr::de(6).decimal().as_deref(), Some("6"));
    assert_eq!(Fr::de(-6).decimal().as_deref(), Some("−6"));
    assert_eq!(f(-7, 2).decimal().as_deref(), Some("−3,5"));
    assert_eq!(f(1, 3).decimal(), None);
    assert_eq!(f(1, 2000).decimal(), None);
    assert_eq!(f(7, 2).texto(), "7/2");
    assert_eq!(f(-7, 2).texto(), "-7/2");
    assert_eq!(Fr::de(6).texto(), "6");
    assert_eq!(f(6, 8).numero(), razao(3, 4));
    assert_eq!(escrita_decimal(&razao(-7, 2)).as_deref(), Some("−3,5"));
    assert_eq!(escrita_decimal(&inteiro(6)), None);
    // `cita` continua aceitando as duas formas de um não inteiro.
    assert!(cita("dá 4,5 no total", &razao(9, 2)) && cita("dá 9/2 no total", &razao(9, 2)));
}

#[test]
#[should_panic(expected = "não cabe em i64")]
fn fracao_exata_avisa_o_estouro() {
    let _ = Fr::de(i64::MAX) * Fr::de(2);
}

#[test]
#[should_panic(expected = "divisão por zero")]
fn fracao_exata_nao_divide_por_zero() {
    let _ = Fr::de(1) / Fr::de(0);
}

#[test]
#[should_panic(expected = "divisão por zero")]
fn fracao_exata_novo_recusa_denominador_zero() {
    let _ = Fr::novo(1, 0);
}

#[test]
fn permutacoes_enumera_todas_sem_repetir() {
    let p = permutacoes(&[1, 4, 6, 9]);
    assert_eq!(p.len(), 24);
    let distintas: std::collections::BTreeSet<_> = p.iter().cloned().collect();
    assert_eq!(distintas.len(), 24);
    assert_eq!(p[0], [1, 4, 6, 9]);
    assert_eq!(p[23], [9, 6, 4, 1]);
    assert_eq!(permutacoes(&[1, 3, 5, 7, 9]).len(), 120);
    assert_eq!(permutacoes::<i32>(&[]), vec![Vec::<i32>::new()]);
}

#[test]
fn divisores_mdc_e_mmc_conferem_com_a_busca() {
    for a in 1..=60_i64 {
        for b in 1..=60_i64 {
            let maior = (1..=a.min(b)).rev().find(|d| a % d == 0 && b % d == 0);
            assert_eq!(Some(mdc(a, b)), maior, "mdc({a}, {b})");
            let menor = (1..).find(|t| t % a == 0 && t % b == 0);
            assert_eq!(Some(mmc(a, b)), menor, "mmc({a}, {b})");
        }
    }
    for n in 1..=60_i64 {
        let busca: Vec<i64> = (1..=n).filter(|d| n % d == 0).collect();
        assert_eq!(divisores(n), busca, "divisores({n})");
    }
    for n in 2..=60_i64 {
        let fatores = fatoracao(n);
        assert_eq!(
            fatores.iter().product::<i64>(),
            n,
            "produto de fatoracao({n})"
        );
        assert!(fatores.windows(2).all(|w| w[0] <= w[1]), "ordem de {n}");
        assert!(
            fatores.iter().all(|&p| divisores(p).len() == 2),
            "primos de {n}"
        );
    }
}

#[test]
fn tuplas_e_combinacoes_contam_certo() {
    let t = tuplas(&[5, 3, 2]);
    assert_eq!(t.len(), 30);
    let distintas: std::collections::BTreeSet<_> = t.iter().cloned().collect();
    assert_eq!(distintas.len(), 30);
    assert!(
        t.iter()
            .all(|x| x.len() == 3 && x[0] < 5 && x[1] < 3 && x[2] < 2)
    );
    assert_eq!(t[0], [0, 0, 0]);
    assert_eq!(t[29], [4, 2, 1]);
    assert!(t.windows(2).all(|w| w[0] < w[1]), "ordem lexicográfica");
    assert_eq!(tuplas(&[]), vec![Vec::<usize>::new()]);

    let itens = [1, 2, 3, 4, 5, 6];
    for (k, esperado) in [1, 6, 15, 20, 15, 6, 1].into_iter().enumerate() {
        let c = combinacoes(&itens, k);
        assert_eq!(c.len(), esperado, "C(6, {k})");
        let distintas: std::collections::BTreeSet<_> = c.iter().cloned().collect();
        assert_eq!(distintas.len(), esperado, "repetiu em C(6, {k})");
        assert!(
            c.iter()
                .all(|x| x.len() == k && x.windows(2).all(|w| w[0] < w[1]))
        );
    }

    // Bordas: k maior que n não tem escolha; zero itens e k = 0 tem a escolha vazia.
    assert!(combinacoes(&[1, 2], 3).is_empty());
    assert_eq!(combinacoes::<i32>(&[], 0), [Vec::<i32>::new()]);
    // C(n, k) é o número de tuplas de n posições 0/1 com soma k (escolhe-se quais posições valem 1).
    for n in 0..=7usize {
        let itens: Vec<usize> = (0..n).collect();
        for k in 0..=n {
            let com_soma_k = tuplas(&vec![2; n])
                .iter()
                .filter(|t| t.iter().sum::<usize>() == k)
                .count();
            assert_eq!(combinacoes(&itens, k).len(), com_soma_k, "C({n}, {k})");
        }
    }
}

#[test]
fn so_um_devolve_o_unico_elemento() {
    assert_eq!(so_um(vec![7]), 7);
}

#[test]
#[should_panic(expected = "esperava uma só solução")]
fn so_um_entra_em_panico_sem_solucao() {
    so_um::<i32>(vec![]);
}

#[test]
#[should_panic(expected = "esperava uma só solução")]
fn so_um_entra_em_panico_com_duas_solucoes() {
    so_um(vec![1, 2]);
}

/// Os auxiliares de falas: por etapa, da aula inteira, da revisão e da exposição, e o filtro que só deixa passar `Fala`.
#[test]
fn falas_por_etapa_e_da_aula() {
    let valida = aula_do_curso("galinhas-e-coelhos");
    let aula = valida.aula();
    let por_etapa: Vec<&str> = aula
        .etapas
        .iter()
        .flat_map(|e| falas_da_etapa(aula, e.etapa))
        .collect();
    let todas = falas_da_aula(aula);
    assert_eq!(todas, por_etapa);
    let total = aula
        .passos()
        .filter(|(.., p)| matches!(p, Passo::Fala(_)))
        .count();
    assert_eq!(todas.len(), total);
    assert!(total > 0);

    assert_eq!(
        falas_da_revisao(aula),
        falas_da_etapa(aula, TipoEtapa::Revisao)
    );
    let exposicao = falas_da_exposicao(aula);
    let exploracao = falas_da_etapa(aula, TipoEtapa::Exploracao);
    assert!(exposicao.len() >= EXPOSICAO_FALAS_MIN);
    assert_eq!(exposicao, exploracao[..exposicao.len()]);
    // O tamanho exato, contado por outro caminho: as falas que vêm antes da 1ª pergunta da exploração.
    let passos = passos_da_etapa(aula, TipoEtapa::Exploracao);
    let corte = passos
        .iter()
        .position(|p| matches!(p, Passo::Pergunta(_)))
        .expect("a exploração tem pergunta");
    let esperado = passos[..corte]
        .iter()
        .filter(|p| matches!(p, Passo::Fala(_)))
        .count();
    assert_eq!(exposicao.len(), esperado);

    assert_eq!(
        falas_dos_passos(&[
            Passo::Fala("a".into()),
            Passo::Escrever("q".into()),
            Passo::Fala("b".into()),
        ]),
        ["a", "b"]
    );
    assert!(falas_dos_passos(&[] as &[Passo]).is_empty());
}

#[test]
#[should_panic(expected = "não tem a etapa")]
fn etapa_mut_sem_a_etapa() {
    let mut a = aula_do_curso("galinhas-e-coelhos").aula().clone();
    a.etapas.retain(|e| e.etapa != TipoEtapa::Revisao);
    etapa_mut(&mut a, TipoEtapa::Revisao);
}

/// Um trecho vazio está em qualquer explicação: conferi-lo não prova nada, então os auxiliares recusam.
#[test]
#[should_panic(expected = "trecho vazio")]
fn confere_explicacao_com_trecho_vazio() {
    let valida = aula_do_curso("galinhas-e-coelhos");
    let aula = valida.aula();
    let id = primeira_pergunta(aula);
    confere_explicacao(aula, id, juntar(&[], "e"));
}

#[test]
#[should_panic(expected = "trecho vazio")]
fn confere_explicacao_da_com_espacos() {
    let valida = aula_do_curso("galinhas-e-coelhos");
    let aula = valida.aula();
    let id = primeira_pergunta(aula);
    confere_explicacao_da(perguntas_por_id(aula)[id], "  ");
}

#[test]
#[should_panic(expected = "trecho vazio")]
fn confere_pecas_da_revisao_com_trecho_vazio() {
    confere_pecas_da_revisao(aula_do_curso("galinhas-e-coelhos").aula(), "");
}

/// O id de uma pergunta real da piloto.
fn primeira_pergunta(aula: &Aula) -> &str {
    perguntas_por_id(aula)
        .keys()
        .next()
        .copied()
        .expect("a piloto tem perguntas")
}

/// `soma_de` soma o valor uma vez por vez, com frações exatas.
#[test]
fn soma_de_soma_vez_por_vez() {
    assert_eq!(soma_de(Fr::novo(1, 3), 3), Fr::de(1));
    assert_eq!(soma_de(Fr::de(7), 0), Fr::de(0));
    assert_eq!(soma_de(Fr::novo(5, 2), 4), Fr::de(10));
}

#[test]
#[should_panic(expected = "não tem a etapa")]
fn passos_da_etapa_sem_a_etapa() {
    let mut a = aula_do_curso("galinhas-e-coelhos").aula().clone();
    a.etapas.retain(|e| e.etapa != TipoEtapa::Revisao);
    passos_da_etapa(&a, TipoEtapa::Revisao);
}

/// `exato` guarda o caso em `Fr` ou em `Numero` sem arredondar, e `erros_da_tabela` pega só os itens com erro, na ordem.
#[test]
fn exato_e_erros_da_tabela() {
    assert_eq!(
        erros_da_tabela(&[("a", 1, Some("e-x")), ("b", 2, None), ("c", 3, Some("e-y"))]),
        [("e-x".to_string(), None), ("e-y".to_string(), None)]
    );
    assert!(erros_da_tabela(&[("a".to_string(), (), None::<&str>)]).is_empty());

    let nenhum = |_: &()| vec![];
    let f: Caso<(), Fr> = exato(Fr::novo(9, 2), Fr::novo(18, 4), &[("e-t", Fr::novo(7, 2))]);
    let n: Caso<(), Numero> = exato(Fr::novo(9, 2), Fr::novo(18, 4), &[("e-t", Fr::novo(7, 2))]);
    let esperado = [("e-t".to_string(), Some(razao(7, 2)))];
    assert_eq!(erros_do_caso(&f, &nenhum), esperado);
    assert_eq!(erros_do_caso(&n, &nenhum), esperado);
    let Caso::Num { valor, metodo, .. } = n else {
        panic!("`exato` devolve `Caso::Num`");
    };
    assert_eq!((valor, metodo), (razao(9, 2), razao(9, 2)));
    assert_eq!(Numero::from(Fr::novo(6, 4)), razao(3, 2));
}

/// O caminho dos valores não inteiros (`Caso<_, Numero>`): a explicação cita fração e decimal, e os erros da tabela
/// saem como números exatos, sem truncar.
#[test]
fn caminho_dos_numeros_nao_inteiros() {
    let meio = razao(9, 2);
    assert!(cita("A resposta é 9/2.", &meio));
    assert!(cita("A resposta é 4,5.", &meio));
    assert!(!cita("A resposta é 4.", &meio));
    assert!(!cita("A resposta é 5.", &meio));
    assert!(cita("Deu −1,25 no fim.", &razao(-5, 4)));

    let nenhum = |_: &()| vec![];
    let num: Caso<(), _> = Caso::Num {
        valor: meio,
        metodo: meio,
        erros: vec![("e-truncou", inteiro(4)), ("e-fracao", razao(7, 2))],
    };
    assert_eq!(
        erros_do_caso(&num, &nenhum),
        [
            ("e-fracao".to_string(), Some(razao(7, 2))),
            ("e-truncou".to_string(), Some(inteiro(4))),
        ]
    );
    let alts: Caso<(), _> = Caso::Alts {
        valor: meio,
        metodo: meio,
        alternativas: vec![
            (inteiro(4), Some("e-truncou")),
            (meio, None),
            (razao(5, 2), None),
        ],
    };
    assert_eq!(
        erros_do_caso(&alts, &nenhum),
        [("e-truncou".to_string(), Some(inteiro(4)))]
    );
    // 9/2 e 4,5 são o mesmo número: nenhum truncamento entre o valor da tabela e o do JSON.
    assert_eq!(
        erros_com_valor(&[("e-a", razao(9, 2))]),
        [("e-a".to_string(), numero_do_texto("4,5"))]
    );
    assert_eq!(
        erros_das_alternativas(&[(razao(9, 2), Some("e-a")), (inteiro(4), None)]),
        [("e-a".to_string(), numero_do_texto("4,5"))]
    );
    // O mesmo auxiliar com inteiros dá o mesmo formato.
    assert_eq!(
        erros_das_alternativas(&[(7_i64, Some("e-a"))]),
        erros_com_valor(&[("e-a", 7_i64)])
    );
    let conta: Caso<(), i64> = Caso::Conta {
        valor: 1,
        metodo: 1,
    };
    assert!(erros_do_caso(&conta, &nenhum).is_empty());
}
