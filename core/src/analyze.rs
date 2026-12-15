//! Checks across all dropped files: loaders, duplicates, dependencies, Minecraft version, declared and known
//! conflicts, Mixin overlaps, files that are not mods.

use crate::model::*;
use crate::version::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const KNOWN_CONFLICTS: &str = include_str!("../../rules/known-conflicts.json");
const PLEXUS: &str = include_str!("../../rules/plexus.json");

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Options {
    /// Minecraft version to check against; empty = work it out from the mods.
    #[serde(default)]
    pub minecraft: String,
    /// "client", "server" or "" (don't check sides).
    #[serde(default)]
    pub side: String,
}

#[derive(Debug, Serialize)]
pub struct Candidate {
    pub version: String,
    pub fits: usize,
}

#[derive(Debug, Serialize)]
pub struct MinecraftInfo {
    pub chosen: String,
    pub inferred: bool,
    pub candidates: Vec<Candidate>,
    /// Top-level mods that say which Minecraft they need.
    pub with_requirement: usize,
}

#[derive(Debug, Serialize)]
pub struct LoaderInfo {
    pub present: Vec<Loader>,
    /// What can run this set: "fabric", "quilt", "forge", "neoforge", "plexus", "none" or "" (no mods).
    pub verdict: String,
    pub mixed: bool,
    /// Plexus support for the chosen Minecraft version: per loader "yes"/"limited"/"no", empty when unknown.
    pub plexus: BTreeMap<String, String>,
    pub plexus_supports_version: bool,
}

#[derive(Debug, Serialize)]
pub struct FileRow {
    pub file: String,
    pub kind: FileKind,
    pub loaders: Vec<Loader>,
    pub mods: Vec<ModInfo>,
    pub bundled: usize,
    pub mixin_classes: usize,
    /// "ok", "warning", "error".
    pub status: String,
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub minecraft: MinecraftInfo,
    pub loaders: LoaderInfo,
    pub files: Vec<FileRow>,
    pub issues: Vec<Issue>,
    pub counts: BTreeMap<String, usize>,
}

struct Provider<'a> {
    file: &'a str,
    m: &'a ModInfo,
}

fn builtin(id: &str, family: Family) -> bool {
    match id {
        "minecraft" | "java" | "mixinextras" => true,
        "fabricloader" | "fabric-loader" | "quilt_loader" | "quilt_base" | "plexus" => {
            family == Family::FabricLike
        }
        "forge" | "javafml" | "fml" | "mcp" => family == Family::Forge,
        "neoforge" | "fml_neoforge" => family == Family::NeoForge,
        _ => false,
    }
}

fn family_name(f: Family) -> &'static str {
    match f {
        Family::FabricLike => "fabric",
        Family::Forge => "forge",
        Family::NeoForge => "neoforge",
    }
}

