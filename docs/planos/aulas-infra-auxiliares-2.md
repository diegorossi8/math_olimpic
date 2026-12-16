# Plano: aulas-infra-auxiliares-2

**Item do roadmap:** 11 — Geração das aulas em lotes (infraestrutura comum dos testes dos blocos, entre os blocos 13 e
14/15)   **Tipo de entrega:** código (só testes; crítico com a rubrica `codigo`)   **Data:** 2026-12-07

Feature pequena de infraestrutura, no molde de `docs/planos/aulas-infra-auxiliares.md` e `aulas-infra-textos.md`.
Resolve o que os vereditos `out/critic/aulas-geometria-3-1.json` (D2, parte de `falas_da_aula`) e
`out/critic/aulas-fracoes-1.json` (D3) mandaram registrar para extração. Também resolve a ressalva pendente
`aulas-infra-textos` D3. **Roda em paralelo** com os blocos 14 (`aulas-proporcao`) e 15 (`aulas-problemas-tipo-2`),
com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Os auxiliares de teste repetidos entre os blocos passam a ter **uma** versão, em `crates/olimpic-core/tests/comum/aulas.rs`:
- o filtro das falas (`falas_da_aula`, `falas_da_etapa`, `falas_dos_passos`, `passos_da_etapa`);
- o caso numérico exato em `Fr` (`exato`);
- os erros de uma tabela de alternativas de texto (`erros_da_tabela`).

As cópias locais e as 50 linhas que repetem o padrão à mão nos blocos passam a chamar `comum::aulas`. Nenhuma asserção
e nenhuma conta muda.

## Fora do escopo
- Qualquer arquivo de `aulas/`, `curriculo/`, `crates/*/src/`, `crates/olimpic-app/`, `docs/` (exceto este plano),
  `scripts/`.
- As pastas `crates/olimpic-core/tests/aulas_proporcao/` e `aulas_problemas_tipo_2/`, que são dos blocos 14 e 15 e
  ainda não existem no `main`.
- A ressalva `aulas-infra-textos` D2 (o `contains` da explicação escrito à mão no bloco 5). Tem uns 20 sítios, e vários
  estão dentro de laços sobre `Pergunta`, sem o `aula` à mão. Fica para outra feature.
- A ressalva `aulas-infra-textos` D1 (exigir trecho não vazio em `confere_explicacao`), que muda o comportamento de um
  auxiliar.
- `inteiros`/`ints`/`ComErro` (`aulas_padroes_e_equacoes/main.rs`) e `horarios` (`medidas_tempo_e_dinheiro.rs`): cada
  um aparece em um bloco só.
- Os `erros_sem_valor(...)` que **não** seguem o padrão `(texto, dado, erro)`: pares `(texto, erro)` em
  `aulas_restos_e_medidas/main.rs` (`erros_do_rotulo`), em `balancas_e_comparacao.rs` (`TirarBolas`) e em
  `de_tras_para_frente.rs` (`PrimeiroPasso`); os filtros com regra própria em `primos_e_fatoracao.rs` e em
  `paridade.rs` (`Trocas`); as listas literais (`erros_sem_valor([ZERO, QUOCIENTE])`). Esses ficam como estão.
- Os `iter_mut` de `cada_regra_acusa_o_defeito` saem do `.find` repetido para um auxiliar **local** de
  `aulas_do_curso.rs` (passo 5). Não vão para `comum/`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `falas_da_revisao`, `falas_da_exposicao` | `tests/comum/aulas.rs` (~l. 192 e 896) | Passam a usar `falas_da_etapa` / `passos_da_etapa` + `falas_dos_passos`, e o filtro `Passo::Fala` fica num lugar só |
