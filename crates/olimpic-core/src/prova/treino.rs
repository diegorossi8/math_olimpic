//! O treino sorteado: questões de um estilo (e, se pedido, de um tópico) tiradas do banco por uma semente injetada,
//! com o tempo proporcional ao da prova oficial. O treino é do **tipo do estilo**: objetivas na OBMEP 1ª fase e no
//! Canguru, discursivas na OBMEP 2ª fase, na OBM e na OPM. Aqui mora também a conta do tempo de toda prova
//! ([`duracao`]) e os tamanhos que a capa do treino oferece ([`quantidades`]).

use std::collections::HashSet;

use super::{ErroProva, Modo};
use crate::banco::{Estilo, FormatoOficial, ListaValida, Questao};
use crate::data::Data;
use crate::sorteio::Lcg;

/// O que o aluno pede ao treino.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoTreino {
    pub estilo: Estilo,
    /// Só deste tópico (`None`: de qualquer um).
    pub topico: Option<String>,
    pub quantidade: usize,
}

/// As questões do `estilo` (do tipo do estilo) e do `topico`, se dado, das `listas`, na ordem das listas, sem repetir
/// id.
pub fn questoes_disponiveis<'a>(
    listas: &'a [ListaValida],
    estilo: Estilo,
    topico: Option<&str>,
) -> Vec<&'a Questao> {
    let mut vistos = HashSet::new();
    listas
        .iter()
        .flat_map(|l| l.lista().questoes.iter())
        .filter(|q| q.estilo == estilo && q.tipo() == estilo.formato().tipo)
        .filter(|q| topico.is_none_or(|t| q.topico == t))
        .filter(|q| vistos.insert(q.id.as_str()))
        .collect()
}

/// Sorteia `pedido.quantidade` questões com `semente` (a mesma semente dá o mesmo treino) e as põe em ordem de valor,
/// sem desfazer o sorteio entre as de mesmo valor (no Canguru o treino fica 3, 4, 5).
pub fn sortear(
    listas: &[ListaValida],
    pedido: &PedidoTreino,
    semente: u64,
) -> Result<Vec<Questao>, ErroProva> {
    if pedido.quantidade == 0 {
        return Err(ErroProva::SemQuestoes);
    }
    let mut escolhidas = questoes_disponiveis(listas, pedido.estilo, pedido.topico.as_deref());
    if escolhidas.len() < pedido.quantidade {
        return Err(ErroProva::PoucasQuestoes {
            pedidas: pedido.quantidade,
            disponiveis: escolhidas.len(),
        });
    }
    Lcg(semente).embaralhar(&mut escolhidas);
    escolhidas.truncate(pedido.quantidade);
    escolhidas.sort_by_key(|q| q.valor);
    Ok(escolhidas.into_iter().cloned().collect())
}

/// Os tópicos que têm questão no `estilo` (do tipo do estilo), cada um com quantas questões tem, na ordem da primeira
/// aparição nas `listas`, sem repetir id de questão.
pub fn topicos_disponiveis(listas: &[ListaValida], estilo: Estilo) -> Vec<(String, usize)> {
    let mut topicos: Vec<(String, usize)> = Vec::new();
    for q in questoes_disponiveis(listas, estilo, None) {
        match topicos.iter_mut().find(|(t, _)| *t == q.topico) {
            Some((_, n)) => *n += 1,
            None => topicos.push((q.topico.clone(), 1)),
        }
    }
    topicos
}

/// Os tamanhos de treino que a capa oferece: um quarto e metade do número de questões da prova oficial (para cima),
/// só os que cabem em `disponiveis`, sem repetir. Se nenhum cabe e há questão, só `disponiveis`; sem questão, nenhum.
pub fn quantidades(formato: &FormatoOficial, disponiveis: usize) -> Vec<usize> {
    let mut tamanhos: Vec<usize> = Vec::new();
    for n in [formato.questoes.div_ceil(4), formato.questoes.div_ceil(2)] {
        if n >= 1 && n <= disponiveis && !tamanhos.contains(&n) {
            tamanhos.push(n);
        }
    }
    if tamanhos.is_empty() && disponiveis > 0 {
        tamanhos.push(disponiveis);
    }
    tamanhos
}

/// Os tamanhos de treino do `estilo` (e do `topico`, se dado) que cabem nas `listas`: [`quantidades`] sobre as
/// questões de [`questoes_disponiveis`]. Vazio: não há questão para treinar.
pub fn tamanhos_do_treino(
    listas: &[ListaValida],
    estilo: Estilo,
    topico: Option<&str>,
) -> Vec<usize> {
    quantidades(
        estilo.formato(),
        questoes_disponiveis(listas, estilo, topico).len(),
    )
}

