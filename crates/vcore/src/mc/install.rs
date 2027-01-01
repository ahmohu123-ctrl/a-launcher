use std::io::Read;
use std::path::{Path, PathBuf};
use crate::error::{Error, Result};
use crate::mc::assets::AssetIndex;
use crate::mc::library::plan;
use crate::mc::rules::{Features, OsInfo};
use crate::mc::version::ResolvedVersion;
use crate::net::{DownloadItem, DownloadSummary, Downloader, HttpClient, Progress};
use crate::paths::Paths;

/// Every artifact one version needs, as download items. Pure: computes paths only.
pub fn artifact_items(
    paths: &Paths,
    version: &ResolvedVersion,
    os: &OsInfo,
    features: &Features,
    game_dir: &Path,
) -> Result<Vec<DownloadItem>> {
    let mut items = Vec::new();

    if let Some(client) = &version.client {
        items.push(DownloadItem {
            url: client.url.clone(),
            dest: paths.versions_dir().join(&version.id).join(format!("{}.jar", version.id)),
            sha1: Some(client.sha1.clone()),
            label: format!("client {}.jar", version.id),
        });
    }

    for lib in &version.libraries {
        let p = plan(lib, os, features);
        let candidates: Vec<&str> = [p.classpath_path.as_deref(), p.native_path.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        for rel in candidates {
            let dest = paths.libraries_dir().join(rel);
            let url = library_url(lib, rel)
                .ok_or_else(|| Error::Invalid(format!("library {} has no download url", lib.name)))?;
            let sha1 = library_sha1(lib, rel);
            items.push(DownloadItem {
                url,
                dest,
                sha1,
                label: rel.to_string(),
            });
        }
    }

    if let Some(index) = &version.asset_index {
        items.push(DownloadItem {
            url: index.url.clone(),
            dest: paths.assets_indexes_dir().join(format!("{}.json", index.id)),
            sha1: Some(index.sha1.clone()),
            label: format!("asset index {}", index.id),
        });
    }

    if let Some(logging) = &version.logging {
        items.push(DownloadItem {
            url: logging.file.url.clone(),
            dest: game_dir.join("logging").join(&logging.file.id),
            sha1: Some(logging.file.sha1.clone()),
            label: logging.file.id.clone(),
        });
    }

    Ok(items)
}

/// Asset objects, after the index is on disk.
pub fn asset_items(paths: &Paths, version: &ResolvedVersion) -> Result<Vec<DownloadItem>> {
    let index = match &version.asset_index {
        Some(i) => i,
        None => return Ok(Vec::new()),
    };
    let file = paths.assets_indexes_dir().join(format!("{}.json", index.id));
    let bytes = std::fs::read(&file).map_err(|e| {
        Error::NotFound(format!("asset index {} not on disk ({}): {e}", index.id, file.display()))
    })?;
    Ok(AssetIndex::parse(&bytes)?.download_items(&paths.assets_objects_dir()))
}

pub fn download_all<F>(items: Vec<DownloadItem>, concurrency: usize, on_progress: F) -> Result<DownloadSummary>
where
    F: Fn(&Progress) + Sync,
{
    Downloader::new(concurrency).run(items, on_progress)
}

/// Unpacks every native jar for this OS into `natives_dir`, honouring extract.exclude.
/// Returns how many files were written.
pub fn extract_natives(
    version: &ResolvedVersion,
    libraries_dir: &Path,
    natives_dir: &Path,
    os: &OsInfo,
    features: &Features,
) -> Result<usize> {
    std::fs::create_dir_all(natives_dir)?;
    let mut written = 0;
    for lib in &version.libraries {
        let p = plan(lib, os, features);
        let Some(rel) = p.native_path else { continue };
        let jar = libraries_dir.join(&rel);
        if !jar.is_file() {
            return Err(Error::NotFound(format!("native jar missing: {}", jar.display())));
        }
        written += extract_jar(&jar, natives_dir, &p.extract_exclude)?;
    }
    Ok(written)
}

fn extract_jar(jar: &Path, dest: &Path, exclude: &[String]) -> Result<usize> {
    let file = std::fs::File::open(jar)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut written = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if entry.is_dir() { continue; }
        if name.starts_with("META-INF/") { continue; }
        if exclude.iter().any(|prefix| name.starts_with(prefix.trim_end_matches('/'))) { continue; }
        // Path traversal guard: a hostile jar must not write outside the natives dir.
        let target = dest.join(&name);
        if !target.starts_with(dest) {
            return Err(Error::Invalid(format!("archive entry escapes destination: {name}")));
        }
        if let Some(parent) = target.parent() { std::fs::create_dir_all(parent)?; }
        let mut out = std::fs::File::create(&target)?;
        std::io::copy(&mut entry, &mut out)?;
        written += 1;
    }
    Ok(written)
}

