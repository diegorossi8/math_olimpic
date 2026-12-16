//! Interface (egui/eframe) do Olimpic. Só desenha e traduz eventos em chamadas ao `olimpic-core`;
//! nenhum texto, número ou regra do domínio é escrito aqui. A tela é a sala de aula
//! (`olimpic_core::sala`), com a tela inicial escrita na lousa.

mod cena;
mod componentes;
mod estudo;
mod fontes;
mod hoje;
mod interacao;
mod painel;
pub mod persistencia;
mod prova;
mod prova_discursiva;
mod rascunho;
mod simulados;
mod tema;
mod turma;
#[doc(hidden)]
pub mod vitrine;
mod voz;

use eframe::egui;
use olimpic_core::cadastro::Cadastro;
use olimpic_core::caderno::CadernoErros;
use olimpic_core::historico::HistoricoDeProvas;
use olimpic_core::trilha::ProgressoDaTrilha;
use persistencia::Ilegivel;

pub use cena::cena_sala;
pub use interacao::{
    ATALHOS, Destaque, EstadoCena, Navegacao, TECLAS_ALTERNATIVAS, TECLAS_NAVEGACAO_PROVA,
};
pub use tema::instalar as instalar_tema;

/// Aplicativo raiz.
#[derive(Default)]
pub struct OlimpicApp {
    estado: EstadoCena,
    /// Os guardados que não deram para ler (caderno, histórico, progresso, cadastro), ainda por copiar no armazenamento (antes de
    /// qualquer gravação).
    ilegiveis: Vec<Ilegivel>,
    /// O modo vitrine (`?vitrine=<id>` no navegador): o instante em que o relógio fica parado. Nesse modo o app não lê
    /// nem grava o armazenamento do usuário.
    vitrine: Option<f64>,
}

impl OlimpicApp {
    /// Cria o app, instala o tema (fontes e estilo) e lê o caderno de erros, o histórico de provas, o progresso da trilha e o
    /// cadastro de alunos do armazenamento (a fábrica de `eframe::run_native` e do `WebRunner`). A sala segue a trilha.
    /// A ordem importa: o cadastro entra antes da trilha, para a aula da vez já ser a do 1º aluno do cadastro.
    /// No navegador, `?vitrine=<id>` abre a tela da vitrine ([`vitrine`]) no lugar, sem tocar no armazenamento.
    pub fn novo(cc: &eframe::CreationContext<'_>) -> Self {
        instalar_tema(&cc.egui_ctx);
        #[cfg(target_arch = "wasm32")]
        if let Some(tela) =
            vitrine::tela_da_consulta(&cc.integration_info.web_info.location.query_map)
        {
            return Self::da_vitrine(tela);
        }
        let carregado = persistencia::carregar(cc.storage);
        Self {
            estado: EstadoCena::com_guardados(carregado.caderno, carregado.historico)
                .com_cadastro(carregado.cadastro)
                .com_trilha(carregado.progresso),
            ilegiveis: carregado.ilegiveis,
            vitrine: None,
        }
    }

    /// O app no modo vitrine, na `tela` (sem `CreationContext`: não lê o armazenamento).
    pub fn da_vitrine(tela: vitrine::TelaDaVitrine) -> Self {
        let (estado, instante) = vitrine::montar(tela);
        Self {
            estado,
            ilegiveis: Vec::new(),
            vitrine: Some(instante),
        }
    }

    /// O app lê o relógio e grava o armazenamento (só fora do modo vitrine).
    fn grava(&self) -> bool {
        self.vitrine.is_none()
    }

    /// Copia os guardados ilegíveis para as chaves próprias, se houver algum pendente.
    fn preservar_ilegiveis(&mut self, storage: &mut dyn eframe::Storage) {
        preservar(&mut self.ilegiveis, storage);
    }
}

/// Copia os guardados ilegíveis pendentes (se há) para as chaves próprias, antes de qualquer gravação.
fn preservar(ilegiveis: &mut Vec<Ilegivel>, storage: &mut dyn eframe::Storage) {
    for ilegivel in ilegiveis.drain(..) {
        persistencia::preservar_ilegivel(storage, ilegivel);
    }
}

/// O que mudou no quadro e por isso se grava.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mudou {
    caderno: bool,
    historico: bool,
    progresso: bool,
    cadastro: bool,
}

/// Os quatro guardados do app, por referência.
#[derive(Clone, Copy)]
struct Guardados<'a> {
    caderno: &'a CadernoErros,
    historico: &'a HistoricoDeProvas,
    progresso: &'a ProgressoDaTrilha,
    cadastro: &'a Cadastro,
}

