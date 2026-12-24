//! Leitura e escrita de SRT, tolerante com os arquivos que circulam por aí.

use super::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue { pub start: i64, pub end: i64, pub text: String }

/// Legendas antigas em português vêm em Windows-1252, que aqui basta tratar como Latin-1.
/// O Bloco de Notas do Windows também grava em UTF-16, que se reconhece pela marca inicial.
pub fn decode(bytes: &[u8]) -> String {
    let wide = |unit: fn([u8; 2]) -> u16| String::from_utf16_lossy(&bytes[2..].chunks_exact(2).map(|pair| unit([pair[0], pair[1]])).collect::<Vec<_>>());
    if bytes.starts_with(&[0xFF, 0xFE]) { return wide(u16::from_le_bytes); }
    if bytes.starts_with(&[0xFE, 0xFF]) { return wide(u16::from_be_bytes); }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.trim_start_matches('\u{feff}').to_owned(),
        Err(_) if mostly_utf8(bytes) => String::from_utf8_lossy(bytes).trim_start_matches('\u{feff}').to_owned(),
        Err(_) => bytes.iter().map(|byte| match byte {
            0x85 => '…', 0x91 => '‘', 0x92 => '’', 0x93 => '“', 0x94 => '”', 0x96 => '–', 0x97 => '—',
            other => char::from(*other),
        }).collect(),
    }
}

/// Um byte perdido num arquivo UTF-8 não pode trocar os acentos de todas as outras falas.
fn mostly_utf8(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let broken = text.chars().filter(|letter| *letter == '\u{fffd}').count();
    text.chars().filter(|letter| !letter.is_ascii()).count() > broken * 2
}

fn timestamp(text: &str) -> Option<i64> {
    let (clock, fraction) = text.trim().split_once([',', '.']).unwrap_or((text.trim(), "0"));
    let mut parts = clock.split(':').map(|part| part.trim().parse::<i64>().ok());
    let (h, m, s) = (parts.next()??, parts.next()??, parts.next()??);
    let digits: String = fraction.trim_start().chars().take_while(char::is_ascii_digit).take(3).collect();
    let milliseconds = format!("{digits:0<3}").parse::<i64>().ok()?;
    Some(((h * 60 + m) * 60 + s) * 1000 + milliseconds)
}

fn timing(line: &str) -> Option<(i64, i64)> {
    let (start, end) = line.split_once("-->")?;
    Some((timestamp(start)?, timestamp(end.split_whitespace().next()?)?))
}

pub fn parse(text: &str) -> Result<Vec<Cue>> {
    let lines: Vec<&str> = text.lines().collect();
    let starts: Vec<(usize, (i64, i64))> = lines.iter().enumerate().filter_map(|(i, line)| Some((i, timing(line)?))).collect();
    let mut cues = Vec::with_capacity(starts.len());
    for (n, (line, (start, end))) in starts.iter().enumerate() {
        let next = starts.get(n + 1).map(|(next, _)| *next);
        let mut body = &lines[line + 1..next.unwrap_or(lines.len())];
        // A última linha antes do próximo tempo é o número da próxima fala.
        if next.is_some() && body.last().is_some_and(|last| last.trim().parse::<u32>().is_ok()) { body = &body[..body.len() - 1]; }
        let text = body.iter().map(|line| line.trim_end()).collect::<Vec<_>>().join("\n").trim().to_owned();
        if !text.is_empty() && end > start { cues.push(Cue { start: *start, end: *end, text }); }
    }
    if cues.is_empty() { return Err(Error::BadSubtitle); }
    cues.sort_by_key(|cue| cue.start);
    Ok(cues)
}

fn clock(ms: i64) -> String {
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

pub fn write(cues: &[Cue]) -> String {
    cues.iter().enumerate()
        .map(|(i, cue)| format!("{}\n{} --> {}\n{}\n", i + 1, clock(cue.start), clock(cue.end), cue.text))
        .collect::<Vec<_>>().join("\n")
}

/// Aplica `tempo * escala + deslocamento`. Falas que cairiam antes do início somem.
pub fn retime(cues: &[Cue], scale: f64, offset: f64) -> Vec<Cue> {
    let shift = |ms: i64| (ms as f64 * scale + offset * 1000.0).round() as i64;
    cues.iter()
        .map(|cue| Cue { start: shift(cue.start).max(0), end: shift(cue.end), text: cue.text.clone() })
        .filter(|cue| cue.end > cue.start)
        .collect()
}

pub fn onsets(cues: &[Cue]) -> Vec<f64> { cues.iter().map(|cue| cue.start as f64 / 1000.0).collect() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserva_falas_com_linha_vazia_e_numero_no_texto() {
        let cues = parse("\u{feff}1\r\n00:00:01,500 --> 00:00:02,000\r\nOi\r\n\r\n1984\r\nfoi assim\r\n\r\n2\r\n00:00:03.5 --> 00:00:04.000 X1:10\r\nTchau\r\n").expect("srt");
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Oi\n\n1984\nfoi assim");
        assert_eq!((cues[1].start, cues[1].end), (3500, 4000));
        assert_eq!(parse(&write(&cues)).expect("ida e volta"), cues);
    }

    #[test]
    fn le_arquivo_antigo_em_latin1() { assert_eq!(decode(b"n\xe3o \x93sei\x94"), "não “sei”"); }

    #[test]
    fn le_utf16_e_utf8_com_byte_perdido() {
        let wide: Vec<u8> = "\u{feff}não".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(decode(&wide), "não");
        let mut broken = "não, você é são".as_bytes().to_vec();
        broken.push(0xE3);
        assert!(decode(&broken).starts_with("não, você é são"));
    }

    #[test]
    fn recusa_o_que_nao_e_legenda() { assert!(parse("<html>404</html>").is_err()); }

    #[test]
    fn deslocar_para_antes_do_zero_nao_gera_tempo_negativo() {
        let cues = parse("1\n00:00:01,000 --> 00:00:02,000\nA\n\n2\n00:00:05,000 --> 00:00:06,000\nB\n").expect("srt");
        let moved = retime(&cues, 1.0, -3.0);
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].start, 2000);
    }
}
