//! O histórico de provas: uma linha por prova que chegou ao resultado (simulado ou treino), com a data, o aluno, a
//! nota, o tempo, as pausas e o placar por tópico. Só guarda; o painel de prontidão e a sugestão de treino (item 13)
//! leem daqui. Serializado em JSON versionado (o app o guarda no navegador); **a data de hoje entra sempre de fora**.
//!
//! # Formato guardado (versão 1)
//!
//! `{"versao": 1, "provas": [...]}`, da prova mais antiga para a mais nova. Cada prova é um [`RegistroDeProva`], com
//! campos em `snake_case` (como o caderno): `aluno`, `data` (`aaaa-mm-dd`), `origem` (`"simulado"` ou `"treino"`),
//! `estilo` (`"obmep-f1"`…), `lista` (o id do simulado; ausente no treino), `titulo`, `topico` (ausente se o treino é
//! de todos), `questoes` (ids, na ordem da prova), `nota` e `nota_maxima` (ex.: `"141/2"`), `segundos_usados` (inteiro),
//! `motivo` (`"entregue"` ou `"tempo-esgotado"`), `pausas`, `por_topico` (`[{topico, obtido, total}]`: acertos e
//! questões na objetiva, pontos e valor na discursiva) e `pendentes` (critérios sem autoavaliação; 0 na objetiva).
//! Campo novo entra depois com `#[serde(default)]`, sem mudar a versão. Um arquivo que não dá para ler (JSON quebrado
//! ou de outra versão) **nunca é apagado**: ver [`crate::guardado`].
//!
//! # A tela
//!
//! [`visao`] monta a lista **da mais recente para a mais antiga**, cada prova como um [`ItemResultado`] fechado (quem
//! abre o item é a sala de prova).

use serde::{Deserialize, Serialize};

use crate::alunos::{self, Assinado, IdAluno};
use crate::aula::Numero;
use crate::banco::{Estilo, TipoQuestao};
use crate::caderno::{Origem, ProvaFeita};
use crate::curriculo::MapaValido;
use crate::data::Data;
use crate::discursiva::ResultadoDiscursivo;
use crate::discursiva::resultado::{AVISO_AUTOAVALIACAO, texto_dos_pendentes};
use crate::discursiva::visao::TITULO_PONTOS_POR_TOPICO;
use crate::guardado::ler_versionado;
use crate::prova::tempo::linhas_do_tempo;
use crate::prova::visao::{ItemResultado, TITULO_POR_TOPICO, linha_da_nota, linha_do_topico};
use crate::prova::{Encerramento, MotivoEntrega, Resultado};

/// A versão do arquivo guardado.
pub const VERSAO_HISTORICO: u32 = 1;
/// A chave do histórico no armazenamento do navegador.
pub const CHAVE_HISTORICO: &str = "olimpic.historico-de-provas.v1";
/// Onde o app guarda a cópia de um histórico que não deu para ler (nada se apaga).
pub const CHAVE_HISTORICO_ILEGIVEL: &str = "olimpic.historico-de-provas.v1.ilegivel";
/// O título da tela, e o do botão que a abre na escolha.
pub const TITULO_HISTORICO: &str = "Histórico de provas";
/// O texto da tela sem nenhuma prova.
pub const HISTORICO_VAZIO: &str = "Nenhuma prova feita ainda.";

/// O que o aluno obteve num tópico: acertos de 1 questão cada na objetiva, pontos e valor na discursiva.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PontosDoTopico {
    pub topico: String,
    pub obtido: u32,
    pub total: u32,
}

/// Uma prova que chegou ao resultado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistroDeProva {
    pub aluno: String,
    /// O id do aluno que fez a prova (regra R1). Registros `v1` antigos não o têm (regra R2); nada os reescreve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aluno_id: Option<IdAluno>,
    /// O dia em que a prova chegou ao resultado.
    pub data: Data,
    pub origem: Origem,
    pub estilo: Estilo,
    /// O id da lista do simulado (ausente no treino).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lista: Option<String>,
    pub titulo: String,
    /// O tópico do treino (ausente se foi de todos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topico: Option<String>,
    /// Os ids das questões, na ordem da prova.
    pub questoes: Vec<String>,
    pub nota: Numero,
    pub nota_maxima: Numero,
    /// O tempo de prova gasto, sem as pausas, arredondado para segundos inteiros.
    pub segundos_usados: u32,
    pub motivo: MotivoEntrega,
    pub pausas: u32,
    pub por_topico: Vec<PontosDoTopico>,
    /// Critérios de justificativa sem autoavaliação (0 na objetiva).
    #[serde(default)]
    pub pendentes: u32,
}

