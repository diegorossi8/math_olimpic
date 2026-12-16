//! A nota de uma prova pela regra oficial ([`RegraDaNota`]). As contas são em **centésimos de ponto** (`i64`) e só no
//! fim viram [`Numero`] exato: nada de `f64`.

use super::Modo;
use crate::aula::Numero;
use crate::banco::RegraDaNota;

/// Como uma questão foi respondida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acerto {
    Certo,
    Errado,
    EmBranco,
}

/// Os pontos de uma questão de `valor`, em centésimos. Certa: `+valor`. Errada: nada na soma, `−valor × pct/100` com
/// desconto. Em branco: 0. (Em `MelhoresN` a questão vale o que a correção der; aqui, como na soma.)
pub fn pontos(regra: RegraDaNota, valor: u32, acerto: Acerto) -> i64 {
    let valor = i64::from(valor);
    match (regra, acerto) {
        (_, Acerto::EmBranco) => 0,
        (_, Acerto::Certo) => valor * 100,
        (RegraDaNota::ComDesconto { desconto_pct, .. }, Acerto::Errado) => {
            -(valor * i64::from(desconto_pct))
        }
        (_, Acerto::Errado) => 0,
    }
}

/// A nota leva o bônus da regra? Só o simulado completo: o bônus é o piso da prova inteira, não de um treino.
pub fn leva_bonus(modo: Modo) -> bool {
    modo == Modo::Simulado
}

/// A nota total a partir dos pontos (em centésimos) de cada questão. `com_bonus`: soma o bônus da regra com desconto;
/// só o simulado completo o recebe (o bônus é o piso da prova inteira, não de um treino). `MelhoresN(n)` soma as `n`
/// maiores pontuações.
pub fn total(regra: RegraDaNota, pontos: &[i64], com_bonus: bool) -> Numero {
    let centesimos: i64 = match regra {
        RegraDaNota::Soma => pontos.iter().sum(),
        RegraDaNota::ComDesconto { bonus, .. } => {
            pontos.iter().sum::<i64>() + if com_bonus { i64::from(bonus) * 100 } else { 0 }
        }
        RegraDaNota::MelhoresN(n) => {
            let mut ordenados = pontos.to_vec();
            ordenados.sort_unstable_by(|a, b| b.cmp(a));
            ordenados.iter().take(n).sum()
        }
    };
    em_centesimos(centesimos)
}

/// A maior nota possível numa prova com questões de `valores` (todas certas).
pub fn maxima(regra: RegraDaNota, valores: &[u32], com_bonus: bool) -> Numero {
    let pontos: Vec<i64> = valores
        .iter()
        .map(|&v| self::pontos(regra, v, Acerto::Certo))
        .collect();
    total(regra, &pontos, com_bonus)
}

/// `centesimos / 100` como [`Numero`] (as notas de uma prova cabem folgadas no limite do número).
pub fn em_centesimos(centesimos: i64) -> Numero {
    Numero::fracao(centesimos, 100).expect("uma nota em centésimos cabe no limite do número")
}

