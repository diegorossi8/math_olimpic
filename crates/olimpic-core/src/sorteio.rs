//! Sorteio determinístico: gerador congruencial linear com semente **sempre injetada** (regra 3 do `CLAUDE.md`: nada de
//! relógio nem aleatoriedade escondidos no core). Sem `rand`.

/// Gerador congruencial linear. A semente é o estado inicial.
pub(crate) struct Lcg(pub u64);

impl Lcg {
    /// Um número em `0..limite` (`limite` > 0).
    pub(crate) fn proximo(&mut self, limite: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % limite
    }

    /// Embaralha `itens` no lugar (Fisher–Yates, de trás para a frente).
    pub(crate) fn embaralhar<T>(&mut self, itens: &mut [T]) {
        for i in (1..itens.len()).rev() {
            let j = self.proximo(i as u64 + 1) as usize;
            itens.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesma_semente_mesma_sequencia() {
        let (mut a, mut b) = (Lcg(42), Lcg(42));
        let sa: Vec<u64> = (0..10).map(|_| a.proximo(1000)).collect();
        let sb: Vec<u64> = (0..10).map(|_| b.proximo(1000)).collect();
        assert_eq!(sa, sb);
        assert!(sa.iter().all(|&x| x < 1000));
    }

    #[test]
    fn embaralhar_e_permutacao() {
        let mut v: Vec<u32> = (0..20).collect();
        Lcg(7).embaralhar(&mut v);
        let mut ordenado = v.clone();
        ordenado.sort_unstable();
        assert_eq!(ordenado, (0..20).collect::<Vec<u32>>());
    }

    #[test]
    fn embaralhar_muda_com_a_semente() {
        let base: Vec<u32> = (0..20).collect();
        let (mut a, mut b, mut c) = (base.clone(), base.clone(), base.clone());
        Lcg(1).embaralhar(&mut a);
        Lcg(2).embaralhar(&mut b);
        Lcg(1).embaralhar(&mut c);
        assert_ne!(a, b);
        assert_eq!(a, c);
        assert_ne!(a, base);
    }
}
