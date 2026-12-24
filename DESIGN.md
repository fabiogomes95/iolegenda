# Design do Legendário

Ferramenta de mesa para quem confere legenda: densa e silenciosa, escura por padrão e com um tema claro. A tela mostra o que foi medido e só chama atenção para o que precisa de ação.

Os valores vivem em `src/styles/tokens.css`. Este arquivo explica quando usar cada um.

## Cores

| Papel | Token | HEX | Uso |
| --- | --- | --- | --- |
| Fundo (60%) | `--bg` | `#121311` | Lista, topo, interior dos campos |
| Superfície (30%) | `--surface` | `#1a1c19` | Painel direito, linha sob o mouse e linha selecionada |
| | `--surface-raised` | `#242721` | Botões secundários |
| Linhas | `--line` | `#2e322b` | Divisórias e borda de botão |
| | `--line-strong` | `#6f7568` | Borda de campo, borda sob o mouse, scrollbar, linha central da régua |
| Texto | `--text` | `#ecece4` | Conteúdo |
| | `--text-muted` | `#a9ad9f` | Metadados, rótulos, placeholder |
| Acento (10%) | `--accent` | `#f0da4c` | Ver a regra abaixo |
| | `--accent-hover` | `#f7e676` | Botão principal sob o mouse |
| | `--on-accent` | `#191704` | Texto sobre o acento |
| Estado | `--ok` | `#93c9a1` | Só o ícone de `No tempo` |
| | `--warning` | `#eeb366` | `Vale conferir` e trechos fora do tempo na régua |
| | `--danger` | `#f2948a` | `Não deu certo`, `Fora do tempo`, `Vídeo ilegível`, `Cancelar` |
| | `--danger-surface` | `#2c1e1b` | Fundo de `Cancelar` sob o mouse |
| | `--danger-line` | `#7d4640` | Borda de `Cancelar` |

**O acento é o amarelo das legendas de cinema.** Aparece em quatro lugares: botão principal, borda esquerda da linha selecionada, checkbox marcado e contorno de foco. Âmbar fica de fora porque se confundiria com o alerta.

No escuro, todo texto passa de 6,5:1 sobre as três superfícies (mínimo WCAG AA: 4,5:1). `--line-strong` passa de 3:1, o mínimo para borda de campo.

### Tema claro

Mesmos papéis, outros valores. O botão do topo alterna, e a escolha fica guardada.

| Token | HEX | Token | HEX |
| --- | --- | --- | --- |
| `--bg` | `#eceee7` | `--accent-mark` | `#7d6900` |
| `--surface` | `#f7f8f3` | `--accent-hover` | `#e3cb2f` |
| `--surface-raised` | `#fdfdfb` | `--ok` | `#2c6e40` |
| `--line` | `#d3d6cb` | `--warning` | `#8a5200` |
| `--line-strong` | `#757b6d` | `--danger` | `#a8321f` |
| `--text` | `#1d1f1a` | `--danger-surface` | `#f7e3de` |
| `--text-muted` | `#555a4d` | `--danger-line` | `#d19a8f` |

`--accent` e `--on-accent` não mudam. `--accent-mark` é o acento em traço fino (borda e foco): igual ao amarelo no escuro, um tom escuro dele no claro. No tema claro, todo texto passa de 5:1.

## Tipografia

| Token | Fonte | Uso |
| --- | --- | --- |
| `--font` | Sofia Sans Semi Condensed | Toda a interface |
| `--font-mono` | JetBrains Mono, 0,9em | Dados técnicos |

- Em mono: timecode (`00:04:08`), deslocamento (`−0,07 s`), tamanho (`12,7 GB`), duração (`55 min`), contagem de falas e código (`S03E03`).
- Na fonte da interface: número dentro de frase (`79% das falas no tempo`) e rótulo de botão. `tabular-nums` vale em tudo.
- Um componente `Mono` aplica a fonte. Nada de `font-family` solto.
- Escala: 24 px na tela vazia, 20 px no título do painel, 18 px no topo, 15,5 px no corpo e 14 px nos metadados. Pesos 400 e 600.
- Sinal de menos é `−`, não hífen. Decimal com vírgula.

## Medidas

- Topo 56 px, cabeçalho da lista 36 px, linha 54 px, botão 32 px, campo 34 px.
- Painel direito 372 px; 320 px em janelas de até 1040 px.
- Raio único de 5 px (`--radius`). Bordas de 1 px. Sem sombra e sem card dentro de card.
- Referência: em 1366×768 cabem pelo menos 10 linhas sem rolar.
- Scrollbar fina, com `--line-strong`.

