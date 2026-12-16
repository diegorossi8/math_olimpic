//! `aulas/tabelas-e-media.json`: a média como soma ÷ quantidade e como "igualar", quanto falta para uma média, a média de
//! grupos de tamanhos diferentes e a leitura de uma tabela descrita em palavras. A força bruta **conta**: `igualar` passa
//! uma unidade do maior para o menor até todos ficarem iguais, `meta` varre o valor que falta, e os problemas de escolha
//! varrem todas as combinações. O método da aula é a conta com `Fr` (soma ÷ quantidade). Cada erro previsto é uma função
//! que faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "tabelas-e-media";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// Igualar, por força bruta: multiplica cada valor por `n` (a quantidade de valores) e passa uma unidade do maior para o
/// menor, até todos ficarem iguais. Devolve os valores finais, todos iguais, na escala de `n` (cada um vale `n` vezes o
/// que valeria): como o total é `n × soma`, cada valor termina em `soma`.
fn igualados(valores: &[i64]) -> Vec<i64> {
    let n = valores.len() as i64;
    let mut v: Vec<i64> = valores.iter().map(|x| x * n).collect();
    loop {
        let maior = (0..v.len())
            .max_by_key(|i| (v[*i], -(*i as i64)))
            .expect("há valores");
        let menor = (0..v.len())
            .min_by_key(|i| (v[*i], *i))
            .expect("há valores");
        if v[maior] == v[menor] {
            return v;
        }
        v[maior] -= 1;
        v[menor] += 1;
    }
}

/// A média por igualar: o valor comum, na escala de `n`, dividido por `n`.
fn reparte_igual(valores: &[i64]) -> Fr {
    Fr::novo(igualados(valores)[0], valores.len() as i64)
}

/// O que o valor da posição `i` cede ao igualar (negativo se recebe), já na escala dos valores.
fn cede(valores: &[i64], i: usize) -> Fr {
    let n = valores.len() as i64;
    Fr::novo(valores[i] * n - igualados(valores)[i], n)
}

/// O método do chute: `c` mais a soma dos desvios `(valor − c)` dividida pela quantidade.
fn chute(valores: &[i64], c: i64) -> Fr {
    let desvios: i64 = valores.iter().map(|v| v - c).sum();
    Fr::de(c) + Fr::novo(desvios, valores.len() as i64)
}

/// O valor que falta para a média de `valores` mais um valor ser `nova_media`: o único `x` de 0 a 999 com
/// `reparte_igual(valores + [x]) == nova_media`. `n` é a quantidade de valores depois de pôr o novo.
fn meta(valores: &[i64], nova_media: i64, n: usize) -> i64 {
    assert_eq!(valores.len() + 1, n, "a meta é para {n} valores");
    so_um(
        (0..1000)
            .filter(|x| {
                let mut todos = valores.to_vec();
                todos.push(*x);
                reparte_igual(&todos) == Fr::de(nova_media)
            })
            .collect(),
    )
}

/// O método da aula: soma ÷ quantidade.
fn metodo(valores: &[i64]) -> Fr {
    Fr::novo(valores.iter().sum(), valores.len() as i64)
}

/// A lista de `quantidade` valores iguais a `valor`.
fn grupo(quantidade: usize, valor: i64) -> Vec<i64> {
    vec![valor; quantidade]
}

/// As notas de vários grupos como uma só lista: `(quantos, média)` de cada grupo, com todos do grupo na média.
fn todas(grupos: &[(usize, i64)]) -> Vec<i64> {
    grupos
        .iter()
        .flat_map(|(quantos, media)| grupo(*quantos, *media))
        .collect()
}

/// Os valores acima de `c` (quanto sobra em cada um) e abaixo de `c` (quanto falta em cada um).
fn desvios(valores: &[i64], c: i64) -> (Vec<i64>, Vec<i64>) {
    let acima = valores.iter().filter(|v| **v > c).map(|v| v - c).collect();
    let abaixo = valores.iter().filter(|v| **v < c).map(|v| c - v).collect();
    (acima, abaixo)
}

