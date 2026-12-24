//! Junta tudo: obter a legenda, alinhar, conferir e só então gravar.

use super::align;
use super::error::{Error, Result};
use super::history::History;
use super::library::{self, Episode};
use super::srt;
use super::tools::{Alternatives, Tools};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use tokio::sync::{Mutex as AsyncMutex, Semaphore, watch};

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Source { Search { query: String }, Chosen { query: String, provider: String, id: String }, Existing, File { path: PathBuf } }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage { Waiting, Downloading, Aligning, Listening }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub episode: Episode,
    /// Quanto a legenda andou, em segundos. Nulo quando foi pelo áudio.
    pub offset: Option<f64>,
    pub rescaled: bool,
}

pub struct Service {
    tools: Tools,
    history: Mutex<History>,
    cancel: watch::Sender<u64>,
    /// Separado do lote: desistir de uma lista não para os downloads.
    listing: watch::Sender<u64>,
    downloads: Semaphore,
    /// Leitura do vídeo inteiro, pelo áudio: leva minutos.
    disk: Semaphore,
    /// Leitura do índice do MKV, um arquivo por vez. Separada para não esperar pelo áudio.
    index: Semaphore,
    /// Ler, mudar e gravar uma legenda é um passo só; senão cliques seguidos se perdem.
    editing: AsyncMutex<()>,
}

impl Service {
    pub fn new(tools: Tools, history: History) -> Self {
        Self { tools, history: Mutex::new(history), cancel: watch::Sender::new(0), listing: watch::Sender::new(0), downloads: Semaphore::new(3), disk: Semaphore::new(1), index: Semaphore::new(1), editing: AsyncMutex::new(()) }
    }

    pub fn tools(&self) -> &Tools { &self.tools }

    pub fn history_recovered(&self) -> bool { self.history(|history| history.recovered()) }

    pub fn cancel(&self) { self.cancel.send_modify(|count| *count += 1); }

    pub async fn alternatives(&self, query: &str) -> Result<Alternatives> {
        let mut cancel = self.listing.subscribe();
        self.tools.alternatives(query, &mut cancel).await
    }

    pub fn cancel_alternatives(&self) { self.listing.send_modify(|count| *count += 1); }

    fn history<T>(&self, action: impl FnOnce(&mut History) -> T) -> T {
        action(&mut self.history.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub async fn inspect(&self, root: &Path, video: &Path) -> Result<Episode> {
        let (root, path) = (root.to_owned(), video.to_owned());
        let turn = self.index.acquire().await;
        let mut episode = tokio::task::spawn_blocking(move || library::inspect(&root, &path)).await?;
        drop(turn);
        (episode.can_undo, episode.nudged) = self.history(|history| (history.can_undo(video), history.nudged(video)));
        Ok(episode)
    }

    pub async fn process(&self, root: &Path, video: &Path, source: Source, report: impl Fn(Stage)) -> Result<Outcome> {
        // Assinar antes de esperar a vez: um cancelamento na fila também vale.
        let mut cancel = self.cancel.subscribe();
        let text = match &source {
            Source::Search { query } => {
                let turn = tokio::select! { turn = self.downloads.acquire() => turn, _ = cancel.changed() => return Err(Error::Cancelled) };
                report(Stage::Downloading);
                let text = self.tools.download(query, &mut cancel).await;
                drop(turn);
                text?
            }
            Source::Chosen { query, provider, id } => {
                let turn = tokio::select! { turn = self.downloads.acquire() => turn, _ = cancel.changed() => return Err(Error::Cancelled) };
                report(Stage::Downloading);
                let text = self.tools.download_chosen(query, provider, id, &mut cancel).await;
                drop(turn);
                text?
            }
            Source::Existing => srt::decode(&tokio::fs::read(library::sidecar(video).ok_or(Error::NoSubtitle)?).await?),
            Source::File { path } => srt::decode(&tokio::fs::read(path).await?),
        };
        let cues = srt::parse(&text)?;
        let turn = tokio::select! { turn = self.index.acquire() => turn, _ = cancel.changed() => return Err(Error::Cancelled) };
        report(Stage::Aligning);
        let (path, times) = (video.to_owned(), srt::onsets(&cues));
        let (has_reference, fit) = tokio::task::spawn_blocking(move || -> Result<_> {
            let references = library::read_media(&path)?.as_ref().map(library::references).unwrap_or_default();
            if !references.is_empty() && times.len() < library::enough(&references) { return Err(Error::TooShort(times.len())); }
            Ok((!references.is_empty(), library::best_fit(&times, &references)))
        }).await??;
        drop(turn);

        let (synced, offset, rescaled) = if has_reference {
            let fit = fit.ok_or(Error::Mismatch(0))?;
            let matched = fit.quality.matched;
            if matched < align::required(cues.len()) { return Err(Error::Mismatch((matched * 100.0) as u8)); }
            (srt::retime(&cues, fit.scale, fit.offset), Some(fit.offset), (fit.scale - 1.0).abs() > 1e-6)
        } else {
            let turn = tokio::select! { turn = self.disk.acquire() => turn, _ = cancel.changed() => return Err(Error::Cancelled) };
            report(Stage::Listening);
            let text = self.tools.sync_by_audio(video, &srt::write(&cues), &mut cancel).await;
            drop(turn);
            (srt::parse(&text?)?, None, false)
        };
        if cancel.has_changed().unwrap_or(false) { return Err(Error::Cancelled); }
        let _editing = self.editing.lock().await;
        self.write(video, &source, &synced)?;
        Ok(Outcome { episode: self.inspect(root, video).await?, offset, rescaled })
    }

    fn write(&self, video: &Path, source: &Source, cues: &[srt::Cue]) -> Result<()> {
        if cues.is_empty() { return Err(Error::BadSubtitle); }
        let target = match source { Source::Existing => library::sidecar(video), _ => None }.unwrap_or_else(|| library::target(video));
        self.history(|history| history.save(video, &target, &srt::write(cues)))
    }

    pub async fn nudge(&self, root: &Path, video: &Path, milliseconds: i64) -> Result<Episode> {
        let _editing = self.editing.lock().await;
        let path = library::sidecar(video).ok_or(Error::NoSubtitle)?;
        let cues = srt::parse(&srt::decode(&tokio::fs::read(&path).await?))?;
        let moved = srt::retime(&cues, 1.0, milliseconds as f64 / 1000.0);
        if moved.is_empty() { return Err(Error::BadSubtitle); }
        self.history(|history| history.save_nudge(video, &path, &srt::write(&moved), milliseconds))?;
        self.inspect(root, video).await
    }

    pub async fn reset_nudge(&self, root: &Path, video: &Path) -> Result<Episode> {
        let _editing = self.editing.lock().await;
        self.history(|history| history.reset_nudge(video))?;
        self.inspect(root, video).await
    }

    pub async fn undo(&self, root: &Path, video: &Path) -> Result<Episode> {
        let _editing = self.editing.lock().await;
        self.history(|history| history.undo(video))?;
        self.inspect(root, video).await
    }
}