## Estados de um vídeo

O comum é discreto. Cor só onde alguém precisa agir.

| Estado | Ícone | Cor do texto | Segunda linha |
| --- | --- | --- | --- |
| `No tempo` | `Check` | texto | Deslocamento ou nº de falas |
| `Sem legenda` | `CircleDashed` | texto | |
| `Sem como medir` | `Ear` | texto | Nº de falas |
| `Na fila` | `Clock`, parado | apagado | |
| `Baixando`, `Alinhando`, `Ouvindo o áudio` | `LoaderCircle`, girando | texto | |
| `Cancelado` | `CircleSlash` | apagado | |
| `Vale conferir` | `AlertTriangle` | alerta | Nº de falas |
| `Fora do tempo` | `AlertTriangle` | perigo | Nº de falas |
| `Não deu certo`, `Vídeo ilegível` | `X` | perigo | Motivo, cortado na lista e completo no painel |

- `No tempo` exige medida boa no vídeo inteiro. Dois trechos seguidos fora já fazem `Vale conferir`; um trecho isolado só aparece na régua.
- Cancelar é escolha de quem usa, não erro: nunca aparece em vermelho.

## Componentes

**Botão principal.** Um por tela. No topo: `Legendar selecionados (4)`. Sem nada marcado, fica desativado e sem número.

**Cancelar.** Ocupa o lugar do principal enquanto houver trabalho. Texto e borda em vermelho; fundo `--danger-surface` só sob o mouse. Depois do clique, vira `Cancelando` e fica desativado até parar.

**Botão secundário.** `--surface-raised` com borda `--line`. Ações diferentes na mesma tela têm ícones diferentes.

**Checkbox.** 16 px. Marcado: fundo de acento e sinal escuro. Travado: mesma forma, em tom apagado.

**Linha da lista.** Selecionada: `--surface` e 3 px de acento à esquerda. Todas têm a mesma altura e as mesmas colunas.

**Régua.** Cada traço é um trecho do vídeo. Acima da linha, adiantada; abaixo, atrasada. Trecho fora do tempo em `--warning`. Trecho com falas e sem correspondência aparece como caixa tracejada, nunca como espaço vazio.

**Ajuste fino.** Acima dos botões, `Atual: −0,10 s` em mono e, à direita, `Zerar`.
- `Atual` soma só os ajustes manuais desde a última sincronia. O deslocamento automático continua na lista, como `Ajustada em −0,07 s`.
- `Zerar` volta à posição sincronizada. Em `0,00 s` fica desativado, sem sumir, para nada pular de lugar.
- Os botões travam enquanto um ajuste é gravado.

**Falha no painel.** Primeira seção abaixo do título: motivo completo, sem corte, e as saídas `Tentar novamente` e `Escolher outra legenda`.

**Escolher outra legenda.** Lista dentro do painel, sem janela por cima. Cada linha traz o nome da versão, a fonte, o idioma e se o release combina (`mesmo release`, `mesma origem`, `outro release`). Estados: procurando, lista, nada encontrado e erro. A compatibilidade vem do nome do release; a sincronia só é afirmada depois de medir.

**Aviso passageiro.** Só para o que não aparece em outro lugar da tela. O resultado de um vídeo fica na linha dele.

**Tela vazia.** Uma frase dizendo o que houve e uma única ação.

## Movimento

- `--ease-out`: `cubic-bezier(0.23, 1, 0.32, 1)`.
- Botão pressionado: `scale(0.97)` em 120 ms. Cor e borda sob o mouse: 120 ms.
- Selecionar linha e navegar pelo teclado: sem animação.
- Só o ícone de trabalho ativo gira.
- Anima-se `transform`, `opacity` e cor. Nunca `transition: all`, largura ou altura.
- Com `prefers-reduced-motion`, some o movimento e fica a mudança de cor.

## Texto

- Curto, técnico e em português: `No tempo`, `Vale conferir`, `Não deu certo`, `Confira no player`.
- Erro diz o que aconteceu e o que dá para fazer.
- Sem exclamação, sem frase promocional e sem prometer sincronia que não foi medida.

## Não entra

- Gradiente decorativo, brilho, vidro fosco, sombra, emoji.
- KPI de enfeite, gráfico sem dado real, banner de boas-vindas.
- `alert()`, `confirm()` e `prompt()`.
- Cor ou fonte fora dos tokens.
- Botão visível sem função.
