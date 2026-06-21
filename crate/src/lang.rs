//! Language model: enum, resolution, CJK detection, stopwords.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Ja,
}

impl Language {
    /// Resolve a language from a caller code and the text itself.
    /// "en" / "ja" are explicit; "auto" and any unknown code fall back to detection.
    pub fn resolve(code: &str, text: &str) -> Language {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Language::En,
            "ja" => Language::Ja,
            _ => Language::detect(text),
        }
    }

    /// Heuristic detection: presence of any CJK character implies JA, otherwise EN.
    pub fn detect(text: &str) -> Language {
        if text.chars().any(is_cjk) {
            Language::Ja
        } else {
            Language::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Ja => "ja",
        }
    }
}

/// True for characters in CJK ideograph or Japanese kana ranges.
pub fn is_cjk(c: char) -> bool {
    is_kanji(c) || is_hiragana(c) || is_katakana(c)
}

pub fn is_kanji(c: char) -> bool {
    matches!(c as u32,
        0x4E00..=0x9FFF   // CJK Unified Ideographs
        | 0x3400..=0x4DBF // CJK Extension A
        | 0xF900..=0xFAFF // CJK Compatibility Ideographs
    )
}

pub fn is_hiragana(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x309F)
}

pub fn is_katakana(c: char) -> bool {
    matches!(c as u32, 0x30A0..=0x30FF | 0x31F0..=0x31FF)
}

/// A compact EN stopword set (function words) for repetition filtering.
pub const EN_STOPWORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "if", "then", "of", "to", "in", "on", "at", "by", "for",
    "with", "as", "is", "are", "was", "were", "be", "been", "being", "it", "its", "this", "that",
    "these", "those", "he", "she", "they", "them", "his", "her", "their", "i", "you", "we", "me",
    "my", "your", "our", "us", "him", "from", "not", "no", "so", "do", "did", "does", "have", "has",
    "had", "will", "would", "can", "could", "shall", "should", "may", "might", "must", "there",
    "here", "out", "up", "down", "into", "over", "than", "too", "very", "just", "about", "all",
    "any", "some", "such", "what", "which", "who", "whom", "when", "where", "why", "how",
];

/// A small JA stopword set (common particles / auxiliaries) for the heuristic tokenizer.
pub const JA_STOPWORDS: &[&str] = &[
    "の", "は", "が", "を", "に", "へ", "と", "で", "も", "や", "から", "まで", "より", "など",
    "です", "ます", "した", "する", "ある", "いる", "それ", "これ", "あれ", "この", "その",
    "あの", "して", "した", "という", "こと", "もの",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_en() {
        assert_eq!(Language::detect("Hello world."), Language::En);
    }

    #[test]
    fn detects_ja_from_kanji() {
        assert_eq!(Language::detect("今日は晴れ。"), Language::Ja);
    }

    #[test]
    fn detects_ja_from_kana_only() {
        assert_eq!(Language::detect("こんにちは"), Language::Ja);
    }

    #[test]
    fn resolve_explicit_overrides_detection() {
        // English code on JA text still yields En.
        assert_eq!(Language::resolve("en", "今日は晴れ"), Language::En);
        assert_eq!(Language::resolve("ja", "Hello"), Language::Ja);
    }

    #[test]
    fn resolve_auto_and_unknown_detect() {
        assert_eq!(Language::resolve("auto", "Hello"), Language::En);
        assert_eq!(Language::resolve("xx", "今日"), Language::Ja);
    }
}
