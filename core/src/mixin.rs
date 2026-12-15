//! Mixin configs and classes: which game methods a mod's Mixins overwrite, redirect or inject into.

use crate::classfile::{self, Annotation, Elem};
use crate::meta::lenient_json;
use crate::model::{MixinSummary, MixinTouch};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

const MAX_TOUCHES: usize = 6000;
const MAX_CLASSES: usize = 3000;

type Refmap = HashMap<String, HashMap<String, String>>;

fn read_refmap(text: &str) -> Refmap {
    let mut out: Refmap = HashMap::new();
    let Ok(v) = lenient_json(text) else {
        return out;
    };
    if let Some(Value::Object(m)) = v.get("mappings") {
        for (cls, entries) in m {
            if let Value::Object(e) = entries {
                let inner = out.entry(cls.clone()).or_default();
                for (k, val) in e {
                    if let Some(s) = val.as_str() {
                        inner.insert(k.clone(), s.to_string());
                    }
                }
            }
        }
    }
    out
}

/// `Lowner;name(desc)ret`, `name(desc)ret`, `name`, `owner.name` → `name`.
pub fn method_name(selector: &str) -> String {
    let mut s = selector.trim();
    if s.starts_with('L') {
        if let Some(i) = s.find(';') {
            s = &s[i + 1..];
        }
    }
    let s = s.split('(').next().unwrap_or(s);
    let s = s.rsplit(['.', ':']).next().unwrap_or(s);
    s.trim_end_matches('*').to_string()
}

fn kind_of(ty: &str) -> Option<&'static str> {
    let simple = ty.trim_end_matches(';').rsplit('/').next().unwrap_or(ty);
    Some(match simple {
        "Overwrite" => "overwrite",
        "Inject" => "inject",
        "Redirect" => "redirect",
        "ModifyArg" | "ModifyArgs" => "modify-arg",
        "ModifyVariable" => "modify-variable",
        "ModifyConstant" => "modify-constant",
        "WrapOperation" => "wrap-operation",
        "ModifyExpressionValue" => "modify-expression",
        "ModifyReturnValue" => "modify-return",
        "WrapWithCondition" => "wrap-condition",
        "WrapMethod" => "wrap-method",
        "ModifyReceiver" => "modify-receiver",
        _ => return None,
    })
}

/// Read Mixin configs from a jar. `read` returns a file's bytes by path inside the jar.
pub fn summarize(
    configs: &[(String, String)],
    read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
) -> MixinSummary {
    let mut summary = MixinSummary::default();
    let mut targets: BTreeSet<String> = BTreeSet::new();
    let mut seen_configs = BTreeSet::new();
    for (cfg_path, _side) in configs {
        if !seen_configs.insert(cfg_path.clone()) {
            continue;
        }
        let Some(bytes) = read(cfg_path) else {
            continue;
        };
        let Ok(cfg) = lenient_json(&String::from_utf8_lossy(&bytes)) else {
            continue;
        };
        summary.configs.push(cfg_path.clone());
        let package = cfg
            .get("package")
            .and_then(|p| p.as_str())
            .unwrap_or("")
            .replace('.', "/");
        let refmap = cfg
            .get("refmap")
            .and_then(|r| r.as_str())
            .and_then(|p| read(p))
            .map(|b| read_refmap(&String::from_utf8_lossy(&b)))
            .unwrap_or_default();
        let mut names: Vec<String> = Vec::new();
        for key in ["mixins", "client", "server"] {
            if let Some(Value::Array(a)) = cfg.get(key) {
                names.extend(a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())));
            }
        }
        for n in names {
            if summary.classes >= MAX_CLASSES {
                break;
            }
            let internal = if package.is_empty() {
                n.replace('.', "/")
            } else {
                format!("{}/{}", package, n.replace('.', "/"))
            };
            let Some(cb) = read(&format!("{internal}.class")) else {
                continue;
            };
            let Some(info) = classfile::parse(&cb) else {
                continue;
            };
            summary.classes += 1;
            let refs = refmap.get(&internal);
            let map = |s: &str| -> String {
                refs.and_then(|r| r.get(s))
                    .cloned()
                    .unwrap_or_else(|| s.to_string())
            };
            let Some(mixin_ann) = info
                .annotations
                .iter()
                .find(|a| a.ty == "Lorg/spongepowered/asm/mixin/Mixin;")
            else {
                continue;
            };
            let mut classes: Vec<String> = Vec::new();
            if let Some(Elem::Array(vals)) = mixin_ann.get("value") {
                for v in vals {
                    if let Elem::Class(d) = v {
                        classes.push(d.trim_start_matches('L').trim_end_matches(';').to_string());
                    }
                }
            }
            for t in mixin_ann.strings("targets") {
                classes.push(map(&t).replace('.', "/"));
            }
            for c in &classes {
                targets.insert(c.clone());
            }
            for m in &info.methods {
                for ann in &m.annotations {
                    let Some(kind) = kind_of(&ann.ty) else {
                        continue;
                    };
                    let methods: Vec<String> = if kind == "overwrite" {
                        vec![m.name.clone()]
                    } else {
                        let mut v = ann.strings("method");
                        for desc in ann.annotations("target") {
                            if let Some(Elem::Str(s)) = desc.get("value") {
                                v.push(s.clone());
                            }
                        }
                        v
                    };
                    let at = at_target(ann).map(|t| map(&t)).unwrap_or_default();
                    for sel in methods {
                        let mapped = map(&sel);
                        let mname = method_name(&mapped);
                        if mname.is_empty() {
                            continue;
                        }
                        for c in &classes {
                            if summary.touches.len() >= MAX_TOUCHES {
                                break;
                            }
                            summary.touches.push(MixinTouch {
                                class: c.clone(),
                                method: mname.clone(),
                                kind: kind.to_string(),
                                at: at.clone(),
                                mixin: info.name.clone(),
                                config: cfg_path.clone(),
                                mod_id: String::new(),
                            });
                        }
                    }
                }
            }
        }
    }
    summary.targets = targets.len();
    summary
}

fn at_target(ann: &Annotation) -> Option<String> {
    for at in ann.annotations("at") {
        let t = at.strings("target");
        if let Some(first) = t.first() {
            return Some(first.clone());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_selectors() {
        assert_eq!(
            method_name("Lnet/minecraft/class_310;method_1508()V"),
            "method_1508"
        );
        assert_eq!(
            method_name("render(Lnet/minecraft/class_4587;F)V"),
            "render"
        );
        assert_eq!(method_name("tick"), "tick");
        assert_eq!(method_name("<init>*"), "<init>");
    }
}
