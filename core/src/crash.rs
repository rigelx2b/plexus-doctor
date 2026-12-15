//! Crash log and crash report reading: where it ran, the exception chain, the mods to suspect, and the rule
//! findings from `rules/crash-rules.json`.

use crate::model::JarReport;
use regex_lite::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

const RULES: &str = include_str!("../../rules/crash-rules.json");

/// Logs bigger than this are cut from the front (the end of a log is where it crashed).
pub const MAX_TEXT: usize = 24 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Text {
    pub en: String,
    pub ko: String,
}

#[derive(Debug, Deserialize)]
struct RuleDef {
    id: String,
    severity: String,
    pattern: String,
    title: Text,
    explain: Text,
    fix: Text,
    #[serde(default)]
    item: Option<Text>,
    #[serde(default)]
    r#mod: Option<usize>,
    #[serde(default = "default_max")]
    max: usize,
}

fn default_max() -> usize {
    8
}

#[derive(Debug, Deserialize)]
struct ClassHint {
    name: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    kind: String,
}

#[derive(Debug, Deserialize)]
struct RuleFile {
    rules: Vec<RuleDef>,
    #[serde(rename = "classHints")]
    class_hints: BTreeMap<String, ClassHint>,
}

struct Rules {
    rules: Vec<(RuleDef, Regex)>,
    hints: Vec<(String, ClassHint)>,
    /// Rules whose pattern did not compile (a bug in the rule file; reported, never silently dropped).
    broken: Vec<String>,
}

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| {
        let file: RuleFile =
            serde_json::from_str(RULES).expect("rules/crash-rules.json is valid JSON");
        let mut rules = vec![];
        let mut broken = vec![];
        for def in file.rules {
            match Regex::new(&def.pattern) {
                Ok(re) => rules.push((def, re)),
                Err(_) => broken.push(def.id),
            }
        }
        let mut hints: Vec<(String, ClassHint)> = file.class_hints.into_iter().collect();
        // Longest package first, so `net.fabricmc.fabric` wins over `net.fabricmc`.
        hints.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        Rules {
            rules,
            hints,
            broken,
        }
    })
}

/// Number of rules, and ids of rules that failed to compile.
pub fn rule_stats() -> (usize, Vec<String>) {
    let r = rules();
    (r.rules.len(), r.broken.clone())
}

