//! Runs the checks on real mod jars from Maven Central (`scripts/fetch-fixtures.sh`). Skips when they are missing.

use doctor_core::{analyze, jar, model::FileKind};
use std::path::PathBuf;

fn load(names: &[&str]) -> Option<Vec<doctor_core::model::JarReport>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tests/cache/mods");
    let mut out = vec![];
    for n in names {
        let bytes = std::fs::read(dir.join(n)).ok()?;
        out.push(jar::inspect(n, bytes));
    }
    Some(out)
}

fn run(names: &[&str], mc: &str) -> Option<analyze::Report> {
    let jars = load(names)?;
    let opts: analyze::Options =
        serde_json::from_value(serde_json::json!({ "minecraft": mc })).unwrap();
    Some(analyze::analyze(&jars, &opts))
}

fn kinds(r: &analyze::Report) -> Vec<String> {
    r.issues.iter().map(|i| i.kind.clone()).collect()
}

#[test]
fn reads_real_metadata() {
    let Some(j) = load(&[
        "adventure-platform-fabric-7.3.0.jar",
        "adventure-platform-neoforge-7.3.0.jar",
        "mixinextras-forge-0.5.5.jar",
    ]) else {
        eprintln!("skipped: run scripts/fetch-fixtures.sh");
        return;
    };
    assert_eq!(j[0].kind, FileKind::Mod);
    assert_eq!(
        j[0].top_mods().next().unwrap().id,
        "adventure-platform-fabric"
    );
    assert!(j[0].mods.len() > 1, "jar-in-jar mods are read");
    assert!(!j[0].mixins.touches.is_empty(), "Mixins are read");
    assert_eq!(
        j[1].top_mods().next().unwrap().loader,
        doctor_core::model::Loader::NeoForge
    );
    assert_eq!(j[2].kind, FileKind::Library);
}

#[test]
fn fabric_api_modules_become_one_issue() {
    let Some(r) = run(&["adventure-platform-fabric-6.3.0.jar"], "") else {
        return;
    };
    let missing: Vec<_> = r
        .issues
        .iter()
        .filter(|i| i.kind == "missing-dep")
        .collect();
    assert_eq!(missing.len(), 1, "{:?}", kinds(&r));
    assert_eq!(missing[0].params["dep"], "fabric-api");
    assert_eq!(missing[0].params["fabricApi"], true);
}

#[test]
fn duplicates_and_mixed_loaders() {
    let Some(r) = run(
        &[
            "mixinextras-fabric-0.4.1.jar",
            "mixinextras-fabric-0.5.5.jar",
            "adventure-platform-neoforge-7.3.0.jar",
        ],
        "",
    ) else {
        return;
    };
    let k = kinds(&r);
    assert!(k.contains(&"duplicate-mod".into()), "{k:?}");
    assert!(k.contains(&"mixed-loaders".into()), "{k:?}");
    assert_eq!(r.loaders.verdict, "plexus");
    assert!(
        !k.iter().any(|x| x.starts_with("mixin-overwrite")),
        "same mod twice is a duplicate, not a Mixin clash: {k:?}"
    );
}

#[test]
fn wrong_minecraft_version() {
    let Some(r) = run(&["fabric-permissions-api-0.7.2.jar"], "1.20.1") else {
        return;
    };
    assert!(
        kinds(&r).contains(&"wrong-minecraft".into()),
        "{:?}",
        kinds(&r)
    );
}
