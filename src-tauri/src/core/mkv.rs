//! Leitor mínimo de Matroska: faixas, duração e os tempos das legendas embutidas.
//!
//! Os tempos vêm do índice do arquivo (Cues), então um episódio de 13 GB é lido em
//! poucos megabytes, sem percorrer o vídeo.

use super::error::{Error, Result};
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};

const EBML: u32 = 0x1A45_DFA3;
const SEGMENT: u32 = 0x1853_8067;
const SEEK_HEAD: u32 = 0x114D_9B74;
const INFO: u32 = 0x1549_A966;
const TRACKS: u32 = 0x1654_AE6B;
const CUES: u32 = 0x1C53_BB6B;
const CLUSTER: u32 = 0x1F43_B675;
/// Nenhum desses blocos chega perto disto num arquivo são; acima é arquivo corrompido.
const MAX_BLOCK: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Video, Audio, Subtitle, Other }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub number: u64,
    pub kind: Kind,
    pub codec: String,
    pub language: String,
    pub name: String,
    pub channels: u64,
    pub forced: bool,
    pub width: u64,
    /// Função de transferência: 16 é HDR10 (PQ), 18 é HLG.
    pub transfer: u64,
    pub dolby_vision: bool,
}

impl Track {
    pub fn is_image(&self) -> bool { matches!(self.codec.as_str(), "S_HDMV/PGS" | "S_VOBSUB" | "S_DVBSUB") }
}

#[derive(Debug, Default, Clone)]
pub struct Media {
    pub seconds: f64,
    pub tracks: Vec<Track>,
    /// Tempos indexados de cada faixa, em segundos.
    pub cues: BTreeMap<u64, Vec<f64>>,
}

/// Tamanho desconhecido (gravação ao vivo) volta como `u64::MAX`.
fn size(bytes: &[u8]) -> Option<(u64, usize)> {
    let first = *bytes.first()?;
    let length = first.leading_zeros() as usize + 1;
    if length > 8 || bytes.len() < length { return None; }
    let mut value = u64::from(first) & ((1u64 << (8 - length)) - 1);
    for byte in &bytes[1..length] { value = value << 8 | u64::from(*byte); }
    let unknown = (1u64 << (7 * length)) - 1;
    Some((if value == unknown { u64::MAX } else { value }, length))
}

fn id(bytes: &[u8]) -> Option<(u32, usize)> {
    let length = bytes.first()?.leading_zeros() as usize + 1;
    if length > 4 || bytes.len() < length { return None; }
    Some((bytes[..length].iter().fold(0, |value, byte| value << 8 | u32::from(*byte)), length))
}

struct Children<'a>(&'a [u8]);

impl<'a> Iterator for Children<'a> {
    type Item = (u32, &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        let (id, a) = id(self.0)?;
        let (length, b) = size(&self.0[a..])?;
        let body = &self.0[a + b..];
        let end = usize::try_from(length).ok().filter(|end| *end <= body.len())?;
        self.0 = &body[end..];
        Some((id, &body[..end]))
    }
}

fn uint(bytes: &[u8]) -> u64 { bytes.iter().take(8).fold(0, |value, byte| value << 8 | u64::from(*byte)) }

fn float(bytes: &[u8]) -> f64 {
    match bytes.len() {
        4 => f64::from(f32::from_bits(uint(bytes) as u32)),
        8 => f64::from_bits(uint(bytes)),
        _ => 0.0,
    }
}

fn text(bytes: &[u8]) -> String { String::from_utf8_lossy(bytes).trim_end_matches('\0').to_owned() }

struct Header { id: u32, body: u64, length: u64 }

fn header(file: &mut (impl Read + Seek), at: u64) -> Result<Option<Header>> {
    file.seek(SeekFrom::Start(at))?;
    let mut buffer = Vec::with_capacity(12);
    file.by_ref().take(12).read_to_end(&mut buffer)?;
    let Some((id, a)) = id(&buffer) else { return Ok(None) };
    let Some((length, b)) = size(&buffer[a..]) else { return Ok(None) };
    Ok(Some(Header { id, body: at + (a + b) as u64, length }))
}

fn load(file: &mut (impl Read + Seek), header: &Header) -> Result<Vec<u8>> {
    if header.length > MAX_BLOCK { return Err(Error::NotMatroska); }
    file.seek(SeekFrom::Start(header.body))?;
    let mut buffer = Vec::new();
    file.by_ref().take(header.length).read_to_end(&mut buffer)?;
    if buffer.len() as u64 != header.length { return Err(Error::NotMatroska); }
    Ok(buffer)
}

