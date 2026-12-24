// Situação de um vídeo na lista: na fila, em andamento, pronto ou com falha.
import { AlertTriangle, Check, CircleDashed, CircleSlash, Clock, Ear, LoaderCircle, X } from 'lucide-react';
import type { ReactNode } from 'react';
import type { Episode, Stage } from '../lib/backend';
import { count, signed, verdict } from '../lib/format';
import type { Activity } from '../lib/useLibrary';
import { Mono } from './Mono';

const STAGES: Record<Stage, string> = { waiting: 'Na fila', downloading: 'Baixando', aligning: 'Alinhando', listening: 'Ouvindo o áudio, leva minutos' };

function moved(activity: Extract<Activity, { kind: 'done' }>): ReactNode {
  if (activity.offset === null) return 'Sincronizada pelo áudio';
  const shift = Math.abs(activity.offset) < 0.005 ? 'Já estava no tempo' : <>Ajustada em <Mono>{signed(activity.offset)}</Mono></>;
  return <>{shift}{activity.rescaled && ' e na velocidade'}</>;
}

function Line({ tone, icon, children }: { tone?: string; icon: ReactNode; children: ReactNode }) {
  return <p className={`line ${tone ?? ''}`}>{icon}<span>{children}</span></p>;
}

export function State({ episode, activity }: { episode: Episode; activity: Activity | undefined }) {
  const size = { size: 15, strokeWidth: 2 };
  if (activity?.kind === 'busy' && activity.stage === 'waiting') return <div className="state"><Line tone="muted" icon={<Clock {...size} />}>{STAGES.waiting}</Line></div>;
  if (activity?.kind === 'busy') return <div className="state"><Line icon={<LoaderCircle {...size} className="spin" />}>{STAGES[activity.stage]}</Line></div>;
  if (activity?.kind === 'failed') return <div className="state" title={activity.message}><Line tone="danger" icon={<X {...size} />}>Não deu certo</Line><p>{activity.message}</p></div>;
  if (activity?.kind === 'cancelled' && !episode.subtitle) return <div className="state"><Line tone="muted" icon={<CircleSlash {...size} />}>Cancelado</Line></div>;
  if (episode.problem) return <div className="state" title={episode.problem}><Line tone="danger" icon={<X {...size} />}>Vídeo ilegível</Line><p>{episode.problem}</p></div>;
  if (!episode.subtitle) return <div className="state"><Line icon={<CircleDashed {...size} />}>Sem legenda</Line></div>;
  const detail = activity?.kind === 'done' ? moved(activity) : <Mono>{count(episode.subtitle.lines, 'fala', 'falas')}</Mono>;
  const line = {
    good: <Line icon={<Check {...size} className="ok" />}>No tempo</Line>,
    check: <Line tone="warning" icon={<AlertTriangle {...size} />}>Vale conferir</Line>,
    off: <Line tone="danger" icon={<AlertTriangle {...size} />}>Fora do tempo</Line>,
    unknown: <Line icon={<Ear {...size} />}>Sem como medir</Line>,
  }[verdict(episode.subtitle.quality)];
  return <div className="state">{line}<p>{detail}</p></div>;
}
