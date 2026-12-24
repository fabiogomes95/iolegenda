//! Alinha os inícios das falas de uma legenda com os de uma referência do próprio vídeo.
//!
//! Cada par (fala, referência) vota numa diferença de tempo. A diferença certa junta
//! centenas de votos; as erradas se espalham. Depois, mede quanto do resultado bate.

use serde::Serialize;

/// Diferenças de velocidade comuns entre cinema (23,976), 24 e TV PAL (25 quadros).
const SCALES: [f64; 7] = [1.0, 25.0 / 23.976, 23.976 / 25.0, 24.0 / 23.976, 23.976 / 24.0, 25.0 / 24.0, 24.0 / 25.0];
const REACH: f64 = 300.0;
const BIN: f64 = 0.1;
/// Uma fala bate quando começa a menos de meio segundo da referência.
const NEAR: f64 = 0.5;
/// Mesmo sem relação nenhuma, perto de 30% das falas batem por acaso.
const CHANCE: f64 = 0.3;
/// Abaixo disto a legenda é de outro corte ou de outro episódio.
const ACCEPTABLE: f64 = 0.45;
/// Trecho com menos falas que isto não diz nada sozinho.
const MIN_SLICE: usize = 5;
const CANDIDATES: usize = 5;
pub const SLICES: usize = 24;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slice {
    pub lines: usize,
    /// Parte das falas deste trecho que bate, de 0 a 1.
    pub matched: f64,
    /// Diferença típica no trecho, em segundos. Positiva: a legenda entra adiantada.
    pub drift: Option<f64>,
    /// O trecho foge do tempo o bastante para avisar.
    pub off: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quality {
    pub matched: f64,
    /// Diferença típica, sem sinal, entre as falas que batem.
    pub drift: f64,
    /// Dois trechos seguidos fora do tempo: é corte diferente, não uma fala solta.
    pub uneven: bool,
    pub slices: Vec<Slice>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fit { pub scale: f64, pub offset: f64, pub quality: Quality }

fn nearest(sorted: &[f64], time: f64) -> Option<f64> {
    let i = sorted.partition_point(|value| *value < time);
    [i.checked_sub(1).and_then(|i| sorted.get(i)), sorted.get(i)].into_iter().flatten()
        .map(|value| value - time).min_by(|a, b| a.abs().total_cmp(&b.abs()))
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() { return None; }
    values.sort_by(f64::total_cmp);
    Some(values[values.len() / 2])
}

/// `reference` precisa estar em ordem.
pub fn measure(times: &[f64], reference: &[f64]) -> Option<Quality> {
    let (first, last) = (*times.first()?, *times.last()?);
    let gaps: Vec<(f64, f64)> = times.iter().filter_map(|time| Some((*time, nearest(reference, *time)?))).collect();
    if gaps.is_empty() { return None; }
    let share = |gaps: &[f64]| gaps.iter().filter(|gap| gap.abs() < NEAR).count() as f64 / gaps.len().max(1) as f64;
    let close = |gaps: &[f64], limit: f64| gaps.iter().copied().filter(|gap| gap.abs() < limit).collect::<Vec<_>>();
    let span = ((last - first) / SLICES as f64).max(f64::EPSILON);
    let mut buckets = vec![Vec::new(); SLICES];
    for (time, gap) in &gaps { buckets[(((time - first) / span) as usize).min(SLICES - 1)].push(*gap); }
    let all: Vec<f64> = gaps.iter().map(|(_, gap)| *gap).collect();
    let slices: Vec<Slice> = buckets.iter().map(|gaps| {
        let (matched, drift) = (share(gaps), median(close(gaps, 1.0)));
        let off = gaps.len() >= MIN_SLICE && (matched < 0.4 || drift.is_none_or(|drift| drift.abs() > 0.3));
        Slice { lines: gaps.len(), matched, drift, off }
    }).collect();
    Some(Quality {
        matched: share(&all),
        drift: median(close(&all, NEAR).iter().map(|gap| gap.abs()).collect()).unwrap_or(NEAR),
        uneven: slices.windows(2).any(|pair| pair.iter().all(|slice| slice.off)),
        slices,
    })
}

/// Parte das falas que precisa bater. Com poucas falas o acaso oscila mais, e o ajuste
/// escolhe o melhor entre milhares de deslocamentos; por isso a exigência sobe.
pub fn required(lines: usize) -> f64 { (CHANCE + 1.9 / (lines.max(1) as f64).sqrt()).max(ACCEPTABLE) }

/// Os deslocamentos mais votados, já refinados.
fn offsets(times: &[f64], reference: &[f64]) -> Vec<f64> {
    let bins = (2.0 * REACH / BIN) as usize + 1;
    let mut votes = vec![0u32; bins];
    for time in times {
        let from = reference.partition_point(|value| *value < time - REACH);
        for value in reference[from..].iter().take_while(|value| **value <= time + REACH) {
            votes[(((value - time + REACH) / BIN) as usize).min(bins - 1)] += 1;
        }
    }
    // Somar as vizinhas evita que um pico na divisa entre duas caixas perca metade dos votos.
    let mut peaks: Vec<(u32, usize)> = (1..bins - 1).map(|i| (votes[i - 1] + votes[i] + votes[i + 1], i)).collect();
    peaks.sort_by_key(|(count, i)| (std::cmp::Reverse(*count), i.abs_diff(bins / 2)));
    let mut chosen: Vec<usize> = Vec::with_capacity(CANDIDATES);
    for (_, peak) in peaks {
        if chosen.len() == CANDIDATES { break; }
        if chosen.iter().all(|other| other.abs_diff(peak) > 5) { chosen.push(peak); }
    }
    chosen.into_iter().filter_map(|peak| {
        let mut offset = (peak as f64 + 0.5) * BIN - REACH;
        // Duas passadas: a mediana do que ficou perto tira o erro do tamanho da caixa.
        for limit in [NEAR, NEAR / 2.0] {
            offset += median(times.iter().filter_map(|time| nearest(reference, time + offset)).filter(|gap| gap.abs() < limit).collect())?;
        }
        Some(offset)
    }).collect()
}

/// `None` quando não há o que comparar. O resultado pode ser ruim: olhe `quality`.
pub fn fit(times: &[f64], reference: &[f64]) -> Option<Fit> {
    let mut best: Option<Fit> = None;
    for scale in SCALES {
        let scaled: Vec<f64> = times.iter().map(|time| time * scale).collect();
        let fits = offsets(&scaled, reference).into_iter().filter_map(|offset| {
            let moved: Vec<f64> = scaled.iter().map(|time| time + offset).collect();
            Some(Fit { scale, offset, quality: measure(&moved, reference)? })
        });
        let Some(fit) = fits.max_by(|a, b| a.quality.matched.total_cmp(&b.quality.matched)) else { continue };
        // Mudar a velocidade só vale quando melhora de verdade; a escala 1 é testada antes.
        if best.as_ref().is_none_or(|best| fit.quality.matched > best.quality.matched + 0.03) { best = Some(fit); }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Falas em intervalos irregulares, sempre os mesmos.
    fn speech(count: usize) -> Vec<f64> {
        let (mut seed, mut time) = (7u64, 20.0);
        (0..count).map(|_| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            time += 1.2 + (seed >> 40) as f64 / 16_777_216.0 * 6.0;
            time
        }).collect()
    }

    #[test]
    fn acha_deslocamento_com_falas_a_mais_e_a_menos() {
        let reference = speech(700);
        let times: Vec<f64> = reference.iter().enumerate().filter(|(i, _)| i % 4 != 0).map(|(_, t)| t - 42.37).collect();
        let fit = fit(&times, &reference).expect("alinha");
        assert_eq!(fit.scale, 1.0);
        assert!((fit.offset - 42.37).abs() < 0.02, "{}", fit.offset);
        assert!(fit.quality.matched > 0.99);
    }

    #[test]
    fn corrige_legenda_de_versao_pal() {
        let reference = speech(700);
        let times: Vec<f64> = reference.iter().map(|t| (t - 3.0) * 23.976 / 25.0).collect();
        let fit = fit(&times, &reference).expect("alinha");
        assert!((fit.scale - 25.0 / 23.976).abs() < 1e-9 && (fit.offset - 3.0).abs() < 0.05);
        assert!(fit.quality.matched > 0.98);
    }

    #[test]
    fn legenda_de_outro_episodio_nao_passa_por_certa() {
        let reference = speech(700);
        let other: Vec<f64> = speech(1400).windows(2).skip(701).map(|w| w[0] - w[1] * 0.37).collect();
        assert!(fit(&other, &reference).expect("mede").quality.matched < 0.45);
    }

    #[test]
    fn trecho_com_corte_aparece_na_medida() {
        let reference = speech(700);
        let half = reference[350];
        let times: Vec<f64> = reference.iter().map(|t| if *t > half { t - 0.4 } else { *t }).collect();
        let quality = measure(&times, &reference).expect("mede");
        assert!(quality.slices[2].drift.expect("trecho").abs() < 0.01);
        assert!(quality.uneven && !quality.slices[2].off && quality.slices[SLICES - 2].off);
        assert!((quality.slices[SLICES - 2].drift.expect("trecho") - 0.4).abs() < 0.01);
    }

    #[test]
    fn final_fora_do_tempo_nao_se_esconde_na_media() {
        let reference = speech(700);
        let times: Vec<f64> = reference.iter().enumerate().map(|(i, t)| if i > 520 { t - 2.0 } else { *t }).collect();
        let quality = measure(&times, &reference).expect("mede");
        assert!(quality.matched > 0.6 && quality.drift < 0.25 && quality.uneven);
        assert!(!measure(&reference, &reference).expect("mede").uneven);
    }

    #[test]
    fn poucas_falas_exigem_mais() {
        assert_eq!(required(700), ACCEPTABLE);
        assert!(required(80) > 0.5 && required(40) > 0.59 && required(10) > 0.89);
    }

    #[test]
    fn listas_vazias_nao_quebram() { assert!(fit(&[], &[1.0]).is_none() && fit(&[1.0], &[]).is_none()); }
}