#[derive(Debug, Serialize, Default)]
pub struct Env {
    /// `crash-report`, `log`, `jvm-crash` or `unknown`.
    pub kind: String,
    pub minecraft: String,
    /// `fabric`, `quilt`, `forge`, `neoforge`, `plexus` or empty.
    pub loader: String,
    pub loader_version: String,
    pub java: String,
    /// `client`, `server` or empty.
    pub side: String,
    pub plexus: bool,
    pub description: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct ListedMod {
    pub id: String,
    pub version: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct Frame {
    pub text: String,
    /// The mod this frame belongs to, if known.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub owner: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct Throwable {
    pub class: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct Exception {
    /// Outermost first; the last one is the root cause.
    pub chain: Vec<Throwable>,
    /// First frames of the root cause (then of the outer exception, if the root cause has few).
    pub frames: Vec<Frame>,
    pub more_frames: usize,
}

#[derive(Debug, Serialize)]
pub struct Finding {
    pub rule: String,
    pub severity: String,
    pub title: Text,
    pub explain: Text,
    pub fix: Text,
    pub items: Vec<Text>,
    pub mods: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Suspect {
    /// Mod id when known; otherwise a jar file name.
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file: String,
    pub score: u32,
    /// `named-by-loader`, `rule`, `mixin-handler`, `mixin-in-stack`, `top-frame`, `stack-frame`, `suspected-by-forge`.
    pub reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CrashReport {
    pub env: Env,
    pub mods: Vec<ListedMod>,
    pub exception: Option<Exception>,
    pub findings: Vec<Finding>,
    pub suspects: Vec<Suspect>,
    pub plexus_codes: Vec<String>,
    /// Show the Plexus card: the log shows mods for one loader family failing in another.
    pub plexus_hint: bool,
    pub lines: usize,
    pub truncated: bool,
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("built-in pattern")
}

macro_rules! lazy_re {
    ($name:ident, $pat:expr) => {
        fn $name() -> &'static Regex {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| re($pat))
        }
    };
}

lazy_re!(
    re_header,
    r"^\s*(?:Caused by: |Suppressed: |Exception in thread \x22[^\x22]*\x22 )?((?:[A-Za-z_$][\w$]*\.)+[A-Za-z_$][\w$]*(?:Exception|Error|Throwable|Failure|Exception\$[\w$]+))(?::\s?(.*))?$"
);
lazy_re!(
    re_frame,
    r"^\s*at ([^\s(]+)\(([^)]*)\)(?:\s*~?\[([^\]]*)\])?"
);
lazy_re!(re_more, r"^\s*\.\.\. \d+ more");
lazy_re!(
    re_handler,
    r"(?:handler|redirect|modify\w*|localvar|wrap\w*|constant|args|inject\w*)\$[a-z]{3}\d{3}\$([a-z][a-z0-9_\-]*)\$"
);
lazy_re!(re_from_mod, r"from mod ([A-Za-z0-9_.\-]+)");
lazy_re!(re_mixin_cfg, r"\(([\w.\-]+\.json)\)");
lazy_re!(
    re_suspected,
    r"Suspected Mods?: ([^\n(]+?) \(([\w.\-]+)\), Version: (\S+)"
);
lazy_re!(
    re_mod_section,
    r"(?m)^-- (?:MOD|Mod loading issue for:) ([\w.\-]+) --"
);
lazy_re!(re_plexus_code, r"\bPLEXUS-[A-Z]+-\d{3}\b");

fn cap<'a>(text: &'a str, pattern: &Regex, group: usize) -> Option<&'a str> {
    pattern
        .captures(text)
        .and_then(|c| c.get(group))
        .map(|m| m.as_str().trim())
}

fn env_of(text: &str) -> Env {
    let mut env = Env::default();
    env.kind = if text.contains("---- Minecraft Crash Report ----") {
        "crash-report"
    } else if text.contains("A fatal error has been detected by the Java Runtime Environment") {
        "jvm-crash"
    } else if text.lines().take(400).any(|l| {
        l.contains("/INFO]") || l.contains("/WARN]") || l.contains("[main/") || l.contains("INFO:")
    }) {
        "log"
    } else {
        "unknown"
    }
    .into();

    let mc = [
        r"Minecraft Version: ([\w.\-]+)",
        r"Loading Minecraft ([\w.\-]+) with",
        r"--fml\.mcVersion, ([\w.\-]+)",
        r"Starting minecraft server version ([\w.\-]+)",
        r"Minecraft (?:Client|Server) ([0-9][\w.\-]*) with",
        r"\[(?:minecraft|Minecraft)\][^\n]*?version ([0-9][\w.\-]+)",
    ];
    for p in mc {
        if let Some(v) = cap(text, &re(p), 1) {
            env.minecraft = v.into();
            break;
        }
    }

    let loaders: [(&str, &str); 9] = [
        ("plexus", r"Plexus Mod Loader[ v]*([0-9][\w.\-+]*)"),
        ("quilt", r"with Quilt Loader ([\w.\-+]+)"),
        ("fabric", r"with Fabric Loader ([\w.\-+]+)"),
        ("neoforge", r"--fml\.neoForgeVersion, ([\w.\-+]+)"),
        ("forge", r"--fml\.forgeVersion, ([\w.\-+]+)"),
        ("neoforge", r"NeoForge: net\.neoforged:([\w.\-+]+)"),
        ("forge", r"Forge: net\.minecraftforge:([\w.\-+]+)"),
        ("quilt", r"Quilt Loader Version: ([\w.\-+]+)"),
        (
            "fabric",
            r"Fabric Loader Version: ([\w.\-+]+)|fabricloader:? ([0-9][\w.\-+]+)",
        ),
    ];
    for (name, p) in loaders {
        if let Some(c) = re(p).captures(text) {
            env.loader = name.into();
            env.loader_version = c
                .iter()
                .skip(1)
                .flatten()
                .next()
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            break;
        }
    }
    if env.loader.is_empty() {
        let brand = cap(
            text,
            &re(r"(?:Client|Server) brand changed to '([^']+)'"),
            1,
        )
        .unwrap_or("");
        for l in ["neoforge", "forge", "quilt", "fabric"] {
            if brand.to_ascii_lowercase().contains(l) {
                env.loader = l.into();
                break;
            }
        }
    }
    if env.loader.is_empty() {
        for (l, marker) in [
            ("quilt", "org.quiltmc.loader.impl"),
            ("neoforge", "net.neoforged.fml"),
            ("forge", "net.minecraftforge.fml"),
            ("fabric", "net.fabricmc.loader.impl"),
        ] {
            if text.contains(marker) {
                env.loader = l.into();
                break;
            }
        }
    }
    env.plexus = text.contains("dev.plexusmodloader")
        || text.contains("Plexus Mod Loader")
        || re_plexus_code().is_match(text);
    if env.plexus {
        env.loader = "plexus".into();
    }

    let java = [
        r"Java Version: ([0-9][\w.\-+]*)",
        r"JVM identified as [^\n]*? ([0-9]+\.[0-9][\w.\-+]*)",
        r"# JRE version: [^\n]*?\(([0-9][\w.\-+]*)",
        r"Java(?: is)? [^\n]{0,40}?version \x22?([0-9][\w.\-+]*)",
    ];
    for p in java {
        if let Some(v) = cap(text, &re(p), 1) {
            env.java = v.into();
            break;
        }
    }

    env.side = if text.contains("Server brand changed")
        || text.contains("Starting minecraft server")
        || text.contains("Dedicated Server")
        || text.contains("--launchTarget, forgeserver")
        || text.contains("--launchTarget, neoforgeserver")
        || text.contains("Minecraft Server")
    {
        "server"
    } else if text.contains("Client brand changed")
        || text.contains("Setting user:")
        || text.contains("Backend library: LWJGL")
        || text.contains("--launchTarget, forgeclient")
        || text.contains("--launchTarget, neoforgeclient")
        || text.contains("Environment: Environment[sessionHost")
    {
        "client"
    } else {
        ""
    }
    .into();
    env.description = cap(text, &re(r"(?m)^Description: (.+)$"), 1)
        .unwrap_or("")
        .chars()
        .take(300)
        .collect();
    env
}

const SKIP_IDS: &[&str] = &[
    "minecraft",
    "java",
    "fabricloader",
    "fabric-loader",
    "forge",
    "neoforge",
    "fml",
    "javafml",
    "lowcodefml",
    "quilt_loader",
    "quilt_base",
    "mixinextras",
    "plexus",
    "mixin",
    "mcp",
    "connector",
    "connectormod",
];

/// Guesses a mod id from a jar file name: `blockus-2.7.21+1.20.1_mapped_srg_1.20.1.jar` → `blockus`.
fn jar_id_guess(jar: &str) -> String {
    let name = jar.rsplit(['/', '\\']).next().unwrap_or(jar);
    let name = name.split('%').next().unwrap_or(name);
    let stem = name
        .strip_suffix(".jar")
        .or_else(|| name.strip_suffix(".zip"))
        .unwrap_or(name);
    let b = stem.as_bytes();
    let mut end = stem.len();
    for i in 0..b.len() {
        if (b[i] == b'-' || b[i] == b'_' || b[i] == b'+')
            && b.get(i + 1).is_some_and(|c| {
                c.is_ascii_digit() || *c == b'v' && b.get(i + 2).is_some_and(u8::is_ascii_digit)
            })
        {
            end = i;
            break;
        }
    }
    let base = &stem[..end];
    let base = base.trim_end_matches(['-', '_', '.']);
    let lower = base.to_ascii_lowercase();
    for suffix in [
        "-fabric",
        "-forge",
        "-neoforge",
        "-quilt",
        "-mc",
        "_fabric",
        "_forge",
    ] {
        if let Some(x) = lower.strip_suffix(suffix) {
            if !x.is_empty() {
                return x.to_string();
            }
        }
    }
    lower
}

fn listed_mods(text: &str) -> Vec<ListedMod> {
    let mut out: Vec<ListedMod> = vec![];
    let push = |id: &str, version: &str, file: &str, out: &mut Vec<ListedMod>| {
        let id = id.trim();
        if id.is_empty() || SKIP_IDS.contains(&id) || out.iter().any(|m| m.id == id) {
            return;
        }
        out.push(ListedMod {
            id: id.into(),
            version: version.trim().into(),
            file: file.trim().into(),
        });
    };
    let lines: Vec<&str> = text.lines().collect();
    let fabric_list = re(r"Loading \d+ mods:\s*$");
    let fabric_item = re(r"^\s*- ([a-z0-9_.\-]+) (\S+)");
    let report_fabric = re(r"^\s*(?:Fabric|Quilt) Mods:\s*$");
    let report_item = re(r"^\s+([a-z0-9_.\-]+): (.*?) (\S+)\s*$");
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if fabric_list.is_match(l) {
            i += 1;
            while i < lines.len() {
                let l = lines[i];
                if let Some(c) = fabric_item.captures(l) {
                    push(&c[1], &c[2], "", &mut out);
                } else if !l.contains("|--") && !l.trim_start().starts_with("\\--") {
                    break;
                }
                i += 1;
            }
            continue;
        }
        if report_fabric.is_match(l) {
            i += 1;
            while i < lines.len() {
                let l = lines[i];
                if let Some(c) = report_item.captures(l) {
                    push(&c[1], &c[3], "", &mut out);
                } else if l.trim().is_empty() || !l.starts_with('\t') && !l.starts_with("  ") {
                    break;
                }
                i += 1;
            }
            continue;
        }
        // Forge / NeoForge crash report "Mod List:" rows: file | name | id | version | state | ...
        if l.matches('|').count() >= 4 {
            let cols: Vec<&str> = l.split('|').map(|s| s.trim()).collect();
            if cols.len() >= 5 && cols[0].ends_with(".jar") {
                push(cols[2], cols[3], cols[0], &mut out);
            } else if cols.len() >= 5 {
                // Quilt table: | index | name | id | version | ...
                let c: Vec<&str> = cols.iter().copied().filter(|s| !s.is_empty()).collect();
                if c.len() >= 4
                    && c[0].chars().all(|ch| ch.is_ascii_digit())
                    && c[2].chars().all(|ch| {
                        ch.is_ascii_lowercase() || ch.is_ascii_digit() || "_-.".contains(ch)
                    })
                {
                    push(c[2], c[3], "", &mut out);
                }
            }
        }
        i += 1;
    }
    out
}

struct RawThrowable {
    class: String,
    message: String,
    frames: Vec<RawFrame>,
    line: usize,
}

#[derive(Clone)]
struct RawFrame {
    module_mod: String,
    class: String,
    method: String,
    source: String,
    jar: String,
}

fn parse_frame(l: &str) -> Option<RawFrame> {
    let c = re_frame().captures(l)?;
    let mut path = c[1].to_string();
    let mut module_mod = String::new();
    // Forge/NeoForge: TRANSFORMER/create@0.5.1.f/com.simibubi.create.Foo.bar ; java.base/java.lang.Thread.run
    if let Some(pos) = path.rfind('/') {
        let prefix = &path[..pos];
        if let Some(at) = prefix.rfind('@') {
            let before = &prefix[..at];
            let id = before.rsplit('/').next().unwrap_or("");
            if !id.is_empty() && !id.contains('.') {
                module_mod = id.to_string();
            }
        }
        path = path[pos + 1..].to_string();
    }
    let (class, method) = match path.rfind('.') {
        Some(p) => (path[..p].to_string(), path[p + 1..].to_string()),
        None => (path.clone(), String::new()),
    };
    let mut jar = c.get(3).map(|m| m.as_str()).unwrap_or("").to_string();
    if let Some(p) = jar.find(".jar") {
        jar.truncate(p + 4);
    } else {
        jar.clear();
    }
    if let Some(p) = jar.rfind(['/', '\\']) {
        jar = jar[p + 1..].to_string();
    }
    Some(RawFrame {
        module_mod,
        class,
        method,
        source: c[2].to_string(),
        jar,
    })
}

fn traces(text: &str) -> Vec<Vec<RawThrowable>> {
    let lines: Vec<&str> = text.lines().collect();
    let mut all: Vec<Vec<RawThrowable>> = vec![];
    let mut cur: Vec<RawThrowable> = vec![];
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if let Some(c) = re_header().captures(l) {
            // A header counts only if a frame follows soon (otherwise it is just a log line naming a class).
            let mut j = i + 1;
            let mut message = c.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
            let mut extra = 0;
            while j < lines.len()
                && extra < 30
                && re_frame().captures(lines[j]).is_none()
                && re_header().captures(lines[j]).is_none()
            {
                if !lines[j].trim().is_empty() {
                    if message.len() < 4000 {
                        message.push('\n');
                        message.push_str(lines[j]);
                    }
                }
                j += 1;
                extra += 1;
            }
            let has_frames = j < lines.len() && re_frame().is_match(lines[j]);
            let caused = l.trim_start().starts_with("Caused by:");
            if !has_frames && !caused {
                i += 1;
                continue;
            }
            if !caused && !cur.is_empty() {
                all.push(std::mem::take(&mut cur));
            }
            let mut frames = vec![];
            while j < lines.len() {
                if let Some(f) = parse_frame(lines[j]) {
                    frames.push(f);
                } else if !re_more().is_match(lines[j]) {
                    break;
                }
                j += 1;
            }
            cur.push(RawThrowable {
                class: c[1].to_string(),
                message: message.trim().to_string(),
                frames,
                line: i,
            });
            i = j;
            continue;
        }
        i += 1;
    }
    if !cur.is_empty() {
        all.push(cur);
    }
    all
}