/// Tudo o que um registro leva além da identidade da prova, já em números.
struct Medidas<'a> {
    estilo: Estilo,
    questoes: Vec<&'a str>,
    nota: &'a Numero,
    nota_maxima: &'a Numero,
    encerramento: &'a Encerramento,
    por_topico: Vec<(String, u32, u32)>,
    pendentes: usize,
}

impl RegistroDeProva {
    /// O registro de uma prova objetiva entregue (pelo aluno ou pelo tempo).
    pub fn da_objetiva(r: &Resultado, feita: &ProvaFeita, hoje: Data) -> RegistroDeProva {
        RegistroDeProva::novo(
            feita,
            hoje,
            Medidas {
                estilo: r.estilo,
                questoes: r.questoes.iter().map(|q| q.id.as_str()).collect(),
                nota: &r.nota,
                nota_maxima: &r.nota_maxima,
                encerramento: &r.encerramento(),
                por_topico: r
                    .por_topico
                    .iter()
                    .map(|t| (t.topico.clone(), t.certas as u32, t.total as u32))
                    .collect(),
                pendentes: 0,
            },
        )
    }

    /// O registro de uma prova discursiva concluída; `e` é como o tempo dela terminou.
    pub fn da_discursiva(
        r: &ResultadoDiscursivo,
        e: &Encerramento,
        feita: &ProvaFeita,
        hoje: Data,
    ) -> RegistroDeProva {
        RegistroDeProva::novo(
            feita,
            hoje,
            Medidas {
                estilo: r.estilo,
                questoes: r.questoes.iter().map(|q| q.id.as_str()).collect(),
                nota: &r.nota,
                nota_maxima: &r.nota_maxima,
                encerramento: e,
                por_topico: r.por_topico(),
                pendentes: r.pendentes,
            },
        )
    }

    fn novo(feita: &ProvaFeita, hoje: Data, m: Medidas) -> RegistroDeProva {
        RegistroDeProva {
            aluno: feita.aluno.to_string(),
            aluno_id: feita.aluno_id,
            data: hoje,
            origem: feita.origem,
            estilo: m.estilo,
            lista: feita.lista.map(str::to_string),
            titulo: feita.titulo.to_string(),
            topico: feita.topico.map(str::to_string),
            questoes: m.questoes.into_iter().map(str::to_string).collect(),
            nota: *m.nota,
            nota_maxima: *m.nota_maxima,
            segundos_usados: m.encerramento.segundos_usados.round().max(0.0) as u32,
            motivo: m.encerramento.motivo,
            pausas: m.encerramento.pausas,
            por_topico: m
                .por_topico
                .into_iter()
                .map(|(topico, obtido, total)| PontosDoTopico {
                    topico,
                    obtido,
                    total,
                })
                .collect(),
            pendentes: u32::try_from(m.pendentes).unwrap_or(u32::MAX),
        }
    }

    /// Como o tempo da prova terminou, na forma que as linhas do resultado leem.
    fn encerramento(&self) -> Encerramento {
        Encerramento {
            segundos_usados: f64::from(self.segundos_usados),
            motivo: self.motivo,
            pausas: self.pausas,
        }
    }
}

/// O histórico de provas de quem usa o app, da mais antiga para a mais nova.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HistoricoDeProvas {
    provas: Vec<RegistroDeProva>,
}

#[derive(Serialize)]
struct ArquivoGravado<'a> {
    versao: u32,
    provas: &'a [RegistroDeProva],
}

#[derive(Deserialize)]
struct ArquivoLido {
    provas: Vec<RegistroDeProva>,
}

/// O que se leu do guardado do histórico (a peça comum é [`crate::guardado::Leitura`]).
pub type Leitura = crate::guardado::Leitura<HistoricoDeProvas>;

