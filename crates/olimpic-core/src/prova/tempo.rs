//! O tempo de uma prova (objetiva ou discursiva): o relógio que nunca recua, a pausa registrada, o tempo esgotado e o
//! tempo usado. **Fonte única das regras de tempo**; a [`crate::prova::Prova`] e a
//! [`crate::discursiva::folha::FolhaDiscursiva`] só embrulham um [`TempoDeProva`].
//!
//! # Regras
//!
//! - **Relógio:** `agora: f64`, em segundos (a mesma unidade do tempo da interface), entra em **toda** chamada; fica
//!   num [`Relogio`] que nunca recua e ignora NaN e infinito. A prova nasce num `inicio`. Nada aqui lê o relógio do
//!   sistema.
//! - **Pausa** (decisão 3 do plano de simulados: permitida e registrada): [`TempoDeProva::pausar`] congela o tempo;
//!   pausar de novo uma prova pausada não conta outra pausa. [`TempoDeProva::retomar`] volta a contar. O
//!   [`Encerramento`] traz o número de pausas.
//! - **Tempo esgotado:** quando o tempo usado (sem as pausas) chega à duração, [`TempoDeProva::avancar`] devolve o
//!   [`Encerramento`] com [`MotivoEntrega::TempoEsgotado`] e o tempo usado igual à duração (não ao `agora`, que pode
//!   vir atrasado).
//! - **Entrega:** [`TempoDeProva::entrega`] mede o tempo usado, sem as pausas.

use serde::{Deserialize, Serialize};

use crate::relogio::Relogio;

/// Aviso do resultado de uma prova que o tempo encerrou.
pub const AVISO_TEMPO_ESGOTADO: &str = "Tempo esgotado: a prova foi entregue sozinha.";

/// Por que a prova acabou (gravado no histórico como `"entregue"` ou `"tempo-esgotado"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MotivoEntrega {
    Entregue,
    TempoEsgotado,
}

/// Como o tempo da prova terminou: o que o resultado guarda do relógio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Encerramento {
    /// Tempo de prova gasto, sem as pausas.
    pub segundos_usados: f64,
    pub motivo: MotivoEntrega,
    pub pausas: u32,
}

impl Encerramento {
    /// A prova foi feita com pausa (a tela avisa: "feito com pausa").
    pub fn com_pausa(&self) -> bool {
        self.pausas > 0
    }
}

/// O tempo como o relógio da prova o mostra: `2:30:00`; os segundos arredondam para cima (`0:00:01` até zerar) e
/// tempo negativo ou inválido é `0:00:00`.
pub fn texto_do_tempo(segundos: f64) -> String {
    let total = if segundos.is_finite() && segundos > 0.0 {
        segundos.ceil() as u64
    } else {
        0
    };
    format!("{}:{:02}:{:02}", total / 3600, total / 60 % 60, total % 60)
}

/// A partir de quando o relógio avisa que o tempo está acabando: 5 minutos.
pub const ALERTA_FIM_DA_PROVA_S: f64 = 300.0;

/// O tempo está acabando: faltam no máximo [`ALERTA_FIM_DA_PROVA_S`] e a prova não está pausada (pausada, o relógio
/// parou e a pausa já tem o seu aviso).
pub fn relogio_acabando(restante: f64, pausada: bool) -> bool {
    !pausada && restante <= ALERTA_FIM_DA_PROVA_S
}

/// As linhas do resultado sobre o tempo: "Tempo usado: 1:13:20", o aviso de tempo esgotado e "Feito com pausa (n)".
pub fn linhas_do_tempo(e: &Encerramento) -> Vec<String> {
    let mut linhas = vec![format!(
        "Tempo usado: {}",
        texto_do_tempo(e.segundos_usados)
    )];
    if e.motivo == MotivoEntrega::TempoEsgotado {
        linhas.push(AVISO_TEMPO_ESGOTADO.to_string());
    }
    if e.com_pausa() {
        linhas.push(format!("Feito com pausa ({})", e.pausas));
    }
    linhas
}