/// A semente do sorteio de um treino que começa em `agora` (segundos) no dia `hoje`: a mesma entrada dá a mesma
/// semente; instantes ou dias diferentes dão sementes diferentes. Quem chama injeta os dois; nada aqui lê o relógio.
pub fn semente_do_instante(agora: f64, hoje: Data) -> u64 {
    let mut z =
        agora.to_bits() ^ (i64::from(hoje.dias()) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    // Mistura final (SplitMix64): bits vizinhos do instante viram sementes bem diferentes.
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A duração de uma prova de `n` questões, em segundos: no simulado a oficial do estilo; no treino a proporcional
/// ([`minutos_proporcionais`]). **Fonte única** da conta, para a objetiva e a discursiva.
pub fn duracao(estilo: Estilo, modo: Modo, n: usize) -> f64 {
    let formato = estilo.formato();
    let minutos = match modo {
        Modo::Simulado => formato.minutos,
        Modo::Treino => minutos_proporcionais(formato, n),
    };
    f64::from(minutos) * 60.0
}

/// O tempo de um treino de `n` questões: o da prova oficial na mesma proporção, arredondado para cima (mínimo 1).
pub fn minutos_proporcionais(formato: &FormatoOficial, n: usize) -> u32 {
    let total = formato.questoes.max(1) as u64;
    let minutos = (u64::from(formato.minutos) * n as u64).div_ceil(total);
    u32::try_from(minutos).unwrap_or(u32::MAX).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco::TipoQuestao;
    use crate::teste_aux::simulado_de_teste;

    fn pedido(estilo: Estilo, topico: Option<&str>, quantidade: usize) -> PedidoTreino {
        PedidoTreino {
            estilo,
            topico: topico.map(str::to_string),
            quantidade,
        }
    }

    fn ids(qs: &[Questao]) -> Vec<&str> {
        qs.iter().map(|q| q.id.as_str()).collect()
    }

    #[test]
    fn mesma_semente_mesmo_treino() {
        let listas = [simulado_de_teste(Estilo::ObmepF1)];
        let p = pedido(Estilo::ObmepF1, None, 8);
        let a = sortear(&listas, &p, 99).unwrap();
        let b = sortear(&listas, &p, 99).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 8);
    }

    #[test]
    fn sementes_diferentes_mudam_a_ordem() {
        let listas = [simulado_de_teste(Estilo::ObmepF1)];
        let p = pedido(Estilo::ObmepF1, None, 10);
        let a = sortear(&listas, &p, 1).unwrap();
        let b = sortear(&listas, &p, 2).unwrap();
        assert_ne!(ids(&a), ids(&b));
    }

    #[test]
    fn filtra_estilo_e_topico() {
        let listas = [
            simulado_de_teste(Estilo::ObmepF1),
            simulado_de_teste(Estilo::Canguru),
        ];
        let obmep = questoes_disponiveis(&listas, Estilo::ObmepF1, None);
        assert_eq!(obmep.len(), 20);
        assert!(obmep.iter().all(|q| q.estilo == Estilo::ObmepF1));
        let do_topico = questoes_disponiveis(&listas, Estilo::Canguru, Some("topico-a"));
        assert_eq!(do_topico.len(), 12);
        assert!(do_topico.iter().all(|q| q.topico == "topico-a"));
        assert!(questoes_disponiveis(&listas, Estilo::Canguru, Some("outro")).is_empty());
        // a objetiva não entra no treino de estilo discursivo
        assert!(questoes_disponiveis(&listas, Estilo::ObmepF2, None).is_empty());
        // a mesma lista duas vezes não repete questão
        let repetidas = [listas[0].clone(), listas[0].clone()];
        assert_eq!(
            questoes_disponiveis(&repetidas, Estilo::ObmepF1, None).len(),
            20
        );
    }

    #[test]
    fn pede_mais_do_que_tem() {
        let listas = [simulado_de_teste(Estilo::ObmepF1)];
        assert_eq!(
            sortear(&listas, &pedido(Estilo::ObmepF1, None, 21), 1),
            Err(ErroProva::PoucasQuestoes {
                pedidas: 21,
                disponiveis: 20
            })
        );
        assert_eq!(
            sortear(&listas, &pedido(Estilo::ObmepF1, None, 0), 1),
            Err(ErroProva::SemQuestoes)
        );
        assert_eq!(
            sortear(&listas, &pedido(Estilo::ObmepF1, None, 20), 1)
                .unwrap()
                .len(),
            20
        );
    }

    #[test]
    fn canguru_fica_em_ordem_de_valor() {
        let listas = [simulado_de_teste(Estilo::Canguru)];
        for semente in 0..5 {
            let t = sortear(&listas, &pedido(Estilo::Canguru, None, 12), semente).unwrap();
            let valores: Vec<u32> = t.iter().map(|q| q.valor).collect();
            assert!(valores.is_sorted(), "{valores:?}");
        }
    }

    #[test]
    fn minutos_proporcionais_por_estilo() {
        let (obmep, canguru) = (Estilo::ObmepF1.formato(), Estilo::Canguru.formato());
        assert_eq!(minutos_proporcionais(obmep, 5), 38);
        assert_eq!(minutos_proporcionais(obmep, 20), 150);
        assert_eq!(minutos_proporcionais(canguru, 6), 25);
        assert_eq!(minutos_proporcionais(canguru, 24), 100);
        assert_eq!(minutos_proporcionais(obmep, 1), 8);
        assert_eq!(minutos_proporcionais(obmep, 0), 1);
    }

    #[test]
    fn discursivas_entram_no_treino_discursivo() {
        let listas = [simulado_de_teste(Estilo::Obm)];
        let obm = questoes_disponiveis(&listas, Estilo::Obm, None);
        assert_eq!(obm.len(), 5);
        assert!(obm.iter().all(|q| q.tipo() == TipoQuestao::Discursiva));
        // a objetiva nunca entra num estilo discursivo, nem a discursiva num objetivo
        assert!(questoes_disponiveis(&listas, Estilo::ObmepF1, None).is_empty());
        let objetivas = [simulado_de_teste(Estilo::ObmepF1)];
        assert!(questoes_disponiveis(&objetivas, Estilo::Obm, None).is_empty());
        assert!(questoes_disponiveis(&objetivas, Estilo::ObmepF2, None).is_empty());
    }

    #[test]
    fn topicos_disponiveis_em_ordem_com_contagem() {
        let listas = [
            simulado_de_teste(Estilo::ObmepF1),
            simulado_de_teste(Estilo::Canguru),
        ];
        assert_eq!(
            topicos_disponiveis(&listas, Estilo::ObmepF1),
            [("topico-a".to_string(), 10), ("topico-b".to_string(), 10)]
        );
        assert_eq!(
            topicos_disponiveis(&listas, Estilo::Canguru),
            [("topico-a".to_string(), 12), ("topico-b".to_string(), 12)]
        );
        assert!(topicos_disponiveis(&listas, Estilo::Opm).is_empty());
        // a mesma lista duas vezes não conta em dobro
        let repetidas = [listas[0].clone(), listas[0].clone()];
        assert_eq!(
            topicos_disponiveis(&repetidas, Estilo::ObmepF1)[0],
            ("topico-a".to_string(), 10)
        );
    }

    #[test]
    fn quantidades_por_estilo() {
        let tamanhos = |e: Estilo, disponiveis| quantidades(e.formato(), disponiveis);
        assert_eq!(tamanhos(Estilo::ObmepF1, 99), [5, 10]);
        assert_eq!(tamanhos(Estilo::Canguru, 99), [6, 12]);
        assert_eq!(tamanhos(Estilo::ObmepF2, 99), [2, 3]);
        assert_eq!(tamanhos(Estilo::Obm, 99), [2, 3]);
        assert_eq!(tamanhos(Estilo::Opm, 99), [2, 4]);
        assert_eq!(tamanhos(Estilo::ObmepF1, 7), [5]);
        assert_eq!(tamanhos(Estilo::ObmepF1, 3), [3]);
        assert_eq!(tamanhos(Estilo::ObmepF1, 0), Vec::<usize>::new());
        // com 1 questão em uma prova de 1 questão, o quarto e a metade coincidem
        let mut f = *Estilo::ObmepF1.formato();
        f.questoes = 1;
        assert_eq!(quantidades(&f, 9), [1]);
    }

    #[test]
    fn semente_do_instante_muda_com_o_instante() {
        let hoje = Data::civil(2026, 12, 8).unwrap();
        let t0 = 1_000.0;
        assert_eq!(semente_do_instante(t0, hoje), semente_do_instante(t0, hoje));
        assert_ne!(
            semente_do_instante(t0, hoje),
            semente_do_instante(t0 + 0.001, hoje)
        );
        assert_ne!(
            semente_do_instante(t0, hoje),
            semente_do_instante(t0, hoje.mais_dias(1))
        );
    }

    #[test]
    fn treino_discursivo_sorteado_em_ordem_de_valor() {
        let listas = [simulado_de_teste(Estilo::Opm)];
        for semente in 0..5 {
            let t = sortear(&listas, &pedido(Estilo::Opm, None, 4), semente).unwrap();
            assert_eq!(t.len(), 4);
            let valores: Vec<u32> = t.iter().map(|q| q.valor).collect();
            assert!(valores.is_sorted(), "{valores:?}");
        }
    }

    #[test]
    fn duracao_de_simulado_e_treino() {
        assert_eq!(duracao(Estilo::ObmepF1, Modo::Simulado, 20), 9000.0);
        assert_eq!(duracao(Estilo::ObmepF1, Modo::Treino, 5), 2280.0);
        assert_eq!(duracao(Estilo::Obm, Modo::Treino, 2), 6480.0);
        assert_eq!(duracao(Estilo::Opm, Modo::Treino, 2), 4680.0);
    }
}
