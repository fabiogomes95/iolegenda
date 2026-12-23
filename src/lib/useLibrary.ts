import { useCallback, useEffect, useState } from 'react';
import { backend, type Episode, type Job, type Outcome, type Stage, type Startup } from './backend';

/** O que aconteceu por último com um vídeo nesta sessão. */
export type Activity =
  | { kind: 'busy'; stage: Stage }
  | { kind: 'failed'; message: string }
  | { kind: 'done'; offset: number | null; rescaled: boolean };

export function useLibrary() {
  const [startup, setStartup] = useState<Startup | null>(null);
  const [folder, setFolder] = useState<string | null>(null);
  const [episodes, setEpisodes] = useState<Episode[]>([]);
  const [activity, setActivity] = useState<ReadonlyMap<string, Activity>>(new Map());
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const mark = useCallback((path: string, value: Activity | null) => setActivity(current => {
    const next = new Map(current);
    if (value) next.set(path, value); else next.delete(path);
    return next;
  }), []);
  const replace = useCallback((episode: Episode) => setEpisodes(list => list.map(item => (item.path === episode.path ? episode : item))), []);

  const load = useCallback(async (path: string) => {
    setLoading(true);
    setError(null);
    try {
      setEpisodes(await backend.openFolder(path));
      setFolder(path);
      setActivity(new Map());
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    let alive = true;
    const finish = ({ episode, offset, rescaled }: Outcome) => { replace(episode); mark(episode.path, { kind: 'done', offset, rescaled }); };
    const subscription = backend.onProgress(progress => {
      if (progress.kind === 'stage') mark(progress.path, { kind: 'busy', stage: progress.stage });
      else if (progress.kind === 'done') finish(progress.outcome);
      else mark(progress.path, { kind: 'failed', message: progress.message });
    });
    backend.startup().then(value => {
      if (!alive) return;
      setStartup(value);
      if (value.folder) void load(value.folder); else setLoading(false);
    }, (reason: unknown) => { setError(String(reason)); setLoading(false); });
    return () => { alive = false; void subscription.then(stop => stop()); };
  }, [load, mark, replace]);

  const run = useCallback(async (jobs: Job[]) => {
    if (!folder || jobs.length === 0) return;
    setError(null);
    for (const job of jobs) mark(job.path, { kind: 'busy', stage: 'waiting' });
    try { await backend.process(folder, jobs); } catch (reason) { setError(String(reason)); }
  }, [folder, mark]);

  /** Mudança imediata num vídeo só: ajuste fino ou desfazer. */
  const change = useCallback(async (path: string, action: (folder: string) => Promise<Episode>) => {
    if (!folder) return;
    try { replace(await action(folder)); mark(path, null); } catch (reason) { mark(path, { kind: 'failed', message: String(reason) }); }
  }, [folder, mark, replace]);

  const busy = [...activity.values()].some(item => item.kind === 'busy');
  return { startup, folder, episodes, activity, loading, error, busy, load, run, change };
}
