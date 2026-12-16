# Plano: fala-fluida

**Item do roadmap:** 8a — Fala fluida (pedido do usuário na avaliação da aula piloto, 2026-12-06: "esperava que a fala
ficasse mais fluida"). A narração do professor deve soar contínua e natural. Para isso: escolher a melhor voz pt-BR
disponível no navegador (preferir as vozes "Natural"/neurais ou do Google; sem voz pt-BR, avisar); encadear as falas sem
cortes nem silêncios longos entre passos; fazer o motor avançar quando a fala termina (evento de fim de fala injetado no
core, sem relógio escondido), em vez de cortá-la por um tempo fixo; ajustar ritmo e entonação (pontuação, números e
símbolos lidos por extenso); revisar as falas da aula piloto para soarem como conversa, não como frases soltas.
**Tipo de entrega:** codigo   **Data:** 2026-12-06

## Diagnóstico (por que a fala soa picada hoje)

Causas encontradas no código, cada uma com o passo que a resolve:

| # | Causa | Onde | Passo |
|---|---|---|---|
| C1 | **Corte por tempo fixo.** O passo `fala` dura `max(2, palavras × 0,5)` s (`duracao`, em `motor/mod.rs`). Quando ele acaba, o passo seguinte pede `Falar`, e `voz.rs` chama `sintese.cancel()` antes de cada `speak`. Se a voz real é mais lenta que a estimativa (números como "1.500" ou "35 × 2 = 70" contam como poucas "palavras", mas são longos de falar), a frase é cortada no meio. | `motor/mod.rs` (`duracao`, `avancar`), `crates/olimpic-app/src/voz.rs` (`cancel` antes de `speak`) | 2, 3, 4 |
| C2 | **Silêncio por tempo fixo.** Quando a voz é mais rápida que 0,5 s/palavra (o normal das vozes pt-BR a 1× fica entre 0,35 e 0,4 s/palavra), sobra silêncio até o fim do passo. Os `escrever` que seguem uma fala (2,5 a 5,6 s na piloto) também ficam mudos, porque a fala acabou antes de o professor começar a escrever. | `motor/mod.rs` | 2 |
| C3 | **Voz padrão.** `voz.rs` só define `lang = "pt-BR"` e nunca escolhe a voz. O navegador usa a padrão do sistema (no Chrome/Edge do Windows, em geral a "Microsoft Maria", que soa robótica), e não a "Google português do Brasil" nem as "Microsoft … Online (Natural)". | `crates/olimpic-app/src/voz.rs` | 1, 4 |
| C4 | **Símbolos lidos mal.** Enunciados e explicações faladas têm `×`, `÷`, `−` (U+2212), `=`, `+`, parênteses, `R$ 3,00`, `2g + 4c`, `p − 2n` e "1.500". Dependendo da voz, isso vira silêncio ("94 70"), soletração ou unidade ("2g" lido como "dois gramas"). | textos da aula, sem tradução nenhuma | 1, 3 |
| C5 | **Frases longas numa só fala.** O Chrome interrompe sozinho uma `SpeechSynthesisUtterance` longa (por volta de 15 s, com vozes do Google). O enunciado de p2 tem uma frase de 128 caracteres, que a 0,5× passa disso. | `crates/olimpic-app/src/voz.rs` | 1, 4 |
| C6 | **Coleta de lixo do Chrome.** Uma utterance sem referência viva pode ser coletada antes do `onend`. Hoje não há `onend`; com o encadeamento passa a haver, e a referência precisa ficar viva. | `crates/olimpic-app/src/voz.rs` | 4 |
| C7 | **Retomar a pausa fica mudo.** `Pausada` pede `Calar`, mas `Retomada` não fala de novo. | `regencia.rs` (`traduzir`) | 3 |
| C8 | **Tom de lista.** Algumas falas da piloto são telegráficas ("Primeiro caminho, a tabela.", "Quarto caminho, a álgebra:") e falam com a turma no plural ("Guardem"), mas a sala tem um aluno. | `aulas/galinhas-e-coelhos.json` | 5 |

## Objetivo
Com a voz ligada, o professor fala cada frase inteira e passa para a seguinte assim que a anterior termina (ele também
fala enquanto escreve na lousa). Ele usa a melhor voz pt-BR do navegador e lê símbolos e números por extenso. Sem voz
pt-BR, a sala mostra um aviso. Com a voz desligada, o tempo da aula continua exatamente como hoje.

## Fora do escopo
- Reescrever a parte expositiva da piloto, mudar a ordem ou a quantidade de passos, perguntas, quadro ou minutos: isso
  é o item 8b. Aqui o JSON só muda no **texto de 9 falas** (passo 5).
- O quadro de rascunho do aluno (8c).
- Uma tela para o usuário escolher a voz, gênero ou tom; SSML; serviços de voz externos (TTS na nuvem); `pitch` diferente de 1.
- `speechSynthesis.pause()`/`resume()` (instáveis com vozes do Google no Chrome): a pausa cala e a retomada fala de novo a frase em curso.
- Voz no app nativo: lá `executar` continua sem fazer nada (sem `speechSynthesis`); com a voz "ligada" no nativo, cada
  fala espera até o limite (regra 15).
- Mudar as durações da regra 4 (voz desligada).
- A ressalva D9 (`caderno`).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `duracao(passo, aula)` / regra 4 | `crates/olimpic-core/src/motor/mod.rs` | O cálculo da fala vira `duracao_da_fala(texto)` (um lugar só), usado por `duracao` e pelo piso e limite da fala esperada |
| Laço de `Motor::avancar` (o tempo atravessa passos) | `motor/mod.rs` | Vira `fn correr(&mut self, sobra: f64, eventos: &mut Vec<EventoMotor>)`, chamado por `avancar` e, com `sobra = 0`, pelos comandos que precisam deixar o motor num estado estável |
| `Relogio` defensivo | `crates/olimpic-core/src/relogio.rs` | `fala_terminou(agora)` e `definir_espera_de_fala(_, agora)` chamam `avancar(agora)` antes, como todo comando (regra 6) |
| `pedido_do_passo`, `pedir`, `traduzir` | `crates/olimpic-core/src/motor/regencia.rs` | Passam a montar o `Falar` novo por um único `fn falar(&mut self, texto: &str)`; nenhum outro lugar monta `PedidoVoz::Falar` |
| `textos_da_legenda(aula)` | `crates/olimpic-core/src/motor/atendimento.rs` | `textos_falados(aula)` = `textos_da_legenda` + enunciados (a lista de tudo o que a voz pode dizer), para o teste da piloto |
| `Lcg` e `minima()` | `crates/olimpic-core/src/teste_aux.rs` | Testes do motor e da regência com a fixture mínima |
| `desenhar_aviso` + faixa `l.aviso` | `crates/olimpic-app/src/cena.rs`, `sala.rs` | O aviso "sem voz pt-BR" usa a mesma faixa e o mesmo ajuste de fonte do aviso de ocupação |
| `faixa_do_aviso` (fn local) | `crates/olimpic-app/tests/sentar_alunos.rs` | **Extrair** para `crates/olimpic-app/tests/comum/mod.rs` (passa a ter 2 usos) |
| `textos_da_legenda_da_aula_em_uso_cabem` | `crates/olimpic-app/src/cena.rs` (teste) | Prova que as falas reescritas ainda cabem na legenda em todas as telas, inclusive 320×360 |
| `web-sys` (features `SpeechSynthesis*`) e `eframe` | `Cargo.toml`, `crates/olimpic-app/Cargo.toml` | Ganham as features de voz e eventos; `wasm-bindgen` (0.2.130, já no `Cargo.lock`) entra em `[workspace.dependencies]` para `Closure`/`JsCast` |

## Passos

1. **Módulo puro `voz` no core** — arquivos: `crates/olimpic-core/src/voz.rs` (novo), `crates/olimpic-core/src/lib.rs`
   (`pub mod voz;`), `crates/olimpic-core/src/motor/regencia.rs` e `motor/mod.rs` (só mover `VOZ_IDIOMA` para
   `voz.rs` e tirá-lo do `pub use` de `motor`), `crates/olimpic-core/src/motor/atendimento.rs` (`textos_falados`).
   Conteúdo:
   - `pub const VOZ_IDIOMA: &str = "pt-BR";` e `pub const MAX_CARACTERES_TRECHO: usize = 100;`
   - `pub struct VozDisponivel { pub nome: String, pub idioma: String, pub local: bool }` (Debug, Clone, PartialEq, Eq).
   - `pub fn escolher_voz(vozes: &[VozDisponivel]) -> Option<usize>`: só vozes com o idioma normalizado (trim, `_`→`-`,
     minúsculas) igual a `"pt-br"`. Ordem de preferência pelo nome, sem diferenciar maiúsculas: (0) contém "natural" ou
     "neural"; (1) contém "google"; (2) contém "online", "premium", "enhanced" ou "aprimorada"; (3) as demais. Empate:
     a primeira da lista. Sem pt-BR: `None`.
   - `pub const AVISO_SEM_VOZ_PT_BR: &str = "Este navegador não tem voz em português do Brasil. Para ouvir o professor, use o Edge ou o Chrome.";`
     e `pub fn aviso_de_voz(vozes: &[VozDisponivel]) -> Option<&'static str>`: lista vazia → `None` (o navegador ainda
     não carregou as vozes); lista não vazia e sem pt-BR → `Some(AVISO_SEM_VOZ_PT_BR)`.
   - `pub fn texto_falado(texto: &str) -> String`. Aplica, nesta ordem:
     1. **Moeda:** `R$ <int>,<cc>` (com ou sem espaço depois de `R$`) → `cc == "00"`: `"<int> reais"` (`"1 real"` se int = 1);
        senão `"<int> reais e <cc sem zero à esquerda> centavos"`; com int = 0, só `"<cc> centavos"`.
     2. **Milhar:** um `.` entre um dígito e exatamente três dígitos seguidos de não dígito sai (`1.500` → `1500`).
     3. **Parênteses:** `(` vira `", "` se o caractere não branco anterior é um dígito ASCII, senão sai; `)` sai se o
        próximo caractere não branco é pontuação (`,.;:!?`) ou o fim, senão vira `","`.
     4. **Símbolos** (com espaço dos dois lados): `×` "vezes"; `÷` "dividido por"; `−` (U+2212) "menos"; `-` ASCII só
        entre espaços, ou depois de início/espaço e antes de dígito, "menos" (`Contam-se` fica); `+` "mais";
        `=` "é igual a"; `≠` "é diferente de"; `≤` "é menor ou igual a"; `≥` "é maior ou igual a"; `<` "é menor que";
        `>` "é maior que"; `%` "por cento"; `→` "então".
     5. **Letra solta** (variável): uma letra ASCII cujo anterior é início, espaço ou dígito, e cujo seguinte é fim ou
        não alfanumérico e diferente de `'`, `’` e `-`. Ela vira o nome da letra, exceto a, e, i, o, u, em maiúscula ou
        minúscula. Se veio colada num dígito, ganha um espaço (`2g` → `2 gê`). Nomes: b bê, c cê, d dê, f efe, g gê,
        h agá, j jota, k cá, l ele, m eme, n ene, p pê, q quê, r erre, s esse, t tê, v vê, w dáblio, x xis, y ípsilon,
        z zê.
     6. **Limpeza:** espaços repetidos viram um; sai o espaço antes de `,.;:!?`; `,,` vira `,`; `trim`.
   - `pub fn trechos(texto: &str) -> Vec<String>`: corta depois de `.`, `!` ou `?` seguidos de espaço (a pontuação
     fica no trecho). Um trecho com mais de `MAX_CARACTERES_TRECHO` **caracteres** (`chars().count()`) é cortado
     depois da última `, `, `; ` ou `: ` que deixa a 1ª parte ≤ 100; se não houver, no último espaço que deixa ≤ 100,
     e repete. Sem trechos vazios. Propriedade: `trechos(t).join(" ") == t` para `t` sem espaços repetidos.
   - Em `atendimento.rs`: `pub fn textos_falados(aula: &Aula) -> Vec<String>` = `textos_da_legenda(aula)` +
     enunciados de `aula.perguntas()`, reexportado em `motor`.

   Testes em `voz.rs` (`#[cfg(test)] mod tests`), com estes nomes e saídas exatas:
   - `texto_falado_troca_simbolos_por_palavras`:
     `"Quanto é 35 × 2?"` → `"Quanto é 35 vezes 2?"`;
     `"Quanto é (94 − 70) ÷ 2?"` → `"Quanto é 94 menos 70, dividido por 2?"`;
     `"35 × 2 = 70: 30 × 2 = 60 e 5 × 2 = 10."` → `"35 vezes 2 é igual a 70: 30 vezes 2 é igual a 60 e 5 vezes 2 é igual a 10."`;
     `"−5"` → `"menos 5"`;
     `"No método de Sunzi, depois de dividir as 94 patas por 2 (47), por que 47 − 35 dá o número de coelhos?"` →
     `"No método de Sunzi, depois de dividir as 94 patas por 2, 47, por que 47 menos 35 dá o número de coelhos?"`.
   - `texto_falado_le_letras_isoladas_e_moeda`:
     `"Em g + c = 35 e 2g + 4c = 94, qual passo é o mesmo que supor que todos são galinhas?"` →
     `"Em gê mais cê é igual a 35 e 2 gê mais 4 cê é igual a 94, qual passo é o mesmo que supor que todos são galinhas?"`;
     `"coelhos = (p − 2n) ÷ 2"` → `"coelhos é igual a pê menos 2 ene, dividido por 2"`;
     `"2n ≤ p ≤ 4n"` → `"2 ene é menor ou igual a pê é menor ou igual a 4 ene"`;
     `"Soma S e diferença D: qual expressão dá o maior?"` → `"Soma esse e diferença dê: qual expressão dá o maior?"`;
     `"R$ 3,00 ao todo"` → `"3 reais ao todo"`; `"R$ 1,00"` → `"1 real"`; `"R$ 2,05"` → `"2 reais e 5 centavos"`;
     `"R$ 0,25"` → `"25 centavos"`; `"mais de 1.500 anos"` → `"mais de 1500 anos"`.
   - `texto_falado_nao_mexe_em_texto_comum`: ficam iguais `"Antes de começar, vamos lembrar de metades."`,
     `"Numa gaiola há galinhas e coelhos. Contam-se 35 cabeças e 94 patas."`, `"A fórmula só vale se as patas forem pares."`,
     `"E se os números não fecharem?"` e `"7,5 e 12,5"`. Também confere, para todas as falas da fixture mínima
     (`minima_aula()`), que `texto_falado(t) == t`.
   - `trechos_cortam_em_frases_e_no_limite`:
     `trechos("Isso mesmo! 35 vezes 2 é igual a 70.")` == `["Isso mesmo!", "35 vezes 2 é igual a 70."]`;
     `trechos("Num jogo de 30 rodadas sem empates, Caio ganha 3 figurinhas em cada rodada que vence e dá 2 figurinhas em cada rodada que perde.")`
     == `["Num jogo de 30 rodadas sem empates,", "Caio ganha 3 figurinhas em cada rodada que vence e dá 2 figurinhas em cada rodada que perde."]`;
     `"1500 anos. Fim."` não corta em `1500`; um texto de 250 caracteres sem vírgula sai em trechos ≤ 100; o `join(" ")` devolve o original.
   - `escolher_voz_prefere_natural_google_e_pt_br`, com a lista `[("Microsoft Maria - Portuguese (Brazil)", "pt-BR"),
     ("Google português do Brasil", "pt-BR"), ("Microsoft Francisca Online (Natural) - Portuguese (Brazil)", "pt-BR"),
     ("Joana", "pt-PT"), ("Google US English", "en-US")]` → `Some(2)`; sem a Francisca → `Some(1)`; só Maria e Joana →
     `Some(0)`; idioma `"pt_BR"` vale; só `pt-PT`/`en-US` → `None`; vazia → `None`; duas "Natural" → a primeira.
   - `aviso_so_sem_voz_pt_br`: vazia → `None`; só `en-US` → `Some(AVISO_SEM_VOZ_PT_BR)`; com uma `pt-BR` → `None`;
     `AVISO_SEM_VOZ_PT_BR.chars().count() <= 100`.
   Sem o passo, nenhum desses testes compila. Com uma `texto_falado` identidade, os dois primeiros falham.

2. **Motor: fala esperada (regra 15)** — arquivos: `crates/olimpic-core/src/motor/mod.rs`.
   - Constantes: `FATOR_PISO_FALA: f64 = 0.5`, `FATOR_LIMITE_FALA: f64 = 2.0`, `FOLGA_LIMITE_FALA_S: f64 = 2.0` (diádicas).
     `pub fn duracao_da_fala(texto: &str) -> f64` = `max(FALA_MIN_S, palavras × SEGUNDOS_POR_PALAVRA)`, e `duracao`
     passa a usá-la (a regra 4 não muda).
   - Estado novo no `Motor`: `espera_fala: bool` (começa `false`) e `fala_em_curso: Option<FalaEmCurso>`, com
     `struct FalaEmCurso { posicao: Posicao, decorrido: f64, piso: f64, limite: f64, terminou: bool }`. Para a fala de
     texto `t`: `piso = duracao_da_fala(t) × FATOR_PISO_FALA` e `limite = duracao_da_fala(t) × FATOR_LIMITE_FALA + FOLGA_LIMITE_FALA_S`.
   - **Regra 15** (escrever no doc-comment do módulo, junto com a 14 atualizada):
     a) Com `espera_fala`, entrar num passo `fala` abre a fala em curso (decorrido 0, `terminou = false`). No motor, esse
        passo dura **0**: o tempo segue para os passos seguintes.
     b) **Portão:** enquanto há fala em curso, o motor não entra num passo `fala`, `pergunta` ou `pausa`, num passo de
        outra etapa, nem no fim da aula. Ele fica no passo atual, e `no_passo` continua contando (o `progresso` fica em
        1). Os `escrever` e `apagar` da mesma etapa seguem: o professor escreve enquanto fala.
     c) O `decorrido` anda com o tempo de aula (velocidade incluída; parado na pausa). A fala em curso acaba quando
        `decorrido ≥ limite`, ou quando `terminou` (via `fala_terminou`) **e** `decorrido ≥ piso`. O piso impede que um
        `onend` instantâneo (navegador sem voz) faça a legenda passar sem ser lida.
     d) `fala_terminou(agora)`: `avancar(agora)` e depois marca `terminou`. Se o piso já passou, encerra a fala e corre
        com sobra 0, cruzando o portão no mesmo instante. Sem fala em curso, não faz nada além de `avancar`.
     e) `pausar` conserva a fala em curso; `continuar` zera o `decorrido` e o `terminou` dela (a Regência fala de novo).
        Saltos (`voltar_etapa`, `avancar_etapa`) descartam a fala em curso antes de entrar no passo novo.
     f) `definir_espera_de_fala(ligada, agora)`: `avancar(agora)` e grava `espera_fala`. Ligada num passo `fala` em
        `Andando`, abre a fala em curso desse passo. Desligada, descarta a fala em curso e volta à regra 4.
     g) **Estado estável:** todo comando que entra num passo ou abre o portão (`saltar`, `seguir`, `continuar`,
        `fala_terminou`, `definir_espera_de_fala`) termina com `correr(0.0)` se o motor não está pausado. Assim,
        `avancar(t)` repetido no mesmo `t` continua sem efeito (o invariante atual).
     h) Sem `espera_fala`, nada muda: todos os testes atuais do motor passam sem edição.
   - API nova: `pub fn definir_espera_de_fala(&mut self, ligada: bool, agora: f64) -> Vec<EventoMotor>`,
     `pub fn fala_terminou(&mut self, agora: f64) -> Vec<EventoMotor>`, `pub fn fala_em_curso(&self) -> Option<Posicao>`,
     `pub fn espera_de_fala(&self) -> bool`. `progresso()` devolve 1,0 quando a duração do passo é 0 (nunca NaN).
     `segundos_ate_mudanca()`, parado no portão, devolve `(if terminou { piso } else { limite }) − decorrido`.
   - Testes (fixture mínima; `Motor::novo(minima(), 0.0)` e `definir_espera_de_fala(true, 0.0)`; a fala (0,0) tem 7
     palavras: estimativa 3,5, piso 1,75, limite 9):
     - `espera_segura_a_fala_ate_o_fim`: `avancar(3.0)` → `[Passo(0,0)]`, `fala_em_curso() == Some((0,0))`;
       `avancar(11.5)` → `[]`, ainda (0,0), `segundos_ate_mudanca() == Some(0.5)`; `fala_terminou(11.5)` →
       `[Passo(0,1)]`, `AguardandoResposta`, `fala_em_curso() == None`.
     - `espera_limite_destrava_a_fala`: `avancar(3.0)`; `avancar(12.0)` → `[Passo(0,1)]`.
     - `espera_piso_segura_fim_precoce`: `avancar(3.0)`; `fala_terminou(4.0)` → `[]`; `avancar(4.75)` → `[Passo(0,1)]`.
     - `espera_deixa_o_quadro_correr_durante_a_fala`: `avancar_etapa(0.0)`; `avancar_etapa(0.0)` →
       `[Salto, Passo(1,0), Passo(1,1)]` ("Este é o problema de hoje.": limite 8, piso 1,5); `avancar(2.5)` → `[]`, em
       (1,1) com progresso 1,0 e `q-ancora-1` inteira no quadro; `avancar(4.0)` → `[]`, ainda (1,1);
       `fala_terminou(4.0)` → `[Passo(1,2)]`, `AguardandoResposta`.
     - `espera_pausa_conserva_e_salto_zera`: `avancar(3.0)`; `pausar(5.0)` → `[Pausada]` e a fala segue em curso;
       `avancar(100.0)` → `[]`; `continuar(100.0)` → `[Retomada]`; `avancar(108.5)` → `[]`; `avancar(109.0)` →
       `[Passo(0,1)]`; `avancar_etapa(109.0)` → `[Salto, Passo(1,0), Passo(1,1)]`, com `fala_em_curso() == Some((1,0))`.
     - `espera_desligada_volta_ao_tempo`: `avancar(3.0)`; `avancar(8.0)`; `definir_espera_de_fala(false, 8.0)` →
       `[Passo(0,1)]` (`no_passo` 5 ≥ 3,5). Num motor novo, sem espera: `avancar(3.0)`; `definir_espera_de_fala(true, 4.0)`
       → `[]` com a fala (0,0) em curso; `avancar(13.0)` → `[Passo(0,1)]`.
     - `invariantes_com_comandos_aleatorios` (estendido): sorteio em `0..11`, com 9 → `fala_terminou(t)` e 10 →
       `definir_espera_de_fala(rng.proximo(2) == 1, t)`. Invariantes novos: `progresso()` finito; se
       `fala_em_curso() == Some(p)`, então `espera_de_fala()`, situação `Andando`, `p.etapa == posicao.etapa`,
       `p.passo <= posicao.passo`, o passo em `p` é `Fala` e todo passo depois de `p` até a posição atual é `Escrever`
       ou `Apagar`. O "reexecutar o mesmo tempo não muda nada" continua valendo.
   Sem o passo, os 6 testes `espera_*` não compilam. Com uma fala que dura o tempo estimado (o comportamento de hoje),
   `espera_segura_a_fala_ate_o_fim` e `espera_deixa_o_quadro_correr_durante_a_fala` falham.

