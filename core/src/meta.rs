//! Mod metadata parsers: `fabric.mod.json`, `quilt.mod.json`, `META-INF/mods.toml`, `META-INF/neoforge.mods.toml`
//! and `plexus.mod.json`. Each returns the mods it declares plus where its Mixin configs and bundled jars are.

use crate::model::{Dep, DepKind, Loader, ModInfo, Side};
use crate::version::RangeSyntax;
use serde_json::Value;

#[derive(Debug, Default)]
pub struct Parsed {
    pub mods: Vec<ModInfo>,
    /// (config path, side) — side is "client"/"server"/"" for both.
    pub mixin_configs: Vec<(String, String)>,
    pub nested_jars: Vec<String>,
}

/// JSON as mods actually ship it: tolerate a BOM and raw newlines or tabs inside strings, which Fabric Loader's
/// lenient reader accepts.
pub fn lenient_json(text: &str) -> Result<Value, String> {
    let text = text.trim_start_matches('\u{feff}');
    match serde_json::from_str::<Value>(text) {
        Ok(v) => Ok(v),
        Err(first) => {
            let mut out = String::with_capacity(text.len());
            let mut in_str = false;
            let mut escaped = false;
            for c in text.chars() {
                if in_str {
                    if escaped {
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == '"' {
                        in_str = false;
                    } else if c == '\n' || c == '\r' || c == '\t' {
                        out.push(' ');
                        continue;
                    }
                } else if c == '"' {
                    in_str = true;
                }
                out.push(c);
            }
            // Strip `//` line comments and trailing commas, which some hand-written files have.
            let no_comments: String = out
                .lines()
                .map(|l| {
                    let t = l.trim_start();
                    if t.starts_with("//") {
                        ""
                    } else {
                        l
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let re = regex_lite::Regex::new(r",(\s*[}\]])").unwrap();
            let fixed = re.replace_all(&no_comments, "$1");
            serde_json::from_str::<Value>(&fixed).map_err(|_| first.to_string())
        }
    }
}

fn str_list(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        _ => vec![],
    }
}

fn s(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn side_from(s: &str) -> Side {
    match s.to_ascii_lowercase().as_str() {
        "client" => Side::Client,
        "server" | "dedicated_server" => Side::Server,
        _ => Side::Both,
    }
}

// ---------- Fabric ----------

pub fn parse_fabric(text: &str) -> Result<Parsed, String> {
    let v = lenient_json(text)?;
    let id = s(v.get("id"));
    if id.is_empty() {
        return Err("fabric.mod.json has no id".into());
    }
    let mut deps = Vec::new();
    for (key, kind) in [
        ("depends", DepKind::Required),
        ("recommends", DepKind::Recommends),
        ("suggests", DepKind::Optional),
        ("breaks", DepKind::Breaks),
        ("conflicts", DepKind::Conflicts),
    ] {
        if let Some(Value::Object(map)) = v.get(key) {
            for (dep_id, range) in map {
                let items = str_list(range);
                deps.push(Dep {
                    id: dep_id.clone(),
                    kind,
                    range: if items.is_empty() {
                        "*".into()
                    } else {
                        items.join(" || ")
                    },
                    syntax: RangeSyntax::Fabric,
                    side: Side::Both,
                });
            }
        }
    }
    let mut parsed = Parsed::default();
    if let Some(Value::Array(mixins)) = v.get("mixins") {
        for m in mixins {
            match m {
                Value::String(p) => parsed.mixin_configs.push((p.clone(), String::new())),
                Value::Object(o) => {
                    let cfg = s(o.get("config"));
                    if !cfg.is_empty() {
                        let env = s(o.get("environment"));
                        parsed
                            .mixin_configs
                            .push((cfg, if env == "*" { String::new() } else { env }));
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(Value::Array(jars)) = v.get("jars") {
        for j in jars {
            let f = s(j.get("file"));
            if !f.is_empty() {
                parsed.nested_jars.push(f);
            }
        }
    }
    parsed.mods.push(ModInfo {
        name: non_empty(s(v.get("name")), &id),
        version: s(v.get("version")),
        loader: Loader::Fabric,
        side: side_from(&s(v.get("environment"))),
        deps,
        provides: str_list(v.get("provides").unwrap_or(&Value::Null)),
        bundled_by: None,
        description: short(&s(v.get("description"))),
        id,
    });
    Ok(parsed)
}

fn non_empty(a: String, fallback: &str) -> String {
    if a.trim().is_empty() {
        fallback.to_string()
    } else {
        a
    }
}

fn short(d: &str) -> String {
    let d = d.trim();
    if d.chars().count() > 200 {
        d.chars().take(200).collect::<String>() + "…"
    } else {
        d.to_string()
    }
}

// ---------- Quilt ----------

fn quilt_versions(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "*".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str())
            .collect::<Vec<_>>()
            .join(" || "),
        Some(Value::Object(o)) => {
            if let Some(any) = o.get("any") {
                str_list(any).join(" || ")
            } else if let Some(all) = o.get("all") {
                str_list(all).join(" ")
            } else {
                "*".into()
            }
        }
        _ => "*".into(),
    }
}

fn quilt_deps(list: Option<&Value>, kind_required: DepKind, out: &mut Vec<Dep>) {
    let Some(Value::Array(items)) = list else {
        return;
    };
    for item in items {
        match item {
            Value::String(id) => out.push(Dep {
                id: id.split(':').next_back().unwrap_or(id).to_string(),
                kind: kind_required,
                range: "*".into(),
                syntax: RangeSyntax::Fabric,
                side: Side::Both,
            }),
            Value::Object(o) => {
                if o.contains_key("any") || o.get("id").is_none() {
                    // `{"any": [...]}` groups: too loose to judge; skip.
                    continue;
                }
                let id = s(o.get("id"));
                let optional = o.get("optional").and_then(|b| b.as_bool()).unwrap_or(false);
                let kind = if kind_required == DepKind::Required && optional {
                    DepKind::Optional
                } else {
                    kind_required
                };
                out.push(Dep {
                    id: id.split(':').next_back().unwrap_or(&id).to_string(),
                    kind,
                    range: quilt_versions(o.get("versions")),
                    syntax: RangeSyntax::Fabric,
                    side: Side::Both,
                });
            }
            _ => {}
        }
    }
}

pub fn parse_quilt(text: &str) -> Result<Parsed, String> {
    let v = lenient_json(text)?;
    let ql = v
        .get("quilt_loader")
        .ok_or("quilt.mod.json has no quilt_loader")?;
    let id = s(ql.get("id"));
    if id.is_empty() {
        return Err("quilt.mod.json has no id".into());
    }
    let mut deps = Vec::new();
    quilt_deps(ql.get("depends"), DepKind::Required, &mut deps);
    quilt_deps(ql.get("breaks"), DepKind::Breaks, &mut deps);
    let mut provides = Vec::new();
    if let Some(Value::Array(p)) = ql.get("provides") {
        for x in p {
            match x {
                Value::String(s) => provides.push(s.clone()),
                Value::Object(o) => provides.push(s(o.get("id"))),
                _ => {}
            }
        }
    }
    let mut parsed = Parsed::default();
    for cfg in str_list(v.get("mixin").unwrap_or(&Value::Null)) {
        parsed.mixin_configs.push((cfg, String::new()));
    }
    for j in str_list(ql.get("jars").unwrap_or(&Value::Null)) {
        parsed.nested_jars.push(j);
    }
    let meta = ql.get("metadata");
    let env = v
        .get("minecraft")
        .and_then(|m| m.get("environment"))
        .map(|e| s(Some(e)))
        .unwrap_or_default();
    parsed.mods.push(ModInfo {
        name: non_empty(s(meta.and_then(|m| m.get("name"))), &id),
        version: s(ql.get("version")),
        loader: Loader::Quilt,
        side: side_from(&env),
        deps,
        provides,
        bundled_by: None,
        description: short(&s(meta.and_then(|m| m.get("description")))),
        id,
    });
    Ok(parsed)
}

// ---------- Forge / NeoForge ----------

/// `neoforge_file`: the file was `META-INF/neoforge.mods.toml`. `jar_version`: MANIFEST `Implementation-Version`, for
/// `${file.jarVersion}`.
pub fn parse_mods_toml(
    text: &str,
    neoforge_file: bool,
    jar_version: &str,
) -> Result<Parsed, String> {
    let t: toml::Table =
        toml::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.message().to_string())?;
    let mods = t
        .get("mods")
        .and_then(|m| m.as_array())
        .ok_or("mods.toml has no [[mods]]")?;
    let deps_table = t.get("dependencies").and_then(|d| d.as_table());
    // Which loader: the file name says NeoForge; otherwise a dependency on `neoforge` does (NeoForge 20.2–20.4 still
    // used mods.toml).
    let mut neoforge = neoforge_file;
    if !neoforge {
        if let Some(dt) = deps_table {
            for (_, list) in dt {
                if let Some(arr) = list.as_array() {
                    if arr
                        .iter()
                        .any(|d| d.get("modId").and_then(|x| x.as_str()) == Some("neoforge"))
                    {
                        neoforge = true;
                    }
                }
            }
        }
    }
    let loader = if neoforge {
        Loader::NeoForge
    } else {
        Loader::Forge
    };
    let mut parsed = Parsed::default();
    for m in mods {
        let id = m
            .get("modId")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if id.is_empty() {
            continue;
        }
        let mut version = m
            .get("version")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if version.contains("${file.jarVersion}") {
            version = if jar_version.is_empty() {
                String::new()
            } else {
                version.replace("${file.jarVersion}", jar_version)
            };
        }
        let mut deps = Vec::new();
        if let Some(list) = deps_table
            .and_then(|d| d.get(&id))
            .and_then(|l| l.as_array())
        {
            for d in list {
                let dep_id = d
                    .get("modId")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                if dep_id.is_empty() {
                    continue;
                }
                let kind = match d
                    .get("type")
                    .and_then(|x| x.as_str())
                    .map(|x| x.to_ascii_lowercase())
                {
                    Some(t) if t == "required" => DepKind::Required,
                    Some(t) if t == "optional" => DepKind::Optional,
                    Some(t) if t == "incompatible" => DepKind::Incompatible,
                    Some(t) if t == "discouraged" => DepKind::Conflicts,
                    Some(_) => DepKind::Optional,
                    None => match d.get("mandatory").and_then(|x| x.as_bool()) {
                        Some(false) => DepKind::Optional,
                        _ => DepKind::Required,
                    },
                };
                let side = d
                    .get("side")
                    .and_then(|x| x.as_str())
                    .map(side_from)
                    .unwrap_or_default();
                deps.push(Dep {
                    id: dep_id,
                    kind,
                    range: d
                        .get("versionRange")
                        .and_then(|x| x.as_str())
                        .unwrap_or("*")
                        .to_string(),
                    syntax: RangeSyntax::Maven,
                    side,
                });
            }
        }
        let client_only = t
            .get("clientSideOnly")
            .and_then(|x| x.as_bool())
            .unwrap_or(false)
            || m.get("clientSideOnly")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
        parsed.mods.push(ModInfo {
            name: non_empty(
                m.get("displayName")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                &id,
            ),
            version,
            loader,
            side: if client_only {
                Side::Client
            } else {
                Side::Both
            },
            deps,
            provides: vec![],
            bundled_by: None,
            description: short(m.get("description").and_then(|x| x.as_str()).unwrap_or("")),
            id,
        });
    }
    if let Some(mixins) = t.get("mixins").and_then(|m| m.as_array()) {
        for m in mixins {
            if let Some(cfg) = m.get("config").and_then(|x| x.as_str()) {
                parsed.mixin_configs.push((cfg.to_string(), String::new()));
            }
        }
    }
    if parsed.mods.is_empty() {
        return Err("mods.toml lists no mod with a modId".into());
    }
    Ok(parsed)
}

/// `META-INF/jarjar/metadata.json`: the jars Forge/NeoForge JarJar bundles.
pub fn parse_jarjar(text: &str) -> Vec<String> {
    let Ok(v) = lenient_json(text) else {
        return vec![];
    };
    let mut out = Vec::new();
    if let Some(Value::Array(jars)) = v.get("jars") {
        for j in jars {
            let p = s(j.get("path"));
            if !p.is_empty() {
                out.push(p);
            }
        }
    }
    out
}

// ---------- Plexus ----------

pub fn parse_plexus(text: &str) -> Result<Parsed, String> {
    let v = lenient_json(text)?;
    let id = s(v.get("id"));
    if id.is_empty() {
        return Err("plexus.mod.json has no id".into());
    }
    let mut deps = Vec::new();
    let mc = str_list(v.get("minecraft").unwrap_or(&Value::Null));
    if !mc.is_empty() {
        deps.push(Dep {
            id: "minecraft".into(),
            kind: DepKind::Required,
            range: mc.join(" || "),
            syntax: RangeSyntax::Fabric,
            side: Side::Both,
        });
    }
    if let Some(Value::Object(map)) = v.get("depends") {
        for (dep_id, range) in map {
            let items = str_list(range);
            deps.push(Dep {
                id: dep_id.clone(),
                kind: DepKind::Required,
                range: if items.is_empty() {
                    "*".into()
                } else {
                    items.join(" || ")
                },
                syntax: RangeSyntax::Fabric,
                side: Side::Both,
            });
        }
    }
    let mut parsed = Parsed::default();
    parsed.mods.push(ModInfo {
        name: non_empty(s(v.get("name")), &id),
        version: s(v.get("version")),
        loader: Loader::Plexus,
        side: side_from(&s(v.get("environment"))),
        deps,
        provides: vec![],
        bundled_by: None,
        description: short(&s(v.get("description"))),
        id,
    });
    Ok(parsed)
}

/// MANIFEST.MF values (continuation lines start with a space).
pub fn manifest_value(manifest: &str, key: &str) -> Option<String> {
    let mut joined = String::new();
    for line in manifest.lines() {
        if let Some(rest) = line.strip_prefix(' ') {
            joined.push_str(rest);
        } else {
            joined.push('\n');
            joined.push_str(line);
        }
    }
    for line in joined.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case(key) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fabric_with_lists_and_mixins() {
        let p = parse_fabric(
            r#"{"schemaVersion":1,"id":"demo","version":"1.0","environment":"client",
            "depends":{"fabricloader":">=0.15","minecraft":["1.20.1","1.20.2"]},
            "breaks":{"optifabric":"*"},
            "mixins":["demo.mixins.json",{"config":"demo.client.mixins.json","environment":"client"}],
            "jars":[{"file":"META-INF/jars/lib.jar"}],
            "description":"line one
line two"}"#,
        )
        .unwrap();
        let m = &p.mods[0];
        assert_eq!(m.side, Side::Client);
        assert_eq!(m.deps.len(), 3);
        assert_eq!(p.mixin_configs.len(), 2);
        assert_eq!(p.nested_jars, vec!["META-INF/jars/lib.jar"]);
    }

    #[test]
    fn mods_toml_forge_and_neoforge() {
        let text = r#"
modLoader="javafml"
loaderVersion="[47,)"
license="MIT"
[[mods]]
modId="demo"
version="${file.jarVersion}"
displayName="Demo"
[[dependencies.demo]]
modId="forge"
mandatory=true
versionRange="[47,)"
ordering="NONE"
side="BOTH"
[[dependencies.demo]]
modId="jei"
mandatory=false
versionRange="[15,)"
"#;
        let p = parse_mods_toml(text, false, "1.2.3").unwrap();
        assert_eq!(p.mods[0].loader, Loader::Forge);
        assert_eq!(p.mods[0].version, "1.2.3");
        assert_eq!(p.mods[0].deps[1].kind, DepKind::Optional);
        let neo = parse_mods_toml(&text.replace("\"forge\"", "\"neoforge\""), false, "").unwrap();
        assert_eq!(neo.mods[0].loader, Loader::NeoForge);
    }
}
