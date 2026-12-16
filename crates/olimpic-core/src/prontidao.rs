//! O painel de prontidão: por prova-alvo, só números medidos, **sem nota única**. O produto mede e mostra a prontidão,
//! sem prometer resultado: nenhuma conta aqui prevê nota ou medalha. Só calcula, sobre o que recebe (a tela passa os
//! dados do aluno em foco); a aba "Prontidão" da tela de estudo desenha a [`VisaoProntidao`]: um cartão por prova, com
//! a barra da cobertura e as linhas.
//!
//! # Decisões (fonte única; os planos e as telas só citam estes números)
//!
//! 1. **Cobertura:** `questoes` é a soma de `MapaValido::peso(t, prova).questoes` dos tópicos dominados
//!    ([`ProgressoDaTrilha::topicos_dominados`]) e `total` é o total de questões classificadas da prova: quanto da
//!    amostra da prova os tópicos dominados cobrem.
//! 2. **Simulados:** um item por estilo da prova, na ordem de [`FORMATOS_OFICIAIS`] (a OBMEP tem 1ª e 2ª fase). Só
//!    conta o registro do histórico com origem `Simulado` e o estilo igual; treino não conta. Mostra o último (o de
//!    registro mais recente) e a média **simples** dos percentuais dos `min(3, s)` últimos, em décimos de ponto
//!    percentual (`nota / nota_máxima`; nota negativa vale 0; a média é [`media_decimos`] sobre os percentuais já em
//!    décimos). A tela passa só os registros do aluno em foco (`HistoricoDeProvas::do_aluno`).
//! 3. **Reforçar:** até 3 tópicos **não dominados** com ao menos 1 questão na prova, do maior para o menor número de
//!    questões; o empate fica na ordem de ensino.
//! 4. **Próximo passo:** **um**, por prioridade fixa. (1) Há página vencida no caderno de erros: revisar (metodologia
//!    6.2: antes da prova, a revisão começa pelo caderno); com 1 página vencida o texto fica no singular, com mais de
//!    uma, no plural. (2) Senão, o tópico de maior peso nesta prova, não dominado,
//!    cuja próxima aula (a 1ª ainda não dominada dele) está liberada; aula bloqueada (por pré-requisito ou
//!    pela anterior) não serve, e o passo cai para o tópico seguinte em peso. (3) Senão, o 1º estilo da prova sem simulado.
//!    (4) Senão, outro simulado para comparar com a média.
//! 5. **Aviso:** todo cartão leva [`AVISO_PRONTIDAO`]: a medida mostra o preparo de hoje e não garante medalha.
//!
//! Tempo entra de fora (`hoje`, só para o caderno); nada aqui sorteia.

use std::collections::BTreeMap;

use crate::aula::Numero;
use crate::banco::{Estilo, FORMATOS_OFICIAIS};
use crate::caderno::{CadernoErros, Origem};
use crate::curriculo::pesos::{Peso, formatar_decimos, media_decimos, razao_decimos};
use crate::curriculo::{MapaValido, Topico};
use crate::data::Data;
use crate::historico::{HistoricoDeProvas, RegistroDeProva};
use crate::identidade::{PROVAS_ALVO, ProvaAlvo};
use crate::prova::nota::texto_da_nota;
use crate::trilha::{Progresso, ProgressoDaTrilha, SituacaoDaAula, Trilha};

/// O título da aba.
pub const TITULO_PRONTIDAO: &str = "Prontidão por prova";
/// O aviso de todo cartão (decisão 5).
pub const AVISO_PRONTIDAO: &str =
    "Estas medidas mostram o preparo de hoje; nenhuma delas garante medalha.";
/// Quantos simulados entram na média (decisão 2).
pub const SIMULADOS_NA_MEDIA: usize = 3;
/// Quantos tópicos a reforçar o cartão lista (decisão 3).
pub const TOPICOS_A_REFORCAR: usize = 3;
/// A linha de reforço sem tópico faltando.
pub const NADA_A_REFORCAR: &str = "Todos os tópicos cobrados nesta prova estão dominados.";

/// O resultado de um simulado, já em décimos de ponto percentual.
#[derive(Debug, Clone, PartialEq)]
pub struct NotaDeSimulado {
    pub data: Data,
    pub nota: Numero,
    pub nota_maxima: Numero,
    /// `nota / nota_maxima` em décimos de ponto percentual (nota negativa vale 0).
    pub decimos: u32,
}

