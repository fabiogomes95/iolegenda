// Régua de sincronia: um traço por trecho do vídeo; fora do centro é fora do tempo.
import type { CSSProperties } from 'react';
import type { Quality, Slice } from '../lib/backend';
import { percent, seconds } from '../lib/format';

/** Meio segundo é o limite do que ainda conta como no tempo. */
const RANGE = 0.5;

function style(slice: Slice): CSSProperties {
  const drift = Math.max(-RANGE, Math.min(RANGE, slice.drift ?? 0));
  const tone = slice.off ? 'var(--warning)' : 'var(--text)';
  return { '--at': 50 - (drift / RANGE) * 42, '--tone': tone } as CSSProperties;
}

export function Ruler({ quality, large = false }: { quality: Quality; large?: boolean }) {
  const label = `${percent(quality.matched)} das falas no tempo, diferença típica de ${seconds(quality.drift)}`;
  return (
    <div className={large ? 'ruler large' : 'ruler'} role="img" aria-label={label} title={label}>
      {quality.slices.map((slice, index) => (slice.lines > 0 ? <i key={index} className={slice.drift === null ? 'lost' : undefined} style={style(slice)} /> : <span key={index} style={{ flex: 1 }} />))}
    </div>
  );
}