3. **Regência: encadear, calar só quando precisa, retomar, voz escolhida e aviso** — arquivos:
   `crates/olimpic-core/src/motor/regencia.rs`, `crates/olimpic-core/src/motor/mod.rs` (reexportar `IdFala`).
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct IdFala(pub u64);`
   - `PedidoVoz::Falar { id: IdFala, trechos: Vec<String>, taxa: f32, voz: Option<String> }` e `PedidoVoz::Calar`.
     **`Falar` não cancela nada**: quem cala é sempre um `Calar` explícito (atualizar o doc).
   - Campos novos: `proxima_fala: u64` (ids a partir de 1), `falando: Option<IdFala>`, `voz_escolhida: Option<String>`,
     `aviso_voz: Option<&'static str>`.
   - `fn falar(&mut self, texto: &str)` (privada, o **único** lugar que monta `Falar`). Só age com a voz ligada. Se
     `falando` é `Some`, pede `Calar` antes. Monta `trechos(&texto_falado(texto))`, com a taxa da velocidade do motor
     (1,0 sem motor) e `voz_escolhida`, e grava `falando`. `fn calar(&mut self)` pede `Calar` e zera `falando`.
     `pedido_do_passo` passa a devolver o texto (`Option<&str>`), e quem pede é `falar`.
   - `pub fn fim_da_fala(&mut self, id: IdFala, agora: f64)`: se `Some(id) == falando`, zera `falando` e traduz
     `motor.fala_terminou(agora)`. Senão ignora (um `onend` atrasado ou de uma fala cancelada).
   - `AulaIniciada`: depois de `Motor::novo`, `definir_espera_de_fala(self.voz_ligada, agora)`.
   - `AlternarVoz`, ligando: `definir_espera_de_fala(true, agora)` e traduz os eventos. Se não está pausado, fala a
     `fala_em_curso()` do motor, se houver; senão, em `AguardandoResposta`, o enunciado. Desligando: `calar()`, depois
     `definir_espera_de_fala(false, agora)` e traduz os eventos.
   - `traduzir`: `Retomada` → se `motor.fala_em_curso()` é `Some(pos)`, fala o texto de `pos` de novo (C7).
     `Salto`/`Pausada` → `calar()`. `responder` usa `falar(fala)`. `AulaEncerrada` usa `calar()`.
   - `pub fn informar_vozes(&mut self, vozes: &[VozDisponivel])` grava `voz_escolhida = escolher_voz(..)` (o nome) e
     `aviso_voz = aviso_de_voz(..)`. `pub fn aviso_voz(&self) -> Option<&'static str>` só devolve o aviso com a voz ligada.
   - Testes: atualizar `voz_ligada_pede_falar_e_calar`, `ligar_a_voz_no_meio_da_fala_ou_da_pergunta_fala_o_passo_atual`,
     `responder_pede_voz_da_fala` e `caderno_pausa_e_retoma_so_se_pausou` para o `Falar` novo. Onde eles avançavam a
     fala pelo tempo com a voz ligada, chamar `fim_da_fala`. O helper `falar(texto, taxa)` dos testes ganha o id.
     Novos, com `em_aula()` (T = 100) e a voz ligada em T:
     - `fala_encadeia_pelo_fim`: `avancar(T+3)` → `[Falar{id: IdFala(1), trechos: ["Antes de começar, vamos lembrar de metades."], taxa: 1.0, voz: None}]`;
       `avancar(T+8)` → `[]`, motor em (0,0); `fim_da_fala(IdFala(1), T+8)` → motor em (0,1) e pedidos
       `[Falar{id: IdFala(2), trechos: ["Quanto é metade de 16?"], ..}]`, **sem** `Calar` antes.
     - `fala_antiga_e_ignorada`: depois do 1º `Falar`, `fim_da_fala(IdFala(7), T+8)` não muda a posição nem pede nada.
     - `fala_nova_cala_a_anterior`: em r1 com o enunciado ainda falando (sem `fim_da_fala`), `responder` → `[Calar, Falar{..}]`.
       Depois de `fim_da_fala` do enunciado, `responder` de novo (quando há tentativa) → só `[Falar{..}]`.
     - `fala_retomada_repete_a_fala_em_curso`: em (0,0) falando, `AlternarPausa` → `[Calar]`; `AlternarPausa` →
       `[Falar{id: IdFala(2), trechos: ["Antes de começar, vamos lembrar de metades."], ..}]`.
     - `fala_usa_a_voz_escolhida_e_avisa_sem_pt_br`: `informar_vozes` com Maria e "Google português do Brasil" → o
       próximo `Falar` traz `voz: Some("Google português do Brasil")`; com só `en-US` → `aviso_voz() == Some(AVISO_SEM_VOZ_PT_BR)`
       com a voz ligada e `None` com ela desligada; com lista vazia → `None`.
   - Teste de integração em `crates/olimpic-core/tests/aula_piloto.rs`: `textos_falados_da_piloto_sem_simbolos_crus`.
     Para cada `t` de `textos_falados(piloto)`, `texto_falado(t)` não contém nenhum de
     `× ÷ − = + < > ≤ ≥ ≠ ( ) % $ →`, e cada trecho de `trechos(texto_falado(t))` tem ≤ `MAX_CARACTERES_TRECHO`
     caracteres. Hoje falha: r1, r3, ex4, p1 e várias explicações têm esses símbolos.