fn pick_trace<'a>(text: &str, all: &'a [Vec<RawThrowable>]) -> Option<&'a Vec<RawThrowable>> {
    if all.is_empty() {
        return None;
    }
    // Crash report: the trace right after "Description:".
    if let Some(pos) = text.find("\nDescription: ") {
        let line = text[..pos].matches('\n').count() + 1;
        if let Some(t) = all.iter().find(|t| t[0].line > line) {
            return Some(t);
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    let serious = |t: &Vec<RawThrowable>| {
        let from = t[0].line.saturating_sub(3);
        lines[from..=t[0].line].iter().any(|l| {
            l.contains("ERROR")
                || l.contains("FATAL")
                || l.contains("Exception in thread")
                || l.contains("crash")
                || l.contains("Crash")
        })
    };
    all.iter().rev().find(|t| serious(t)).or_else(|| all.last())
}

#[derive(Default)]
struct Scores {
    map: HashMap<String, (u32, Vec<String>, String)>,
}

impl Scores {
    fn add(&mut self, key: &str, points: u32, reason: &str, file: &str) {
        let key = key.trim();
        if key.is_empty() || SKIP_IDS.contains(&key) {
            return;
        }
        let e = self
            .map
            .entry(key.to_string())
            .or_insert((0, vec![], String::new()));
        e.0 += points;
        if !e.1.iter().any(|r| r == reason) {
            e.1.push(reason.to_string());
        }
        if e.2.is_empty() && !file.is_empty() {
            e.2 = file.to_string();
        }
    }
}

const LIBRARY_PREFIXES: &[&str] = &[
    "java.",
    "javax.",
    "jdk.",
    "sun.",
    "com.sun.",
    "net.minecraft.",
    "com.mojang.",
    "net.fabricmc.loader.",
    "net.fabricmc.api.",
    "net.fabricmc.devlaunchinjector.",
    "org.spongepowered.",
    "cpw.mods.",
    "net.minecraftforge.fml.",
    "net.minecraftforge.eventbus.",
    "net.minecraftforge.common.",
    "net.minecraftforge.client.",
    "net.minecraftforge.server.",
    "net.minecraftforge.registries.",
    "net.minecraftforge.network.",
    "net.minecraftforge.event.",
    "net.minecraftforge.forge.",
    "net.minecraftforge.securemodules.",
    "net.minecraftforge.bootstrap.",
    "net.neoforged.fml.",
    "net.neoforged.bus.",
    "net.neoforged.neoforge.",
    "net.neoforged.neoforgespi.",
    "org.quiltmc.loader.",
    "dev.plexusmodloader.",
    "com.google.",
    "org.apache.",
    "io.netty.",
    "it.unimi.",
    "org.lwjgl.",
    "com.llamalad7.mixinextras.",
    "org.objectweb.",
    "org.slf4j.",
    "kotlin.",
    "scala.",
    "org.jetbrains.",
    "com.electronwill.",
    "org.openjdk.",
    "MC-BOOTSTRAP",
    "net.minecraftforge.coremod.",
    "org.joml.",
    "oshi.",
    "com.ibm.",
    "org.jline.",
    "org.yaml.",
    "com.typesafe.",
    "net.fabricmc.fabric.impl.base.",
    "org.quiltmc.qsl.base.",
    "Knot",
    "net.neoforged.coremod.",
];

fn is_library(class: &str) -> bool {
    LIBRARY_PREFIXES.iter().any(|p| class.starts_with(p)) || !class.contains('.')
}

fn library_jar(jar: &str) -> bool {
    let j = jar.to_ascii_lowercase();
    if j.is_empty() || j == "?" {
        return true;
    }
    const LIBS: &[&str] = &[
        "client-intermediary",
        "server-intermediary",
        "intermediary",
        "minecraft",
        "client.jar",
        "server.jar",
        "client-",
        "server-",
        "fabric-loader",
        "quilt-loader",
        "forge-",
        "fmlloader",
        "fmlcore",
        "javafmllanguage",
        "modlauncher",
        "securejarhandler",
        "bootstraplauncher",
        "eventbus",
        "mixin",
        "sponge-mixin",
        "neoforge-",
        "loader-",
        "lwjgl",
        "guava",
        "datafixerupper",
        "authlib",
        "netty",
        "log4j",
        "gson",
        "jopt",
        "brigadier",
        "fastutil",
        "slf4j",
        "asm",
        "commons-",
        "jtracy",
        "joml",
        "oshi",
        "plexus",
        "named",
        "srg",
        "unpacked",
        "patched",
        "merged",
        "mapped",
    ];
    LIBS.iter().any(|p| j.starts_with(p))
}

fn mod_for_package<'a>(class: &str, jars: &'a [JarReport]) -> Option<(&'a str, &'a str)> {
    let pkg = match class.rfind('.') {
        Some(p) => class[..p].replace('.', "/"),
        None => return None,
    };
    let mut best: Option<(&str, &str, usize)> = None;
    for j in jars {
        let Some(m) = j.top_mods().next() else {
            continue;
        };
        for p in &j.packages {
            if (pkg == *p || pkg.starts_with(&format!("{p}/")))
                && best.map(|b| p.len() > b.2).unwrap_or(true)
            {
                best = Some((m.id.as_str(), j.file.as_str(), p.len()));
            }
        }
    }
    best.map(|b| (b.0, b.1))
}

