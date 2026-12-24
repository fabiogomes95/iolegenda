//! Ponte entre a interface e o core: os comandos que a tela pode chamar.
pub mod core;

use crate::core::error::{Error, Result};
use crate::core::history::History;
use crate::core::library::{self, Episode};
use crate::core::rename;
use crate::core::service::{Outcome, Service, Source, Stage};
use crate::core::tools::{Alternatives, Tools};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::task::JoinSet;

type App = Arc<Service>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Startup { folder: Option<PathBuf>, can_download: bool, can_listen: bool, history_recovered: bool }

#[derive(Deserialize)]
struct Job { path: PathBuf, source: Source }

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Progress {
    Stage { path: PathBuf, stage: Stage },
    Done { path: PathBuf, outcome: Box<Outcome> },
    Failed { path: PathBuf, message: String },
    /// Parar foi escolha de quem usa; não é falha.
    Cancelled { path: PathBuf },
}

fn remembered(app: &AppHandle) -> Option<PathBuf> { Some(app.path().app_data_dir().ok()?.join("ultima-pasta")) }

#[tauri::command]
fn startup(app: AppHandle, service: State<'_, App>) -> Startup {
    let folder = remembered(&app).and_then(|file| std::fs::read_to_string(file).ok()).map(PathBuf::from).filter(|folder| folder.is_dir());
    Startup { folder, can_download: service.tools().subliminal.is_some(), can_listen: service.tools().ffsubsync.is_some(), history_recovered: service.history_recovered() }
}

#[tauri::command]
async fn open_folder(app: AppHandle, service: State<'_, App>, folder: PathBuf) -> Result<Vec<Episode>> {
    let root = folder.clone();
    let videos = tokio::task::spawn_blocking(move || library::videos(&root)).await??;
    let mut episodes = Vec::with_capacity(videos.len());
    // Um por vez: em HD, ler vários arquivos juntos é mais lento.
    for video in videos { episodes.push(service.inspect(&folder, &video).await?); }
    if let Some(file) = remembered(&app) {
        // Só serve para reabrir na mesma pasta; falhar aqui não pode esconder os vídeos já lidos.
        if let Err(error) = std::fs::write(file, folder.to_string_lossy().as_bytes()) { eprintln!("a última pasta não foi lembrada: {error}"); }
    }
    Ok(episodes)
}

#[tauri::command]
async fn process(app: AppHandle, service: State<'_, App>, folder: PathBuf, jobs: Vec<Job>) -> Result<()> {
    let mut tasks = JoinSet::new();
    for Job { path, source } in jobs {
        let (app, service, folder) = (app.clone(), Arc::clone(&service), folder.clone());
        tasks.spawn(async move {
            let send = |progress: Progress| { if let Err(error) = app.emit("progress", progress) { eprintln!("aviso não entregue: {error}"); } };
            send(Progress::Stage { path: path.clone(), stage: Stage::Waiting });
            let result = service.process(&folder, &path, source, |stage| send(Progress::Stage { path: path.clone(), stage })).await;
            send(match result {
                Ok(outcome) => Progress::Done { path: path.clone(), outcome: Box::new(outcome) },
                Err(Error::Cancelled) => Progress::Cancelled { path: path.clone() },
                Err(error) => Progress::Failed { path: path.clone(), message: error.to_string() },
            });
        });
    }
    // Esperar todas: sair na primeira que quebrar interromperia as outras no meio.
    let mut result = Ok(());
    while let Some(task) = tasks.join_next().await { if let Err(error) = task { result = Err(error.into()); } }
    result
}

#[tauri::command]
fn cancel(service: State<'_, App>) { service.cancel(); }

#[tauri::command]
async fn alternatives(service: State<'_, App>, query: String) -> Result<Alternatives> { service.alternatives(&query).await }

#[tauri::command]
fn cancel_alternatives(service: State<'_, App>) { service.cancel_alternatives(); }

#[tauri::command]
async fn reset_nudge(service: State<'_, App>, folder: PathBuf, path: PathBuf) -> Result<Episode> { service.reset_nudge(&folder, &path).await }

#[tauri::command]
async fn nudge(service: State<'_, App>, folder: PathBuf, path: PathBuf, milliseconds: i64) -> Result<Episode> { service.nudge(&folder, &path, milliseconds).await }

#[tauri::command]
async fn undo(service: State<'_, App>, folder: PathBuf, path: PathBuf) -> Result<Episode> { service.undo(&folder, &path).await }

pub fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
    if let Some(Err(error)) = rename::data_folder().map(|data| rename::bring_old_data(&data)) {
        eprintln!("Os dados do nome antigo não foram trazidos: {error}");
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let history = History::open(app.path().app_data_dir()?.join("historico"))?;
            app.manage(Arc::new(Service::new(Tools::locate(), history)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![startup, open_folder, process, cancel, alternatives, cancel_alternatives, nudge, reset_nudge, undo])
        .run(tauri::generate_context!())?;
    Ok(())
}
