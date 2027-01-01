use serde::Deserialize;
use crate::error::Result;
use crate::net::HttpClient;

pub const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Deserialize)]
pub struct VersionManifest {
    pub latest: Latest,
    pub versions: Vec<VersionRef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Latest {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionRef {
    pub id: String,
    #[serde(rename = "type")] pub kind: String,
    pub url: String,
    pub sha1: String,
    #[serde(rename = "releaseTime")] pub release_time: String,
}

impl VersionManifest {
    pub fn fetch(client: &HttpClient) -> Result<VersionManifest> {
        client.get_json(VERSION_MANIFEST_URL)
    }

    pub fn find(&self, id: &str) -> Option<&VersionRef> {
        self.versions.iter().find(|v| v.id == id)
    }

    /// Release versions only, newest first (the manifest is already newest first).
    pub fn releases(&self) -> Vec<&VersionRef> {
        self.versions.iter().filter(|v| v.kind == "release").collect()
    }
}
