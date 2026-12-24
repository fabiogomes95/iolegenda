# io.legenda

App para Linux que baixa legendas em português do Brasil, acerta o tempo delas e mostra o quanto ficou certo.

![Lista de episódios com a sincronia de cada legenda](docs/tela.png)

*Tela com dados de exemplo.*

## Por que existe

Quando comecei a ver série, *Diários de um Vampiro* saía e eu corria atrás da legenda. Achar uma que servisse, acertar o tempo e conferir tudo era por minha conta, na mão. Muita gente da comunidade me ajudou nessa época.

O io.legenda é o jeito que encontrei de retribuir. É gratuito, de código aberto, e vai continuar assim.

## O que faz

- Lê uma pasta de séries ou filmes e mostra quais vídeos estão sem legenda.
- Baixa e sincroniza vários episódios de uma vez.
- Sincroniza também a legenda que você já tem, ou um arquivo `.srt` escolhido.
- Quando algo não dá certo, lista as outras legendas encontradas para você escolher.
- Recusa a legenda que não bate com o vídeo, sem gravar nada.
- Tem tema escuro e claro.
- Permite ajuste fino de 0,1 em 0,1 segundo e desfaz cada mudança. Zerar volta à posição sincronizada.

A legenda é gravada ao lado do vídeo, como `nome-do-video.pt-BR.srt`, no formato que Jellyfin, VLC e mpv reconhecem. O vídeo nunca é alterado.

## Como a sincronia funciona

Muitos MKV já trazem legendas embutidas, no tempo certo, mesmo que em imagem ou em outro idioma. O io.legenda lê só o índice do arquivo, descobre quando cada fala aparece e alinha a legenda baixada a esses tempos. Leva cerca de um décimo de segundo por episódio, sem ler o vídeo inteiro.

Na régua, cada traço é um trecho do vídeo: na linha, está no tempo; acima, adiantado; abaixo, atrasado.

As falas nunca batem todas, porque cada tradução divide as frases de um jeito. De 60% para cima, com diferença pequena, a legenda está no tempo.

Sem legenda embutida, a sincronia é feita pelo áudio, com o `ffsubsync`. Leva minutos e não há como medir o resultado.

## Instalar

**Arch, CachyOS, Manjaro:** está no [AUR](https://aur.archlinux.org/packages/iolegenda-bin), já com o `subliminal`.

```sh
yay -S iolegenda-bin   # ou paru -S iolegenda-bin
```

Nas outras, baixe na [página de versões](https://github.com/fabiogomes95/iolegenda/releases/latest):

- **Ubuntu, Debian, Mint:** o arquivo `.deb`, com `sudo apt install ./iolegenda_*.deb`.
- **Outras distribuições:** o `.AppImage`. Dê permissão com `chmod +x` e abra.

Fora do AUR, instale também os programas que o app usa para buscar e sincronizar:

```sh
pipx install subliminal
pipx install ffsubsync   # só para vídeos sem legenda embutida; usa o ffmpeg
```

### Compilar

Precisa de Rust, Node com `pnpm` e das [dependências do Tauri 2](https://v2.tauri.app/start/prerequisites/).

```sh
./scripts/instalar.sh
```

Instala só para o seu usuário e cria o atalho no menu.

## Desenvolver

```sh
pnpm install
pnpm app
```

Antes de cada commit:

```sh
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm typecheck && pnpm build
```

Os testes não usam internet nem vídeos reais. Para medir uma pasta sua, só leitura:

```sh
IOLEGENDA_PASTA=/caminho/dos/videos cargo test --manifest-path src-tauri/Cargo.toml --test fluxo mede -- --ignored --nocapture
```

## Limites

- A busca envia o nome do vídeo aos sites de legendas usados pelo `subliminal`.
- Só MKV e WebM têm as faixas lidas. MP4 e AVI usam o áudio.
- HDR só aparece quando o arquivo o declara no cabeçalho do MKV.
- Um vídeo com corte diferente do da legenda pode ficar certo só em parte. A régua mostra onde.

## Quem faz as legendas

As legendas são feitas por tradutores e equipes de fãs, muitas vezes de graça. O app só muda o tempo das falas e mantém os créditos que vierem no arquivo. Se puder, agradeça a quem traduziu.

## Situação

Em desenvolvimento, só para Linux e só em português. O que mudou em cada versão está no [CHANGELOG](CHANGELOG.md). Achou um problema? Abra uma issue dizendo o que aconteceu e o formato do vídeo. Não anexe vídeos nem legendas.

## Licença

[GPL-3.0](LICENSE). Você pode usar, estudar, mudar e distribuir. Quem distribuir uma versão modificada precisa liberar o código dela também.
