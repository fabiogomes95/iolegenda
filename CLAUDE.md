# Legendário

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
- Escuro, denso, sem card dentro de card, gradiente decorativo ou sombra. Cores só por tokens.
- Amarelo de legenda só na ação principal e na seleção. Alerta só no que exige ação.
- Fonte Sofia Sans Semi Condensed. Nada de Inter. Números tabulares. Sem emoji.
- A régua mostra dado real. Nenhum gráfico de enfeite.

## Verificação
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `pnpm typecheck && pnpm build`
- Commits sem coautoria de IA.
