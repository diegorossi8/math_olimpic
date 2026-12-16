//! Executor da voz do professor: traduz os pedidos do core (`PedidoVoz`) em fala do navegador (`speechSynthesis`) e
//! devolve ao core o fim de cada fala. Nenhuma regra mora aqui; o core decide o que falar, quando calar e quando a
//! aula segue.
//!
//! - **Fila sem `cancel`:** `Falar` põe um `SpeechSynthesisUtterance` por trecho na fila do navegador, que os
//!   encadeia sozinho. Só `Calar` chama `cancel`; assim a frase seguinte começa logo depois da anterior.
//! - **Ids:** o `onend` do **último** trecho de uma fala empurra o `IdFala` em `FINS`; o app o drena a cada quadro
//!   ([`drenar_fins`]) e o repassa à regência, que ignora ids que não são os da fala atual.
//! - **Referências vivas:** o Chrome pode coletar uma utterance sem referência antes do `onend`. Cada fala guarda em
//!   `VIVAS` as utterances e os `Closure` dos seus trechos até o fim (ou até `Calar`), quando os handlers são
//!   desligados antes de soltar os `Closure` (o `cancel` dispara `onerror` depois, e um `Closure` solto não pode
//!   ser chamado).
//! - **`onerror`:** `interrupted` e `canceled` são o `cancel` (ignorados); qualquer outro erro vira `log::warn!` e
//!   conta como fim da fala (o piso da regra 15 do motor segura a legenda). Sem `speechSynthesis`, cada `Falar` também
//!   termina na hora.
//! - **Vozes:** `getVoices()` começa vazio no Chrome e se enche depois; [`vozes_se_mudaram`] compara a quantidade a
//!   cada quadro e entrega a lista quando ela muda.
//!
//! Fora do navegador (testes, app nativo) as três funções existem e não fazem nada.

use eframe::egui;
use olimpic_core::motor::{IdFala, PedidoVoz};
use olimpic_core::voz::VozDisponivel;

#[cfg(target_arch = "wasm32")]
mod navegador {
    use std::cell::{Cell, RefCell};

    use eframe::egui;

    use olimpic_core::motor::{IdFala, PedidoVoz};
    use olimpic_core::voz::{VOZ_IDIOMA, VozDisponivel};
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen::closure::Closure;
    use web_sys::{
        SpeechSynthesis, SpeechSynthesisErrorCode, SpeechSynthesisErrorEvent,
        SpeechSynthesisUtterance, SpeechSynthesisVoice,
    };

    /// Um trecho na fila do navegador, com os handlers que precisam continuar vivos.
    struct Trecho {
        fala: SpeechSynthesisUtterance,
        _fim: Option<Closure<dyn FnMut()>>,
        _erro: Closure<dyn FnMut(SpeechSynthesisErrorEvent)>,
    }

    /// Uma fala pedida, ainda sem fim.
    struct Viva {
        id: IdFala,
        trechos: Vec<Trecho>,
    }

    impl Viva {
        /// Desliga os handlers (antes de os `Closure` serem soltos).
        fn desligar(self) {
            for t in self.trechos {
                t.fala.set_onend(None);
                t.fala.set_onerror(None);
            }
        }
    }

    thread_local! {
        static FINS: RefCell<Vec<IdFala>> = const { RefCell::new(Vec::new()) };
        static VIVAS: RefCell<Vec<Viva>> = const { RefCell::new(Vec::new()) };
        static QTD_VOZES: Cell<Option<u32>> = const { Cell::new(None) };
    }

    fn sintese() -> Option<SpeechSynthesis> {
        web_sys::window().and_then(|w| w.speech_synthesis().ok())
    }

    fn vozes(sintese: &SpeechSynthesis) -> Vec<SpeechSynthesisVoice> {
        sintese
            .get_voices()
            .iter()
            .filter_map(|v| v.dyn_into::<SpeechSynthesisVoice>().ok())
            .collect()
    }

    fn empurrar_fim(id: IdFala) {
        FINS.with(|f| f.borrow_mut().push(id));
    }