/// Lê o histórico guardado (regra 9 de [`crate::motor::atendimento`]: o que não dá para ler nunca se apaga).
pub fn ler_guardado(texto: Option<&str>) -> Leitura {
    ler_versionado::<ArquivoLido>(texto, VERSAO_HISTORICO, "histórico")
        .map(|a| HistoricoDeProvas { provas: a.provas })
}

impl Assinado for RegistroDeProva {
    fn assinatura(&self) -> (Option<IdAluno>, &str) {
        (self.aluno_id, &self.aluno)
    }
}

impl HistoricoDeProvas {
    /// Acrescenta uma prova ao fim (a mais nova).
    pub fn registrar(&mut self, registro: RegistroDeProva) {
        self.provas.push(registro);
    }

    /// As provas feitas, da mais antiga para a mais nova.
    pub fn provas(&self) -> &[RegistroDeProva] {
        &self.provas
    }

    /// O histórico só com as provas de `aluno` (ver [`crate::alunos::dono_do_registro`]), na mesma ordem. É uma cópia:
    /// o histórico original não muda.
    pub fn do_aluno(&self, aluno: IdAluno) -> HistoricoDeProvas {
        HistoricoDeProvas {
            provas: alunos::do_aluno(&self.provas, aluno),
        }
    }

    /// O JSON guardado: `{"versao": 1, "provas": [...]}`.
    pub fn para_json(&self) -> String {
        serde_json::to_string(&ArquivoGravado {
            versao: VERSAO_HISTORICO,
            provas: &self.provas,
        })
        .expect("o histórico é serializável: só tem textos, números e datas")
    }
}

/// A tela do histórico, toda em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoHistorico {
    pub titulo: &'static str,
    /// O texto de quando não há prova feita.
    pub vazio: Option<&'static str>,
    /// Uma prova por item, da mais recente para a mais antiga, todos fechados.
    pub itens: Vec<ItemResultado>,
}

/// O histórico `h` pronto para desenhar; `mapa` dá o nome dos tópicos e `nome_do_aluno` é o **nome de hoje** do aluno
/// (regra R4), que a linha "Aluno: …" mostra no lugar do nome gravado.
pub fn visao(h: &HistoricoDeProvas, mapa: &MapaValido, nome_do_aluno: &str) -> VisaoHistorico {
    let itens: Vec<ItemResultado> = h
        .provas
        .iter()
        .rev()
        .map(|r| item_do_historico(r, mapa, nome_do_aluno))
        .collect();
    VisaoHistorico {
        titulo: TITULO_HISTORICO,
        vazio: itens.is_empty().then_some(HISTORICO_VAZIO),
        itens,
    }
}

/// "08/12/2026 · Simulado 1 – OBMEP Nível 1, 1ª fase · Nota: 14 de 20": o cabeçalho de uma prova (usado pelo item do
/// histórico e pela linha "Última prova" do cartão da turma).
pub fn cabecalho_do_registro(r: &RegistroDeProva, mapa: &MapaValido) -> String {
    let mut cabecalho = vec![r.data.to_string(), r.titulo.clone()];
    if let Some(topico) = &r.topico {
        cabecalho.push(mapa.nome_do_topico(topico).to_string());
    }
    cabecalho.push(linha_da_nota(&r.nota, &r.nota_maxima));
    cabecalho.join(" · ")
}

