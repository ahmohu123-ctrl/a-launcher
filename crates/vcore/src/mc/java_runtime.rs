//! Mojang's own Java runtimes.
//!
//! 26.4.1 declares `javaVersion.component = java-runtime-epsilon` and major 25, so a
//! launcher that assumes "Java 21" or the machine's installed JVM cannot start it.
//! This module provisions exactly the runtime Mojang ships for that component.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::Deserialize;
use crate::error::{Error, Result};
use crate::net::{DownloadItem, HttpClient};
use crate::paths::Paths;

pub const RUNTIME_CATALOG_URL: &str =
    "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Debug, Clone, Deserialize)]
pub struct RuntimeEntry {
    pub manifest: ManifestRef,
    pub version: RuntimeVersion,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManifestRef {
    pub sha1: String,
    #[serde(default)] pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuntimeVersion {
    pub name: String,
    #[serde(default)] pub released: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuntimeManifest {
    pub files: HashMap<String, RuntimeFile>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuntimeFile {
    #[serde(rename = "type")] pub kind: String,
    #[serde(default)] pub executable: bool,
    #[serde(default)] pub target: Option<String>,
    #[serde(default)] pub downloads: HashMap<String, RuntimeDownload>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuntimeDownload {
    pub sha1: String,
    #[serde(default)] pub size: u64,
    pub url: String,
}

/// The key this platform uses in the catalog. Mojang names them by OS plus arch.
pub fn os_key() -> &'static str {
    if cfg!(target_os = "windows") {
        if cfg!(target_arch = "x86") { "windows-x86" }
        else if cfg!(target_arch = "aarch64") { "windows-arm64" }
        else { "windows-x64" }
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") { "mac-os-arm64" } else { "mac-os" }
    } else if cfg!(target_arch = "x86") {
        "linux-i386"
    } else {
        "linux"
    }
}

pub fn catalog(client: &HttpClient) -> Result<HashMap<String, HashMap<String, Vec<RuntimeEntry>>>> {
    client.get_json(RUNTIME_CATALOG_URL)
}

/// The newest published runtime for a component on this platform.
pub fn resolve(
    client: &HttpClient,
    component: &str,
    os_key: &str,
) -> Result<(RuntimeVersion, ManifestRef)> {
    let catalog = catalog(client)?;
    let entry = catalog
        .get(os_key)
        .and_then(|components| components.get(component))
        .and_then(|entries| entries.first())
        .ok_or_else(|| {
            Error::NotFound(format!("Mojang publishes no {component} runtime for {os_key}"))
        })?;
    Ok((entry.version.clone(), entry.manifest.clone()))
}

pub fn manifest(client: &HttpClient, reference: &ManifestRef) -> Result<RuntimeManifest> {
    let bytes = client.get_bytes(&reference.url, 16 * 1024 * 1024)?;
    let actual = crate::net::hash::sha1_hex(&bytes);
    if !actual.eq_ignore_ascii_case(&reference.sha1) {
        return Err(Error::HashMismatch {
            path: reference.url.clone(),
            expected: reference.sha1.clone(),
            actual,
        });
    }
    Ok(serde_json::from_slice(&bytes)?)
}

/// One download item per real file. Directories and links are created locally.
pub fn download_items(manifest: &RuntimeManifest, root: &Path) -> Vec<DownloadItem> {
    let mut items = Vec::new();
    for (path, file) in &manifest.files {
        if file.kind != "file" { continue; }
        let Some(download) = file.downloads.get("raw").or_else(|| file.downloads.values().next()) else {
            continue;
        };
        items.push(DownloadItem {
            url: download.url.clone(),
            dest: root.join(path),
            sha1: Some(download.sha1.clone()),
            label: path.clone(),
        });
    }
    items.sort_by(|a, b| a.dest.cmp(&b.dest));
    items
}

/// Downloads and lays out a runtime, then returns the java binary it produced.
pub fn provision<F>(
    client: &HttpClient,
    paths: &Paths,
    component: &str,
    on_progress: F,
) -> Result<(crate::mc::java::JavaRuntime, RuntimeVersion)>
where
    F: Fn(&crate::net::Progress) + Sync,
{
    let (version, reference) = resolve(client, component, os_key())?;
    let root = paths.java_dir().join(format!("{component}-{}", version.name));
    let manifest = manifest(client, &reference)?;

    let items = download_items(&manifest, &root);
    crate::net::Downloader::new(8).run(items, &on_progress)?;

    // Directories, links and the executable bit.
    for (path, file) in &manifest.files {
        let dest = root.join(path);
        match file.kind.as_str() {
            "directory" => { std::fs::create_dir_all(&dest)?; }
            "link" => {
                if let Some(target) = &file.target {
                    if let Some(parent) = dest.parent() { std::fs::create_dir_all(parent)?; }
                    let _ = std::fs::remove_file(&dest);
                    #[cfg(unix)]
                    {
                        let _ = std::os::unix::fs::symlink(target, &dest);
                    }
                }
            }
            "file" => {
                #[cfg(unix)]
                if file.executable {
                    use std::os::unix::fs::PermissionsExt;
                    let mut perms = std::fs::metadata(&dest)?.permissions();
                    perms.set_mode(0o755);
                    std::fs::set_permissions(&dest, perms)?;
                }
            }
            _ => {}
        }
    }

    let runtime = crate::mc::java::probe_home(&root)?;
    Ok((runtime, version))
}

/// Finds an already provisioned runtime for a component without touching the network.
pub fn find_local(paths: &Paths, component: &str) -> Option<crate::mc::java::JavaRuntime> {
    let entries = std::fs::read_dir(paths.java_dir()).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(&format!("{component}-")) {
            if let Ok(runtime) = crate::mc::java::probe_home(&entry.path()) {
                return Some(runtime);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_key_is_one_of_the_catalog_keys() {
        let key = os_key();
        assert!(
            ["windows-x86", "windows-x64", "windows-arm64", "mac-os", "mac-os-arm64", "linux", "linux-i386"]
                .contains(&key),
            "unexpected os key {key}"
        );
    }

    #[test]
    fn parses_a_real_manifest_shape() {
        let json = r#"{"files":{
            "bin":{"type":"directory"},
            "bin/java":{"type":"file","executable":true,"downloads":{"raw":{"sha1":"aa","size":10,"url":"https://x/java"},"lzma":{"sha1":"bb","size":9,"url":"https://x/java.lzma"}}},
            "lib":{"type":"directory"},
            "lib/security":{"type":"link","target":"../conf/security"}
        }}"#;
        let manifest: RuntimeManifest = serde_json::from_str(json).unwrap();
        let items = download_items(&manifest, Path::new("/jre"));
        assert_eq!(items.len(), 1, "only real files are downloaded");
        assert_eq!(items[0].url, "https://x/java", "raw download is preferred");
        assert_eq!(items[0].dest, PathBuf::from("/jre/bin/java"));
    }
}
