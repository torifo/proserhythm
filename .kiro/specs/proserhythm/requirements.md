# Proserhythm Requirements

## Overview
Proserhythm is a browser-local writing-analysis engine for authors. From a single Rust core compiled to WebAssembly, it analyzes prose for sentence-length rhythm, repetition, and readability, in both Japanese (JA) and English (EN). It is the creative-writing companion to the vocabulary tool `wording-stock`. All analysis runs in the browser via WASM; no text is sent to any server.

## Personas
- **Author**: a novelist/essayist who wants feedback on the rhythm and texture of their prose.
- **Bilingual writer**: writes in either EN or JA and needs language-appropriate metrics.

## User Stories

### US-001: Analyze prose rhythm
**As an** author **I want to** see the distribution and variance of my sentence lengths **So that** I can detect monotony and improve rhythm.

**Acceptance Criteria:**
- WHEN the author submits a non-empty text THE SYSTEM SHALL return sentence count, mean, variance, standard deviation, min, and max sentence length.
- WHEN sentence-length variance is below a documented threshold relative to the mean THE SYSTEM SHALL flag the prose as "monotonous".
- IF the text contains zero detectable sentences THEN THE SYSTEM SHALL return a report with sentence count 0 and zeroed statistics without panicking.

### US-002: Detect repetition
**As an** author **I want to** see over-used content words and adjacent duplicate words **So that** I can remove unintended repetition.

**Acceptance Criteria:**
- WHEN the author submits a text THE SYSTEM SHALL return the top-N repeated content words with their counts, ordered by descending count.
- WHEN a word appears twice in immediate succession THE SYSTEM SHALL report it as an adjacent duplicate.
- WHEN computing repeated content words THE SYSTEM SHALL exclude common stopwords for the active language.

### US-003: Readability per language
**As a** bilingual writer **I want to** get one readability measure appropriate to my language **So that** I can gauge how accessible my prose is.

**Acceptance Criteria:**
- WHEN the active language is EN THE SYSTEM SHALL compute the Flesch Reading Ease score.
- WHEN the active language is JA THE SYSTEM SHALL compute a documented heuristic (mean sentence length in characters combined with kanji ratio) and label it explicitly as a heuristic, not a validated index.
- IF the readability inputs are degenerate (zero sentences or zero words) THEN THE SYSTEM SHALL return a defined sentinel value rather than divide by zero.

### US-004: Language selection
**As a** bilingual writer **I want to** control which language rules are applied **So that** segmentation and readability match my text.

**Acceptance Criteria:**
- WHEN the caller passes an explicit language ("en" or "ja") THE SYSTEM SHALL use that language's rules.
- WHEN the caller passes "auto" THE SYSTEM SHALL detect language via character-class heuristics (presence of CJK characters implies JA, otherwise EN).
- WHEN an unknown language code is passed THE SYSTEM SHALL fall back to auto-detection.

### US-005: Run locally in the browser
**As an** author **I want to** paste text into a local web page and see the report **So that** I can analyze prose without any network access.

**Acceptance Criteria:**
- WHEN the demo page loads THE SYSTEM SHALL import the locally built WASM package with no CDN or network request.
- WHEN the author clicks "Analyze" THE SYSTEM SHALL render the full report (rhythm, repetition, readability) in the page.
- IF the textarea is empty THEN THE SYSTEM SHALL display a notice and not crash.

## Functional Requirements

### FR-001: Sentence segmentation
**Priority:** P0 | **Persona:** Author
- WHEN language is EN THE SYSTEM SHALL split sentences on `.`, `!`, `?` while not splitting on a curated set of abbreviations (e.g. `Mr.`, `Dr.`, `Mrs.`, `Ms.`, `vs.`, `etc.`, `e.g.`, `i.e.`, `St.`, `Inc.`).
- WHEN language is JA THE SYSTEM SHALL split sentences on `。`, `！`, `？` and on hard newlines.
**Rationale:** Sentence boundaries are the foundation of every downstream metric.

### FR-002: Sentence-length statistics
**Priority:** P0 | **Persona:** Author
- WHEN sentences are segmented THE SYSTEM SHALL measure length in words (EN) or in characters (JA) and compute count, mean, population variance, population standard deviation, min, and max.
**Rationale:** These are the rhythm primitives.

### FR-003: Repetition detection
**Priority:** P0 | **Persona:** Author
- WHEN tokenizing for repetition THE SYSTEM SHALL lowercase EN tokens, strip surrounding punctuation, drop stopwords, and count remaining content words.
- WHEN scanning adjacent tokens THE SYSTEM SHALL report identical consecutive content words as adjacent duplicates.
**Rationale:** Repetition is a primary editing signal.

### FR-004: Readability
**Priority:** P0 | **Persona:** Bilingual writer
- WHEN language is EN THE SYSTEM SHALL compute Flesch Reading Ease = 206.835 − 1.015 × (words/sentences) − 84.6 × (syllables/words), using a heuristic syllable counter.
- WHEN language is JA THE SYSTEM SHALL compute a heuristic score derived from mean sentence length in characters and kanji ratio, returning the components alongside the composite.
**Rationale:** One readability measure per language is the MVP scope.

### FR-005: WASM API surface
**Priority:** P0 | **Persona:** Author (via demo page)
- WHEN called from JavaScript THE SYSTEM SHALL expose an `analyze(text, language)` function returning the report as a JSON-serializable object.
**Rationale:** The browser demo needs a single stable entry point.

## Non-Functional Requirements
- **Performance:** Analyze a 10,000-character document in under 100 ms on a modern laptop browser.
- **Privacy:** No network calls; all computation in-browser via WASM. No telemetry.
- **Portability:** Builds with `wasm-pack build --target web` on Rust 1.94.1; native `cargo test` passes for the same core logic.
- **Scope guardrails:** No morphological analyzer (no MeCab), no grammar checking, no publishing, no UI polish.