fn hint_for(class: &str) -> Option<&'static ClassHint> {
    rules()
        .hints
        .iter()
        .find(|(p, _)| {
            class.starts_with(p.as_str())
                && (class.len() == p.len() || class[p.len()..].starts_with('.'))
        })
        .map(|(_, h)| h)
}

fn mod_for_jar<'a>(jar: &str, jars: &'a [JarReport]) -> Option<&'a JarReport> {
    jars.iter().find(|j| j.file == jar)
}

fn mod_for_config<'a>(config: &str, jars: &'a [JarReport]) -> Option<String> {
    for j in jars {
        if j.mixins.configs.iter().any(|c| c == config) {
            if let Some(t) = j
                .mixins
                .touches
                .iter()
                .find(|t| t.config == config && !t.mod_id.is_empty())
            {
                return Some(t.mod_id.clone());
            }
            return j.top_mods().next().map(|m| m.id.clone());
        }
    }
    None
}

fn config_guess(config: &str) -> String {
    let mut s = config.trim_end_matches(".json").to_string();
    for suffix in [
        ".mixins",
        ".mixin",
        "-mixins",
        "_mixins",
        ".client",
        ".common",
        ".fabric",
        ".forge",
        ".neoforge",
        ".compat",
        "-common",
        "-fabric",
        "-forge",
    ] {
        if let Some(p) = s.find(suffix) {
            s.truncate(p);
        }
    }
    if let Some(p) = s.find(".mixins") {
        s.truncate(p);
    }
    s.rsplit('.').next().unwrap_or(&s).to_string()
}

