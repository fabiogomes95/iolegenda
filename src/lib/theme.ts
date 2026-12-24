// Tema claro ou escuro.
import { getCurrentWindow } from '@tauri-apps/api/window';

export type Theme = 'dark' | 'light';
const KEY = 'tema';

export const savedTheme = (): Theme => (localStorage.getItem(KEY) === 'light' ? 'light' : 'dark');

/** Troca as cores da tela e a moldura da janela, e lembra da escolha. */
export function applyTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme;
  localStorage.setItem(KEY, theme);
  getCurrentWindow().setTheme(theme).catch((reason: unknown) => console.warn('A moldura da janela não mudou de tema:', reason));
}
