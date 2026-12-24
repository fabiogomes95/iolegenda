"""Lista e baixa legendas pela biblioteca do subliminal, cujo comando só baixa a melhor.

Uso: alternativas.py listar NOME
     alternativas.py baixar NOME FONTE ID SAIDA
Roda com o mesmo Python do subliminal. A resposta de "listar" é um JSON na saída padrão.
"""

import json
import sys

from babelfish import Language
from subliminal import AsyncProviderPool, Video, compute_score, region

LIMIT = 30


def fit(matches):
    if "hash" in matches or "release_group" in matches:
        return "release"
    return "source" if "source" in matches else "other"


def main(action, name, *rest):
    region.configure("dogpile.cache.memory")
    video = Video.fromname(name)
    languages = {Language.fromietf("pt-BR")}
    if action == "listar":
        with AsyncProviderPool() as pool:
            found = pool.list_subtitles(video, languages)
            silent = sorted(set(getattr(pool, "failed_providers", ())) | set(pool.discarded_providers))
        rated = [(compute_score(item, video), item, item.get_matches(video)) for item in found]
        # As fontes devolvem também outras séries com palavras parecidas no nome.
        rated = [entry for entry in rated if entry[2] & {"hash", "series", "title", "imdb_id", "series_imdb_id"}]
        rated.sort(key=lambda entry: -entry[0])
        items = [
            {"provider": item.provider_name, "id": str(item.id), "release": str(getattr(item, "info", "") or item.id), "fit": fit(matches)}
            for _, item, matches in rated[:LIMIT]
        ]
        json.dump({"items": items, "silent": silent}, sys.stdout)
        return
    provider, wanted, output = rest
    with AsyncProviderPool(providers=[provider]) as pool:
        for item in pool.list_subtitles(video, languages):
            if str(item.id) == wanted:
                if not pool.download_subtitle(item) or not item.content:
                    sys.exit("a fonte não entregou o arquivo")
                with open(output, "wb") as file:
                    file.write(item.content)
                return
    sys.exit("a legenda não está mais disponível nesta fonte")


main(*sys.argv[1:])