/// A nota como o aluno a lê, com vírgula: `70,5`, `17,25`, `120`, `-0,75`. Só trata o que sai de centésimos
/// (denominador 1, 2, 4, 5, 10, 20, 25, 50 ou 100); outro denominador cai na fração (`1/3`).
pub fn texto_da_nota(nota: &Numero) -> String {
    let (num, den) = (nota.numerador(), nota.denominador());
    if den == 0 || 100 % den != 0 {
        return nota.to_string();
    }
    let centesimos = num * (100 / den);
    let sinal = if centesimos < 0 { "-" } else { "" };
    let (inteira, frac) = (centesimos.abs() / 100, centesimos.abs() % 100);
    match frac {
        0 => format!("{sinal}{inteira}"),
        f if f % 10 == 0 => format!("{sinal}{inteira},{}", f / 10),
        f => format!("{sinal}{inteira},{f:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco::Estilo;

    const CANGURU: RegraDaNota = RegraDaNota::ComDesconto {
        desconto_pct: 25,
        bonus: 24,
    };

    /// Os pontos de `certas`, `erradas` e `brancas` questões de `valor`.
    fn grupo(
        regra: RegraDaNota,
        valor: u32,
        certas: usize,
        erradas: usize,
        brancas: usize,
    ) -> Vec<i64> {
        [
            (Acerto::Certo, certas),
            (Acerto::Errado, erradas),
            (Acerto::EmBranco, brancas),
        ]
        .into_iter()
        .flat_map(|(a, n)| std::iter::repeat_n(pontos(regra, valor, a), n))
        .collect()
    }

    fn nota(n: &Numero) -> String {
        texto_da_nota(n)
    }

    #[test]
    fn bonus_so_no_simulado() {
        assert!(leva_bonus(Modo::Simulado));
        assert!(!leva_bonus(Modo::Treino));
    }

    #[test]
    fn canguru_vinte_e_quatro_respostas_conhecidas() {
        // 3 pontos: 6 certas, 1 errada, 1 em branco = 18 − 0,75 = 17,25
        // 4 pontos: 5 certas, 2 erradas, 1 em branco = 20 − 2 = 18
        // 5 pontos: 3 certas, 3 erradas, 2 em branco = 15 − 3,75 = 11,25
        let mut todos = grupo(CANGURU, 3, 6, 1, 1);
        assert_eq!(total(CANGURU, &todos, false), em_centesimos(1725));
        todos.extend(grupo(CANGURU, 4, 5, 2, 1));
        todos.extend(grupo(CANGURU, 5, 3, 3, 2));
        assert_eq!(todos.len(), 24);
        assert_eq!(nota(&total(CANGURU, &todos, true)), "70,5");
        assert_eq!(total(CANGURU, &todos, true), Numero::ler("70,5").unwrap());
    }

    #[test]
    fn canguru_tudo_certo_120_tudo_errado_0_em_branco_24() {
        let valores = {
            let f = Estilo::Canguru.formato();
            f.valores.do_simulado(f.questoes).unwrap()
        };
        let por = |a| -> Vec<i64> { valores.iter().map(|&v| pontos(CANGURU, v, a)).collect() };
        assert_eq!(nota(&total(CANGURU, &por(Acerto::Certo), true)), "120");
        // errar tudo: −25% de 96 = −24, mais o bônus de 24
        assert_eq!(nota(&total(CANGURU, &por(Acerto::Errado), true)), "0");
        assert_eq!(nota(&total(CANGURU, &por(Acerto::EmBranco), true)), "24");
    }

    #[test]
    fn obmep_soma_das_certas() {
        let mut p = grupo(RegraDaNota::Soma, 1, 13, 5, 2);
        assert_eq!(p.len(), 20);
        assert_eq!(nota(&total(RegraDaNota::Soma, &p, true)), "13");
        p.clear();
        assert_eq!(nota(&total(RegraDaNota::Soma, &p, true)), "0");
    }

    #[test]
    fn melhores_n_soma_as_maiores() {
        let opm = RegraDaNota::MelhoresN(5);
        // [2,0,3,5,1,4,6]: as cinco maiores são 6+5+4+3+2 = 20
        let p: Vec<i64> = [2, 0, 3, 5, 1, 4, 6].iter().map(|v| v * 100).collect();
        assert_eq!(nota(&total(opm, &p, true)), "20");
        assert_eq!(nota(&total(opm, &p[..3], true)), "5");
    }

    #[test]
    fn treino_sem_bonus() {
        let errada = pontos(CANGURU, 3, Acerto::Errado);
        assert_eq!(errada, -75);
        assert_eq!(nota(&total(CANGURU, &[errada], false)), "-0,75");
        assert_eq!(nota(&total(CANGURU, &[errada], true)), "23,25");
    }

    #[test]
    fn maxima_por_estilo() {
        let obmep = [1_u32; 20];
        assert_eq!(nota(&maxima(RegraDaNota::Soma, &obmep, true)), "20");
        let canguru = {
            let f = Estilo::Canguru.formato();
            f.valores.do_simulado(f.questoes).unwrap()
        };
        assert_eq!(nota(&maxima(CANGURU, &canguru, true)), "120");
        assert_eq!(nota(&maxima(CANGURU, &canguru, false)), "96");
        assert_eq!(
            nota(&maxima(
                RegraDaNota::MelhoresN(5),
                &[2, 2, 3, 3, 4, 4, 6],
                true
            )),
            "20"
        );
    }

    #[test]
    fn texto_da_nota_com_virgula() {
        for (centesimos, texto) in [
            (7050, "70,5"),
            (1725, "17,25"),
            (12000, "120"),
            (-75, "-0,75"),
            (0, "0"),
            (5, "0,05"),
            (-1250, "-12,5"),
        ] {
            assert_eq!(nota(&em_centesimos(centesimos)), texto, "{centesimos}");
        }
        assert_eq!(texto_da_nota(&Numero::ler("1/3").unwrap()), "1/3");
    }
}