| `falas_da_aula` (local) | `tests/aulas_geometria_3/planificacoes_e_dados.rs` (~l. 937) | Vai para `comum` com o corpo `falas_dos_passos(aula.passos().map(\|(.., p)\| p))` |
| `todas` (filtro à mão) | `tests/aulas_logica/verdade_e_mentira.rs` (~l. 975) | Vira `falas_da_aula(aula)` |
| `falas` em `falas_curtas_e_voz_sem_simbolo_cru` | `tests/aulas_do_curso.rs` (~l. 137) | Vira `falas_da_aula(e.aula)` |
| `etapa(aula, tipo) -> &[Passo]` (local) | `tests/aulas_do_curso.rs` (~l. 84) | Vai para `comum` com o nome `passos_da_etapa` |
| Busca da âncora à mão | `tests/aulas_numeros/contas_armadas.rs` (~l. 572) e `soma_dos_algarismos.rs` (~l. 494) | Vira `falas_da_etapa(aula, TipoEtapa::Ancora).iter().any(...)` |
| `falas_ate` (filtro sobre fatia) | `tests/aula_piloto.rs` (~l. 900) | Vira `falas_dos_passos(&passos[anterior..posicao_do(id)])` |
| `exato` (2 versões) | `aulas_padroes_e_equacoes/de_tras_para_frente.rs` (~l. 275, devolve `Caso<_, Numero>`) e `aulas_fracoes/main.rs` (~l. 115, devolve `Caso<_, Fr>`) | Uma versão genérica no tipo do valor (`V: From<Fr>`) |
| `erros_da_tabela` / `erros_dos_itens` / o fecho `ids` | `aulas_fracoes/main.rs` (~l. 109), `aulas_logica/main.rs` (~l. 33), `aulas_problemas_tipo_1/soma_e_diferenca.rs` (~l. 358) | Uma versão (`erros_da_tabela`) em `comum` |
| Padrão `erros_sem_valor(X.iter().filter_map(\|(_, _, e)\| *e))` | 50 linhas em 33 arquivos de `tests/aulas_*` (lista no passo 4) | Vira `erros_da_tabela(&X)` |
| `juntar`, `virgulas` | `tests/comum/aulas.rs` (~l. 171 e 177) | Ressalva D3: trocam os `join(", ")` e o `split_last` de `aulas_logica` |
| `Fr::numero` | `tests/comum/aulas.rs` (~l. 465) | Corpo do `impl From<Fr> for Numero` |

## Passos

0. **Pré-condição (sem arquivo).** O worktree só abre depois do merge de `feat/aulas-fracoes` no `main`, porque o
   plano mexe em `tests/aulas_fracoes/`. No `main`, antes de `scripts/wt.sh new aulas-infra-auxiliares-2`:
   - `git log --oneline main | grep -c "merge: feat/aulas-fracoes"` → `1`;
   - `test -f crates/olimpic-core/tests/aulas_fracoes/main.rs && echo ok` → `ok`;
   - `grep -r '#\[test\]' crates/olimpic-core/tests | wc -l` → anotar como **N0** (no `main` de 2026-12-07, já com
     o merge `072e6dd` de `feat/aulas-fracoes`, dá 367);
   - `source scripts/cargo-env.sh && cargo test -p olimpic-core 2>&1 | grep -E '^test result' | awk '{s+=$4} END {print s}'`
     → anotar como **P0** (testes que passam).
   — arquivos: nenhum — teste: os próprios comandos.

1. **Falas e etapas em `comum`.** Em `crates/olimpic-core/tests/comum/aulas.rs`, na seção "Exposição e quadro", criar
   (todas `pub`, com doc-comentário de uma linha):
   - `falas_dos_passos<'a>(passos: impl IntoIterator<Item = &'a Passo>) -> Vec<&'a str>`: o **único**
     `Passo::Fala(f) => Some(f.as_str())` dos testes;
   - `passos_da_etapa(aula: &Aula, tipo: TipoEtapa) -> &[Passo]`: pânico com
     `"a aula `{id}` não tem a etapa {tipo:?}"` (a mensagem do `etapa` de hoje em `aulas_do_curso.rs`);
   - `falas_da_etapa(aula: &Aula, tipo: TipoEtapa) -> Vec<&str>` = `falas_dos_passos(passos_da_etapa(aula, tipo))`;
   - `falas_da_aula(aula: &Aula) -> Vec<&str>` = `falas_dos_passos(aula.passos().map(|(.., p)| p))`.

   Reescrever `falas_da_revisao` como `falas_da_etapa(aula, TipoEtapa::Revisao)`. Reescrever `falas_da_exposicao` como
   `falas_dos_passos(passos_da_etapa(aula, TipoEtapa::Exploracao).iter().take_while(|p| !matches!(p, Passo::Pergunta(_))))`.
   Os `.find(|e| e.etapa == ...)` de `comum` somem.
   — arquivos: `crates/olimpic-core/tests/comum/aulas.rs`
   — teste: `falas_por_etapa_e_da_aula` e `passos_da_etapa_sem_a_etapa` (passo 6). Sem este passo os dois testes não
   compilam. Se o filtro deixasse passar um `Escrever`, `falas_dos_passos([Fala a, Escrever q, Fala b])` não daria
   `["a", "b"]`.

