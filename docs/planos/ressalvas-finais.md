# Plano: ressalvas-finais

**Item do roadmap:** 15. **Ressalvas finais**: resolver as 13 ressalvas pendentes (minor/nit) da tabela "Ressalvas pendentes"   **Tipo de entrega:** código   **Data:** 2026-12-14

## Objetivo
Fechar as 13 ressalvas `minor`/`nit` da tabela "Ressalvas pendentes" do `ROADMAP.md`. Cada uma tem uma prova
verificável: um teste que falharia sem a correção, ou um grep que dá zero. O orquestrador então esvazia a tabela.
O comportamento do app não muda, salvo três falas da aula piloto, a mensagem de edição repetida do mapa curricular e a
leitura em voz de `1/f(x)`.

## Fora do escopo
- Qualquer coisa do item 16 (`cadastro-alunos`). **Não tocar** em `crates/olimpic-core/src/{alunos,ocupacao,sala,turma}.rs`,
  `crates/olimpic-core/tests/turma.rs`, `crates/olimpic-app/src/{interacao,cena,turma,estudo,persistencia,lib}.rs` nem
  em `crates/olimpic-app/tests/comum/mod.rs`. Este plano **não** mexe em `crates/olimpic-app/src/rascunho.rs` (a
  ressalva D8 se resolve só com teste) nem em `crates/olimpic-app/src/voz.rs`.
- Reescrever outras falas da piloto, mudar a estrutura das aulas ou o formato do mapa curricular.
- Mudar a leitura de hífen colado (`a-f(x)`): ela continua protegendo palavras com ênclise, como `vê-a` e `dá-o`. Só
  passa a ficar fixada em teste.
- Converter o `fold` de `tabelas_e_media.rs:479`: ele soma termos diferentes e não é o padrão de `soma_de`.
- Mexer nos `!explicacao.contains(...)` negativos (`primos_e_fatoracao.rs:591`) e no `starts_with` de
  `primos_e_fatoracao.rs:634`, que não são a mesma conferência.

## Lista fechada de arquivos (disjunta do item 16)

| Área | Arquivos |
|---|---|
| Dados | `aulas/galinhas-e-coelhos.json` |
| Core (src) | `crates/olimpic-core/src/voz.rs`, `crates/olimpic-core/src/curriculo/validar.rs` |
| Core (testes, auxiliares) | `crates/olimpic-core/tests/comum/aulas.rs`, `crates/olimpic-core/tests/aulas_do_curso.rs` |
| Core (testes, aulas) | `crates/olimpic-core/tests/aula_piloto.rs`, `crates/olimpic-core/tests/curriculo.rs`, `crates/olimpic-core/tests/aulas_divisibilidade/{paridade,criterios_de_divisibilidade,divisores_e_multiplos,primos_e_fatoracao}.rs`, `crates/olimpic-core/tests/aulas_numeros/{calculo_esperto,soma_dos_algarismos,contas_armadas}.rs`, `crates/olimpic-core/tests/aulas_problemas_tipo_1/{plantio_de_arvores,soma_e_diferenca}.rs`, `crates/olimpic-core/tests/banco_obmep_f1_1/parte1.rs`, `crates/olimpic-core/tests/banco_obmep_f1_2/parte3.rs`, `crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs`, `crates/olimpic-core/tests/aulas_proporcao/{main,escala_e_velocidade,razao_e_regra_de_tres,soma_e_razao,tabelas_e_media}.rs`, `crates/olimpic-core/tests/aulas_fracoes/porcentagem.rs`, `crates/olimpic-core/tests/aulas_problemas_tipo_2/{main,encontro_e_perseguicao}.rs` |
| App (testes) | `crates/olimpic-app/tests/quadro_rascunho.rs` |

