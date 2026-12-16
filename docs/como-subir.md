# Como subir o Olimpic

O Olimpic é um app web (Rust compilado para WebAssembly). Ele roda inteiro no navegador: não há banco de dados nem
servidor de API para configurar.

## Resumo (máquina já preparada)

1. Abra o **Git Bash** na pasta `C:\Olimpic`.
2. Rode:

   ```bash
   bash scripts/app.sh serve
   ```

3. Espere aparecer `server listening at` e abra <http://localhost:8080>.
4. Para parar, aperte `Ctrl+C` nessa janela. Fechar a janela também derruba o app.

> **Use sempre o Git Bash, nunca o PowerShell ou o Prompt de Comando.** Neles, o comando `bash` pode abrir o WSL, que é
> proibido neste projeto porque trava a máquina.

## Primeira vez nesta máquina

Você precisa de Windows 10 ou 11 e de internet para os downloads.

1. **Git para Windows** (traz o Git Bash): <https://git-scm.com/download/win>
2. **Visual Studio Build Tools**: <https://visualstudio.microsoft.com/visual-cpp-build-tools/>
   - No instalador, marque **"Desenvolvimento para desktop com C++"**, com o Windows SDK incluído. Sem isso, nada compila.
3. **Rust**, pelo rustup: <https://rustup.rs>
   - Aceite as opções padrão. Depois feche e abra o Git Bash de novo.
4. **Ferramentas do projeto** (trunk, wasm-bindgen, jq, shellcheck e o target WebAssembly). No Git Bash, em `C:\Olimpic`:

   ```bash
   bash scripts/instalar-ferramentas.sh
   ```

5. Confira se está tudo certo:

   ```bash
   bash scripts/instalar-ferramentas.sh --conferir
   ```

   Todas as linhas devem começar com `ok`. Se faltar algo, a linha diz o quê.

Agora siga o [Resumo](#resumo-máquina-já-preparada). A primeira subida demora mais, porque compila todas as dependências;
as próximas aproveitam o que já foi compilado.

## Outras formas de rodar

| Para quê | Comando (no Git Bash, em `C:\Olimpic`) |
|---|---|
| Usar outra porta | `bash scripts/app.sh serve -- --port 8081` e abrir <http://localhost:8081> |
| Só gerar os arquivos do site | `bash scripts/app.sh build` (saída em `crates/olimpic-app/dist/`) |
| Abrir em janela do Windows, sem navegador | `source scripts/cargo-env.sh && cargo run -p olimpic-app --release` |

Enquanto o `serve` está no ar, ele recompila sozinho quando um arquivo do código muda.

O endereço só abre neste computador. Para publicar, hospede o conteúdo de `crates/olimpic-app/dist/` em qualquer servidor
de arquivos estáticos, na raiz do domínio.

## Onde ficam os dados

Alunos e progresso ficam guardados **no navegador**, separados por endereço. Use sempre o mesmo navegador e
`http://localhost:8080`: em outra porta, em `127.0.0.1` ou numa janela anônima, o app abre como se fosse a primeira vez.
Limpar os dados do site apaga o progresso.

## Problemas comuns

| O que aparece | O que fazer |
|---|---|
| `trunk ausente` | Rode `bash scripts/instalar-ferramentas.sh` |
| `trunk falhou` | Veja o erro acima da mensagem e rode `bash scripts/instalar-ferramentas.sh --conferir` |
| `rustup ausente` ou `cargo: command not found` | Instale o Rust e reabra o Git Bash |
| `link.exe` não encontrado ou erro com `kernel32.lib` | Falta a carga de C++ ou o Windows SDK no Build Tools |
| Porta 8080 em uso | O app já pode estar no ar: abra o endereço. Senão, use outra porta (tabela acima) |
| A página não abre | Confira se a janela do Git Bash continua aberta e se já apareceu `server listening at` |
| Mudou o código e a tela continua antiga | Recarregue com `Ctrl+F5` |
| O servidor cai sozinho ou o computador fica lento | Pouca memória: feche abas e programas e suba de novo |

## Conferir se está tudo funcionando

```bash
bash scripts/check.sh --quick   # formato, lint e testes (alguns minutos)
bash scripts/smoke-web.sh       # abre o app já compilado num navegador invisível e confere se ele carrega
```

Rode `bash scripts/app.sh build` antes do `smoke-web.sh`. Ele também precisa de Python e do Chrome ou Edge instalados.
