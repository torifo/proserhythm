# Proserhythm Design

## Overview
Proserhythm is a pure-Rust analysis core (`proserhythm_core`) with a thin `wasm-bindgen` layer. The core is plain Rust with no WASM-specific dependencies so it can be unit-tested natively with `cargo test`. The WASM layer serializes the report to JS via `serde` + `serde-wasm-bindgen`. A static `www/index.html` loads the generated `pkg/` ES module and runs analysis entirely client-side.

## Architecture

### Components
- **`lang`**: language model. `Language` enum (`En`, `Ja`), `detect()` via CJK character-class heuristic, stopword sets per language.
- **`segment`**: sentence segmentation. EN abbreviation-aware splitter on `.!?`; JA splitter on `。！？` + newlines.
- **`metrics::rhythm`**: sentence-length statistics (count/mean/variance/stdev/min/max) + monotony flag.
- **`metrics::repetition`**: tokenization, stopword filtering, top-N content-word counts, adjacent-duplicate scan.
- **`metrics::readability`**: EN Flesch Reading Ease (with heuristic syllable counter); JA heuristic (mean sentence chars + kanji ratio).
- **`report`**: aggregate `AnalysisReport` data model and the top-level `analyze(text, lang)` function.
- **`wasm` (lib root behind `cfg`)**: `#[wasm_bindgen] pub fn analyze(text, language) -> JsValue`.

### Data Flow
```mermaid
sequenceDiagram
  Browser->>WASM: analyze(text, "auto")
  WASM->>Core: analyze(text, Language)
  Core->>Core: detect / resolve language
  Core->>Core: segment sentences
  Core->>Core: rhythm stats
  Core->>Core: repetition scan
  Core->>Core: readability
  Core-->>WASM: AnalysisReport
  WASM-->>Browser: JSON object
```

## Data Models

```typescript
interface AnalysisReport {
  language: "en" | "ja";       // resolved language actually used
  unit: "words" | "characters"; // length unit for rhythm
  rhythm: RhythmReport;
  repetition: RepetitionReport;
  readability: ReadabilityReport;
}

interface RhythmReport {
  sentence_count: number;
  lengths: number[];     // per-sentence length in `unit`
  mean: number;
  variance: number;      // population variance
  stdev: number;         // population stdev
  min: number;
  max: number;
  monotony: boolean;     // true when stdev/mean below threshold
  monotony_ratio: number; // coefficient of variation (stdev/mean), 0 when mean==0
}

interface RepetitionReport {
  top_words: { word: string; count: number }[]; // descending; content words only
  adjacent_duplicates: { word: string; index: number }[]; // token index of 2nd occurrence
}

interface ReadabilityReport {
  kind: "flesch_reading_ease" | "ja_heuristic";
  score: number;
  // EN extras
  words?: number; sentences?: number; syllables?: number;
  // JA extras (heuristic components)
  mean_sentence_chars?: number; kanji_ratio?: number;
  note: string; // labels JA result explicitly as an unvalidated heuristic
}
```

## Algorithms

### Sentence segmentation (FR-001)
- **EN**: scan characters; a boundary is a run of `.!?` followed by whitespace/EOF. Before committing a `.` boundary, check the trailing token against an abbreviation set (case-insensitive: `mr mrs ms dr prof sr jr st vs etc e.g i.e inc ltd co fig no vol` plus single-letter initials like `A.`). If the token is an abbreviation, do not split. Trim resulting sentences; discard empties.
- **JA**: split on the class `[。！？]` (keeping the terminator with the sentence) and additionally on `\n`. Trim full-width/half-width whitespace; discard empties. Mixed JA text using ASCII `.!?` also splits, since JA prose may embed them.

### Sentence-length statistics (FR-002)
- Length unit: EN counts whitespace-delimited word tokens; JA counts non-whitespace characters (`chars()` excluding whitespace).
- Population variance = mean of squared deviations. stdev = sqrt(variance).
- `monotony_ratio` = stdev/mean (coefficient of variation); `monotony` = `sentence_count >= 3 && monotony_ratio < 0.30`. Threshold 0.30 documented as a heuristic. mean==0 ⇒ ratio 0, monotony false.

### Repetition (FR-003)
- **EN tokens**: split on Unicode whitespace, lowercase, trim leading/trailing non-alphanumeric, drop empties and stopwords.
- **JA tokens**: JA has no spaces; for the MVP we use a character-class run heuristic — group consecutive characters of the same script class (kanji run, kana run) into pseudo-words, drop length-1 hiragana-only tokens (mostly particles) and a small JA stopword set. This is explicitly a heuristic, not morphological segmentation (no MeCab — out of scope).
- **Top words**: count, sort by count desc then word asc, take top N (default 10), only counts ≥ 2.
- **Adjacent duplicates**: over the filtered token stream, report any token equal to its predecessor, recording the index of the second occurrence.

### Readability (FR-004)
- **EN Flesch Reading Ease**: `206.835 − 1.015 × (words/sentences) − 84.6 × (syllables/words)`. Syllables via heuristic: count vowel groups per word, subtract silent trailing `e`, floor at 1 per word. Degenerate inputs (0 words or 0 sentences) ⇒ score `0.0` sentinel and components zeroed.
- **JA heuristic**: `mean_sentence_chars` = total non-space chars / sentence_count; `kanji_ratio` = kanji chars / total non-space chars. Composite `score = 100 − mean_sentence_chars − 100 × kanji_ratio`, clamped to [0,100]. Higher = easier. **This is an unvalidated heuristic** (longer sentences and denser kanji are treated as harder); the `note` field states this. Degenerate inputs ⇒ score `0.0`.

## API Design

| Surface | Signature | Description |
|---------|-----------|-------------|
| Rust core | `analyze(text: &str, lang: Language) -> AnalysisReport` | Pure, testable entry point |
| Rust core | `Language::resolve(code: &str, text: &str) -> Language` | "en"/"ja"/"auto"/unknown → Language |
| WASM | `analyze(text: &str, language: &str) -> JsValue` | JS entry; `language` ∈ {"en","ja","auto"} |

## Error Handling
- Empty / whitespace-only text ⇒ zeroed report, no panic (US-001, US-005).
- Division-by-zero guarded in stats and readability (US-003).
- Unknown language code ⇒ auto-detect fallback (US-004).
- WASM layer never returns `Err`; degenerate inputs map to defined zero values.

## Security Considerations
- No network I/O, no filesystem, no `unsafe`. Input is treated as opaque text; no eval, no injection surface.
- Demo page uses ES module import of local `pkg/` only.

## Testing Strategy
- **Unit (cargo test, native):**
  - Segmentation: EN fixture with abbreviations asserts exact sentence count; JA fixture asserts count incl. newline splits.
  - Stats: known input (e.g. lengths [1,2,3]) asserts mean/variance/stdev/min/max exactly.
  - Repetition: seeded text with a thrice-repeated content word and an adjacent duplicate asserts detection.
  - Readability: EN fixture asserts Flesch in an expected range; JA fixture asserts heuristic in [0,100] with expected component ordering.
  - Language: explicit param and auto-detection both asserted.
  - Degenerate: empty string returns zeroed report without panic.
- **WASM build verification:** `wasm-pack build --target web` emits `pkg/`.
- **Manual E2E:** load `www/index.html` over `python3 -m http.server`, paste EN and JA fixtures, confirm report renders.
