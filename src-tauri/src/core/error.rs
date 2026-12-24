//! Os erros do app, com a mensagem que aparece para quem usa.
use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Não deu para ler ou gravar o arquivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("Este arquivo não é um MKV válido ou está incompleto.")]
    NotMatroska,
    #[error("A legenda está vazia ou não é um SRT.")]
    BadSubtitle,
    #[error("O programa {0} não está instalado.")]
    MissingTool(&'static str),
    #[error("{0} demorou demais e foi interrompido.")]
    Timeout(&'static str),
    #[error("Nenhuma legenda encontrada para “{0}”. Ajuste o nome da busca e tente de novo.")]
    NotFound(String),
    #[error("Nenhuma legenda encontrada para “{query}”, mas estas fontes não responderam: {sources}. Verifique a internet e tente de novo.")]
    SourcesDown { query: String, sources: String },
    #[error("A busca de legendas falhou: {0}")]
    Search(String),
    #[error("Não achei a biblioteca do subliminal para listar as opções. Reinstale o subliminal com pipx.")]
    NoLibrary,
    #[error("A legenda tem só {0} falas, pouco para conferir com este vídeo. Nada foi salvo.")]
    TooShort(usize),
    #[error("A legenda baixada não bate com este vídeo ({0}% das falas). Nada foi salvo.")]
    Mismatch(u8),
    #[error("Não consegui sincronizar pelo áudio: {0}")]
    AudioSync(String),
    #[error("Cancelado.")]
    Cancelled,
    #[error("A legenda mudou fora do app depois disso. Desfazer apagaria essa mudança.")]
    ChangedOutside,
    #[error("Não há nada para desfazer neste vídeo.")]
    NothingToUndo,
    #[error("Este vídeo ainda não tem legenda.")]
    NoSubtitle,
    #[error("O histórico do app está ilegível: {0}")]
    History(#[from] serde_json::Error),
    #[error("Uma tarefa interna falhou: {0}")]
    Task(#[from] tokio::task::JoinError),
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
