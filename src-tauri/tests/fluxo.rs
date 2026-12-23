//! O caminho completo com um MKV mínimo e programas externos de mentira.
#![allow(clippy::expect_used)] // Nos testes, parar com a mensagem é o que se quer.

use legendario::core::error::Error;
use legendario::core::history::History;
use legendario::core::service::{Service, Source, Stage};
use legendario::core::tools::Tools;
use legendario::core::{library, srt};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn element(id: &[u8], body: &[u8]) -> Vec<u8> {
    let mut bytes = id.to_vec();
    bytes.extend((body.len() as u64 | 1 << 56).to_be_bytes());
    bytes.extend(body);
    bytes
}

fn number(id: &[u8], value: u64) -> Vec<u8> { element(id, &value.to_be_bytes()) }

/// Um vídeo com uma legenda PGS em português; o índice fica no fim, como nos arquivos reais.
fn matroska(starts: &[f64], with_subtitle: bool) -> Vec<u8> {
    let info = element(&[0x15, 0x49, 0xA9, 0x66], &[number(&[0x2A, 0xD7, 0xB1], 1_000_000), element(&[0x44, 0x89], &3_000_000f64.to_be_bytes())].concat());
    let video = element(&[0xAE], &[number(&[0xD7], 1), number(&[0x83], 1), element(&[0x86], b"V_MPEGH/ISO/HEVC"),
        element(&[0xE0], &[number(&[0xB0], 3840), element(&[0x55, 0xB0], &number(&[0x55, 0xBA], 16))].concat())].concat());
    let subtitle = element(&[0xAE], &[number(&[0xD7], 5), number(&[0x83], 17), element(&[0x86], b"S_HDMV/PGS"), element(&[0x22, 0xB5, 0x9C], b"por")].concat());
    let tracks = element(&[0x16, 0x54, 0xAE, 0x6B], &if with_subtitle { [video, subtitle].concat() } else { video });
    let cluster = element(&[0x1F, 0x43, 0xB6, 0x75], &[0; 5000]);
    let points: Vec<u8> = starts.iter().flat_map(|start| [*start, start + 1.1]).flat_map(|time| {
        element(&[0xBB], &[number(&[0xB3], (time * 1000.0) as u64), element(&[0xB7], &number(&[0xF7], 5))].concat())
    }).collect();
    let cues = element(&[0x1C, 0x53, 0xBB, 0x6B], &points);
    let seek = |at: u64| element(&[0x11, 0x4D, 0x9B, 0x74], &element(&[0x4D, 0xBB], &[element(&[0x53, 0xAB], &[0x1C, 0x53, 0xBB, 0x6B]), number(&[0x53, 0xAC], at)].concat()));
    let at = (seek(0).len() + info.len() + tracks.len() + cluster.len()) as u64;
    let segment = element(&[0x18, 0x53, 0x80, 0x67], &[seek(at), info, tracks, cluster, cues].concat());
    [element(&[0x1A, 0x45, 0xDF, 0xA3], &[]), segment].concat()
}

fn starts() -> Vec<f64> {
    let mut time = 30.0;
    (0..300u32).map(|i| { time += 2.0 + f64::from(i * i % 47) / 7.0; time }).collect()
}

fn subtitle(starts: &[f64], shift: f64) -> String {
    srt::write(&starts.iter().enumerate().map(|(i, start)| {
        let at = ((start + shift) * 1000.0) as i64;
        srt::Cue { start: at, end: at + 1000, text: format!("Fala {i}") }
    }).collect::<Vec<_>>())
}

struct Bench { _folder: tempfile::TempDir, root: PathBuf, video: PathBuf, service: Service }

fn script(path: &Path, body: &str) -> PathBuf {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).expect("script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("permissão");
    path.to_owned()
}

fn bench(video: &[u8], online: &str, download: &str, listen: &str) -> Bench {
    let folder = tempfile::tempdir().expect("pasta");
    let root = folder.path().join("Dark/season 1");
    fs::create_dir_all(&root).expect("pasta");
    let path = root.join("s01e01.mkv");
    fs::write(&path, video).expect("vídeo");
    fs::write(folder.path().join("online.srt"), online).expect("srt");
    let home = folder.path().display();
    let tools = Tools {
        subliminal: Some(script(&folder.path().join("subliminal"), &download.replace("HOME", &home.to_string()))),
        ffsubsync: Some(script(&folder.path().join("ffsubsync"), listen)),
    };
    let history = History::open(folder.path().join("historico")).expect("histórico");
    Bench { root, video: path, service: Service::new(tools, history), _folder: folder }
}