Se precisar mexer em qualquer arquivo fora desta lista, o executor **para** e avisa o orquestrador, porque isso quebra o
paralelismo com o item 16.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `confere_explicacao(aula, id, trecho)` | `crates/olimpic-core/tests/comum/aulas.rs:205` | Passa a delegar a `confere_explicacao_da`, que é nova. As duas substituem todos os `assert!(… .explicacao.contains(…))` positivos |
| `confere_pecas_da_revisao` | `comum/aulas.rs:197` | Ganha a guarda de trecho vazio, que mora num lugar só (`exigir_trecho`) |
| `confere_gabarito_texto` | `comum/aulas.rs:317` | O `contains` dela passa a chamar `confere_explicacao_da`. Não fica uma segunda cópia |
| `passos_da_etapa` | `comum/aulas.rs:919` | A mensagem de pânico vai para a nova `sem_a_etapa(id, tipo)`, usada também por `etapa_mut` |
| `Fr` | `comum/aulas.rs:407` | `soma_de(u: Fr, vezes)` sai de `aulas_proporcao/main.rs` e vai para junto de `Fr` |
| `letra_solta_em` | `crates/olimpic-core/src/voz.rs:66` | Continua sendo o único predicado de letra solta. Só ganha o caso "`/` depois de dígito" |
| Regra de `/` → "sobre" | `voz.rs:209` (`trocar_simbolos`) | Passa a valer também com letra solta depois da barra (`1/f(x)`) |
| `r1_com_rascunho`, `folha`, `faixa_da_folha` | `crates/olimpic-app/tests/quadro_rascunho.rs` | Usados pelo teste novo do toque. O teste **não** chama `em_aula_com` direto, porque o item 16 pode mudar a assinatura dela |
| `aplicar_remendos`, `curriculo_minimo_valor`, `carregar` | `tests/comum/mod.rs`, `tests/curriculo.rs` | Teste novo da mensagem de edição repetida, no molde de `ciclo_mostra_o_caminho` |

## Passos

1. **metodos-antes-das-questoes D9: "Na linha N" vira "Após N trocas".** Arquivos: `aulas/galinhas-e-coelhos.json`
   e `crates/olimpic-core/tests/aula_piloto.rs`.
   - Trocas no JSON:
     - linha 293: `Na linha 8, 27 galinhas…` → `Após 8 trocas, 27 galinhas e 8 coelhos: 54 mais 32 dá 86 patas.`
     - linha 353: `Na linha 10, …` → `Após 10 trocas, 25 coelhos e 10 galinhas: 100 mais 20 dá 120 patas.`
     - linha 359: `Na linha 17, …` → `Após 17 trocas, 18 coelhos e 17 galinhas: 72 mais 34 dá 106. Depois 104, …`

     O resto da fala não muda. Cada fala fica com no máximo 100 caracteres (`MAX_CARACTERES_TRECHO`).
   - Em `numeros_das_falas_da_exposicao_conferidos` (`aula_piloto.rs:~955-992`), os três `format!("Na linha {k}, …")`
     viram `format!("Após {k} trocas, …")`, com os mesmos números calculados. O comentário "Linhas-âncora… na linha k"
     vira "depois de k trocas". Acrescentar uma asserção: nenhuma fala da exposição contém `format!("linha {k}")`
     para k em `(k1, k2, k3)`.
   - Teste: `cargo test -p olimpic-core --test aula_piloto`. Mudar só o teste faz o trecho faltar nas falas. Mudar só o
     JSON dispara a asserção nova e também falha o `format!` antigo.

2. **ressalvas-core-1 D3: `1/f(x)` e fixação de `[x]` e `a-f(x)`.** Arquivo: `crates/olimpic-core/src/voz.rs`.
   - Em `letra_solta_em`, aceitar `c[i - 1] == '/'` quando `i >= 2 && c[i - 2].is_ascii_digit()`. `km/h` continua
     fora, porque antes da barra vem `m`. Atualizar o doc: "nunca `/` depois de letra, por causa de `km/h`".
   - Em `trocar_simbolos` (`'/'`, linha 209), ler "sobre" quando o caractere seguinte é dígito **ou**
     `letra_solta_em(&c, i + 1)`. A regra fica numa expressão só.
   - No `mod tests` de `voz.rs`, ao lado das asserções de `f(x)` (linhas ~439-458):
     - `texto_falado("1/f(x)") == "1 sobre efe de xis"`
     - `texto_falado("2/x") == "2 sobre xis"`
     - `texto_falado("Contam-se 60 km/h")` sem mudança (a asserção já existe)
     - `texto_falado("[x]")`, com a saída exata, que deve ser `"[xis]"`
     - `texto_falado("a-f(x)")`, com a saída atual exata e o comentário "hífen colado não solta a letra, por causa de
       ênclises como `vê-a`"
     - `texto_falado("vê-a")` sem mudança

     Se `[x]` não der `"[xis]"`, o executor fixa a saída real e explica no commit.
   - Teste: `cargo test -p olimpic-core --lib voz`. Sem a mudança, `1/f(x)` dá `"1/fx"` e a asserção falha.