fn track(bytes: &[u8]) -> Track {
    let mut track = Track {
        number: 0, kind: Kind::Other, codec: String::new(), language: "eng".into(), name: String::new(),
        channels: 1, forced: false, width: 0, transfer: 0, dolby_vision: false,
    };
    let mut bcp47 = None;
    for (id, body) in Children(bytes) {
        match id {
            0xD7 => track.number = uint(body),
            0x83 => track.kind = match uint(body) { 1 => Kind::Video, 2 => Kind::Audio, 17 => Kind::Subtitle, _ => Kind::Other },
            0x86 => track.codec = text(body),
            0x22_B59C => track.language = text(body),
            0x22_B59D => bcp47 = Some(text(body)),
            0x536E => track.name = text(body),
            0x55AA => track.forced = uint(body) == 1,
            0xE1 => for (id, body) in Children(body) { if id == 0x9F { track.channels = uint(body); } },
            0xE0 => for (id, body) in Children(body) {
                match id {
                    0xB0 => track.width = uint(body),
                    0x55B0 => for (id, body) in Children(body) { if id == 0x55BA { track.transfer = uint(body); } },
                    _ => {}
                }
            },
            // Configuração do Dolby Vision: "dvcC", "dvvC" ou "dvwC".
            0x41E4 => for (id, body) in Children(body) {
                if id == 0x41E7 && matches!(uint(body) as u32, 0x6476_6343 | 0x6476_7643 | 0x6476_7743) { track.dolby_vision = true; }
            },
            _ => {}
        }
    }
    if let Some(language) = bcp47 { track.language = language; }
    track
}

pub fn read(file: &mut (impl Read + Seek)) -> Result<Media> {
    let start = header(file, 0)?.filter(|h| h.id == EBML && h.length < MAX_BLOCK).ok_or(Error::NotMatroska)?;
    let segment = header(file, start.body + start.length)?.filter(|h| h.id == SEGMENT).ok_or(Error::NotMatroska)?;
    let end = segment.body.saturating_add(segment.length);

    let mut blocks: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
    let mut found: BTreeMap<u32, u64> = BTreeMap::new();
    let mut heads = Vec::new();
    let mut at = segment.body;
    while at < end {
        let Some(h) = header(file, at)? else { break };
        match h.id {
            CLUSTER => break,
            SEEK_HEAD => heads.push(load(file, &h)?),
            INFO | TRACKS | CUES => { let body = load(file, &h)?; blocks.insert(h.id, body); }
            _ => {}
        }
        if h.length == u64::MAX { break; }
        at = h.body.saturating_add(h.length);
    }
    // O índice costuma ficar no fim do arquivo; o começo diz onde. Pode haver um segundo mapa.
    let mut seen = 0;
    while seen < heads.len() && seen < 4 {
        for (_, seek) in Children(&heads[seen].clone()).filter(|(id, _)| *id == 0x4DBB) {
            let (mut target, mut position) = (0, None);
            for (id, body) in Children(seek) {
                match id { 0x53AB => target = uint(body) as u32, 0x53AC => position = Some(uint(body)), _ => {} }
            }
            let Some(position) = position else { continue };
            let at = segment.body.saturating_add(position);
            if target == SEEK_HEAD {
                if let Some(h) = header(file, at)?.filter(|h| h.id == SEEK_HEAD) { heads.push(load(file, &h)?); }
            } else { found.insert(target, at); }
        }
        seen += 1;
    }
    for wanted in [INFO, TRACKS, CUES] {
        if blocks.contains_key(&wanted) { continue; }
        let Some(at) = found.get(&wanted) else { continue };
        let Some(h) = header(file, *at)?.filter(|h| h.id == wanted) else { return Err(Error::NotMatroska) };
        let body = load(file, &h)?;
        blocks.insert(wanted, body);
    }

    let mut media = Media::default();
    let (mut scale, mut duration) = (1_000_000u64, 0.0);
    for (id, body) in Children(blocks.get(&INFO).map_or(&[], Vec::as_slice)) {
        match id { 0x2A_D7B1 => scale = uint(body), 0x4489 => duration = float(body), _ => {} }
    }
    let unit = scale as f64 / 1e9;
    media.seconds = duration * unit;
    media.tracks = Children(blocks.get(&TRACKS).ok_or(Error::NotMatroska)?).filter(|(id, _)| *id == 0xAE).map(|(_, body)| track(body)).collect();
    for (_, point) in Children(blocks.get(&CUES).map_or(&[], Vec::as_slice)).filter(|(id, _)| *id == 0xBB) {
        let mut time = 0.0;
        for (id, body) in Children(point) {
            match id {
                0xB3 => time = uint(body) as f64 * unit,
                0xB7 => for (id, body) in Children(body) { if id == 0xF7 { media.cues.entry(uint(body)).or_default().push(time); } },
                _ => {}
            }
        }
    }
    for times in media.cues.values_mut() { times.sort_by(f64::total_cmp); }
    Ok(media)
}