2. **`exato` e `erros_da_tabela` em `comum`.** No mesmo arquivo, seção "Gabaritos, distratores e erros":
   - `impl From<Fr> for Numero { fn from(f: Fr) -> Numero { f.numero() } }`. A regra do órfão permite: `Fr` é local
     em cada binário de teste;
   - `pub fn exato<E, V: From<Fr>>(valor: Fr, metodo: Fr, erros: &[(&'static str, Fr)]) -> Caso<E, V>`, que devolve
     `Caso::Num { valor: valor.into(), metodo: metodo.into(), erros: erros.iter().map(|&(e, v)| (e, v.into())).collect() }`.
     Doc: "Um caso numérico exato: a conta, o método e os erros em `Fr`, guardados no tipo de valor da tabela (`Fr`, ou
     `Numero` nas tabelas do bloco 4)";
   - `pub fn erros_da_tabela<A, T>(itens: &[(A, T, Option<&str>)]) -> Vec<ErroLigado>` =
     `erros_sem_valor(itens.iter().filter_map(|(.., e)| *e))`. É genérico no 1º campo para servir a `&str` e a
     `String` (`alternativas_das_fotos()` de `planificacoes_e_dados.rs` devolve `String`). Não ordena: a ordem é a da
     tabela, como nas cópias de hoje.
   — arquivos: `crates/olimpic-core/tests/comum/aulas.rs`
   — teste: `exato_e_erros_da_tabela` (passo 6). Sem este passo ele não compila. Se `exato` truncasse o valor, ou se
   `From<Fr>` arredondasse, `erros_do_caso` do caso `Numero` não daria `razao(7, 2)`.

3. **Trocar as cópias nomeadas.**
   - `aulas_geometria_3/planificacoes_e_dados.rs`: apagar `fn falas_da_aula` (~l. 936-947). O uso da l. 953 passa a
     vir do glob `crate::comum::aulas::*`. Tirar `Passo` (e `Aula`, se sobrar sem uso) do `use olimpic_core::aula::{...}`.
   - `aulas_logica/verdade_e_mentira.rs` (~l. 975-981): `let todas = falas_da_aula(aula);`. Tirar `Passo` do `use`
     da l. 13.
   - `aulas_numeros/contas_armadas.rs` (~l. 572-582): `assert!(falas_da_etapa(aula, TipoEtapa::Ancora).iter().any(|f| f.contains("B C + C B = D B D")));`.
     Tirar `Passo` do `use`.
   - `aulas_numeros/soma_dos_algarismos.rs` (~l. 494-501): o mesmo, com `"A de 358 é 3 + 5 + 8 = 16"` e
     `olimpic_core::aula::TipoEtapa::Ancora`.
   - `aula_piloto.rs` (~l. 900-907): `let falas_ate = |anterior: usize, id: &str| falas_dos_passos(&passos[anterior..posicao_do(id)]);`
     e acrescentar `falas_dos_passos` ao `use comum::aulas::{...}`.
   - `aulas_padroes_e_equacoes/de_tras_para_frente.rs`: apagar `fn exato` (~l. 274-281). Os 12 usos passam a vir do
     glob, e o `V = Numero` sai do tipo de `casos()`. Se o import de `Numero` ficar sem uso, tirá-lo.
   - `aulas_fracoes/main.rs`: apagar `erros_da_tabela` e `exato` (~l. 107-121) e tirar do `use comum::aulas::{...}` o
     que ficar sem uso (`Caso`, `ErroLigado`, `erros_sem_valor`).
     Em `fracao_de_quantidade.rs`, `numeros_decimais.rs`, `porcentagem.rs` e `somar_e_comparar_fracoes.rs`, tirar
     `erros_da_tabela` e `exato` do `use crate::{...}`, porque o glob `crate::comum::aulas::*` já os traz.
   - `aulas_logica/main.rs`: apagar `erros_dos_itens` (~l. 30-35) e o que ficar sem uso no `use` da l. 13. Em
     `tabelas_e_ordens.rs` e `verdade_e_mentira.rs`, tirar `erros_dos_itens` do `use crate::{...}` (l. 11) e trocar
     os 14 usos por `erros_da_tabela`.
   - `aulas_problemas_tipo_1/soma_e_diferenca.rs` (~l. 358-363): apagar o fecho `ids`; `Meninas => erros_da_tabela(&CONTAS_DAS_MENINAS)`,
     `DoMaior => erros_da_tabela(&CONTAS_DO_MAIOR)`, `Regra => erros_da_tabela(&REGRA)`.
   — arquivos: os listados acima
   — teste: `cargo test -p olimpic-core --test aulas_geometria_3 --test aulas_logica --test aulas_numeros --test aula_piloto --test aulas_padroes_e_equacoes --test aulas_fracoes --test aulas_problemas_tipo_1`
   passa com a mesma contagem. Se a versão de `comum` divergisse da cópia (por exemplo, `falas_da_aula` só com a
   exploração), `contas_da_exposicao` de `planificacoes_e_dados.rs` e de `verdade_e_mentira.rs` falharia por fala não
   achada. Se `exato` não convertesse para `Numero`, `de_tras_para_frente` não compilaria.

