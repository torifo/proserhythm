# Proserhythm Tasks

## Implementation Plan

### Wave 1 (parallel — no dependencies)
- [x] **Task 1.1**: Crate scaffold
  - What: `crate/Cargo.toml` (`cdylib` + `rlib`), lib root, serde deps, wasm deps behind defaults.
  - Files: `crate/Cargo.toml`, `crate/src/lib.rs`
  - Done when: `cargo build` succeeds.
  - Depends on: none
- [x] **Task 1.2**: Language model
  - What: `Language` enum, `resolve`, CJK detection, stopword sets.
  - Files: `crate/src/lang.rs`
  - Done when: detection unit tests pass.
  - Depends on: none

### Wave 2 (after Wave 1)
- [x] **Task 2.1**: Sentence segmentation (EN abbreviation-aware + JA)
  - Files: `crate/src/segment.rs`
  - Done when: segmentation tests pass on fixtures.
  - Depends on: 1.2
- [x] **Task 2.2**: Rhythm statistics
  - Files: `crate/src/metrics/rhythm.rs`
  - Done when: stats tests pass on known inputs.
  - Depends on: 2.1
- [x] **Task 2.3**: Repetition detection
  - Files: `crate/src/metrics/repetition.rs`
  - Done when: seeded-repeat tests pass.
  - Depends on: 1.2
- [x] **Task 2.4**: Readability (EN Flesch + JA heuristic)
  - Files: `crate/src/metrics/readability.rs`
  - Done when: readability range tests pass.
  - Depends on: 2.1, 1.2

### Wave 3 (after Wave 2)
- [x] **Task 3.1**: Report aggregation + `analyze`
  - Files: `crate/src/report.rs`, `crate/src/lib.rs`
  - Done when: end-to-end report test passes.
  - Depends on: 2.1–2.4
- [x] **Task 3.2**: WASM bindings
  - Files: `crate/src/lib.rs`
  - Done when: `wasm-pack build --target web` emits `pkg/`.
  - Depends on: 3.1

### Wave 4 (after Wave 3)
- [x] **Task 4.1**: Integration tests (EN + JA fixtures)
  - Files: `crate/tests/integration.rs`
  - Done when: `cargo test` all green.
  - Depends on: 3.1
- [x] **Task 4.2**: Local demo page
  - Files: `www/index.html`
  - Done when: page loads local `pkg/` and renders report.
  - Depends on: 3.2
- [x] **Task 4.3**: README run instructions
  - Files: `README.md`
  - Done when: documents native test + wasm build + serving the demo.
  - Depends on: 4.1, 4.2

## Progress
- Total: 11 tasks | Completed: 11 | In Progress: 0
