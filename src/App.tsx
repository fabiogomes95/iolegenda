// Tela principal: a lista de vídeos da pasta e os detalhes do selecionado.
import { AlertTriangle, Captions, FolderOpen, RotateCw, Square } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { Detail } from './components/Detail';
import { EpisodeList } from './components/EpisodeList';
import { ThemeToggle } from './components/ThemeToggle';
import { backend, type Source } from './lib/backend';
import { count } from './lib/format';
import { useLibrary } from './lib/useLibrary';

const icon = { size: 16, strokeWidth: 2 };

export function App() {
  const { startup, folder, episodes, activity, loading, error, busy, load, run, change } = useLibrary();
  const [checked, setChecked] = useState<ReadonlySet<string>>(new Set());
  const [selected, setSelected] = useState<string | null>(null);
  const [stopping, setStopping] = useState(false);
  useEffect(() => { if (!busy) setStopping(false); }, [busy]);

  // Ao abrir uma pasta, já vem marcado o que está sem legenda.
  const list = episodes.map(episode => episode.path).join('\n');
  useEffect(() => {
    setChecked(new Set(episodes.filter(episode => !episode.subtitle && !episode.problem).map(episode => episode.path)));
    setSelected(episodes[0]?.path ?? null);
    // Só quando a lista muda, não a cada legenda gravada.
  }, [list]);

  const current = useMemo(() => episodes.find(episode => episode.path === selected), [episodes, selected]);
  const chosen = episodes.filter(episode => checked.has(episode.path));
  const missing = episodes.filter(episode => !episode.subtitle).length;

  const pickFolder = async () => { const path = await backend.pickFolder(folder); if (path) await load(path); };
  const check = (paths: string[], on: boolean) => setChecked(previous => {
    const next = new Set(previous);
    for (const path of paths) { if (on) next.add(path); else next.delete(path); }
    return next;
  });
  const runOne = (path: string, source: Source) => void run([{ path, source }]);
  const runChosen = async () => {
    const jobs = chosen.map(episode => ({ path: episode.path, source: { kind: 'search', query: episode.query } as const }));
    setChecked(new Set());
    await run(jobs);
  };
  const useFile = async (path: string) => { const file = await backend.pickSubtitle(folder ?? ''); if (file) runOne(path, { kind: 'file', path: file }); };

  const canDownload = startup?.canDownload ?? true;
  const summary = episodes.length === 0 ? 'Nenhum vídeo' : `${count(episodes.length, 'vídeo', 'vídeos')}, ${missing === 0 ? 'todos com legenda' : `${missing} sem legenda`}`;

  if (!folder && !loading) {
    return (
      <main className="blank">
        <h2>Escolha a pasta de uma série ou filme</h2>
        <p className="muted">O io.legenda baixa as legendas em português, acerta o tempo pela legenda que já vem no vídeo e mostra o quanto ficou certo.</p>
        {error && <p className="danger" role="alert">{error}</p>}
        <button type="button" className="button primary" onClick={() => void pickFolder()}><FolderOpen {...icon} />Escolher pasta</button>
      </main>
    );
  }
  return (
    <div className="shell">
      <header className="bar">
        <div className="place"><h1>{folder?.split('/').filter(Boolean).at(-1) ?? 'io.legenda'}</h1><p className="muted">{loading ? 'Lendo a pasta' : summary}</p></div>
        <ThemeToggle />
        <button type="button" className="button" disabled={busy || loading} onClick={() => void pickFolder()}><FolderOpen {...icon} />Trocar pasta</button>
        <button type="button" className="button" disabled={busy || loading || !folder} onClick={() => folder && void load(folder)}><RotateCw {...icon} />Reler</button>
        {busy
          ? <button type="button" className="button stop" disabled={stopping} onClick={() => { setStopping(true); void backend.cancel(); }}><Square {...icon} />{stopping ? 'Cancelando' : 'Cancelar'}</button>
          : <button type="button" className="button primary" disabled={chosen.length === 0 || !canDownload} onClick={() => void runChosen()}><Captions {...icon} />{chosen.length > 0 ? `Legendar selecionados (${chosen.length})` : 'Legendar selecionados'}</button>}
      </header>
      <div>
        {error && <p className="notice danger" role="alert"><AlertTriangle {...icon} />{error}</p>}
        {startup?.historyRecovered && <p className="notice"><AlertTriangle {...icon} className="warning" />O histórico estava ilegível e foi guardado à parte. As mudanças anteriores não podem mais ser desfeitas pelo app.</p>}
        {!canDownload && <p className="notice"><AlertTriangle {...icon} className="warning" /><span>Para baixar legendas, instale o <code>subliminal</code> e abra o app de novo. Sincronizar arquivos já funciona.</span></p>}
      </div>
      {episodes.length === 0
        ? <div className="blank">{loading ? <p className="muted">Lendo os vídeos</p> : <><h2>Não há vídeos nesta pasta</h2><p className="muted">Procurei por MKV, MP4, WebM, M4V e AVI em até três níveis de subpastas.</p></>}</div>
        : (
          <div className="work">
            <EpisodeList episodes={episodes} activity={activity} checked={checked} selected={selected} locked={busy} onCheck={check} onSelect={setSelected} />
            {current && <Detail key={current.path} episode={current} activity={activity.get(current.path)} canDownload={canDownload}
              onRun={source => runOne(current.path, source)} onPickFile={() => void useFile(current.path)}
              onNudge={step => change(current.path, root => backend.nudge(root, current.path, step))}
              onResetNudge={() => change(current.path, root => backend.resetNudge(root, current.path))}
              onUndo={() => change(current.path, root => backend.undo(root, current.path))} />}
          </div>
        )}
    </div>
  );
}
