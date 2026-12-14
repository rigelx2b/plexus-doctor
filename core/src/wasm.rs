//! JavaScript entry points (wasm-bindgen). All results are JSON strings.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn inspect_jar(name: &str, bytes: Vec<u8>) -> String {
    crate::inspect_jar_json(name, bytes)
}

#[wasm_bindgen]
pub fn analyze(reports_json: &str, options_json: &str) -> String {
    crate::analyze_json(reports_json, options_json)
}

#[wasm_bindgen]
pub fn analyze_crash(text: &str, reports_json: &str) -> String {
    crate::analyze_crash_json(text, reports_json)
}

#[wasm_bindgen]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
