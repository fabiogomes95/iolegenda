// Textos de tempo, tamanho, porcentagem e contagem.
import type { Episode, Quality } from './backend';

export function clock(seconds: number): string {
  const total = Math.round(seconds);
  const parts = [Math.floor(total / 3600), Math.floor(total / 60) % 60, total % 60].map(value => String(value).padStart(2, '0'));
  return parts.join(':');
}

export const minutes = (seconds: number) => `${Math.round(seconds / 60)} min`;

const decimal = (digits: number) => new Intl.NumberFormat('pt-BR', { minimumFractionDigits: digits, maximumFractionDigits: digits });
export const seconds = (value: number) => `${decimal(2).format(value)} s`;
export const signed = (value: number) => `${Math.abs(value) < 0.005 ? '' : value > 0 ? '+' : '−'}${seconds(Math.abs(value))}`;
export const gigabytes = (bytes: number) => `${decimal(1).format(bytes / 1024 ** 3)} GB`;
export const percent = (part: number) => `${Math.round(part * 100)}%`;
export const count = (value: number, one: string, many: string) => `${value} ${value === 1 ? one : many}`;

/** "Game of Thrones", "S03E07": o que identifica o vídeo sem as etiquetas do arquivo. */
export function heading(episode: Episode): { title: string; code: string | null } {
  const match = /^(.*?) ?(S\d{2}E\d{2,3})\b/.exec(episode.query);
  return match ? { title: match[1] ?? '', code: match[2] ?? null } : { title: episode.query, code: null };
}

export type Verdict = 'good' | 'check' | 'off' | 'unknown';

/**
 * As falas nunca batem todas: cada tradução divide as frases de um jeito. Acima de 60%
 * com diferença pequena, a legenda está no tempo; ao acaso, ficaria perto de 30%.
 * Dois trechos seguidos fora do tempo pedem conferência, mesmo com média boa.
 */
export function verdict(quality: Quality | null): Verdict {
  if (!quality) return 'unknown';
  if (quality.matched >= 0.6 && quality.drift <= 0.25 && !quality.uneven) return 'good';
  return quality.matched >= 0.45 ? 'check' : 'off';
}
