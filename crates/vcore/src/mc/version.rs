use std::collections::HashSet;
use serde::Deserialize;
use super::args::{split_legacy, Argument};
use super::library::Library;
use crate::error::{Error, Result};

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    #[serde(default)] pub size: u64,
    #[serde(default, rename = "totalSize")] pub total_size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct JavaVersion {
    #[serde(default, rename = "majorVersion")] pub major_version: u32,
    #[serde(default)] pub component: String,
}

/// Version downloads carry no maven path: just hash, size and URL.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct FileRef {
    pub sha1: String,
    #[serde(default)] pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, Default, serde::Serialize)]
pub struct VersionDownloads {
    #[serde(default)] pub client: Option<FileRef>,
    #[serde(default)] pub server: Option<FileRef>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Logging {
    pub client: LoggingClient,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct LoggingClient {
    /// e.g. "-Dlog4j.configurationFile=${path}"
    pub argument: String,
    pub file: LoggingFile,
}

/// The logging config file has its own shape: an id, not a maven path.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct LoggingFile {
    pub id: String,
    pub sha1: String,
    #[serde(default)] pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, Default, serde::Serialize)]
pub struct Arguments {
    #[serde(default)] pub game: Vec<Argument>,
    #[serde(default)] pub jvm: Vec<Argument>,
}

/// One version JSON, vanilla or a loader profile. Unknown fields are ignored on
/// purpose: Mojang adds keys (e.g. `default-user-jvm`) and a strict parser would
/// break on a version that is otherwise perfectly launchable.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct VersionJson {
    pub id: String,
    #[serde(rename = "type", default)] pub kind: Option<String>,
    #[serde(rename = "mainClass", default)] pub main_class: Option<String>,
    #[serde(rename = "inheritsFrom", default)] pub inherits_from: Option<String>,
    #[serde(default)] pub libraries: Vec<Library>,
    #[serde(default)] pub arguments: Option<Arguments>,
    #[serde(rename = "minecraftArguments", default)] pub minecraft_arguments: Option<String>,
    #[serde(rename = "assetIndex", default)] pub asset_index: Option<AssetIndexRef>,
    #[serde(default)] pub assets: Option<String>,
    #[serde(rename = "javaVersion", default)] pub java_version: Option<JavaVersion>,
    #[serde(default)] pub downloads: Option<VersionDownloads>,
    #[serde(default)] pub logging: Option<Logging>,
    #[serde(rename = "releaseTime", default)] pub release_time: Option<String>,
    #[serde(rename = "minimumLauncherVersion", default)] pub minimum_launcher_version: Option<u32>,
}

/// Everything needed to plan a launch, after inheritance has been flattened.
#[derive(Debug, Clone)]
pub struct ResolvedVersion {
    pub id: String,
    pub kind: String,
    pub main_class: String,
    pub libraries: Vec<Library>,
    pub game_arguments: Vec<Argument>,
    pub jvm_arguments: Vec<Argument>,
    pub asset_index: Option<AssetIndexRef>,
    pub assets: String,
    pub java_major: u32,
    pub java_component: String,
    pub client: Option<FileRef>,
    pub logging: Option<LoggingClient>,
    pub release_time: Option<String>,
    /// True when the version carries `minecraftArguments` instead of `arguments`.
    pub legacy_arguments: bool,
}

/// Child overrides parent field by field; libraries are concatenated with the
/// child winning on the same group:artifact, which is what loader profiles expect.
pub fn merge(parent: VersionJson, child: VersionJson) -> VersionJson {
    let mut seen: HashSet<String> = HashSet::new();
    let mut libraries = Vec::with_capacity(parent.libraries.len() + child.libraries.len());
    for lib in child.libraries.into_iter().chain(parent.libraries) {
        let key = artifact_key(&lib.name);
        if seen.insert(key) { libraries.push(lib); }
    }
    let (mut game, mut jvm) = (Vec::new(), Vec::new());
    if let Some(a) = child.arguments.clone() {
        game.extend(a.game);
        jvm.extend(a.jvm);
    }
    if let Some(a) = parent.arguments.clone() {
        game.extend(a.game);
        jvm.extend(a.jvm);
    }
    VersionJson {
        id: child.id,
        kind: child.kind.or(parent.kind),
        main_class: child.main_class.or(parent.main_class),
        inherits_from: parent.inherits_from.clone(),
        libraries,
        arguments: Some(Arguments { game, jvm }),
        minecraft_arguments: child.minecraft_arguments.or(parent.minecraft_arguments),
        asset_index: child.asset_index.or(parent.asset_index),
        assets: child.assets.or(parent.assets),
        java_version: child.java_version.or(parent.java_version),
        downloads: child.downloads.or(parent.downloads),
        logging: child.logging.or(parent.logging),
        release_time: child.release_time.or(parent.release_time),
        minimum_launcher_version: child.minimum_launcher_version.or(parent.minimum_launcher_version),
    }
}