/// Os simulados de um estilo da prova (decisão 2).
#[derive(Debug, Clone, PartialEq)]
pub struct SimuladosDoEstilo {
    pub estilo: Estilo,
    /// Quantos simulados desse estilo o histórico tem.
    pub feitos: u32,
    /// O de registro mais recente; `None` sem nenhum.
    pub ultimo: Option<NotaDeSimulado>,
    /// Quantos simulados entraram na média: `min(3, feitos)`.
    pub na_media: u32,
    /// A média simples dos percentuais dos `na_media` últimos; `None` sem nenhum.
    pub media_decimos: Option<u32>,
}

/// Um tópico não dominado que pesa na prova (decisão 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicoAReforcar {
    pub topico: String,
    pub peso: Peso,
}

/// O único próximo passo de um cartão (decisão 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProximoPasso {
    /// Há páginas vencidas no caderno de erros.
    RevisarCaderno { vencidas: u32 },
    /// O tópico de maior peso ainda não dominado, na aula que a trilha libera nele.
    EstudarTopico {
        topico: String,
        peso: Peso,
        aula: String,
    },
    /// Um estilo da prova ainda sem simulado.
    FazerSimulado { estilo: Estilo },
    /// Tudo coberto: outro simulado, para comparar com a média.
    OutroSimulado,
}

/// A prontidão para uma prova-alvo.
#[derive(Debug, Clone, PartialEq)]
pub struct ProntidaoDaProva {
    pub prova: &'static ProvaAlvo,
    /// Decisão 1.
    pub cobertura: Peso,
    /// Decisão 2: um item por estilo da prova.
    pub simulados: Vec<SimuladosDoEstilo>,
    /// Decisão 3.
    pub reforcar: Vec<TopicoAReforcar>,
    /// Decisão 4.
    pub proximo_passo: ProximoPasso,
}

/// `nota / nota_maxima` em décimos de ponto percentual: `(a/b) / (c/d) = a·d / (b·c)`, exato; nota negativa ou
/// máxima não positiva vale 0.
fn percentual_da_nota(nota: &Numero, maxima: &Numero) -> u32 {
    let num = i128::from(nota.numerador()) * i128::from(maxima.denominador());
    let den = i128::from(nota.denominador()) * i128::from(maxima.numerador());
    if num <= 0 || den <= 0 {
        return 0;
    }
    let cabe = |x: i128| u64::try_from(x).unwrap_or(u64::MAX);
    razao_decimos(cabe(num), cabe(den))
}

fn simulados_do_estilo(historico: &HistoricoDeProvas, estilo: Estilo) -> SimuladosDoEstilo {
    let feitos: Vec<&RegistroDeProva> = historico
        .provas()
        .iter()
        .filter(|r| r.origem == Origem::Simulado && r.estilo == estilo)
        .collect();
    let decimos = |r: &RegistroDeProva| percentual_da_nota(&r.nota, &r.nota_maxima);
    let ultimos = &feitos[feitos.len().saturating_sub(SIMULADOS_NA_MEDIA)..];
    let fracoes: Vec<(u32, u32)> = ultimos.iter().map(|r| (decimos(r), 1000)).collect();
    SimuladosDoEstilo {
        estilo,
        feitos: feitos.len() as u32,
        ultimo: feitos.last().map(|r| NotaDeSimulado {
            data: r.data,
            nota: r.nota,
            nota_maxima: r.nota_maxima,
            decimos: decimos(r),
        }),
        na_media: ultimos.len() as u32,
        media_decimos: (!ultimos.is_empty()).then(|| media_decimos(&fracoes)),
    }
}

/// Os tópicos não dominados com peso na prova: do maior para o menor número de questões; o empate fica na ordem de
/// ensino (a ordenação é estável).
fn faltantes_por_peso<'m>(
    mapa: &'m MapaValido,
    progresso: &ProgressoDaTrilha,
    prova: &ProvaAlvo,
) -> Vec<(&'m Topico, Peso)> {
    let mut faltantes: Vec<(&Topico, Peso)> = mapa
        .ordem_de_ensino()
        .into_iter()
        .filter(|t| !progresso.topico_dominado(t))
        .map(|t| (t, mapa.peso(&t.id, prova.nome)))
        .filter(|(_, p)| p.questoes > 0)
        .collect();
    faltantes.sort_by_key(|(_, p)| std::cmp::Reverse(p.questoes));
    faltantes
}