/// O relógio de uma prova: início, duração e pausas.
#[derive(Debug, Clone)]
pub struct TempoDeProva {
    relogio: Relogio,
    inicio: f64,
    duracao: f64,
    /// Desde quando a prova está pausada.
    pausada_desde: Option<f64>,
    /// O tempo já passado em pausas encerradas.
    pausado: f64,
    pausas: u32,
}

impl TempoDeProva {
    /// Um relógio de `duracao` segundos que parte de `inicio`.
    pub fn novo(duracao: f64, inicio: f64) -> Self {
        let relogio = Relogio::em(inicio);
        Self {
            inicio: relogio.ultimo(),
            relogio,
            duracao,
            pausada_desde: None,
            pausado: 0.0,
            pausas: 0,
        }
    }

    /// A duração total, em segundos.
    pub fn duracao(&self) -> f64 {
        self.duracao
    }

    pub fn pausada(&self) -> bool {
        self.pausada_desde.is_some()
    }

    pub fn pausas(&self) -> u32 {
        self.pausas
    }

    /// Quanto falta, em segundos (nunca negativo). Não mexe no relógio.
    pub fn restante(&self, agora: f64) -> f64 {
        (self.duracao - self.usado(self.relogio.ver(agora))).max(0.0)
    }

    /// Avança o relógio até `agora`. `Ok(t)`: o instante seguro (o relógio nunca recua). `Err`: o tempo acabou e este
    /// é o encerramento (usado = duração).
    pub fn avancar(&mut self, agora: f64) -> Result<f64, Encerramento> {
        let t = self.relogio.marcar(agora);
        if self.usado(t) >= self.duracao {
            return Err(Encerramento {
                segundos_usados: self.duracao,
                motivo: MotivoEntrega::TempoEsgotado,
                pausas: self.pausas,
            });
        }
        Ok(t)
    }

    /// Congela o tempo no instante `t` (o de [`TempoDeProva::avancar`]). Pausar uma prova pausada não faz nada.
    pub fn pausar(&mut self, t: f64) {
        if self.pausada_desde.is_none() {
            self.pausada_desde = Some(t);
            self.pausas += 1;
        }
    }

    /// Volta a contar o tempo no instante `t`. Retomar uma prova que não está pausada não faz nada.
    pub fn retomar(&mut self, t: f64) {
        if let Some(desde) = self.pausada_desde.take() {
            self.pausado += t - desde;
        }
    }

    /// O encerramento de uma entrega no instante `t`: o tempo usado até ali, sem as pausas.
    pub fn entrega(&self, t: f64) -> Encerramento {
        Encerramento {
            segundos_usados: self.usado(t),
            motivo: MotivoEntrega::Entregue,
            pausas: self.pausas,
        }
    }

