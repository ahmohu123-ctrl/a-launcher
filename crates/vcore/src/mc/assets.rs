use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::Deserialize;
use crate::error::Result;
use crate::net::DownloadItem;

pub const RESOURCE_BASE: &str = "https://resources.download.minecraft.net";

#[derive(Debug, Clone, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AssetIndex {
    #[serde(default)] pub objects: HashMap<String, AssetObject>,
    /// Pre-1.7 indexes: objects are materialised under assets/virtual/<index>/ by name.
    #[serde(default)] pub r#virtual: bool,
    /// Very old indexes: objects are copied into <game>/resources by name.
    #[serde(default)] pub map_to_resources: bool,
}

impl AssetObject {
    /// "ab/cdef..." - the layout the CDN uses and the disk uses.
    pub fn relative_path(&self) -> String {
        let (head, _) = self.hash.split_at(2.min(self.hash.len()));
        format!("{head}/{}", self.hash)
    }
}

impl AssetIndex {
    pub fn parse(bytes: &[u8]) -> Result<AssetIndex> {
        Ok(serde_json::from_slice(bytes)?)
    }

    pub fn total_bytes(&self) -> u64 { self.objects.values().map(|o| o.size).sum() }

    pub fn object_path(&self, objects_dir: &Path, hash: &str) -> PathBuf {
        let (head, _) = hash.split_at(2.min(hash.len()));
        objects_dir.join(head).join(hash)
    }

    /// One download item per object. Duplicate hashes are collapsed: the same bytes
    /// can appear under several names.
    pub fn download_items(&self, objects_dir: &Path) -> Vec<DownloadItem> {
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::new();
        for object in self.objects.values() {
            if !seen.insert(object.hash.clone()) { continue; }
            let rel = object.relative_path();
            items.push(DownloadItem {
                url: format!("{RESOURCE_BASE}/{rel}"),
                dest: self.object_path(objects_dir, &object.hash),
                sha1: Some(object.hash.clone()),
                label: rel,
            });
        }
        items
    }

    /// Name -> object hash, for legacy virtual/resource layouts.
    pub fn name_map(&self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = self
            .objects
            .iter()
            .map(|(name, o)| (name.clone(), o.relative_path()))
            .collect();
        v.sort();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "objects": {
        "minecraft/sounds/ambient/cave/cave1.ogg": {"hash": "abcdef0123456789abcdef0123456789abcdef01", "size": 100},
        "minecraft/lang/en_us.json": {"hash": "abcdef0123456789abcdef0123456789abcdef01", "size": 100},
        "minecraft/textures/gui/widgets.png": {"hash": "1122334455667788990011223344556677889900", "size": 50}
      }
    }"#;

    #[test]
    fn relative_path_is_two_char_prefix() {
        let o = AssetObject { hash: "abcdef0123456789abcdef0123456789abcdef01".into(), size: 1 };
        assert_eq!(o.relative_path(), "ab/abcdef0123456789abcdef0123456789abcdef01");
    }

    #[test]
    fn duplicate_hashes_are_downloaded_once() {
        let idx = AssetIndex::parse(SAMPLE.as_bytes()).unwrap();
        let items = idx.download_items(Path::new("/assets/objects"));
        assert_eq!(items.len(), 2, "three names, two distinct hashes");
        assert_eq!(idx.total_bytes(), 250);
    }

    #[test]
    fn object_path_matches_cdn_layout() {
        let idx = AssetIndex::parse(SAMPLE.as_bytes()).unwrap();
        let p = idx.object_path(Path::new("/a/objects"), "1122334455667788990011223344556677889900");
        assert_eq!(p, PathBuf::from("/a/objects/11/1122334455667788990011223344556677889900"));
    }

    #[test]
    fn download_url_points_at_the_resource_cdn() {
        let idx = AssetIndex::parse(SAMPLE.as_bytes()).unwrap();
        let items = idx.download_items(Path::new("/tmp"));
        assert!(items.iter().all(|i| i.url.starts_with("https://resources.download.minecraft.net/")));
    }
}
