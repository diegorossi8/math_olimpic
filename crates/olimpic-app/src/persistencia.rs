//! Persistência do caderno de erros, do histórico de provas, do progresso da trilha e do cadastro de alunos no
//! `eframe::Storage` (localStorage no navegador, arquivo no nativo). O formato, as chaves e a leitura defensiva são do
//! core (`olimpic_core::{caderno, historico, trilha, cadastro}`); aqui só se lê e grava, uma chave por guardado,
//! pelas mesmas duas funções ([`ler`] e [`gravar`]).

use std::collections::BTreeMap;

use olimpic_core::cadastro::{self, CHAVE_CADASTRO, CHAVE_CADASTRO_ILEGIVEL, Cadastro};
use olimpic_core::caderno::{self, CHAVE_CADERNO, CHAVE_CADERNO_ILEGIVEL, CadernoErros};
use olimpic_core::guardado::Leitura;
use olimpic_core::historico::{self, CHAVE_HISTORICO, CHAVE_HISTORICO_ILEGIVEL, HistoricoDeProvas};
use olimpic_core::trilha::{self, CHAVE_PROGRESSO, CHAVE_PROGRESSO_ILEGIVEL, ProgressoDaTrilha};

/// O texto original de um guardado que não deu para ler, com a chave onde preservá-lo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ilegivel {
    pub chave_copia: &'static str,
    pub texto: String,
}

/// O que se leu ao abrir o app.
#[derive(Debug, Clone, PartialEq)]
pub struct Carregado {
    pub caderno: CadernoErros,
    pub historico: HistoricoDeProvas,
    pub progresso: ProgressoDaTrilha,
    /// A turma (sem guardado, a padrão: Ana, Bruno e Clara).
    pub cadastro: Cadastro,
    /// Os guardados que não deram para ler: preservar cada um com [`preservar_ilegivel`] antes de gravar.
    pub ilegiveis: Vec<Ilegivel>,
}

