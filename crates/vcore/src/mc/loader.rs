use serde::Deserialize;
use std::path::{Path, PathBuf};
use crate::error::Result;
use crate::mc::version::VersionJson;
use crate::net::HttpClient;

pub const FABRIC_META: &str = "https://meta.fabricmc.net";

#[derive(Debug, Clone, Deserialize)]
pub struct FabricLoaderEntry {
    pub loader: FabricLoader,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct FabricLoader {
    pub version: String,
    #[serde(default)] pub stable: bool,
    #[serde(default)] pub maven: String,
}

/// Every Fabric loader build that supports this game version, newest first.
pub fn fabric_loaders(client: &HttpClient, game_version: &str) -> Result<Vec<FabricLoader>> {
    let url = format!("{FABRIC_META}/v2/versions/loader/{game_version}");
    let entries: Vec<FabricLoaderEntry> = client.get_json(&url)?;
    Ok(entries.into_iter().map(|e| e.loader).collect())
}

pub fn latest_stable_fabric(client: &HttpClient, game_version: &str) -> Result<FabricLoader> {
    fabric_loaders(client, game_version)?
        .into_iter()
        .find(|l| l.stable)
        .ok_or_else(|| crate::error::Error::NotFound(format!("no stable Fabric loader for {game_version}")))
}

/// The loader's own version JSON, which inherits from the vanilla version.
pub fn fabric_profile(client: &HttpClient, game_version: &str, loader_version: &str) -> Result<VersionJson> {
    let url = format!("{FABRIC_META}/v2/versions/loader/{game_version}/{loader_version}/profile/json");
    client.get_json(&url)
}

/// Writes a loader profile where the launcher reads version JSONs from.
pub fn save_profile(paths: &crate::paths::Paths, profile: &VersionJson) -> Result<PathBuf> {
    let dir = paths.versions_dir().join(&profile.id);
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{}.json", profile.id));
    let text = serde_json::to_vec_pretty(profile)?;
    std::fs::write(&file, text)?;
    Ok(file)
}

pub fn read_profile_file(file: &Path) -> Result<VersionJson> {
    Ok(serde_json::from_slice(&std::fs::read(file)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_real_fabric_loader_list_shape() {
        let json = std::fs::read_to_string(format!(
            "{}/tests/fixtures/fabric_loaders_26.4.1.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let entries: Vec<FabricLoaderEntry> = serde_json::from_str(&json).unwrap();
        assert!(entries.len() > 100, "got {}", entries.len());
        assert_eq!(entries[0].loader.version, "0.20.1");
        assert!(entries.iter().any(|e| e.loader.stable));
    }

    #[test]
    fn real_profile_parses_into_a_version_json() {
        let json = std::fs::read_to_string(format!(
            "{}/tests/fixtures/fabric_profile_26.4.1.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let profile: VersionJson = serde_json::from_str(&json).unwrap();
        assert_eq!(profile.inherits_from.as_deref(), Some("26.4.1"));
        assert_eq!(profile.libraries.len(), 7);
    }
}