4. **Trocar o padrão em linha por `erros_da_tabela`.** Em cada linha que casa com
   `erros_sem_valor\([A-Za-z_.()]+\.iter\(\)\.filter_map\(\|\((_, _|\.\.), e\)\| \*e\)\)`, trocar
   `erros_sem_valor(X.iter().filter_map(|…, e| *e))` por `erros_da_tabela(&X)`. Quando `X` já é referência
   (`itens` de `paridade.rs` `Final`, `alternativas` de `calculo_esperto.rs` `Equivale`), usar `erros_da_tabela(X)`.
   Quando `X` é chamada (`alternativas_das_fotos()`), usar `erros_da_tabela(&X())`. Arquivos (contagem de linhas):
   - `aulas_contagem_1/`: `arvores_e_caminhos.rs` 1, `escolhas_em_etapas.rs` 1, `listagem_organizada.rs` 1,
     `restricoes_primeiro.rs` 1;
   - `aulas_contagem_2/`: `casa_dos_pombos.rs` 1, `casos_e_conjuntos.rs` 2, `torneios_e_pontos.rs` 1;
   - `aulas_divisibilidade/`: `criterios_de_divisibilidade.rs` 1, `divisores_e_multiplos.rs` 2, `paridade.rs` 4;
   - `aulas_estrategias/`: `jogos_de_estrategia.rs` 1, `maior_e_menor_possivel.rs` 1;
   - `aulas_geometria_1/`: `angulos_dos_poligonos.rs` 2, `angulos_numa_volta.rs` 4, `perimetro_e_area.rs` 1;
   - `aulas_geometria_2/`: `cobrir_tabuleiros.rs` 1, `girar_e_espelhar.rs` 4, `pilhas_e_camadas.rs` 3;
   - `aulas_geometria_3/`: `area_do_triangulo.rs` 1, `cortar_e_completar.rs` 2, `pilhas_de_cubos.rs` 2,
     `planificacoes_e_dados.rs` 2;
   - `aulas_numeros/`: `calculo_esperto.rs` 2, `contas_armadas.rs` 1, `estimativa_e_limites.rs` 1,
     `soma_dos_algarismos.rs` 1;
   - `aulas_padroes_e_equacoes/`: `balancas_e_comparacao.rs` 1 (só `Regra`; `TirarBolas` é par e fica),
     `de_tras_para_frente.rs` 1 (só `Regra`), `padroes_e_sequencias.rs` 2, `somas_e_sistemas.rs` 1;
   - `aulas_problemas_tipo_1/`: `plantio_de_arvores.rs` 1.

   No total são 50 linhas. As 3 linhas restantes das 53 que a regex acha hoje (com `aulas_fracoes`) são os corpos de
   `erros_dos_itens`, de `erros_da_tabela` do bloco 13 e do fecho `ids`, que saem no passo 3. Se `erros_sem_valor` ou
   `ErroLigado` ficarem sem uso em algum `use` explícito, tirá-los. Os módulos com `use crate::comum::aulas::*` não
   precisam de import.
   — arquivos: os 33 listados
   — teste: `cargo test -p olimpic-core` inteiro, com P0 + 3 testes que passam (os 3 novos do passo 6). Se uma troca
   ligasse a tabela errada (por exemplo, `REGRA` no lugar de `PAINEL`), `erros_recalculados` da aula falharia com
   "erros do JSON fora da regra de origem".

