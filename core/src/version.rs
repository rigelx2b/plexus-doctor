//! Lenient version numbers and the two range syntaxes mods use: Fabric/Quilt predicates (`>=1.2 <2`, `^1.2`,
//! `~1.20.1`, `1.20.x`, `*`) and Maven ranges (`[1.2,2.0)`, `[47,)`), which Forge and NeoForge use.
//!
//! Versions are compared the way semantic versioning does where it can: numeric release parts first (missing parts
//! count as 0), a pre-release (`-beta.1`) sorts before its release, and build metadata (`+mc1.20.1`) is ignored.
//! Anything that does not start with a number (snapshots like `24w14a`) only equals itself.

use serde::Serialize;
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub raw: String,
    release: Vec<u64>,
    pre: Vec<PreId>,
    numeric: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PreId {
    Num(u64),
    Text(String),
}

impl Version {
    pub fn parse(raw: &str) -> Version {
        let raw = raw.trim().to_string();
        let without_build = raw.split('+').next().unwrap_or("");
        let (main, pre) = match without_build.find('-') {
            Some(i) => (&without_build[..i], Some(&without_build[i + 1..])),
            None => (without_build, None),
        };
        let mut release = Vec::new();
        // Snapshots (`24w14a`) have no order against releases.
        let b = main.as_bytes();
        let snapshot = b.len() >= 6
            && b[0].is_ascii_digit()
            && b[1].is_ascii_digit()
            && b[2] == b'w'
            && b[3].is_ascii_digit();
        let mut numeric = !main.is_empty() && !snapshot;
        let mut extra_pre: Vec<PreId> = Vec::new();
        for part in main.split('.').take_while(|_| numeric) {
            if let Ok(n) = part.parse::<u64>() {
                if extra_pre.is_empty() {
                    release.push(n);
                    continue;
                }
            }
            // `1.21-pre1` style handled by the '-' split; `1.0rc1` or `1.20.1a`: digits then letters.
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() && extra_pre.is_empty() {
                release.push(digits.parse().unwrap_or(0));
                extra_pre.push(PreId::Text(part[digits.len()..].to_ascii_lowercase()));
            } else if release.is_empty() {
                numeric = false;
                break;
            } else {
                extra_pre.push(pre_id(part));
            }
        }
        let mut pre_ids: Vec<PreId> = extra_pre;
        if let Some(p) = pre {
            pre_ids.extend(p.split(['.', '-']).filter(|s| !s.is_empty()).map(pre_id));
        }
        Version {
            raw,
            release,
            pre: pre_ids,
            numeric,
        }
    }

    pub fn is_numeric(&self) -> bool {
        self.numeric
    }

    pub fn release(&self) -> &[u64] {
        &self.release
    }

    pub fn is_pre_release(&self) -> bool {
        !self.pre.is_empty()
    }

    /// Compare two versions; `None` when one of them is not numeric and they are not equal text.
    pub fn compare(&self, other: &Version) -> Option<Ordering> {
        if !self.numeric || !other.numeric {
            return if self.raw.eq_ignore_ascii_case(&other.raw) {
                Some(Ordering::Equal)
            } else {
                None
            };
        }
        let len = self.release.len().max(other.release.len());
        for i in 0..len {
            let a = self.release.get(i).copied().unwrap_or(0);
            let b = other.release.get(i).copied().unwrap_or(0);
            match a.cmp(&b) {
                Ordering::Equal => {}
                ord => return Some(ord),
            }
        }
        Some(match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => self.pre.cmp(&other.pre),
        })
    }
}

