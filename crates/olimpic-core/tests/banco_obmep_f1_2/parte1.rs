//! Questões 1 a 5: número sob o adesivo, estacionamento de carros, cata-vento, trilhos de uma ferrovia e vasos no
//! canteiro.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::comum::aulas::*;
use crate::comum::figuras::*;
use crate::{confere_erros_ligados, questao};

#[test]
fn q01_adesivo_na_igualdade() {
    const SOMA: i64 = 5;
    const FATORES: (i64, i64) = (4, 6);
    const MINUENDO: i64 = 60;
    let (_, p) = questao(1);
    let lado_esquerdo = SOMA + FATORES.0 * FATORES.1;
    let serve = |n: i64| lado_esquerdo == MINUENDO - n;
    // Força bruta: cada número de 0 a 99 sob o adesivo.
    let espaco: Vec<i64> = (0..100).collect();
    assert_eq!(espaco.len(), 100);
    let correta = so_um(espaco.into_iter().filter(|&n| serve(n)).collect());
    // Segundo caminho (o da solução): o que falta tirar de 60 para chegar ao valor do lado completo.
    assert_eq!(correta, MINUENDO - lado_esquerdo);
    assert!(![SOMA, FATORES.0, FATORES.1, MINUENDO].contains(&correta));
    // Regras dos erros.
    let ordem_das_contas = MINUENDO - (SOMA + FATORES.0) * FATORES.1;
    let responde_o_lado = lado_esquerdo;
    let soma_em_vez_de_tirar = MINUENDO + lado_esquerdo;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (ordem_das_contas, Some("e-ordem-das-contas")),
        (25, None),
        (responde_o_lado, Some("e-responde-o-lado")),
        (correta, None),
        (soma_em_vez_de_tirar, Some("e-soma-em-vez-de-tirar")),
    ];
    confere_alternativas_por(&p, &alts, |v| serve(*v));
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["5 + 4 × 6 = 60 − ?", "adesivo"]);
}

/// O estado do estacionamento: cada carro (letra) com as casas que ocupa, em ordem de letra.
type Estado = Vec<(char, Vec<Pos>)>;

const LADO_DO_ESTACIONAMENTO: i32 = 5;

/// Todos os movimentos de um carro (andar quantas casas quiser, para os dois lados da sua direção, sem passar por
/// cima de outro carro): `(índice do carro, casas andadas com sinal, novo estado)`.
fn movimentos(estado: &Estado) -> Vec<(usize, i32, Estado)> {
    let ocupadas: BTreeMap<Pos, char> = estado
        .iter()
        .flat_map(|(c, casas)| casas.iter().map(move |&p| (p, *c)))
        .collect();
    let mut lances = Vec::new();
    for (i, (letra, casas)) in estado.iter().enumerate() {
        let em_pe = casas.iter().all(|p| p.1 == casas[0].1);
        let passo = if em_pe { (1, 0) } else { (0, 1) };
        for sinal in [-1, 1] {
            for k in 1..LADO_DO_ESTACIONAMENTO {
                let novas: Vec<Pos> = casas
                    .iter()
                    .map(|&(r, c)| (r + sinal * k * passo.0, c + sinal * k * passo.1))
                    .collect();
                let livre = novas.iter().all(|&(r, c)| {
                    (0..LADO_DO_ESTACIONAMENTO).contains(&r)
                        && (0..LADO_DO_ESTACIONAMENTO).contains(&c)
                        && ocupadas.get(&(r, c)).is_none_or(|dono| dono == letra)
                });
                if !livre {
                    break;
                }
                let mut novo = estado.clone();
                novo[i].1 = novas;
                lances.push((i, sinal * k, novo));
            }
        }
    }
    lances
}

/// O X pode sair: nenhuma casa entre ele e a borda direita, na linha dele, está ocupada por outro carro.
fn x_pode_sair(estado: &Estado) -> bool {
    let (_, x) = estado.iter().find(|(c, _)| *c == 'X').expect("carro X");
    let linha = x[0].0;
    let direita = x.iter().map(|p| p.1).max().expect("casas do X");
    estado
        .iter()
        .filter(|(c, _)| *c != 'X')
        .all(|(_, casas)| casas.iter().all(|&(r, c)| r != linha || c <= direita))
}

