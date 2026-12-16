# Fluxo orquestrador + agentes — o que foi implementado neste projeto

Réplica do `fluxo 1.md` para o projeto **Olimpic** neste ambiente (Windows 10 nativo, Git Bash), com melhorias. Este documento registra
**tudo** o que foi criado e configurado, como usar, o que foi testado e o que ainda falta.

Data: 2026-12-05. Commit de configuração: `a4ab69f` (mais o commit que adiciona este documento).

---

## 1. Ambiente encontrado

| Item | Valor |
|---|---|
| Sistema | Windows 10 (10.0.19045) **nativo**, Git Bash (MSYS 3.4, bash 5.2); o WSL é **proibido** (trava a máquina) |
| Pasta do projeto | `C:\Olimpic` (no Git Bash, `/c/Olimpic`) |
| Máquina | 4 núcleos, 15,8 GB de RAM |
| Ferramentas | git, Claude Code, Rust (rustup, alvo `x86_64-pc-windows-msvc`), Visual Studio Build Tools com o Windows SDK; **sem jq nem shellcheck de fábrica** (o `instalar-ferramentas.sh` instala, com SHA-256, junto com trunk e wasm-bindgen) |
| Estado anterior | Pasta **sem git**, só com `metodologia.md` e `fluxo 1.md`; git sem `user.name`/`user.email` |

Consequência principal: o `fluxo 1.md` original foi escrito para **PowerShell/Windows**. Aqui tudo roda em **bash no
Git Bash**, com uma biblioteca comum (`scripts/lib-fluxo.sh`) para caminhos, PATH e chamadas a `.exe` nativos; a
retomada usa o Agendador do Windows para rodar o Git Bash sem janela (ver §5.3).

---

## 2. O que foi configurado no git

| Ação | Comando / efeito |
|---|---|
| Repositório criado | `git init -b main` |
| Identidade **só deste repositório** | `user.name = Diego Gradini`, `user.email = <seu e-mail>` (sem isso os commits falham; o global continua vazio) |
| `core.fileMode = false` | No NTFS o git não enxerga o bit de execução; sem isso veria mudança de permissão em tudo |
| `core.autocrlf = false` + `.gitattributes` | Força **LF** em `.sh`, `.md` e `.json`. Um editor do Windows salvando CRLF quebraria os scripts (`\r: command not found`) |
| Bit de execução no índice | `git update-index --chmod=+x scripts/*.sh`. Mesmo assim, o fluxo chama sempre `bash scripts/x.sh`, que funciona sem o bit |
| `.gitignore` | `out/`, `.claude/state/`, `.claude/settings.local.json`, pastas de build comuns (Node, Python, Rust) e lixo do Windows (`*:Zone.Identifier`, `Thumbs.db`) |
| Commit inicial | `a4ab69f chore: configura fluxo orquestrador + agentes` (inclui `metodologia.md` e `fluxo 1.md`) |

Nenhum remoto foi configurado e nada foi enviado para fora da máquina.

---

## 3. Árvore de arquivos criada