5. **`aulas_do_curso.rs` usa os auxiliares e ganha `etapa_mut` local.**
   - Apagar `fn etapa` (~l. 84-91). `ancora_sem_pergunta` e `exposicao_antes_das_perguntas` passam a chamar
     `passos_da_etapa`.
   - Em `exposicao_antes_das_perguntas` (~l. 110): `let falas = falas_dos_passos(antes).len();`.
   - Em `falas_curtas_e_voz_sem_simbolo_cru` (~l. 137-140): `let falas = falas_da_aula(e.aula);` e
     `for t in falas.into_iter().chain(reacoes)`.
   - Criar `fn etapa_mut(aula: &mut Aula, tipo: TipoEtapa) -> &mut Etapa` (local, porque só este arquivo muda aulas) e
     usá-la nos 4 `.iter_mut().find(|e| e.etapa == ...)` de `cada_regra_acusa_o_defeito` (~l. 438, 458, 468, 531).
   - Acrescentar ao `use comum::aulas::{...}` `exato`, `erros_da_tabela`, `falas_da_aula`, `falas_da_etapa`,
     `falas_da_exposicao`, `falas_da_revisao`, `falas_dos_passos` e `passos_da_etapa`, mais `Etapa` e `Numero` ao `use olimpic_core::aula`.
   — arquivos: `crates/olimpic-core/tests/aulas_do_curso.rs`
   — teste: as 9 regras de `aulas_do_curso` e `cada_regra_acusa_o_defeito` passam sem mudança. Se `passos_da_etapa`
   pegasse a etapa errada, `ancora_sem_pergunta` deixaria de acusar a pergunta posta na âncora, e
   `cada_regra_acusa_o_defeito` falharia.

6. **Testes novos em `crates/olimpic-core/tests/aulas_do_curso.rs`**, depois de `so_um_entra_em_panico_com_duas_solucoes`:
   - `falas_por_etapa_e_da_aula`, sobre `aula_do_curso("galinhas-e-coelhos")`:
     - `falas_da_aula(aula)` é igual à concatenação de `falas_da_etapa(aula, e.etapa)` para cada `e` de `aula.etapas`,
       na ordem;
     - o tamanho é igual ao número de `Passo::Fala(_)` em `aula.passos()` e é maior que 0;
     - `falas_da_revisao(aula) == falas_da_etapa(aula, TipoEtapa::Revisao)`;
     - `falas_da_exposicao(aula)` é prefixo de `falas_da_etapa(aula, TipoEtapa::Exploracao)` e tem ao menos
       `EXPOSICAO_FALAS_MIN` itens;
     - `falas_dos_passos(&[Passo::Fala("a".into()), Passo::Escrever("q".into()), Passo::Fala("b".into())]) == ["a", "b"]`;
     - `falas_dos_passos(&[] as &[Passo])` é vazio.
   - `#[should_panic(expected = "não tem a etapa")] passos_da_etapa_sem_a_etapa`: clona a piloto, tira a etapa
     `Revisao` de `etapas` e chama `passos_da_etapa(&a, TipoEtapa::Revisao)`.
   - `exato_e_erros_da_tabela`:
     - `erros_da_tabela(&[("a", 1, Some("e-x")), ("b", 2, None), ("c", 3, Some("e-y"))]) == [("e-x".to_string(), None), ("e-y".to_string(), None)]`,
       na ordem da tabela;
     - `erros_da_tabela(&[("a".to_string(), (), None::<&str>)])` é vazio, o que prova a versão com `String`;
     - `let f: Caso<(), Fr> = exato(Fr::novo(9, 2), Fr::novo(18, 4), &[("e-t", Fr::novo(7, 2))]);` e
       `let n: Caso<(), Numero> = exato(...)` com os mesmos dados;
     - `erros_do_caso(&f, &nenhum) == erros_do_caso(&n, &nenhum) == [("e-t".to_string(), Some(razao(7, 2)))]`;
     - no `Caso::Num` de `n`, `valor == razao(9, 2)` e `metodo == razao(9, 2)`;
     - `Numero::from(Fr::novo(6, 4)) == razao(3, 2)`.
   — arquivos: `crates/olimpic-core/tests/aulas_do_curso.rs`
   — teste: `cargo test -p olimpic-core --test aulas_do_curso` → os 3 testes novos passam (24 → 27 `#[test]` no arquivo).