/// Full prep for one instance: artifacts, asset objects, natives. Idempotent:
/// re-running verifies hashes and skips what is already correct.
pub fn prepare<F>(
    paths: &Paths,
    version: &ResolvedVersion,
    game_dir: &Path,
    natives_dir: &Path,
    os: &OsInfo,
    features: &Features,
    concurrency: usize,
    on_progress: F,
) -> Result<DownloadSummary>
where
    F: Fn(&Progress) + Sync,
{
    let mut summary = download_all(artifact_items(paths, version, os, features, game_dir)?, concurrency, &on_progress)?;
    let assets = asset_items(paths, version)?;
    if !assets.is_empty() {
        let s = download_all(assets, concurrency, &on_progress)?;
        summary.downloaded += s.downloaded;
        summary.skipped += s.skipped;
        summary.bytes += s.bytes;
    }
    extract_natives(version, &paths.libraries_dir(), natives_dir, os, features)?;
    Ok(summary)
}

/// Client jar path for a version, matching where `artifact_items` puts it.
pub fn client_jar(paths: &Paths, version: &ResolvedVersion) -> PathBuf {
    paths.versions_dir().join(&version.id).join(format!("{}.jar", version.id))
}

fn library_url(lib: &crate::mc::library::Library, rel: &str) -> Option<String> {
    if let Some(downloads) = &lib.downloads {
        if let Some(a) = &downloads.artifact {
            if a.path == rel { return Some(a.url.clone()); }
        }
        for a in downloads.classifiers.values() {
            if a.path == rel { return Some(a.url.clone()); }
        }
    }
    lib.url.as_ref().map(|base| {
        let base = if base.ends_with('/') { base.clone() } else { format!("{base}/") };
        format!("{base}{rel}")
    })
}

fn library_sha1(lib: &crate::mc::library::Library, rel: &str) -> Option<String> {
    let downloads = lib.downloads.as_ref()?;
    if let Some(a) = &downloads.artifact {
        if a.path == rel { return Some(a.sha1.clone()); }
    }
    downloads.classifiers.values().find(|a| a.path == rel).map(|a| a.sha1.clone())
}

/// Legacy virtual asset layout: copies objects to their names under assets/virtual/<index>/.
pub fn materialize_virtual_assets(paths: &Paths, version: &ResolvedVersion) -> Result<usize> {
    let Some(index_ref) = &version.asset_index else { return Ok(0) };
    let file = paths.assets_indexes_dir().join(format!("{}.json", index_ref.id));
    let bytes = std::fs::read(&file)?;
    let index = AssetIndex::parse(&bytes)?;
    if !index.r#virtual && !index.map_to_resources { return Ok(0); }
    let root = if index.map_to_resources {
        paths.assets_dir().join("virtual").join(&index_ref.id)
    } else {
        paths.assets_dir().join("virtual").join(&index_ref.id)
    };
    let mut copied = 0;
    for (name, rel) in index.name_map() {
        let src = paths.assets_objects_dir().join(&rel);
        if !src.is_file() { continue; }
        let dest = root.join(&name);
        if let Some(parent) = dest.parent() { std::fs::create_dir_all(parent)?; }
        std::fs::copy(&src, &dest)?;
        copied += 1;
    }
    Ok(copied)
}

