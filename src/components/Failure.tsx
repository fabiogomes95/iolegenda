// Falha de um vídeo e as alternativas para resolver.
import { Download, ListVideo, LoaderCircle, RotateCw, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { backend, type Alternative, type Alternatives, type Source } from '../lib/backend';

interface Props { message: string; source: Source | undefined; query: string; canDownload: boolean; onRun: (source: Source) => void }

type Search = { kind: 'idle' } | { kind: 'loading' } | { kind: 'ready'; found: Alternatives } | { kind: 'failed'; message: string };

const icon = { size: 15, strokeWidth: 2 };
const FITS: Record<Alternative['fit'], string> = { release: 'mesmo release', source: 'mesma origem', other: 'outro release' };

/** O motivo inteiro da falha e as saídas. Sem `source`, a falha não veio de uma busca ou sincronia. */
export function Failure({ message, source, query, canDownload, onRun }: Props) {
  const [search, setSearch] = useState<Search>({ kind: 'idle' });
  const pending = useRef(false);

  // Trocar de vídeo no meio da busca não deixa o programa rodando à toa.
  useEffect(() => () => { if (pending.current) void backend.cancelAlternatives(); }, []);

  const find = async () => {
    setSearch({ kind: 'loading' });
    pending.current = true;
    try {
      const found = await backend.alternatives(query);
      if (pending.current) setSearch({ kind: 'ready', found });
    } catch (reason) {
      if (pending.current) setSearch({ kind: 'failed', message: String(reason) });
    } finally {
      pending.current = false;
    }
  };
  const giveUp = () => { pending.current = false; setSearch({ kind: 'idle' }); void backend.cancelAlternatives(); };

  return (
    <section className="stack">
      <p className="danger message" role="alert">{message}</p>
      {source && (
        <div className="stack">
          <button type="button" className="button" onClick={() => onRun(source)}><RotateCw {...icon} />Tentar novamente</button>
          {search.kind === 'loading'
            ? <button type="button" className="button" onClick={giveUp}><X {...icon} />Parar a busca</button>
            : <button type="button" className="button" disabled={!canDownload || !query} onClick={() => void find()}><ListVideo {...icon} />Escolher outra legenda</button>}
        </div>
      )}
      <div aria-live="polite">
        {search.kind === 'loading' && <p className="line muted"><LoaderCircle {...icon} className="spin" />Procurando em todas as fontes</p>}
        {search.kind === 'failed' && <p className="danger message">{search.message}</p>}
        {search.kind === 'ready' && (
          <>
            {search.found.items.length === 0 && <p className="muted">Nenhuma legenda em português para “{query}”. Mude o nome da busca abaixo e procure de novo.</p>}
            <ul className="choices">
              {search.found.items.map(item => (
                <li key={`${item.provider} ${item.id}`}>
                  <button type="button" onClick={() => onRun({ kind: 'chosen', query, provider: item.provider, id: item.id })}>
                    <span><strong>{item.release}</strong><span className="muted">{item.provider}, português (BR), {FITS[item.fit]}</span></span>
                    <Download {...icon} aria-hidden />
                  </button>
                </li>
              ))}
            </ul>
            {search.found.silent.length > 0 && <p className="muted hint">Sem resposta: {search.found.silent.join(', ')}.</p>}
          </>
        )}
      </div>
    </section>
  );
}
