//! Pesos: quanto cada tópico aparece em cada prova-alvo, medido na amostra classificada.
//!
//! O peso de um tópico numa prova é `questões do tópico / questões da amostra daquela prova`. O peso geral é a
//! **média simples** dos percentuais das provas-alvo, o que dá o mesmo voto a cada prova (uma prova com poucas
//! questões, como a OBM, pesa tanto quanto as de amostra grande). A conta é inteira e exata, em décimos de ponto
//! percentual, com arredondamento para cima na metade.

use super::MapaValido;
use crate::identidade::PROVAS_ALVO;

/// Questões de um tópico numa prova e total de questões classificadas daquela prova.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peso {
    pub questoes: u32,
    pub total: u32,
}

impl Peso {
    /// Percentual em décimos de ponto percentual (`123` = 12,3%); 0 se o total é 0.
    pub fn decimos(&self) -> u32 {
        percentual_decimos(self.questoes, self.total)
    }
}

/// `num / den` em décimos de ponto percentual, arredondando para cima na metade; `den` 0 dá 0 e o resultado que não
/// cabe em `u32` satura em `u32::MAX`. É a única conta de razão em décimos: o peso do tópico e a nota de um simulado
/// saem dela.
pub fn razao_decimos(num: u64, den: u64) -> u32 {
    if den == 0 {
        return 0;
    }
    let (num, den) = (u128::from(num), u128::from(den));
    let decimos = (2 * num * 1000 + den) / (2 * den);
    u32::try_from(decimos).unwrap_or(u32::MAX)
}

/// `q / t` em décimos de ponto percentual, arredondando para cima na metade.
pub fn percentual_decimos(q: u32, t: u32) -> u32 {
    razao_decimos(u64::from(q), u64::from(t))
}

/// Média simples de frações `(questões, total)`, em décimos de ponto percentual e sem erro de ponto flutuante.
/// Frações com total 0 ficam de fora da média.
pub fn media_decimos(fracoes: &[(u32, u32)]) -> u32 {
    let validas: Vec<(u128, u128)> = fracoes
        .iter()
        .filter(|(_, t)| *t > 0)
        .map(|&(q, t)| (u128::from(q), u128::from(t)))
        .collect();
    if validas.is_empty() {
        return 0;
    }
    // soma(q_p / t_p) / n = numerador / (n * produto(t)), com numerador = soma(q_p * produto(t_k, k != p)).
    let produto: u128 = validas.iter().map(|&(_, t)| t).product();
    let numerador: u128 = validas.iter().map(|&(q, t)| q * (produto / t)).sum();
    let denominador = validas.len() as u128 * produto;
    ((2 * 1000 * numerador + denominador) / (2 * denominador)) as u32
}

/// `123` vira `"12,3%"`. É a única função que formata percentual (colunas por prova e geral).
pub fn formatar_decimos(d: u32) -> String {
    format!("{},{}%", d / 10, d % 10)
}

impl MapaValido {
    /// Total de questões classificadas da prova-alvo `prova`: o denominador de todo peso dela.
    pub fn total_da_prova(&self, prova: &str) -> u32 {
        self.mapa()
            .fontes
            .iter()
            .filter(|f| f.prova == prova)
            .map(|f| f.questoes)
            .sum()
    }

    /// Peso do tópico na prova-alvo `prova` (nome em [`PROVAS_ALVO`]); soma todas as fontes da prova.
    pub fn peso(&self, topico: &str, prova: &str) -> Peso {
        let mapa = self.mapa();
        let total = self.total_da_prova(prova);
        let questoes = mapa
            .classificacao
            .iter()
            .filter(|c| c.topico == topico)
            .filter(|c| self.fonte(&c.fonte).is_some_and(|f| f.prova == prova))
            .count() as u32;
        Peso { questoes, total }
    }

