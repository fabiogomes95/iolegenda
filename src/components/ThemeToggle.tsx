// Botão que alterna entre tema claro e escuro.
import { Moon, Sun } from 'lucide-react';
import { useState } from 'react';
import { applyTheme, savedTheme } from '../lib/theme';

/** O rótulo diz para qual tema o clique leva. */
export function ThemeToggle() {
  const [theme, setTheme] = useState(savedTheme);
  const next = theme === 'dark' ? 'light' : 'dark';
  const Icon = next === 'light' ? Sun : Moon;
  const label = next === 'light' ? 'Claro' : 'Escuro';
  return (
    <button type="button" className="button" aria-label={`Mudar para o tema ${label.toLowerCase()}`} onClick={() => { applyTheme(next); setTheme(next); }}>
      <Icon size={16} strokeWidth={2} />{label}
    </button>
  );
}
