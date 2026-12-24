# Mudanças

O que mudou em cada versão, da mais nova para a mais antiga. A numeração segue o [versionamento semântico](https://semver.org/lang/pt-BR/): enquanto o app está em 0.x, o número do meio sobe com novidades e o último, só com correções.

## [Não lançado]

## [0.2.0] - 2026-12-23

### Novo
- Tema claro, com botão no topo. O escuro continua sendo o padrão.
- Quando uma legenda não dá certo, `Escolher outra legenda` lista as opções encontradas, com fonte, idioma e se o release combina. `Tentar novamente` repete o pedido.
- O ajuste fino mostra o deslocamento manual em vigor, e `Zerar` volta à posição sincronizada.
- `Vale conferir` também quando só uma parte do vídeo está fora do tempo. A régua marca os trechos sem correspondência.

### Mudou
- O botão principal diz quantos vídeos serão legendados e, durante o trabalho, dá lugar a `Cancelar`.
- `Na fila` tem ícone parado; só o que está em andamento gira.
- O motivo de uma falha aparece inteiro no painel.
- Cancelar mostra `Cancelado`, e não mais uma falha.
- Números técnicos em fonte monoespaçada.

### Corrigido
- Legenda com poucas falas podia ser aceita mesmo sendo de outro vídeo.
- Em alguns vídeos com legenda em imagem (PGS), uma legenda errada podia passar por certa.
- Cliques seguidos no ajuste fino se perdiam.
- Sem internet, o app dizia que não havia legenda. Agora diz quais fontes não responderam.
- Um `.srt` em outro idioma contava como legenda em português.
- Um histórico corrompido impedia o app de abrir.
- Vários vídeos podiam ser lidos ao mesmo tempo, o que é lento em HD.

## [0.1.0] - 2026-12-23

Primeira versão: lê uma pasta, baixa legendas em português do Brasil, sincroniza pela legenda embutida ou pelo áudio, mostra o quanto ficou certo e desfaz cada mudança.

[Não lançado]: https://github.com/fabiogomes95/legendario/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/fabiogomes95/legendario/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/fabiogomes95/legendario/releases/tag/v0.1.0
