//! Plexus Doctor core: reads Minecraft mod jars and crash logs, and reports problems. Runs in the browser as
//! WebAssembly (feature `wasm`) and natively in tests.

pub mod analyze;
pub mod classfile;
pub mod crash;
pub mod jar;
pub mod meta;
pub mod mixin;
pub mod model;
pub mod version;

#[cfg(feature = "wasm")]
mod wasm;

use model::JarReport;

/// Reads one dropped file. Returns the `JarReport` as JSON.
pub fn inspect_jar_json(name: &str, bytes: Vec<u8>) -> String {
    serde_json::to_string(&jar::inspect(name, bytes))
        .unwrap_or_else(|e| format!("{{\"error\":{:?}}}", e.to_string()))
}

fn reports(json: &str) -> Vec<JarReport> {
    serde_json::from_str(json).unwrap_or_default()
}

/// Checks all files together. `reports_json` is a JSON array of `JarReport`, `options_json` an `analyze::Options`.
pub fn analyze_json(reports_json: &str, options_json: &str) -> String {
    let jars = reports(reports_json);
    let opts: analyze::Options = serde_json::from_str(options_json).unwrap_or_default();
    serde_json::to_string(&analyze::analyze(&jars, &opts))
        .unwrap_or_else(|e| format!("{{\"error\":{:?}}}", e.to_string()))
}

/// Reads a crash log or crash report. `reports_json` may be `[]`, or the reports of the mods folder to name mods better.
pub fn analyze_crash_json(text: &str, reports_json: &str) -> String {
    let jars = reports(reports_json);
    serde_json::to_string(&crash::analyze_crash(text, &jars))
        .unwrap_or_else(|e| format!("{{\"error\":{:?}}}", e.to_string()))
}