7. **Ressalva `aulas-infra-textos` D3 (aulas_logica refaz `juntar`/`virgulas`).** Os arquivos já estão abertos no
   passo 3.
   - `tabelas_e_ordens.rs` ~l. 514-515: `let resposta_da_ancora = estatico(juntar(&pares, "e"));`, sem o `split_last`.
     São 4 pares, e por isso `juntar` dá o mesmo texto.
   - `tabelas_e_ordens.rs` ~l. 283-286 (`nomes_na_ordem`): `virgulas(&s.iter().map(|i| o.itens[*i].1).collect::<Vec<_>>())`.
   - `tabelas_e_ordens.rs` ~l. 503 (`pista_texto`): `format!("{}: {}", t.pessoas[p].1, virgulas(&nao))`.
   - `verdade_e_mentira.rs` ~l. 993-996 (`contagem`): `virgulas(&(0..a.n()).map(|c| format!(...)).collect::<Vec<_>>())`.
   — arquivos: `crates/olimpic-core/tests/aulas_logica/tabelas_e_ordens.rs`, `.../verdade_e_mentira.rs`
   — teste: `cargo test -p olimpic-core --test aulas_logica` passa com 11 testes. Se `juntar` pusesse vírgula antes do
   "e", a resposta da âncora não bateria com o gabarito do JSON e `gabaritos_recalculados` falharia.

8. **Portão rápido e commit.** `bash scripts/check.sh --quick` no worktree. Commit no branch
   `feat/aulas-infra-auxiliares-2`. A mensagem lista os nomes que saíram (`falas_da_aula` local, `exato` ×2,
   `erros_da_tabela` local, `erros_dos_itens`, `ids`, `etapa`) e o novo `From<Fr> for Numero`.
   — arquivos: nenhum novo — teste: o portão.

## Paralelismo
**Dentro da feature: sequencial**, num worktree só. Os passos 3 a 7 dependem das funções dos passos 1 e 2. As trocas
são mecânicas e não compensam um segundo agente pesado.