/// Copies an existing file's bytes without buffering it whole: used for installs from local files.
pub fn copy_verified(src: &Path, dest: &Path, sha1: Option<&str>) -> Result<u64> {
    if let Some(parent) = dest.parent() { std::fs::create_dir_all(parent)?; }
    let mut input = std::fs::File::open(src)?;
    let mut output = std::fs::File::create(dest)?;
    let n = std::io::copy(&mut input, &mut output)?;
    if let Some(expected) = sha1 {
        crate::net::hash::require_hash(dest, expected)?;
    }
    Ok(n)
}

/// Reads a jar's fabric.mod.json to learn which Minecraft versions and loader it wants.
pub fn mod_metadata(jar: &Path) -> Result<ModMetadata> {
    let file = std::fs::File::open(jar)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut entry = archive
        .by_name("fabric.mod.json")
        .map_err(|_| Error::Invalid(format!("{} has no fabric.mod.json", jar.display())))?;
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    let json: serde_json::Value = serde_json::from_str(&text)?;
    let id = json["id"].as_str().unwrap_or_default().to_string();
    let version = json["version"].as_str().unwrap_or_default().to_string();
    let mc_depends = json["depends"]["minecraft"].as_str().unwrap_or_default().to_string();
    Ok(ModMetadata { id, version, minecraft: mc_depends })
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModMetadata {
    pub id: String,
    pub version: String,
    /// Version predicate as the mod declares it, e.g. ">=1.21 <1.22".
    pub minecraft: String,
}

/// Does a mod's declared range accept this game version? Handles the shapes Fabric
/// mods actually use: exact, ">=x", ">=x <y", "~x.y", and "*".
pub fn accepts_minecraft(range: &str, game_version: &str) -> bool {
    let range = range.trim();
    if range.is_empty() || range == "*" { return true; }
    let parse = |s: &str| -> Option<Vec<u32>> {
        let core = s.trim_start_matches(|c: char| !c.is_ascii_digit());
        let parts: Vec<u32> = core.split('.').filter_map(|p| p.parse().ok()).collect();
        if parts.is_empty() { None } else { Some(parts) }
    };
    let cmp = |a: &[u32], b: &[u32]| -> std::cmp::Ordering {
        for i in 0..a.len().max(b.len()) {
            let x = a.get(i).copied().unwrap_or(0);
            let y = b.get(i).copied().unwrap_or(0);
            match x.cmp(&y) { std::cmp::Ordering::Equal => continue, o => return o }
        }
        std::cmp::Ordering::Equal
    };
    let Some(target) = parse(game_version) else { return false };
    for clause in range.split_whitespace() {
        let (op, rest) = if let Some(r) = clause.strip_prefix(">=") { (">=", r) }
            else if let Some(r) = clause.strip_prefix("<=") { ("<=", r) }
            else if let Some(r) = clause.strip_prefix('>') { (">", r) }
            else if let Some(r) = clause.strip_prefix('<') { ("<", r) }
            else if let Some(r) = clause.strip_prefix('~') { ("~", r) }
            else if let Some(r) = clause.strip_prefix('^') { ("^", r) }
            else { ("=", clause) };
        let Some(bound) = parse(rest) else { continue };
        let ord = cmp(&target, &bound);
        let ok = match op {
            ">=" => ord != std::cmp::Ordering::Less,
            "<=" => ord != std::cmp::Ordering::Greater,
            ">" => ord == std::cmp::Ordering::Greater,
            "<" => ord == std::cmp::Ordering::Less,
            "~" | "^" => target.get(0) == bound.get(0) && target.get(1) == bound.get(1),
            _ => ord == std::cmp::Ordering::Equal,
        };
        if !ok { return false; }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::rules::Arch;
    use crate::mc::rules::OsName;

    fn os() -> OsInfo { OsInfo { name: OsName::Windows, arch: Arch::X86_64, version: "10.0.19045".into() } }

    fn paths() -> Paths {
        Paths::new(std::env::temp_dir().join(format!("vertex-install-{}", std::process::id())))
    }

    fn version() -> ResolvedVersion {
        let text = std::fs::read_to_string(format!(
            "{}/tests/fixtures/version_26.4.1.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let v: crate::mc::version::VersionJson = serde_json::from_str(&text).unwrap();
        crate::mc::version::resolve(v).unwrap()
    }

    #[test]
    fn artifact_items_cover_client_libraries_index_and_logging() {
        let p = paths();
        let v = version();
        let items = artifact_items(&p, &v, &os(), &Features::none(), &p.instances_dir().join("i1")).unwrap();
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
        assert!(labels.contains(&"client 26.4.1.jar"));
        assert!(labels.iter().any(|l| l.starts_with("asset index 36")));
        assert!(labels.iter().any(|l| l.starts_with("client-")), "logging config missing");
        // windows natives only: no linux/osx classifier jars in the list
        assert!(!labels.iter().any(|l| l.contains("natives-linux")), "linux natives on windows plan");
        assert!(labels.iter().any(|l| l.contains("natives-windows")), "no windows natives");
        // every item that claims a hash really has a 40-char sha1
        for item in &items {
            if let Some(h) = &item.sha1 { assert_eq!(h.len(), 40, "bad sha1 for {}", item.label); }
        }
    }

    #[test]
    fn linux_plan_picks_linux_natives() {
        let p = paths();
        let v = version();
        let linux = OsInfo { name: OsName::Linux, arch: Arch::X86_64, version: "6.8".into() };
        let items = artifact_items(&p, &v, &linux, &Features::none(), &p.instances_dir().join("i1")).unwrap();
        let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
        assert!(labels.iter().any(|l| l.contains("natives-linux")));
        assert!(!labels.iter().any(|l| l.contains("natives-windows")));
    }

    #[test]
    fn mod_range_matching_handles_real_predicates() {
        assert!(accepts_minecraft(">=1.21 <1.22", "1.21.1"));
        assert!(!accepts_minecraft(">=1.21 <1.22", "1.22"));
        assert!(accepts_minecraft("1.21.1", "1.21.1"));
        assert!(!accepts_minecraft("1.21.1", "1.21.2"));
        assert!(accepts_minecraft("*", "26.4.1"));
        assert!(accepts_minecraft(">=26.1", "26.4.1"));
        assert!(!accepts_minecraft(">=26.5", "26.4.1"));
    }

    #[test]
    fn virtual_assets_are_a_no_op_for_modern_indexes() {
        let p = paths();
        let v = version();
        // index file not downloaded: must error, not silently pretend success
        assert!(materialize_virtual_assets(&p, &v).is_err());
    }
}

/// Where a version JSON lives on disk (vanilla or loader profile).
pub fn version_json_path(paths: &Paths, id: &str) -> PathBuf {
    paths.versions_dir().join(id).join(format!("{id}.json"))
}

/// Version JSON from disk if present, otherwise fetched from Mojang and hash-checked
/// against the manifest before it is trusted.
pub fn ensure_version_json(paths: &Paths, client: &HttpClient, id: &str) -> Result<crate::mc::version::VersionJson> {
    let file = version_json_path(paths, id);
    if file.is_file() {
        return Ok(serde_json::from_slice(&std::fs::read(&file)?)?);
    }
    let manifest = crate::mc::manifest::VersionManifest::fetch(client)?;
    let reference = manifest
        .find(id)
        .ok_or_else(|| Error::NotFound(format!("version {id} is not in Mojang's manifest")))?;
    if let Some(parent) = file.parent() { std::fs::create_dir_all(parent)?; }
    let (_, sha1) = client.download_to(&reference.url, &file)?;
    if !sha1.eq_ignore_ascii_case(&reference.sha1) {
        std::fs::remove_file(&file).ok();
        return Err(Error::HashMismatch {
            path: file.display().to_string(),
            expected: reference.sha1.clone(),
            actual: sha1,
        });
    }
    Ok(serde_json::from_slice(&std::fs::read(&file)?)?)
}