3. **mapa-curricular D9: a fase entra na mensagem de edição repetida.** Arquivos:
   `crates/olimpic-core/src/curriculo/validar.rs:264-272` e `crates/olimpic-core/tests/curriculo.rs`.
   - Mensagem nova: `format!("edição repetida: {} {}{} já está nas fontes (mesma prova, ano e fase)", f.prova, f.ano, fase)`,
     com `let fase = f.fase.map(|n| format!(" fase {n}")).unwrap_or_default();`.
   - Teste novo em `tests/curriculo.rs`: `edicao_repetida_mostra_a_fase`. Usa `aplicar_remendos` sobre
     `curriculo_minimo_valor()` e insere em `/fontes/-` duas cópias com ids novos. Uma é `OBMEP`/`Nível 1`/2025/fase 1;
     a outra é `Canguru de Matemática Brasil`/2025, com nível igual ao do mínimo e sem fase. O teste roda `carregar(...)`,
     pega o `expect_err` e filtra os erros cuja mensagem começa com `"edição repetida"`. Asserções:
     - um deles contém `"OBMEP 2025 fase 1 já está"`;
     - o outro contém `"Canguru de Matemática Brasil 2025 já está"`, sem `"fase"` entre o ano e "já".

     A fixture `prova-invalida-8.json` continua passando, porque ela confere regra e caminho, não o texto.
   - Teste: `cargo test -p olimpic-core --test curriculo`. Sem a mudança, a mensagem não tem `"fase 1"`.

4. **aulas-infra-textos D1: trecho vazio não passa mais.** Arquivos: `crates/olimpic-core/tests/comum/aulas.rs` e
   `crates/olimpic-core/tests/aulas_do_curso.rs`.
   - Em `comum/aulas.rs`:
     - Criar `fn exigir_trecho(trecho: &str, onde: &str)`. Ela entra em pânico com `"{onde}: trecho vazio"` se
       `trecho.trim().is_empty()`. É a única guarda.
     - Criar `pub fn confere_explicacao_da(p: &Pergunta, trecho: impl AsRef<str>)`. Ela chama `exigir_trecho` e
       verifica `p.explicacao.contains`, com a mensagem atual `"{id}: falta `{trecho}` em `{explicacao}`"`.
     - `confere_explicacao(aula, id, trecho)` passa a ser `confere_explicacao_da(perguntas_por_id(aula)[id], trecho)`.
     - `confere_pecas_da_revisao` chama `exigir_trecho(pecas, "revisão")` antes do `any`.
     - `confere_gabarito_texto` troca o próprio `assert!(p.explicacao.contains(texto), …)` por
       `confere_explicacao_da(p, texto)`.
     - `juntar` continua devolvendo `""` com lista vazia, como diz o doc. A guarda fica em quem confere.
   - Em `aulas_do_curso.rs`, três testes `#[should_panic(expected = "trecho vazio")]`, cada um com uma pergunta real da
     piloto (a 1ª de `perguntas_por_id`):
     - `confere_explicacao_com_trecho_vazio`, com `confere_explicacao(aula, id, juntar(&[], "e"))`;
     - `confere_explicacao_da_com_espacos`, com `"  "`;
     - `confere_pecas_da_revisao_com_trecho_vazio`, com `""`.
   - Teste: `cargo test -p olimpic-core --test aulas_do_curso`. Sem a guarda, os três não entram em pânico e falham.

5. **aulas-infra-textos D2: os `contains` de explicação escritos à mão viram `confere_explicacao(_da)`.** Arquivos:
   - `tests/aulas_divisibilidade/paridade.rs`: linhas 738, 935, 947, 959, 995, 1004, 1010
   - `tests/aulas_divisibilidade/criterios_de_divisibilidade.rs`: 379, 393, 461
   - `tests/aulas_divisibilidade/divisores_e_multiplos.rs`: 408, 420, 433, 446
   - `tests/aulas_divisibilidade/primos_e_fatoracao.rs`: 579, 638
   - `tests/aulas_numeros/calculo_esperto.rs`: 328
   - `tests/aulas_numeros/soma_dos_algarismos.rs`: 421
   - `tests/aulas_problemas_tipo_1/plantio_de_arvores.rs`: 362
   - `tests/aulas_problemas_tipo_1/soma_e_diferenca.rs`: 401
   - `tests/banco_obmep_f1_1/parte1.rs`: 85
   - `tests/banco_obmep_f1_2/parte3.rs`: 106

   Com `p: &Pergunta` à mão, usar `confere_explicacao_da(p, &trecho)`. Com só o id, usar
   `confere_explicacao(aula, id, …)`. Todos esses arquivos já importam `comum::aulas::*`. As mensagens de falha
   próprias de cada linha somem, porque a de `confere_explicacao_da` já diz o id e o trecho.
   - Teste: os testes dos blocos continuam passando (`cargo test -p olimpic-core --test aulas_divisibilidade --test
     aulas_numeros --test aulas_problemas_tipo_1 --test banco_obmep_f1_1 --test banco_obmep_f1_2`). Os greps do aceite
     dão zero. O passo é refatoração, então a prova é o grep zerado e os testes verdes.