pub fn analyze(jars: &[JarReport], opts: &Options) -> Report {
    let mut issues: Vec<Issue> = Vec::new();

    // ---------- index ----------
    let mut by_id: HashMap<&str, Vec<Provider>> = HashMap::new();
    for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
        for m in &j.mods {
            by_id
                .entry(m.id.as_str())
                .or_default()
                .push(Provider { file: &j.file, m });
            for p in &m.provides {
                by_id
                    .entry(p.as_str())
                    .or_default()
                    .push(Provider { file: &j.file, m });
            }
        }
    }
    let present_ids: BTreeSet<String> = {
        let mut s: BTreeSet<String> = by_id.keys().map(|k| k.to_string()).collect();
        if jars.iter().any(|j| j.kind == FileKind::Optifine) {
            s.insert("optifine".into());
        }
        s
    };

    // ---------- Minecraft version ----------
    let mut reqs: Vec<(&JarReport, &ModInfo, VersionReq)> = Vec::new();
    for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
        let mut seen = BTreeSet::new();
        for m in j.top_mods() {
            if let Some(d) = m
                .deps
                .iter()
                .find(|d| d.id == "minecraft" && d.kind == DepKind::Required)
            {
                if seen.insert(m.id.clone()) {
                    let r = d.req();
                    if !r.is_any() {
                        reqs.push((j, m, r));
                    }
                }
            }
        }
    }
    let mut cand_set: Vec<Version> = Vec::new();
    for (_, _, r) in &reqs {
        for v in r.mentioned_versions() {
            if v.is_numeric()
                && !v.is_pre_release()
                && v.release().len() >= 2
                && !cand_set
                    .iter()
                    .any(|c| c.compare(&v) == Some(Ordering::Equal))
            {
                cand_set.push(v);
            }
        }
    }
    let mut candidates: Vec<Candidate> = cand_set
        .iter()
        .map(|v| Candidate {
            version: v.raw.clone(),
            fits: reqs.iter().filter(|(_, _, r)| r.matches(v)).count(),
        })
        .collect();
    candidates.sort_by(|a, b| {
        b.fits.cmp(&a.fits).then_with(|| {
            Version::parse(&b.version)
                .compare(&Version::parse(&a.version))
                .unwrap_or(Ordering::Equal)
        })
    });
    candidates.retain(|c| c.fits > 0);
    candidates.truncate(12);
    let (chosen, inferred) = if !opts.minecraft.trim().is_empty() {
        (opts.minecraft.trim().to_string(), false)
    } else {
        (
            candidates
                .first()
                .map(|c| c.version.clone())
                .unwrap_or_default(),
            true,
        )
    };
    if !chosen.is_empty() {
        let cv = Version::parse(&chosen);
        let mut seen_files = BTreeSet::new();
        for (j, m, r) in &reqs {
            if !r.matches(&cv) && seen_files.insert(j.file.clone()) {
                issues.push(
                    Issue::new("wrong-minecraft", Severity::Error)
                        .file(&j.file)
                        .param("mod", m.name.clone())
                        .param("id", m.id.clone())
                        .param("range", r.raw.clone())
                        .param("minecraft", chosen.clone()),
                );
            }
        }
    }

    // ---------- loaders ----------
    let mut present: BTreeSet<Loader> = BTreeSet::new();
    let mut fixed: BTreeSet<Family> = BTreeSet::new();
    for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
        let loaders = j.loaders();
        present.extend(loaders.iter().copied());
        let fams: BTreeSet<Family> = loaders.iter().map(|l| l.family()).collect();
        if fams.len() == 1 {
            fixed.extend(fams);
        }
    }
    let has_quilt = present.contains(&Loader::Quilt)
        && jars
            .iter()
            .any(|j| j.kind == FileKind::Mod && j.loaders() == vec![Loader::Quilt]);
    let has_plexus_mod = jars
        .iter()
        .any(|j| j.kind == FileKind::Mod && j.loaders() == vec![Loader::Plexus]);
    let plexus_cfg: Value = serde_json::from_str(PLEXUS).unwrap_or(Value::Null);
    let plexus_row: BTreeMap<String, String> = plexus_cfg
        .get("minecraft")
        .and_then(|m| m.get(&chosen))
        .and_then(|r| r.as_object())
        .map(|o| {
            o.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                .collect()
        })
        .unwrap_or_default();
    let plexus_supports_version = !plexus_row.is_empty();
    let mixed = fixed.len() > 1;
    let verdict = if fixed.is_empty() && present.is_empty() {
        String::new()
    } else if fixed.contains(&Family::Forge) && fixed.contains(&Family::NeoForge) {
        "none".to_string()
    } else if mixed || has_plexus_mod {
        "plexus".to_string()
    } else {
        let fam = fixed
            .iter()
            .next()
            .copied()
            .or_else(|| present.iter().next().map(|l| l.family()));
        match fam {
            Some(Family::FabricLike) => (if has_quilt { "quilt" } else { "fabric" }).to_string(),
            Some(Family::Forge) => "forge".to_string(),
            Some(Family::NeoForge) => "neoforge".to_string(),
            None => String::new(),
        }
    };
    if fixed.contains(&Family::Forge) && fixed.contains(&Family::NeoForge) {
        let forge_files: Vec<&str> = jars
            .iter()
            .filter(|j| j.kind == FileKind::Mod && j.loaders() == vec![Loader::Forge])
            .map(|j| j.file.as_str())
            .collect();
        let neo_files: Vec<&str> = jars
            .iter()
            .filter(|j| j.kind == FileKind::Mod && j.loaders() == vec![Loader::NeoForge])
            .map(|j| j.file.as_str())
            .collect();
        let mut i = Issue::new("forge-and-neoforge", Severity::Error)
            .param("forge", forge_files.len())
            .param("neoforge", neo_files.len())
            .param(
                "forgeFiles",
                json!(forge_files.iter().take(6).collect::<Vec<_>>()),
            )
            .param(
                "neoforgeFiles",
                json!(neo_files.iter().take(6).collect::<Vec<_>>()),
            );
        for f in forge_files.iter().chain(neo_files.iter()) {
            i = i.file(f);
        }
        issues.push(i);
    } else if mixed {
        let fams: Vec<&str> = fixed.iter().map(|f| family_name(*f)).collect();
        let mut i = Issue::new("mixed-loaders", Severity::Warning)
            .param("families", json!(fams))
            .param(
                "loaders",
                json!(present.iter().map(|l| l.name()).collect::<Vec<_>>()),
            )
            .param("minecraft", chosen.clone())
            .param("plexusSupports", plexus_supports_version);
        if let Some(neo) = plexus_row.get("neoforge") {
            if fixed.contains(&Family::NeoForge) && neo == "no" {
                i = i.param("neoforgeMissing", true);
            }
        }
        if has_quilt
            && plexus_row
                .get("quilt")
                .map(|q| q == "limited")
                .unwrap_or(false)
        {
            i = i.param("quiltLimited", true);
        }
        issues.push(i);
    }

    // ---------- duplicates ----------
    let mut top: BTreeMap<String, Vec<(&JarReport, &ModInfo)>> = BTreeMap::new();
    for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
        let mut ids_in_file = BTreeSet::new();
        for m in j.top_mods() {
            if ids_in_file.insert(m.id.clone()) {
                top.entry(m.id.clone()).or_default().push((j, m));
            }
        }
    }
    for (id, list) in &top {
        if list.len() < 2 {
            continue;
        }
        let fams: BTreeSet<Family> = list.iter().map(|(_, m)| m.loader.family()).collect();
        let kind = if fams.len() == 1 {
            "duplicate-mod"
        } else {
            "same-mod-two-loaders"
        };
        let sev = if fams.len() == 1 {
            Severity::Error
        } else {
            Severity::Warning
        };
        let mut i = Issue::new(kind, sev)
            .param("id", id.clone())
            .param("mod", list[0].1.name.clone())
            .param(
                "versions",
                json!(list
                    .iter()
                    .map(|(_, m)| m.version.clone())
                    .collect::<Vec<_>>()),
            )
            .param(
                "loaders",
                json!(list
                    .iter()
                    .map(|(_, m)| m.loader.name())
                    .collect::<Vec<_>>()),
            );
        for (j, _) in list {
            i = i.file(&j.file);
        }
        issues.push(i);
    }

    // ---------- dependencies and declared conflicts ----------
    let server = opts.side == "server";
    let mut missing: BTreeMap<(String, String), Issue> = BTreeMap::new();
    for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
        for m in &j.mods {
            let fam = m.loader.family();
            for d in &m.deps {
                if d.id == "minecraft" || builtin(&d.id, fam) {
                    continue;
                }
                if (server && d.side == Side::Client)
                    || (opts.side == "client" && d.side == Side::Server)
                {
                    continue;
                }
                let providers: Vec<&Provider> = by_id
                    .get(d.id.as_str())
                    .map(|v| v.iter().collect())
                    .unwrap_or_default();
                let same: Vec<&&Provider> = providers
                    .iter()
                    .filter(|p| p.m.loader.family() == fam)
                    .collect();
                let req = d.req();
                match d.kind {
                    DepKind::Required => {
                        if same.is_empty() {
                            // Bundled mods that need something their parent jar does not ship are reported once,
                            // for the parent.
                            let other: Vec<&&Provider> = providers
                                .iter()
                                .filter(|p| p.m.loader.family() != fam)
                                .collect();
                            let owner_name = m.bundled_by.clone().unwrap_or_else(|| m.name.clone());
                            let api = is_fabric_api(&d.id) && fam == Family::FabricLike;
                            let dep_name = if api {
                                "fabric-api".to_string()
                            } else {
                                d.id.clone()
                            };
                            let key = (dep_name.clone(), owner_name.clone());
                            if let Some(existing) = missing.get_mut(&key) {
                                if let Some(Value::Array(mods)) = existing.params.get_mut("modules")
                                {
                                    if !mods.iter().any(|x| x == &json!(d.id)) {
                                        mods.push(json!(d.id));
                                    }
                                }
                                continue;
                            }
                            let issue = if let Some(o) = other.first() {
                                Issue::new("dep-other-loader", Severity::Error)
                                    .param("otherLoader", o.m.loader.name())
                                    .param("otherFile", o.file)
                            } else {
                                Issue::new("missing-dep", Severity::Error)
                            };
                            let issue = issue
                                .file(&j.file)
                                .param("mod", owner_name)
                                .param("loader", m.loader.name())
                                .param("dep", dep_name)
                                .param(
                                    "range",
                                    if req.is_any() || api {
                                        String::new()
                                    } else {
                                        d.range.clone()
                                    },
                                )
                                .param("fabricApi", api)
                                .param(
                                    "modules",
                                    if api && d.id != "fabric-api" {
                                        json!([d.id])
                                    } else {
                                        json!([])
                                    },
                                );
                            missing.insert(key, issue);
                        } else if !req.is_any() {
                            let ok = same.iter().any(|p| {
                                let v = p.m.version();
                                !v.is_numeric() || req.matches(&v)
                            });
                            if !ok {
                                issues.push(
                                    Issue::new("dep-version", Severity::Error)
                                        .file(&j.file)
                                        .file(same[0].file)
                                        .param("mod", m.name.clone())
                                        .param("dep", d.id.clone())
                                        .param("depName", same[0].m.name.clone())
                                        .param("range", d.range.clone())
                                        .param("found", same[0].m.version.clone()),
                                );
                            }
                        }
                    }
                    DepKind::Optional | DepKind::Recommends => {
                        if !same.is_empty() && !req.is_any() && m.bundled_by.is_none() {
                            let ok = same.iter().any(|p| {
                                let v = p.m.version();
                                !v.is_numeric() || req.matches(&v)
                            });
                            if !ok {
                                issues.push(
                                    Issue::new("optional-dep-version", Severity::Warning)
                                        .file(&j.file)
                                        .file(same[0].file)
                                        .param("mod", m.name.clone())
                                        .param("dep", d.id.clone())
                                        .param("depName", same[0].m.name.clone())
                                        .param("range", d.range.clone())
                                        .param("found", same[0].m.version.clone()),
                                );
                            }
                        }
                    }
                    DepKind::Breaks | DepKind::Conflicts | DepKind::Incompatible => {
                        for p in &same {
                            if p.file == j.file {
                                continue;
                            }
                            let v = p.m.version();
                            if req.is_any() || !v.is_numeric() || req.matches(&v) {
                                let sev = if d.kind == DepKind::Conflicts {
                                    Severity::Warning
                                } else {
                                    Severity::Error
                                };
                                issues.push(
                                    Issue::new("declared-conflict", sev)
                                        .file(&j.file)
                                        .file(p.file)
                                        .param("mod", m.name.clone())
                                        .param("other", p.m.name.clone())
                                        .param("otherId", p.m.id.clone())
                                        .param(
                                            "range",
                                            if req.is_any() {
                                                String::new()
                                            } else {
                                                d.range.clone()
                                            },
                                        )
                                        .param("hard", d.kind != DepKind::Conflicts),
                                );
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    issues.extend(missing.into_values());

    // ---------- known conflicts ----------
    if let Ok(kc) = serde_json::from_str::<Value>(KNOWN_CONFLICTS) {
        if let Some(pairs) = kc.get("pairs").and_then(|p| p.as_array()) {
            for p in pairs {
                let ids = |k: &str| -> Vec<String> {
                    p.get(k)
                        .and_then(|a| a.as_array())
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default()
                };
                for a in ids("a") {
                    if !present_ids.contains(&a) {
                        continue;
                    }
                    for b in ids("b") {
                        if !present_ids.contains(&b) {
                            continue;
                        }
                        let files_of = |id: &str| -> Vec<String> {
                            if id == "optifine" {
                                jars.iter()
                                    .filter(|j| j.kind == FileKind::Optifine)
                                    .map(|j| j.file.clone())
                                    .collect()
                            } else {
                                by_id
                                    .get(id)
                                    .map(|v| v.iter().map(|p| p.file.to_string()).collect())
                                    .unwrap_or_default()
                            }
                        };
                        let name_of = |id: &str| -> String {
                            if id == "optifine" {
                                "OptiFine".into()
                            } else {
                                by_id
                                    .get(id)
                                    .and_then(|v| v.first())
                                    .map(|p| p.m.name.clone())
                                    .unwrap_or(id.into())
                            }
                        };
                        let sev = if p.get("severity").and_then(|s| s.as_str()) == Some("warning") {
                            Severity::Warning
                        } else {
                            Severity::Error
                        };
                        let mut i = Issue::new("known-conflict", sev)
                            .param("a", name_of(&a))
                            .param("b", name_of(&b))
                            .param("reason", p.get("reason").cloned().unwrap_or(Value::Null));
                        for f in files_of(&a).iter().chain(files_of(&b).iter()) {
                            i = i.file(f);
                        }
                        issues.push(i);
                    }
                }
            }
        }
    }

    // ---------- sides ----------
    if server {
        for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
            if let Some(m) = j.top_mods().find(|m| m.side == Side::Client) {
                issues.push(
                    Issue::new("client-only-on-server", Severity::Error)
                        .file(&j.file)
                        .param("mod", m.name.clone()),
                );
            }
        }
    }

    // ---------- Mixin overlaps ----------
    mixin_overlaps(jars, &chosen, &mut issues);

    // ---------- files that are not mods ----------
    for j in jars {
        let issue = match j.kind {
            FileKind::Broken => Some(Issue::new("broken-jar", Severity::Error)),
            FileKind::Plugin => {
                Some(Issue::new("plugin-in-mods", Severity::Error).param("name", j.note.clone()))
            }
            FileKind::ResourcePack => Some(Issue::new("resource-pack-in-mods", Severity::Warning)),
            FileKind::DataPack => Some(Issue::new("data-pack-in-mods", Severity::Warning)),
            FileKind::ShaderPack => Some(Issue::new("shader-pack-in-mods", Severity::Warning)),
            FileKind::Optifine => Some(Issue::new("optifine", Severity::Warning).param(
                "fabric",
                present.contains(&Loader::Fabric) || present.contains(&Loader::Quilt),
            )),
            FileKind::NoMetadata if j.note == "legacy-forge" => {
                Some(Issue::new("legacy-forge-mod", Severity::Error))
            }
            FileKind::NoMetadata if j.read_errors.is_empty() => {
                Some(Issue::new("no-metadata", Severity::Warning))
            }
            _ => None,
        };
        if let Some(i) = issue {
            issues.push(i.file(&j.file));
        }
        if !j.read_errors.is_empty() {
            issues.push(
                Issue::new("metadata-unreadable", Severity::Warning)
                    .file(&j.file)
                    .param("detail", j.read_errors.join("; ")),
            );
        }
    }

    issues.sort_by(|a, b| a.severity.cmp(&b.severity));

    // ---------- rows ----------
    let files: Vec<FileRow> = jars
        .iter()
        .map(|j| {
            let worst = issues
                .iter()
                .filter(|i| i.files.contains(&j.file))
                .map(|i| i.severity)
                .min();
            let status = match worst {
                Some(Severity::Error) => "error",
                Some(Severity::Warning) => "warning",
                _ => "ok",
            };
            FileRow {
                file: j.file.clone(),
                kind: j.kind,
                loaders: j.loaders(),
                mods: j
                    .top_mods()
                    .cloned()
                    .map(|mut m| {
                        m.deps.clear();
                        m
                    })
                    .collect(),
                bundled: j.mods.iter().filter(|m| m.bundled_by.is_some()).count(),
                mixin_classes: j.mixins.classes,
                status: status.into(),
                note: j.note.clone(),
            }
        })
        .collect();

    let mut counts = BTreeMap::new();
    counts.insert("files".into(), jars.len());
    counts.insert(
        "mods".into(),
        jars.iter().filter(|j| j.kind == FileKind::Mod).count(),
    );
    counts.insert(
        "bundled".into(),
        jars.iter()
            .map(|j| j.mods.iter().filter(|m| m.bundled_by.is_some()).count())
            .sum(),
    );
    counts.insert(
        "mixinClasses".into(),
        jars.iter().map(|j| j.mixins.classes).sum(),
    );
    counts.insert(
        "errors".into(),
        issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count(),
    );
    counts.insert(
        "warnings".into(),
        issues
            .iter()
            .filter(|i| i.severity == Severity::Warning)
            .count(),
    );
    counts.insert(
        "infos".into(),
        issues
            .iter()
            .filter(|i| i.severity == Severity::Info)
            .count(),
    );

    Report {
        minecraft: MinecraftInfo {
            chosen,
            inferred,
            candidates,
            with_requirement: reqs.len(),
        },
        loaders: LoaderInfo {
            present: present.into_iter().collect(),
            verdict,
            mixed,
            plexus: plexus_row,
            plexus_supports_version,
        },
        files,
        issues,
        counts,
    }
}

/// Name space a Mixin target lives in: Fabric/Quilt mods use intermediary names before 26.1, Forge uses SRG before
/// 1.20.5, and from there on (and everything from 26.1, which ships without obfuscation) names are Mojang's.
fn namespace(loader: Loader, minecraft: &str) -> &'static str {
    let mc = Version::parse(minecraft);
    let at_least = |v: &str| {
        mc.is_numeric()
            && mc
                .compare(&Version::parse(v))
                .map(|o| o != Ordering::Less)
                .unwrap_or(false)
    };
    if at_least("26.1") {
        return "official";
    }
    match loader.family() {
        Family::FabricLike => "intermediary",
        _ if at_least("1.20.5") => "official",
        _ => "srg",
    }
}

/// Fabric API and its modules (`fabric-api-base`, `fabric-command-api-v2`...). Installing Fabric API provides all of
/// them. `fabric-permissions-api-v0` (LuckPerms) and `fabric-language-kotlin` are separate mods.
pub fn is_fabric_api(id: &str) -> bool {
    if matches!(
        id,
        "fabric-api"
            | "fabric"
            | "fabric-api-base"
            | "fabric-api-lookup-api-v1"
            | "fabric-convention-tags-v2"
            | "fabric-convention-tags-v1"
    ) {
        return true;
    }
    if id == "fabric-permissions-api-v0" || !id.starts_with("fabric-") {
        return false;
    }
    match id.rsplit_once("-v") {
        Some((_, n)) => !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()),
        None => false,
    }
}

fn mixin_overlaps(jars: &[JarReport], minecraft: &str, issues: &mut Vec<Issue>) {
    struct Hit<'a> {
        file: &'a str,
        mod_name: String,
        t: &'a MixinTouch,
    }
    let mut map: HashMap<(&'static str, &str, &str), Vec<Hit>> = HashMap::new();
    for j in jars.iter().filter(|j| j.kind == FileKind::Mod) {
        let top_name = j
            .top_mods()
            .next()
            .map(|m| m.name.clone())
            .unwrap_or_else(|| j.file.clone());
        for t in &j.mixins.touches {
            let loader = j
                .mods
                .iter()
                .find(|m| m.id == t.mod_id)
                .map(|m| m.loader)
                .unwrap_or(Loader::Fabric);
            let ns = namespace(loader, minecraft);
            let mod_name = j
                .mods
                .iter()
                .find(|m| m.id == t.mod_id && m.bundled_by.is_none())
                .map(|m| m.name.clone())
                .unwrap_or_else(|| top_name.clone());
            map.entry((ns, t.class.as_str(), t.method.as_str()))
                .or_default()
                .push(Hit {
                    file: &j.file,
                    mod_name,
                    t,
                });
        }
    }
    // One issue per (kind, mod pair), listing the places.
    let mut serious: BTreeMap<(u8, String, String), Issue> = BTreeMap::new();
    let mut shared: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut keys: Vec<_> = map.keys().copied().collect();
    keys.sort();
    let same_mod = |a: &Hit, b: &Hit| {
        a.file == b.file
            || (!a.t.mod_id.is_empty() && a.t.mod_id == b.t.mod_id)
            || a.mod_name == b.mod_name
    };
    for key in keys {
        let hits = &map[&key];
        let files: BTreeSet<&str> = hits.iter().map(|h| h.file).collect();
        if files.len() < 2 {
            continue;
        }
        let mut reported = false;
        'outer: for (i, a) in hits.iter().enumerate() {
            for b in hits.iter().skip(i + 1) {
                if same_mod(a, b) {
                    continue;
                }
                let kind = match (a.t.kind.as_str(), b.t.kind.as_str()) {
                    ("overwrite", "overwrite") => {
                        Some((0u8, "mixin-overwrite-clash", Severity::Error))
                    }
                    ("overwrite", _) | (_, "overwrite") => {
                        Some((1, "mixin-overwrite-other", Severity::Warning))
                    }
                    ("redirect", "redirect") if !a.t.at.is_empty() && a.t.at == b.t.at => {
                        Some((2, "mixin-redirect-clash", Severity::Warning))
                    }
                    _ => None,
                };
                if let Some((rank, k, sev)) = kind {
                    let (x, y) = if a.mod_name <= b.mod_name {
                        (a, b)
                    } else {
                        (b, a)
                    };
                    let issue = serious
                        .entry((rank, x.mod_name.clone(), y.mod_name.clone()))
                        .or_insert_with(|| {
                            Issue::new(k, sev)
                                .file(x.file)
                                .file(y.file)
                                .param("a", x.mod_name.clone())
                                .param("b", y.mod_name.clone())
                                .param("places", json!([]))
                        });
                    if let Some(Value::Array(places)) = issue.params.get_mut("places") {
                        if places.len() < 6 {
                            places.push(json!({
                                "class": key.1, "method": key.2, "at": x.t.at,
                                "aKind": x.t.kind, "bKind": y.t.kind, "aMixin": x.t.mixin, "bMixin": y.t.mixin,
                            }));
                        }
                    }
                    reported = true;
                    break 'outer;
                }
            }
        }
        if !reported {
            let names: BTreeSet<(&str, String)> =
                hits.iter().map(|h| (h.file, h.mod_name.clone())).collect();
            let v: Vec<_> = names.into_iter().collect();
            for (i, a) in v.iter().enumerate() {
                for b in v.iter().skip(i + 1) {
                    if a.0 == b.0 || a.1 == b.1 {
                        continue;
                    }
                    let pair = if a.1 <= b.1 {
                        (a.1.clone(), b.1.clone())
                    } else {
                        (b.1.clone(), a.1.clone())
                    };
                    *shared.entry(pair).or_default() += 1;
                }
            }
        }
    }
    issues.extend(serious.into_values().take(30));
    let mut pairs: Vec<_> = shared.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    if !pairs.is_empty() {
        let top: Vec<Value> = pairs
            .iter()
            .take(8)
            .map(|((a, b), n)| json!({"a": a, "b": b, "methods": n}))
            .collect();
        issues.push(
            Issue::new("mixin-shared", Severity::Info)
                .param("pairs", json!(top))
                .param("total", pairs.len()),
        );
    }
}