```
C:\Olimpic
├── CLAUDE.md                     regras do projeto + fluxo (etapas 0–7) + regras permanentes
├── ROADMAP.md                    só o que falta (tabela "Ordem") + "Ressalvas pendentes"  — VAZIO, preencher
├── FEITO.md                      concluídos (data, item, commit, nota, rodadas, ressalvas)
├── .gitignore / .gitattributes
├── .claude/
│   ├── settings.json             hook SessionStart → mostra o estado se houver trabalho em andamento
│   ├── agents/
│   │   ├── planejador.md         opus, high — escreve docs/planos/<feature>.md
│   │   ├── executor.md           sonnet, high — implementa no worktree, testa, commita
│   │   └── critico.md            opus, high, só leitura — devolve veredito JSON
│   └── state/                    (fora do git)
│       ├── estado.md             batimento/handoff
│       ├── resume.log            log da retomada automática
│       ├── resume.lock.d/        trava (mkdir atômico, com pid e hora) da retomada
│       └── pids.tsv              processos registrados pela sessão
├── docs/
│   ├── critic.md                 rubricas: codigo, ui, ferramenta, conteudo, dados
│   ├── planos/                   um plano por feature (.gitkeep)
│   └── fluxo-implementado.md     este documento
├── scripts/
│   ├── lib-fluxo.sh              funções comuns: caminhos C:/, PATH, fluxo_win, python real, JSON
│   ├── lib-teste.sh              mini-harness dos testes de shell (caso/resumo)
│   ├── test-*.sh                 testes de shell de cada script (o portão roda todos)
│   ├── check.sh                  portão (format, lint, testes, build) com detecção de stack
│   ├── wt.sh                     worktrees: new, gate, merge, remove, list
│   ├── critic-verdict.sh         valida/grava/resume vereditos; recalcula "pass"
│   ├── estado.sh                 lê/grava o batimento de forma atômica
│   ├── resources.sh              CPU/RAM, --wait, --jobs, --track, --leftovers, --kill-session
│   └── resume-after-limit.sh     retomada de hora em hora após o limite de uso
└── out/critic/                   vereditos JSON (fora do git)
```

Worktrees das features ficam em `C:\Olimpic-wt\<feature>` (pasta irmã, criada e removida pelo `wt.sh`).

---

## 4. Os agentes

| Agente | Modelo / esforço | Ferramentas | Faz | Nunca faz |
|---|---|---|---|---|
| `planejador` | `opus` / `high` | Read, Grep, Glob, Bash, Write, Edit | Lê `CLAUDE.md`, `ROADMAP.md`, `FEITO.md` e o código; escreve `docs/planos/<feature>.md` com objetivo, **fora do escopo**, peças reaproveitadas, passos com o teste de cada passo, paralelismo (arquivos disjuntos), ordem de merge, **aceite verificável**, riscos e **ressalvas pendentes afetadas**. Sinaliza `DECISÃO DO USUÁRIO:` | Editar qualquer arquivo fora de `docs/planos/`; Bash que altere o repositório |
| `executor` | `sonnet` / `high` | todas | Implementa **só** no worktree/branch indicado, com testes; `scripts/check.sh --quick`; commit `feat(<feature>): …`. **Modo correção**: corrige só os defeitos do veredito, commit `fix(<feature>): corrige D1… (crítico rodada n)`; pode **contestar** um defeito com evidência | Merge, rebase, push, `worktree remove`, `--no-verify`; tocar `estado.md`, `ROADMAP.md`, `FEITO.md` ou arquivos de outro executor |
| `critico` | `opus` / `high` | Read, Grep, Glob, Bash | Lê `docs/critic.md`, revisa `git diff main...HEAD` e os arquivos inteiros, roda o portão rápido e o aceite, sonda bordas; devolve **só o JSON** do veredito (nota 0–100, critérios, defeitos com correção, `verifiedFixed`/`stillOpen`) | Criar/editar/apagar arquivos (inclusive por Bash); receber a autoavaliação do executor |

O crítico tem uma lista de comandos proibidos explícita (`>`, `tee`, `sed -i`, `git commit`, `git checkout`, instalações),
porque o Bash daria a ele um jeito de escrever.

---

## 5. Os scripts, em detalhe

Todos têm ajuda: rode sem argumentos (ou com argumento inválido) para ver o uso.

### 5.1 `scripts/check.sh` — o portão

```bash
bash scripts/check.sh            # completo
bash scripts/check.sh --quick    # sem o build final
bash scripts/check.sh --list     # só mostra as etapas
```

- **Sempre** valida o próprio fluxo: `bash -n` e `shellcheck -S warning` em `scripts/*.sh`, o cabeçalho
  (`name`, `description`, `model`) de cada agente, e se `.claude/settings.json` é JSON válido (jq, ou o python se não houver jq). O `check.local.sh` reprova script que chame o WSL e roda todos os `scripts/test-*.sh`.
