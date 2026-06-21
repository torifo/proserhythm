//! Repetition detection: top repeated content words and adjacent duplicates.

use crate::lang::{is_hiragana, is_kanji, is_katakana, Language, EN_STOPWORDS, JA_STOPWORDS};
use serde::Serialize;
use std::collections::HashMap;

const DEFAULT_TOP_N: usize = 10;
const MIN_REPEAT_COUNT: usize = 2;

#[derive(Debug, Clone, Serialize)]
pub struct WordCount {
    pub word: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdjacentDuplicate {
    pub word: String,
    /// Token index of the second (duplicate) occurrence in the filtered stream.
    pub index: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepetitionReport {
    pub top_words: Vec<WordCount>,
    pub adjacent_duplicates: Vec<AdjacentDuplicate>,
}

pub fn analyze(text: &str, lang: Language) -> RepetitionReport {
    let tokens = tokenize(text, lang);

    // Counts.
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for t in &tokens {
        *counts.entry(t.as_str()).or_insert(0) += 1;
    }
    let mut top_words: Vec<WordCount> = counts
        .into_iter()
        .filter(|(_, c)| *c >= MIN_REPEAT_COUNT)
        .map(|(w, c)| WordCount {
            word: w.to_string(),
            count: c,
        })
        .collect();
    // Sort by count desc, then word asc for stability.
    top_words.sort_by(|a, b| b.count.cmp(&a.count).then(a.word.cmp(&b.word)));
    top_words.truncate(DEFAULT_TOP_N);

    // Adjacent duplicates.
    let mut adjacent_duplicates = Vec::new();
    for i in 1..tokens.len() {
        if tokens[i] == tokens[i - 1] {
            adjacent_duplicates.push(AdjacentDuplicate {
                word: tokens[i].clone(),
                index: i,
            });
        }
    }

    RepetitionReport {
        top_words,
        adjacent_duplicates,
    }
}

/// Produce the filtered content-word token stream.
pub fn tokenize(text: &str, lang: Language) -> Vec<String> {
    match lang {
        Language::En => tokenize_en(text),
        Language::Ja => tokenize_ja(text),
    }
}

fn tokenize_en(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.to_lowercase()
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_string()
        })
        .filter(|w| !w.is_empty() && !EN_STOPWORDS.contains(&w.as_str()))
        .collect()
}

#[derive(PartialEq, Clone, Copy)]
enum Script {
    Kanji,
    Hiragana,
    Katakana,
    Other,
}

fn script_of(c: char) -> Script {
    if is_kanji(c) {
        Script::Kanji
    } else if is_hiragana(c) {
        Script::Hiragana
    } else if is_katakana(c) {
        Script::Katakana
    } else {
        Script::Other
    }
}

/// JA heuristic tokenizer: group consecutive same-script runs into pseudo-words.
/// This is NOT morphological analysis (no MeCab — out of scope). It approximates
/// content words by script-class runs and drops particle-like noise.
fn tokenize_ja(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut current_script: Option<Script> = None;

    let flush = |buf: &mut String, out: &mut Vec<String>| {
        if !buf.is_empty() {
            out.push(std::mem::take(buf));
        }
    };

    for c in text.chars() {
        if c.is_whitespace() {
            flush(&mut current, &mut tokens);
            current_script = None;
            continue;
        }
        let s = script_of(c);
        match current_script {
            Some(prev) if prev == s => current.push(c),
            _ => {
                flush(&mut current, &mut tokens);
                current.push(c);
                current_script = Some(s);
            }
        }
    }
    flush(&mut current, &mut tokens);

    tokens
        .into_iter()
        .filter(|t| {
            // Drop pure-"Other" runs (punctuation/ASCII noise).
            if t.chars().all(|c| script_of(c) == Script::Other) {
                return false;
            }
            // Drop length-1 hiragana tokens (mostly particles).
            if t.chars().count() == 1 && t.chars().all(is_hiragana) {
                return false;
            }
            // Drop explicit JA stopwords.
            !JA_STOPWORDS.contains(&t.as_str())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_seeded_repeat_en() {
        let text = "The shadow fell. A shadow moved. Another shadow appeared.";
        let r = analyze(text, Language::En);
        let shadow = r.top_words.iter().find(|w| w.word == "shadow");
        assert!(shadow.is_some(), "top_words: {:?}", r.top_words);
        assert_eq!(shadow.unwrap().count, 3);
    }

    #[test]
    fn stopwords_excluded_en() {
        let text = "the the the cat cat";
        let r = analyze(text, Language::En);
        assert!(r.top_words.iter().all(|w| w.word != "the"));
        assert_eq!(r.top_words[0].word, "cat");
    }

    #[test]
    fn adjacent_duplicate_en() {
        let text = "He saw the the door.";
        let r = analyze(text, Language::En);
        // "the the" -> but "the" is a stopword and filtered out, so no dup here.
        // Use content-word dup instead:
        let text2 = "It was a dark dark night.";
        let r2 = analyze(text2, Language::En);
        assert!(
            r2.adjacent_duplicates.iter().any(|d| d.word == "dark"),
            "dups: {:?}",
            r2.adjacent_duplicates
        );
        // sanity: the stopword case yields no adjacent dup
        assert!(r.adjacent_duplicates.is_empty());
    }

    #[test]
    fn top_words_sorted_desc() {
        let text = "alpha alpha alpha beta beta gamma gamma gamma gamma";
        let r = analyze(text, Language::En);
        assert_eq!(r.top_words[0].word, "gamma");
        assert_eq!(r.top_words[0].count, 4);
        // descending order
        for w in r.top_words.windows(2) {
            assert!(w[0].count >= w[1].count);
        }
    }

    #[test]
    fn ja_repeat_detected() {
        // 影 (shadow) repeated as a kanji run.
        let text = "影が動いた。影が消えた。影が現れた。";
        let r = analyze(text, Language::Ja);
        let kage = r.top_words.iter().find(|w| w.word == "影");
        assert!(kage.is_some(), "top_words: {:?}", r.top_words);
        assert_eq!(kage.unwrap().count, 3);
    }

    #[test]
    fn empty_safe() {
        let r = analyze("", Language::En);
        assert!(r.top_words.is_empty());
        assert!(r.adjacent_duplicates.is_empty());
    }
}
