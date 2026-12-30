[日本語](./README.md) ・ [**English**](./README.en.md)

# Prose Rhythm Analysis Engine (proserhythm)

<!-- tech-stack:start (auto-generated) -->
<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white" alt="WebAssembly">
</p>
<!-- tech-stack:end -->

A writing-analysis engine for authors. It analyzes prose for **sentence-length rhythm**, **repetition**,
and **readability**, in both **Japanese and English**. One Rust core compiled to WebAssembly runs
**entirely in the browser** (nothing is sent to a server).

**Open**: https://torifo.github.io/proserhythm/

## Run locally
```sh
cd crate && wasm-pack build --target web --out-dir ../www/pkg   # generates pkg/
cd ../www && python3 -m http.server 8000                        # → http://localhost:8000/
```
Paste text, choose a language (auto / EN / JA), and analyze. Everything is computed in-page.

## Metrics
- **Sentence-length rhythm**: count, mean, variance/stdev, min/max, plus a monotony indicator from low variance.
- **Repetition**: over-used content words and adjacent duplicate words.
- **Readability**: EN uses **Flesch Reading Ease**. JA uses a **heuristic** based on character count and kanji ratio (labelled `ja_heuristic` — not a validated index).
- **EN/JA**: EN splits on `. ! ?` (abbreviation-aware); JA splits on `。！？` and newlines. JA uses character-class heuristics, not MeCab.

## Stack
- **Core**: Rust (minimal deps, no morphological analyzer)
- **WASM**: wasm-bindgen + wasm-pack (exports `analyze(text, language)` / `version()`)
- **Front end**: plain HTML (no CDN, no network)

## Development

### 1. Toolchain
```sh
rustup target add wasm32-unknown-unknown
brew install wasm-pack    # or: cargo install wasm-pack
```

### 2. Test and build
```sh
cd crate && cargo test --no-default-features     # all tests (40, EN/JA)
wasm-pack build --target web --out-dir ../www/pkg
```

> Out of scope: full morphological analysis, grammar checking, publishing. The JA readability score is a rough heuristic, not a validated index.

## License

© 2026 torifo. All rights reserved.

Unauthorized use, modification, or redistribution is not permitted.
