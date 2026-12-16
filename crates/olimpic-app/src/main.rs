//! Ponto de entrada: janela nativa (Windows) e WASM no navegador.

use olimpic_app::OlimpicApp;
#[cfg(not(target_arch = "wasm32"))]
use olimpic_core::identidade;

/// Ids do `index.html` (só estes dois lugares os conhecem).
#[cfg(target_arch = "wasm32")]
mod ids {
    pub const CANVAS: &str = "olimpic_canvas";
    pub const CARREGANDO: &str = "carregando";
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        &identidade::titulo_janela(),
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(OlimpicApp::novo(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    wasm_bindgen_futures::spawn_local(async {
        let documento = web_sys::window()
            .and_then(|w| w.document())
            .expect("sem window/document");
        let canvas = documento
            .get_element_by_id(ids::CANVAS)
            .unwrap_or_else(|| panic!("canvas #{} não encontrado", ids::CANVAS))
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .unwrap_or_else(|_| panic!("#{} não é um canvas", ids::CANVAS));

        let resultado = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(OlimpicApp::novo(cc)))),
            )
            .await;

        let carregando = documento.get_element_by_id(ids::CARREGANDO);
        match resultado {
            Ok(()) => {
                if let Some(el) = carregando {
                    el.remove();
                }
            }
            Err(erro) => {
                if let Some(el) = carregando {
                    el.set_text_content(Some(
                        "Falha ao iniciar o Olimpic. Veja o console do navegador.",
                    ));
                }
                log::error!("falha ao iniciar o app: {erro:?}");
            }
        }
    });
}
