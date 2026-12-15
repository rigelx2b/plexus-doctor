//! What the core reads out of a jar, and what it reports. Everything here serialises to the JSON the page reads.

use crate::version::{RangeSyntax, Version, VersionReq};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    Fabric,
    Quilt,
    Forge,
    NeoForge,
    Plexus,
}

impl Loader {
    pub fn name(self) -> &'static str {
        match self {
            Loader::Fabric => "fabric",
            Loader::Quilt => "quilt",
            Loader::Forge => "forge",
            Loader::NeoForge => "neoforge",
            Loader::Plexus => "plexus",
        }
    }

    /// Fabric and Quilt mods share one world of mod ids (Quilt Loader runs Fabric mods). Forge and NeoForge each have
    /// their own. Plexus mods live beside Fabric mods (they can depend on each other).
    pub fn family(self) -> Family {
        match self {
            Loader::Fabric | Loader::Quilt | Loader::Plexus => Family::FabricLike,
            Loader::Forge => Family::Forge,
            Loader::NeoForge => Family::NeoForge,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Family {
    FabricLike,
    Forge,
    NeoForge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Both,
    Client,
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DepKind {
    Required,
    Optional,
    Recommends,
    Breaks,
    Conflicts,
    Incompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dep {
    pub id: String,
    pub kind: DepKind,
    /// The range as written (`*` for any).
    pub range: String,
    pub syntax: RangeSyntax,
    #[serde(default)]
    pub side: Side,
}

impl Dep {
    pub fn req(&self) -> VersionReq {
        match self.syntax {
            RangeSyntax::Fabric => {
                let items: Vec<String> = self.range.split(" || ").map(|s| s.to_string()).collect();
                VersionReq::parse_fabric_list(&items)
            }
            RangeSyntax::Maven => VersionReq::parse_maven(&self.range),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: Loader,
    #[serde(default)]
    pub side: Side,
    #[serde(default)]
    pub deps: Vec<Dep>,
    #[serde(default)]
    pub provides: Vec<String>,
    /// Set for a mod found inside another jar (jar-in-jar); holds the outer mod's id.
    #[serde(default)]
    pub bundled_by: Option<String>,
    #[serde(default)]
    pub description: String,
}

impl ModInfo {
    pub fn version(&self) -> Version {
        Version::parse(&self.version)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileKind {
    /// Has at least one mod metadata file.
    Mod,
    /// A Bukkit/Spigot/Paper/Velocity/BungeeCord plugin: belongs in `plugins/`, not `mods/`.
    Plugin,
    ResourcePack,
    ShaderPack,
    DataPack,
    Optifine,
    /// A Forge/NeoForge library jar (`FMLModType: LIBRARY`/`GAMELIBRARY` in its manifest): loaded, but not a mod.
    Library,
    /// Classes but no metadata (a library, or a mod for a loader this tool does not know).
    NoMetadata,
    /// Not a readable zip.
    Broken,
}

/// One injection or overwrite a Mixin makes, after the refmap.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixinTouch {
    /// Target class, internal name (`net/minecraft/class_310`).
    pub class: String,
    /// Target method name (no owner, no descriptor).
    pub method: String,
    /// `overwrite`, `redirect`, `inject`, `modify-arg`, `modify-variable`, `modify-constant`, `wrap-operation`, ...
    pub kind: String,
    /// For `redirect`/`wrap-operation`: the call or field it replaces (`@At` target).
    #[serde(default)]
    pub at: String,
    /// The Mixin class that does it (`me/jellysquid/mods/sodium/mixin/Foo`).
    pub mixin: String,
    pub config: String,
    /// The mod (or bundled mod) whose config this is.
    #[serde(default)]
    pub mod_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MixinSummary {
    pub configs: Vec<String>,
    pub classes: usize,
    /// Target classes this jar's Mixins touch (for the summary).
    pub targets: usize,
    pub touches: Vec<MixinTouch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JarReport {
    pub file: String,
    pub size: u64,
    pub kind: FileKind,
    pub mods: Vec<ModInfo>,
    #[serde(default)]
    pub mixins: MixinSummary,
    /// Packages of the jar's own classes (not bundled jars), to tell which mod a stack frame belongs to.
    #[serde(default)]
    pub packages: Vec<String>,
    /// Problems reading this one file (bad JSON, bad TOML...): `kind` + detail.
    #[serde(default)]
    pub read_errors: Vec<String>,
    /// Plugin name, pack description... for non-mod files.
    #[serde(default)]
    pub note: String,
}

impl JarReport {
    pub fn top_mods(&self) -> impl Iterator<Item = &ModInfo> {
        self.mods.iter().filter(|m| m.bundled_by.is_none())
    }

    pub fn loaders(&self) -> Vec<Loader> {
        let mut l: Vec<Loader> = self.top_mods().map(|m| m.loader).collect();
        l.sort();
        l.dedup();
        l
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// One finding. The page builds its sentence from `kind` and `params` in the chosen language.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub kind: String,
    pub severity: Severity,
    /// Files the issue is about (for highlighting rows).
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub params: serde_json::Map<String, serde_json::Value>,
}

impl Issue {
    pub fn new(kind: &str, severity: Severity) -> Issue {
        Issue {
            kind: kind.into(),
            severity,
            files: vec![],
            params: Default::default(),
        }
    }

    pub fn param(mut self, key: &str, value: impl Into<serde_json::Value>) -> Issue {
        self.params.insert(key.into(), value.into());
        self
    }

    pub fn file(mut self, f: &str) -> Issue {
        if !self.files.iter().any(|x| x == f) {
            self.files.push(f.into());
        }
        self
    }
}
