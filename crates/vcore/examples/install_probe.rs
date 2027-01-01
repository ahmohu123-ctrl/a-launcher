//! Real install probe: resolves a version, downloads every artifact, extracts natives.
//! Prints measured numbers so a report can quote what happened instead of what should.

use std::time::Instant;
use vcore::mc::{install, rules::OsInfo, rules::Features, version::resolve_chain};
use vcore::net::HttpClient;
use vcore::paths::Paths;

fn main() {
    let version_id = std::env::args().nth(1).unwrap_or_else(|| "26.4.1".to_string());
    let with_assets = std::env::args().nth(2).map(|a| a == "assets").unwrap_or(false);

    let paths = Paths::new(std::env::temp_dir().join("vertex-probe"));
    paths.ensure().expect("create data dir");
    let client = HttpClient::new();
    let os = OsInfo::current();
    let features = Features::none();

    println!("data dir: {}", paths.root().display());
    println!("version: {version_id}  os: {:?} {:?}", os.name, os.arch);

    let t0 = Instant::now();
    let version = resolve_chain(&version_id, |id| install::ensure_version_json(&paths, &client, id))
        .expect("resolve version");
    println!(
        "resolved in {:.0} ms: main_class={} java={} libs={} assets={} legacy_args={}",
        t0.elapsed().as_millis(),
        version.main_class,
        version.java_major,
        version.libraries.len(),
        version.assets,
        version.legacy_arguments
    );

    let game_dir = paths.instances_dir().join("probe");
    std::fs::create_dir_all(&game_dir).unwrap();
    let natives_dir = game_dir.join("natives").join(&version.id);

    let items = install::artifact_items(&paths, &version, &os, &features, &game_dir).expect("plan artifacts");
    let planned_bytes: u64 = items.len() as u64;
    println!("artifact plan: {} files", planned_bytes);

    let t1 = Instant::now();
    let last_report = std::sync::Mutex::new(Instant::now());
    let summary = install::download_all(items, 8, |p| {
        let mut g = last_report.lock().unwrap();
        if g.elapsed().as_millis() > 1500 || p.completed == p.total {
            *g = Instant::now();
            println!("  {}/{}  {:.1} MB  last={}", p.completed, p.total, p.bytes as f64 / 1e6, p.label);
        }
    })
    .expect("download artifacts");
    let secs = t1.elapsed().as_secs_f64();
    println!(
        "artifacts done in {:.1}s: {} downloaded, {} skipped, {:.1} MB ({:.1} MB/s)",
        secs,
        summary.downloaded,
        summary.skipped,
        summary.bytes as f64 / 1e6,
        (summary.bytes as f64 / 1e6) / secs.max(0.001)
    );

    let t2 = Instant::now();
    let natives = install::extract_natives(&version, &paths.libraries_dir(), &natives_dir, &os, &features)
        .expect("extract natives");
    println!("natives: {} files in {:.0} ms -> {}", natives, t2.elapsed().as_millis(), natives_dir.display());

    if with_assets {
        let items = install::asset_items(&paths, &version).expect("plan assets");
        let total: u64 = items.len() as u64;
        println!("asset plan: {} objects", total);
        let t3 = Instant::now();
        let last = std::sync::Mutex::new(Instant::now());
        let s = install::download_all(items, 16, |p| {
            let mut g = last.lock().unwrap();
            if g.elapsed().as_millis() > 3000 || p.completed == p.total {
                *g = Instant::now();
                println!("  {}/{}  {:.0} MB", p.completed, p.total, p.bytes as f64 / 1e6);
            }
        })
        .expect("download assets");
        println!(
            "assets done in {:.1}s: {} downloaded, {} skipped, {:.1} MB",
            t3.elapsed().as_secs_f64(), s.downloaded, s.skipped, s.bytes as f64 / 1e6
        );
    }

    // A second pass must find everything already correct: this proves idempotency.
    let t4 = Instant::now();
    let again = install::download_all(
        install::artifact_items(&paths, &version, &os, &features, &game_dir).unwrap(),
        8, |_| {})
    .expect("second pass");
    println!(
        "second pass in {:.0} ms: {} downloaded, {} skipped (0 downloads means hashes all matched)",
        t4.elapsed().as_millis(), again.downloaded, again.skipped
    );
}