6. **aulas-infra-auxiliares-2 D1 e D2: `sem_a_etapa` em comum e tamanho exato da exposição.** Arquivos:
   `tests/comum/aulas.rs` e `tests/aulas_do_curso.rs`.
   - Em `comum/aulas.rs`, criar `pub fn sem_a_etapa(id: &str, tipo: TipoEtapa) -> String`, que devolve
     `format!("a aula `{id}` não tem a etapa {tipo:?}")`. `passos_da_etapa` passa a usar
     `.unwrap_or_else(|| panic!("{}", sem_a_etapa(&aula.id, tipo)))`.
   - `etapa_mut` (`aulas_do_curso.rs:386-392`) vira
     `let Aula { id, etapas, .. } = aula; etapas.iter_mut().find(|e| e.etapa == tipo).unwrap_or_else(|| panic!("{}", sem_a_etapa(id, tipo)))`.
     Assim some o `aula.id.clone()`.
   - Teste: `#[should_panic(expected = "não tem a etapa")] fn etapa_mut_sem_a_etapa()`, irmão de
     `passos_da_etapa_sem_a_etapa`.
   - D2: em `falas_por_etapa_e_da_aula` (`aulas_do_curso.rs:~755`), calcular o esperado por outro caminho. Pegar
     `let passos = passos_da_etapa(aula, TipoEtapa::Exploracao);` e
     `let corte = passos.iter().position(|p| matches!(p, Passo::Pergunta(_))).expect("a exploração tem pergunta");`.
     Contar as `Passo::Fala` em `passos[..corte]` e fazer `assert_eq!(exposicao.len(), esperado)`. Os asserts atuais
     de prefixo e mínimo continuam.
   - Teste: `cargo test -p olimpic-core --test aulas_do_curso`. Um `take_while` que parasse no 1º `Escrever` passaria
     no assert antigo e reprova no novo, que exige o tamanho exato.

7. **aulas-proporcao D2: `soma_de` vai para comum.** Arquivos: `tests/comum/aulas.rs`, `tests/aulas_proporcao/main.rs`,
   `tests/aulas_proporcao/{escala_e_velocidade,razao_e_regra_de_tres,soma_e_razao}.rs`, `tests/aulas_fracoes/porcentagem.rs`
   e `tests/aulas_do_curso.rs`.
   - `pub fn soma_de(u: Fr, vezes: i64) -> Fr` vai para `comum/aulas.rs`, logo depois do `impl Fr`, com o doc atual.
   - Sai de `aulas_proporcao/main.rs`, junto com o `use comum::aulas::Fr;`, que fica sem uso. O doc do módulo deixa de
     prometer "o que as aulas do bloco dividem fica aqui", ou passa a dizer que não sobrou nada.
   - Os três `use crate::soma_de;` saem: o glob `crate::comum::aulas::*` já traz a função.
   - `porcento_de` (`porcentagem.rs:17-20`) vira `soma_de(valor / Fr::de(100), pct)`.
   - Teste novo em `aulas_do_curso.rs`, `soma_de_soma_vez_por_vez`, com três asserções:
     - `soma_de(Fr::novo(1, 3), 3) == Fr::de(1)`;
     - `soma_de(Fr::de(7), 0) == Fr::de(0)`;
     - `soma_de(Fr::novo(5, 2), 4) == Fr::de(10)`.
   - Teste: `cargo test -p olimpic-core --test aulas_proporcao --test aulas_fracoes --test aulas_do_curso`.

