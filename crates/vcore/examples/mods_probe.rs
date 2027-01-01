//! Live probe: search Modrinth, pick a compatible version, install it, verify the jar.
use vcore::mods::modrinth::{self, SearchQuery, Sort};
use vcore::net::HttpClient;
use vcore::paths::Paths;

fn main() -> vcore::Result<()> {
    let client = HttpClient::new();
    let game = std::env::args().nth(1).unwrap_or_else(|| "26.4.1".into());
    let loader = std::env::args().nth(2).unwrap_or_else(|| "fabric".into());
    let q = SearchQuery {
        text: "sodium".into(),
        game_version: game.clone(),
        loader: loader.clone(),
        category: None,
        sort: Sort::Downloads,
        offset: 0,
        limit: 3,
    };
    let res = modrinth::search(&client, &q)?;
    println!("search: {} hits for {} / {}", res.total_hits, game, loader);
    for h in &res.hits {
        println!("  {} ({}) downloads={}", h.title, h.slug, h.downloads);
    }
    let hit = res.hits.iter().find(|h| h.slug == "sodium").or_else(|| res.hits.first()).unwrap();
    let versions = modrinth::versions(&client, &hit.project_id, &game, &loader)?;
    println!("versions for {}: {}", hit.title, versions.len());
    let v = modrinth::pick_compatible(&versions).unwrap();
    println!("picked {} ({}), loaders={:?}, game_versions has {}: {}", v.version_number, v.id, v.loaders, game, v.game_versions.iter().any(|g| g == &game));
    let paths = Paths::new(std::env::temp_dir().join("vertex-mods-probe"));
    paths.ensure()?;
    let out = modrinth::install(&client, &paths, "probe", v)?;
    println!("installed {} ({} bytes) sha1={} unmet={:?}", out.file_name, out.bytes, out.sha1, out.unmet);
    let path = modrinth::mods_dir(&paths, "probe").join(&out.file_name);
    println!("on disk: {} exists={} size={}", path.display(), path.exists(), std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0));
    Ok(())
}