**Com os blocos 14 e 15: em paralelo**, com as listas fechadas de arquivos disjuntas:

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-infra-auxiliares-2` / `feat/aulas-infra-auxiliares-2` | `crates/olimpic-core/tests/comum/aulas.rs`; `crates/olimpic-core/tests/aulas_do_curso.rs`; `crates/olimpic-core/tests/aula_piloto.rs`; `tests/aulas_contagem_1/{arvores_e_caminhos,escolhas_em_etapas,listagem_organizada,restricoes_primeiro}.rs`; `tests/aulas_contagem_2/{casa_dos_pombos,casos_e_conjuntos,torneios_e_pontos}.rs`; `tests/aulas_divisibilidade/{criterios_de_divisibilidade,divisores_e_multiplos,paridade}.rs`; `tests/aulas_estrategias/{jogos_de_estrategia,maior_e_menor_possivel}.rs`; `tests/aulas_fracoes/{main,fracao_de_quantidade,numeros_decimais,porcentagem,somar_e_comparar_fracoes}.rs`; `tests/aulas_geometria_1/{angulos_dos_poligonos,angulos_numa_volta,perimetro_e_area}.rs`; `tests/aulas_geometria_2/{cobrir_tabuleiros,girar_e_espelhar,pilhas_e_camadas}.rs`; `tests/aulas_geometria_3/{area_do_triangulo,cortar_e_completar,pilhas_de_cubos,planificacoes_e_dados}.rs`; `tests/aulas_logica/{main,tabelas_e_ordens,verdade_e_mentira}.rs`; `tests/aulas_numeros/{calculo_esperto,contas_armadas,estimativa_e_limites,soma_dos_algarismos}.rs`; `tests/aulas_padroes_e_equacoes/{balancas_e_comparacao,de_tras_para_frente,padroes_e_sequencias,somas_e_sistemas}.rs`; `tests/aulas_problemas_tipo_1/{plantio_de_arvores,soma_e_diferenca}.rs` (todos sob `crates/olimpic-core/`) |
| `../Olimpic-wt/aulas-proporcao` / `feat/aulas-proporcao` | ver `docs/planos/aulas-proporcao.md`: `aulas/*.json` novos, `curriculo/mapa-curricular.json`, `tests/aulas_proporcao/` |
| `../Olimpic-wt/aulas-problemas-tipo-2` / `feat/aulas-problemas-tipo-2` | ver `docs/planos/aulas-problemas-tipo-2.md`: `aulas/*.json` novos, `curriculo/mapa-curricular.json`, `tests/aulas_problemas_tipo_2/` |

Nenhum arquivo aparece em duas linhas. Os planos dos blocos 14 e 15 já põem `tests/comum/` e `tests/aulas_do_curso.rs`
fora do escopo deles.

**Os blocos 14 e 15 não podem usar os auxiliares novos.** Os worktrees deles nascem do `main` antes deste merge, e eles
não mexem em `tests/comum/`. Se precisarem de algo igual, definem a cópia **local** no `main.rs` do bloco, com o mesmo
nome e a mesma assinatura deste plano (`exato<E, V: From<Fr>>` só funciona com o `impl From` daqui, então lá vale
`exato<E>(…) -> Caso<E, Fr>`). A troca depois é só apagar. O orquestrador repassa essa orientação ao executor dos
blocos 14/15, se eles ainda não tiverem escrito os módulos.

**Recursos:** são três features abertas e o limite é de 2 agentes pesados ao mesmo tempo. Esta feature é curta e ocupa
uma das duas vagas. Quando o executor dela terminar, a vaga passa ao bloco que estiver esperando. O crítico (rubrica
`codigo`) roda em seguida, sem compilar o projeto todo.

## Ordem de merge
feat/aulas-fracoes (em merge agora) → **feat/aulas-infra-auxiliares-2** → feat/aulas-proporcao →
feat/aulas-problemas-tipo-2

Como os arquivos são disjuntos, o merge desta feature pode entrar em qualquer posição depois de `feat/aulas-fracoes`
sem conflito textual. O plano pede para ela entrar primeiro porque é a menor. `scripts/wt.sh merge` roda o portão
rápido no `main` depois de cada merge, e isso pega qualquer ambiguidade de nome entre o glob `comum::aulas::*` e um
auxiliar local de bloco. Na prática ela não acontece, porque um item local ou um `use crate::{…}` explícito encobre o
glob.

**Depois do último dos três merges**, o orquestrador roda no `main` as greps 2, 3 e 4 do aceite. As cópias novas em
`tests/aulas_proporcao/` ou `tests/aulas_problemas_tipo_2/` vão para "Ressalvas pendentes" (severidade `nit`, veredito
deste plano) e são trocadas na próxima feature de infraestrutura.

## Aceite verificável
Os comandos rodam no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `grep -rnE "fn (falas_da_aula|falas_da_etapa|falas_dos_passos|passos_da_etapa|exato|erros_da_tabela|erros_dos_itens|etapa)\b" crates/olimpic-core/tests/`
      → exatamente 6 linhas, todas em `comum/aulas.rs` (`falas_dos_passos`, `passos_da_etapa`, `falas_da_etapa`,
      `falas_da_aula`, `exato`, `erros_da_tabela`). `etapa_mut` não casa, por causa do `\b`.
- [ ] `grep -rnE "erros_sem_valor\([A-Za-z_.()]+\.iter\(\)\.filter_map\(\|\((_, _|\.\.), e\)\| \*e\)\)" crates/olimpic-core/tests/`
      → 1 linha (o corpo de `erros_da_tabela` em `comum/aulas.rs`). Hoje, com `aulas_fracoes`, são 53.
- [ ] `grep -rnE "Passo::Fala\((f|t)\)" crates/olimpic-core/tests/` → 1 linha, em `comum/aulas.rs`. Hoje são 8:
      `comum` ×2, `aula_piloto.rs`, `aulas_do_curso.rs`, `planificacoes_e_dados.rs`, `verdade_e_mentira.rs`,
      `contas_armadas.rs` e `soma_dos_algarismos.rs`.
- [ ] `grep -rn "\.etapa == " crates/olimpic-core/tests/` → 2 linhas: `passos_da_etapa` em `comum/aulas.rs` e
      `etapa_mut` em `aulas_do_curso.rs`. Hoje são 9.
- [ ] `grep -rnE "use crate::\{[^}]*\b(exato|erros_da_tabela|erros_dos_itens)\b" crates/olimpic-core/tests/` → nada.
- [ ] `grep -nE 'join\(", "\)|split_last' crates/olimpic-core/tests/aulas_logica/*.rs` → nada (ressalva D3).
- [ ] `grep -r '#\[test\]' crates/olimpic-core/tests | wc -l` → N0 + 3 (N0 do passo 0; hoje 367 → 370).
- [ ] `cargo test -p olimpic-core 2>&1 | grep -E '^test result' | awk '{s+=$4} END {print s}'` → P0 + 3, e nenhuma
      linha `FAILED`.
- [ ] `git diff --stat main...feat/aulas-infra-auxiliares-2 -- aulas curriculo crates/olimpic-core/src crates/olimpic-app`
      → vazio. `git diff --name-only main...feat/aulas-infra-auxiliares-2` → só arquivos da lista fechada.
- [ ] `git diff main...feat/aulas-infra-auxiliares-2 -- crates/olimpic-core/tests | grep -cE '^-\s*assert'` → cada
      `assert` removido reaparece com o mesmo conteúdo em linha `+`. As únicas trocas são as dos passos 3 (âncora em
      `contas_armadas`/`soma_dos_algarismos`) e 5, e o crítico confere uma a uma.
- [ ] `bash scripts/check.sh --quick` passa sem aviso (clippy com `-D warnings`: nenhum import sem uso).
- [ ] `scripts/wt.sh gate aulas-infra-auxiliares-2` (portão completo) passa.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Imports sem uso depois de apagar as cópias (`Passo`, `Aula`, `Numero`, `ErroLigado`, `erros_sem_valor`, `Caso`) quebram o clippy | alta | O passo 3 lista cada import provável; `check.sh --quick` acusa o resto, e o executor tira o import |
| `exato` genérico em `V` não infere o tipo num sítio sem anotação | baixa | Toda `casos()` tem o tipo de retorno `Vec<Linha<_, V>>`. Se algum sítio falhar, anotar com `exato::<_, Fr>` ou `exato::<_, Numero>`, sem mudar valores |
| `impl From<Fr> for Numero` conflita com um `From` do core | muito baixa | Hoje `Numero` só tem `Display`, `Serialize` e `Deserialize` (`src/aula/numero.rs`); um `From<Fr>` com `Fr` local não colide com nenhum impl genérico existente |
| `dead_code` nos binários que incluem `comum/` sem usar as funções novas | baixa | `comum/mod.rs` já tem `#![allow(dead_code)]`, que vale para `comum::aulas` |
| `falas_da_exposicao` reescrita muda o resultado | baixa | Teste `falas_por_etapa_e_da_aula` (prefixo da exploração) e todos os `contas_da_exposicao` dos blocos, que usam `confere_falas` |
| As linhas citadas mudam (o bloco 13 entrou no `main` em `072e6dd`, durante o planejamento) | baixa | As linhas são aproximadas, e o executor acha os sítios pelas greps do aceite. As contagens de hoje (367 testes, 53 linhas do padrão, 6 definições) já foram medidas com o bloco 13 |
| Glob `comum::aulas::*` × auxiliar local de mesmo nome nos blocos 14/15 | baixa | Item local e `use crate::{…}` explícito encobrem o glob, e o portão rápido pós-merge confere. Cópias que sobrarem viram ressalva `nit` (seção "Ordem de merge") |
| Três features abertas com limite de 2 agentes pesados | certa | Seção "Paralelismo/Recursos": esta feature ocupa uma vaga por pouco tempo, e `scripts/resources.sh --wait` antes de cada agente |

## Ressalvas pendentes afetadas
- **Resolve** `aulas-infra-textos` D3 (`out/critic/aulas-infra-textos-1.json`): `aulas_logica` deixa de refazer
  `juntar`/`virgulas` (passo 7). O orquestrador tira a linha de "Ressalvas pendentes" no registro.
- **Fecha** o que os vereditos `out/critic/aulas-geometria-3-1.json` D2 (parte de `falas_da_aula`) e
  `out/critic/aulas-fracoes-1.json` D3 mandaram para extração. Esses dois não estão na tabela de ressalvas.
- Não mexe em `aulas-infra-textos` D1, D2, D4 e D5 nem nas outras ressalvas (`metodos-antes-das-questoes` D9,
  `quadro-rascunho` D8, `mapa-curricular` D8/D9, `ressalvas-core-1` D3).
