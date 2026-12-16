# CLAUDE.md — Olimpic

## Projeto

- Pasta: `C:\Olimpic` (Git Bash: `/c/Olimpic`), Windows 10 **nativo**; os scripts rodam no Git Bash (`bash scripts/x.sh`).
  **WSL proibido** (trava a máquina): nunca chamar `wsl.exe`. Branch principal: `main`.
- Produto: preparatório para olimpíadas de matemática do 6º ano (OBMEP N1, Canguru E, OBM N1, OPM) em forma de
  **gêmeo digital de sala de aula**. A visão e os requisitos estão no topo do `ROADMAP.md`.
- **Toda aula segue `metodologia.md`** (estrutura da aula na seção 4.2, variação na 2.2, erros na 2.4, caderno de erros
  na 6.2). Problemas são originais, no estilo das provas, com referência à prova que os inspirou; nada de copiar
  enunciado oficial.
- Item do roadmap marcado com ⛔ é um **portão de aprovação**: não executar; gravar `status=bloqueado`, explicar ao
  usuário o que ele deve avaliar e parar até a aprovação explícita.
- Outros arquivos: `fluxo 1.md` (o guia original do fluxo) e `docs/fluxo-implementado.md`.
- **Stack:** Rust stable (`rust-toolchain.toml`), workspace com `crates/olimpic-core` (lógica pura) e
  `crates/olimpic-app` (egui/eframe 0.38, backend glow; WASM via trunk 0.22.2).
- **Pré-requisito:** Visual Studio Build Tools com a carga "Desenvolvimento para desktop com C++" (MSVC + Windows SDK);
  sem o SDK nada linka.
- **Comandos:** `bash scripts/instalar-ferramentas.sh` (uma vez: trunk, wasm-bindgen, jq e shellcheck com versão fixa e
  SHA-256, mais o target wasm, rustfmt e clippy) e `--conferir` (sem rede: diz o que falta, inclusive MSVC e SDK);
  `bash scripts/check.sh [--quick]`; `cargo test -p olimpic-core`; `bash scripts/app.sh serve` → abrir
  `http://localhost:8080` no navegador; `bash scripts/app.sh build` (gera `crates/olimpic-app/dist/`);
  `bash scripts/smoke-web.sh`. Janela nativa (opcional):
  `source scripts/cargo-env.sh && cargo run -p olimpic-app --release`.
- **Target fora do repo:** `scripts/cargo-env.sh` põe o target em `%LOCALAPPDATA%\olimpic-target\<worktree>` (semeado do
  main sem os crates do workspace; apagado por `wt.sh remove`; `OLIMPIC_TARGET_BASE` muda a base, ex.: `C:/ot` se o
  caminho ficar longo demais). Rodar cargo à mão: `source scripts/cargo-env.sh` antes.
- **Regras de arquitetura:**
  1. `olimpic-core` não depende de egui/eframe/web-sys/wasm-bindgen — o portão confere.
  2. Toda regra de negócio, número e texto do domínio mora no core, com teste; o app só desenha e traduz eventos em
     chamadas ao core.
  3. Tempo e aleatoriedade entram como parâmetro (relógio/semente injetados), nunca lidos escondidos no core.
  4. Versões de dependências só em `[workspace.dependencies]`.
  5. `unsafe` proibido (`forbid`).
  6. Testes de tela com `egui_kittest` (sem GPU); o portão completo inclui clippy WASM, `trunk build` e o smoke
     headless.
- Idioma: português do Brasil em código, commits, docs e respostas.

## Fluxo de trabalho (orquestrador + agentes)

A sessão principal é o **orquestrador**: ela **não programa a feature**. Escolhe o próximo item do `ROADMAP.md`,
manda o `planejador` planejar, o `executor` executar num worktree isolado, o `critico` dar nota (passa com 90),
roda o portão, faz o merge, registra em `FEITO.md` e limpa o que ficou rodando.

Pedido típico do usuário: *"siga o fluxo do CLAUDE.md e faça o próximo item do ROADMAP"* (ou "faça o item X").

### Arquivos do fluxo

