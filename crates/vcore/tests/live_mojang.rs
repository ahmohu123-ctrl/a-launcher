//! Tests that talk to Mojang's real endpoints. Ignored by default so offline
//! builds stay green; run with `cargo test -- --ignored` when the network is up.

use vcore::mc::manifest::VersionManifest;
use vcore::net::HttpClient;

#[test]
#[ignore]
fn version_manifest_parses_and_has_a_release() {
    let manifest = VersionManifest::fetch(&HttpClient::new()).expect("manifest fetch");
    assert!(manifest.versions.len() > 100, "manifest looked empty: {}", manifest.versions.len());
    let latest = manifest.find(&manifest.latest.release).expect("latest release present in list");
    assert!(latest.url.starts_with("https://piston-meta.mojang.com/"));
    assert_eq!(latest.sha1.len(), 40);
    println!(
        "manifest: {} versions, {} releases, latest={}",
        manifest.versions.len(),
        manifest.releases().len(),
        manifest.latest.release
    );
}

#[test]
#[ignore]
fn version_json_downloads_and_hashes_correctly() {
    let client = HttpClient::new();
    let manifest = VersionManifest::fetch(&client).expect("manifest fetch");
    let release = manifest.find(&manifest.latest.release).expect("latest release");
    let dir = std::env::temp_dir().join("vertex-live-test");
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("version.json");
    let (bytes, sha1) = client.download_to(&release.url, &dest).expect("download version json");
    assert_eq!(sha1, release.sha1, "downloaded version json does not match the manifest sha1");
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&dest).unwrap()).unwrap();
    assert_eq!(json["id"].as_str().unwrap(), manifest.latest.release);
    assert!(json["libraries"].as_array().map(|a| a.len() > 10).unwrap_or(false));
    println!("version json: {} bytes, sha1 verified, {} libraries", bytes,
        json["libraries"].as_array().unwrap().len());
    std::fs::remove_file(&dest).ok();
}
