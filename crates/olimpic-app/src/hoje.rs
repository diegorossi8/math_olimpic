//! A data de hoje, lida do relógio do sistema e entregue ao core (que nunca lê o relógio).

use olimpic_core::data::Data;

/// No navegador: a data **local** (`Date`), que é o dia que o aluno vê. No nativo: a data UTC. Se a leitura falhar,
/// devolve a época com um `log::warn!` (a agenda do caderno fica errada, mas o app segue).
#[cfg(target_arch = "wasm32")]
pub fn hoje() -> Data {
    let agora = web_sys::js_sys::Date::new_0();
    let ano = i32::try_from(agora.get_full_year()).ok();
    let mes = u8::try_from(agora.get_month() + 1).ok();
    let dia = u8::try_from(agora.get_date()).ok();
    match (ano, mes, dia) {
        (Some(a), Some(m), Some(d)) => Data::civil(a, m, d),
        _ => None,
    }
    .unwrap_or_else(sem_data)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn hoje() -> Data {
    use std::time::{SystemTime, UNIX_EPOCH};

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs() / 86_400).ok())
        .and_then(Data::de_dias)
        .unwrap_or_else(sem_data)
}

fn sem_data() -> Data {
    log::warn!("não consegui ler a data de hoje; usando 01/01/1970");
    Data::EPOCA
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn hoje_e_depois_de_2024() {
        assert!(hoje() > Data::civil(2024, 1, 1).unwrap());
    }
}
