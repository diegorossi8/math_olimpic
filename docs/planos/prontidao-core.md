# Plano: prontidao-core

**Item do roadmap:** 13 — Trilha, domínio e revisão espaçada (feature C de `docs/planos/trilha-dominio-revisao.md`):
painel de prontidão por prova, no core.
**Tipo de entrega:** codigo   **Data:** 2026-12-08

**Onda 2**: o worktree só é criado **depois do merge de `feat/trilha-core`** (usa `ProgressoDaTrilha`, `Trilha` e
`MapaValido::aulas_em_ordem`). Roda em paralelo com `trilha-tela` (arquivos disjuntos).

## Objetivo
O core monta, para cada prova-alvo (OBMEP, Canguru, OBM, OPM, na ordem de `PROVAS_ALVO`), um cartão de prontidão só com
números medidos: quanto das questões da amostra daquela prova os tópicos dominados cobrem, como foram os simulados de
cada estilo da prova, quais tópicos de maior peso ainda faltam e **um** próximo passo — com o aviso de que a medida não
garante medalha (DECISÃO 4 do plano-mestre).

## Fora do escopo
- Tela e aba (feature E).
- Índice único de prontidão, previsão de nota ou de medalha.
- Aproveitamento por tópico nos treinos e simulados (o histórico guarda; usar fica para depois).
- Separar por aluno (regra 8: soma todos).

## Decisões de comportamento (fonte única: doc de `src/prontidao.rs`)
- **Entrada:** `prontidao(mapa: &MapaValido, trilha: &Trilha, historico: &HistoricoDeProvas, caderno: &CadernoErros,
  hoje: Data) -> Vec<ProntidaoDaProva>` (um por prova-alvo, na ordem de `PROVAS_ALVO`). Puro; nada lido de fora.
- **Cobertura:** `Peso { questoes, total }` com `questoes` = soma de `mapa.peso(t, prova).questoes` dos tópicos de
  `trilha.progresso().topicos_dominados(mapa)` e `total` = `mapa.peso(_, prova).total`. Linha: `"Domínio: os tópicos
  dominados cobrem {p} das questões da amostra ({q} de {t})."` (`p` por `formatar_decimos(peso.decimos())`).
- **Simulados (um por estilo da prova, na ordem de `FORMATOS_OFICIAIS` com `formato.prova == prova.nome`):** só
  registros do histórico com `origem == Simulado` e `estilo` igual. Sem nenhum: `"{rótulo do formato}: nenhum simulado
  feito ainda."`. Um só: `"{rótulo}: 1 simulado feito, em {dd/mm/aaaa}: nota {n} de {m} ({p})."`. Dois ou mais:
  `"{rótulo}: {s} simulados feitos; o último em {dd/mm/aaaa}, nota {n} de {m} ({p}); média dos {k} últimos: {pm}."`
  com `k = min(3, s)`, nota por `texto_da_nota`, `p`/`pm` em décimos de ponto percentual
  (`nota / nota_maxima`, exato, arredondando para cima na metade, negativa vira 0) e a média **simples** dos
  percentuais (como `pesos::media_decimos`).
- **Reforçar:** até 3 tópicos **não dominados** com `peso(t, prova).questoes > 0`, do maior para o menor número de
  questões, empate pela ordem de ensino. Linha `"Pesam mais e ainda faltam: {nome} ({p}), {nome} ({p}), {nome} ({p})."`;
  nenhum: `"Todos os tópicos cobrados nesta prova estão dominados."`.