/// Fim de cada quadro: preserva os guardados ilegíveis (uma vez, antes da 1ª gravação) e grava só o que mudou.
fn persistir(
    storage: &mut dyn eframe::Storage,
    ilegiveis: &mut Vec<Ilegivel>,
    guardados: Guardados<'_>,
    mudou: Mudou,
) {
    preservar(ilegiveis, storage);
    if mudou.caderno {
        persistencia::salvar(storage, guardados.caderno);
    }
    if mudou.historico {
        persistencia::salvar_historico(storage, guardados.historico);
    }
    if mudou.progresso {
        persistencia::salvar_progresso(storage, guardados.progresso);
    }
    if mudou.cadastro {
        persistencia::salvar_cadastro(storage, guardados.cadastro);
    }
}

impl eframe::App for OlimpicApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if self.grava() {
            self.estado.definir_hoje(hoje::hoje());
        }
        let agora = ui.input(|i| i.time);
        if let Some(vozes) = voz::vozes_se_mudaram() {
            self.estado.informar_vozes(&vozes);
        }
        for id in voz::drenar_fins() {
            self.estado.fim_da_fala(id, agora);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| cena_sala(ui, &mut self.estado));
        self.estado.drenar_eventos();
        self.estado.drenar_eventos_sessao();
        voz::executar(ui.ctx(), self.estado.drenar_pedidos_voz());
        // O `CreationContext` só dá `&dyn Storage`: a cópia do caderno ilegível sai aqui, no 1º quadro, antes de
        // gravar.
        if self.grava()
            && let Some(storage) = frame.storage_mut()
        {
            let mudou = Mudou {
                caderno: self.estado.tomar_caderno_mudou(),
                historico: self.estado.tomar_historico_mudou(),
                progresso: self.estado.tomar_progresso_mudou(),
                cadastro: self.estado.tomar_cadastro_mudou(),
            };
            persistir(
                storage,
                &mut self.ilegiveis,
                Guardados {
                    caderno: self.estado.caderno(),
                    historico: self.estado.historico(),
                    progresso: self.estado.progresso(),
                    cadastro: self.estado.cadastro(),
                },
                mudou,
            );
        }
    }

    /// No modo vitrine o relógio fica parado no instante do roteiro e as animações ficam desligadas (um fade-in congelado
    /// deixaria a captura quase transparente), e a captura sai sempre igual.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if let Some(instante) = self.vitrine {
            raw_input.time = Some(instante);
            vitrine::sem_animacao(ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.grava() {
            return;
        }
        self.preservar_ilegiveis(storage);
        persistencia::salvar(storage, self.estado.caderno());
        persistencia::salvar_historico(storage, self.estado.historico());
        persistencia::salvar_progresso(storage, self.estado.progresso());
        persistencia::salvar_cadastro(storage, self.estado.cadastro());
    }

    /// O app não restaura foco, janela nem estado da egui entre sessões: só o caderno, o histórico, o progresso da
    /// trilha e o cadastro são guardados; os três primeiros são da turma inteira (cada registro leva o id e o nome do
    /// aluno; o aluno em foco não é guardado e a sala abre sempre com o 1º aluno do cadastro).
    fn persist_egui_memory(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::Storage as _;
    use olimpic_core::cadastro::{CHAVE_CADASTRO, CHAVE_CADASTRO_ILEGIVEL};
    use olimpic_core::caderno::{CHAVE_CADERNO, CHAVE_CADERNO_ILEGIVEL};
    use olimpic_core::historico::{CHAVE_HISTORICO, CHAVE_HISTORICO_ILEGIVEL};
    use olimpic_core::trilha::{CHAVE_PROGRESSO, CHAVE_PROGRESSO_ILEGIVEL};
    use persistencia::ArmazemEmMemoria;
    use std::collections::BTreeMap;

    /// O modo vitrine não grava no armazenamento do usuário e para o relógio no instante do roteiro. Falharia se
    /// `grava()` fosse sempre verdadeiro (a vitrine sobrescreveria o caderno e a turma de quem abre `?vitrine=`).
    #[test]
    fn vitrine_nao_grava_nem_le() {
        use eframe::App as _;

        let mut normal = OlimpicApp::default();
        assert!(normal.grava());
        let mut entrada = egui::RawInput::default();
        let ctx_normal = egui::Context::default();
        normal.raw_input_hook(&ctx_normal, &mut entrada);
        assert_eq!(entrada.time, None);
        assert!(ctx_normal.global_style().animation_time > 0.0);

        let tela = vitrine::TelaDaVitrine::ProvaFolha;
        let (_, instante) = vitrine::montar(tela);
        let mut app = OlimpicApp::da_vitrine(tela);
        assert!(!app.grava());
        let mut entrada = egui::RawInput::default();
        let ctx_vitrine = egui::Context::default();
        app.raw_input_hook(&ctx_vitrine, &mut entrada);
        assert_eq!(entrada.time, Some(instante));
        assert_eq!(ctx_vitrine.global_style().animation_time, 0.0);
        // `save` volta sem gravar.
        let mut armazem = ArmazemEmMemoria::default();
        app.save(&mut armazem);
        for chave in [
            CHAVE_CADERNO,
            CHAVE_HISTORICO,
            CHAVE_PROGRESSO,
            CHAVE_CADASTRO,
        ] {
            assert_eq!(armazem.get_string(chave), None);
        }
    }

    #[test]
    fn consulta_da_vitrine_ignora_id_invalido() {
        let consulta = |v: &str| BTreeMap::from([("vitrine".to_owned(), vec![v.to_owned()])]);
        assert_eq!(
            vitrine::tela_da_consulta(&consulta("prova-folha")),
            Some(vitrine::TelaDaVitrine::ProvaFolha)
        );
        assert_eq!(vitrine::tela_da_consulta(&consulta("nao-existe")), None);
        assert_eq!(vitrine::tela_da_consulta(&BTreeMap::new()), None);
    }

    #[test]
    fn persistir_copia_os_ilegiveis_e_grava_so_o_que_mudou() {
        let mut armazem = ArmazemEmMemoria::default();
        let caderno = CadernoErros::default();
        let historico = HistoricoDeProvas::default();
        let progresso = ProgressoDaTrilha::default();
        let cadastro = Cadastro::default();
        let guardados = Guardados {
            caderno: &caderno,
            historico: &historico,
            progresso: &progresso,
            cadastro: &cadastro,
        };
        let mut ilegiveis = vec![
            Ilegivel {
                chave_copia: CHAVE_CADERNO_ILEGIVEL,
                texto: "{ quebrado".to_string(),
            },
            Ilegivel {
                chave_copia: CHAVE_HISTORICO_ILEGIVEL,
                texto: "{ outro".to_string(),
            },
            Ilegivel {
                chave_copia: CHAVE_PROGRESSO_ILEGIVEL,
                texto: "{ terceiro".to_string(),
            },
            Ilegivel {
                chave_copia: CHAVE_CADASTRO_ILEGIVEL,
                texto: "{ quarto".to_string(),
            },
        ];
        let nada = Mudou {
            caderno: false,
            historico: false,
            progresso: false,
            cadastro: false,
        };
        // Sem mudança: só as cópias dos ilegíveis, nada de gravar por cima.
        persistir(&mut armazem, &mut ilegiveis, guardados, nada);
        assert!(ilegiveis.is_empty());
        for (chave, texto) in [
            (CHAVE_CADERNO_ILEGIVEL, "{ quebrado"),
            (CHAVE_HISTORICO_ILEGIVEL, "{ outro"),
            (CHAVE_PROGRESSO_ILEGIVEL, "{ terceiro"),
            (CHAVE_CADASTRO_ILEGIVEL, "{ quarto"),
        ] {
            assert_eq!(armazem.get_string(chave).as_deref(), Some(texto));
        }
        for chave in [
            CHAVE_CADERNO,
            CHAVE_HISTORICO,
            CHAVE_PROGRESSO,
            CHAVE_CADASTRO,
        ] {
            assert_eq!(armazem.get_string(chave), None);
        }
        // Cada um muda sozinho: só a chave dele é gravada, sem tocar nas cópias.
        let so_o_caderno = Mudou {
            caderno: true,
            ..nada
        };
        persistir(&mut armazem, &mut ilegiveis, guardados, so_o_caderno);
        assert_eq!(armazem.get_string(CHAVE_CADERNO), Some(caderno.para_json()));
        assert_eq!(armazem.get_string(CHAVE_HISTORICO), None);
        assert_eq!(armazem.get_string(CHAVE_PROGRESSO), None);
        assert_eq!(armazem.get_string(CHAVE_CADASTRO), None);
        assert_eq!(
            armazem.get_string(CHAVE_CADERNO_ILEGIVEL).as_deref(),
            Some("{ quebrado")
        );
        let so_o_historico = Mudou {
            historico: true,
            ..nada
        };
        persistir(&mut armazem, &mut ilegiveis, guardados, so_o_historico);
        assert_eq!(
            armazem.get_string(CHAVE_HISTORICO),
            Some(historico.para_json())
        );
        assert_eq!(armazem.get_string(CHAVE_PROGRESSO), None);
        let so_o_progresso = Mudou {
            progresso: true,
            ..nada
        };
        persistir(&mut armazem, &mut ilegiveis, guardados, so_o_progresso);
        assert_eq!(
            armazem.get_string(CHAVE_PROGRESSO),
            Some(progresso.para_json())
        );
        assert_eq!(armazem.get_string(CHAVE_CADASTRO), None);
        let so_o_cadastro = Mudou {
            cadastro: true,
            ..nada
        };
        persistir(&mut armazem, &mut ilegiveis, guardados, so_o_cadastro);
        assert_eq!(
            armazem.get_string(CHAVE_CADASTRO),
            Some(cadastro.para_json())
        );
    }
}
