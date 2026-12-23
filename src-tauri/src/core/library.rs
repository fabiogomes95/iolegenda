//! O que há na pasta: vídeos, faixas e legendas já presentes.

use super::align::{self, Fit, Quality};
use super::error::Result;
use super::mkv::{self, Kind, Media, Track};
use super::tools::LANGUAGE;
use super::{naming, srt};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

const DEPTH: usize = 3;
/// Faixa com menos falas que isto é só de trechos estrangeiros e não serve de referência.
const MIN_LINES: usize = 80;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample { pub at: f64, pub text: String }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtitle { pub name: String, pub lines: usize, pub quality: Option<Quality>, pub samples: Vec<Sample> }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Episode {
    pub path: PathBuf,
    pub name: String,
    pub folder: String,
    pub query: String,
    pub bytes: u64,
    pub seconds: f64,
    pub video: String,
    pub audio: Vec<String>,
    /// Legendas em português dentro do vídeo.
    pub embedded: Vec<String>,
    pub embedded_total: usize,
    pub has_reference: bool,
    pub subtitle: Option<Subtitle>,
    pub can_undo: bool,
    pub problem: Option<String>,
}

pub fn videos(root: &Path) -> Result<Vec<PathBuf>> {
    fn walk(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let (path, kind, name) = (entry.path(), entry.file_type()?, entry.file_name().to_string_lossy().to_lowercase());
            if name.starts_with('.') { continue; }
            if kind.is_dir() {
                // Uma subpasta sem permissão não impede de ver o resto.
                if depth > 0 { let _ = walk(&path, depth - 1, found); }
            } else if [".mkv", ".webm", ".mp4", ".m4v", ".avi"].iter().any(|extension| name.ends_with(extension)) && !name.contains("sample") {
                found.push(path);
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(root, DEPTH, &mut found)?;
    found.sort();
    Ok(found)
}

pub fn read_media(video: &Path) -> Result<Option<Media>> {
    let matroska = video.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("mkv") || extension.eq_ignore_ascii_case("webm"));
    if matroska { Ok(Some(mkv::read(&mut fs::File::open(video)?)?)) } else { Ok(None) }
}

fn portuguese(track: &Track) -> bool { matches!(track.language.to_ascii_lowercase().as_str(), "por" | "pob" | "pt" | "pt-br" | "pt-pt") }

/// Tempos de início das falas embutidas. Português primeiro; na falta, inglês; depois o resto.
pub fn references(media: &Media) -> Vec<Vec<f64>> {
    let mut tracks: Vec<(usize, Vec<f64>)> = media.tracks.iter().filter(|track| track.kind == Kind::Subtitle && !track.forced).filter_map(|track| {
        let times = media.cues.get(&track.number)?;
        // Em PGS cada fala indexa dois quadros: o que mostra e o que limpa a tela.
        let starts = if track.codec == "S_HDMV/PGS" && times.len() % 2 == 0 { times.iter().step_by(2).copied().collect() } else { times.clone() };
        let rank = if portuguese(track) { 0 } else if track.language.starts_with("en") { 1 } else { 2 };
        (starts.len() >= MIN_LINES).then_some((rank, starts))
    }).collect();
    let best = tracks.iter().map(|(rank, _)| *rank).min();
    tracks.retain(|(rank, _)| Some(*rank) == best);
    tracks.into_iter().map(|(_, times)| times).take(4).collect()
}

pub fn best_fit(times: &[f64], references: &[Vec<f64>]) -> Option<Fit> {
    references.iter().filter_map(|reference| align::fit(times, reference)).max_by(|a, b| a.quality.matched.total_cmp(&b.quality.matched))
}

fn best_quality(times: &[f64], references: &[Vec<f64>]) -> Option<Quality> {
    references.iter().filter_map(|reference| align::measure(times, reference)).max_by(|a, b| a.matched.total_cmp(&b.matched))
}

/// Legenda externa que os players associam ao vídeo.
pub fn sidecar(video: &Path) -> Option<PathBuf> {
    ["pt-BR.srt", "pt-br.srt", "pt.srt", "por.srt", "srt"].iter().map(|extension| video.with_extension(extension)).find(|path| path.is_file())
}

pub fn target(video: &Path) -> PathBuf { video.with_extension(format!("{LANGUAGE}.srt")) }

fn language(code: &str) -> &str {
    match code.split('-').next().unwrap_or(code) {
        "por" | "pob" | "pt" => "português", "eng" | "en" => "inglês", "spa" | "es" => "espanhol", "jpn" | "ja" => "japonês",
        "ita" | "it" => "italiano", "fre" | "fra" | "fr" => "francês", "ger" | "deu" | "de" => "alemão", "kor" | "ko" => "coreano",
        "und" => "idioma não informado", _ => code,
    }
}

fn audio(track: &Track) -> String {
    let atmos = if track.name.to_lowercase().contains("atmos") { " Atmos" } else { "" };
    let codec = match track.codec.as_str() {
        "A_TRUEHD" => "TrueHD", "A_AC3" => "AC3", "A_EAC3" => "E-AC3", "A_DTS" => "DTS", "A_FLAC" => "FLAC", "A_OPUS" => "Opus",
        codec if codec.starts_with("A_AAC") => "AAC", codec if codec.starts_with("A_PCM") => "PCM", codec => codec.trim_start_matches("A_"),
    };
    let channels = match track.channels { 1 => "mono", 2 => "estéreo", 6 => "5.1", 8 => "7.1", _ => "multicanal" };
    format!("{codec}{atmos} {channels}, {}", language(&track.language))
}

fn picture(media: &Media) -> String {
    let Some(track) = media.tracks.iter().find(|track| track.kind == Kind::Video) else { return String::new() };
    let size = match track.width { 3000.. => "4K", 1800.. => "1080p", 1200.. => "720p", _ => "SD" };
    let range = if track.dolby_vision { " Dolby Vision" } else { match track.transfer { 16 => " HDR10", 18 => " HLG", _ => "" } };
    format!("{size}{range}")
}

fn samples(cues: &[srt::Cue]) -> Vec<Sample> {
    [0.12, 0.5, 0.88].iter().filter_map(|part| cues.get((cues.len() as f64 * part) as usize))
        .map(|cue| Sample { at: cue.start as f64 / 1000.0, text: cue.text.replace("<i>", "").replace("</i>", "") }).collect()
}

pub fn inspect(root: &Path, video: &Path) -> Episode {
    let parent = video.parent().unwrap_or(root);
    let folder = parent.strip_prefix(root).ok().filter(|path| !path.as_os_str().is_empty()).map_or_else(String::new, |path| path.to_string_lossy().into_owned());
    let (media, problem) = match read_media(video) { Ok(media) => (media, None), Err(error) => (None, Some(error.to_string())) };
    let references = media.as_ref().map(references).unwrap_or_default();
    let subtitle = sidecar(video).and_then(|path| {
        let cues = srt::parse(&srt::decode(&fs::read(&path).ok()?)).ok()?;
        let name = path.file_name()?.to_string_lossy().into_owned();
        Some(Subtitle { name, lines: cues.len(), quality: best_quality(&srt::onsets(&cues), &references), samples: samples(&cues) })
    });
    let media = media.unwrap_or_default();
    let of = |kind| media.tracks.iter().filter(move |track| track.kind == kind);
    Episode {
        path: video.into(), name: video.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(), folder,
        query: naming::query(video), bytes: fs::metadata(video).map_or(0, |meta| meta.len()), seconds: media.seconds, video: picture(&media),
        audio: of(Kind::Audio).map(audio).collect(),
        embedded: of(Kind::Subtitle).filter(|track| portuguese(track)).map(|track| if track.is_image() { "em imagem" } else { "em texto" }.to_owned()).collect(),
        embedded_total: of(Kind::Subtitle).count(), has_reference: !references.is_empty(), subtitle, can_undo: false, problem,
    }
}