    /// Pede ao navegador cada trecho, em ordem, e guarda o que precisa ficar vivo.
    fn falar(
        ctx: &egui::Context,
        sintese: &SpeechSynthesis,
        id: IdFala,
        trechos: &[String],
        taxa: f32,
        voz: Option<&str>,
    ) {
        let voz = voz.and_then(|nome| vozes(sintese).into_iter().find(|v| v.name() == nome));
        let ultimo = trechos.len().saturating_sub(1);
        let mut vivos = Vec::with_capacity(trechos.len());
        for (i, texto) in trechos.iter().enumerate() {
            let fala = match SpeechSynthesisUtterance::new_with_text(texto) {
                Ok(fala) => fala,
                Err(e) => {
                    log::warn!("voz: não criei a fala: {e:?}");
                    empurrar_fim(id);
                    ctx.request_repaint();
                    break;
                }
            };
            fala.set_lang(VOZ_IDIOMA);
            fala.set_rate(taxa);
            fala.set_voice(voz.as_ref());
            let fim = (i == ultimo).then(|| {
                let ctx = ctx.clone();
                let fim = Closure::<dyn FnMut()>::new(move || {
                    empurrar_fim(id);
                    ctx.request_repaint();
                });
                fala.set_onend(Some(fim.as_ref().unchecked_ref()));
                fim
            });
            let erro = {
                let ctx = ctx.clone();
                Closure::<dyn FnMut(SpeechSynthesisErrorEvent)>::new(
                    move |e: SpeechSynthesisErrorEvent| match e.error() {
                        SpeechSynthesisErrorCode::Canceled
                        | SpeechSynthesisErrorCode::Interrupted => {}
                        outro => {
                            log::warn!("voz: erro do navegador: {outro:?}");
                            empurrar_fim(id);
                            ctx.request_repaint();
                        }
                    },
                )
            };
            fala.set_onerror(Some(erro.as_ref().unchecked_ref()));
            sintese.speak(&fala);
            vivos.push(Trecho {
                fala,
                _fim: fim,
                _erro: erro,
            });
        }
        VIVAS.with(|v| v.borrow_mut().push(Viva { id, trechos: vivos }));
    }

    pub fn executar(ctx: &egui::Context, pedidos: Vec<PedidoVoz>) {
        if pedidos.is_empty() {
            return;
        }
        let sintese = sintese();
        if sintese.is_none() {
            log::warn!("voz: o navegador não tem speechSynthesis");
        }
        for pedido in pedidos {
            match (pedido, sintese.as_ref()) {
                (PedidoVoz::Calar, Some(sintese)) => {
                    VIVAS.with(|v| v.borrow_mut().drain(..).for_each(Viva::desligar));
                    sintese.cancel();
                }
                (
                    PedidoVoz::Falar {
                        id,
                        trechos,
                        taxa,
                        voz,
                    },
                    Some(sintese),
                ) => {
                    falar(ctx, sintese, id, &trechos, taxa, voz.as_deref());
                }
                (PedidoVoz::Falar { id, .. }, None) => {
                    empurrar_fim(id);
                    ctx.request_repaint();
                }
                (PedidoVoz::Calar, None) => {}
            }
        }
    }

    pub fn drenar_fins() -> Vec<IdFala> {
        let ids = FINS.with(|f| std::mem::take(&mut *f.borrow_mut()));
        if !ids.is_empty() {
            VIVAS.with(|v| {
                let (acabadas, ativas): (Vec<Viva>, Vec<Viva>) =
                    std::mem::take(&mut *v.borrow_mut())
                        .into_iter()
                        .partition(|viva| ids.contains(&viva.id));
                *v.borrow_mut() = ativas;
                acabadas.into_iter().for_each(Viva::desligar);
            });
        }
        ids
    }

    pub fn vozes_se_mudaram() -> Option<Vec<VozDisponivel>> {
        let sintese = sintese()?;
        let quantidade = sintese.get_voices().length();
        if QTD_VOZES.get() == Some(quantidade) {
            return None;
        }
        QTD_VOZES.set(Some(quantidade));
        Some(
            vozes(&sintese)
                .iter()
                .map(|v| VozDisponivel {
                    nome: v.name(),
                    idioma: v.lang(),
                    local: v.local_service(),
                })
                .collect(),
        )
    }
}

/// Executa os pedidos, em ordem. `Calar` cancela a fila; `Falar` põe os trechos na fila, na taxa e na voz pedidas.
#[cfg(target_arch = "wasm32")]
pub fn executar(ctx: &egui::Context, pedidos: Vec<PedidoVoz>) {
    navegador::executar(ctx, pedidos);
}

/// Os ids das falas que terminaram desde a última chamada.
#[cfg(target_arch = "wasm32")]
pub fn drenar_fins() -> Vec<IdFala> {
    navegador::drenar_fins()
}

/// A lista de vozes do navegador, se a quantidade mudou desde a última chamada.
#[cfg(target_arch = "wasm32")]
pub fn vozes_se_mudaram() -> Option<Vec<VozDisponivel>> {
    navegador::vozes_se_mudaram()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn executar(_ctx: &egui::Context, pedidos: Vec<PedidoVoz>) {
    let _ = pedidos;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn drenar_fins() -> Vec<IdFala> {
    Vec::new()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn vozes_se_mudaram() -> Option<Vec<VozDisponivel>> {
    None
}