| Arquivo | Dono | Para que serve |
|---|---|---|
| `ROADMAP.md` | orquestrador | **Só o que falta**, em ordem (tabela "Ordem") + "Ressalvas pendentes" |
| `FEITO.md` | orquestrador | Concluídos: data, item, commit, nota do crítico, ressalvas |
| `docs/planos/<feature>.md` | planejador | Um plano por funcionalidade |
| `docs/critic.md` | — | Rubricas do crítico por tipo de entrega |
| `.claude/agents/{planejador,executor,critico}.md` | — | Os três agentes (modelo e esforço fixos) |
| `.claude/state/estado.md` | orquestrador | Batimento/handoff (fora do git). Escrito **só** via `scripts/estado.sh` |
| `out/critic/<feature>-<n>.json` | orquestrador | Vereditos (fora do git). Gravados **só** via `scripts/critic-verdict.sh save` |

### Scripts

| Script | Uso |
|---|---|
| `scripts/check.sh [--quick]` | Portão: format + lint (warnings = erro) + testes + build. `--quick` sem o build |
| `scripts/wt.sh new\|gate\|merge\|remove\|list <feature>` | Worktree `../Olimpic-wt/<feature>`, branch `feat/<feature>` |
| `scripts/critic-verdict.sh save\|summary\|last` | Valida e grava o veredito, recalcula `pass` |
| `scripts/estado.sh set chave=valor ...\|show\|idle` | Grava o batimento (carimba hora e id da sessão) |
| `scripts/resources.sh [--wait\|--jobs\|--track\|--leftovers\|--kill-session]` | CPU/RAM do Windows < 90%, processos esquecidos |
| `scripts/resume-after-limit.sh --register [--dry]\|--unregister\|--status\|--run` | Retomada de hora em hora após o limite de uso |

### Etapas

| # | Etapa | Quem | Saída / condição para avançar |
|---|---|---|---|
| 0 | **Preparar** | orquestrador | Próximo item do `ROADMAP.md` (ordem da tabela) e nome `<feature>` em kebab-case. `scripts/estado.sh set status=em-andamento item=... etapa=0 proximo=...`. `scripts/resume-after-limit.sh --register`. `scripts/resources.sh --wait`. |
| 1 | **Planejar** | planejador | `docs/planos/<feature>.md`. O orquestrador confere se respeita este arquivo e se o aceite é verificável. `DECISÃO DO USUÁRIO` no relatório → perguntar antes de seguir. |
| 2 | **Executar** | executor | `scripts/wt.sh new <feature>` → executor implementa no worktree com testes, portão rápido passando, commit. |
| 3 | **Criticar** | critico | Veredito → `scripts/critic-verdict.sh save <feature> <n>`. `pass` → etapa 4. Senão o executor corrige **só os defeitos** → nova rodada. Até **3 rodadas**; se a 3ª não passar, **aprova com ressalvas**: defeitos de `stillOpen` vão para "Ressalvas pendentes" do `ROADMAP.md` com o caminho do veredito, e o trabalho segue. **Exceção:** `blocker` aberto na 3ª rodada não é mergeado — `status=bloqueado` e perguntar ao usuário. |
| 4 | **Portão** | orquestrador | `scripts/wt.sh gate <feature>` (portão **completo** no worktree). Falhou → volta ao executor (não conta como rodada do crítico). |
| 5 | **Merge** | orquestrador | `scripts/wt.sh merge <feature>` (merge `--no-ff` no `main` + portão rápido no `main`), **um branch por vez**, na ordem do plano. Depois `scripts/wt.sh remove <feature>`. |
| 6 | **Registrar** | orquestrador | Item **sai** do `ROADMAP.md` e **entra** no `FEITO.md` (data, commit do merge, nota final, ressalvas). Commit no `main`: `docs: registra <feature> no FEITO`. "Feito" = mergeado **e** testado no `main`. |
| 7 | **Limpar** | orquestrador | `scripts/resources.sh --leftovers`; `--kill-session` encerra só o que a sessão iniciou. ORIGEM=outra → **perguntar antes** de matar. Sem próximo item: `scripts/estado.sh idle` (a retomada se desliga sozinha). |