- **Próximo passo (uma linha, prioridade fixa):**
  1. Há página vencida no caderno (`caderno.vencidas(hoje)`): `"Próximo passo: revise as {n} questões do caderno de
     erros marcadas para hoje."` (metodologia 6.2: antes da prova, a revisão começa pelo caderno);
  2. senão, há tópico não dominado com peso nesta prova cuja **próxima aula do tópico** (a 1ª não dominada dele) está
     liberada: o de maior peso (empate pela ordem de ensino) → `"Próximo passo: estude {nome do tópico} ({p} das
     questões desta prova) na aula “{título}”."`;
  3. senão, algum estilo da prova sem simulado: `"Próximo passo: faça o simulado {rótulo}."` (o 1º estilo sem);
  4. senão: `"Próximo passo: faça outro simulado e compare com a média."`.
  O título da aula vem de `titulos: &BTreeMap<String, String>` (parâmetro de `visao`; sem título, o id).
- **Visão:** `visao(p: &[ProntidaoDaProva], mapa, titulos) -> VisaoProntidao { titulo: TITULO_PRONTIDAO, aviso:
  AVISO_PRONTIDAO, cartoes: Vec<CartaoDaProva { titulo: String /* ProvaAlvo::rotulo(), "OBMEP — Nível 1" */, linhas:
  Vec<String> /* domínio, um por estilo, reforçar, próximo passo */ }> }`. `TITULO_PRONTIDAO = "Prontidão por prova"`;
  `AVISO_PRONTIDAO = "Estas medidas mostram o preparo de hoje; nenhuma delas garante medalha."`.
- **Razão em décimos (`src/curriculo/pesos.rs`):** `pub fn razao_decimos(num: u64, den: u64) -> u32` (a conta de hoje
  de `percentual_decimos`, com arredondamento para cima na metade; den 0 → 0); `percentual_decimos(q, t)` passa a
  delegar a ela. A razão de duas notas (`Numero`, frações) é `razao_decimos(a·d, b·c)` para `a/b` sobre `c/d`, feita
  numa função privada de `prontidao.rs`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `MapaValido::{peso, ordem_de_ensino, nome_do_topico, aulas_em_ordem}`, `Peso::decimos`, `formatar_decimos`, `media_decimos`, `percentual_decimos` | `src/curriculo/{mod.rs,pesos.rs}` | Cobertura, reforçar, médias; `percentual_decimos` vira caso particular de `razao_decimos` |
| `ProgressoDaTrilha::{topicos_dominados, topico_dominado, situacao, aula_dominada}`, `Trilha::progresso` | `src/trilha/` (feature A) | Domínio por tópico e "próxima aula do tópico liberada" |
| `PROVAS_ALVO`, `ProvaAlvo::rotulo` | `src/identidade.rs` | Ordem e título dos cartões |
| `FORMATOS_OFICIAIS`, `FormatoOficial::{prova, rotulo, estilo}` | `src/banco/estilo.rs` | Estilos de cada prova (OBMEP tem 1ª e 2ª fase) |
| `HistoricoDeProvas::provas`, `RegistroDeProva::{origem, estilo, data, nota, nota_maxima}`, `Origem::Simulado` | `src/historico.rs`, `src/caderno/mod.rs` | Simulados por estilo |
| `texto_da_nota` | `src/prova/nota.rs` | "14", "70,5" |
| `CadernoErros::vencidas` | `src/caderno/mod.rs` | Próximo passo 1 |
| `teste_aux` e fixture `tests/fixtures/curriculo/minimo.json` | só leitura | Testes exatos |

## Arquivos (lista fechada)
- `crates/olimpic-core/src/prontidao.rs` (novo)
- `crates/olimpic-core/src/lib.rs` (só `pub mod prontidao;`)
- `crates/olimpic-core/src/curriculo/pesos.rs` (`razao_decimos` e teste)
- `crates/olimpic-core/tests/prontidao.rs` (novo)

## Passos
1. **Razão em décimos** — arquivo: `src/curriculo/pesos.rs` — teste `razao_decimos_casos_feitos_a_mao`:
   `razao_decimos(141, 500)` = 282 ("28,2%": 70,5 de 250), `razao_decimos(1, 16)` = 63, `(0, 5)` = 0, `(3, 0)` = 0,
   `(u64::from(u32::MAX), 1)` sem estouro (satura em `u32::MAX`); `percentual_decimos_arredonda_para_cima_na_metade`
   (existente) continua igual.