8. **aulas-proporcao D11: `RODADA_DO_EXEMPLO`.** Arquivo: `tests/aulas_proporcao/tabelas_e_media.rs`.
   - Criar `const RODADA_DO_EXEMPLO: usize = 3;` perto de `PONTOS` (linha 125), com doc.
   - Linhas ~594-599: `format!("…na linha da {RODADA_DO_EXEMPLO}ª rodada estão {} pontos", PONTOS[RODADA_DO_EXEMPLO - 1])`.
   - Teste: `cargo test -p olimpic-core --test aulas_proporcao`, que continua verde, mais o grep do aceite.

9. **aulas-problemas-tipo-2 D9: velocidade relativa zero e linha longa.** Arquivos:
   `tests/aulas_problemas_tipo_2/encontro_e_perseguicao.rs` e `tests/aulas_problemas_tipo_2/main.rs`.
   - Logo no começo de `na_pista` (linha 116), inserir
     `assert!(opostos || v1 != v2, "a distância entre os dois não muda");`.
   - Teste novo no mesmo módulo: `#[should_panic(expected = "a distância entre os dois não muda")] fn na_pista_sem_velocidade_relativa() { na_pista(400, 3, 3, false); }`.
     Sem o assert, a chamada devolve 1 e o teste falha.
   - Quebrar a linha 5 do doc de `main.rs` para no máximo 120 colunas, sem mudar o texto.
   - Teste: `cargo test -p olimpic-core --test aulas_problemas_tipo_2`.

10. **aulas-infra-textos D4 e D5: clones, vírgula e `use` duplicado.** Arquivos: `tests/aulas_numeros/contas_armadas.rs`,
    `tests/aulas_restos_e_medidas/main.rs` e `tests/aulas_do_curso.rs`.
    - D4: `contas_armadas.rs:73-79` passa a usar `so_um(ex)`, `so_um(v5)`, `so_um(vsub)`, `so_um(s3)` e
      `so_um(de_143)`, sem `.clone()`, porque nenhum desses vetores é usado depois.
    - D5: na linha 6 do doc de `aulas_restos_e_medidas/main.rs`, "(a primeira coincidência de ciclos, e a posição num
      ciclo)" vira "(a primeira coincidência de ciclos e a posição num ciclo)". Em `aulas_do_curso.rs:11-17`, juntar os
      dois `use comum::aulas::{…}` num só (o `rustfmt` ordena). Acrescentar os nomes novos dos passos 4, 6 e 7:
      `confere_explicacao`, `confere_explicacao_da`, `confere_pecas_da_revisao`, `perguntas_por_id`, `sem_a_etapa`,
      `soma_de` e `Fr`, este último se ainda não estiver na lista.
    - Teste: os greps do aceite e `cargo test -p olimpic-core --test aulas_numeros --test aulas_restos_e_medidas`.

11. **quadro-rascunho D8: teste de tela de toque e movimentos no mesmo quadro.** Arquivo:
    `crates/olimpic-app/tests/quadro_rascunho.rs`. Nada muda em `src/rascunho.rs`.
    - Teste novo `toque_e_movimentos_no_mesmo_quadro_comecam_no_toque`:
      1. `let mut h = r1_com_rascunho();` e `let (de, para) = faixa_da_folha(&h, 0.4);`.
      2. `h.hover_at(de); h.run();`.
      3. No **mesmo** quadro: `h.drag_at(de); h.hover_at(de + (para - de) / 2.0); h.hover_at(para); h.run();`.
      4. `h.drop_at(para); h.run();`.
    - Asserções:
      - `nome_da_folha(&h) == UM_TRACO`;
      - o primeiro ponto do traço está a menos de 1 px de `de - folha.min` (relativo à folha);
      - o primeiro ponto está a mais de 10 px de `para - folha.min`.
    - Verificação de mutação, só local e sem commit: trocar `toque: ui.input(|i| i.pointer.press_origin()).or(ultima)`
      por `toque: ultima` em `src/rascunho.rs:241`, rodar o teste, ver falhar, e **reverter**. Confirmar com
      `git diff --exit-code crates/olimpic-app/src/rascunho.rs`. Registrar no commit que a mutação foi testada.
    - Teste: `cargo test -p olimpic-app --test quadro_rascunho`.