    /// Peso geral do tópico: média simples dos percentuais das provas-alvo, em décimos de ponto percentual.
    pub fn peso_geral_decimos(&self, topico: &str) -> u32 {
        let fracoes: Vec<(u32, u32)> = PROVAS_ALVO
            .iter()
            .map(|p| {
                let w = self.peso(topico, p.nome);
                (w.questoes, w.total)
            })
            .collect();
        media_decimos(&fracoes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curriculo::carregar;

    const MINIMO: &str = include_str!("../../tests/fixtures/curriculo/minimo.json");

    #[test]
    fn formata_decimos() {
        assert_eq!(formatar_decimos(0), "0,0%");
        assert_eq!(formatar_decimos(123), "12,3%");
        assert_eq!(formatar_decimos(1000), "100,0%");
        assert_eq!(formatar_decimos(5), "0,5%");
    }

    #[test]
    fn percentual_arredonda_para_cima_na_metade() {
        assert_eq!(percentual_decimos(1, 3), 333);
        assert_eq!(percentual_decimos(2, 3), 667);
        assert_eq!(percentual_decimos(1, 8), 125);
        // 1/16 = 6,25% = 62,5 décimos: sobe para 63.
        assert_eq!(percentual_decimos(1, 16), 63);
        assert_eq!(percentual_decimos(0, 5), 0);
        assert_eq!(percentual_decimos(5, 5), 1000);
        assert_eq!(percentual_decimos(3, 0), 0);
    }

    #[test]
    fn razao_decimos_casos_feitos_a_mao() {
        // 70,5 de 250 = 141/500 = 28,2%.
        assert_eq!(razao_decimos(141, 500), 282);
        assert_eq!(razao_decimos(1, 16), 63);
        assert_eq!(razao_decimos(0, 5), 0);
        assert_eq!(razao_decimos(3, 0), 0);
        // Sem estouro: o que não cabe em `u32` satura.
        assert_eq!(razao_decimos(u64::from(u32::MAX), 1), u32::MAX);
        assert_eq!(razao_decimos(u64::MAX, 1), u32::MAX);
        assert_eq!(razao_decimos(u64::MAX, u64::MAX), 1000);
    }

    #[test]
    fn media_de_um_caso_feito_a_mao() {
        // 1/2, 1/4, 0/2, 2/2: (50 + 25 + 0 + 100) / 4 = 43,75% = 437,5 décimos, que sobe para 438.
        assert_eq!(media_decimos(&[(1, 2), (1, 4), (0, 2), (2, 2)]), 438);
        // Média simples, não ponderada: 1/10 e 1/2 dão (10 + 50) / 2 = 30%, e não 2/12.
        assert_eq!(media_decimos(&[(1, 10), (1, 2)]), 300);
        assert_eq!(media_decimos(&[(1, 3)]), 333);
        assert_eq!(media_decimos(&[]), 0);
        assert_eq!(media_decimos(&[(0, 0), (1, 2)]), 500);
    }

    #[test]
    fn pesos_do_minimo_somam_o_total_de_cada_prova() {
        let mapa = carregar(MINIMO).expect("mínimo válido");
        for p in &PROVAS_ALVO {
            let soma: u32 = mapa
                .mapa()
                .topicos
                .iter()
                .map(|t| mapa.peso(&t.id, p.nome).questoes)
                .sum();
            let total = mapa.peso(&mapa.mapa().topicos[0].id, p.nome).total;
            assert_eq!(total, 2, "{}", p.nome);
            assert_eq!(soma, total, "{}", p.nome);
        }
    }

    #[test]
    fn peso_geral_do_minimo() {
        let mapa = carregar(MINIMO).expect("mínimo válido");
        let geral: u32 = mapa
            .mapa()
            .topicos
            .iter()
            .map(|t| mapa.peso_geral_decimos(&t.id))
            .sum();
        assert_eq!(geral, 1000);
        // O tópico só com evidência não pesa nada.
        assert_eq!(mapa.peso_geral_decimos("topico-c"), 0);
    }
}
