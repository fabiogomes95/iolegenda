# Mudanças

O que mudou em cada versão, da mais nova para a mais antiga. A numeração segue o [versionamento semântico](https://semver.org/lang/pt-BR/): enquanto o app está em 0.x, o número do meio sobe com novidades e o último, só com correções.

## [Não publicado]

### Corrigido
- Legendas gravadas em UTF-16 (Bloco de Notas do Windows) são lidas, e um byte estragado não troca mais os acentos do arquivo inteiro.
- Abrir o app de novo traz a janela de volta mesmo minimizada.
- Um arquivo que some durante a leitura da pasta não esconde os outros vídeos.
- Se um vídeo falhar de forma inesperada, os outros continuam e os botões não ficam travados.
- Queda de energia logo depois de gravar não deixa mais a legenda ou o histórico vazios.

## [0.3.0] - 2026-12-23

O Legendário agora se chama **io.legenda**.

### Alterado
- Nome novo na janela, no menu e nos pacotes. No terminal, o comando é `iolegenda`.
- A última pasta, o tema e o histórico de desfazer são trazidos sozinhos na primeira abertura.
- O `.deb` novo substitui o antigo. Quem usa o AppImage pode apagar o arquivo antigo.

## [0.2.1] - 2026-12-23

Primeira versão pronta para baixar, sem precisar compilar. O app é o mesmo da 0.2.0.

### Adicionado
- Pacote `.deb` para Ubuntu 22.04, Debian 12, Mint 21 e mais novos.
- AppImage para as outras distribuições de 64 bits.

Para baixar legendas, instale também o `subliminal`: `pipx install subliminal`.

## [0.2.0] - 2026-12-23

### Adicionado
- Tema claro, com botão no topo. O escuro continua sendo o padrão.
- Quando uma legenda não dá certo, `Escolher outra legenda` lista as opções encontradas, com fonte, idioma e se o release combina. `Tentar novamente` repete o pedido.
- O ajuste fino mostra o deslocamento manual em vigor, e `Zerar` volta à posição sincronizada.
- `Vale conferir` também quando só uma parte do vídeo está fora do tempo. A régua marca os trechos sem correspondência.

### Alterado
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

[Não publicado]: https://github.com/fabiogomes95/iolegenda/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/fabiogomes95/iolegenda/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/fabiogomes95/iolegenda/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/fabiogomes95/iolegenda/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/fabiogomes95/iolegenda/releases/tag/v0.1.0
