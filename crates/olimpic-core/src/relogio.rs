//! Relógio defensivo, compartilhado pela sessão e pelo motor da aula. O tempo entra de fora, em segundos
//! (`f64`, a mesma unidade de `egui::InputState::time`); aqui só se garante que ele nunca recua e que NaN e
//! infinito são ignorados.

/// Último instante visto. Começa em `0.0`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Relogio {
    ultimo: f64,
}

impl Relogio {
    /// Um relógio que já viu `inicio` (para o motor, que nasce no instante em que a aula começa).
    pub(crate) fn em(inicio: f64) -> Self {
        let mut r = Relogio::default();
        r.marcar(inicio);
        r
    }

    /// Momento seguro: nunca recua e nunca é NaN nem infinito. Guarda o resultado.
    pub(crate) fn marcar(&mut self, agora: f64) -> f64 {
        if agora.is_finite() && agora >= self.ultimo {
            self.ultimo = agora;
        }
        self.ultimo
    }

    /// `agora` sem mexer no estado: `agora.max(ultimo)` se for finito, senão `ultimo`.
    pub(crate) fn ver(&self, agora: f64) -> f64 {
        if agora.is_finite() {
            agora.max(self.ultimo)
        } else {
            self.ultimo
        }
    }

    /// O último instante guardado.
    pub(crate) fn ultimo(&self) -> f64 {
        self.ultimo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nao_recua() {
        let mut r = Relogio::default();
        assert_eq!(r.marcar(10.0), 10.0);
        assert_eq!(r.marcar(5.0), 10.0);
        assert_eq!(r.ver(5.0), 10.0);
        assert_eq!(r.ver(12.0), 12.0);
        assert_eq!(r.ultimo(), 10.0);
        assert_eq!(r.marcar(12.0), 12.0);
    }

    #[test]
    fn ignora_nao_finito() {
        let mut r = Relogio::em(7.0);
        assert_eq!(r.marcar(f64::NAN), 7.0);
        assert_eq!(r.marcar(f64::INFINITY), 7.0);
        assert_eq!(r.marcar(f64::NEG_INFINITY), 7.0);
        assert_eq!(r.ver(f64::NAN), 7.0);
        assert_eq!(r.ver(f64::INFINITY), 7.0);
        assert_eq!(r.ultimo(), 7.0);
    }
}