    /// O tempo de prova gasto até o instante `t` (sem as pausas).
    fn usado(&self, t: f64) -> f64 {
        let ate = self.pausada_desde.unwrap_or(t);
        (ate - self.inicio - self.pausado).clamp(0.0, self.duracao)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: f64 = 1000.0;

    #[test]
    fn alerta_so_ate_5_minutos_e_sem_pausa() {
        assert!(!relogio_acabando(301.0, false));
        assert!(relogio_acabando(300.0, false));
        assert!(relogio_acabando(0.0, false));
        assert!(!relogio_acabando(10.0, true));
    }

    #[test]
    fn pausa_congela_e_conta_uma_vez() {
        let mut t = TempoDeProva::novo(600.0, T0);
        assert_eq!(t.restante(T0 + 100.0), 500.0);
        let agora = t.avancar(T0 + 100.0).unwrap();
        t.pausar(agora);
        t.pausar(agora + 5.0);
        assert!(t.pausada());
        assert_eq!(t.pausas(), 1, "pausar pausada não conta outra pausa");
        assert_eq!(t.restante(T0 + 400.0), 500.0, "congelado");
        let agora = t.avancar(T0 + 400.0).unwrap();
        t.retomar(agora);
        t.retomar(agora + 1.0);
        assert!(!t.pausada());
        assert_eq!(t.restante(T0 + 460.0), 440.0);
        assert_eq!(t.pausas(), 1);
    }

    #[test]
    fn esgota_sem_contar_as_pausas() {
        let mut t = TempoDeProva::novo(600.0, T0);
        let agora = t.avancar(T0 + 100.0).unwrap();
        t.pausar(agora);
        let agora = t.avancar(T0 + 1000.0).unwrap();
        t.retomar(agora);
        // 100 s usados + 900 s de pausa: ainda faltam 500 s.
        assert_eq!(t.avancar(T0 + 1499.0), Ok(T0 + 1499.0));
        let fim = t.avancar(T0 + 1500.0).unwrap_err();
        assert_eq!(
            fim,
            Encerramento {
                segundos_usados: 600.0,
                motivo: MotivoEntrega::TempoEsgotado,
                pausas: 1
            }
        );
        // Atrasado: o usado é a duração, não o `agora`.
        assert_eq!(t.avancar(T0 + 9999.0).unwrap_err().segundos_usados, 600.0);
    }

    #[test]
    fn relogio_que_recua_ou_nan_nao_estraga() {
        let mut t = TempoDeProva::novo(600.0, T0);
        assert_eq!(t.avancar(T0 + 50.0), Ok(T0 + 50.0));
        assert_eq!(t.avancar(T0 + 10.0), Ok(T0 + 50.0), "não recua");
        assert_eq!(t.avancar(f64::NAN), Ok(T0 + 50.0));
        assert_eq!(t.avancar(f64::INFINITY), Ok(T0 + 50.0));
        assert_eq!(t.restante(f64::NAN), 550.0);
        assert_eq!(t.restante(T0), 550.0, "restante também não recua");
    }

    #[test]
    fn entrega_mede_o_tempo_usado() {
        let mut t = TempoDeProva::novo(600.0, T0);
        let a = t.avancar(T0 + 100.0).unwrap();
        t.pausar(a);
        let a = t.avancar(T0 + 300.0).unwrap();
        t.retomar(a);
        let a = t.avancar(T0 + 350.0).unwrap();
        let e = t.entrega(a);
        assert_eq!(e.segundos_usados, 150.0);
        assert_eq!(e.motivo, MotivoEntrega::Entregue);
        assert_eq!(e.pausas, 1);
        assert!(e.com_pausa());
    }

    #[test]
    fn linhas_do_tempo_dos_tres_casos() {
        let simples = Encerramento {
            segundos_usados: 4400.0,
            motivo: MotivoEntrega::Entregue,
            pausas: 0,
        };
        assert_eq!(linhas_do_tempo(&simples), ["Tempo usado: 1:13:20"]);
        let esgotado = Encerramento {
            segundos_usados: 9000.0,
            motivo: MotivoEntrega::TempoEsgotado,
            pausas: 0,
        };
        assert_eq!(
            linhas_do_tempo(&esgotado),
            ["Tempo usado: 2:30:00", AVISO_TEMPO_ESGOTADO]
        );
        let com_pausa = Encerramento {
            pausas: 2,
            ..simples
        };
        assert_eq!(
            linhas_do_tempo(&com_pausa),
            ["Tempo usado: 1:13:20", "Feito com pausa (2)"]
        );
    }

    #[test]
    fn texto_do_tempo_arredonda_para_cima() {
        assert_eq!(texto_do_tempo(9000.0), "2:30:00");
        assert_eq!(texto_do_tempo(0.2), "0:00:01");
        assert_eq!(texto_do_tempo(-3.0), "0:00:00");
        assert_eq!(texto_do_tempo(f64::NAN), "0:00:00");
    }
}