- **Detecta a stack** pela raiz do repositório:
  - **Node** (`package.json`): instala dependências se faltar `node_modules` (npm, pnpm ou yarn conforme o lockfile) e
    roda os scripts `format:check`, `lint`, `typecheck` e `test` que existirem; `build` só no completo.
  - **Python** (`pyproject.toml`, `requirements.txt` ou `setup.py`): `ruff format --check`, `ruff check`, `mypy`
    (se configurado), `pytest -W error`; `python -m build` no completo. Usa `.venv` se existir (e o `python.exe` real, nunca o stub da Microsoft Store).
  - **Rust** (`Cargo.toml`): `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `build --release` — com `-j` = jobs recomendados.
  - **Go** (`go.mod`): `gofmt -l`, `go vet`, `go test`, `go build`.
- **Etapas próprias do projeto**: crie `scripts/check.local.sh` com uma função `check_local` que recebe `1` no modo
  rápido e `0` no completo. Exemplo:

  ```bash
  # scripts/check.local.sh
  check_local() {
    local quick="$1"
    markdownlint '**/*.md' || return 1
    (( quick )) || ./gerar-pdf.sh || return 1
  }
  ```

- Saída: resumo com ✔/–/✘ por etapa e `RESULTADO: PASSOU|FALHOU` (código de saída 0/1). Sem stack detectada, avisa
  que só validou o fluxo.

### 5.2 `scripts/wt.sh` — worktrees

| Comando | Faz |
|---|---|
| `wt.sh new <feature>` | `git worktree add ../Olimpic-wt/<feature> -b feat/<feature> main`. Recusa nomes fora de kebab-case e pastas existentes |
| `wt.sh path <feature>` | Imprime o caminho |
| `wt.sh gate <feature>` | `resources.sh --wait` e depois o portão **completo** dentro do worktree (etapa 4) |
| `wt.sh merge <feature>` | Exige estar no `main` e sem alterações; `git merge --no-ff feat/<feature>`; portão **rápido** no `main`. Se falhar, imprime o comando para desfazer **só esse merge** (`git reset --merge ORIG_HEAD`) e para — não desfaz sozinho |
| `wt.sh remove <feature>` | Só se `feat/<feature>` já estiver no `main`: `git worktree remove` + `prune` + `branch -d` (apagamento seguro) |
| `wt.sh list` | Worktrees e branches `feat/*` |

Funciona chamado da pasta principal ou de dentro de um worktree (descobre a raiz pelo `git-common-dir`).
Nunca usa `rm -rf` no worktree (o cuidado com junções do Windows descrito no original); o único apagamento extra é o target do worktree, dentro da base `%LOCALAPPDATA%\olimpic-target`.

### 5.3 `scripts/resume-after-limit.sh` — retomada após o limite de uso

```bash
bash scripts/resume-after-limit.sh --register     # etapa 0 de qualquer trabalho com mais de uma etapa
bash scripts/resume-after-limit.sh --status       # agendamento, estado e fim do log
bash scripts/resume-after-limit.sh --unregister
bash scripts/resume-after-limit.sh --run --dry    # simula a decisão, sem chamar o Claude
```

**Agendamento.** `--register` cria (`/Create /F /SC HOURLY`) e ativa (`/Change /ENABLE`) a tarefa
**`ClaudeResume-Olimpic`** no Agendador do Windows, de hora em hora:

```
conhost.exe --headless "C:\Program Files\Git\bin\bash.exe" "C:/Olimpic/scripts/resume-after-limit.sh" --run
```

- `--register --dry` só imprime o comando do `schtasks`, sem registrar. Os testes usam um `schtasks` falso
  (`OLIMPIC_SCHTASKS`); a tarefa real só é registrada pelo orquestrador.
- **Em bash e não em `.ps1`:** uma só implementação, que reaproveita o `estado.sh` e o harness de testes; o `.ps1`
  esbarra na ExecutionPolicy de máquina corporativa.
- `conhost --headless`: a tarefa roda **sem abrir janela** a cada hora. Não há cron nem fallback.
- Chamadas a `schtasks.exe`/`claude` passam por `fluxo_win` (`MSYS_NO_PATHCONV=1`), senão o Git Bash converte `/Create`
  em um caminho.

**O que `--run` faz, em ordem:**

1. Pega uma trava (`mkdir` de `.claude/state/resume.lock.d`, que grava o pid e a hora). Se o pid gravado está vivo e a trava tem menos de 540 min, sai ("outra execução em curso"); trava órfã é apagada e tomada. Nunca há duas retomadas ao mesmo tempo.
2. `status: ocioso` ou sem `estado.md` → **remove o próprio agendamento** e sai.
3. `status: bloqueado` → não faz nada (espera você).
4. `estado.md` modificado há menos de 60 min → sessão viva, sai.
5. Testa o Claude: `claude -p "Responda apenas: OK" --model haiku --no-session-persistence` (timeout 180 s). Se a
   resposta não for exatamente `OK`, registra "ainda indisponível" no log e sai.
6. Se voltou: marca `agentes=retomada automática em curso` e roda
   `claude --resume <sessao> -p "<prompt de retomada>" --permission-mode auto` (com `--continue` se não houver
   `sessao` no estado), com timeout de 8 h (`RUN_TIMEOUT` muda isso). Tudo vai para `.claude/state/resume.log`.

O prompt de retomada manda ler `CLAUDE.md` e `estado.md`, continuar do `proximo`, rodar `resources.sh --wait` antes de
agentes e builds, atualizar o estado a cada etapa e terminar com `ocioso` (ou `bloqueado` com o motivo).

### 5.4 `scripts/estado.sh` — o batimento

```bash
scripts/estado.sh set status=em-andamento item="Login" etapa=3 rodada=2 \
  worktrees="../Olimpic-wt/login" agentes="critico" proximo="rodar critico rodada 2 com out/critic/login-1.json"
scripts/estado.sh show | get <chave> | idle | init | hook
```

- Chaves válidas: `status`, `item`, `etapa`, `rodada`, `worktrees`, `agentes`, `sessao`, `proximo`, `atualizado`. Chave
  desconhecida é erro (código 2), para não gravar lixo.
- `atualizado` é carimbado sozinho. `sessao` é preenchida sozinha com `CLAUDE_CODE_SESSION_ID`, a variável que o Claude
  Code exporta para o shell.
- Escrita **atômica** (arquivo temporário + `mv`): a tarefa de retomada nunca lê o arquivo pela metade.
- `hook`: usado pelo `SessionStart`; imprime o estado só se `status` não for `ocioso`.

Exemplo de `estado.md`:

```
# Estado do orquestrador

status: em-andamento
item: Login
etapa: 3
rodada: 2
worktrees: ../Olimpic-wt/login
agentes: critico
sessao: 4b70ff8b-7c8f-4df6-abec-42e8a9a751f8
proximo: rodar critico rodada 2 com out/critic/login-1.json
atualizado: 2026-12-05T07:46:56-0300
```

### 5.5 `scripts/critic-verdict.sh` — vereditos

```bash
scripts/critic-verdict.sh save <feature> <n> [arquivo|-]   # stdin por padrão
scripts/critic-verdict.sh summary out/critic/<feature>-<n>.json
scripts/critic-verdict.sh validate <arquivo>
scripts/critic-verdict.sh last <feature>
```

- Exige o `jq` (sem ele, falha com "jq ausente" em vez de validar nada) e o chama com `-b`, para não gravar CRLF.
- Aceita o JSON puro ou embrulhado em bloco de código.
- **Valida**: `name`, `iteration`, `threshold`, `score` de 0 a 100, pesos somando **100**, soma das notas dos
  critérios **= score**, nota de cada critério entre 0 e o peso, severidade em `blocker|major|minor|nit`, todo defeito
  com `id` e `fix`, presença de `verifiedFixed`/`stillOpen`.
- **Recalcula `pass`** = `score >= threshold` **e** nenhum blocker. Se o crítico declarou outra coisa, avisa e corrige.
- Grava formatado em `out/critic/<feature>-<n>.json` e imprime o resumo (nota, critérios, defeitos, abertos/corrigidos).

### 5.6 `scripts/resources.sh` — CPU, RAM e processos

| Comando | Faz |
|---|---|
| `resources.sh` | `CPU: x%  RAM: y%  núcleos: 4  jobs recomendados: 3  limite: 90%` |
| `--wait [LIM] [MAX_S]` | Espera CPU **e** RAM abaixo de LIM% (padrão 90), checando a cada ~15 s, por até MAX_S s (padrão 900). Código 1 se estourar o tempo |
| `--jobs` | 75% dos núcleos (aqui, 3) — use em `-j` |
| `--track PID "desc"` | Registra um processo iniciado pela sessão em `.claude/state/pids.tsv` (um PID do shell, como `$!`, vira o PID do Windows) |
| `--leftovers` | Lista servidores, navegadores headless e builds esquecidos com **ORIGEM**: `sessao` (PID registrado ou descendente de um, ou linha de comando — do processo ou de um ancestral — com a raiz do projeto, `<raiz>-wt/` ou a base dos targets) ou `outra` (avisa para perguntar antes de encerrar). Falha com código 1 se não conseguir listar os processos |
| `--kill-session` | `taskkill /PID <pid> /T` **só** nos de origem `sessao` e, 2 s depois, `/F` nos que sobraram; os de outra origem não são tocados. Se o `taskkill` não encerra um processo da sessão, sai com código 1 e mantém o `pids.tsv` |

A medição é do **Windows inteiro**: a RAM vem do `/proc/meminfo` do MSYS (que só tem `MemFree`) e os processos de uma
consulta `Get-CimInstance Win32_Process` via PowerShell. Cargo/rust-analyzer lançado pelo `Code.exe` ou `devenv.exe` é
sempre `outra`.

### 5.7 `.claude/settings.json` — hook

```json
{ "hooks": { "SessionStart": [ { "hooks": [
  { "type": "command", "command": "bash \"$CLAUDE_PROJECT_DIR\"/scripts/estado.sh hook", "timeout": 10 } ] } ] } }
```

Toda sessão nova do Claude neste projeto (interativa, retomada ou `claude -p`) já começa sabendo se há trabalho em
andamento, qual item e qual o próximo passo.

---

## 6. Fluxo de uso no dia a dia

1. **Preencha o `ROADMAP.md`** (hoje está vazio): uma linha por item, em ordem de prioridade.
2. Abra o Claude Code na pasta (`cd /c/Olimpic && claude`, no Git Bash) e peça:
   > siga o fluxo do CLAUDE.md e faça o próximo item do ROADMAP
3. O orquestrador, em silêncio, faz:

| # | Etapa | Comandos que ele usa |
|---|---|---|
| 0 | Preparar | `estado.sh set status=em-andamento …` · `resume-after-limit.sh --register` · `resources.sh --wait` |
| 1 | Planejar | agente `planejador` → `docs/planos/<feature>.md`; confere o plano |
| 2 | Executar | `wt.sh new <feature>` · agente `executor` no worktree |
| 3 | Criticar | agente `critico` → `critic-verdict.sh save <feature> <n>`; até 3 rodadas com o executor corrigindo só os defeitos |
| 4 | Portão | `wt.sh gate <feature>` |
| 5 | Merge | `wt.sh merge <feature>` · `wt.sh remove <feature>` |
| 6 | Registrar | tira do `ROADMAP.md`, põe no `FEITO.md`, commit `docs: registra <feature> no FEITO` |
| 7 | Limpar | `resources.sh --leftovers` / `--kill-session` · `estado.sh idle` |

4. Ele só volta a falar ao concluir (resumo: o que mudou, onde, testes e nota), ou para perguntar uma decisão que é sua.
5. Se o limite de uso acabar no meio, **não faça nada**: a tarefa do Windows retoma sozinha quando o limite voltar.
   Para acompanhar: `bash scripts/resume-after-limit.sh --status`.

---

## 7. Melhorias em relação ao `fluxo 1.md`

| # | Melhoria | Por quê |
|---|---|---|
| 1 | Scripts em **bash** (`.sh`, Git Bash do Windows) em vez de PowerShell | Uma só implementação testável; o original previa essa troca mas não a fazia |
| 2 | Retomada pelo **Agendador do Windows chamando o Git Bash** (`conhost --headless bash.exe …`) | A tarefa roda de hora em hora sem abrir janela |
| 3 | **Ping com `--no-session-persistence`** | **Defeito do original:** o ping `claude -p "Responda apenas: OK"` virava a conversa mais recente da pasta, e o `--continue` seguinte retomaria o ping em vez do trabalho |
| 4 | Retomada por **`--resume <id da sessão>`**, gravado sozinho no estado | `--continue` pega a conversa mais recente, que pode ser outra (outra janela, um teste) |
| 5 | **Trava por `mkdir`** e **timeouts** (ping 180 s, execução 8 h) | Evita duas retomadas simultâneas e processos presos para sempre |
| 6 | Novo estado **`bloqueado`** | Quando o trabalho depende de você, a retomada não fica gastando limite tentando continuar |
| 7 | `estado.sh`: escrita atômica, chaves validadas, carimbo de hora e sessão | O original pedia para "reescrever o arquivo" à mão, o que é sujeito a formato inconsistente e leitura pela metade |
| 8 | **Hook `SessionStart`** | Qualquer sessão nova vê o trabalho em andamento sem depender de alguém lembrar de mandar ler o `estado.md` |
| 9 | Crítico **realmente só leitura** + `critic-verdict.sh save` | **Contradição no original:** o crítico "nunca edita arquivos" mas deveria gravar `out/critic/*.json`. Agora ele devolve o JSON e o orquestrador grava |
| 10 | `pass` **recalculado** e veredito **validado** (pesos = 100, soma = score) | Não confia na aritmética do modelo; um blocker nunca passa por engano |
| 11 | **Blocker na 3ª rodada não é mergeado** (`status=bloqueado` e pergunta) | "Aprovar com ressalvas" um defeito que quebra o sistema contraria o próprio critério de blocker |
| 12 | Canal formal de **contestação**: o executor contesta no relatório e o orquestrador repassa ao crítico | O original dizia que o executor podia contestar, mas não por onde, já que o crítico não recebe o relatório do executor |
| 13 | `wt.sh`: kebab-case validado, merge exige `main` limpo, remoção só de branch já mergeado, nunca `rm -rf` | Tira do orquestrador a digitação de comandos git arriscados e repetitivos |
| 14 | `check.sh` com **detecção de stack**, **autovalidação do fluxo** (shellcheck, cabeçalhos, JSON) e `check.local.sh` | O mesmo script serve a qualquer projeto sem edição; o portão também protege os próprios scripts |
| 15 | `resources.sh`: registro de PIDs, origem pela pasta de trabalho, `--kill-session` | "Encerrar só o que a sessão iniciou" passa a ser verificável, não um palpite |
| 16 | Limites calibrados para **esta máquina**: 2 agentes pesados, 3 jobs | O original (3 agentes, 6 jobs) era para 8 núcleos; aqui são 4 núcleos e 15,8 GB |
| 17 | Rubricas novas **`conteudo`** e **`dados`** | O projeto hoje é de conteúdo (`metodologia.md`); a rubrica de código não serviria |
| 18 | Plano com **"Fora do escopo"** e **"Ressalvas pendentes afetadas"** | Evita o executor inventar escopo e faz as ressalvas antigas serem lembradas |
| 19 | `.gitattributes` (LF), `core.fileMode=false`, bit +x no índice | Problemas clássicos de scripts bash editados no Windows (CRLF, permissões) |

---

## 8. Testes realizados

Testes manuais da configuração original (2026-12-05, ambiente anterior). Hoje cada script tem um `scripts/test-*.sh`, que o
portão roda (ver §11).

| Teste | Resultado |
|---|---|
| `check.sh` completo e `--list` | PASSOU. O shellcheck pegou um aviso real (SC2155) no script de retomada, que foi corrigido |
| `estado.sh`: `set`, `get`, chave inválida, `hook` com e sem trabalho, `idle` | OK. `sessao` preenchida sozinha; chave inválida retorna o código 2; hook vazio quando ocioso |
| `resources.sh`: leitura, `--jobs`, `--wait` | `CPU 1% RAM 9%`, jobs = 3, `--wait` liberou na hora |
| `resources.sh --leftovers` / `--kill-session` com um `python -m http.server` de teste | Detectado como `sessao`, encerrado, lista vazia depois |
| `critic-verdict.sh` com veredito embrulhado em bloco de código, nota 92 e blocker | Gravado; `pass` recalculado de `true` para **`false`** |
| `critic-verdict.sh` com pesos somando 60, soma ≠ score e severidade inválida | Rejeitado com as 3 mensagens, código 1 |
| `wt.sh` numa cópia descartável do repositório: `new` → commit → `remove` antes do merge → `gate` → `merge` → `remove` → nome inválido | Tudo como esperado; `remove` antes do merge foi recusado; histórico com merge `--no-ff` |
| `resume-after-limit.sh --run --dry` nos 4 estados (ocioso, vivo, parado há 2 h, bloqueado) | Remove / sessão viva / retomaria / nada a fazer |
| Ping real `claude -p … --model haiku --no-session-persistence` | Resposta `OK` exata (casa com a verificação) |
| `--register` → `--status` → `--unregister` | Tarefa criada com o comando esperado e removida |
| **Ponta a ponta**: tarefa registrada, estado ocioso, `schtasks /Run` | A tarefa rodou sem janela, leu o estado e **removeu a si mesma** (confirmado no log) |
| Hook `SessionStart` numa sessão `claude -p` nova | A sessão respondeu "SIM. Item: `item-de-teste-hook`" |

Estado final deixado: `status: ocioso`, **nenhuma** tarefa agendada (o fluxo registra na etapa 0), nenhum processo
de teste rodando, nenhum veredito de teste em `out/critic/`.

---

## 9. Limitações e pontos de atenção

- **`ROADMAP.md` vazio e stack não definida.** O portão hoje só valida o fluxo. Ao definir a stack, atualize a seção
  "Projeto" do `CLAUDE.md` (comandos e regras de arquitetura).
- **Retomada com `--permission-mode auto`:** sem ninguém olhando, o classificador do modo automático pode negar ações.
  Durante esta configuração ele negou um comando de teste que iniciava e encerrava processos em segundo plano. Uma
  retomada que bate nisso para e registra no log; confira `resume.log` e, se for o caso, libere a regra em
  `.claude/settings.json` (`permissions.allow`).
- **Sessão interativa aberta durante a retomada:** se o terminal antigo ainda estiver aberto, as duas sessões continuam
  a mesma conversa. Ao bater o limite, feche o terminal ou deixe-o sem mexer até a retomada terminar.
- **Windows ligado e você logado:** a tarefa foi criada no modo padrão ("somente quando o usuário estiver conectado").
  Com o PC desligado ou bloqueado sem sessão, ela não roda até você voltar.
- **Desempenho:** o target do cargo fica fora do repositório (`%LOCALAPPDATA%\olimpic-target\<worktree>`). O antivírus
  (Defender) pode deixar o build lento nessa pasta; excluí-la é opcional e fica a critério de quem usa. Se o mesmo
  projeto mudar de pasta, rode `--unregister` antes e `--register` depois.
- **Origem dos processos:** um `cargo.exe` sem caminho do projeto na linha de comando e sem ancestral conhecido aparece
  como `outra`, de propósito (conservador: o orquestrador pergunta antes de encerrar). Agentes registram servidores
  com `--track`.
- **`effort` no cabeçalho dos agentes** segue o formato do `fluxo 1.md`; se uma versão futura do Claude Code ignorar
  esse campo, o agente roda com o esforço padrão.
- **Medição de recursos** é do Windows inteiro: programas pesados (navegador, IDE) entram na conta e podem atrasar o `--wait`.

---

## 10. Como levar para outro projeto

1. Copie: `.claude/agents/`, `.claude/settings.json`, `scripts/`, `docs/critic.md`, `.gitattributes`, `.gitignore`, e as
   seções "Fluxo de trabalho" e "Regras que valem o tempo todo" do `CLAUDE.md`.
2. No `CLAUDE.md` novo, troque `Olimpic` pelo nome do projeto (aparece nos caminhos `../Olimpic-wt`) e escreva a seção
   "Projeto" com stack, comandos e regras.
3. Se a stack não for Node, Python, Rust ou Go, crie `scripts/check.local.sh` com `check_local`.
4. Ajuste "agentes pesados" e jobs se a máquina for outra (`scripts/resources.sh` mostra núcleos e jobs).
5. Crie `ROADMAP.md` e `FEITO.md` vazios, `mkdir -p docs/planos out/critic .claude/state`, `git init -b main`,
   `git config core.fileMode false`, e faça o commit inicial.
6. Rode `bash scripts/check.sh` (tem de passar) e peça: *"siga o fluxo do CLAUDE.md e faça o próximo item do ROADMAP"*.

O nome da tarefa agendada vem do nome da pasta (`ClaudeResume-<pasta>`), então dois projetos não se atrapalham.

---

## 11. Migração WSL → Windows nativo (2026-12-14)

O WSL passou a ser proibido (travava a máquina). Todo o fluxo foi migrado para o Git Bash do Windows. O que foi medido e
decidido, em resumo:

1. `/proc/meminfo` do MSYS não tem `MemAvailable`, só `MemFree` (que bate com o `FreePhysicalMemory` do Windows): o
   `resources.sh` mostrava `RAM: 100%` e o `--wait` nunca liberava. `/proc/stat` tem só 4 campos.
2. `ps -o` não existe no MSYS: o `--leftovers` falhava e respondia "Nenhum processo esquecido" (falha silenciosa). Agora a
   tabela de processos vem do PowerShell (`Win32_Process`); falha da consulta vira código 1.
3. Sem `jq`, o `critic-verdict.sh validate` imprimia `OK` para `{}` (o erro do jq era engolido). Agora exige o `jq`.
4. O `cargo` não estava no PATH do Git Bash e não havia `~/.cargo/env`: `fluxo_garantir_path` (única função, usada por
   check, app, instalar-ferramentas e testes).
5. O VS Build Tools precisa da carga C++ com o Windows SDK (sem ele nada linka, e o `link.exe` do MSYS é pego por engano).
   O `instalar-ferramentas.sh --conferir` detecta MSVC e SDK.
6. O `python3` do PATH era o stub da Microsoft Store: `fluxo_python` usa `py -3` e recusa `WindowsApps`.
7. O cargo 1.100 usa o layout novo de `build/<crate>/<hash>/fingerprint`; a semeadura do target apaga
   `*/build/olimpic-*`, `*/.fingerprint/olimpic-*` e `*/incremental` (aposenta a sincronização de mtime da ressalva F1,
   que existia por causa do relógio do WSL).
8. O `index.html` usa `data-wasm-opt="0"`: só o `wasm-bindgen` (versão do `Cargo.lock`, 0.2.130) é necessário, instalado
   com SHA-256; o trunk roda com `--offline`.
9. Downloads com `curl.exe --ssl-no-revoke` (rede corporativa). O shellcheck não publica checksum: o hash foi fixado no
   primeiro download.
10. `git worktree list` e `rev-parse --git-common-dir` devolvem `C:/...`, enquanto o `pwd` dá `/c/...`: comparar caminhos
    exige normalização (`fluxo_caminho_chave`, que também expande nomes curtos como `DIEGOR~1`).
11. O Git Bash converte argumentos que começam com `/` antes de chamar um `.exe` (`schtasks /Create` virava um caminho):
    `fluxo_win` (`MSYS_NO_PATHCONV=1`) para `schtasks`, `taskkill` e `claude`.
12. O Chrome do usuário fica aberto com o perfil padrão: o smoke usa um `--user-data-dir` próprio, e o log do console
    chega ao stderr com `--enable-logging=stderr`.