pub fn resolve(v: VersionJson) -> Result<ResolvedVersion> {
    let main_class = v.main_class.clone().ok_or_else(|| {
        Error::Invalid(format!("version {} has no mainClass after inheritance", v.id))
    })?;
    let legacy = v.arguments.is_none() && v.minecraft_arguments.is_some();
    let game_arguments = match (&v.arguments, &v.minecraft_arguments) {
        (Some(a), _) => a.game.clone(),
        (None, Some(m)) => split_legacy(m),
        _ => Vec::new(),
    };
    let jvm_arguments = v.arguments.as_ref().map(|a| a.jvm.clone()).unwrap_or_default();
    let java = v.java_version.clone().unwrap_or(JavaVersion { major_version: 8, component: String::new() });
    Ok(ResolvedVersion {
        kind: v.kind.clone().unwrap_or_else(|| "release".into()),
        assets: v.assets.clone().unwrap_or_else(|| "legacy".into()),
        java_major: java.major_version,
        java_component: java.component,
        client: v.downloads.as_ref().and_then(|d| d.client.clone()),
        logging: v.logging.as_ref().map(|l| l.client.clone()),
        release_time: v.release_time.clone(),
        legacy_arguments: legacy,
        id: v.id,
        main_class,
        libraries: v.libraries,
        game_arguments,
        jvm_arguments,
        asset_index: v.asset_index,
    })
}

/// Walks `inheritsFrom` using the supplied loader (disk cache or network) and flattens.
pub fn resolve_chain<F>(id: &str, mut load: F) -> Result<ResolvedVersion>
where
    F: FnMut(&str) -> Result<VersionJson>,
{
    let mut current = load(id)?;
    let mut depth = 0;
    while let Some(parent_id) = current.inherits_from.clone() {
        depth += 1;
        if depth > 8 {
            return Err(Error::Invalid(format!("inheritance chain for {id} is too deep")));
        }
        let parent = load(&parent_id)?;
        current = merge(parent, current);
    }
    resolve(current)
}

