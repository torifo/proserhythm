//! Readability: EN Flesch Reading Ease and a JA character-class heuristic.

use crate::lang::{is_kanji, Language};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadabilityKind {
    FleschReadingEase,
    JaHeuristic,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReadabilityReport {
    pub kind: ReadabilityKind,
    pub score: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentences: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syllables: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_sentence_chars: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kanji_ratio: Option<f64>,
    pub note: String,
}

pub fn analyze(text: &str, sentences: &[String], lang: Language) -> ReadabilityReport {
    match lang {
        Language::En => flesch(text, sentences),
        Language::Ja => ja_heuristic(sentences),
    }
}

fn flesch(text: &str, sentences: &[String]) -> ReadabilityReport {
    let words: Vec<&str> = text.split_whitespace().collect();
    let n_words = words.len();
    let n_sentences = sentences.len();
    let n_syllables: usize = words.iter().map(|w| count_syllables(w)).sum();

    let score = if n_words == 0 || n_sentences == 0 {
        0.0
    } else {
        206.835 - 1.015 * (n_words as f64 / n_sentences as f64)
            - 84.6 * (n_syllables as f64 / n_words as f64)
    };

    ReadabilityReport {
        kind: ReadabilityKind::FleschReadingEase,
        score,
        words: Some(n_words),
        sentences: Some(n_sentences),
        syllables: Some(n_syllables),
        mean_sentence_chars: None,
        kanji_ratio: None,
        note: "Flesch Reading Ease (higher = easier). Syllables estimated by a vowel-group heuristic.".to_string(),
    }
}

/// Heuristic English syllable counter: count vowel groups, drop a silent
/// trailing 'e', floor at 1 syllable per word.
fn count_syllables(word: &str) -> usize {
    let w: String = word
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect();
    if w.is_empty() {
        return 0;
    }
    let is_vowel = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    let mut count = 0usize;
    let mut prev_vowel = false;
    for c in w.chars() {
        let v = is_vowel(c);
        if v && !prev_vowel {
            count += 1;
        }
        prev_vowel = v;
    }
    // Silent trailing 'e' (but not "le" endings like "table").
    if w.ends_with('e') && !w.ends_with("le") && count > 1 {
        count -= 1;
    }
    count.max(1)
}

/// JA readability HEURISTIC — explicitly NOT a validated index.
/// score = clamp(100 - mean_sentence_chars - 100*kanji_ratio, 0, 100).
/// Longer sentences and denser kanji are treated as harder to read.
fn ja_heuristic(sentences: &[String]) -> ReadabilityReport {
    let n_sentences = sentences.len();
    let total_chars: usize = sentences
        .iter()
        .flat_map(|s| s.chars())
        .filter(|c| !c.is_whitespace())
        .count();
    let kanji_chars: usize = sentences
        .iter()
        .flat_map(|s| s.chars())
        .filter(|&c| is_kanji(c))
        .count();

    let (score, mean_chars, kanji_ratio) = if n_sentences == 0 || total_chars == 0 {
        (0.0, 0.0, 0.0)
    } else {
        let mean_chars = total_chars as f64 / n_sentences as f64;
        let kanji_ratio = kanji_chars as f64 / total_chars as f64;
        let raw = 100.0 - mean_chars - 100.0 * kanji_ratio;
        (raw.clamp(0.0, 100.0), mean_chars, kanji_ratio)
    };

    ReadabilityReport {
        kind: ReadabilityKind::JaHeuristic,
        score,
        words: None,
        sentences: Some(n_sentences),
        syllables: None,
        mean_sentence_chars: Some(mean_chars),
        kanji_ratio: Some(kanji_ratio),
        note: "HEURISTIC, not a validated readability index. Derived from mean sentence length (chars) and kanji ratio; higher = easier. No morphological analysis is performed.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ss(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn syllable_counts() {
        assert_eq!(count_syllables("cat"), 1);
        assert_eq!(count_syllables("apple"), 2); // ap-ple (silent-e guard keeps "le")
        assert_eq!(count_syllables("make"), 1); // silent trailing e
        assert_eq!(count_syllables("reading"), 2);
        assert_eq!(count_syllables(""), 0);
    }

    #[test]
    fn flesch_simple_text_high_score() {
        // Short words, short sentences -> easy -> high score.
        let text = "The cat sat. The dog ran.";
        let sentences = ss(&["The cat sat.", "The dog ran."]);
        let r = flesch(text, &sentences);
        assert_eq!(r.kind, ReadabilityKind::FleschReadingEase);
        // Easy prose should land in the high band.
        assert!(r.score > 80.0, "score was {}", r.score);
        assert!(r.score <= 121.0);
    }

    #[test]
    fn flesch_degenerate_zero() {
        let r = flesch("", &[]);
        assert_eq!(r.score, 0.0);
    }

    #[test]
    fn ja_heuristic_in_range() {
        let sentences = ss(&["今日は晴れだ。", "明日は雨かな。"]);
        let r = ja_heuristic(&sentences);
        assert_eq!(r.kind, ReadabilityKind::JaHeuristic);
        assert!(r.score >= 0.0 && r.score <= 100.0, "score {}", r.score);
        assert!(r.mean_sentence_chars.unwrap() > 0.0);
        assert!(r.kanji_ratio.unwrap() >= 0.0 && r.kanji_ratio.unwrap() <= 1.0);
    }

    #[test]
    fn ja_dense_kanji_scores_lower_than_kana() {
        // Heavy-kanji long sentence vs. light kana short sentence.
        let dense = ja_heuristic(&ss(&["複雑難解抽象概念分析批評理論考察。"]));
        let light = ja_heuristic(&ss(&["ねこ。"]));
        assert!(
            dense.score < light.score,
            "dense {} light {}",
            dense.score,
            light.score
        );
    }

    #[test]
    fn ja_degenerate_zero() {
        let r = ja_heuristic(&[]);
        assert_eq!(r.score, 0.0);
    }
}