/// Puts Fabric's English version wording into Korean inside Korean items.
fn ko_phrases(s: &str) -> String {
    static RULES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let rules = RULES.get_or_init(|| {
        [
            (
                r"^Install ([\w.\-]+), (?:any version)\.?$",
                "$1 설치 (모든 버전)",
            ),
            (
                r"^Install ([\w.\-]+), version (\S+) or later\.?$",
                "$1 설치 ($2 이상)",
            ),
            (
                r"^Install ([\w.\-]+), version (\S+) or earlier\.?$",
                "$1 설치 ($2 이하)",
            ),
            (r"^Install ([\w.\-]+), version (\S+?)\.?$", "$1 설치 ($2)"),
            (
                r"^Replace (.+?) with ([\w.\-]+), version (\S+?)\.?$",
                "$1을(를) $2 $3(으)로 바꾸기",
            ),
            (r"^Remove (.+?)\.?$", "$1 빼기"),
            (r"\bany version\b", "모든 버전"),
            (r"\bversion (\S+) or later\b", "$1 이상"),
            (r"\bversion (\S+) or earlier\b", "$1 이하"),
            (r"\ba version later than (\S+)", "$1보다 새 버전"),
            (r"\ba version earlier than (\S+)", "$1보다 옛 버전"),
            (r"\bversion (\S+)", "$1"),
        ]
        .into_iter()
        .map(|(p, r)| (Regex::new(p).expect("ko phrase"), r))
        .collect()
    });
    let mut out = s.to_string();
    for (re, rep) in rules {
        out = re.replace_all(&out, *rep).into_owned();
    }
    out
}

fn fill(template: &str, caps: &[String], extra: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (k, v) in extra {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    for (i, v) in caps.iter().enumerate().rev() {
        out = out.replace(&format!("{{{i}}}"), v);
    }
    // Groups that did not take part leave their placeholders: drop them.
    let mut cleaned = String::with_capacity(out.len());
    let mut chars = out.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' {
            let rest: String = chars.clone().take_while(|c| *c != '}').collect();
            if !rest.is_empty() && rest.len() < 4 && rest.chars().all(|c| c.is_ascii_digit()) {
                for _ in 0..=rest.len() {
                    chars.next();
                }
                continue;
            }
        }
        cleaned.push(ch);
    }
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(n).collect();
        t.push('…');
        t
    }
}