4. **App: executor de voz com fim de fala, voz escolhida e aviso** — arquivos: `Cargo.toml` (`wasm-bindgen = "0.2"`
   em `[workspace.dependencies]`), `Cargo.lock`, `crates/olimpic-app/Cargo.toml` (`wasm-bindgen = { workspace = true }`
   no alvo wasm32; features `SpeechSynthesisVoice`, `SpeechSynthesisEvent`, `SpeechSynthesisErrorEvent` e
   `SpeechSynthesisErrorCode` no `web-sys`), `crates/olimpic-app/src/voz.rs`, `crates/olimpic-app/src/lib.rs`,
   `crates/olimpic-app/src/interacao.rs`, `crates/olimpic-app/src/cena.rs`, `crates/olimpic-app/tests/motor_aula.rs`,
   `crates/olimpic-app/tests/comum/mod.rs`, `crates/olimpic-app/tests/sentar_alunos.rs` (só trocar a fn local pela de `comum`).
   - `voz.rs` (wasm32). `thread_local!` com `FINS: RefCell<Vec<IdFala>>`, `VIVAS: RefCell<Vec<Viva>>` (a utterance e
     os `Closure` de cada trecho, guardados até o fim: C6) e `QTD_VOZES: Cell<Option<u32>>`.
     - `pub fn executar(ctx: &egui::Context, pedidos: Vec<PedidoVoz>)`: `Calar` → `cancel()` e esvazia `VIVAS`.
       `Falar` → um `SpeechSynthesisUtterance` por trecho, todos com `speak` em seguida (a fila do navegador encadeia
       sem `cancel`), `lang = VOZ_IDIOMA`, `rate = taxa` e `voice` = a voz de `getVoices()` com `name() == voz`, se
       achar. No **último** trecho, `onend` empurra o `id` em `FINS` e chama `ctx.request_repaint()`. Em todo trecho,
       `onerror`: com código `Interrupted` ou `Canceled`, ignora; com qualquer outro, `log::warn!` e empurra o `id`
       (o piso da regra 15 segura a legenda). Sem `speechSynthesis` ou sem conseguir criar a utterance: `log::warn!` e
       empurra o `id`. Nenhum `cancel()` fora do `Calar`.
     - `pub fn drenar_fins() -> Vec<IdFala>`: devolve e esvazia `FINS`, e tira de `VIVAS` as falas desses ids.
     - `pub fn vozes_se_mudaram() -> Option<Vec<VozDisponivel>>`: compara `getVoices().length()` com `QTD_VOZES`. Se
       mudou, devolve a lista (`name`, `lang`, `local_service`). O `getVoices` do Chrome começa vazio e se enche depois.
     - Fora do wasm32: as três funções existem e não fazem nada (`executar` ignora; as outras devolvem vazio/`None`).
   - `lib.rs`, em `ui()`, antes do `CentralPanel`: `let agora = ui.input(|i| i.time);`; se
     `voz::vozes_se_mudaram()` trouxe lista, `estado.informar_vozes(&v)`; para cada id de `voz::drenar_fins()`,
     `estado.fim_da_fala(id, agora)`. Depois do painel: `voz::executar(ui.ctx(), estado.drenar_pedidos_voz())`.
   - `interacao.rs`: `pub fn fim_da_fala(&mut self, id: IdFala, agora: f64)` e
     `pub fn informar_vozes(&mut self, vozes: &[VozDisponivel])` em `EstadoCena`, que só repassam à regência.
   - `cena.rs`: o aviso desenhado passa a ser `estado.regencia().aviso_voz().or(estado.aviso())`. **Desvio registrado
     na execução:** o aviso de voz tem prioridade, porque o "sentou na carteira" fica na faixa até o próximo arraste
     e esconderia o aviso de voz durante toda a aula. Mesma `desenhar_aviso`.
   - Testes de tela (`motor_aula.rs`):
     - `voz_liga_e_pede_fala`: atualizar para o `Falar` novo (`trechos == [PRIMEIRA_FALA]`, `taxa == 1.0`).
     - `fim_da_fala_segue_a_aula_no_mesmo_quadro`: `em_aula(1280, 720)`, liga a voz, `no_instante(T0 + 8)` → pega o id
       do `Falar`; `no_instante(T0 + 15)` → a legenda ainda mostra `PRIMEIRA_FALA` e `ENUNCIADO_R1` não aparece (sem a
       feature, aos 3,5 s ela já teria passado); `h.state_mut().fim_da_fala(id, T0 + 15.0)` e `h.run()` →
       `ENUNCIADO_R1` na legenda.
     - `aviso_de_voz_cabe_na_faixa`: nas telas 1280×720, 1920×1080, 720×1280 e 320×360, `em_aula`,
       `informar_vozes([en-US])`, `h.run()` → sem o nó `AVISO_SEM_VOZ_PT_BR` (voz desligada). Depois `foco(Key::F)` →
       o nó existe e está dentro de `faixa_do_aviso(&h).expand(0.5)` (função movida para `comum/mod.rs`).

