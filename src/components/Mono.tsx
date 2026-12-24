// Texto em fonte monoespaçada.
import type { ReactNode } from 'react';

/** Dado técnico: timecode, deslocamento, tamanho, duração, contagem ou código. */
export function Mono({ children }: { children: ReactNode }) {
  return <span className="mono">{children}</span>;
}