/// A próxima aula do tópico (a 1ª não dominada dele), se a trilha a libera.
fn aula_liberada<'m>(
    progresso: &ProgressoDaTrilha,
    mapa: &MapaValido,
    topico: &'m Topico,
) -> Option<&'m str> {
    let aula = topico.aulas.iter().find(|a| !progresso.aula_dominada(a))?;
    matches!(
        progresso.situacao(mapa, aula),
        Some(SituacaoDaAula::Liberada { .. })
    )
    .then_some(aula.as_str())
}

/// A prontidão de cada prova-alvo, na ordem de [`PROVAS_ALVO`]. Puro: tudo vem dos argumentos.
pub fn prontidao(
    mapa: &MapaValido,
    trilha: &Trilha,
    historico: &HistoricoDeProvas,
    caderno: &CadernoErros,
    hoje: Data,
) -> Vec<ProntidaoDaProva> {
    let progresso = trilha.progresso();
    let dominados = progresso.topicos_dominados(mapa);
    let vencidas = caderno.vencidas(hoje).count() as u32;
    PROVAS_ALVO
        .iter()
        .map(|prova| {
            let total = mapa.total_da_prova(prova.nome);
            let questoes = dominados
                .iter()
                .map(|t| mapa.peso(&t.id, prova.nome).questoes)
                .sum();
            let simulados: Vec<SimuladosDoEstilo> = FORMATOS_OFICIAIS
                .iter()
                .filter(|f| f.prova == prova.nome)
                .map(|f| simulados_do_estilo(historico, f.estilo))
                .collect();
            let faltantes = faltantes_por_peso(mapa, progresso, prova);
            let proximo_passo = if vencidas > 0 {
                ProximoPasso::RevisarCaderno { vencidas }
            } else if let Some((t, peso, aula)) = faltantes
                .iter()
                .find_map(|(t, p)| aula_liberada(progresso, mapa, t).map(|a| (t, *p, a)))
            {
                ProximoPasso::EstudarTopico {
                    topico: t.id.clone(),
                    peso,
                    aula: aula.to_owned(),
                }
            } else if let Some(s) = simulados.iter().find(|s| s.feitos == 0) {
                ProximoPasso::FazerSimulado { estilo: s.estilo }
            } else {
                ProximoPasso::OutroSimulado
            };
            ProntidaoDaProva {
                prova,
                cobertura: Peso { questoes, total },
                simulados,
                reforcar: faltantes
                    .iter()
                    .take(TOPICOS_A_REFORCAR)
                    .map(|(t, p)| TopicoAReforcar {
                        topico: t.id.clone(),
                        peso: *p,
                    })
                    .collect(),
                proximo_passo,
            }
        })
        .collect()
}

/// O painel para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoProntidao {
    pub titulo: &'static str,
    pub aviso: &'static str,
    /// Um cartão por prova-alvo, na ordem de [`PROVAS_ALVO`].
    pub cartoes: Vec<CartaoDaProva>,
}

/// O cartão de uma prova: o título e as linhas (domínio, um por estilo, reforçar, próximo passo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartaoDaProva {
    /// `ProvaAlvo::rotulo`, como `"OBMEP — Nível 1"`.
    pub titulo: String,
    /// A cobertura da decisão 1 como progresso: `feitos` são as questões da amostra que os tópicos dominados cobrem e
    /// `total` o total classificado da prova. É a barra do cartão, e a 1ª linha (o rótulo da barra) diz a mesma conta.
    pub cobertura: Progresso,
    pub linhas: Vec<String>,
}

fn linha_do_estilo(s: &SimuladosDoEstilo) -> String {
    let rotulo = s.estilo.formato().rotulo;
    let Some(u) = &s.ultimo else {
        return format!("{rotulo}: nenhum simulado feito ainda.");
    };
    let nota = format!(
        "nota {} de {} ({})",
        texto_da_nota(&u.nota),
        texto_da_nota(&u.nota_maxima),
        formatar_decimos(u.decimos)
    );
    match s.media_decimos {
        Some(media) if s.feitos > 1 => format!(
            "{rotulo}: {} simulados feitos; o último em {}, {nota}; média dos {} últimos: {}.",
            s.feitos,
            u.data,
            s.na_media,
            formatar_decimos(media)
        ),
        _ => format!("{rotulo}: 1 simulado feito, em {}: {nota}.", u.data),
    }
}