/// O cabeçalho da prova (ver [`cabecalho_do_registro`]) e, aberto, as linhas dela.
fn item_do_historico(r: &RegistroDeProva, mapa: &MapaValido, nome_do_aluno: &str) -> ItemResultado {
    let discursiva = r.estilo.formato().tipo == TipoQuestao::Discursiva;
    let mut linhas = vec![format!("Aluno: {nome_do_aluno}")];
    linhas.extend(linhas_do_tempo(&r.encerramento()));
    if discursiva {
        linhas.push(AVISO_AUTOAVALIACAO.to_string());
        linhas.extend(texto_dos_pendentes(r.pendentes as usize));
    }
    linhas.push(
        if discursiva {
            TITULO_PONTOS_POR_TOPICO
        } else {
            TITULO_POR_TOPICO
        }
        .to_string(),
    );
    linhas.extend(
        r.por_topico
            .iter()
            .map(|t| linha_do_topico(mapa, &t.topico, t.obtido, t.total)),
    );
    ItemResultado {
        cabecalho: cabecalho_do_registro(r, mapa),
        linhas,
        aberto: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::Letra;
    use crate::catalogo::mapa_curricular;
    use crate::discursiva::{FolhaDiscursiva, Marca};
    use crate::guardado::Leitura;
    use crate::prova::Prova;
    use crate::teste_aux::{aluno_de_teste, dia, simulado_de_teste};

    const T0: f64 = 1000.0;

    /// O cenário de `caderno-provas`: OBMEP 1ª fase de teste, q01 "B", q02 "C", q03 em branco, o resto "A"; entregue
    /// em 4400 s de prova, com 1 pausa de 200 s.
    fn objetiva_do_plano() -> Resultado {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        for i in 3..20 {
            p.responder(i, Letra::A, T0 + 1.0).unwrap();
        }
        p.responder(0, Letra::B, T0 + 1.0).unwrap();
        p.responder(1, Letra::C, T0 + 1.0).unwrap();
        p.pausar(T0 + 100.0).unwrap();
        p.retomar(T0 + 300.0).unwrap();
        p.entregar(T0 + 4600.0).unwrap()
    }

    /// O cenário de `nota_por_criterios_com_numeros_fixos`: OBMEP 2ª fase de teste, nota 60 de 120, 3 pendentes.
    fn discursiva_do_plano() -> FolhaDiscursiva {
        use Marca::{Cumprido as Sim, NaoCumprido as Nao};
        let mut f = FolhaDiscursiva::simulado(&simulado_de_teste(Estilo::ObmepF2), T0).unwrap();
        for (q, r) in ["12", "12", "36", "36", "", "12/1"].iter().enumerate() {
            f.digitar(q, 0, r, T0 + 1.0).unwrap();
        }
        f.entregar(T0 + 2.0).unwrap();
        for q in 0..6 {
            f.ver_solucao(q).unwrap();
        }
        for (q, c, m) in [
            (0, "a-conta", Sim),
            (0, "b-prova", Sim),
            (1, "a-conta", Nao),
            (1, "b-prova", Sim),
            (2, "a-conta", Sim),
            (3, "a-conta", Nao),
            (3, "b-prova", Nao),
            (5, "a-conta", Sim),
            (5, "b-prova", Sim),
        ] {
            f.marcar(q, c, m).unwrap();
        }
        f.concluir().unwrap();
        f
    }

    fn feita(modo: crate::prova::Modo) -> ProvaFeita<'static> {
        ProvaFeita {
            aluno: "Bruno",
            aluno_id: Some(IdAluno(2)),
            origem: Origem::de_modo(modo),
            titulo: "Simulado 1 – OBMEP Nível 1, 1ª fase",
            lista: None,
            topico: None,
        }
    }

    #[test]
    fn registro_da_objetiva_com_numeros_fixos() {
        let r = objetiva_do_plano();
        let feita = feita(crate::prova::Modo::Simulado).da_lista("sim-obmep-f1");
        let reg = RegistroDeProva::da_objetiva(&r, &feita, dia(8));
        assert_eq!(reg.aluno, "Bruno");
        assert_eq!(reg.data, dia(8));
        assert_eq!(reg.origem, Origem::Simulado);
        assert_eq!(reg.estilo, Estilo::ObmepF1);
        assert_eq!(reg.lista.as_deref(), Some("sim-obmep-f1"));
        assert_eq!(reg.topico, None);
        assert_eq!(reg.nota.to_string(), "17");
        assert_eq!(reg.nota_maxima.to_string(), "20");
        assert_eq!(reg.segundos_usados, 4400);
        assert_eq!(reg.pausas, 1);
        assert_eq!(reg.motivo, MotivoEntrega::Entregue);
        assert_eq!(reg.pendentes, 0);
        let esperados: Vec<String> = (1..=20).map(|i| format!("sim-obmep-f1-q{i:02}")).collect();
        assert_eq!(reg.questoes, esperados);
        let por_topico: Vec<_> = reg
            .por_topico
            .iter()
            .map(|t| (t.topico.as_str(), t.obtido, t.total))
            .collect();
        let do_core: Vec<_> = r
            .por_topico
            .iter()
            .map(|t| (t.topico.as_str(), t.certas as u32, t.total as u32))
            .collect();
        assert_eq!(por_topico, do_core);
        assert_eq!(por_topico, [("topico-a", 8, 10), ("topico-b", 9, 10)]);
    }

    #[test]
    fn registro_da_discursiva_com_pendentes() {
        let f = discursiva_do_plano();
        let r = f.prova().resultado().expect("concluída");
        let feita = feita(crate::prova::Modo::Simulado).da_lista("sim-obmep-f2");
        let reg = RegistroDeProva::da_discursiva(r, f.encerramento().unwrap(), &feita, dia(8));
        assert_eq!(reg.nota.to_string(), "60");
        assert_eq!(reg.nota_maxima.to_string(), "120");
        assert_eq!(reg.pendentes, 3);
        assert_eq!(reg.segundos_usados, 2);
        assert_eq!(reg.questoes.len(), 6);
        let por_topico: Vec<_> = reg
            .por_topico
            .iter()
            .map(|t| (t.topico.as_str(), t.obtido, t.total))
            .collect();
        assert_eq!(por_topico, [("topico-a", 38, 60), ("topico-b", 22, 60)]);
    }

    #[test]
    fn do_aluno_separa_as_provas() {
        let r = objetiva_do_plano();
        let mut h = HistoricoDeProvas::default();
        for (aluno, dia_da_prova) in [("Ana", 5), ("Bruno", 6), ("Ana", 7), ("Aluno", 8)] {
            let quem = aluno_de_teste(aluno);
            let feita = ProvaFeita::nova(
                &quem,
                crate::prova::Modo::Simulado,
                "Simulado 1 – OBMEP Nível 1, 1ª fase",
            );
            h.registrar(RegistroDeProva::da_objetiva(&r, &feita, dia(dia_da_prova)));
        }
        let antes = h.para_json();
        let datas = |a: u8| -> Vec<Data> {
            h.do_aluno(IdAluno(a))
                .provas()
                .iter()
                .map(|p| p.data)
                .collect()
        };
        assert_eq!(datas(1), [dia(5), dia(7), dia(8)]);
        assert_eq!(datas(2), [dia(6)]);
        assert!(datas(3).is_empty());
        assert_eq!(h.para_json(), antes, "o histórico inteiro não muda");
    }

    const JSON_V1: &str = concat!(
        r#"{"versao":1,"provas":[{"aluno":"Bruno","data":"2026-12-08","origem":"treino","estilo":"obmep-f2","#,
        r#""titulo":"Treino — OBMEP Nível 1 — 2ª fase","topico":"operacoes-e-calculo-esperto","#,
        r#""questoes":["x-q1","x-q2"],"nota":"141/2","nota_maxima":"120","segundos_usados":1234,"#,
        r#""motivo":"tempo-esgotado","pausas":2,"#,
        r#""por_topico":[{"topico":"operacoes-e-calculo-esperto","obtido":71,"total":120}],"pendentes":3}]}"#
    );

    #[test]
    fn json_v1_literal() {
        let Leitura::Lido(h) = ler_guardado(Some(JSON_V1)) else {
            panic!("o JSON da versão 1 tem de ser legível");
        };
        let [reg] = h.provas() else {
            panic!("uma prova");
        };
        assert_eq!(reg.origem, Origem::Treino);
        assert_eq!(reg.lista, None);
        assert_eq!(reg.topico.as_deref(), Some("operacoes-e-calculo-esperto"));
        assert_eq!(reg.nota.to_string(), "141/2");
        assert_eq!(reg.motivo, MotivoEntrega::TempoEsgotado);
        assert_eq!(h.para_json(), JSON_V1);
        // Sem `pendentes` (campo opcional) o registro continua legível.
        let sem = JSON_V1.replace(r#","pendentes":3"#, "");
        let Leitura::Lido(h) = ler_guardado(Some(&sem)) else {
            panic!("pendentes é opcional");
        };
        assert_eq!(h.provas()[0].pendentes, 0);
    }

    #[test]
    fn ilegivel_e_outra_versao() {
        for texto in [
            "{",
            "",
            r#"{"versao": 1}"#,
            r#"{"versao": 2, "provas": []}"#,
        ] {
            assert!(
                matches!(ler_guardado(Some(texto)), Leitura::Ilegivel { .. }),
                "{texto}"
            );
        }
        let Leitura::Ilegivel { motivo } = ler_guardado(Some(r#"{"versao": 2, "provas": []}"#))
        else {
            panic!("a versão 2 não é legível");
        };
        assert_eq!(motivo, "versão 2 do histórico; este app lê a versão 1");
        assert_eq!(ler_guardado(None), Leitura::Vazio);
        let vazio = HistoricoDeProvas::default();
        assert_eq!(ler_guardado(Some(&vazio.para_json())), Leitura::Lido(vazio));
    }

    fn simulado_objetivo(d: u8) -> RegistroDeProva {
        let feita = feita(crate::prova::Modo::Simulado).da_lista("sim-obmep-f1");
        RegistroDeProva::da_objetiva(&objetiva_do_plano(), &feita, dia(d))
    }

    #[test]
    fn visao_mais_recente_primeiro() {
        let mut h = HistoricoDeProvas::default();
        for d in [3, 5, 8] {
            h.registrar(simulado_objetivo(d));
        }
        let v = visao(&h, &mapa_curricular(), "Ana");
        let datas: Vec<&str> = v.itens.iter().map(|i| &i.cabecalho[..10]).collect();
        assert_eq!(datas, ["08/12/2026", "05/12/2026", "03/12/2026"]);
        assert_eq!(v.titulo, "Histórico de provas");
        assert_eq!(v.vazio, None);
        assert!(v.itens.iter().all(|i| !i.aberto));
    }

    #[test]
    fn visao_linhas_exatas() {
        let mut h = HistoricoDeProvas::default();
        // Simulado objetivo com pausa e tempo esgotado.
        let mut esgotado = simulado_objetivo(8);
        esgotado.motivo = MotivoEntrega::TempoEsgotado;
        esgotado.segundos_usados = 9000;
        h.registrar(esgotado);
        // Treino discursivo com tópico e pendentes.
        let f = discursiva_do_plano();
        let ana = aluno_de_teste("Ana");
        let feita = ProvaFeita::nova(
            &ana,
            crate::prova::Modo::Treino,
            "Treino — OBMEP Nível 1 — 2ª fase",
        )
        .do_topico(Some("operacoes-e-calculo-esperto"));
        h.registrar(RegistroDeProva::da_discursiva(
            f.prova().resultado().unwrap(),
            f.encerramento().unwrap(),
            &feita,
            dia(9),
        ));
        let v = visao(&h, &mapa_curricular(), "Ana");
        assert_eq!(
            v.itens[0].cabecalho,
            "09/12/2026 · Treino — OBMEP Nível 1 — 2ª fase · Operações e cálculo esperto · Nota: 60 de 120"
        );
        assert_eq!(
            v.itens[0].linhas,
            [
                "Aluno: Ana",
                "Tempo usado: 0:00:02",
                AVISO_AUTOAVALIACAO,
                "3 critérios ficaram sem autoavaliação e valeram 0.",
                "Pontos por tópico",
                "topico-a: 38 de 60",
                "topico-b: 22 de 60",
            ]
        );
        assert_eq!(
            v.itens[1].cabecalho,
            "08/12/2026 · Simulado 1 – OBMEP Nível 1, 1ª fase · Nota: 17 de 20"
        );
        assert_eq!(
            v.itens[1].linhas,
            [
                "Aluno: Ana",
                "Tempo usado: 2:30:00",
                "Tempo esgotado: a prova foi entregue sozinha.",
                "Feito com pausa (1)",
                "Acertos por tópico",
                "topico-a: 8 de 10",
                "topico-b: 9 de 10",
            ]
        );
    }

    #[test]
    fn visao_mostra_o_nome_de_hoje() {
        let mut h = HistoricoDeProvas::default();
        h.registrar(simulado_objetivo(8));
        let v = visao(&h, &mapa_curricular(), "Marina");
        assert_eq!(v.itens[0].linhas[0], "Aluno: Marina");
    }

    #[test]
    fn vazio_diz_que_nao_ha_provas() {
        let v = visao(&HistoricoDeProvas::default(), &mapa_curricular(), "Ana");
        assert_eq!(v.vazio, Some("Nenhuma prova feita ainda."));
        assert!(v.itens.is_empty());
    }
}