/// Conta para a frente: de `a` até `b`, uma unidade de cada vez, e devolve quantas unidades foram.
fn contando(a: i64, b: i64) -> i64 {
    (0..=b).find(|x| a + x == b).expect("b não é menor que a")
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de fazer a conta.

/// `e-esquece-o-zero`: divide a soma pela quantidade de valores que não são zero.
fn esquece_o_zero(valores: &[i64]) -> Fr {
    let sem_zero = valores.iter().filter(|v| **v != 0).count() as i64;
    Fr::novo(valores.iter().sum(), sem_zero)
}

/// `e-soma-sem-dividir`: dá a soma.
fn soma_sem_dividir(valores: &[i64]) -> Fr {
    Fr::de(valores.iter().sum())
}

/// `e-media-das-medias`: a média simples das médias dos grupos.
fn media_das_medias(medias: &[i64]) -> Fr {
    metodo(medias)
}

/// `e-meta-sem-tirar`: dá a soma que a nova média pede, sem tirar o que já se tem.
fn meta_sem_tirar(nova_media: i64, n: usize) -> Fr {
    Fr::de(nova_media * n as i64)
}

// Os dados dos problemas, na ordem da aula.
/// A âncora: os pontos da Lia em cinco rodadas, o chute e a meta (média, rodadas) da exposição.
const PONTOS: [i64; 5] = [12, 0, 15, 9, 14];
/// A rodada (contada de 1) que a fala da tabela usa de exemplo: a da linha de `PONTOS[RODADA_DO_EXEMPLO - 1]`.
const RODADA_DO_EXEMPLO: usize = 3;
const CHUTE_ANCORA: i64 = 12;
const META_ANCORA: (i64, usize) = (11, 6);
/// O segundo exemplo: (alunos, média) de duas turmas.
const TURMAS: [(usize, i64); 2] = [(10, 7), (30, 9)];
/// A rega da exploração: litros de segunda a sexta (a quarta foi de chuva), a terça, o chute e a meta (média, dias).
const REGA: [i64; 5] = [28, 45, 0, 37, 40];
const TERCA: usize = 1;
const CHUTE_REGA: i64 = 35;
const META_REGA: (i64, usize) = (32, 6);
/// `v-padrao` e `v-decimal`: os pontos do Caio.
const CAIO_CINCO: [i64; 5] = [7, 11, 5, 12, 10];
const CAIO_QUATRO: [i64; 4] = [7, 8, 8, 10];
/// `v-grupos`: (alunos, média) das turmas A e B.
const A_E_B: [(usize, i64); 2] = [(10, 6), (20, 9)];
/// As provas de `v-menor-nota`: (provas, nota máxima, média).
const PROVAS: (usize, i64, i64) = (4, 10, 9);
/// `v-quinto`: a média e os quatro números dados.
const QUINTO: (i64, [i64; 4]) = (12, [10, 15, 8, 14]);
/// `sv-quatro-amigos` e `s-gols`.
const AMIGOS: [i64; 4] = [4, 0, 8, 12];
const GOLS: [i64; 5] = [3, 1, 0, 5, 1];
/// `s-meta`: os 3 primeiros jogos (jogos, média) e a meta (média, jogos).
const PRIMEIROS: (usize, i64) = (3, 7);
const META_JOGOS: (i64, usize) = (8, 4);
/// `s-grupos`: (pessoas, altura média) dos meninos e das meninas.
const MENINOS_E_MENINAS: [(usize, i64); 2] = [(6, 150), (4, 140)];
/// As cantinas de `p-cantinas`: (suco, lanche) na Norte e na Sul; o Davi leva 1 suco e `LANCHES` lanches.
const NORTE: (i64, i64) = (6, 9);
const SUL: (i64, i64) = (5, 11);
const LANCHES: usize = 2;
/// `p-figurinhas`: a média final e as figurinhas dos três primeiros.
const MEDIA_FIGURINHAS: i64 = 10;
const TRES_AMIGOS: [i64; 3] = [6, 13, 7];
/// O campeonato de `p-campeonato`: (pontos, jogos feitos, jogos que faltam); a média mínima é 3/2.
const CAMPEONATO: (i64, i64, usize) = (22, 16, 4);
const MEDIA_MINIMA: Fr = Fr { n: 3, d: 2 };

/// A menor nota possível (`v-menor-nota`): varre todas as notas inteiras de 0 a `max` nas provas, guarda as que dão a
/// média e devolve o menor mínimo.
fn menor_nota() -> i64 {
    let (provas, max, media) = PROVAS;
    tuplas(&vec![(max + 1) as usize; provas])
        .into_iter()
        .map(|t| t.into_iter().map(|n| n as i64).collect::<Vec<i64>>())
        .filter(|notas| reparte_igual(notas) == Fr::de(media))
        .map(|notas| *notas.iter().min().expect("há notas"))
        .min()
        .expect("alguma combinação dá a média")
}

/// O menor gasto (`p-cantinas`): para cada item (1 suco, `LANCHES` lanches), escolhe a cantina; varre todas as escolhas.
fn menor_gasto() -> i64 {
    let itens: Vec<(i64, i64)> = std::iter::once((NORTE.0, SUL.0))
        .chain(std::iter::repeat_n((NORTE.1, SUL.1), LANCHES))
        .collect();
    tuplas(&vec![2; itens.len()])
        .into_iter()
        .map(|escolha| {
            escolha
                .iter()
                .zip(&itens)
                .map(|(c, (norte, sul))| if *c == 0 { *norte } else { *sul })
                .sum::<i64>()
        })
        .min()
        .expect("há escolhas")
}

/// O menor número de vitórias (`p-campeonato`): varre os 3 resultados (derrota, empate, vitória) dos jogos que faltam e
/// guarda as vitórias das combinações que chegam à média mínima nos jogos todos.
fn menos_vitorias() -> i64 {
    let (pontos, jogados, faltam) = CAMPEONATO;
    let total = jogados + faltam as i64;
    tuplas(&vec![3; faltam])
        .into_iter()
        .filter(|jogos| {
            let ganhos: i64 = jogos.iter().map(|r| [0, 1, 3][*r]).sum();
            Fr::novo(pontos + ganhos, total) >= MEDIA_MINIMA
        })
        .map(|jogos| jogos.iter().filter(|r| **r == 2).count() as i64)
        .min()
        .expect("alguma combinação chega")
}

/// O método de `p-campeonato`: os pontos que faltam para a média mínima e, com todos os jogos que faltam empatados, as
/// vitórias cobrem o resto (cada vitória vale 2 a mais que um empate).
fn campeonato_pelo_metodo() -> i64 {
    let (pontos, jogados, faltam) = CAMPEONATO;
    let total = jogados + faltam as i64;
    let precisa = (MEDIA_MINIMA * Fr::de(total)).inteiro() - pontos;
    let a_mais = precisa - faltam as i64;
    (a_mais + 1) / 2
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// O caso que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-regra`: a soma de N números de média M, como fórmula.
    Regra,
}
use Especifico::Regra;

/// `v-regra`: cada alternativa como função de (N, M).
type Formula = fn(i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    ("N + M", |n, m| Fr::de(n + m), None),
    ("M ÷ N", |n, m| Fr::novo(m, n), None),
    ("N × M", |n, m| Fr::de(n * m), None),
    ("M", |_, m| Fr::de(m), None),
    ("N × M ÷ 2", |n, m| Fr::novo(n * m, 2), None),
];

/// A média de `valores`: contagem (`reparte_igual`) contra o método, com os erros dados.
fn da_media(valores: &[i64], erros: &[(&'static str, Fr)]) -> Caso<Especifico, Fr> {
    exato(reparte_igual(valores), metodo(valores), erros)
}

/// A média das duas turmas juntas, com `e-media-das-medias` como erro.
fn de_grupos(grupos: &[(usize, i64)]) -> Caso<Especifico, Fr> {
    let (pontos, alunos) = grupos
        .iter()
        .fold((0, 0), |(p, a), (q, m)| (p + *q as i64 * m, a + *q as i64));
    let medias: Vec<i64> = grupos.iter().map(|(_, m)| *m).collect();
    exato(
        reparte_igual(&todas(grupos)),
        Fr::novo(pontos, alunos),
        &[("e-media-das-medias", media_das_medias(&medias))],
    )
}

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let soma_rega: i64 = REGA.iter().sum();
    let (media_rega, dias) = META_REGA;
    let (media_quinto, quatro) = (QUINTO.0, QUINTO.1);
    let quinto_n = quatro.len() + 1;
    let (provas, nota_max, media_provas) = PROVAS;
    let (jogos_primeiros, media_primeiros) = PRIMEIROS;
    let (meta_media, meta_jogos) = META_JOGOS;
    // As parcelas da revisão são pontos da âncora: 12 + 15, 9 + 14 e 15 − 12.
    let (doze, quinze, nove, catorze) = (PONTOS[0], PONTOS[2], PONTOS[3], PONTOS[4]);
    vec![
        // Revisão: as peças da exposição.
        (
            "r-12-mais-15",
            vec!["12 + 15"],
            Conta {
                valor: de(doze + quinze),
                metodo: de(doze + contando(0, quinze)),
            },
        ),
        (
            "r-9-mais-14",
            vec!["9 + 14"],
            Conta {
                valor: de(nove + catorze),
                metodo: de(nove + contando(0, catorze)),
            },
        ),
        (
            "r-15-menos-12",
            vec!["15 − 12"],
            Conta {
                valor: de(quinze - doze),
                metodo: de(contando(doze, quinze)),
            },
        ),
        // Exploração: a rega do jardim.
        (
            "ex-media",
            vec!["28 litros", "45 na terça", "37 na quinta", "cinco dias"],
            da_media(
                &REGA,
                &[
                    ("e-esquece-o-zero", esquece_o_zero(&REGA)),
                    ("e-soma-sem-dividir", soma_sem_dividir(&REGA)),
                ],
            ),
        ),
        (
            "ex-acima",
            vec!["45 na terça", "terça passou da média"],
            exato(cede(&REGA, TERCA), de(REGA[TERCA]) - metodo(&REGA), &[]),
        ),
        (
            "ex-chute",
            vec!["35 litros em cada um dos cinco dias", "37 na quinta"],
            exato(
                REGA.iter()
                    .map(|dia| de(CHUTE_REGA - dia))
                    .fold(de(0), |s, x| s + x),
                (de(CHUTE_REGA) - chute(&REGA, CHUTE_REGA)) * de(REGA.len() as i64),
                &[],
            ),
        ),
        (
            "ex-meta",
            vec!["37 na quinta", "sábado", "dos seis dias ser 32"],
            exato(
                de(meta(&REGA, media_rega, dias)),
                de(media_rega * dias as i64 - soma_rega),
                &[("e-meta-sem-tirar", meta_sem_tirar(media_rega, dias))],
            ),
        ),
        // Variação.
        (
            "v-padrao",
            vec!["7, 11, 5, 12 e 10"],
            da_media(
                &CAIO_CINCO,
                &[("e-soma-sem-dividir", soma_sem_dividir(&CAIO_CINCO))],
            ),
        ),
        (
            "v-decimal",
            vec!["7, 8, 8 e 10"],
            da_media(
                &CAIO_QUATRO,
                &[("e-soma-sem-dividir", soma_sem_dividir(&CAIO_QUATRO))],
            ),
        ),
        (
            "v-grupos",
            vec!["10 alunos tiveram média 6", "20 alunos tiveram média 9"],
            de_grupos(&A_E_B),
        ),
        (
            "v-menor-nota",
            vec!["4 provas", "0 a 10", "média 9"],
            exato(
                de(menor_nota()),
                de(media_provas * provas as i64 - (provas as i64 - 1) * nota_max),
                &[],
            ),
        ),
        (
            "v-quinto",
            vec!["média de cinco números é 12", "10, 15, 8 e 14"],
            exato(
                de(meta(&quatro, media_quinto, quinto_n)),
                de(media_quinto * quinto_n as i64 - quatro.iter().sum::<i64>()),
                &[("e-meta-sem-tirar", meta_sem_tirar(media_quinto, quinto_n))],
            ),
        ),
        ("v-regra", vec!["N números", "média M"], Proprio(Regra)),
        // Síntese.
        (
            "sv-quatro-amigos",
            vec!["4, 0, 8 e 12"],
            da_media(&AMIGOS, &[("e-esquece-o-zero", esquece_o_zero(&AMIGOS))]),
        ),
        // Saída.
        (
            "s-gols",
            vec!["3, 1, 0, 5 e 1 gols"],
            da_media(
                &GOLS,
                &[
                    ("e-esquece-o-zero", esquece_o_zero(&GOLS)),
                    ("e-soma-sem-dividir", soma_sem_dividir(&GOLS)),
                ],
            ),
        ),
        (
            "s-meta",
            vec!["3 primeiros jogos", "média de 7", "média dos 4 jogos ser 8"],
            exato(
                de(meta(
                    &grupo(jogos_primeiros, media_primeiros),
                    meta_media,
                    meta_jogos,
                )),
                de(meta_media * meta_jogos as i64 - media_primeiros * jogos_primeiros as i64),
                &[("e-meta-sem-tirar", meta_sem_tirar(meta_media, meta_jogos))],
            ),
        ),
        (
            "s-grupos",
            vec!["6 meninos", "150 centímetros", "4 meninas", "140"],
            de_grupos(&MENINOS_E_MENINAS),
        ),
        // Prática.
        (
            "p-cantinas",
            vec![
                "cantina Norte",
                "6 reais",
                "cantina Sul",
                "5 reais",
                "um suco e dois lanches",
            ],
            exato(
                de(menor_gasto()),
                de(NORTE.0.min(SUL.0) + LANCHES as i64 * NORTE.1.min(SUL.1)),
                &[],
            ),
        ),
        (
            "p-figurinhas",
            vec!["Quatro amigos", "cada um ficou com 10", "6, 13 e 7"],
            exato(
                de(so_um(
                    (0..1000)
                        .filter(|x| {
                            let mut todos = TRES_AMIGOS.to_vec();
                            todos.push(*x);
                            reparte_igual(&todos) == de(MEDIA_FIGURINHAS)
                        })
                        .collect(),
                )),
                de(MEDIA_FIGURINHAS * (TRES_AMIGOS.len() as i64 + 1)
                    - TRES_AMIGOS.iter().sum::<i64>()),
                &[],
            ),
        ),
        (
            "p-campeonato",
            vec!["22 pontos em 16 jogos", "4 jogos", "1,5 ponto"],
            exato(de(menos_vitorias()), de(campeonato_pelo_metodo()), &[]),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// Igualar confere com soma ÷ quantidade, e os auxiliares fazem o que dizem.
fn confere_a_contagem() {
    for lista in [
        vec![30, 45, 0, 35, 40],
        vec![1, 2],
        vec![5, 5, 5],
        vec![0, 0, 9],
        vec![2, 7, 7, 8, 1, 0],
        todas(&A_E_B),
    ] {
        assert_eq!(reparte_igual(&lista), metodo(&lista), "{lista:?}");
        // O chute dá a mesma média, qualquer que seja o chute.
        for c in [0, 5, 12] {
            assert_eq!(chute(&lista, c), metodo(&lista), "{lista:?} com chute {c}");
        }
    }
    // Quem está acima da média cede o mesmo que quem está abaixo recebe.
    let total_cedido = (0..PONTOS.len()).fold(Fr::de(0), |s, i| s + cede(&PONTOS, i));
    assert_eq!(total_cedido, Fr::de(0));
    // A meta é o que falta, e não depende de como os valores já somados se distribuem.
    assert_eq!(meta(&[5, 7, 9], 8, 4), meta(&[6, 6, 9], 8, 4));
    assert_eq!(meta(&[5, 7, 9], 8, 4), meta(&grupo(3, 7), 8, 4));
    // A tabela das cantinas, as provas e o campeonato (os auxiliares de varredura).
    assert!(menor_gasto() < NORTE.0 + LANCHES as i64 * NORTE.1);
    assert!(menor_gasto() < SUL.0 + LANCHES as i64 * SUL.1);
    assert!(menos_vitorias() > 0);
}

#[test]
fn gabaritos_recalculados() {
    confere_a_contagem();
    let valida = aula_do_curso(ID);
    // Para n de 2 a 6 e m de 1 a 10: a soma de uma lista de n números com média m. As listas são as de n valores iguais a
    // m e todas as de valores de 0 a 3 (n até 6) cuja média sai inteira.
    let mut referencia: Vec<(i64, i64, Fr)> = Vec::new();
    for n in 2..=6_usize {
        for m in 1..=10 {
            let lista = grupo(n, m);
            assert_eq!(reparte_igual(&lista), Fr::de(m));
            referencia.push((n as i64, m, Fr::de(lista.iter().sum())));
        }
        for t in tuplas(&vec![4; n]) {
            let lista: Vec<i64> = t.into_iter().map(|x| x as i64).collect();
            let media = reparte_igual(&lista);
            if media.d == 1 {
                referencia.push((n as i64, media.n, Fr::de(lista.iter().sum())));
            }
        }
    }
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => confere_formulas(p, &REGRA, |formula| {
            referencia
                .iter()
                .all(|(n, m, soma)| formula(*n, *m) == *soma)
        }),
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 12);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 12, 0, 15, 9 e 14 pontos, por três jeitos.
    let soma: i64 = PONTOS.iter().sum();
    let (primeira, segunda) = (PONTOS[0] + PONTOS[2], PONTOS[3] + PONTOS[4]);
    assert_eq!(primeira + segunda + PONTOS[1], soma);
    let rodadas = PONTOS.len() as i64;
    let media = reparte_igual(&PONTOS).inteiro();
    assert_eq!(soma / rodadas, media);
    // Igualar: o que sobra acima da média cobre o que falta abaixo.
    let (acima, abaixo) = desvios(&PONTOS, media);
    let (sobra, falta) = (acima.iter().sum::<i64>(), abaixo.iter().sum::<i64>());
    assert_eq!(sobra, falta);
    // Chutar e corrigir.
    let (sobra_chute, falta_chute) = desvios(&PONTOS, CHUTE_ANCORA);
    let (soma_acima, soma_abaixo) = (
        sobra_chute.iter().sum::<i64>(),
        falta_chute.iter().sum::<i64>(),
    );
    let faltam_no_total = soma_abaixo - soma_acima;
    let excesso = Fr::novo(faltam_no_total, rodadas).inteiro();
    assert_eq!(chute(&PONTOS, CHUTE_ANCORA), Fr::de(media));
    assert_eq!(CHUTE_ANCORA - excesso, media);
    // O erro: o zero fora da quantidade.
    let sem_zero = PONTOS.iter().filter(|p| **p != 0).count();
    let errado = esquece_o_zero(&PONTOS).decimal().expect("12,5");
    // A meta: média 11 em 6 rodadas.
    let (meta_media, meta_rodadas) = META_ANCORA;
    let soma_pedida = meta_media * meta_rodadas as i64;
    let falta_na_sexta = meta(&PONTOS, meta_media, meta_rodadas);
    assert_eq!(soma_pedida - soma, falta_na_sexta);
    // O segundo exemplo: duas turmas de tamanhos diferentes.
    let [(alunos_a, media_a), (alunos_b, media_b)] = TURMAS;
    let (pontos_a, pontos_b) = (alunos_a as i64 * media_a, alunos_b as i64 * media_b);
    let alunos = (alunos_a + alunos_b) as i64;
    let media_turmas = reparte_igual(&todas(&TURMAS));
    assert_eq!(media_turmas, Fr::novo(pontos_a + pontos_b, alunos));
    let das_medias = media_das_medias(&[media_a, media_b]);
    assert_ne!(das_medias, media_turmas);

    let esperadas = [
        format!("{} + {} = {primeira}", PONTOS[0], PONTOS[2]),
        format!("{} + {} = {segunda}", PONTOS[3], PONTOS[4]),
        format!("{primeira} + {segunda} = {soma}"),
        format!("{soma} ÷ {rodadas} = {media}"),
        format!("{} + {} + {} = {sobra}", acima[0], acima[1], acima[2]),
        format!("{} + {} = {falta}", abaixo[0], abaixo[1]),
        format!("{} + {} = {soma_acima}", sobra_chute[0], sobra_chute[1]),
        format!("{} + {} = {soma_abaixo}", falta_chute[0], falta_chute[1]),
        format!("{soma_abaixo} − {soma_acima} = {faltam_no_total}"),
        format!("{faltam_no_total} ÷ {rodadas} = {excesso}"),
        format!("{CHUTE_ANCORA} − {excesso} = {media}"),
        format!("{soma} ÷ {sem_zero} = {errado}"),
        format!("{meta_media} × {meta_rodadas} = {soma_pedida}"),
        format!("{soma_pedida} − {soma} = {falta_na_sexta}"),
        format!("{alunos_a} × {media_a} = {pontos_a}"),
        format!("{alunos_b} × {media_b} = {pontos_b}"),
        format!(
            "{} ÷ {alunos} = {}",
            pontos_a + pontos_b,
            media_turmas.decimal().expect("8,5")
        ),
        format!("e não {}", das_medias.inteiro()),
        // Os termos são definidos antes de serem usados nas perguntas.
        "Média é o valor que cada rodada teria".to_string(),
        format!(
            "Os pontos da Lia são uma tabela: na linha da {RODADA_DO_EXEMPLO}ª rodada estão {} pontos",
            PONTOS[RODADA_DO_EXEMPLO - 1]
        ),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "jogo de cinco rodadas");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("pontos: {}", virgulas(&PONTOS)),
    );
    confere_quadro(aula, "q-ancora-2", &format!("média {media}"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!("média {meta_media} em {meta_rodadas}: {soma_pedida} − {soma} = {falta_na_sexta}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{alunos_a} com {media_a} e {alunos_b} com {media_b}: {} ÷ {alunos} = {}",
            pontos_a + pontos_b,
            media_turmas.decimal().expect("8,5")
        ),
    );
    confere_quadro(
        aula,
        "q-soma",
        &format!("{primeira} + {segunda} = {soma}; {soma} ÷ {rodadas} = {media}"),
    );
    confere_quadro(
        aula,
        "q-igualar",
        &format!(
            "sobram {} + {} + {} = {sobra}; faltam {} + {} = {falta}",
            acima[0], acima[1], acima[2], abaixo[0], abaixo[1]
        ),
    );
    confere_quadro(
        aula,
        "q-chute",
        &format!(
            "chute {CHUTE_ANCORA}: faltam {faltam_no_total}; {faltam_no_total} ÷ {rodadas} = {excesso}; {CHUTE_ANCORA} − {excesso} = {media}"
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("o zero conta: {soma} ÷ {sem_zero} não"),
    );
    // Variações: média de grupos e a menor nota.
    confere_quadro(aula, "q-var-grupos", "média de grupos ≠ média das médias");
    let (provas, nota_max, media_provas) = PROVAS;
    let soma_provas = media_provas * provas as i64;
    let menor = soma_provas - (provas as i64 - 1) * nota_max;
    assert_eq!(menor, menor_nota());
    confere_quadro(
        aula,
        "q-var-limite",
        &format!(
            "média {media_provas} em {provas} provas: a menor é {soma_provas} − {} = {menor}",
            (provas as i64 - 1) * nota_max
        ),
    );
    confere_quadro(aula, "q-sint-1", "média = soma ÷ quantidade (o zero conta)");
    confere_quadro(aula, "q-sint-2", "soma = média × quantidade");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-padrao",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-decimal",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-grupos",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-menor-nota",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quinto",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-regra",
            &[C::Generalizacao],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
    ];
    confere_variacao(valida.aula(), &esperado);
}

#[test]
fn contagens() {
    let valida = aula_do_curso(ID);
    confere_estrutura_padrao(
        valida.aula(),
        [
            ("p-cantinas", "ref-obmep-2023-n1-q2"),
            ("p-figurinhas", "ref-canguru-2025-e-q10"),
            ("p-campeonato", "ref-opm-2022-q1"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2023 Q2 (só a estrutura): duas compras lidas na tabela, uma de 80 + 65 e outra de 90 + 60; a diferença é 5.
    let (jose, luis) = (80 + 65, 90 + 60);
    assert_eq!(luis - jose, 5);
    // Canguru 2025 Q10: pratos com 3, 4 e 5 biscoitos e 15 que sobraram, repartidos igualmente: 9 para cada um, e quem
    // tinha 3 ganha 6.
    let pratos = [3 + 15, 4, 5];
    let cada = reparte_igual(&pratos);
    assert_eq!(cada, Fr::de(9));
    assert_eq!(cada - Fr::de(3), Fr::de(6));
    // OPM 2022 Q1: 31 + 24 + 36 = 91 pontos em 82 jogos, e a média fica entre 1,1 e 1,11.
    let media = Fr::novo(31 + 24 + 36, 82);
    assert!(Fr::novo(11, 10) < media && media < Fr::novo(111, 100));
}
