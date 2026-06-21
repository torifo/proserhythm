//! Aggregate report and the top-level `analyze` entry point.

use crate::lang::Language;
use crate::metrics::{readability, repetition, rhythm};
use crate::segment;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AnalysisReport {
    pub language: Language,
    /// "words" for EN, "characters" for JA — the unit used by rhythm lengths.
    pub unit: &'static str,
    pub rhythm: rhythm::RhythmReport,
    pub repetition: repetition::RepetitionReport,
    pub readability: readability::ReadabilityReport,
}

/// Pure, testable analysis entry point.
pub fn analyze(text: &str, lang: Language) -> AnalysisReport {
    let sentences = segment::segment(text, lang);
    let unit = match lang {
        Language::En => "words",
        Language::Ja => "characters",
    };
    AnalysisReport {
        language: lang,
        unit,
        rhythm: rhythm::analyze(&sentences, lang),
        repetition: repetition::analyze(text, lang),
        readability: readability::analyze(text, &sentences, lang),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_to_end_en() {
        let text = "The night was dark. The night was cold. A lone figure walked the empty street.";
        let r = analyze(text, Language::En);
        assert_eq!(r.language, Language::En);
        assert_eq!(r.unit, "words");
        assert_eq!(r.rhythm.sentence_count, 3);
        assert!(r.readability.score != 0.0);
    }

    #[test]
    fn end_to_end_ja() {
        let text = "夜は暗かった。夜は寒かった。一人の人影が通りを歩いた。";
        let r = analyze(text, Language::Ja);
        assert_eq!(r.language, Language::Ja);
        assert_eq!(r.unit, "characters");
        assert_eq!(r.rhythm.sentence_count, 3);
    }

    #[test]
    fn empty_does_not_panic() {
        let r = analyze("", Language::En);
        assert_eq!(r.rhythm.sentence_count, 0);
        assert!(r.repetition.top_words.is_empty());
        assert_eq!(r.readability.score, 0.0);
    }
}
