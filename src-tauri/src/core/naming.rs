//! Deduz o nome a buscar, porque muito arquivo se chama só "s01e06.mkv".

use std::path::Path;

/// Posição e valores de um "S03E07" (ou "3x07") no texto.
fn episode(text: &str) -> Option<(usize, usize, u32, u32)> {
    let bytes = text.as_bytes();
    let digits = |from: usize| bytes[from..].iter().take(3).take_while(|b| b.is_ascii_digit()).count();
    let number = |from: usize, length: usize| text.get(from..from + length)?.parse().ok();
    (0..bytes.len()).find_map(|i| {
        let boundary = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if !boundary { return None; }
        let (season, separator) = if bytes[i].eq_ignore_ascii_case(&b's') { (i + 1, b'e') } else { (i, b'x') };
        let a = digits(season);
        let middle = season + a;
        if !(1..=2).contains(&a) || !bytes.get(middle)?.eq_ignore_ascii_case(&separator) { return None; }
        let b = digits(middle + 1);
        (b > 0).then_some(())?;
        Some((i, middle + 1 + b, number(season, a)?, number(middle + 1, b)?))
    })
}

/// Onde começa "S03", "Season 3" ou "Temporada 3" no nome de uma pasta.
fn season(folder: &str) -> Option<usize> {
    let lower = folder.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    (0..bytes.len()).find(|&i| {
        let boundary = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        let rest = &bytes[i..];
        let skip = [&b"season"[..], b"temporada", b"s"].into_iter().find(|word| rest.starts_with(word)).map(<[u8]>::len);
        boundary && skip.is_some_and(|skip| rest[skip..].iter().find(|b| !matches!(b, b' ' | b'.' | b'_' | b'-')).is_some_and(u8::is_ascii_digit))
    })
}

fn tidy(text: &str) -> String {
    text.split([' ', '.', '_']).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ").trim_matches(['-', ' ', '[', '(']).to_owned()
}

pub fn query(video: &Path) -> String {
    let stem = video.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let Some((start, end, season_number, number)) = episode(&stem) else { return tidy(&stem) };
    let name = |path: Option<&Path>| path.and_then(Path::file_name).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let parent = video.parent();
    let folder = name(parent);
    let own = tidy(&stem[..start]);
    let title = match season(&folder) {
        Some(at) if !tidy(&folder[..at]).is_empty() => tidy(&folder[..at]),
        Some(_) => tidy(&name(parent.and_then(Path::parent))),
        None if !own.is_empty() => own,
        None => tidy(&folder),
    };
    format!("{title} S{season_number:02}E{number:02} {}", tidy(&stem[end..])).trim().to_owned()
}

/// Palavras comuns em português que não aparecem em inglês, espanhol, italiano ou francês.
/// As sem acento cobrem legendas antigas, digitadas sem ele.
const PORTUGUESE: [&str; 17] = ["não", "nao", "você", "voce", "vocês", "voces", "uma", "é", "isso", "eu", "são", "muito", "ele", "ela", "meu", "minha", "então"];

/// Em português, essas palavras passam de 10% do texto; em outras línguas, quase não aparecem.
pub fn reads_portuguese(text: &str) -> bool {
    let (mut words, mut known) = (0usize, 0usize);
    for word in text.split(|c: char| !c.is_alphabetic()).filter(|word| !word.is_empty()) {
        words += 1;
        if PORTUGUESE.contains(&word.to_lowercase().as_str()) { known += 1; }
    }
    known > 0 && known * 100 >= words * 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usa_a_pasta_quando_o_arquivo_nao_diz_a_serie() {
        for (path, expected) in [
            ("/v/From/season 1/s01e06.mkv", "From S01E06"),
            ("/v/Coroa/A.Coroa.Partida.S03.2160p-GRUPO[site]/grupo-a.coroa.partida.s03e07.2160p.uhd.x265.mkv", "A Coroa Partida S03E07 2160p uhd x265"),
            ("/v/Downloads/Silo.S02E01.1080p.WEB.mkv", "Silo S02E01 1080p WEB"),
            ("/v/Dark/1x03.mkv", "Dark S01E03"),
            ("/v/Filmes/The.Truman.Show.1998.2160p.mkv", "The Truman Show 1998 2160p"),
            ("/v/Séries/Pão é Vida/Temporada 2/s2e10 - Açaí.mkv", "Pão é Vida S02E10 Açaí"),
        ] { assert_eq!(query(Path::new(path)), expected); }
    }

    #[test]
    fn reconhece_portugues_pelo_texto() {
        for text in ["Você demorou.\nEu sei, mas não deu.", "Nao sei o que ele quer com isso.", "A estrada fechou antes da primeira neve. Então vamos a pé, não é longe."] { assert!(reads_portuguese(text), "{text}"); }
        for text in ["You are late.\nI know, but we have to do it, um, now.", "No sé lo que quiere, pero está muy lejos para mí.", "Non lo so, ma è una bella giornata.", "Je ne sais pas, il est arrivé avec elle.", "123"] { assert!(!reads_portuguese(text), "{text}"); }
    }
}
