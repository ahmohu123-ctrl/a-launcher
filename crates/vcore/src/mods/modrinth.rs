//! Modrinth v2 API: search, versions, install.
//!
//! Rules this module enforces, because a launcher that ships an incompatible jar is
//! worse than one that ships nothing:
//! - a version is only offered if it lists this exact game version and loader;
//! - a download is only accepted if its sha1 matches what the API published;
//! - Fabric API is never pulled automatically (its 0.170.1+26.4.1 build is broken),
//!   so required dependencies are reported, not silently installed.

use serde::{Deserialize, Serialize};
use crate::error::{Error, Result};
use crate::net::{Downloader, HttpClient};
use crate::paths::Paths;

pub const API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort { Relevance, Downloads, Follows, Newest, Updated }

impl Sort {
    pub fn as_index(self) -> &'static str {
        match self {
            Sort::Relevance => "relevance",
            Sort::Downloads => "downloads",
            Sort::Follows => "follows",
            Sort::Newest => "newest",
            Sort::Updated => "updated",
        }
    }
    pub fn parse(s: &str) -> Sort {
        match s {
            "downloads" => Sort::Downloads,
            "follows" => Sort::Follows,
            "newest" => Sort::Newest,
            "updated" => Sort::Updated,
            _ => Sort::Relevance,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchQuery {
    pub text: String,
    pub game_version: String,
    pub loader: String,
    pub category: Option<String>,
    pub sort: Sort,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    #[serde(default)] pub icon_url: Option<String>,
    #[serde(default)] pub downloads: u64,
    #[serde(default)] pub follows: u64,
    #[serde(default)] pub categories: Vec<String>,
    #[serde(default)] pub versions: Vec<String>,
    #[serde(default)] pub latest_version: Option<String>,
    #[serde(default)] pub author: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchResponse {
    pub hits: Vec<SearchHit>,
    pub offset: u32,
    pub limit: u32,
    pub total_hits: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Hashes {
    #[serde(default)] pub sha1: String,
    #[serde(default)] pub sha512: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionFile {
    pub url: String,
    pub filename: String,
    #[serde(default)] pub primary: bool,
    #[serde(default)] pub size: u64,
    #[serde(default)] pub hashes: Option<Hashes>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Dependency {
    #[serde(default)] pub version_id: Option<String>,
    #[serde(default)] pub project_id: Option<String>,
    #[serde(default)] pub dependency_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModVersion {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub version_number: String,
    #[serde(default)] pub game_versions: Vec<String>,
    #[serde(default)] pub loaders: Vec<String>,
    #[serde(default)] pub files: Vec<VersionFile>,
    #[serde(default)] pub dependencies: Vec<Dependency>,
    #[serde(default)] pub date_published: String,
    #[serde(default)] pub version_type: String,
}

impl ModVersion {
    pub fn compatible_with(&self, game_version: &str, loader: &str) -> bool {
        self.game_versions.iter().any(|v| v == game_version)
            && self.loaders.iter().any(|l| l.eq_ignore_ascii_case(loader))
    }

    pub fn primary_file(&self) -> Option<&VersionFile> {
        self.files.iter().find(|f| f.primary).or_else(|| self.files.first())
    }
}

fn facets(q: &SearchQuery) -> String {
    let mut parts: Vec<String> = vec![
        format!("[\"categories:{}\"]", q.loader),
        format!("[\"versions:{}\"]", q.game_version),
    ];
    if let Some(category) = &q.category {
        if !category.is_empty() && category != "all" {
            parts.push(format!("[\"categories:{category}\"]"));
        }
    }
    format!("[{}]", parts.join(","))
}

pub fn search(client: &HttpClient, q: &SearchQuery) -> Result<SearchResponse> {
    let url = format!(
        "{API}/search?query={}&facets={}&index={}&offset={}&limit={}",
        urlencode(&q.text),
        urlencode(&facets(q)),
        q.sort.as_index(),
        q.offset,
        q.limit.clamp(1, 100)
    );
    client.get_json(&url)
}

pub fn versions(client: &HttpClient, project_id: &str, game_version: &str, loader: &str) -> Result<Vec<ModVersion>> {
    let url = format!(
        "{API}/project/{project_id}/version?game_versions={}&loaders={}",
        urlencode(&format!("[\"{game_version}\"]")),
        urlencode(&format!("[\"{loader}\"]"))
    );
    let mut list: Vec<ModVersion> = client.get_json(&url)?;
    // The API filters, but never trust a filter to be complete: verify locally too.
    list.retain(|v| v.compatible_with(game_version, loader));
    Ok(list)
}

pub fn pick_compatible(list: &[ModVersion]) -> Option<&ModVersion> {
    list.iter().find(|v| v.version_type != "alpha").or_else(|| list.first())
}

/// Where a mod's jar goes inside an instance.
pub fn mods_dir(paths: &Paths, instance_id: &str) -> std::path::PathBuf {
    paths.instances_dir().join(instance_id).join("mods")
}

#[derive(Debug)]
pub struct InstallOutcome {
    pub file_name: String,
    pub sha1: String,
    pub bytes: u64,
    pub version_id: String,
    pub version_number: String,
    /// Required dependencies that were not installed, with the reason.
    pub unmet: Vec<String>,
}

/// Downloads one version's primary file into the instance and verifies its hash.
pub fn install(
    client: &HttpClient,
    paths: &Paths,
    instance_id: &str,
    version: &ModVersion,
) -> Result<InstallOutcome> {
    let _ = client;
    let file = version
        .primary_file()
        .ok_or_else(|| Error::Invalid(format!("version {} has no files", version.id)))?;
    let expected = file.hashes.as_ref().map(|h| h.sha1.clone()).filter(|s| s.len() == 40);
    let expected = match expected {
        Some(sha) => sha,
        None => return Err(Error::Invalid(format!(
            "version {} publishes no sha1 for {}, refusing to install unverified",
            version.id, file.filename
        ))),
    };
    let dir = mods_dir(paths, instance_id);
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join(&file.filename);
    let items = vec![crate::net::DownloadItem {
        url: file.url.clone(),
        dest: dest.clone(),
        sha1: Some(expected.clone()),
        label: file.filename.clone(),
    }];
    let summary = Downloader::new(2).run(items, |_| {})?;
    Ok(InstallOutcome {
        file_name: file.filename.clone(),
        sha1: expected,
        bytes: summary.bytes,
        version_id: version.id.clone(),
        version_number: version.version_number.clone(),
        unmet: version
            .dependencies
            .iter()
            .filter(|d| d.dependency_type == "required")
            .map(|d| {
                format!(
                    "requires {} (not installed automatically; check that it supports {} on {})",
                    d.project_id.clone().unwrap_or_else(|| d.version_id.clone().unwrap_or_default()),
                    version.game_versions.first().cloned().unwrap_or_default(),
                    version.loaders.join("/")
                )
            })
            .collect(),
    })
}

/// Newest compatible version for an installed project, for update detection.
pub fn latest_for(
    client: &HttpClient,
    project_id: &str,
    game_version: &str,
    loader: &str,
) -> Result<Option<ModVersion>> {
    Ok(pick_compatible(&versions(client, project_id, game_version, loader)?).cloned())
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for byte in s.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(json: &str) -> ModVersion { serde_json::from_str(json).unwrap() }

    fn q(category: &str) -> SearchQuery {
        SearchQuery {
            text: "sodium".into(), game_version: "26.4.1".into(), loader: "fabric".into(),
            category: Some(category.into()), sort: Sort::Downloads, offset: 0, limit: 8,
        }
    }

    #[test]
    fn facets_include_loader_and_version() {
        let f = facets(&q("optimization"));
        assert!(f.contains("categories:fabric"));
        assert!(f.contains("versions:26.4.1"));
        assert!(f.contains("categories:optimization"));
    }

    #[test]
    fn all_category_does_not_add_a_facet() {
        assert_eq!(facets(&q("all")).matches("categories:").count(), 1);
    }

    #[test]
    fn compatibility_requires_both_version_and_loader() {
        let v = version(r#"{"id":"v1","project_id":"p","name":"Sodium","version_number":"0.6.0",
            "game_versions":["1.21.1","26.4.1"],"loaders":["fabric"],"files":[]}"#);
        assert!(v.compatible_with("26.4.1", "fabric"));
        assert!(!v.compatible_with("26.4.1", "forge"));
        assert!(!v.compatible_with("1.20.1", "fabric"));
    }

    #[test]
    fn install_refuses_a_version_without_a_sha1() {
        let v = version(r#"{"id":"v1","project_id":"p","name":"X","version_number":"1",
            "game_versions":["26.4.1"],"loaders":["fabric"],
            "files":[{"url":"https://example/x.jar","filename":"x.jar","primary":true,"hashes":{"sha1":""}}]}"#);
        let paths = Paths::new(std::env::temp_dir().join("vertex-mods-test"));
        let err = install(&HttpClient::new(), &paths, "i1", &v).unwrap_err();
        assert!(matches!(err, Error::Invalid(_)));
    }

    #[test]
    fn primary_file_prefers_the_flagged_one() {
        let v = version(r#"{"id":"v1","project_id":"p","name":"X","version_number":"1",
            "files":[{"url":"https://e/a.jar","filename":"a.jar","primary":false},
                     {"url":"https://e/b.jar","filename":"b.jar","primary":true}]}"#);
        assert_eq!(v.primary_file().unwrap().filename, "b.jar");
    }

    #[test]
    fn urlencode_handles_facets_json() {
        assert_eq!(urlencode(r#"[["categories:fabric"]]"#), "%5B%5B%22categories%3Afabric%22%5D%5D");
    }
}
