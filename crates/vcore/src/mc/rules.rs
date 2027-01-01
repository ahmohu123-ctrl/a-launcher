use std::collections::HashMap;
use serde::Deserialize;

/// Mojang's rule system, as used by libraries and launch arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction { Allow, Disallow }

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Rule {
    pub action: RuleAction,
    #[serde(default)]
    pub os: Option<RuleOs>,
    #[serde(default)]
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct RuleOs {
    #[serde(default)] pub name: Option<String>,
    #[serde(default)] pub version: Option<String>,
    #[serde(default)] pub arch: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsName { Windows, Osx, Linux }

impl OsName {
    pub fn key(self) -> &'static str {
        match self { OsName::Windows => "windows", OsName::Osx => "osx", OsName::Linux => "linux" }
    }
    pub fn current() -> OsName {
        if cfg!(target_os = "windows") { OsName::Windows }
        else if cfg!(target_os = "macos") { OsName::Osx }
        else { OsName::Linux }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch { X86, X86_64, Arm64 }

impl Arch {
    pub fn current() -> Arch {
        if cfg!(target_arch = "x86") { Arch::X86 }
        else if cfg!(target_arch = "aarch64") { Arch::Arm64 }
        else { Arch::X86_64 }
    }
    pub fn mojang_key(self) -> &'static str {
        match self { Arch::X86 => "x86", Arch::X86_64 => "x86_64", Arch::Arm64 => "arm64" }
    }
}

#[derive(Debug, Clone)]
pub struct OsInfo { pub name: OsName, pub arch: Arch, pub version: String }

impl OsInfo {
    pub fn current() -> OsInfo {
        OsInfo { name: OsName::current(), arch: Arch::current(), version: detect_os_version() }
    }
}

/// Rules that gate on OS version only appear for Windows in real version JSONs
/// ("^10\\."). We read the real version there instead of guessing; elsewhere the
/// string stays empty, which fails closed for such rules.
fn detect_os_version() -> String {
    if cfg!(target_os = "windows") {
        let out = std::process::Command::new("cmd").args(["/c", "ver"]).output();
        if let Ok(out) = out {
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            if let Some(start) = text.find("Version ") {
                let rest = &text[start + 8..];
                let end = rest.find(']').unwrap_or(rest.len());
                return rest[..end].trim().to_string();
            }
        }
    }
    String::new()
}

#[derive(Debug, Clone, Default)]
pub struct Features {
    pub has_custom_resolution: bool,
    pub is_demo_user: bool,
    pub has_quick_plays_support: bool,
}

impl Features {
    pub fn none() -> Features { Features::default() }
    fn value(&self, key: &str) -> bool {
        match key {
            "has_custom_resolution" => self.has_custom_resolution,
            "is_demo_user" => self.is_demo_user,
            "has_quick_plays_support" => self.has_quick_plays_support,
            _ => false,
        }
    }
}

/// An empty rule list allows. Otherwise the last matching rule decides, and no
/// matching rule means disallowed. Real Mojang data always opens with an allow
/// (often an unconditional one) before any disallow, so the two readings only
/// differ on hand-written rules; we follow the official launcher's evaluation.
pub fn allows(rules: &[Rule], os: &OsInfo, features: &Features) -> bool {
    if rules.is_empty() { return true; }
    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule, os, features) {
            allowed = rule.action == RuleAction::Allow;
        }
    }
    allowed
}

fn rule_matches(rule: &Rule, os: &OsInfo, features: &Features) -> bool {
    if let Some(cond) = &rule.os {
        if let Some(name) = &cond.name {
            if name != os.name.key() { return false; }
        }
        if let Some(arch) = &cond.arch {
            let matches = match arch.as_str() {
                "x86" => os.arch == Arch::X86,
                "x86_64" | "amd64" => os.arch == Arch::X86_64,
                "arm64" | "aarch64" => os.arch == Arch::Arm64,
                other => other == os.arch.mojang_key(),
            };
            if !matches { return false; }
        }
        if let Some(pattern) = &cond.version {
            if !version_matches(pattern, &os.version) { return false; }
        }
    }
    if let Some(required) = &rule.features {
        for (key, want) in required {
            if features.value(key) != *want { return false; }
        }
    }
    true
}