5. **Falas da piloto como conversa** — arquivos: `aulas/galinhas-e-coelhos.json` (só o texto de 9 passos `fala`
   da tabela; nenhum passo entra, sai ou muda de lugar) e `aulas/LEIA-ME.md` (seção curta "Falas e voz").

   | Etapa, passo | Hoje | Passa a ser |
   |---|---|---|
   | revisao 0 | Antes do problema de hoje, vamos aquecer com três contas rápidas. | Oi! Antes do problema de hoje, vamos aquecer a cabeça com três contas bem rápidas. |
   | revisao 4 | Guardem essas três contas: elas resolvem um problema de mais de 1.500 anos. | Muito bem. Guarde essas três contas, porque elas resolvem um problema de mais de 1.500 anos. |
   | ancora 0 | No Sunzi Suanjing, um livro chinês antigo, há este problema. Eram faisões; aqui, galinhas. | Este problema está num livro chinês antigo, o Sunzi Suanjing. Lá eram faisões; aqui, galinhas. |
   | ancora 3 | Numa gaiola há galinhas e coelhos: 35 cabeças e 94 patas. Tente descobrir quantos coelhos há. | Então, numa gaiola há galinhas e coelhos: 35 cabeças e 94 patas. Quantos coelhos há? Tente! |
   | exploracao 0 | Primeiro caminho, a tabela. Com 35 galinhas e nenhum coelho, são 70 patas. | O primeiro caminho é a tabela. Se fossem 35 galinhas e nenhum coelho, teríamos 70 patas. |
   | exploracao 5 | Segundo caminho, a suposição: finja que todos são galinhas e corrija a diferença de uma vez. | O segundo caminho é a suposição: finja que todos são galinhas e corrija a diferença de uma vez. |
   | exploracao 9 | Terceiro caminho, o do livro de Sunzi: imagine cada animal levantando metade das patas. | O terceiro caminho vem do livro de Sunzi: imagine cada animal levantando metade das patas. |
   | exploracao 13 | Quarto caminho, a álgebra: g galinhas e c coelhos. Duas informações, duas equações. | O quarto caminho é a álgebra: g galinhas e c coelhos. São duas informações, então duas equações. |
   | pratica_individual 0 | Agora é com você: três itens de saída, que valem só na primeira tentativa. | Agora é com você! São três perguntas de saída, e só vale a primeira tentativa de cada uma. |
   | pratica_individual 4 | Agora, cinco problemas no estilo da OBMEP e da OBM. Use a suposição e confira cada resposta. | (fica igual; o tom já é de conversa) |

   As novas têm de 82 a 96 caracteres (a maior de hoje tem 98), e a matemática de cada uma não muda. O `LEIA-ME`
   ganha estas regras: falas ≤ 100 caracteres, escritas como se fala; unidades por extenso ("metros", não "m"), porque
   uma letra solta é lida como variável ("gê", "cê"); os símbolos `× ÷ − = +`, parênteses e `R$` podem ficar, porque
   `texto_falado` os lê por extenso. Teste: `textos_da_legenda_da_aula_em_uso_cabem` (o app) e
   `textos_falados_da_piloto_sem_simbolos_crus` (o core) passam, e `cargo run -p olimpic-core --bin validar-aula --
   aulas/galinhas-e-coelhos.json` continua válido.

