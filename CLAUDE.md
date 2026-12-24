# io.legenda

App desktop Linux que baixa e sincroniza legendas pt-BR. Interface em português. Projeto independente do Luma Control.

## Stack
- Tauri 2, Rust com `tokio`; React + TypeScript estrito + Vite + `lucide-react`; `pnpm`.
- `src-tauri/src/core/`: regras, sem importar Tauri. `src-tauri/src/lib.rs`: comandos. `src/`: só interface.

## Regras
- Nunca alterar o vídeo. Só gravar legenda ao lado dele, com troca atômica.
- Guardar o estado anterior antes de toda gravação. Desfazer recusa se o arquivo mudou por fora.
- Legenda abaixo de 45% de falas no tempo não é gravada.
- Nunca afirmar que está sincronizada sem medida. Pelo áudio, dizer que não há como medir.
- Ler só cabeçalho e índice do MKV, um arquivo por vez.
- Sem `unwrap()`, `expect()` ou `panic!` fora de testes. Erros em português, dizendo o que aconteceu.
- Programas externos sempre com tempo limite e cancelamento.
- Git sem caminho pessoal, legenda, vídeo ou nome de arquivo real.

## Visual
- Tema escuro (padrão) e claro, denso, sem card dentro de card, gradiente decorativo ou sombra. Cores só por tokens.
- Amarelo de legenda só na ação principal e na seleção. Alerta só no que exige ação.
- Seguir o `DESIGN.md`.
- Fonte Sofia Sans Semi Condensed; JetBrains Mono só em dado técnico, pelo componente `Mono`. Nada de Inter. Números tabulares. Sem emoji.
- A régua mostra dado real. Nenhum gráfico de enfeite.

## Verificação
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `pnpm typecheck && pnpm build`
- Commits sem coautoria de IA.

## Versões
- Toda mudança que quem usa percebe entra em `Não lançado`, no `CHANGELOG.md`, escrita para quem usa.
- Ao lançar: mover para a versão nova com a data, atualizar os links do fim, subir o número em `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` e `src-tauri/tauri.conf.json`, ensaiar num ramo `lancar-*`, juntar na `main` e enviar a tag `vX.Y.Z`. O GitHub gera os pacotes e publica o Release com o texto do changelog.
- Depois do Release, atualizar o AUR (`ssh://aur@aur.archlinux.org/iolegenda-bin.git`, conta `fabiogsilva95`): `pkgver`, `pkgrel=1`, soma do `.deb` e `.SRCINFO`. Montar e abrir num Arch limpo antes de enviar.