#[test]
fn q02_estacionamento() {
    let (q, p) = questao(2);
    // Os carros saem do desenho do JSON: cada letra é um carro; a orientação sai das casas dele.
    let desenho = grade(figura_da(&q));
    assert_eq!(desenho.len(), 5);
    assert!(desenho.iter().all(|l| l.len() == 5));
    let mut por_letra: BTreeMap<char, Vec<Pos>> = BTreeMap::new();
    for (r, linha) in desenho.iter().enumerate() {
        for (c, &ch) in linha.iter().enumerate() {
            if ch != '.' {
                por_letra.entry(ch).or_default().push((r as i32, c as i32));
            }
        }
    }
    let inicio: Estado = por_letra.into_iter().collect();
    let em_pe: Vec<char> = inicio
        .iter()
        .filter(|(_, casas)| casas.iter().all(|p| p.1 == casas[0].1))
        .map(|(c, _)| *c)
        .collect();
    assert_eq!(em_pe, ['A', 'B', 'E'], "carros em pé, como o enunciado diz");
    let deitados: Vec<char> = inicio
        .iter()
        .filter(|(_, casas)| casas.iter().all(|p| p.0 == casas[0].0))
        .map(|(c, _)| *c)
        .collect();
    assert_eq!(deitados, ['C', 'D', 'F', 'X'], "carros deitados");
    assert_eq!(inicio.len(), 7);
    // Força bruta: busca de menor custo sobre todos os estados (custo = movimentos dos carros que não são o X; os do
    // X não custam). Os estados de custo até 3 são percorridos por inteiro e nenhum deixa o X sair.
    let custo_do_movimento = |estado: &Estado, carro: usize| u32::from(estado[carro].0 != 'X');
    let mut melhor: BTreeMap<Estado, u32> = BTreeMap::from([(inicio.clone(), 0)]);
    let mut fila = BinaryHeap::from([Reverse((0_u32, inicio.clone()))]);
    let mut fechados: BTreeMap<Estado, u32> = BTreeMap::new();
    while let Some(Reverse((custo, estado))) = fila.pop() {
        if fechados.contains_key(&estado) {
            continue;
        }
        fechados.insert(estado.clone(), custo);
        for (carro, _, novo) in movimentos(&estado) {
            let c = custo + custo_do_movimento(&estado, carro);
            if melhor.get(&novo).is_none_or(|&antigo| c < antigo) {
                melhor.insert(novo.clone(), c);
                fila.push(Reverse((c, novo)));
            }
        }
    }
    let ate_3: Vec<&Estado> = fechados
        .iter()
        .filter(|&(_, &c)| c <= 3)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(ate_3.len(), 57, "estados de custo até 3");
    assert!(
        ate_3.iter().all(|e| !x_pode_sair(e)),
        "nenhuma sequência de 3 movimentos deixa o X sair"
    );
    let correta = fechados
        .iter()
        .filter(|(e, _)| x_pode_sair(e))
        .map(|(_, &c)| c)
        .min()
        .expect("o X consegue sair");
    assert_eq!(correta, 4);
    // Segundo caminho (o da solução): E sobe 1, D anda 2 e F anda 1 para a esquerda e A desce 2, e o X sai.
    let mut estado = inicio.clone();
    for (letra, casas) in [('E', -1), ('D', -2), ('F', -1), ('A', 2)] {
        let carro = estado.iter().position(|(c, _)| *c == letra).expect("carro");
        estado = movimentos(&estado)
            .into_iter()
            .find(|(i, andou, _)| *i == carro && *andou == casas)
            .unwrap_or_else(|| panic!("o movimento de {letra} ({casas}) não é possível"))
            .2;
    }
    assert!(x_pode_sair(&estado));
    // Regras dos erros.
    let (_, x) = inicio.iter().find(|(c, _)| *c == 'X').expect("X");
    let na_frente_do_x: BTreeSet<char> = inicio
        .iter()
        .filter(|(c, casas)| *c != 'X' && casas.iter().any(|&(r, c)| r == x[0].0 && c > x[1].1))
        .map(|(c, _)| *c)
        .collect();
    let so_os_da_frente = na_frente_do_x.len() as i64;
    let conta_a_saida = i64::from(correta) + 1;
    let move_todos = inicio.iter().filter(|(c, _)| *c != 'X').count() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (so_os_da_frente, Some("e-so-os-da-frente")),
        (i64::from(correta), None),
        (conta_a_saida, Some("e-conta-a-saida")),
        (move_todos, Some("e-move-todos")),
        (inicio.len() as i64, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == i64::from(correta));
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &[
            "5 × 5 casas",
            "Os carros B, E e A estão em pé",
            "os carros X, C, D e F estão deitados",
            "3ª linha",
        ],
    );
}

