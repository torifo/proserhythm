//! Sentence-length statistics and a low-variance "monotony" indicator.

use crate::lang::Language;
use serde::Serialize;

/// Coefficient-of-variation threshold below which prose is flagged monotonous.
/// Documented heuristic, not a validated constant.
const MONOTONY_CV_THRESHOLD: f64 = 0.30;
const MONOTONY_MIN_SENTENCES: usize = 3;

#[derive(Debug, Clone, Serialize)]
pub struct RhythmReport {
    pub sentence_count: usize,
    pub lengths: Vec<usize>,
    pub mean: f64,
    pub variance: f64,
    pub stdev: f64,
    pub min: usize,
    pub max: usize,
    pub monotony: bool,
    pub monotony_ratio: f64,
}

/// Measure one sentence's length in the language's unit.
/// EN: whitespace-delimited word tokens. JA: non-whitespace characters.
pub fn sentence_length(sentence: &str, lang: Language) -> usize {
    match lang {
        Language::En => sentence.split_whitespace().count(),
        Language::Ja => sentence.chars().filter(|c| !c.is_whitespace()).count(),
    }
}

pub fn analyze(sentences: &[String], lang: Language) -> RhythmReport {
    let lengths: Vec<usize> = sentences
        .iter()
        .map(|s| sentence_length(s, lang))
        .collect();
    let n = lengths.len();

    if n == 0 {
        return RhythmReport {
            sentence_count: 0,
            lengths,
            mean: 0.0,
            variance: 0.0,
            stdev: 0.0,
            min: 0,
            max: 0,
            monotony: false,
            monotony_ratio: 0.0,
        };
    }

    let sum: usize = lengths.iter().sum();
    let mean = sum as f64 / n as f64;
    let variance = lengths
        .iter()
        .map(|&l| {
            let d = l as f64 - mean;
            d * d
        })
        .sum::<f64>()
        / n as f64;
    let stdev = variance.sqrt();
    let min = *lengths.iter().min().unwrap();
    let max = *lengths.iter().max().unwrap();
    let monotony_ratio = if mean > 0.0 { stdev / mean } else { 0.0 };
    let monotony =
        n >= MONOTONY_MIN_SENTENCES && mean > 0.0 && monotony_ratio < MONOTONY_CV_THRESHOLD;

    RhythmReport {
        sentence_count: n,
        lengths,
        mean,
        variance,
        stdev,
        min,
        max,
        monotony,
        monotony_ratio,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ss(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn known_en_stats() {
        // lengths: "a" =1, "a b"=2, "a b c"=3 -> mean 2, var (1+0+1)/3
        let r = analyze(&ss(&["a", "a b", "a b c"]), Language::En);
        assert_eq!(r.sentence_count, 3);
        assert_eq!(r.lengths, vec![1, 2, 3]);
        assert!((r.mean - 2.0).abs() < 1e-9);
        assert!((r.variance - (2.0 / 3.0)).abs() < 1e-9);
        assert!((r.stdev - (2.0_f64 / 3.0).sqrt()).abs() < 1e-9);
        assert_eq!(r.min, 1);
        assert_eq!(r.max, 3);
    }

    #[test]
    fn ja_lengths_in_chars() {
        // "今日は" = 3 chars, "晴れ" = 2 chars
        let r = analyze(&ss(&["今日は", "晴れ"]), Language::Ja);
        assert_eq!(r.lengths, vec![3, 2]);
    }

    #[test]
    fn monotony_flag_on_uniform_lengths() {
        // four identical-length sentences -> variance 0 -> monotonous
        let r = analyze(&ss(&["a b c", "d e f", "g h i", "j k l"]), Language::En);
        assert!(r.monotony);
        assert!((r.monotony_ratio).abs() < 1e-9);
    }

    #[test]
    fn varied_lengths_not_monotonous() {
        let r = analyze(&ss(&["a", "a b c d e", "a b", "a b c d e f g"]), Language::En);
        assert!(!r.monotony);
    }

    #[test]
    fn empty_is_safe() {
        let r = analyze(&[], Language::En);
        assert_eq!(r.sentence_count, 0);
        assert_eq!(r.mean, 0.0);
        assert!(!r.monotony);
    }
}
