//! Real launch probe: provisions Mojang's own Java runtime, prepares the version,
//! spawns the game and reports exactly what happened - process, runtime, exit code
//! and the tail of the game log. Nothing here is simulated.

use std::time::{Duration, Instant};
use vcore::mc::{install, java_runtime, rules::Features, rules::OsInfo, version::resolve_chain};
use vcore::net::HttpClient;
use vcore::paths::Paths;
use vcore::perf::PerfProfile;

fn main() {
    let version_id = std::env::args().nth(1).unwrap_or_else(|| "26.4.1".to_string());
    let paths = Paths::new(std::env::temp_dir().join("vertex-probe"));
    paths.ensure().expect("data dir");
    let client = HttpClient::new();
    let os = OsInfo::current();
    let features = Features::none();

    let version = resolve_chain(&version_id, |id| install::ensure_version_json(&paths, &client, id))
        .expect("resolve version");
    println!(
        "version {version_id}: java {} ({}) main_class {}",
        version.java_major, version.java_component, version.main_class
    );

    let t0 = Instant::now();
    let (runtime, runtime_version) = match java_runtime::find_local(&paths, &version.java_component) {
        Some(rt) => (rt, "already provisioned".to_string()),
        None => {
            let (rt, v) = java_runtime::provision(&client, &paths, &version.java_component, |p| {
                if p.completed == p.total || p.completed % 60 == 0 {
                    println!("  runtime {}/{} {}", p.completed, p.total, p.label);
                }
            })
            .expect("provision java runtime");
            (rt, v.name)
        }
    };
    println!(
        "java runtime: {} version {} ({}) in {:.1}s",
        runtime.binary.display(),
        runtime.version,
        runtime_version,
        t0.elapsed().as_secs_f64()
    );

    let game_dir = paths.instances_dir().join("probe");
    std::fs::create_dir_all(&game_dir).unwrap();
    let natives_dir = game_dir.join("natives").join(&version.id);
    let t1 = Instant::now();
    let summary = install::prepare(&paths, &version, &game_dir, &natives_dir, &os, &features, 8, |_| {})
        .expect("prepare artifacts");
    println!(
        "prepared in {:.1}s: {} downloaded, {} skipped, {:.1} MB",
        t1.elapsed().as_secs_f64(), summary.downloaded, summary.skipped, summary.bytes as f64 / 1e6
    );

    let player = vcore::auth::create_offline("Ahmed").expect("offline account");
    let spec = vcore::mc::launch::LaunchSpec {
        java: runtime.binary.clone(),
        version_name: version.id.clone(),
        game_dir: game_dir.clone(),
        natives_dir: natives_dir.clone(),
        assets_dir: paths.assets_dir(),
        libraries_dir: paths.libraries_dir(),
        client_jar: install::client_jar(&paths, &version),
        player: vcore::mc::launch::Player::offline(&player.username, &player.uuid, &player.access_token),
        memory_mb: 2048,
        perf: PerfProfile::LowEnd,
        extra_jvm_args: vec![],
        resolution: Some((854, 480)),
    };
    let plan = vcore::mc::launch::build(&version, &spec, &os, &features).expect("build plan");
    println!("command: {} args ({} entries)", plan.program.display(), plan.args.len());

    let log = paths.logs_dir().join("launch-probe.log");
    let t2 = Instant::now();
    let mut child = vcore::mc::launch::spawn(&plan, &log).expect("spawn");
    println!("spawned pid {} at {} (log {})", child.id(), vcore::util::now_rfc3339(), log.display());

    let deadline = Instant::now() + Duration::from_secs(75);
    let mut exit: Option<std::process::ExitStatus> = None;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) => { exit = Some(status); break; }
            Ok(None) => std::thread::sleep(Duration::from_millis(400)),
            Err(e) => { println!("wait error: {e}"); break; }
        }
        if t2.elapsed() > Duration::from_secs(20) {
            // Still running after 20s is a meaningful outcome on its own.
            if exit.is_none() && t2.elapsed().as_secs() % 20 == 0 {
                println!("  still running at {:.0}s", t2.elapsed().as_secs_f64());
            }
        }
    }
    match exit {
        Some(status) => println!("exit code: {:?} after {:.1}s", status.code(), t2.elapsed().as_secs_f64()),
        None => {
            println!("still running after {:.0}s, killing", t2.elapsed().as_secs_f64());
            let _ = child.kill();
        }
    }

    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    println!("--- last {} log lines ---", lines.len().min(25));
    for line in lines.iter().rev().take(25).rev() {
        println!("{line}");
    }
}