#[test]
fn q03_cata_vento() {
    const PAS: [&str; 6] = ["azul", "verde", "roxa", "laranja", "rosa", "cinza"];
    const SOPROS: usize = 95;
    let (_, p) = questao(3);
    // Simulação: a lista começa com a pá de cima; cada sopro no sentido horário leva cada pá ao lugar da seguinte.
    let em_cima = |sopros: usize, horario: bool| -> &'static str {
        let mut pas = PAS.to_vec();
        for _ in 0..sopros {
            if horario {
                pas.rotate_right(1);
            } else {
                pas.rotate_left(1);
            }
        }
        pas[0]
    };
    let correta = em_cima(SOPROS, true);
    // Segundo caminho (o da solução): 95 = 6 × 15 + 5, e 5 sopros horários valem 1 sopro anti-horário.
    assert_eq!((SOPROS / 6, SOPROS % 6), (15, 5));
    assert_eq!(correta, PAS[(PAS.len() - SOPROS % PAS.len()) % PAS.len()]);
    assert_eq!(correta, em_cima(1, false));
    // Regras dos erros.
    let conta_a_partida = em_cima(SOPROS - 1, true);
    let sentido_trocado = em_cima(SOPROS, false);
    let itens: Vec<(&str, &str, Option<&str>)> = PAS[1..]
        .iter()
        .map(|&nome| {
            let erro = if nome == conta_a_partida {
                Some("e-conta-a-partida")
            } else if nome == sentido_trocado {
                Some("e-sentido-trocado")
            } else {
                None
            };
            (nome, nome, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 2);
    assert_ne!(conta_a_partida, correta);
    assert_ne!(sentido_trocado, correta);
    confere_formulas(&p, &itens, |nome| *nome == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &[
            "6 pás",
            "azul, verde, roxa, laranja, rosa e cinza",
            "95 sopros",
        ],
    );
}

type Ligacao = (u8, u8);

/// Todos os emparelhamentos perfeitos dos pontos dados (cada ligação com o menor número primeiro).
fn emparelhamentos(pontos: &[u8]) -> Vec<Vec<Ligacao>> {
    let Some((&primeiro, resto)) = pontos.split_first() else {
        return vec![vec![]];
    };
    let mut todos = Vec::new();
    for (i, &outro) in resto.iter().enumerate() {
        let sobra: Vec<u8> = resto
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, &p)| p)
            .collect();
        for mut m in emparelhamentos(&sobra) {
            m.push((primeiro, outro));
            todos.push(m);
        }
    }
    todos
}

/// Duas ligações do mesmo lado da estrada se cruzam quando uma começa dentro da outra e termina fora.
fn se_cruzam(ligacoes: &[Ligacao]) -> bool {
    ligacoes
        .iter()
        .any(|&(a, b)| ligacoes.iter().any(|&(c, d)| a < c && c < b && b < d))
}

/// O percurso a partir do ponto 1, alternando norte e sul, até voltar: os pontos na ordem em que passa.
fn percurso(norte: &[Ligacao], sul: &[Ligacao]) -> Vec<u8> {
    let outro_lado = |ligacoes: &[Ligacao], p: u8| {
        ligacoes
            .iter()
            .find_map(|&(a, b)| (a == p).then_some(b).or((b == p).then_some(a)))
            .expect("todo ponto tem uma ligação")
    };
    let mut visitados = vec![1];
    let mut atual = 1;
    loop {
        atual = outro_lado(norte, atual);
        visitados.push(atual);
        atual = outro_lado(sul, atual);
        if atual == 1 {
            return visitados;
        }
        visitados.push(atual);
    }
}

