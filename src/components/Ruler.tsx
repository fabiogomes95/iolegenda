import type { CSSProperties } from 'react';
import type { Quality, Slice } from '../lib/backend';
import { percent, seconds } from '../lib/format';

/** Meio segundo é o limite do que ainda conta como no tempo. */
const RANGE = 0.5;

function style(slice: Slice): CSSProperties {
  const drift = Math.max(-RANGE, Math.min(RANGE, slice.drift ?? 0));
  const tone = Math.abs(drift) > 0.3 || (slice.lines >= 5 && slice.matched < 0.4) ? 'var(--warning)' : 'var(--text)';
  return { '--at': 50 - (drift / RANGE) * 42, '--tone': tone } as CSSProperties;
}

export function Ruler({ quality, large = false }: { quality: Quality; large?: boolean }) {
  const label = `${percent(quality.matched)} das falas no tempo, diferença típica de ${seconds(quality.drift)}`;
  return (
    <div className={large ? 'ruler large' : 'ruler'} role="img" aria-label={label} title={label}>
      {quality.slices.map((slice, index) => (slice.lines > 0 && slice.drift !== null ? <i key={index} style={style(slice)} /> : <span key={index} style={{ flex: 1 }} />))}
    </div>
  );
}
