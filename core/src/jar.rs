//! Read one file dropped on the page: a mod jar (with its bundled jars), or something that is not a mod.

use crate::meta::{self, Parsed};
use crate::mixin;
use crate::model::{FileKind, JarReport, Loader, MixinSummary, ModInfo};
use std::collections::BTreeSet;
use std::io::{Cursor, Read};
use zip::ZipArchive;

const MAX_ENTRY: u64 = 48 * 1024 * 1024;
const MAX_DEPTH: u32 = 3;
const MAX_PACKAGES: usize = 3000;

struct Jar {
    zip: ZipArchive<Cursor<Vec<u8>>>,
    names: Vec<String>,
}

impl Jar {
    fn open(bytes: Vec<u8>) -> Result<Jar, String> {
        let zip = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let names = zip.file_names().map(|s| s.to_string()).collect();
        Ok(Jar { zip, names })
    }

    fn has(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name)
    }

    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let name = name.trim_start_matches('/');
        let mut f = self.zip.by_name(name).ok()?;
        if f.size() > MAX_ENTRY {
            return None;
        }
        let mut buf = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut buf).ok()?;
        Some(buf)
    }

    fn read_text(&mut self, name: &str) -> Option<String> {
        self.read(name)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
    }
}

/// Inspect one file. Never fails: an unreadable file comes back as `FileKind::Broken`.
pub fn inspect(file: &str, bytes: Vec<u8>) -> JarReport {
    let size = bytes.len() as u64;
    let mut report = JarReport {
        file: file.to_string(),
        size,
        kind: FileKind::NoMetadata,
        mods: vec![],
        mixins: MixinSummary::default(),
        packages: vec![],
        read_errors: vec![],
        note: String::new(),
    };
    let mut jar = match Jar::open(bytes) {
        Ok(j) => j,
        Err(e) => {
            report.kind = FileKind::Broken;
            report.read_errors.push(format!("zip: {e}"));
            return report;
        }
    };
    let mut configs: Vec<(String, String, String)> = Vec::new();
    read_mods(&mut jar, None, 0, &mut report, &mut configs);

    // Mixins of the top jar (bundled jars are read inside read_mods).
    let mut summary = MixinSummary::default();
    for owner in configs.iter().map(|c| c.2.clone()).collect::<BTreeSet<_>>() {
        let list: Vec<(String, String)> = configs
            .iter()
            .filter(|c| c.2 == owner)
            .map(|c| (c.0.clone(), c.1.clone()))
            .collect();
        let mut s = mixin::summarize(&list, &mut |p| jar.read(p));
        for t in &mut s.touches {
            t.mod_id = owner.clone();
        }
        merge(&mut summary, s);
    }
    merge(&mut summary, std::mem::take(&mut report.mixins));
    report.mixins = summary;

    // Packages of the jar's own classes, for matching stack frames to this file.
    let mut pk: BTreeSet<String> = BTreeSet::new();
    for n in &jar.names {
        if n.ends_with(".class") && !n.starts_with("META-INF/") {
            if let Some((dir, _)) = n.rsplit_once('/') {
                pk.insert(dir.to_string());
                if pk.len() >= MAX_PACKAGES {
                    break;
                }
            }
        }
    }
    report.packages = pk.into_iter().collect();

    if !report.mods.is_empty() {
        report.kind = FileKind::Mod;
        return report;
    }
    classify_non_mod(&mut jar, &mut report);
    report
}

fn merge(into: &mut MixinSummary, s: MixinSummary) {
    into.configs.extend(s.configs);
    into.classes += s.classes;
    into.targets += s.targets;
    into.touches.extend(s.touches);
}

