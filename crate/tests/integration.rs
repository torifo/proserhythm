//! Integration tests over realistic EN and JA fixtures.

use proserhythm_core::{analyze, Language};

const EN_FIXTURE: &str = "Mr. Smith walked into the room. The room was dark. The room was cold. \
He paused, then he spoke softly. \"Is anyone here?\" No reply came. He waited.";

const JA_FIXTURE: &str = "彼は部屋に入った。部屋は暗かった。部屋は寒かった。\n\
彼は静かに尋ねた。「誰かいますか」。返事はなかった。";

#[test]
fn en_segmentation_count() {
    let r = analyze(EN_FIXTURE, Language::En);
    // Sentences (abbreviation "Mr." must not split):
    // 1 Mr. Smith walked into the room.
    // 2 The room was dark.
    // 3 The room was cold.
    // 4 He paused, then he spoke softly.
    // 5 "Is anyone here?"
    // 6 No reply came.
    // 7 He waited.
    assert_eq!(r.rhythm.sentence_count, 7, "lengths {:?}", r.rhythm.lengths);
}

#[test]
fn en_repetition_finds_room() {
    let r = analyze(EN_FIXTURE, Language::En);
    let room = r.repetition.top_words.iter().find(|w| w.word == "room");
    assert!(room.is_some(), "top_words {:?}", r.repetition.top_words);
    assert_eq!(room.unwrap().count, 3);
}

#[test]
fn en_readability_in_easy_range() {
    let r = analyze(EN_FIXTURE, Language::En);
    // Short, common words -> reasonably high Flesch score.
    assert!(
        r.readability.score > 50.0 && r.readability.score <= 121.0,
        "score {}",
        r.readability.score
    );
}

#[test]
fn ja_segmentation_count() {
    let r = analyze(JA_FIXTURE, Language::Ja);
    // 彼は部屋に入った。/ 部屋は暗かった。/ 部屋は寒かった。/ (newline)
    // 彼は静かに尋ねた。/ 「誰かいますか」。/ 返事はなかった。
    assert_eq!(r.rhythm.sentence_count, 6, "lengths {:?}", r.rhythm.lengths);
}

#[test]
fn ja_repetition_finds_heya() {
    let r = analyze(JA_FIXTURE, Language::Ja);
    // 部屋 (room) appears 3 times as a kanji run.
    let heya = r.repetition.top_words.iter().find(|w| w.word == "部屋");
    assert!(heya.is_some(), "top_words {:?}", r.repetition.top_words);
    assert_eq!(heya.unwrap().count, 3);
}

#[test]
fn ja_readability_bounded() {
    let r = analyze(JA_FIXTURE, Language::Ja);
    assert!(r.readability.score >= 0.0 && r.readability.score <= 100.0);
    assert!(r.readability.mean_sentence_chars.unwrap() > 0.0);
}

#[test]
fn auto_detection_routes_correctly() {
    // No explicit language: auto must pick JA for CJK, EN otherwise.
    let ja = analyze(JA_FIXTURE, Language::resolve("auto", JA_FIXTURE));
    assert_eq!(ja.language, Language::Ja);
    let en = analyze(EN_FIXTURE, Language::resolve("auto", EN_FIXTURE));
    assert_eq!(en.language, Language::En);
}

#[test]
fn empty_input_safe() {
    let r = analyze("", Language::resolve("auto", ""));
    assert_eq!(r.rhythm.sentence_count, 0);
    assert!(r.repetition.top_words.is_empty());
}