```
ROADMAP ─► planejador ─► plano ─► executor (worktree) ─► critico ──<90──► executor corrige (máx. 3 rodadas)
                                                            │ ≥90 (ou 3ª rodada: aprova com ressalvas, salvo blocker)
                                                            ▼
                                portão completo ─► merge no main ─► portão rápido ─► FEITO.md ─► limpar
```

### Como chamar os agentes

- **planejador:** item do roadmap, `<feature>` e "escreva `docs/planos/<feature>.md`".
- **executor:** caminho do worktree, branch, caminho do plano **ou** do veredito a corrigir. Paralelo: um executor
  por worktree, cada um com sua lista de arquivos do plano.
- **critico:** worktree, branch, caminho do plano, `iteration` e (rodada ≥ 2) o veredito anterior **e** as
  contestações do executor com evidência. **Nunca** passar o relatório/autoavaliação do executor.

### Batimento (`.claude/state/estado.md`)

A **cada mudança de etapa** (e a cada rodada do crítico), antes de seguir:

```bash
scripts/estado.sh set status=em-andamento item="<item>" etapa=3 rodada=2 \
  worktrees="../Olimpic-wt/<feature>" agentes="critico" proximo="<próximo passo exato, executável por outra sessão>"
```

`proximo` tem de bastar para uma sessão nova continuar sem contexto (ex.: "rodar critico rodada 2 em
../Olimpic-wt/x com out/critic/x-1.json"). Estados: `em-andamento`, `bloqueado` (espera o usuário; a retomada não
age), `ocioso` (a retomada se remove).

## Regras que valem o tempo todo

### Paralelismo e recursos
- Paralelo **só** em worktrees/branches separados, com **arquivos disjuntos** definidos no plano. Merge **sequencial**,
  na ordem do plano.
- **Nunca passar de 90% de CPU ou RAM** (do Windows). Antes de lançar agente ou build pesado: `scripts/resources.sh --wait`.
- Esta máquina tem **4 núcleos e 15,8 GB**: no máximo **2 agentes pesados** (que compilam/testam) ao mesmo tempo;
  jobs de compilação = `scripts/resources.sh --jobs` (3).
- Processo longo iniciado pela sessão (servidor, watch, navegador headless): `scripts/resources.sh --track <PID> "<desc>"`.

### Limite de uso
- Trabalho de mais de uma etapa começa com `scripts/resume-after-limit.sh --register` (tarefa do Agendador do Windows,
  de hora em hora, que roda o Git Bash sem janela com `conhost.exe --headless`).
- A cada hora a tarefa: `ocioso`/sem estado → remove-se; `bloqueado` → nada; estado mexido há < 60 min → sessão viva;
  senão testa o Claude (`claude -p ... --model haiku --no-session-persistence`) e, se voltou, retoma com
  `claude --resume <sessao> -p "<leia estado.md e CLAUDE.md e continue>" --permission-mode auto`.
- Ao terminar tudo: `scripts/estado.sh idle` (ou `--unregister`).

### Modo silencioso
- O orquestrador **não narra**. Fala só ao **concluir**: resumo curto (o que mudou, onde, resultado dos testes e nota
  do crítico) — ou o que faltou e **por quê**. Exceção: pergunta quando a decisão é genuinamente do usuário.

### Não repetir (reuso)
- Antes de escrever, procurar o módulo que já faz aquilo. Padrão pela **segunda vez** → extrair para um lugar único.
  Mudar uma regra/cor/componente deve exigir mexer em **um** lugar. O crítico cobra (`engines`).

### Commits e git
- Commits de feature só no branch `feat/<feature>`; merge só pelo orquestrador (`scripts/wt.sh merge`); nunca `--no-verify`;
  nunca `push` sem o usuário pedir.
- No `main` o orquestrador só commita o registro (`ROADMAP.md`, `FEITO.md`, `docs/planos/`).
- Worktrees: remover **só** com `scripts/wt.sh remove` (`git worktree remove`). Nunca `rm -rf` dentro de worktree:
  links simbólicos (ex.: `node_modules` linkado) levam a apagar o alvo.
- Fim de linha LF (`.gitattributes`). Scripts com `bash scripts/x.sh` funcionam mesmo se o bit de execução se perder no NTFS.