fn pre_id(s: &str) -> PreId {
    match s.parse::<u64>() {
        Ok(n) => PreId::Num(n),
        Err(_) => PreId::Text(s.to_ascii_lowercase()),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RangeSyntax {
    Fabric,
    Maven,
}

#[derive(Debug, Clone)]
struct Bound {
    version: Version,
    inclusive: bool,
}

/// One interval: every bound present must hold. An `exact` interval with a non-numeric version matches by text.
#[derive(Debug, Clone, Default)]
struct Interval {
    lower: Option<Bound>,
    upper: Option<Bound>,
}

impl Interval {
    fn contains(&self, v: &Version) -> bool {
        if let Some(lo) = &self.lower {
            match v.compare(&lo.version) {
                Some(Ordering::Greater) => {}
                Some(Ordering::Equal) if lo.inclusive => {}
                Some(Ordering::Equal) => return false,
                Some(Ordering::Less) => return false,
                None => return false,
            }
        }
        if let Some(hi) = &self.upper {
            match v.compare(&hi.version) {
                Some(Ordering::Less) => {}
                Some(Ordering::Equal) if hi.inclusive => {}
                _ => return false,
            }
        }
        true
    }
}

/// A version requirement: any of `alternatives` (OR) matching makes it hold. Unparsed parts are kept in `raw`.
#[derive(Debug, Clone)]
pub struct VersionReq {
    pub raw: String,
    pub syntax: RangeSyntax,
    alternatives: Vec<Interval>,
    any: bool,
}

impl VersionReq {
    pub fn any(syntax: RangeSyntax) -> VersionReq {
        VersionReq {
            raw: "*".into(),
            syntax,
            alternatives: vec![],
            any: true,
        }
    }

    pub fn is_any(&self) -> bool {
        self.any
    }

    pub fn matches(&self, v: &Version) -> bool {
        self.any || self.alternatives.iter().any(|i| i.contains(v))
    }

    /// The smallest lower bound across alternatives (used to guess which Minecraft version a mod targets).
    pub fn lowest_version(&self) -> Option<Version> {
        let mut best: Option<Version> = None;
        for alt in &self.alternatives {
            if let Some(lo) = &alt.lower {
                if lo.version.is_numeric()
                    && best
                        .as_ref()
                        .map(|b| lo.version.compare(b) == Some(Ordering::Less))
                        .unwrap_or(true)
                {
                    best = Some(lo.version.clone());
                }
            }
        }
        best
    }

    /// Every version that appears as a bound, for building a list of candidate versions.
    pub fn mentioned_versions(&self) -> Vec<Version> {
        let mut out = Vec::new();
        for alt in &self.alternatives {
            for b in [&alt.lower, &alt.upper].into_iter().flatten() {
                out.push(b.version.clone());
            }
        }
        out
    }

    /// Fabric and Quilt: a string or a list of strings (OR). Inside one string, space-separated terms all hold (AND).
    pub fn parse_fabric_list(items: &[String]) -> VersionReq {
        let raw = items.join(" || ");
        let mut alternatives = Vec::new();
        for item in items {
            match parse_fabric_one(item) {
                Some(None) => {
                    return VersionReq {
                        raw,
                        syntax: RangeSyntax::Fabric,
                        alternatives: vec![],
                        any: true,
                    }
                }
                Some(Some(i)) => alternatives.push(i),
                None => {}
            }
        }
        let any = alternatives.is_empty() && items.is_empty();
        VersionReq {
            raw,
            syntax: RangeSyntax::Fabric,
            alternatives,
            any,
        }
    }

    pub fn parse_fabric(s: &str) -> VersionReq {
        // Some mods write `>=1.2 || <0.5` style even though Fabric uses lists for OR.
        let items: Vec<String> = s.split("||").map(|p| p.trim().to_string()).collect();
        VersionReq::parse_fabric_list(&items)
    }

    /// Maven ranges as Forge reads them: `[a,b)`, `(,b]`, `[a]`, comma-joined ranges (OR), and a bare version, which
    /// Maven treats as a recommendation that matches anything.
    pub fn parse_maven(s: &str) -> VersionReq {
        let raw = s.trim().to_string();
        let t = raw.as_str();
        if t.is_empty() || t == "*" || !(t.starts_with('[') || t.starts_with('(')) {
            return VersionReq {
                raw,
                syntax: RangeSyntax::Maven,
                alternatives: vec![],
                any: true,
            };
        }
        let mut alternatives = Vec::new();
        let mut rest = t;
        while let Some(start) = rest.find(['[', '(']) {
            let open_incl = rest.as_bytes()[start] == b'[';
            let Some(end_rel) = rest[start..].find([']', ')']) else {
                break;
            };
            let end = start + end_rel;
            let close_incl = rest.as_bytes()[end] == b']';
            let body = &rest[start + 1..end];
            let mut interval = Interval::default();
            match body.split_once(',') {
                Some((lo, hi)) => {
                    let (lo, hi) = (lo.trim(), hi.trim());
                    if !lo.is_empty() {
                        interval.lower = Some(Bound {
                            version: Version::parse(lo),
                            inclusive: open_incl,
                        });
                    }
                    if !hi.is_empty() {
                        interval.upper = Some(Bound {
                            version: Version::parse(hi),
                            inclusive: close_incl,
                        });
                    }
                }
                None => {
                    let v = Version::parse(body.trim());
                    interval.lower = Some(Bound {
                        version: v.clone(),
                        inclusive: true,
                    });
                    interval.upper = Some(Bound {
                        version: v,
                        inclusive: true,
                    });
                }
            }
            alternatives.push(interval);
            rest = &rest[end + 1..];
        }
        let any = alternatives.is_empty();
        VersionReq {
            raw,
            syntax: RangeSyntax::Maven,
            alternatives,
            any,
        }
    }
}

/// `Some(None)` means "any version"; `Some(Some(i))` one interval; `None` unparseable (ignored).
fn parse_fabric_one(s: &str) -> Option<Option<Interval>> {
    let s = s.trim();
    if s.is_empty() || s == "*" {
        return Some(None);
    }
    let mut interval = Interval::default();
    for term in s.split_whitespace() {
        let (op, ver) = split_op(term);
        if ver == "*" || ver.eq_ignore_ascii_case("x") {
            continue;
        }
        let wildcard = ver
            .split('.')
            .position(|p| p == "x" || p == "X" || p == "*");
        match (op, wildcard) {
            ("", Some(pos)) | ("=", Some(pos)) => {
                let parts: Vec<&str> = ver.split('.').take(pos).collect();
                let lo = Version::parse(&parts.join("."));
                let mut up_parts: Vec<u64> = lo.release().to_vec();
                if let Some(last) = up_parts.last_mut() {
                    *last += 1;
                }
                set_lower(&mut interval, lo, true);
                if !up_parts.is_empty() {
                    set_upper(&mut interval, version_from(&up_parts, true), false);
                }
            }
            _ => {
                let ver = ver.replace(".x", "").replace(".X", "").replace(".*", "");
                let v = Version::parse(&ver);
                match op {
                    ">=" => set_lower(&mut interval, v, true),
                    ">" => set_lower(&mut interval, v, false),
                    "<=" => set_upper(&mut interval, v, true),
                    "<" => set_upper(&mut interval, v, false),
                    "~" => {
                        // ~1.2.3 → >=1.2.3 <1.3.0 ; ~1.2 → >=1.2 <1.3 ; ~1 → >=1 <2
                        let r = v.release().to_vec();
                        let next = if r.len() >= 2 {
                            vec![r[0], r[1] + 1]
                        } else {
                            vec![r.first().copied().unwrap_or(0) + 1]
                        };
                        set_lower(&mut interval, v, true);
                        set_upper(&mut interval, version_from(&next, true), false);
                    }
                    "^" => {
                        let r = v.release().to_vec();
                        let next = match r.as_slice() {
                            [0, minor, ..] => vec![0, minor + 1],
                            [major, ..] => vec![major + 1],
                            [] => vec![1],
                        };
                        set_lower(&mut interval, v, true);
                        set_upper(&mut interval, version_from(&next, true), false);
                    }
                    _ => {
                        if !v.is_numeric() && v.raw.is_empty() {
                            return None;
                        }
                        set_lower(&mut interval, v.clone(), true);
                        set_upper(&mut interval, v, true);
                    }
                }
            }
        }
    }
    Some(Some(interval))
}

/// An upper bound made from a release prefix. `pre_floor` makes it sort before every pre-release of that version, so
/// `<1.21` also excludes `1.21-pre1`, as Fabric's `1.20.x` and `~1.20` intend.
fn version_from(parts: &[u64], pre_floor: bool) -> Version {
    let raw = parts
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(".");
    let mut v = Version::parse(&raw);
    if pre_floor {
        v.pre = vec![PreId::Num(0)];
        // An all-numeric pre-release identifier sorts lowest of all identifiers.
    }
    v
}

fn set_lower(i: &mut Interval, v: Version, inclusive: bool) {
    i.lower = Some(Bound {
        version: v,
        inclusive,
    });
}

fn set_upper(i: &mut Interval, v: Version, inclusive: bool) {
    i.upper = Some(Bound {
        version: v,
        inclusive,
    });
}

fn split_op(term: &str) -> (&str, &str) {
    for op in [">=", "<=", ">", "<", "=", "~", "^"] {
        if let Some(rest) = term.strip_prefix(op) {
            return (op, rest.trim());
        }
    }
    ("", term)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s)
    }

    #[test]
    fn compares_releases_and_pre_releases() {
        assert_eq!(v("1.20.1").compare(&v("1.20")), Some(Ordering::Greater));
        assert_eq!(v("1.20").compare(&v("1.20.0")), Some(Ordering::Equal));
        assert_eq!(
            v("0.15.0-beta.2").compare(&v("0.15.0")),
            Some(Ordering::Less)
        );
        assert_eq!(
            v("0.92.0+1.20.1").compare(&v("0.92.0")),
            Some(Ordering::Equal)
        );
        assert_eq!(v("26.1.2").compare(&v("1.21.11")), Some(Ordering::Greater));
        assert_eq!(v("24w14a").compare(&v("1.20")), None);
        assert_eq!(v("mc1.20.1-0.5.3").compare(&v("1.0")), None);
    }

    #[test]
    fn fabric_predicates() {
        let r = VersionReq::parse_fabric(">=1.20 <1.20.5");
        assert!(r.matches(&v("1.20.1")) && !r.matches(&v("1.20.5")) && r.matches(&v("1.20")));
        let r = VersionReq::parse_fabric("~1.20.1");
        assert!(r.matches(&v("1.20.4")) && !r.matches(&v("1.21")));
        let r = VersionReq::parse_fabric("1.20.x");
        assert!(r.matches(&v("1.20.6")) && !r.matches(&v("1.21-pre1")) && !r.matches(&v("1.19.4")));
        let r = VersionReq::parse_fabric("^0.15.0");
        assert!(r.matches(&v("0.15.11")) && !r.matches(&v("0.16.0")));
        let r = VersionReq::parse_fabric_list(&["1.20.1".into(), "1.20.2".into()]);
        assert!(r.matches(&v("1.20.2")) && !r.matches(&v("1.20.3")));
        assert!(VersionReq::parse_fabric("*").matches(&v("anything")));
        let r = VersionReq::parse_fabric(">=1.21.2-");
        assert!(r.matches(&v("1.21.4")));
    }

    #[test]
    fn maven_ranges() {
        let r = VersionReq::parse_maven("[1.20.1,1.21)");
        assert!(r.matches(&v("1.20.4")) && !r.matches(&v("1.21")) && !r.matches(&v("1.20")));
        let r = VersionReq::parse_maven("[47,)");
        assert!(r.matches(&v("47.2.0")) && !r.matches(&v("46.0.14")));
        let r = VersionReq::parse_maven("[1.20.1]");
        assert!(r.matches(&v("1.20.1")) && !r.matches(&v("1.20.2")));
        assert!(VersionReq::parse_maven("1.0").is_any());
        let r = VersionReq::parse_maven("[1.0,2.0),[3.0,)");
        assert!(r.matches(&v("3.1")) && !r.matches(&v("2.5")));
        assert_eq!(
            VersionReq::parse_maven("[1.21.1,1.22)")
                .lowest_version()
                .unwrap()
                .raw,
            "1.21.1"
        );
    }
}
