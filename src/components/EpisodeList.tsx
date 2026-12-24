// Tabela dos vídeos da pasta, com a marcação dos que serão processados.
import { Fragment } from 'react';
import type { Episode } from '../lib/backend';
import { heading, minutes } from '../lib/format';
import type { Activity } from '../lib/useLibrary';
import { Mono } from './Mono';
import { Ruler } from './Ruler';
import { State } from './State';

interface Props {
  episodes: Episode[]; activity: ReadonlyMap<string, Activity>; checked: ReadonlySet<string>; selected: string | null; locked: boolean;
  onCheck: (paths: string[], on: boolean) => void; onSelect: (path: string) => void;
}

export function EpisodeList({ episodes, activity, checked, selected, locked, onCheck, onSelect }: Props) {
  const all = episodes.length > 0 && episodes.every(episode => checked.has(episode.path));
  return (
    <div className="list">
      <table>
        <thead>
          <tr>
            <th scope="col"><input type="checkbox" aria-label="Marcar todos" checked={all} disabled={locked} onChange={event => onCheck(episodes.map(episode => episode.path), event.target.checked)} /></th>
            <th scope="col">Vídeo</th>
            <th scope="col" className="col-state">Legenda em português</th>
            <th scope="col" className="col-ruler">Início ao fim</th>
          </tr>
        </thead>
        <tbody>
          {episodes.map((episode, index) => {
            const { title, code } = heading(episode);
            const facts = [episode.video, episode.audio[0]].filter(Boolean).join(' · ');
            const quality = episode.subtitle?.quality;
            return (
              <Fragment key={episode.path}>
                {episode.folder && episode.folder !== episodes[index - 1]?.folder && <tr><th colSpan={4} scope="colgroup" title={episode.folder}>{episode.folder}</th></tr>}
                <tr className="item" aria-selected={episode.path === selected} onClick={() => onSelect(episode.path)}>
                  <td onClick={event => event.stopPropagation()}>
                    <input type="checkbox" aria-label={`Marcar ${episode.name}`} checked={checked.has(episode.path)} disabled={locked} onChange={event => onCheck([episode.path], event.target.checked)} />
                  </td>
                  <td>
                    <button type="button" className="title" title={episode.name}>
                      <strong>{code && <><Mono>{code}</Mono> </>}{title}</strong>
                      <span>{episode.seconds > 0 && <Mono>{minutes(episode.seconds)}</Mono>}{episode.seconds > 0 && facts && ' · '}{facts || (episode.seconds > 0 ? '' : episode.name)}</span>
                    </button>
                  </td>
                  <td><State episode={episode} activity={activity.get(episode.path)} /></td>
                  <td>{quality ? <Ruler quality={quality} /> : <div className="ruler-empty" />}</td>
                </tr>
              </Fragment>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