/// Read the metadata of `jar` (the top file or a bundled one) and of the jars it bundles.
fn read_mods(
    jar: &mut Jar,
    bundled_by: Option<&str>,
    depth: u32,
    report: &mut JarReport,
    configs: &mut Vec<(String, String, String)>,
) {
    let manifest = jar.read_text("META-INF/MANIFEST.MF").unwrap_or_default();
    let jar_version = meta::manifest_value(&manifest, "Implementation-Version").unwrap_or_default();
    let mut parsed: Vec<Parsed> = Vec::new();
    let mut errors = Vec::new();

    let fabric = jar
        .read_text("fabric.mod.json")
        .map(|t| meta::parse_fabric(&t));
    let quilt = jar
        .read_text("quilt.mod.json")
        .map(|t| meta::parse_quilt(&t));
    let forge = jar
        .read_text("META-INF/mods.toml")
        .map(|t| meta::parse_mods_toml(&t, false, &jar_version));
    let neo = jar
        .read_text("META-INF/neoforge.mods.toml")
        .map(|t| meta::parse_mods_toml(&t, true, &jar_version));
    let plexus = jar
        .read_text("plexus.mod.json")
        .map(|t| meta::parse_plexus(&t));
    for (file, res) in [
        ("fabric.mod.json", fabric),
        ("quilt.mod.json", quilt),
        ("META-INF/mods.toml", forge),
        ("META-INF/neoforge.mods.toml", neo),
        ("plexus.mod.json", plexus),
    ] {
        match res {
            Some(Ok(p)) => parsed.push(p),
            Some(Err(e)) => errors.push(format!("{file}: {e}")),
            None => {}
        }
    }
    // A jar with both quilt.mod.json and fabric.mod.json for the same id is one mod; Fabric's entry is the one more
    // loaders read, so keep it and drop Quilt's copy.
    let fabric_ids: BTreeSet<String> = parsed
        .iter()
        .flat_map(|p| p.mods.iter())
        .filter(|m| m.loader == Loader::Fabric)
        .map(|m| m.id.clone())
        .collect();
    for p in &mut parsed {
        p.mods
            .retain(|m| !(m.loader == Loader::Quilt && fabric_ids.contains(&m.id)));
    }
    // mods.toml and neoforge.mods.toml for the same id (one jar for Forge and NeoForge): keep both, they are for
    // different loaders.

    let mut nested: Vec<String> = Vec::new();
    let mut new_mods: Vec<ModInfo> = Vec::new();
    for p in parsed {
        let first_id = p.mods.first().map(|m| m.id.clone()).unwrap_or_default();
        for (cfg, side) in p.mixin_configs {
            configs.push((cfg, side, first_id.clone()));
        }
        nested.extend(p.nested_jars);
        new_mods.extend(p.mods);
    }
    if let Some(mc) = meta::manifest_value(&manifest, "MixinConfigs") {
        let owner = new_mods
            .iter()
            .find(|m| matches!(m.loader, Loader::Forge | Loader::NeoForge))
            .or(new_mods.first())
            .map(|m| m.id.clone())
            .unwrap_or_default();
        for c in mc.split(',') {
            let c = c.trim();
            if !c.is_empty() && !configs.iter().any(|x| x.0 == c) {
                configs.push((c.to_string(), String::new(), owner.clone()));
            }
        }
    }
    if let Some(t) = jar.read_text("META-INF/jarjar/metadata.json") {
        nested.extend(meta::parse_jarjar(&t));
    }
    for n in &jar.names {
        if (n.starts_with("META-INF/jars/") || n.starts_with("META-INF/jarjar/"))
            && n.ends_with(".jar")
            && !nested.contains(n)
        {
            nested.push(n.clone());
        }
    }
    let top_id = bundled_by
        .map(|s| s.to_string())
        .or_else(|| new_mods.first().map(|m| m.id.clone()));
    for m in &mut new_mods {
        if bundled_by.is_some() {
            m.bundled_by = top_id.clone();
        }
    }
    if bundled_by.is_none() {
        report.read_errors.extend(errors);
    }
    report.mods.extend(new_mods);

    if depth >= MAX_DEPTH {
        return;
    }
    let mut seen = BTreeSet::new();
    for path in nested {
        if !seen.insert(path.clone()) {
            continue;
        }
        let Some(bytes) = jar.read(&path) else {
            continue;
        };
        let Ok(mut inner) = Jar::open(bytes) else {
            continue;
        };
        let owner = top_id.clone().unwrap_or_default();
        let mut inner_configs = Vec::new();
        read_mods(
            &mut inner,
            Some(&owner),
            depth + 1,
            report,
            &mut inner_configs,
        );
        // Bundled jars' Mixins count too (Fabric API's modules, for example), credited to the bundled mod.
        for owner_id in inner_configs
            .iter()
            .map(|c| c.2.clone())
            .collect::<BTreeSet<_>>()
        {
            let list: Vec<(String, String)> = inner_configs
                .iter()
                .filter(|c| c.2 == owner_id)
                .map(|c| (c.0.clone(), c.1.clone()))
                .collect();
            let mut s = mixin::summarize(&list, &mut |p| inner.read(p));
            for t in &mut s.touches {
                t.mod_id = owner_id.clone();
            }
            merge(&mut report.mixins, s);
        }
    }
}

fn classify_non_mod(jar: &mut Jar, report: &mut JarReport) {
    let manifest = jar.read_text("META-INF/MANIFEST.MF").unwrap_or_default();
    if let Some(t) = meta::manifest_value(&manifest, "FMLModType") {
        if matches!(t.as_str(), "LIBRARY" | "GAMELIBRARY" | "LANGPROVIDER") {
            report.kind = FileKind::Library;
            report.note = t.to_ascii_lowercase();
            return;
        }
    }
    for f in [
        "plugin.yml",
        "paper-plugin.yml",
        "bungee.yml",
        "velocity-plugin.json",
    ] {
        if jar.has(f) {
            report.kind = FileKind::Plugin;
            let text = jar.read_text(f).unwrap_or_default();
            report.note = text
                .lines()
                .find_map(|l| {
                    l.trim()
                        .strip_prefix("name:")
                        .map(|v| v.trim().trim_matches(['"', '\'']).to_string())
                })
                .or_else(|| {
                    meta::lenient_json(&text).ok().and_then(|v| {
                        v.get("name")
                            .and_then(|n| n.as_str())
                            .map(|s| s.to_string())
                    })
                })
                .unwrap_or_default();
            return;
        }
    }
    if jar
        .names
        .iter()
        .any(|n| n.starts_with("net/optifine/") || n.starts_with("optifine/"))
    {
        report.kind = FileKind::Optifine;
        return;
    }
    if jar.has("mcmod.info") {
        report.note = "legacy-forge".into();
        return;
    }
    let has_shaders = jar.names.iter().any(|n| {
        n.starts_with("shaders/")
            && (n.ends_with(".fsh")
                || n.ends_with(".vsh")
                || n.ends_with(".glsl")
                || n.ends_with("shaders.properties"))
    });
    if has_shaders && !jar.has("pack.mcmeta") {
        report.kind = FileKind::ShaderPack;
        return;
    }
    if jar.has("pack.mcmeta") {
        let has_data = jar.names.iter().any(|n| n.starts_with("data/"));
        let has_assets = jar.names.iter().any(|n| n.starts_with("assets/"));
        let has_classes = jar.names.iter().any(|n| n.ends_with(".class"));
        if !has_classes {
            report.kind = if has_data && !has_assets {
                FileKind::DataPack
            } else {
                FileKind::ResourcePack
            };
        }
    }
}