fn linha_do_proximo_passo(
    passo: &ProximoPasso,
    mapa: &MapaValido,
    titulos: &BTreeMap<String, String>,
) -> String {
    match passo {
        ProximoPasso::RevisarCaderno { vencidas: 1 } => {
            "Próximo passo: revise a questão do caderno de erros marcada para hoje.".to_owned()
        }
        ProximoPasso::RevisarCaderno { vencidas } => format!(
            "Próximo passo: revise as {vencidas} questões do caderno de erros marcadas para hoje."
        ),
        ProximoPasso::EstudarTopico { topico, peso, aula } => format!(
            "Próximo passo: estude {} ({} das questões desta prova) na aula “{}”.",
            mapa.nome_do_topico(topico),
            formatar_decimos(peso.decimos()),
            titulos.get(aula).map_or(aula.as_str(), String::as_str)
        ),
        ProximoPasso::FazerSimulado { estilo } => {
            format!(
                "Próximo passo: faça o simulado {}.",
                estilo.formato().rotulo
            )
        }
        ProximoPasso::OutroSimulado => {
            "Próximo passo: faça outro simulado e compare com a média.".to_owned()
        }
    }
}

fn cartao(
    p: &ProntidaoDaProva,
    mapa: &MapaValido,
    titulos: &BTreeMap<String, String>,
) -> CartaoDaProva {
    let mut linhas = vec![format!(
        "Domínio: os tópicos dominados cobrem {} das questões da amostra ({} de {}).",
        formatar_decimos(p.cobertura.decimos()),
        p.cobertura.questoes,
        p.cobertura.total
    )];
    linhas.extend(p.simulados.iter().map(linha_do_estilo));
    linhas.push(if p.reforcar.is_empty() {
        NADA_A_REFORCAR.to_owned()
    } else {
        let itens: Vec<String> = p
            .reforcar
            .iter()
            .map(|t| {
                format!(
                    "{} ({})",
                    mapa.nome_do_topico(&t.topico),
                    formatar_decimos(t.peso.decimos())
                )
            })
            .collect();
        format!("Pesam mais e ainda faltam: {}.", itens.join(", "))
    });
    linhas.push(linha_do_proximo_passo(&p.proximo_passo, mapa, titulos));
    CartaoDaProva {
        titulo: p.prova.rotulo(),
        cobertura: Progresso {
            feitos: p.cobertura.questoes,
            total: p.cobertura.total,
        },
        linhas,
    }
}

