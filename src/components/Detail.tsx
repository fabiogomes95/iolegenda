// Detalhes de um vídeo: faixas, legenda atual, qualidade da sincronia e ações.
import { Download, FileText, RefreshCw, Undo2 } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import type { Episode, Source } from '../lib/backend';
import { clock, gigabytes, heading, percent, seconds, signed } from '../lib/format';
import type { Activity } from '../lib/useLibrary';
import { Failure } from './Failure';
import { Mono } from './Mono';
import { Ruler } from './Ruler';

interface Props {
  episode: Episode; activity: Activity | undefined; canDownload: boolean;
  onRun: (source: Source) => void; onPickFile: () => void; 
  onNudge: (milliseconds: number) => Promise<void>; onResetNudge: () => Promise<void>; onUndo: () => Promise<void>;
}

const STEPS = [-500, -100, 100, 500];
const icon = { size: 15, strokeWidth: 2 };

function embedded(episode: Episode): string {
  if (episode.embeddedTotal === 0) return 'Nenhuma';
  if (episode.embedded.length === 0) return `${episode.embeddedTotal}, nenhuma em português`;
  return `${episode.embeddedTotal}, português ${[...new Set(episode.embedded)].join(' e ')}`;
}

export function Detail({ episode, activity, canDownload, onRun, onPickFile, onNudge, onResetNudge, onUndo }: Props) {
  const [query, setQuery] = useState(episode.query);
  const [saving, setSaving] = useState(false);
  const busy = activity?.kind === 'busy' || saving;
  const save = async (action: () => Promise<void>) => { setSaving(true); try { await action(); } finally { setSaving(false); } };
  const { subtitle } = episode;
  const { title, code } = heading(episode);
  const facts: [string, ReactNode][] = [
    ['Arquivo', <><Mono>{gigabytes(episode.bytes)}</Mono>{episode.video && `, ${episode.video}`}</>],
    ['Áudio', episode.audio.slice(0, 3).join('\n')],
    ['Embutidas', episode.problem ? '' : embedded(episode)],
  ];

  return (
    <aside className="detail" aria-label="Detalhes do vídeo">
      <section>
        <h2>{title}{code && <>, <Mono>{code}</Mono></>}</h2>
        <dl className="facts">{facts.filter(([, value]) => value).map(([name, value]) => <div key={name} style={{ display: 'contents' }}><dt>{name}</dt><dd style={{ whiteSpace: 'pre-line' }}>{value}</dd></div>)}</dl>
      </section>

      {activity?.kind === 'failed' && <Failure message={activity.message} source={activity.source} query={query.trim()} canDownload={canDownload} onRun={onRun} />}

      {subtitle && (
        <section>
          <h3>Sincronia</h3>
          {subtitle.quality ? (
            <>
              <p className="muted">{percent(subtitle.quality.matched)} das falas no tempo, diferença típica de {seconds(subtitle.quality.drift)}</p>
              <Ruler quality={subtitle.quality} large />
              <div className="scale"><span>Início</span><span>Fim</span></div>
              <p className="muted hint">Acima da linha, a legenda entra adiantada; abaixo, atrasada.</p>
            </>
          ) : <p className="muted">{episode.hasReference ? 'A legenda tem poucas falas para medir.' : 'O vídeo não traz legenda para comparar.'} Confira pelas falas abaixo.</p>}
        </section>
      )}

      {subtitle && (
        <section>
          <h3>Confira no player</h3>
          <ul className="samples">{subtitle.samples.map(sample => <li key={sample.at}><time><Mono>{clock(sample.at)}</Mono></time><span>{sample.text}</span></li>)}</ul>
        </section>
      )}

      {subtitle && (
        <section>
          <h3>Ajuste fino, em segundos</h3>
          <p className="muted">Menos faz a legenda entrar antes.</p>
          <div className="current">
            <span aria-live="polite">Atual: <Mono>{signed(episode.nudged / 1000)}</Mono></span>
            <button type="button" className="link" disabled={busy || episode.nudged === 0} onClick={() => void save(onResetNudge)}>Zerar</button>
          </div>
          <div className="nudge">
            {STEPS.map(step => (
              <button key={step} type="button" className="button" disabled={busy} onClick={() => void save(() => onNudge(step))}>
                {step < 0 ? '−' : '+'}{(Math.abs(step) / 1000).toLocaleString('pt-BR')}
              </button>
            ))}
          </div>
        </section>
      )}

      <section className="stack">
        <form className="stack" onSubmit={event => { event.preventDefault(); if (query.trim()) onRun({ kind: 'search', query: query.trim() }); }}>
          <label className="field"><h3 style={{ margin: 0 }}>Nome para a busca</h3><input value={query} spellCheck={false} placeholder="Série S01E01" onChange={event => setQuery(event.target.value)} /></label>
          <button type="submit" className="button" disabled={busy || !canDownload || !query.trim()}><Download {...icon} />Baixar com este nome</button>
        </form>
        <div className="actions">
          <button type="button" className="button" disabled={busy} onClick={onPickFile}><FileText {...icon} />Usar arquivo</button>
          <button type="button" className="button" disabled={busy || !subtitle} onClick={() => onRun({ kind: 'existing' })}><RefreshCw {...icon} />Sincronizar</button>
          {episode.canUndo && <button type="button" className="button wide" disabled={busy} onClick={() => void save(onUndo)}><Undo2 {...icon} />Desfazer a última mudança</button>}
        </div>
      </section>
    </aside>
  );
}