/// Lê um guardado: chave ausente, vazio; texto quebrado ou de outra versão, vazio, o texto original em `ilegiveis` e
/// um `log::warn!` (o dado do aluno nunca é apagado sem cópia).
fn ler<T: Default>(
    storage: Option<&dyn eframe::Storage>,
    (chave, chave_copia, nome): (&str, &'static str, &str),
    ler_guardado: fn(Option<&str>) -> Leitura<T>,
    ilegiveis: &mut Vec<Ilegivel>,
) -> T {
    let texto = storage.and_then(|s| s.get_string(chave));
    match ler_guardado(texto.as_deref()) {
        Leitura::Vazio => T::default(),
        Leitura::Lido(guardado) => guardado,
        Leitura::Ilegivel { motivo } => {
            log::warn!("{nome} ilegível ({motivo}); começando vazio e guardando uma cópia");
            ilegiveis.extend(texto.map(|texto| Ilegivel { chave_copia, texto }));
            T::default()
        }
    }
}

/// Lê o caderno, o histórico, o progresso da trilha e o cadastro de alunos do armazenamento.
pub fn carregar(storage: Option<&dyn eframe::Storage>) -> Carregado {
    let mut ilegiveis = Vec::new();
    let caderno = ler(
        storage,
        (CHAVE_CADERNO, CHAVE_CADERNO_ILEGIVEL, "caderno de erros"),
        caderno::ler_guardado,
        &mut ilegiveis,
    );
    let historico = ler(
        storage,
        (
            CHAVE_HISTORICO,
            CHAVE_HISTORICO_ILEGIVEL,
            "histórico de provas",
        ),
        historico::ler_guardado,
        &mut ilegiveis,
    );
    let progresso = ler(
        storage,
        (
            CHAVE_PROGRESSO,
            CHAVE_PROGRESSO_ILEGIVEL,
            "progresso da trilha",
        ),
        trilha::ler_guardado,
        &mut ilegiveis,
    );
    let cadastro = ler(
        storage,
        (
            CHAVE_CADASTRO,
            CHAVE_CADASTRO_ILEGIVEL,
            "cadastro de alunos",
        ),
        cadastro::ler_guardado,
        &mut ilegiveis,
    );
    Carregado {
        caderno,
        historico,
        progresso,
        cadastro,
        ilegiveis,
    }
}

/// Guarda a cópia do texto que não deu para ler, na chave própria dele.
pub fn preservar_ilegivel(storage: &mut dyn eframe::Storage, ilegivel: Ilegivel) {
    gravar(storage, ilegivel.chave_copia, ilegivel.texto);
}

/// Grava o `json` na `chave` e descarrega no armazenamento.
fn gravar(storage: &mut dyn eframe::Storage, chave: &str, json: String) {
    storage.set_string(chave, json);
    storage.flush();
}

/// Grava o caderno na chave versionada.
pub fn salvar(storage: &mut dyn eframe::Storage, caderno: &CadernoErros) {
    gravar(storage, CHAVE_CADERNO, caderno.para_json());
}

/// Grava o histórico de provas na chave versionada.
pub fn salvar_historico(storage: &mut dyn eframe::Storage, historico: &HistoricoDeProvas) {
    gravar(storage, CHAVE_HISTORICO, historico.para_json());
}

/// Grava o progresso da trilha na chave versionada.
pub fn salvar_progresso(storage: &mut dyn eframe::Storage, progresso: &ProgressoDaTrilha) {
    gravar(storage, CHAVE_PROGRESSO, progresso.para_json());
}

/// Grava o cadastro de alunos na chave versionada.
pub fn salvar_cadastro(storage: &mut dyn eframe::Storage, cadastro: &Cadastro) {
    gravar(storage, CHAVE_CADASTRO, cadastro.para_json());
}

/// Armazenamento em memória: para os testes e para rodar sem armazenamento do sistema.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ArmazemEmMemoria(pub BTreeMap<String, String>);

impl eframe::Storage for ArmazemEmMemoria {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::Storage as _;
    use olimpic_core::aula::UsoPergunta;
    use olimpic_core::caderno::{NovoErro, Origem};
    use olimpic_core::data::Data;
    use olimpic_core::historico::RegistroDeProva;
    use olimpic_core::motor::Dominio;
    use olimpic_core::prova::MotivoEntrega;
    use olimpic_core::trilha::AulaConcluida;

    fn caderno_com_um_erro() -> CadernoErros {
        let mut c = CadernoErros::default();
        c.registrar_erro(
            NovoErro {
                aluno: "Ana".into(),
                aluno_id: None,
                aula_id: "aula".into(),
                aula_titulo: "Aula".into(),
                aula_topico: "Tópico".into(),
                pergunta_id: "a1".into(),
                uso: Some(UsoPergunta::Ancora),
                enunciado: "Quanto?".into(),
                resposta_dada: "10".into(),
                resposta_certa: "12".into(),
                explicacao: "Porque sim.".into(),
                erro: None,
                ..Default::default()
            },
            Data::civil(2026, 12, 5).unwrap(),
        );
        c
    }

    fn historico_com_uma_prova() -> HistoricoDeProvas {
        let mut h = HistoricoDeProvas::default();
        h.registrar(RegistroDeProva {
            aluno: "Ana".into(),
            aluno_id: None,
            data: Data::civil(2026, 12, 8).unwrap(),
            origem: Origem::Simulado,
            estilo: olimpic_core::banco::Estilo::ObmepF1,
            lista: Some("sim-obmep-f1".into()),
            titulo: "Simulado 1".into(),
            topico: None,
            questoes: vec!["q1".into()],
            nota: olimpic_core::aula::Numero::inteiro(1).unwrap(),
            nota_maxima: olimpic_core::aula::Numero::inteiro(20).unwrap(),
            segundos_usados: 60,
            motivo: MotivoEntrega::Entregue,
            pausas: 0,
            por_topico: Vec::new(),
            pendentes: 0,
        });
        h
    }

    fn progresso_com_uma_aula() -> ProgressoDaTrilha {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(
            &AulaConcluida {
                aluno: "Ana".into(),
                aluno_id: None,
                aula_id: "calculo-esperto".into(),
                acertos: 3,
                total: 3,
                dominio: Dominio::Alcancado,
                nova_tentativa: true,
            },
            Data::civil(2026, 12, 8).unwrap(),
        );
        p
    }

    #[test]
    fn ida_e_volta() {
        let c = caderno_com_um_erro();
        let mut s = ArmazemEmMemoria::default();
        salvar(&mut s, &c);
        let lido = carregar(Some(&s));
        assert_eq!(lido.caderno, c);
        assert_eq!(lido.historico, HistoricoDeProvas::default());
        assert!(lido.ilegiveis.is_empty());
    }

    #[test]
    fn historico_ida_e_volta() {
        let h = historico_com_uma_prova();
        let mut s = ArmazemEmMemoria::default();
        salvar_historico(&mut s, &h);
        let lido = carregar(Some(&s));
        assert_eq!(lido.historico, h);
        assert_eq!(lido.caderno, CadernoErros::default());
        assert!(lido.ilegiveis.is_empty());
    }

    #[test]
    fn ausente_da_vazio() {
        let vazio = Carregado {
            caderno: CadernoErros::default(),
            historico: HistoricoDeProvas::default(),
            progresso: ProgressoDaTrilha::default(),
            cadastro: Cadastro::default(),
            ilegiveis: Vec::new(),
        };
        assert_eq!(carregar(None), vazio);
        assert_eq!(carregar(Some(&ArmazemEmMemoria::default())), vazio);
    }

    #[test]
    fn ilegivel_preserva_copia_e_comeca_vazio() {
        for ruim in ["{", r#"{"versao": 2, "entradas": []}"#] {
            let mut s = ArmazemEmMemoria::default();
            s.set_string(CHAVE_CADERNO, ruim.to_string());
            let lido = carregar(Some(&s));
            assert!(lido.caderno.entradas().is_empty());
            assert_eq!(
                lido.ilegiveis,
                [Ilegivel {
                    chave_copia: CHAVE_CADERNO_ILEGIVEL,
                    texto: ruim.to_string()
                }]
            );
            // O app copia o original antes de qualquer gravação nova.
            for ilegivel in lido.ilegiveis {
                preservar_ilegivel(&mut s, ilegivel);
            }
            salvar(&mut s, &lido.caderno);
            assert_eq!(s.get_string(CHAVE_CADERNO_ILEGIVEL).as_deref(), Some(ruim));
            assert!(carregar(Some(&s)).ilegiveis.is_empty());
        }
    }

    #[test]
    fn historico_ilegivel_preserva_copia() {
        for ruim in ["{", r#"{"versao": 2, "provas": []}"#] {
            let mut s = ArmazemEmMemoria::default();
            s.set_string(CHAVE_HISTORICO, ruim.to_string());
            let lido = carregar(Some(&s));
            assert!(lido.historico.provas().is_empty());
            assert_eq!(
                lido.ilegiveis,
                [Ilegivel {
                    chave_copia: CHAVE_HISTORICO_ILEGIVEL,
                    texto: ruim.to_string()
                }]
            );
            for ilegivel in lido.ilegiveis {
                preservar_ilegivel(&mut s, ilegivel);
            }
            salvar_historico(&mut s, &lido.historico);
            assert_eq!(
                s.get_string(CHAVE_HISTORICO_ILEGIVEL).as_deref(),
                Some(ruim)
            );
            assert!(carregar(Some(&s)).ilegiveis.is_empty());
        }
    }

    #[test]
    fn carregar_le_o_progresso() {
        let p = progresso_com_uma_aula();
        let mut s = ArmazemEmMemoria::default();
        salvar_progresso(&mut s, &p);
        let lido = carregar(Some(&s));
        assert_eq!(lido.progresso, p);
        assert_eq!(lido.caderno, CadernoErros::default());
        assert!(lido.ilegiveis.is_empty());
        assert!(s.0[CHAVE_PROGRESSO].contains(r#""aula":"calculo-esperto""#));
    }

    #[test]
    fn progresso_ilegivel_vira_copia() {
        for ruim in ["{", r#"{"versao": 2, "aulas": []}"#] {
            let mut s = ArmazemEmMemoria::default();
            s.set_string(CHAVE_PROGRESSO, ruim.to_string());
            let lido = carregar(Some(&s));
            assert_eq!(lido.progresso, ProgressoDaTrilha::default());
            assert_eq!(
                lido.ilegiveis,
                [Ilegivel {
                    chave_copia: CHAVE_PROGRESSO_ILEGIVEL,
                    texto: ruim.to_string()
                }]
            );
            for ilegivel in lido.ilegiveis {
                preservar_ilegivel(&mut s, ilegivel);
            }
            salvar_progresso(&mut s, &lido.progresso);
            assert_eq!(
                s.get_string(CHAVE_PROGRESSO_ILEGIVEL).as_deref(),
                Some(ruim)
            );
            assert!(carregar(Some(&s)).ilegiveis.is_empty());
        }
    }

    #[test]
    fn cadastro_ida_e_volta() {
        let mut c = Cadastro::default();
        c.incluir("Davi", olimpic_core::sessao::Fase::Aguardando)
            .unwrap();
        let mut s = ArmazemEmMemoria::default();
        salvar_cadastro(&mut s, &c);
        let lido = carregar(Some(&s));
        assert_eq!(lido.cadastro, c);
        assert_eq!(lido.cadastro.alunos().len(), 4);
        assert!(lido.ilegiveis.is_empty());
        assert!(s.0[CHAVE_CADASTRO].contains(r#""nome":"Davi""#));
    }

    #[test]
    fn sem_cadastro_e_o_padrao() {
        let lido = carregar(Some(&ArmazemEmMemoria::default()));
        let nomes: Vec<&str> = lido
            .cadastro
            .alunos()
            .iter()
            .map(|a| a.nome.as_str())
            .collect();
        assert_eq!(nomes, ["Ana", "Bruno", "Clara"]);
        assert_eq!(carregar(None).cadastro, Cadastro::default());
    }

    #[test]
    fn cadastro_ilegivel_preservado() {
        for ruim in ["{", r#"{"versao": 2, "alunos": []}"#] {
            let mut s = ArmazemEmMemoria::default();
            s.set_string(CHAVE_CADASTRO, ruim.to_string());
            let lido = carregar(Some(&s));
            assert_eq!(lido.cadastro, Cadastro::default());
            assert_eq!(
                lido.ilegiveis,
                [Ilegivel {
                    chave_copia: CHAVE_CADASTRO_ILEGIVEL,
                    texto: ruim.to_string()
                }]
            );
            for ilegivel in lido.ilegiveis {
                preservar_ilegivel(&mut s, ilegivel);
            }
            salvar_cadastro(&mut s, &lido.cadastro);
            assert_eq!(s.get_string(CHAVE_CADASTRO_ILEGIVEL).as_deref(), Some(ruim));
            assert!(carregar(Some(&s)).ilegiveis.is_empty());
        }
    }

    #[test]
    fn chave_versionada() {
        let mut s = ArmazemEmMemoria::default();
        salvar(&mut s, &caderno_com_um_erro());
        salvar_historico(&mut s, &historico_com_uma_prova());
        salvar_progresso(&mut s, &progresso_com_uma_aula());
        salvar_cadastro(&mut s, &Cadastro::default());
        let chaves: Vec<&str> = s.0.keys().map(String::as_str).collect();
        assert_eq!(
            chaves,
            [
                "olimpic.cadastro-de-alunos.v1",
                "olimpic.caderno-de-erros.v1",
                "olimpic.historico-de-provas.v1",
                "olimpic.progresso-da-trilha.v1"
            ]
        );
        assert!(s.0["olimpic.caderno-de-erros.v1"].starts_with(r#"{"versao":1,"#));
        assert!(s.0["olimpic.historico-de-provas.v1"].starts_with(r#"{"versao":1,"#));
        assert!(s.0["olimpic.progresso-da-trilha.v1"].starts_with(r#"{"versao":1,"#));
    }
}