12. **Portão rápido e commit.** Rodar `source scripts/cargo-env.sh && bash scripts/check.sh --quick`. Fazer commits
    pequenos, um por passo ou por grupo de passos (`fix(ressalvas-finais): …`), citando o defeito, por exemplo
    "aulas-infra-textos D1". **Não** editar `ROADMAP.md` nem `FEITO.md`, que são do orquestrador.

## Paralelismo
- **Dentro deste plano: sequencial**, num só worktree (`../Olimpic-wt/ressalvas-finais`). Os passos 4, 5, 6, 7 e 10
  mexem nos mesmos `tests/comum/aulas.rs` e `tests/aulas_do_curso.rs`. Os demais passos são pequenos e não valem um
  segundo agente pesado compilando.
- **Com o item 16 (`cadastro-alunos`): pode rodar em paralelo.** A "Lista fechada de arquivos" acima não tem nenhum
  arquivo do item 16. A única proximidade é `crates/olimpic-app/tests/quadro_rascunho.rs`: o teste novo usa só os
  auxiliares locais (`r1_com_rascunho`). Se o item 16 mudar `em_aula_com`, o conflito fica restrito à função
  `aula_na_pergunta`, que este plano não toca.

## Ordem de merge
feat/ressalvas-finais → feat/cadastro-alunos

Este plano é menor e mexe quase só em testes, então entra primeiro. Se o item 16 terminar antes, a ordem inversa
também funciona, porque os arquivos são disjuntos.

## Aceite verificável
Rodar no worktree, no Git Bash, depois de `source scripts/cargo-env.sh`:

- [ ] D9 metodos: `grep -cE 'Na linha [0-9]' aulas/galinhas-e-coelhos.json` → `0`, e
      `grep -c 'Após 8 trocas\|Após 10 trocas\|Após 17 trocas' aulas/galinhas-e-coelhos.json` → `3`.
      `cargo test -p olimpic-core --test aula_piloto` passa.
- [ ] D8 rascunho: `cargo test -p olimpic-app --test quadro_rascunho toque_e_movimentos_no_mesmo_quadro` → 1 teste
      passando. O commit registra que a mutação `toque: ultima` faz esse teste falhar.
      `git diff main -- crates/olimpic-app/src/rascunho.rs` sai vazio.
- [ ] D9 mapa: `cargo test -p olimpic-core --test curriculo edicao_repetida_mostra_a_fase` passa.
      `grep -n 'fase {n}' crates/olimpic-core/src/curriculo/validar.rs` mostra a mensagem de edição repetida.
- [ ] D1 textos: `cargo test -p olimpic-core --test aulas_do_curso trecho_vazio` → 2 testes passando, e
      `cargo test -p olimpic-core --test aulas_do_curso com_espacos` → 1. São os três `should_panic` do passo 4.
- [ ] D2 textos: `grep -rnE '\.explicacao\.contains\(' crates/olimpic-core/tests --include=*.rs | grep -v 'comum/aulas.rs'`
      → nenhuma linha. `grep -rnE -A1 '\.explicacao$' crates/olimpic-core/tests --include=*.rs | grep -c '\.contains('`
      → `0`. `grep -c 'explicacao.contains' crates/olimpic-core/tests/comum/aulas.rs` → `1`, só em
      `confere_explicacao_da`.
- [ ] D1 auxiliares-2: `grep -c 'não tem a etapa' crates/olimpic-core/tests/comum/aulas.rs` → `1`, e
      `grep -c 'não tem a etapa' crates/olimpic-core/tests/aulas_do_curso.rs` dá só as linhas dos `should_panic`
      (`expected = …`), nenhuma em `format!`/`panic!`. `grep -n 'aula.id.clone()' crates/olimpic-core/tests/aulas_do_curso.rs`
      → nada.
- [ ] D2 auxiliares-2: `grep -n 'assert_eq!(exposicao.len()' crates/olimpic-core/tests/aulas_do_curso.rs` → 1 linha.
- [ ] D2 proporção: `grep -rn 'fn soma_de' crates/olimpic-core/tests` → só `comum/aulas.rs`, e
      `grep -rn 'fold(Fr::de(0), |soma, _|' crates/olimpic-core/tests` → só `comum/aulas.rs`.
      `grep -rn 'use crate::soma_de' crates/olimpic-core/tests` → nada.
- [ ] D11 proporção: `grep -n 'RODADA_DO_EXEMPLO' crates/olimpic-core/tests/aulas_proporcao/tabelas_e_media.rs` → 3 linhas
      ou mais (const, `format!` e índice), e `grep -n '2 + 1' crates/olimpic-core/tests/aulas_proporcao/tabelas_e_media.rs`
      → nada.
