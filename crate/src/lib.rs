//! Proserhythm core — browser-local writing-analysis engine.
//!
//! Pure Rust analysis (testable via `cargo test`) plus an optional
//! `wasm-bindgen` layer (feature `wasm`, on by default) exposing `analyze`.

pub mod lang;
pub mod metrics;
pub mod report;
pub mod segment;

pub use lang::Language;
pub use report::{analyze, AnalysisReport};

#[cfg(feature = "wasm")]
mod wasm_api {
    use crate::lang::Language;
    use crate::report;
    use wasm_bindgen::prelude::*;

    /// Analyze `text` under `language` ("en" | "ja" | "auto") and return the
    /// report as a plain JS object. Never throws; degenerate input yields zeros.
    #[wasm_bindgen]
    pub fn analyze(text: &str, language: &str) -> Result<JsValue, JsValue> {
        let lang = Language::resolve(language, text);
        let report = report::analyze(text, lang);
        serde_wasm_bindgen::to_value(&report).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Library version string, for the demo footer.
    #[wasm_bindgen]
    pub fn version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }
}
