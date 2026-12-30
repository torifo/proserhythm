//! Sentence segmentation for EN (abbreviation-aware) and JA.

use crate::lang::Language;

/// EN abbreviations that should NOT trigger a sentence split on their trailing `.`.
/// Stored lowercase, without the trailing dot.
const EN_ABBREV: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "sr", "jr", "st", "vs", "etc", "inc", "ltd", "co", "fig",
    "no", "vol", "e.g", "i.e", "approx", "dept", "gov", "univ",
];

/// Split text into trimmed, non-empty sentences according to language rules.
pub fn segment(text: &str, lang: Language) -> Vec<String> {
    match lang {
        Language::En => segment_en(text),
        Language::Ja => segment_ja(text),
    }
}

fn segment_en(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];
        if c == '.' || c == '!' || c == '?' {
            // Consume a run of terminators.
            let mut j = i;
            while j + 1 < chars.len() && matches!(chars[j + 1], '.' | '!' | '?') {
                j += 1;
            }
            // Allow a closing quote / bracket to belong to this sentence before
            // the boundary whitespace (e.g. `here?"`).
            let mut k = j;
            while k + 1 < chars.len() && matches!(chars[k + 1], '"' | '\'' | '”' | '’' | ')' | ']' | '»') {
                k += 1;
            }
            let next_is_boundary = k + 1 >= chars.len() || chars[k + 1].is_whitespace();
            let j = k;

            // Abbreviation guard only applies to a lone '.' boundary.
            let is_abbrev = next_is_boundary
                && c == '.'
                && j == i
                && trailing_token_is_abbrev(&chars[start..=i]);

            if next_is_boundary && !is_abbrev {
                let sentence: String = chars[start..=j].iter().collect();
                let trimmed = sentence.trim();
                if !trimmed.is_empty() {
                    sentences.push(trimmed.to_string());
                }
                start = j + 1;
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }

    if start < chars.len() {
        let tail: String = chars[start..].iter().collect();
        let trimmed = tail.trim();
        if !trimmed.is_empty() {
            sentences.push(trimmed.to_string());
        }
    }
    sentences
}

/// Inspect the last whitespace-delimited token of the slice (which ends at the '.').
fn trailing_token_is_abbrev(slice: &[char]) -> bool {
    let from = slice.iter().rposition(|c| c.is_whitespace()).map_or(0, |p| p + 1);
    let token: String = slice[from..].iter().collect();
    // token includes the trailing '.', strip it.
    let core = token.trim_end_matches('.').to_ascii_lowercase();
    if core.is_empty() {
        return false;
    }
    // Single-letter initials like "A." are treated as abbreviations.
    if core.chars().count() == 1 && core.chars().next().unwrap().is_alphabetic() {
        return true;
    }
    EN_ABBREV.contains(&core.as_str())
}

fn segment_ja(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if c == '\n' {
            push_trimmed(&mut sentences, &mut current);
            continue;
        }
        current.push(c);
        if matches!(c, '。' | '！' | '？' | '.' | '!' | '?') {
            push_trimmed(&mut sentences, &mut current);
        }
    }
    push_trimmed(&mut sentences, &mut current);
    sentences
}

fn push_trimmed(out: &mut Vec<String>, buf: &mut String) {
    let trimmed = buf.trim();
    if !trimmed.is_empty() {
        out.push(trimmed.to_string());
    }
    buf.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_basic_three_sentences() {
        let s = segment("The cat sat. The dog ran! Did it work?", Language::En);
        assert_eq!(s.len(), 3, "got {:?}", s);
    }

    #[test]
    fn en_respects_abbreviations() {
        // "Mr." and "Dr." must not split; two sentences total.
        let s = segment("Mr. Smith met Dr. Jones at noon. They talked.", Language::En);
        assert_eq!(s.len(), 2, "got {:?}", s);
    }

    #[test]
    fn en_ellipsis_not_oversplit() {
        let s = segment("Wait... what happened?", Language::En);
        assert_eq!(s.len(), 2, "got {:?}", s);
    }

    /// Text whose sentence never ends must not be reread from its start at every dot.
    #[test]
    fn en_long_text_without_a_boundary_is_fast() {
        for unit in ["3.14,", "a. "] {
            let started = std::time::Instant::now();
            assert_eq!(segment(&unit.repeat(200_000), Language::En).len(), 1);
            assert!(started.elapsed().as_secs() < 5, "{unit:?} took {:?}", started.elapsed());
        }
    }

    #[test]
    fn ja_splits_on_terminators_and_newlines() {
        // 3 by 。/！/？ plus 1 by newline = 4 sentences.
        let text = "今日は晴れだ。明日は雨かな？\n散歩に行こう！";
        let s = segment(text, Language::Ja);
        assert_eq!(s.len(), 3, "got {:?}", s);
    }

    #[test]
    fn ja_newline_only_splits() {
        let text = "一行目\n二行目\n三行目";
        let s = segment(text, Language::Ja);
        assert_eq!(s.len(), 3, "got {:?}", s);
    }

    #[test]
    fn empty_returns_none() {
        assert!(segment("   \n  ", Language::En).is_empty());
        assert!(segment("　\n　", Language::Ja).is_empty());
    }
}