- [ ] D9 tipo-2: `cargo test -p olimpic-core --test aulas_problemas_tipo_2 na_pista_sem_velocidade_relativa` passa, e
      `awk 'length > 120' crates/olimpic-core/tests/aulas_problemas_tipo_2/main.rs` → nada. Usar
      `LC_ALL=C.UTF-8 awk` para contar caracteres, não bytes.
- [ ] D4 textos: `grep -c 'so_um(.*\.clone())' crates/olimpic-core/tests/aulas_numeros/contas_armadas.rs` → `0`.
- [ ] D5 textos: `grep -c 'ciclos, e a posição' crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs` → `0`, e
      `grep -c '^use comum::aulas::' crates/olimpic-core/tests/aulas_do_curso.rs` → `1`.
- [ ] D3 voz: `cargo test -p olimpic-core --lib voz` passa, com asserções para `1/f(x)` → `"1 sobre efe de xis"`,
      `2/x`, `[x]`, `a-f(x)`, `vê-a` e `km/h`.
- [ ] Escopo: `git diff --name-only main...feat/ressalvas-finais` lista só arquivos da "Lista fechada de arquivos".
- [ ] `bash scripts/check.sh --quick` passa no worktree, e `scripts/wt.sh gate ressalvas-finais` (portão completo)
      também.
- [ ] Na aula piloto, a fala da tabela diz "Após 8 trocas", "Após 10 trocas" e "Após 17 trocas", e nenhuma fala passa
      de 100 caracteres. Isso já é conferido por `numeros_das_falas_da_exposicao_conferidos`.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A fala nova da piloto passa de 100 caracteres | baixa | "Após N trocas" acrescenta só 3 caracteres (falas de 87 → 90). O teste de tamanho já existe |
| A piloto tem conteúdo aprovado num portão antigo | baixa | Só troca o rótulo da contagem: números e estrutura iguais. Foi pedido pela ressalva. O crítico confere com a rubrica `codigo` e lê as três falas |
| `/` antes de letra muda a leitura de outro texto do curso | baixa | Hoje não há `dígito/letra` em `aulas/` nem em `banco/` (grep feito ao planejar). `km/h` continua protegido e testado. A regra `aulas_do_curso` (`SIMBOLOS_CRUS`) confere todas as falas |
| `[x]` ou `a-f(x)` dão uma saída diferente da prevista | média | O executor fixa a saída real no teste e explica no commit. A ressalva pede **fixar**, não mudar, `a-f(x)` |
| No kittest, o `drag_at` e os `hover_at` no mesmo quadro não disparam `drag_started` | baixa | Se o 1º ponto vier igual em ambos os casos, o executor verifica com a mutação. Se a mutação não falhar, ele avisa e não inventa um teste fraco |
| A guarda de trecho vazio quebra algum teste que hoje passava com `""` | média | Esse é justamente o defeito. O executor corrige o teste que montava trecho vazio (dado faltando) e cita no commit |
| Conflito com o item 16 em `quadro_rascunho.rs` | baixa | Só um teste novo no fim do arquivo, usando auxiliares locais |
| Compilação pesada de todos os testes do core | média | `scripts/resources.sh --wait` antes. Jobs = `scripts/resources.sh --jobs`. No máximo 2 agentes pesados (este e o do item 16) |

## Ressalvas pendentes afetadas
Resolve as 13 linhas da tabela "Ressalvas pendentes" do `ROADMAP.md`:

| Feature | Defeitos | Passo |
|---|---|---|
| metodos-antes-das-questoes | D9 | 1 |
| quadro-rascunho | D8 | 11 |
| mapa-curricular | D9 | 3 |
| aulas-infra-textos | D1 | 4 |
| aulas-infra-textos | D2 | 5 |
| aulas-infra-textos | D4 e D5 | 10 |
| aulas-infra-auxiliares-2 | D1 e D2 | 6 |
| aulas-proporcao | D2 | 7 |
| aulas-proporcao | D11 | 8 |
| aulas-problemas-tipo-2 | D9 | 9 |
| ressalvas-core-1 | D3 | 2 |

Nenhuma piora. Ao registrar, o orquestrador esvazia a tabela, ou deixa nela só o que o crítico mantiver aberto.