/// Falha se o app deixar de pedir português ou mudar o nome buscado.
const DOWNLOAD: &str = r#"[ "$3" = pt-BR ] && [ "$9" = "Dark S01E01.mkv" ] || exit 9; cp "HOME/online.srt" "$7/achada.pt-BR.srt""#;

fn search() -> Source { Source::Search { query: "Dark S01E01".into() } }

#[tokio::test]
async fn baixa_alinha_grava_e_desfaz() {
    let bench = bench(&matroska(&starts(), true), &subtitle(&starts(), -7.3), DOWNLOAD, "exit 1");
    let before = bench.service.inspect(&bench.root, &bench.video).await.expect("lê");
    assert_eq!((before.video.as_str(), before.embedded.as_slice(), before.query.as_str()), ("4K HDR10", &["em imagem".to_owned()][..], "Dark S01E01"));
    assert!(before.subtitle.is_none() && before.has_reference);

    let stages = Mutex::new(Vec::new());
    let outcome = bench.service.process(&bench.root, &bench.video, search(), |stage| stages.lock().expect("etapas").push(stage)).await.expect("processa");
    assert_eq!(*stages.lock().expect("etapas"), [Stage::Downloading, Stage::Aligning]);
    assert!((outcome.offset.expect("deslocamento") - 7.3).abs() < 0.02, "{:?} {:?}", outcome.offset, outcome.episode.subtitle.as_ref().map(|s| s.quality.as_ref().map(|q| (q.matched, q.drift))));
    let quality = outcome.episode.subtitle.and_then(|subtitle| subtitle.quality).expect("medida");
    assert!(quality.matched > 0.99 && quality.drift < 0.02);

    let target = bench.root.join("s01e01.pt-BR.srt");
    assert_eq!(fs::metadata(&target).expect("legenda").permissions().mode() & 0o777, 0o644);
    let nudged = bench.service.nudge(&bench.root, &bench.video, 250).await.expect("ajusta");
    assert!((nudged.subtitle.and_then(|s| s.quality).expect("medida").drift - 0.25).abs() < 0.02);
    bench.service.undo(&bench.root, &bench.video).await.expect("desfaz");
    let after = bench.service.undo(&bench.root, &bench.video).await.expect("desfaz");
    assert!(!target.exists() && !after.can_undo);
}

#[tokio::test]
async fn legenda_de_outro_episodio_nao_e_gravada() {
    let other: Vec<f64> = starts().iter().enumerate().map(|(i, _)| 25.0 + i as f64 * 5.17).collect();
    let bench = bench(&matroska(&starts(), true), &subtitle(&other, 0.0), DOWNLOAD, "exit 1");
    let result = bench.service.process(&bench.root, &bench.video, search(), |_| {}).await;
    assert!(matches!(result, Err(Error::Mismatch(_))), "{result:?}");
    assert!(library::sidecar(&bench.video).is_none());
}

#[tokio::test]
async fn sem_resultado_na_busca_vira_aviso_claro() {
    let bench = bench(&matroska(&starts(), true), "", "exit 0", "exit 1");
    assert!(matches!(bench.service.process(&bench.root, &bench.video, search(), |_| {}).await, Err(Error::NotFound(_))));
}

