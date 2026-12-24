// Tipos e chamadas do core. É o único arquivo da interface que fala com o Rust.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';

export interface Slice { lines: number; matched: number; drift: number | null; off: boolean }
export interface Quality { matched: number; drift: number; uneven: boolean; slices: Slice[] }
export interface Subtitle { name: string; lines: number; quality: Quality | null; samples: { at: number; text: string }[] }
export interface Episode {
  path: string; name: string; folder: string; query: string; bytes: number; seconds: number; video: string;
  audio: string[]; embedded: string[]; embeddedTotal: number; hasReference: boolean;
  subtitle: Subtitle | null; canUndo: boolean; nudged: number; problem: string | null;
}
export type Stage = 'waiting' | 'downloading' | 'aligning' | 'listening';
export type Source = { kind: 'search'; query: string } | { kind: 'chosen'; query: string; provider: string; id: string } | { kind: 'existing' } | { kind: 'file'; path: string };
export interface Alternative { provider: string; id: string; release: string; fit: 'release' | 'source' | 'other' }
export interface Alternatives { items: Alternative[]; silent: string[] }
export interface Job { path: string; source: Source }
export interface Outcome { episode: Episode; offset: number | null; rescaled: boolean }
export type Progress =
  | { kind: 'stage'; path: string; stage: Stage }
  | { kind: 'done'; path: string; outcome: Outcome }
  | { kind: 'failed'; path: string; message: string }
  | { kind: 'cancelled'; path: string };
export interface Startup { folder: string | null; canDownload: boolean; canListen: boolean; historyRecovered: boolean }

export const backend = {
  startup: () => invoke<Startup>('startup'),
  openFolder: (folder: string) => invoke<Episode[]>('open_folder', { folder }),
  process: (folder: string, jobs: Job[]) => invoke<void>('process', { folder, jobs }),
  cancel: () => invoke<void>('cancel'),
  nudge: (folder: string, path: string, milliseconds: number) => invoke<Episode>('nudge', { folder, path, milliseconds }),
  resetNudge: (folder: string, path: string) => invoke<Episode>('reset_nudge', { folder, path }),
  alternatives: (query: string) => invoke<Alternatives>('alternatives', { query }),
  cancelAlternatives: () => invoke<void>('cancel_alternatives'),
  undo: (folder: string, path: string) => invoke<Episode>('undo', { folder, path }),
  onProgress: (handle: (progress: Progress) => void) => listen<Progress>('progress', event => handle(event.payload)),
  pickFolder: (current: string | null) => open({ directory: true, title: 'Pasta com os vídeos', ...(current ? { defaultPath: current } : {}) }),
  pickSubtitle: (folder: string) => open({ title: 'Legenda SRT', defaultPath: folder, filters: [{ name: 'Legenda SRT', extensions: ['srt'] }] }),
};