/// The full maven coordinate is the identity. Group:artifact alone is not enough:
/// LWJGL ships several entries that share it and differ only by classifier (the
/// natives), and collapsing them would silently drop every native library.
fn artifact_key(name: &str) -> String {
    name.split('@').next().unwrap_or(name).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        std::fs::read_to_string(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    fn load(id: &str) -> Result<VersionJson> {
        let path = format!("{}/tests/fixtures/version_{id}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path)
            .map_err(|e| Error::NotFound(format!("{path}: {e}")))?;
        Ok(serde_json::from_str(&text)?)
    }

    #[test]
    fn modern_version_resolves_with_real_fixture() {
        let v = resolve_chain("26.4.1", load).unwrap();
        assert_eq!(v.main_class, "net.minecraft.client.main.Main");
        assert_eq!(v.java_major, 25);
        assert_eq!(v.assets, "36");
        assert_eq!(v.libraries.len(), 115);
        assert!(v.client.is_some());
        assert!(v.asset_index.is_some());
        assert!(!v.legacy_arguments);
        assert!(!v.jvm_arguments.is_empty());
    }

    #[test]
    fn legacy_version_uses_minecraft_arguments() {
        let v = resolve_chain("1.8.9", load).unwrap();
        assert!(v.legacy_arguments);
        assert_eq!(v.java_major, 8);
        assert!(v.game_arguments.len() > 5);
        assert!(v.jvm_arguments.is_empty());
    }

    #[test]
    fn fabric_profile_inherits_vanilla_libraries_and_overrides_main_class() {
        let fabric: VersionJson =
            serde_json::from_str(&fixture("fabric_profile_26.4.1.json")).unwrap();
        assert_eq!(fabric.inherits_from.as_deref(), Some("26.4.1"));
        let resolved = resolve_chain("fabric", |id| {
            if id == "fabric" { Ok(fabric.clone()) } else { load(id) }
        })
        .unwrap();
        assert_eq!(resolved.main_class, "net.fabricmc.loader.impl.launch.knot.KnotClient");
        // vanilla 115 + fabric 7, no coordinate shared between them in this pair
        assert_eq!(resolved.libraries.len(), 122);
        // natives entries that share group:artifact must all survive the merge
        let lwjgl_natives = resolved
            .libraries
            .iter()
            .filter(|l| l.name.starts_with("org.lwjgl:") && l.name.contains("natives"))
            .count();
        assert!(lwjgl_natives >= 10, "natives were collapsed by dedupe: {lwjgl_natives}");
        assert_eq!(resolved.java_major, 25, "java requirement must come from the parent");
        assert_eq!(resolved.assets, "36", "assets must come from the parent");
        assert!(resolved.asset_index.is_some(), "asset index must come from the parent");
        // fabric's jvm args must survive the merge, and come first
        let first_jvm = format!("{:?}", resolved.jvm_arguments.first().unwrap());
        assert!(first_jvm.contains("UnlockDiagnosticVMOptions"), "got {first_jvm}");
    }

    #[test]
    fn identical_coordinate_is_kept_once_child_first() {
        let parent: VersionJson = serde_json::from_str(
            r#"{"id":"p","mainClass":"M","libraries":[
                {"name":"net.fabricmc:intermediary:1.0.0","downloads":{"artifact":{"path":"old.jar","sha1":"a","size":1,"url":"https://x/old.jar"}}}
            ]}"#).unwrap();
        let child: VersionJson = serde_json::from_str(
            r#"{"id":"c","inheritsFrom":"p","libraries":[
                {"name":"net.fabricmc:intermediary:1.0.0","downloads":{"artifact":{"path":"new.jar","sha1":"b","size":1,"url":"https://x/new.jar"}}}
            ]}"#).unwrap();
        let merged = merge(parent, child);
        assert_eq!(merged.libraries.len(), 1);
        assert_eq!(merged.libraries[0].downloads.as_ref().unwrap().artifact.as_ref().unwrap().path, "new.jar");
    }

    #[test]
    fn different_versions_of_one_library_both_survive_child_first() {
        let parent: VersionJson = serde_json::from_str(
            r#"{"id":"p","mainClass":"M","libraries":[
                {"name":"org.ow2.asm:asm:9.6","downloads":{"artifact":{"path":"asm-9.6.jar","sha1":"a","size":1,"url":"https://x/a.jar"}}}
            ]}"#).unwrap();
        let child: VersionJson = serde_json::from_str(
            r#"{"id":"c","inheritsFrom":"p","libraries":[
                {"name":"org.ow2.asm:asm:9.10.1","downloads":{"artifact":{"path":"asm-9.10.1.jar","sha1":"b","size":1,"url":"https://x/b.jar"}}}
            ]}"#).unwrap();
        let merged = merge(parent, child);
        assert_eq!(merged.libraries.len(), 2, "both versions stay on the classpath");
        let first = merged.libraries[0].downloads.as_ref().unwrap().artifact.as_ref().unwrap().path.clone();
        assert_eq!(first, "asm-9.10.1.jar", "child's version must come first so it wins");
    }

    #[test]
    fn missing_main_class_is_an_error() {
        let v: VersionJson = serde_json::from_str(r#"{"id":"x"}"#).unwrap();
        assert!(resolve(v).is_err());
    }

    #[test]
    fn inheritance_loop_is_bounded() {
        let a = r#"{"id":"a","inheritsFrom":"b","mainClass":"M"}"#;
        let b = r#"{"id":"b","inheritsFrom":"a","mainClass":"M"}"#;
        let r = resolve_chain("a", |id| Ok(serde_json::from_str(if id == "a" { a } else { b }).unwrap()));
        assert!(matches!(r, Err(Error::Invalid(_))), "a cycle must fail, got {r:?}");
    }
}