#[tokio::test]
async fn sem_legenda_embutida_usa_o_audio() {
    let bench = bench(&matroska(&[], false), &subtitle(&starts(), 0.0), DOWNLOAD, r#"cp "$3" "$5""#);
    let outcome = bench.service.process(&bench.root, &bench.video, search(), |_| {}).await.expect("processa");
    assert!(outcome.offset.is_none() && outcome.episode.subtitle.expect("legenda").quality.is_none());
}

#[tokio::test]
async fn sincroniza_no_lugar_a_legenda_que_ja_existe() {
    let bench = bench(&matroska(&starts(), true), "", "exit 1", "exit 1");
    let existing = bench.root.join("s01e01.srt");
    fs::write(&existing, subtitle(&starts(), 12.0)).expect("legenda");
    let outcome = bench.service.process(&bench.root, &bench.video, Source::Existing, |_| {}).await.expect("processa");
    assert!((outcome.offset.expect("deslocamento") + 12.0).abs() < 0.02);
    assert_eq!(outcome.episode.subtitle.expect("legenda").name, "s01e01.srt");
    assert!(!bench.root.join("s01e01.pt-BR.srt").exists());
}

#[tokio::test]
async fn cancelar_interrompe_o_download() {
    let bench = Arc::new(bench(&matroska(&starts(), true), "", "exec sleep 30", "exit 1"));
    let started = Arc::new(tokio::sync::Notify::new());
    let task = tokio::spawn({
        let (bench, started) = (Arc::clone(&bench), Arc::clone(&started));
        async move { bench.service.process(&bench.root, &bench.video, search(), |_| started.notify_one()).await.map(|_| ()) }
    });
    started.notified().await;
    bench.service.cancel();
    let result = tokio::time::timeout(std::time::Duration::from_secs(5), task).await.expect("parou logo").expect("tarefa");
    assert!(matches!(result, Err(Error::Cancelled)));
}

#[test]
fn arquivo_cortado_ou_estranho_nao_derruba() {
    let whole = matroska(&starts(), true);
    for length in (0..whole.len()).step_by(97) { let _ = legendario::core::mkv::read(&mut std::io::Cursor::new(&whole[..length])); }
    assert!(legendario::core::mkv::read(&mut std::io::Cursor::new(b"RIFF nada disso")).is_err());
}

/// Mede arquivos de verdade, só leitura:
/// `LEGENDARIO_PASTA=/videos cargo test --test fluxo -- --ignored --nocapture`
/// Com `LEGENDARIO_ORIGINAIS`, alinha também `<nome do vídeo>.srt` dessa pasta.
#[test]
#[ignore = "precisa de vídeos reais"]
fn mede_pasta_real() {
    let root = PathBuf::from(std::env::var_os("LEGENDARIO_PASTA").expect("LEGENDARIO_PASTA"));
    for video in library::videos(&root).expect("lista") {
        let began = std::time::Instant::now();
        let episode = library::inspect(&root, &video);
        let quality = episode.subtitle.as_ref().and_then(|subtitle| subtitle.quality.as_ref());
        println!("{} | {} | {:?} | pt {:?} de {} | ref {} | {:?} | {:?} | {} ms", episode.query, episode.video, episode.audio, episode.embedded, episode.embedded_total,
            episode.has_reference, quality.map(|q| ((q.matched * 100.0) as u32, (q.drift * 1000.0) as u32)), episode.problem, began.elapsed().as_millis());
        let Some(folder) = std::env::var_os("LEGENDARIO_ORIGINAIS") else { continue };
        let original = Path::new(&folder).join(video.file_name().expect("nome")).with_extension("srt");
        let Ok(bytes) = fs::read(original) else { continue };
        let references = library::references(&library::read_media(&video).expect("lê").expect("mkv"));
        let fit = library::best_fit(&srt::onsets(&srt::parse(&srt::decode(&bytes)).expect("srt")), &references).expect("alinha");
        println!("    alinhado: {:+.3} s, escala {:.4}, bate {:.0}%, típica {:.0} ms", fit.offset, fit.scale, fit.quality.matched * 100.0, fit.quality.drift * 1000.0);
    }
}

/// Baixa de verdade para o vídeo em `LEGENDARIO_VIDEO` e grava ao lado dele. Use um link simbólico numa pasta temporária.
#[tokio::test]
#[ignore = "usa a internet e um vídeo real"]
async fn baixa_de_verdade() {
    let video = PathBuf::from(std::env::var_os("LEGENDARIO_VIDEO").expect("LEGENDARIO_VIDEO"));
    let folder = tempfile::tempdir().expect("pasta");
    let service = Service::new(Tools::locate(), History::open(folder.path().into()).expect("histórico"));
    let root = video.parent().expect("pasta");
    let query = library::inspect(root, &video).query;
    let outcome = service.process(root, &video, Source::Search { query }, |stage| println!("{stage:?}")).await.expect("processa");
    let subtitle = outcome.episode.subtitle.expect("legenda");
    println!("{} falas, {:?} s, bate {:?}", subtitle.lines, outcome.offset, subtitle.quality.map(|quality| quality.matched));
}
