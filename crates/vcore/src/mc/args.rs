use std::collections::HashMap;
use serde::Deserialize;
use super::rules::{allows, Features, OsInfo, Rule};

/// One entry of `arguments.game` / `arguments.jvm`: a plain string, or a rule-gated value.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(untagged)]
pub enum Argument {
    Plain(String),
    Conditional { rules: Vec<Rule>, value: ArgValue },
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(untagged)]
pub enum ArgValue { One(String), Many(Vec<String>) }

/// Replaces `${key}` with its value. Unknown keys are left untouched so a
/// template bug shows up in the launch log instead of silently becoming empty.
pub fn expand(template: &str, vars: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let key = &after[..end];
                match vars.get(key) {
                    Some(value) => out.push_str(value),
                    None => { out.push_str("${"); out.push_str(key); out.push('}'); }
                }
                rest = &after[end + 1..];
            }
            None => { out.push_str(&rest[start..]); rest = ""; }
        }
    }
    out.push_str(rest);
    out
}

pub fn collect(args: &[Argument], os: &OsInfo, features: &Features, vars: &HashMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for arg in args {
        match arg {
            Argument::Plain(s) => out.push(expand(s, vars)),
            Argument::Conditional { rules, value } => {
                if allows(rules, os, features) {
                    match value {
                        ArgValue::One(s) => out.push(expand(s, vars)),
                        ArgValue::Many(list) => out.extend(list.iter().map(|s| expand(s, vars))),
                    }
                }
            }
        }
    }
    out
}

/// Pre-1.13 versions carry a single `minecraftArguments` string instead of a list.
pub fn split_legacy(minecraft_arguments: &str) -> Vec<Argument> {
    minecraft_arguments
        .split_whitespace()
        .map(|s| Argument::Plain(s.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::rules::OsName;

    fn vars() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("auth_player_name".to_string(), "Ahmed".to_string());
        m.insert("game_directory".to_string(), "C:\\games\\.minecraft".to_string());
        m
    }

    #[test]
    fn expands_placeholders() {
        assert_eq!(expand("--username ${auth_player_name}", &vars()), "--username Ahmed");
        assert_eq!(expand("--gameDir ${game_directory}", &vars()), "--gameDir C:\\games\\.minecraft");
    }

    #[test]
    fn leaves_unknown_placeholders_visible() {
        assert_eq!(expand("--x ${nope}", &vars()), "--x ${nope}");
    }

    #[test]
    fn unbalanced_brace_does_not_panic() {
        assert_eq!(expand("--x ${unclosed", &vars()), "--x ${unclosed");
    }

    #[test]
    fn rule_gated_argument_is_dropped_on_other_os() {
        let json = r#"[
            "--username", "${auth_player_name}",
            {"rules":[{"action":"allow","os":{"name":"osx"}}],"value":["-XstartOnFirstThread"]},
            {"rules":[{"action":"allow","features":{"has_custom_resolution":true}}],"value":["--width","1280"]}
        ]"#;
        let args: Vec<Argument> = serde_json::from_str(json).unwrap();
        let os = OsInfo { name: OsName::Linux, arch: crate::mc::rules::Arch::X86_64, version: "6".into() };
        let got = collect(&args, &os, &Features::none(), &vars());
        assert_eq!(got, vec!["--username", "Ahmed"]);

        let feats = Features { has_custom_resolution: true, ..Default::default() };
        let got = collect(&args, &os, &feats, &vars());
        assert_eq!(got, vec!["--username", "Ahmed", "--width", "1280"]);
    }

    #[test]
    fn legacy_arguments_split() {
        let a = split_legacy("${auth_player_name} --gameDir ${game_directory}");
        assert_eq!(a.len(), 3);
    }
}