2. **Cálculo** — arquivo: `src/prontidao.rs` — testes unitários com a fixture mínima (2 questões por prova; topico-a e
   topico-b classificados) e registros de histórico montados à mão: `cobertura_soma_os_dominados` (com `aula-a`
   dominada: OBMEP `Peso{q,2}` igual a `mapa.peso("topico-a","OBMEP")`), `simulados_por_estilo_so_simulado`
   (um treino não conta; OBMEP tem 2 linhas, 1ª e 2ª fase), `media_dos_3_ultimos` (4 simulados 10, 12, 14, 16 de 20
   → último 80,0%, média dos 3 últimos `(60+70+80)/3` = 70,0%), `nota_fracionaria_exata` (70,5 de 250 → "28,2%"),
   `reforcar_ate_3_por_peso_e_ordem`, `proximo_passo_prioridades` (4 cenários, um por prioridade, texto exato).
3. **Visão** — arquivo: `src/prontidao.rs` — teste `visao_textos_exatos` (título, aviso, 4 cartões na ordem de
   `PROVAS_ALVO`, linhas exatas de um cartão).
4. **Mapa real** — arquivo: `tests/prontidao.rs` — testes: `real_sem_progresso` (cobertura 0,0% nas 4 provas; OBMEP
   reforçar começa por "Lógica e dedução (13,8%)"; próximo passo da OBMEP: `"Próximo passo: estude Lógica e dedução
   (13,8% das questões desta prova) na aula “Verdade e mentira: supor um caso e testar”."`),
   `real_com_operacoes_dominado` (com `calculo-esperto` e `estimativa-e-limites` dominadas: OBMEP "3,8% … (5 de 130)",
   Canguru "2,5% … (3 de 120)", OBM "2,2% … (1 de 45)", OPM "0,0% … (0 de 35)"; comentário "números da amostra de
   2026-12-08: atualizar se o mapa mudar"; o teste também confere que cada `q`/`t` é igual a `mapa.peso`),
   `revisao_vencida_vem_primeiro` (caderno com 1 página vencida → o próximo passo das 4 provas é o da revisão).
5. **Doc** — `//!` de `src/prontidao.rs` com as decisões numeradas (cobertura, simulados, reforçar, próximo passo,
   aviso) e a frase da visão do produto ("mede e mostra a prontidão, sem prometer resultado").

## Paralelismo
Sequencial dentro da feature. Em paralelo com `trilha-tela` (onda 2): esta toca só `prontidao.rs`, `lib.rs`,
`curriculo/pesos.rs` e `tests/prontidao.rs`; `trilha-tela` não toca nenhum deles.

## Ordem de merge
feat/revisao-core → feat/prontidao-core → feat/trilha-tela

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --lib prontidao::` → ao menos 7 testes passando.
- [ ] `cargo test -p olimpic-core --lib curriculo::pesos` → passa, com `razao_decimos_casos_feitos_a_mao`.
- [ ] `cargo test -p olimpic-core --test prontidao` → 3 testes passando, com os números 3,8% / 2,5% / 2,2% / 0,0%.
- [ ] `bash scripts/check.sh --quick` passa no worktree.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Lotes de amostra do mapa mudarem os percentuais do teste real | média | Literais só em `real_com_operacoes_dominado`, comentados; o mesmo teste compara com `mapa.peso` |
| "Próximo passo" ser lido como promessa | baixa | Frases no imperativo de estudo, nunca de resultado; `AVISO_PRONTIDAO` fixo em todo cartão |
| Estouro na razão de notas fracionárias | baixa | `u64` com saturação; teste com `u32::MAX` |

## Ressalvas pendentes afetadas
Nenhuma.