/// Mojang writes OS version constraints as anchored regexes ("^10\\.").
/// We support the shapes that actually appear in version JSONs: prefix (^x),
/// suffix (x$), both, or exact. Anything more exotic is treated as exact, which
/// fails closed rather than silently matching the wrong OS.
fn version_matches(pattern: &str, version: &str) -> bool {
    let p = pattern.replace('\\', "");
    let anchored_start = p.starts_with('^');
    let anchored_end = p.ends_with('$');
    let core = p.trim_start_matches('^').trim_end_matches('$');
    match (anchored_start, anchored_end) {
        (true, true) => version == core,
        (true, false) => version.starts_with(core),
        (false, true) => version.ends_with(core),
        (false, false) => version == core,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linux() -> OsInfo { OsInfo { name: OsName::Linux, arch: Arch::X86_64, version: "6.8.0".into() } }
    fn windows() -> OsInfo { OsInfo { name: OsName::Windows, arch: Arch::X86_64, version: "10.0.19045".into() } }

    fn rule(json: &str) -> Rule { serde_json::from_str(json).unwrap() }

    #[test]
    fn empty_rules_allow() {
        assert!(allows(&[], &linux(), &Features::none()));
    }

    #[test]
    fn lone_disallow_rule_denies_everywhere() {
        // Documented official behaviour: with rules present and none matching, the
        // entry is not allowed. Real data always pairs a disallow with an allow.
        let r = [rule(r#"{"action":"disallow","os":{"name":"linux"}}"#)];
        assert!(!allows(&r, &linux(), &Features::none()));
        assert!(!allows(&r, &windows(), &Features::none()));
    }

    #[test]
    fn allow_all_then_disallow_osx_is_the_real_shape() {
        let r = [
            rule(r#"{"action":"allow"}"#),
            rule(r#"{"action":"disallow","os":{"name":"osx"}}"#),
        ];
        assert!(allows(&r, &linux(), &Features::none()));
        assert!(allows(&r, &windows(), &Features::none()));
        let mac = OsInfo { name: OsName::Osx, arch: Arch::Arm64, version: "14.0".into() };
        assert!(!allows(&r, &mac, &Features::none()));
    }

    #[test]
    fn allow_listed_os_only() {
        let r = [rule(r#"{"action":"allow","os":{"name":"osx"}}"#)];
        assert!(!allows(&r, &windows(), &Features::none()));
    }

    #[test]
    fn last_matching_rule_wins() {
        let r = [
            rule(r#"{"action":"allow"}"#),
            rule(r#"{"action":"disallow","os":{"name":"linux"}}"#),
        ];
        assert!(!allows(&r, &linux(), &Features::none()));
        assert!(allows(&r, &windows(), &Features::none()));
    }

    #[test]
    fn feature_gated_rule() {
        let r = [rule(r#"{"action":"allow","features":{"has_custom_resolution":true}}"#)];
        assert!(!allows(&r, &linux(), &Features::none()));
        let f = Features { has_custom_resolution: true, ..Default::default() };
        assert!(allows(&r, &linux(), &f));
    }

    #[test]
    fn windows_version_prefix_rule() {
        let r = [rule(r#"{"action":"allow","os":{"name":"windows","version":"^10\\."}}"#)];
        assert!(allows(&r, &windows(), &Features::none()));
        let old = OsInfo { name: OsName::Windows, arch: Arch::X86_64, version: "6.1.7601".into() };
        assert!(!allows(&r, &old, &Features::none()));
    }

    #[test]
    fn arch_rule_does_not_match_other_arch() {
        let r = [rule(r#"{"action":"allow","os":{"arch":"x86"}}"#)];
        assert!(!allows(&r, &linux(), &Features::none()));
    }
}
