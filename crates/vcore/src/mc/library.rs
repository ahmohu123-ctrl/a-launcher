use std::collections::HashMap;
use serde::Deserialize;
use super::rules::{allows, Arch, Features, OsInfo, Rule};

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Library {
    pub name: String,
    #[serde(default)] pub downloads: Option<Downloads>,
    /// Map of OS key ("windows"/"osx"/"linux") to classifier key, e.g. "natives-windows-${arch}".
    #[serde(default)] pub natives: Option<HashMap<String, String>>,
    #[serde(default)] pub rules: Vec<Rule>,
    #[serde(default)] pub extract: Option<Extract>,
    /// Legacy (pre-1.6 style) base URL; modern entries carry downloads.artifact.url.
    #[serde(default)] pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Downloads {
    #[serde(default)] pub artifact: Option<Artifact>,
    #[serde(default)] pub classifiers: HashMap<String, Artifact>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Artifact {
    pub path: String,
    pub sha1: String,
    #[serde(default)] pub size: u64,
    #[serde(default)] pub url: String,
}

#[derive(Debug, Clone, Deserialize, Default, serde::Serialize)]
pub struct Extract {
    #[serde(default)] pub exclude: Vec<String>,
}

/// What one library contributes to a launch on this machine.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LibraryPlan {
    /// Classpath entry (relative path under libraries/), when the library is on the classpath.
    pub classpath_path: Option<String>,
    /// Native jar to unpack (relative path under libraries/), when it is a native.
    pub native_path: Option<String>,
    /// Directories inside the native jar that must not be extracted.
    pub extract_exclude: Vec<String>,
}

pub fn plan(lib: &Library, os: &OsInfo, features: &Features) -> LibraryPlan {
    if !allows(&lib.rules, os, features) { return LibraryPlan::default(); }

    let mut out = LibraryPlan::default();

    if let Some(downloads) = &lib.downloads {
        if let Some(artifact) = &downloads.artifact {
            out.classpath_path = Some(artifact.path.clone());
        }
        if let Some(natives) = &lib.natives {
            if let Some(classifier_key) = natives.get(os.name.key()) {
                let key = classifier_key.replace("${arch}", arch_bits(os.arch));
                if let Some(native) = downloads.classifiers.get(&key) {
                    out.native_path = Some(native.path.clone());
                }
            }
        }
    }

    if out.classpath_path.is_none() && out.native_path.is_none() && lib.downloads.is_none() {
        // Legacy layout: name + url, no downloads block.
        out.classpath_path = Some(maven_path(&lib.name));
    }

    if let Some(extract) = &lib.extract { out.extract_exclude = extract.exclude.clone(); }
    out
}

/// Maven coordinate ("group:artifact:version[:classifier][@ext]") to a path under libraries/.
pub fn maven_path(name: &str) -> String {
    let (coords, ext) = match name.split_once('@') {
        Some((c, e)) => (c, e),
        None => (name, "jar"),
    };
    let parts: Vec<&str> = coords.split(':').collect();
    let (group, artifact, version) = match parts.as_slice() {
        [g, a, v, ..] => (*g, *a, *v),
        _ => return format!("{coords}.{ext}"),
    };
    let classifier = if parts.len() >= 4 { format!("-{}", parts[3]) } else { String::new() };
    let group_path = group.replace('.', "/");
    format!("{group_path}/{artifact}/{version}/{artifact}-{version}{classifier}.{ext}")
}

fn arch_bits(arch: Arch) -> &'static str {
    match arch { Arch::X86 => "32", _ => "64" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::rules::OsName;

    fn win() -> OsInfo { OsInfo { name: OsName::Windows, arch: Arch::X86_64, version: "10.0".into() } }

    #[test]
    fn maven_path_plain() {
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3"),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"
        );
    }

    #[test]
    fn maven_path_with_classifier_and_ext() {
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3:natives-windows"),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"
        );
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3@zip"),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.zip"
        );
    }

    #[test]
    fn native_classifier_uses_arch_substitution() {
        let lib: Library = serde_json::from_str(r#"{
            "name": "org.lwjgl:lwjgl:3.3.3",
            "downloads": {
                "artifact": {"path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar", "sha1": "aa", "size": 1, "url": "https://example/a.jar"},
                "classifiers": {
                    "natives-windows-64": {"path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar", "sha1": "bb", "size": 2, "url": "https://example/n.jar"}
                }
            },
            "natives": {"windows": "natives-windows-${arch}"}
        }"#).unwrap();
        let p = plan(&lib, &win(), &Features::none());
        assert_eq!(p.classpath_path.as_deref(), Some("org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"));
        assert_eq!(p.native_path.as_deref(), Some("org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"));
    }

    #[test]
    fn disallowed_library_contributes_nothing() {
        let lib: Library = serde_json::from_str(r#"{
            "name": "ca.weblite:java-objc-bridge:1.1",
            "rules": [{"action": "allow", "os": {"name": "osx"}}],
            "downloads": {"artifact": {"path": "p.jar", "sha1": "aa", "size": 1, "url": "https://example/p.jar"}}
        }"#).unwrap();
        assert_eq!(plan(&lib, &win(), &Features::none()), LibraryPlan::default());
    }
}