/// O painel para a tela. `titulos` é o id da aula → título (ver `catalogo::titulos_das_aulas`); sem título, o id.
pub fn visao(
    p: &[ProntidaoDaProva],
    mapa: &MapaValido,
    titulos: &BTreeMap<String, String>,
) -> VisaoProntidao {
    VisaoProntidao {
        titulo: TITULO_PRONTIDAO,
        aviso: AVISO_PRONTIDAO,
        cartoes: p.iter().map(|c| cartao(c, mapa, titulos)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caderno::NovoErro;
    use crate::curriculo::Classificacao;
    use crate::motor::atendimento::Dominio;
    use crate::prova::MotivoEntrega;
    use crate::teste_aux::{concluida, dia, mapa_minimo};

    fn registro(
        estilo: Estilo,
        origem: Origem,
        d: u8,
        nota: Numero,
        maxima: i64,
    ) -> RegistroDeProva {
        RegistroDeProva {
            aluno: "Ana".into(),
            aluno_id: None,
            data: dia(d),
            origem,
            estilo,
            lista: None,
            titulo: "Prova".into(),
            topico: None,
            questoes: vec![],
            nota,
            nota_maxima: Numero::inteiro(maxima).expect("número"),
            segundos_usados: 600,
            motivo: MotivoEntrega::Entregue,
            pausas: 0,
            por_topico: vec![],
            pendentes: 0,
        }
    }

    fn simulado(estilo: Estilo, d: u8, nota: i64, maxima: i64) -> RegistroDeProva {
        let nota = Numero::inteiro(nota).expect("número");
        registro(estilo, Origem::Simulado, d, nota, maxima)
    }

    fn historico(registros: Vec<RegistroDeProva>) -> HistoricoDeProvas {
        let mut h = HistoricoDeProvas::default();
        registros.into_iter().for_each(|r| h.registrar(r));
        h
    }

    /// Uma trilha com `aula-a` dominada.
    fn trilha_com_a_dominada() -> Trilha {
        let mut t = Trilha::default();
        t.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        t
    }

    fn caderno_com_uma_vencida() -> CadernoErros {
        let mut c = CadernoErros::default();
        c.registrar_erro(
            NovoErro {
                aluno: "Ana".into(),
                aula_id: "aula-a".into(),
                pergunta_id: "p1".into(),
                ..NovoErro::default()
            },
            dia(5),
        );
        c
    }

    fn calcular(
        trilha: &Trilha,
        historico: &HistoricoDeProvas,
        caderno: &CadernoErros,
    ) -> Vec<ProntidaoDaProva> {
        prontidao(&mapa_minimo(), trilha, historico, caderno, dia(6))
    }

    fn sem_nada() -> Vec<ProntidaoDaProva> {
        calcular(
            &Trilha::default(),
            &HistoricoDeProvas::default(),
            &CadernoErros::default(),
        )
    }

    fn titulos() -> BTreeMap<String, String> {
        BTreeMap::from([("aula-a".to_owned(), "Aula A".to_owned())])
    }

    #[test]
    fn cobertura_soma_os_dominados() {
        let mapa = mapa_minimo();
        let antes = sem_nada();
        assert!(antes.iter().all(|p| p.cobertura.questoes == 0));
        let depois = calcular(
            &trilha_com_a_dominada(),
            &HistoricoDeProvas::default(),
            &CadernoErros::default(),
        );
        assert_eq!(depois[0].prova.nome, "OBMEP");
        assert_eq!(depois[0].cobertura, mapa.peso("topico-a", "OBMEP"));
        assert_eq!(
            depois[0].cobertura,
            Peso {
                questoes: 2,
                total: 2
            }
        );
        // Na OBM o tópico A tem 1 das 2 questões da amostra.
        assert_eq!(
            depois[2].cobertura,
            Peso {
                questoes: 1,
                total: 2
            }
        );
    }

    #[test]
    fn cobertura_do_cartao_e_a_da_prontidao() {
        let mapa = mapa_minimo();
        let prontidoes = calcular(
            &trilha_com_a_dominada(),
            &HistoricoDeProvas::default(),
            &CadernoErros::default(),
        );
        let v = visao(&prontidoes, &mapa, &titulos());
        for (cartao, p) in v.cartoes.iter().zip(&prontidoes) {
            assert_eq!(cartao.cobertura.feitos, p.cobertura.questoes);
            assert_eq!(cartao.cobertura.total, p.cobertura.total);
        }
        // OBMEP 2 de 2 (cheia) e OBM 1 de 2 (metade).
        assert_eq!(v.cartoes[0].cobertura.fracao(), 1.0);
        assert_eq!(v.cartoes[2].cobertura.fracao(), 0.5);
        // A barra e a 1ª linha saem do mesmo número.
        assert!(v.cartoes[2].linhas[0].contains("(1 de 2)"));
    }

    #[test]
    fn simulados_por_estilo_so_simulado() {
        let h = historico(vec![
            registro(
                Estilo::ObmepF1,
                Origem::Treino,
                3,
                Numero::inteiro(20).unwrap(),
                20,
            ),
            simulado(Estilo::ObmepF1, 4, 10, 20),
        ]);
        let p = calcular(&Trilha::default(), &h, &CadernoErros::default());
        let estilos: Vec<Estilo> = p[0].simulados.iter().map(|s| s.estilo).collect();
        assert_eq!(estilos, [Estilo::ObmepF1, Estilo::ObmepF2]);
        // O treino não conta: só o simulado de 10 de 20.
        let f1 = &p[0].simulados[0];
        assert_eq!(f1.feitos, 1);
        assert_eq!(f1.ultimo.as_ref().map(|u| u.decimos), Some(500));
        assert_eq!(p[0].simulados[1].feitos, 0);
        assert_eq!(p[0].simulados[1].ultimo, None);
        assert_eq!(p[0].simulados[1].media_decimos, None);
        // Um simulado de outro estilo não entra no cartão da OBMEP.
        let outros: Vec<usize> = p.iter().map(|c| c.simulados.len()).collect();
        assert_eq!(outros, [2, 1, 1, 1]);
        assert!(p[1..].iter().all(|c| c.simulados[0].feitos == 0));
    }

    #[test]
    fn media_dos_3_ultimos() {
        let h = historico(vec![
            simulado(Estilo::Obm, 1, 10, 20),
            simulado(Estilo::Obm, 2, 12, 20),
            simulado(Estilo::Obm, 3, 14, 20),
            simulado(Estilo::Obm, 4, 16, 20),
        ]);
        let p = calcular(&Trilha::default(), &h, &CadernoErros::default());
        let s = &p[2].simulados[0];
        assert_eq!((s.feitos, s.na_media), (4, 3));
        assert_eq!(
            s.ultimo.as_ref().map(|u| (u.data, u.decimos)),
            Some((dia(4), 800))
        );
        // (60 + 70 + 80) / 3 = 70,0%; o simulado de 50% ficou de fora.
        assert_eq!(s.media_decimos, Some(700));
        let v = visao(&p, &mapa_minimo(), &titulos());
        assert_eq!(
            v.cartoes[2].linhas[1],
            "OBM — Nível 1: 4 simulados feitos; o último em 04/12/2026, nota 16 de 20 (80,0%); \
             média dos 3 últimos: 70,0%."
        );
    }

    #[test]
    fn media_e_simples_e_nao_ponderada_pelas_notas_maximas() {
        // 10 de 20 (50,0%) e 30 de 40 (75,0%): a média simples é 62,5%; a ponderada (40 de 60) daria 66,7%.
        let h = historico(vec![
            simulado(Estilo::Obm, 1, 10, 20),
            simulado(Estilo::Obm, 2, 30, 40),
        ]);
        let p = calcular(&Trilha::default(), &h, &CadernoErros::default());
        let s = &p[2].simulados[0];
        assert_eq!((s.feitos, s.na_media), (2, 2));
        assert_eq!(s.media_decimos, Some(625));
        let v = visao(&p, &mapa_minimo(), &titulos());
        assert_eq!(
            v.cartoes[2].linhas[1],
            "OBM — Nível 1: 2 simulados feitos; o último em 02/12/2026, nota 30 de 40 (75,0%); \
             média dos 2 últimos: 62,5%."
        );
    }

    #[test]
    fn nota_fracionaria_exata() {
        let nota = Numero::fracao(141, 2).unwrap();
        let h = historico(vec![registro(Estilo::Opm, Origem::Simulado, 4, nota, 250)]);
        let p = calcular(&Trilha::default(), &h, &CadernoErros::default());
        assert_eq!(
            p[3].simulados[0].ultimo.as_ref().map(|u| u.decimos),
            Some(282)
        );
        let v = visao(&p, &mapa_minimo(), &titulos());
        assert_eq!(
            v.cartoes[3].linhas[1],
            "OPM — 6º e 7º anos: 1 simulado feito, em 04/12/2026: nota 70,5 de 250 (28,2%)."
        );
        // Nota negativa vale 0.
        let negativa = Numero::inteiro(-3).unwrap();
        assert_eq!(
            percentual_da_nota(&negativa, &Numero::inteiro(20).unwrap()),
            0
        );
    }

    /// A fixture com 4 tópicos pesando na 1ª fase da OBMEP (7 questões): D 3, B 2, A 1 e E 1.
    fn mapa_com_4_topicos_na_obmep() -> MapaValido {
        let mut dados = mapa_minimo().mapa().clone();
        for id in ["topico-d", "topico-e"] {
            let mut t = dados.topicos[1].clone();
            t.id = id.into();
            t.nome = format!("Tópico {}", id.to_uppercase().replace("TOPICO-", ""));
            dados.topicos.push(t);
            dados.blocos[1].topicos.push(id.into());
        }
        dados.fontes[0].questoes = 7;
        dados.classificacao.retain(|c| c.fonte != "obmep-2025-f1");
        for (q, t) in [
            (1, "a"),
            (2, "b"),
            (3, "b"),
            (4, "d"),
            (5, "d"),
            (6, "d"),
            (7, "e"),
        ] {
            dados.classificacao.push(Classificacao {
                fonte: "obmep-2025-f1".into(),
                questao: q,
                topico: format!("topico-{t}"),
            });
        }
        MapaValido::novo(dados).expect("fixture com 4 tópicos na OBMEP")
    }

    #[test]
    fn reforcar_ate_3_por_peso_e_ordem() {
        let mapa = mapa_com_4_topicos_na_obmep();
        let p = prontidao(
            &mapa,
            &Trilha::default(),
            &HistoricoDeProvas::default(),
            &CadernoErros::default(),
            dia(6),
        );
        let ids: Vec<&str> = p[0].reforcar.iter().map(|t| t.topico.as_str()).collect();
        // D (3), B (2) e A (1); E também tem 1, mas A vem antes na ordem de ensino.
        assert_eq!(ids, ["topico-d", "topico-b", "topico-a"]);
        assert_eq!(
            p[0].reforcar[0].peso,
            Peso {
                questoes: 3,
                total: 7
            }
        );
        // Tópico sem questão na prova não entra: na OPM só A e B pesam.
        let opm: Vec<&str> = p[3].reforcar.iter().map(|t| t.topico.as_str()).collect();
        assert_eq!(opm, ["topico-a", "topico-b"]);
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(
            v.cartoes[0].linhas[3],
            "Pesam mais e ainda faltam: Tópico D (42,9%), Tópico B (28,6%), Tópico A (14,3%)."
        );
    }

    #[test]
    fn nada_a_reforcar_com_tudo_dominado() {
        // Sem questão do tópico B na amostra (só evidência), dominar o A deixa a OBM sem o que reforçar.
        let mut dados = mapa_minimo().mapa().clone();
        let mut evidencias = dados.topicos[2].evidencias.clone();
        evidencias[0].id = "ev-obm-2019-q4".into();
        dados.topicos[1].evidencias = evidencias;
        for c in &mut dados.classificacao {
            c.topico = "topico-a".into();
        }
        let mapa = MapaValido::novo(dados).expect("mapa sem questão do tópico B");
        let p = prontidao(
            &mapa,
            &trilha_com_a_dominada(),
            &HistoricoDeProvas::default(),
            &CadernoErros::default(),
            dia(6),
        );
        assert!(p[2].reforcar.is_empty());
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(v.cartoes[2].linhas[2], NADA_A_REFORCAR);
    }

    #[test]
    fn proximo_passo_prioridades() {
        let mapa = mapa_minimo();
        let sem_caderno = CadernoErros::default();
        // 2. Nada feito: o tópico A pesa mais e a aula dele está liberada.
        let p = sem_nada();
        assert!(p.iter().all(|c| c.proximo_passo
            == ProximoPasso::EstudarTopico {
                topico: "topico-a".into(),
                peso: mapa.peso("topico-a", c.prova.nome),
                aula: "aula-a".into(),
            }));
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(
            v.cartoes[0].linhas.last().unwrap(),
            "Próximo passo: estude Tópico A (100,0% das questões desta prova) na aula “Aula A”."
        );
        // Sem título, o id da aula.
        let v = visao(&p, &mapa, &BTreeMap::new());
        assert!(
            v.cartoes[0]
                .linhas
                .last()
                .unwrap()
                .ends_with("na aula “aula-a”.")
        );

        // 1. Página vencida no caderno passa na frente de tudo.
        let p = calcular(
            &Trilha::default(),
            &HistoricoDeProvas::default(),
            &caderno_com_uma_vencida(),
        );
        assert!(
            p.iter()
                .all(|c| c.proximo_passo == ProximoPasso::RevisarCaderno { vencidas: 1 })
        );
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(
            v.cartoes[0].linhas.last().unwrap(),
            "Próximo passo: revise a questão do caderno de erros marcada para hoje."
        );
        // Ainda não venceu (hoje é o dia do erro): não conta.
        let cedo = prontidao(
            &mapa,
            &Trilha::default(),
            &HistoricoDeProvas::default(),
            &caderno_com_uma_vencida(),
            dia(5),
        );
        assert!(matches!(
            cedo[0].proximo_passo,
            ProximoPasso::EstudarTopico { .. }
        ));

        // 3. Com A dominado o tópico B não tem aula: sobra o 1º estilo sem simulado.
        let dominado = trilha_com_a_dominada();
        let p = calcular(&dominado, &HistoricoDeProvas::default(), &sem_caderno);
        assert_eq!(
            p[0].proximo_passo,
            ProximoPasso::FazerSimulado {
                estilo: Estilo::ObmepF1
            }
        );
        let h = historico(vec![simulado(Estilo::ObmepF1, 4, 10, 20)]);
        let p = calcular(&dominado, &h, &sem_caderno);
        assert_eq!(
            p[0].proximo_passo,
            ProximoPasso::FazerSimulado {
                estilo: Estilo::ObmepF2
            }
        );
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(
            v.cartoes[0].linhas.last().unwrap(),
            "Próximo passo: faça o simulado OBMEP Nível 1 — 2ª fase."
        );

        // 4. Todos os estilos da prova com simulado.
        let h = historico(vec![
            simulado(Estilo::ObmepF1, 3, 10, 20),
            simulado(Estilo::ObmepF2, 4, 10, 20),
        ]);
        let p = calcular(&dominado, &h, &sem_caderno);
        assert_eq!(p[0].proximo_passo, ProximoPasso::OutroSimulado);
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(
            v.cartoes[0].linhas.last().unwrap(),
            "Próximo passo: faça outro simulado e compare com a média."
        );
        // As outras provas seguem no passo 3.
        assert_eq!(
            p[1].proximo_passo,
            ProximoPasso::FazerSimulado {
                estilo: Estilo::Canguru
            }
        );
    }

    /// O mapa mínimo com a aula `aula-b` no tópico B (que exige o A) e `questoes` questões na 1ª fase da OBMEP: com
    /// `so_b`, todas são do B; senão o B leva 2 e o A, 1.
    fn mapa_com_aula_no_b(so_b: bool) -> MapaValido {
        let mut dados = mapa_minimo().mapa().clone();
        dados.topicos[1].aulas = vec!["aula-b".into()];
        dados.fontes[0].questoes = 3;
        dados.classificacao.retain(|c| c.fonte != "obmep-2025-f1");
        for (q, t) in [(1, if so_b { "b" } else { "a" }), (2, "b"), (3, "b")] {
            dados.classificacao.push(Classificacao {
                fonte: "obmep-2025-f1".into(),
                questao: q,
                topico: format!("topico-{t}"),
            });
        }
        MapaValido::novo(dados).expect("fixture com aula no tópico B")
    }

    #[test]
    fn proximo_passo_pula_o_topico_pesado_com_aula_bloqueada() {
        let obmep = |mapa: &MapaValido| {
            prontidao(
                mapa,
                &Trilha::default(),
                &HistoricoDeProvas::default(),
                &CadernoErros::default(),
                dia(6),
            )
            .remove(0)
            .proximo_passo
        };
        // B pesa 2 de 3, mas a aula dele espera o A: o passo é o tópico A (1 de 3), cuja aula está liberada.
        let mapa = mapa_com_aula_no_b(false);
        let progresso = ProgressoDaTrilha::default();
        assert!(matches!(
            progresso.situacao(&mapa, "aula-b"),
            Some(SituacaoDaAula::BloqueadaPorTopico { .. })
        ));
        assert_eq!(
            obmep(&mapa),
            ProximoPasso::EstudarTopico {
                topico: "topico-a".into(),
                peso: mapa.peso("topico-a", "OBMEP"),
                aula: "aula-a".into(),
            }
        );
        // Só o B pesa na prova e a aula dele está bloqueada: nenhum tópico serve, sobra o simulado.
        assert_eq!(
            obmep(&mapa_com_aula_no_b(true)),
            ProximoPasso::FazerSimulado {
                estilo: Estilo::ObmepF1
            }
        );
    }

    #[test]
    fn revisar_varias_paginas_usa_o_plural() {
        let passo = ProximoPasso::RevisarCaderno { vencidas: 3 };
        assert_eq!(
            linha_do_proximo_passo(&passo, &mapa_minimo(), &titulos()),
            "Próximo passo: revise as 3 questões do caderno de erros marcadas para hoje."
        );
    }

    #[test]
    fn visao_textos_exatos() {
        let mapa = mapa_minimo();
        let h = historico(vec![simulado(Estilo::ObmepF1, 4, 10, 20)]);
        let p = calcular(&trilha_com_a_dominada(), &h, &CadernoErros::default());
        let v = visao(&p, &mapa, &titulos());
        assert_eq!(v.titulo, "Prontidão por prova");
        assert_eq!(
            v.aviso,
            "Estas medidas mostram o preparo de hoje; nenhuma delas garante medalha."
        );
        let titulos_dos_cartoes: Vec<&str> = v.cartoes.iter().map(|c| c.titulo.as_str()).collect();
        let esperados: Vec<String> = PROVAS_ALVO.iter().map(ProvaAlvo::rotulo).collect();
        assert_eq!(titulos_dos_cartoes, esperados);
        assert_eq!(v.cartoes[0].titulo, "OBMEP — Nível 1");
        assert_eq!(
            v.cartoes[0].linhas,
            [
                "Domínio: os tópicos dominados cobrem 100,0% das questões da amostra (2 de 2).",
                "OBMEP Nível 1 — 1ª fase: 1 simulado feito, em 04/12/2026: nota 10 de 20 (50,0%).",
                "OBMEP Nível 1 — 2ª fase: nenhum simulado feito ainda.",
                "Todos os tópicos cobrados nesta prova estão dominados.",
                "Próximo passo: faça o simulado OBMEP Nível 1 — 2ª fase.",
            ]
        );
        // OBM: o tópico B pesa 1 de 2 e ainda falta.
        assert_eq!(
            v.cartoes[2].linhas[0],
            "Domínio: os tópicos dominados cobrem 50,0% das questões da amostra (1 de 2)."
        );
        assert_eq!(
            v.cartoes[2].linhas[2],
            "Pesam mais e ainda faltam: Tópico B (50,0%)."
        );
    }
}