6. **Documentação do motor** — arquivos: `crates/olimpic-core/src/motor/mod.rs` (doc-comment: regra 4 cita
   `duracao_da_fala`; regra 14 diz que `Falar` não cancela e que a voz vem de `informar_vozes`; regra 15 nova),
   `crates/olimpic-app/src/voz.rs` (doc do módulo: fila sem `cancel`, ids, referências vivas, `onerror`). Teste: o
   `cargo doc` não é exigido; o crítico confere que a regra 15 descreve os testes `espera_*`.

## Paralelismo
Sequencial, num worktree só (`../Olimpic-wt/fala-fluida`). O passo 3 usa a API dos passos 1 e 2, e o passo 4 usa a do
passo 3. Os passos 1 e 2 até têm arquivos disjuntos (`voz.rs`/`lib.rs`/`atendimento.rs` × `motor/mod.rs`), mas o
passo 1 também mexe em `motor/mod.rs` (o `pub use` de `VOZ_IDIOMA` e `textos_falados`). Um 2º worktree faria um
conflito de merge para economizar pouco tempo numa máquina com teto de 2 agentes pesados.

## Ordem de merge
feat/fala-fluida

## Aceite verificável
- [ ] `cargo test -p olimpic-core --lib voz::tests` → 6 passed (os 6 testes do passo 1).
- [ ] `cargo test -p olimpic-core --lib motor::tests::espera_` → 6 passed.
- [ ] `cargo test -p olimpic-core --lib motor::tests::invariantes_com_comandos_aleatorios` → 1 passed (com os sorteios 9 e 10 e os invariantes novos).
- [ ] `cargo test -p olimpic-core --lib motor::regencia::tests::fala_` → 5 passed.
- [ ] `cargo test -p olimpic-core --test aula_piloto textos_falados_da_piloto_sem_simbolos_crus` → 1 passed.
- [ ] `cargo test -p olimpic-app --test motor_aula` → todos passam, incluindo `fim_da_fala_segue_a_aula_no_mesmo_quadro` e `aviso_de_voz_cabe_na_faixa`.
- [ ] `cargo test -p olimpic-app --lib textos_da_legenda_da_aula_em_uso_cabem` → 1 passed (as falas novas cabem, inclusive em 320×360).
- [ ] `cargo run -p olimpic-core --bin validar-aula -- aulas/galinhas-e-coelhos.json` → aula válida (código de saída 0).
- [ ] `git diff main -- aulas/galinhas-e-coelhos.json | grep -c '^[-+] *"fala"'` → 18 (9 falas trocadas: 9 linhas `-` e 9 `+`), e nenhuma outra linha do JSON muda.
- [ ] `grep -rn "cancel()" crates/olimpic-app/src/voz.rs` → uma ocorrência só (no ramo `Calar`).
- [ ] `grep -rn "PedidoVoz::Falar {" crates/olimpic-core/src` → só em `fn falar` de `regencia.rs` (fora os testes).
- [ ] `bash scripts/check.sh` passa (portão completo: clippy nativo e WASM, testes, `trunk build`, smoke headless).
- [ ] Comportamento observável (o usuário confere no portão do item 9, não é testável headless): com a voz ligada no
      Edge ou no Chrome do Windows, a voz é "Microsoft … Online (Natural)" ou "Google português do Brasil"; nenhuma
      frase é cortada no meio; a fala seguinte começa logo depois da anterior; o professor fala enquanto escreve;
      "35 × 2" sai "trinta e cinco vezes dois" e "2g + 4c" sai "dois gê mais quatro cê".

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| O navegador não dispara `onend` (coleta de lixo, bug de fila) e a aula "trava" na fala | média | Referências vivas em `VIVAS` (C6), `onerror` também encerra a fala, e o **limite** da regra 15 (2 × estimativa + 2 s) destrava sozinho |
| `onend` instantâneo (navegador sem vozes) faz as falas passarem voando | média | **Piso** da regra 15 (metade da estimativa), testado em `espera_piso_segura_fim_precoce` |
| `onend` atrasado de uma fala cancelada avança a aula errado | média | `IdFala` e `fim_da_fala` ignoram id diferente de `falando` (`fala_antiga_e_ignorada`) |
| `speak` logo depois de `cancel` às vezes é engolido no Chrome | baixa | `Calar` só sai quando há fala em curso (`falar` confere `falando`). No encadeamento normal não há `cancel` |
| As vozes "Online (Natural)" do Edge levam algumas centenas de ms para começar | média | Aceito: é a pausa entre frases. Com voz pior, a escolha cai para Google ou local (`escolher_voz`) |
| `texto_falado` estraga palavras comuns (artigos "a", "o", conjunção "e", "Contam-se") | média | Vogais excluídas, hífen entre letras preservado, teste `texto_falado_nao_mexe_em_texto_comum` e identidade nas falas da fixture mínima |
| Unidades com letra solta em aulas futuras ("5 m") lidas como variável ("5 eme") | baixa | Regra no `aulas/LEIA-ME.md`: unidades por extenso; o crítico de conteúdo (lotes do item 11) confere |
| Falas reescritas não cabem na legenda em 320×360 | baixa | Todas ≤ 96 caracteres (a maior de hoje tem 98); teste `textos_da_legenda_da_aula_em_uso_cabem` |
| Retrabalho com o 8b, que reescreve a exposição | certa, pequena | Só 9 textos de fala mudam, sem estrutura; o 8b pode reescrevê-los à vontade porque `texto_falado`, o portão e o `LEIA-ME` valem para qualquer fala nova |
| Mudança de `PedidoVoz` quebra testes antigos do app e do core | certa | Os passos 3 e 4 listam cada teste a atualizar; `bash scripts/check.sh` no fim |

## Ressalvas pendentes afetadas
Nenhuma (a D9 do `interacao-aluno`, sobre `caderno`, não é tocada).