/// O número de voltas fechadas que o norte e o sul formam juntos.
fn voltas(norte: &[Ligacao], sul: &[Ligacao]) -> usize {
    let mut vistos = BTreeSet::new();
    let mut quantas = 0;
    for ponto in 1..=8 {
        if vistos.contains(&ponto) {
            continue;
        }
        quantas += 1;
        let mut pilha = vec![ponto];
        while let Some(x) = pilha.pop() {
            if vistos.insert(x) {
                pilha.extend(
                    norte
                        .iter()
                        .chain(sul)
                        .filter_map(|&(a, b)| (a == x).then_some(b).or((b == x).then_some(a))),
                );
            }
        }
    }
    quantas
}

#[test]
fn q04_trilhos_da_ferrovia() {
    const NORTE: [Ligacao; 4] = [(1, 6), (2, 3), (4, 5), (7, 8)];
    const SUL_DADO: Ligacao = (1, 8);
    let (_, p) = questao(4);
    let serve =
        |sul: &[Ligacao]| sul.contains(&SUL_DADO) && !se_cruzam(sul) && voltas(&NORTE, sul) == 1;
    // Força bruta: os 105 emparelhamentos dos 8 pontos; 15 deles têm a ligação 1-8 dada.
    let todos = emparelhamentos(&(1..=8).collect::<Vec<u8>>());
    assert_eq!(todos.len(), 105);
    let com_o_dado: Vec<&Vec<Ligacao>> = todos.iter().filter(|m| m.contains(&SUL_DADO)).collect();
    assert_eq!(com_o_dado.len(), 15);
    let achado = so_um(com_o_dado.into_iter().filter(|m| serve(m)).collect());
    let mut outras: Vec<Ligacao> = achado.iter().copied().filter(|&l| l != SUL_DADO).collect();
    outras.sort_unstable();
    assert_eq!(outras, [(2, 7), (3, 4), (5, 6)]);
    // Segundo caminho (o da solução): seguir o percurso a partir do ponto 1 passa por todos os pontos e volta.
    assert_eq!(percurso(&NORTE, achado), [1, 6, 5, 4, 3, 2, 7, 8]);
    // Cada alternativa lida do JSON e o erro que a regra dá: repete um trilho do norte; fecha mais de uma volta sem
    // cruzar; cruza.
    let texto = |l: &[Ligacao]| {
        l.iter()
            .map(|(a, b)| format!("{a}-{b}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (alts, _) = alternativas(&p);
    let dados: Vec<Vec<Ligacao>> = alts
        .iter()
        .map(|a| {
            a.texto
                .split(", ")
                .map(|par| {
                    let (x, y) = par.split_once('-').expect("par com hífen");
                    (x.parse().expect("ponto"), y.parse().expect("ponto"))
                })
                .collect()
        })
        .collect();
    let textos: Vec<String> = dados.iter().map(|d| texto(d)).collect();
    let itens: Vec<(&str, Vec<Ligacao>, Option<&str>)> = dados
        .iter()
        .zip(&textos)
        .map(|(d, t)| {
            let completa: Vec<Ligacao> =
                std::iter::once(SUL_DADO).chain(d.iter().copied()).collect();
            let repete = d.iter().any(|l| NORTE.contains(l));
            let cruza = se_cruzam(&completa);
            let n = voltas(&NORTE, &completa);
            let erro = if repete {
                Some("e-repete-o-norte")
            } else if !cruza && n != 1 {
                Some("e-fecha-volta-antes")
            } else if cruza && n == 1 {
                Some("e-trilhos-se-cruzam")
            } else {
                None
            };
            (t.as_str(), completa, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 4);
    confere_formulas(&p, &itens, |completa| serve(completa));
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &[
            "8 pontos",
            "1 e 6, 2 e 3, 4 e 5, 7 e 8",
            "liga o ponto 1 ao ponto 8",
        ],
    );
}

/// O número de vasos de cada linha e de cada coluna de um canteiro 5 × 5.
fn vasos_por_linha_e_coluna(vasos: &BTreeSet<Pos>) -> ([i32; 5], [i32; 5]) {
    let (mut linhas, mut colunas) = ([0; 5], [0; 5]);
    for &(r, c) in vasos {
        linhas[r as usize] += 1;
        colunas[c as usize] += 1;
    }
    (linhas, colunas)
}

#[test]
fn q05_vasos_no_canteiro() {
    let (q, p) = questao(5);
    // Os vasos saem do desenho do JSON.
    let desenho = grade(figura_da(&q));
    assert_eq!(desenho.len(), 5);
    assert!(desenho.iter().all(|l| l.len() == 5));
    let vasos: BTreeSet<Pos> = desenho
        .iter()
        .enumerate()
        .flat_map(|(r, l)| {
            l.iter()
                .enumerate()
                .filter(|&(_, &ch)| ch == 'V')
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect();
    assert_eq!(vasos.len(), 10);
    let (linhas, colunas) = vasos_por_linha_e_coluna(&vasos);
    // Força bruta: as 2 040 maneiras de ter 2 vasos em cada linha e em cada coluna; a mudança de um vaso tira de uma
    // casa que só o canteiro de agora tem e põe numa que só o novo tem.
    let pares: Vec<(i32, i32)> = (0..5)
        .flat_map(|a| (a + 1..5).map(move |b| (a, b)))
        .collect();
    let arranjos: Vec<BTreeSet<Pos>> = tuplas(&[pares.len(); 5])
        .into_iter()
        .map(|escolha| -> BTreeSet<Pos> {
            escolha
                .iter()
                .enumerate()
                .flat_map(|(r, &k)| [(r as i32, pares[k].0), (r as i32, pares[k].1)])
                .collect()
        })
        .filter(|candidato| vasos_por_linha_e_coluna(candidato).1 == [2; 5])
        .collect();
    assert_eq!(arranjos.len(), 2040);
    let correta = arranjos
        .iter()
        .map(|a| vasos.difference(a).count())
        .min()
        .expect("há arranjos") as i64;
    assert_eq!(correta, 3);
    // Segundo caminho (o da solução): nenhuma sequência de 1 ou 2 mudanças serve, e as 3 mudanças escritas na solução
    // servem.
    let vazias = |c: &BTreeSet<Pos>| -> Vec<Pos> {
        (0..5)
            .flat_map(|r| (0..5).map(move |k| (r, k)))
            .filter(|p| !c.contains(p))
            .collect()
    };
    let depois_de_uma = |c: &BTreeSet<Pos>| -> Vec<BTreeSet<Pos>> {
        let mut todas = Vec::new();
        for &de in c {
            for para in vazias(c) {
                let mut novo = c.clone();
                novo.remove(&de);
                novo.insert(para);
                todas.push(novo);
            }
        }
        todas
    };
    let uma = depois_de_uma(&vasos);
    assert_eq!(uma.len(), 150);
    let duas: Vec<BTreeSet<Pos>> = uma.iter().flat_map(depois_de_uma).collect();
    assert_eq!(duas.len(), 22_500);
    let serve = |c: &BTreeSet<Pos>| vasos_por_linha_e_coluna(c) == ([2; 5], [2; 5]);
    assert!(uma.iter().chain(&duas).all(|c| !serve(c)));
    let mudancas: [(Pos, Pos); 3] = [((0, 3), (2, 2)), ((1, 4), (3, 4)), ((4, 1), (4, 4))];
    let mut canteiro = vasos.clone();
    for (de, para) in mudancas {
        assert!(canteiro.remove(&de), "não há vaso em {de:?}");
        assert!(canteiro.insert(para), "a casa {para:?} não está vazia");
    }
    assert!(serve(&canteiro));
    // Regras dos erros.
    let sobra = |v: [i32; 5]| v.iter().map(|&n| (n - 2).max(0)).sum::<i32>();
    let erradas = |v: [i32; 5]| v.iter().filter(|&&n| n != 2).count() as i32;
    let cada_vaso_conserta = i64::from((sobra(linhas) + sobra(colunas)) / 2);
    let soma_das_sobras = i64::from(sobra(linhas) + sobra(colunas));
    let linhas_e_colunas_erradas = i64::from(erradas(linhas) + erradas(colunas));
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (1, None),
        (
            cada_vaso_conserta,
            Some("e-cada-vaso-conserta-linha-e-coluna"),
        ),
        (correta, None),
        (soma_das_sobras, Some("e-sobras")),
        (
            linhas_e_colunas_erradas,
            Some("e-conta-linhas-e-colunas-erradas"),
        ),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["5 × 5 casas", "10 vasos", "2 vasos cada uma"]);
}