pub fn analyze_crash(input: &str, jars: &[JarReport]) -> CrashReport {
    let truncated = input.len() > MAX_TEXT;
    let text: String = {
        let start = if truncated { input.len() - MAX_TEXT } else { 0 };
        let mut s = start;
        while !input.is_char_boundary(s) {
            s += 1;
        }
        input[s..].replace("\r\n", "\n").replace('\r', "\n")
    };
    let text = text.as_str();
    let env = env_of(text);
    let mods = listed_mods(text);
    let mut scores = Scores::default();

    // Rule findings.
    let mut findings: Vec<Finding> = vec![];
    for (def, rx) in &rules().rules {
        let mut items: Vec<Text> = vec![];
        let mut mods_hit: Vec<String> = vec![];
        let mut first_caps: Option<Vec<String>> = None;
        for c in rx.captures_iter(text) {
            let caps: Vec<String> = c
                .iter()
                .map(|m| m.map(|m| short(m.as_str().trim(), 240)).unwrap_or_default())
                .collect();
            if let Some(g) = def.r#mod {
                if let Some(id) = caps.get(g).filter(|s| !s.is_empty()) {
                    if !mods_hit.contains(id) {
                        mods_hit.push(id.clone());
                    }
                }
            }
            if let Some(t) = &def.item {
                let it = Text {
                    en: fill(&t.en, &caps, &[]),
                    ko: ko_phrases(&fill(&t.ko, &caps, &[])),
                };
                if !it.en.is_empty() && !items.iter().any(|x| x.en == it.en) {
                    items.push(it);
                }
            }
            if first_caps.is_none() {
                first_caps = Some(caps);
            }
            if items.len() >= def.max && (def.item.is_some() || first_caps.is_some()) {
                break;
            }
        }
        let Some(caps) = first_caps else { continue };
        let mut extra: Vec<(&str, String)> = vec![];
        if def.id == "java-too-old" {
            let need = caps
                .get(1)
                .and_then(|s| s.parse::<u32>().ok())
                .map(|v| v.saturating_sub(44))
                .unwrap_or(0);
            let have = caps
                .get(2)
                .and_then(|s| s.parse::<u32>().ok())
                .map(|v| v.saturating_sub(44))
                .unwrap_or(0);
            extra.push(("need", need.to_string()));
            extra.push(("have", have.to_string()));
        }
        // The mod whose entrypoint was running is often a bystander; the root cause below weighs more.
        let weight = if def.id == "fabric-entrypoint" { 6 } else { 10 };
        for id in &mods_hit {
            scores.add(id, weight, "rule", "");
        }
        findings.push(Finding {
            rule: def.id.clone(),
            severity: def.severity.clone(),
            title: Text {
                en: fill(&def.title.en, &caps, &extra),
                ko: fill(&def.title.ko, &caps, &extra),
            },
            explain: Text {
                en: fill(&def.explain.en, &caps, &extra),
                ko: fill(&def.explain.ko, &caps, &extra),
            },
            fix: Text {
                en: fill(&def.fix.en, &caps, &extra),
                ko: fill(&def.fix.ko, &caps, &extra),
            },
            items,
            mods: mods_hit,
        });
    }
    // Specific findings make generic ones noise.
    let has = |id: &str, f: &Vec<Finding>| f.iter().any(|x| x.rule == id);
    let mut drop: Vec<&str> = vec![];
    if has("fabric-missing-dep", &findings)
        || has("fabric-wrong-version", &findings)
        || has("forge-missing-dep", &findings)
    {
        drop.extend([
            "class-not-found",
            "no-such-method",
            "no-such-field",
            "fabric-entrypoint",
        ]);
    }
    if has("mixin-apply", &findings)
        || has("mixin-injection", &findings)
        || has("mixin-redirect-conflict", &findings)
    {
        drop.push("mixin-generic");
    }
    if has("java-too-old", &findings) {
        drop.push("java-version-required");
    }
    if has("gpu-driver-native", &findings) {
        drop.push("native-access-violation");
    }
    findings.retain(|f| !drop.contains(&f.rule.as_str()));
    // Class-not-found: name the library the class belongs to.
    for f in findings.iter_mut().filter(|f| {
        f.rule == "class-not-found" || f.rule == "no-such-method" || f.rule == "no-such-field"
    }) {
        for it in f.items.iter_mut() {
            let text = it.en.replace('/', ".");
            let class = text
                .split([' ', '\'', '"'])
                .find(|w| w.contains('.') && !w.starts_with("java."))
                .unwrap_or("")
                .split(['(', ':'])
                .next()
                .unwrap_or("")
                .to_string();
            let owner = mod_for_package(&class, jars)
                .map(|(id, _)| id.to_string())
                .or_else(|| {
                    hint_for(&class)
                        .filter(|h| h.kind != "loader")
                        .map(|h| h.name.clone())
                });
            if let Some(o) = owner {
                it.en = format!("{} (from {o})", it.en);
                it.ko = format!("{} ({o}의 것)", it.ko);
            }
        }
    }
    let order = |s: &str| match s {
        "error" => 0,
        "warning" => 1,
        _ => 2,
    };
    findings.sort_by_key(|f| order(&f.severity));

    // Named by the loader.
    for c in re_suspected().captures_iter(text) {
        scores.add(&c[2], 12, "suspected-by-forge", "");
    }
    for c in re_mod_section().captures_iter(text) {
        scores.add(&c[1], 10, "named-by-loader", "");
    }

    // Exception chain.
    let all = traces(text);
    let picked = pick_trace(text, &all);
    let mut exception = None;
    if let Some(trace) = picked {
        let root = trace.last().unwrap();
        let mut frames_out: Vec<Frame> = vec![];
        let mut seen_frames = 0usize;
        let mut ordered: Vec<(&RawFrame, bool)> = root.frames.iter().map(|f| (f, true)).collect();
        if root.frames.len() < 6 && trace.len() > 1 {
            ordered.extend(trace[0].frames.iter().map(|f| (f, false)));
        }
        // Mod ids that this report already names: listed mods, Mixin handler owners and rule hits.
        let mut known_ids: Vec<String> = mods.iter().map(|m| m.id.to_ascii_lowercase()).collect();
        for t in trace {
            for f in &t.frames {
                if let Some(c) = re_handler().captures(&f.method) {
                    known_ids.push(c[1].to_ascii_lowercase());
                }
            }
        }
        known_ids.extend(scores.map.keys().map(|k| k.to_ascii_lowercase()));
        known_ids.retain(|id| id.len() >= 4 && !SKIP_IDS.contains(&id.as_str()));
        let by_segment = |class: &str| -> Option<String> {
            let segs: Vec<&str> = class.split('.').collect();
            segs.iter()
                .take(segs.len().saturating_sub(1))
                .find_map(|s| {
                    let s = s.to_ascii_lowercase();
                    known_ids.iter().find(|id| **id == s).cloned()
                })
        };
        let mut top_scored = 0;
        for (f, in_root) in &ordered {
            seen_frames += 1;
            let mut owner = String::new();
            let mut owner_file = String::new();
            let handler = re_handler().captures(&f.method).map(|c| c[1].to_string());
            if let Some(h) = &handler {
                owner = h.clone();
                scores.add(h, if *in_root { 6 } else { 3 }, "mixin-handler", "");
            }
            if owner.is_empty()
                && !f.module_mod.is_empty()
                && !SKIP_IDS.contains(&f.module_mod.as_str())
                && f.module_mod != "minecraft"
            {
                owner = f.module_mod.clone();
            }
            if owner.is_empty() && !is_library(&f.class) {
                if let Some((id, file)) = mod_for_package(&f.class, jars) {
                    owner = id.into();
                    owner_file = file.into();
                } else if let Some(h) = hint_for(&f.class) {
                    if h.kind != "loader" {
                        owner = if h.id.is_empty() {
                            h.name.clone()
                        } else {
                            h.id.clone()
                        };
                    }
                } else if let Some(id) = by_segment(&f.class) {
                    owner = id;
                }
            }
            if owner.is_empty() && !library_jar(&f.jar) {
                if let Some(j) = mod_for_jar(&f.jar, jars) {
                    if let Some(m) = j.top_mods().next() {
                        owner = m.id.clone();
                        owner_file = j.file.clone();
                    }
                } else {
                    let guess = jar_id_guess(&f.jar);
                    owner = if guess.is_empty() {
                        f.jar.clone()
                    } else {
                        guess
                    };
                    owner_file = f.jar.clone();
                }
            }
            if !owner.is_empty() && handler.is_none() {
                let points = if *in_root && top_scored < 3 {
                    5 - top_scored as u32
                } else if *in_root {
                    2
                } else {
                    1
                };
                let reason = if *in_root && top_scored < 3 {
                    "top-frame"
                } else {
                    "stack-frame"
                };
                if *in_root {
                    top_scored += 1;
                }
                scores.add(&owner, points, reason, &owner_file);
            }
            if frames_out.len() < 14 {
                let src = if f.source.is_empty() {
                    String::new()
                } else {
                    format!("({})", f.source)
                };
                frames_out.push(Frame {
                    text: format!("{}.{}{}", f.class, f.method, src),
                    owner,
                });
            }
        }
        // Handlers anywhere in the chosen trace.
        for t in trace {
            for f in &t.frames {
                if let Some(c) = re_handler().captures(&f.method) {
                    scores.add(&c[1], 1, "mixin-handler", "");
                }
            }
        }
        exception = Some(Exception {
            chain: trace
                .iter()
                .map(|t| Throwable {
                    class: t.class.clone(),
                    message: short(&t.message, 1200),
                })
                .collect(),
            frames: frames_out,
            more_frames: seen_frames.saturating_sub(14),
        });
    }

    // Mixin "from mod X" and "Mixins in Stacktrace".
    for c in re_from_mod().captures_iter(text) {
        scores.add(&c[1], 4, "named-by-loader", "");
    }
    if let Some(pos) = text.find("Mixins in Stacktrace:") {
        let block: String = text[pos..]
            .lines()
            .skip(1)
            .take_while(|l| l.starts_with('\t') || l.starts_with(' '))
            .collect::<Vec<_>>()
            .join("\n");
        for c in re_mixin_cfg().captures_iter(&block) {
            let id = mod_for_config(&c[1], jars).unwrap_or_else(|| config_guess(&c[1]));
            scores.add(&id, 2, "mixin-in-stack", "");
        }
    }

    // Build suspects: merge keys that are files of a known mod, attach names.
    let mut suspects: Vec<Suspect> = scores
        .map
        .into_iter()
        .map(|(id, (score, reasons, file))| {
            let mut name = id.clone();
            let mut file = file;
            for j in jars {
                if let Some(m) = j.mods.iter().find(|m| m.id == id) {
                    if !m.name.is_empty() {
                        name = m.name.clone();
                    }
                    if file.is_empty() {
                        file = j.file.clone();
                    }
                    break;
                }
            }
            if name == id {
                if let Some(m) = mods.iter().find(|m| m.id == id) {
                    if file.is_empty() {
                        file = m.file.clone();
                    }
                }
            }
            Suspect {
                id,
                name,
                file,
                score,
                reasons,
            }
        })
        .filter(|s| !s.id.starts_with("fabric-") || s.score >= 6)
        .collect();
    suspects.sort_by(|a, b| b.score.cmp(&a.score).then(a.id.cmp(&b.id)));
    suspects.truncate(6);

    let mut plexus_codes: Vec<String> = re_plexus_code()
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect();
    plexus_codes.sort();
    plexus_codes.dedup();

    let plexus_hint = !env.plexus
        && (findings
            .iter()
            .any(|f| f.rule == "fabric-mod-on-forge" || f.rule == "not-valid-mod-file")
            || (matches!(env.loader.as_str(), "forge" | "neoforge")
                && (text.contains("fabric.mod.json") || text.contains("Sinytra Connector")))
            || (matches!(env.loader.as_str(), "fabric" | "quilt") && text.contains("mods.toml")));

    CrashReport {
        env,
        mods,
        exception,
        findings,
        suspects,
        plexus_codes,
        plexus_hint,
        lines: text.lines().count(),
        truncated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connector_entrypoint_names_mod_from_jar() {
        let log = "---- Minecraft Crash Report ----\nDescription: Initializing game\n\n\
java.lang.RuntimeException: Could not execute entrypoint stage 'main' due to errors, provided by 'woodmod' at 'a.b.WoodMod'!\n\
\tat net.fabricmc.loader.impl.FabricLoaderImpl.invokeEntrypoints(FabricLoaderImpl.java:136) ~[Connector-1.0.0-beta.49+1.20.1.jar%231173!/:1.0.0] {}\n\
Caused by: java.lang.NoSuchMethodError: 'void com.terraformersmc.terraform.sign.block.TerraformSignBlock.<init>(int)'\n\
\tat a.b.content.WoodBundle.<init>(WoodBundle.java:70) ~[woodmod-2.7.21+1.20.1_mapped_srg_1.20.1.jar%234006!/:?] {re:classloading}\n\
\tat a.b.WoodMod.onInitialize(WoodMod.java:35) ~[woodmod-2.7.21+1.20.1_mapped_srg_1.20.1.jar%234006!/:?] {re:classloading}\n\
\tat org.sinytra.connector.mod.ConnectorLoader.load(ConnectorLoader.java:44) ~[Connector-1.0.0-beta.49+1.20.1-mod.jar%231191!/:1.0.0] {}\n\n\
-- System Details --\n\tMinecraft Version: 1.20.1\n\tIs Modded: Definitely; Client brand changed to 'forge'\n\tSinytra Connector: 1.0.0-beta.49+1.20.1\n";
        let r = analyze_crash(log, &[]);
        assert_eq!(r.env.loader, "forge");
        assert!(r.plexus_hint);
        assert_eq!(
            r.suspects.len(),
            1,
            "{:?}",
            r.suspects.iter().map(|s| &s.id).collect::<Vec<_>>()
        );
        assert_eq!(r.suspects[0].id, "woodmod");
        let nsm = r
            .findings
            .iter()
            .find(|f| f.rule == "no-such-method")
            .expect("no-such-method");
        assert!(nsm.items[0].en.contains("Terraform API"));
    }

    #[test]
    fn mixin_handler_outranks_entrypoint_bystander() {
        let log = "---- Minecraft Crash Report ----\nDescription: Initializing game\n\n\
java.lang.RuntimeException: Could not execute entrypoint stage 'client' due to errors, provided by 'rainmod' at 'p.rain.Entry'!\n\
\tat net.fabricmc.loader.impl.FabricLoaderImpl.invokeEntrypoints(FabricLoaderImpl.java:416)\n\
Caused by: java.lang.ExceptionInInitializerError\n\
\tat knot//p.rain.RenderType.<clinit>(RenderType.java:14)\n\
\t... 3 more\n\
Caused by: java.lang.IllegalArgumentException: Cannot assign shadow shader\n\
\tat knot//net.irisshaders.iris.pipeline.IrisPipelines.assignPipeline(IrisPipelines.java:347)\n\
\tat knot//com.github.someone.camtweak.compat.iris.IrisCompat.assignPipelines(IrisCompat.java:15)\n\
\tat knot//net.minecraft.client.renderer.RenderPipelines.handler$gcb000$camtweak$init(RenderPipelines.java:3486)\n\
\tat knot//net.minecraft.client.renderer.RenderPipelines.<clinit>(RenderPipelines.java:1385)\n";
        let r = analyze_crash(log, &[]);
        assert_eq!(r.env.loader, "fabric");
        assert_eq!(r.suspects[0].id, "camtweak");
    }

    #[test]
    fn korean_version_phrases() {
        assert_eq!(
            ko_phrases("Install foo, version 1.2 or later."),
            "foo 설치 (1.2 이상)"
        );
        assert_eq!(
            ko_phrases("A에 b가 필요해요 (any version)"),
            "A에 b가 필요해요 (모든 버전)"
        );
    }

    #[test]
    fn jar_names_to_ids() {
        assert_eq!(
            jar_id_guess("blockus-2.7.21+1.20.1_mapped_srg_1.20.1.jar"),
            "blockus"
        );
        assert_eq!(
            jar_id_guess("Connector-1.0.0-beta.49+1.20.1.jar"),
            "connector"
        );
        assert_eq!(jar_id_guess("sodium-fabric-0.5.11+mc1.21.jar"), "sodium");
        assert_eq!(jar_id_guess("create-1.20.1-0.5.1.f.jar"), "create");
        assert_eq!(jar_id_guess("jei_1.20.1-15.2.0.27.jar"), "jei");
        assert_eq!(
            jar_id_guess("Xaeros_Minimap_24.0.3_Forge_1.20.jar"),
            "xaeros_minimap"
        );
    }

    #[test]
    fn rules_compile() {
        let (n, broken) = rule_stats();
        assert!(broken.is_empty(), "broken rules: {broken:?}");
        assert!(n > 30);
    }

    #[test]
    fn fabric_missing_dependency() {
        let log = "[12:00:00] [main/INFO]: Loading Minecraft 1.20.1 with Fabric Loader 0.15.11\n\
[12:00:01] [main/ERROR]: Incompatible mods found!\n\
net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible with the game or each other!\n\
A potential solution has been determined, this may resolve your problem:\n\
\t - Install fabric-api, any version.\n\
More details:\n\
\t - Mod 'Sodium Extra' (sodium-extra) 0.5.1+mc1.20.1 requires any version of fabric-api, which is missing!\n\
\tat net.fabricmc.loader.impl.FormattedException.ofLocalized(FormattedException.java:51) ~[fabric-loader-0.15.11.jar:?]\n";
        let r = analyze_crash(log, &[]);
        assert_eq!(r.env.minecraft, "1.20.1");
        assert_eq!(r.env.loader, "fabric");
        let f = r
            .findings
            .iter()
            .find(|f| f.rule == "fabric-missing-dep")
            .expect("finding");
        assert_eq!(f.mods, vec!["sodium-extra"]);
        assert!(f.items[0].en.contains("fabric-api"), "{:?}", f.items);
        assert!(r.findings.iter().any(|f| f.rule == "fabric-solution"));
        assert_eq!(r.suspects[0].id, "sodium-extra");
    }

    #[test]
    fn java_class_version() {
        let log = "java.lang.UnsupportedClassVersionError: foo/Bar has been compiled by a more recent version of the Java Runtime (class file version 65.0), this version of the Java Runtime only recognizes class file versions up to 61.0\n\tat java.base/java.lang.ClassLoader.defineClass1(Native Method)\n";
        let r = analyze_crash(log, &[]);
        let f = r
            .findings
            .iter()
            .find(|f| f.rule == "java-too-old")
            .unwrap();
        assert!(
            f.explain.en.contains("Java 21") && f.explain.en.contains("Java 17"),
            "{}",
            f.explain.en
        );
    }

    #[test]
    fn forge_frames_and_suspects() {
        let log = "---- Minecraft Crash Report ----\n// Oops.\n\nTime: 2026-01-01\nDescription: Ticking entity\n\n\
java.lang.NullPointerException: Cannot invoke \"Object.toString()\" because \"x\" is null\n\
\tat TRANSFORMER/coolmod@1.2.3/com.example.coolmod.Thing.tick(Thing.java:42) ~[coolmod-1.2.3.jar%23101!/:1.2.3] {re:classloading}\n\
\tat TRANSFORMER/minecraft@1.20.1/net.minecraft.world.entity.Entity.m_8119_(Entity.java:1) ~[forge-1.20.1-47.2.0.jar%23200!/:?]\n\
\n-- System Details --\nDetails:\n\tMinecraft Version: 1.20.1\n\tJava Version: 17.0.8, Eclipse Adoptium\n\
\tForge: net.minecraftforge:47.2.0\n\tSuspected Mods: Cool Mod (coolmod), Version: 1.2.3\n";
        let r = analyze_crash(log, &[]);
        assert_eq!(r.env.kind, "crash-report");
        assert_eq!(r.env.loader, "forge");
        assert_eq!(r.env.java, "17.0.8");
        assert_eq!(r.suspects[0].id, "coolmod");
        let e = r.exception.unwrap();
        assert_eq!(e.chain[0].class, "java.lang.NullPointerException");
        assert_eq!(e.frames[0].owner, "coolmod");
    }

    #[test]
    fn mixin_handler_names_mod() {
        let log = "[main/ERROR]: crash\njava.lang.IllegalStateException: boom\n\tat net.minecraft.class_310.handler$zza000$fancymod$onTick(class_310.java:12) ~[client-intermediary.jar:?]\n\tat net.minecraft.class_310.method_1574(class_310.java:9) ~[client-intermediary.jar:?]\n";
        let r = analyze_crash(log, &[]);
        assert_eq!(r.suspects[0].id, "fancymod");
    }

    #[test]
    fn single_exception_frames_not_repeated() {
        let log = "net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible!\n\tat net.fabricmc.loader.impl.FabricLoaderImpl.load(FabricLoaderImpl.java:204)\n";
        let r = analyze_crash(log, &[]);
        let e = r.exception.expect("exception");
        assert_eq!(e.frames.len(), 1);
    }
}
