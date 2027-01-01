use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use crate::error::{Error, Result};
use crate::mc::args::collect;
use crate::mc::library::plan;
use crate::mc::rules::{Features, OsInfo};
use crate::mc::version::ResolvedVersion;
use crate::perf::PerfProfile;

pub const LAUNCHER_NAME: &str = "A Launcher";

#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
    pub user_type: String,
    pub client_id: String,
    pub xuid: String,
}

impl Player {
    pub fn offline(name: &str, uuid: &str, token: &str) -> Player {
        Player {
            name: name.to_string(),
            uuid: uuid.to_string(),
            access_token: token.to_string(),
            user_type: "legacy".into(),
            client_id: String::new(),
            xuid: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub java: PathBuf,
    pub version_name: String,
    pub game_dir: PathBuf,
    pub natives_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub libraries_dir: PathBuf,
    pub client_jar: PathBuf,
    pub player: Player,
    pub memory_mb: u32,
    pub perf: PerfProfile,
    pub extra_jvm_args: Vec<String>,
    pub resolution: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaunchPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

impl LaunchPlan {
    pub fn command_line(&self) -> String {
        let mut s = self.program.display().to_string();
        for a in &self.args {
            s.push(' ');
            if a.contains(' ') { s.push('"'); s.push_str(a); s.push('"'); } else { s.push_str(a); }
        }
        s
    }
}

/// Builds the exact argument vector for one launch. Pure: no process, no disk writes.
pub fn build(version: &ResolvedVersion, spec: &LaunchSpec, os: &OsInfo, features: &Features) -> Result<LaunchPlan> {
    // Asking for a resolution *is* the custom-resolution feature: without this the
    // rule-gated --width/--height arguments would be dropped and the window would
    // open at the game's default size while the UI claimed otherwise.
    let mut feats = features.clone();
    if spec.resolution.is_some() { feats.has_custom_resolution = true; }
    let sep = if cfg!(target_os = "windows") { ";" } else { ":" };
    let mut classpath: Vec<String> = Vec::new();
    let mut natives: Vec<(String, String)> = Vec::new();

    for lib in &version.libraries {
        let p = plan(lib, os, &feats);
        if let Some(path) = p.classpath_path {
            classpath.push(spec.libraries_dir.join(path).display().to_string());
        }
        if let Some(path) = p.native_path {
            let name = lib.name.clone();
            natives.push((name, spec.libraries_dir.join(path).display().to_string()));
        }
    }
    classpath.push(spec.client_jar.display().to_string());

    let mut vars: HashMap<String, String> = HashMap::new();
    let insert = |k: &str, v: String| (k.to_string(), v);
    for (k, v) in [
        insert("auth_player_name", spec.player.name.clone()),
        insert("version_name", spec.version_name.clone()),
        insert("game_directory", spec.game_dir.display().to_string()),
        insert("assets_root", spec.assets_dir.display().to_string()),
        insert("game_assets", spec.assets_dir.join("virtual").join(&version.assets).display().to_string()),
        insert("assets_index_name", version.assets.clone()),
        insert("auth_uuid", spec.player.uuid.replace('-', "")),
        insert("auth_access_token", spec.player.access_token.clone()),
        insert("auth_session", spec.player.access_token.clone()),
        insert("clientid", spec.player.client_id.clone()),
        insert("auth_xuid", spec.player.xuid.clone()),
        insert("user_type", spec.player.user_type.clone()),
        insert("user_properties", "{}".to_string()),
        insert("version_type", version.kind.clone()),
        insert("natives_directory", spec.natives_dir.display().to_string()),
        insert("launcher_name", LAUNCHER_NAME.to_string()),
        insert("launcher_version", env!("CARGO_PKG_VERSION").to_string()),
        insert("classpath", classpath.join(sep)),
        insert("classpath_separator", sep.to_string()),
        insert("library_directory", spec.libraries_dir.display().to_string()),
    ] {
        vars.insert(k, v);
    }
    if let Some((w, h)) = spec.resolution {
        vars.insert("resolution_width".into(), w.to_string());
        vars.insert("resolution_height".into(), h.to_string());
    }

    let mut args: Vec<String> = Vec::new();
    args.extend(spec.perf.heap_args(spec.memory_mb));
    args.extend(spec.perf.spec().jvm_args.iter().map(|s| s.to_string()));
    args.extend(spec.extra_jvm_args.iter().cloned());

    if version.legacy_arguments || version.jvm_arguments.is_empty() {
        args.push(format!("-Djava.library.path={}", spec.natives_dir.display()));
        args.push("-cp".into());
        args.push(classpath.join(sep));
    } else {
        args.extend(collect(&version.jvm_arguments, os, &feats, &vars));
    }

    if let Some(logging) = &version.logging {
        let cfg = spec.game_dir.join("logging").join(&logging.file.id);
        args.push(logging.argument.replace("${path}", &cfg.display().to_string()));
    }

    args.push(version.main_class.clone());
    args.extend(collect(&version.game_arguments, os, &feats, &vars));

    if !natives.is_empty() {
        // Only a log-worthy fact: extraction happens before this, in `prepare`.
        vars.insert("natives_count".into(), natives.len().to_string());
    }

    Ok(LaunchPlan { program: spec.java.clone(), args, cwd: spec.game_dir.clone() })
}

/// Starts the game. Returns the child so the caller can stream logs and record the exit code.
pub fn spawn(plan: &LaunchPlan, log_file: &Path) -> Result<Child> {
    if !plan.program.is_file() {
        return Err(Error::NotFound(format!("java not found at {}", plan.program.display())));
    }
    if !plan.cwd.is_dir() {
        return Err(Error::NotFound(format!("game directory missing: {}", plan.cwd.display())));
    }
    if let Some(parent) = log_file.parent() { std::fs::create_dir_all(parent)?; }
    let out = std::fs::File::create(log_file)?;
    let err = out.try_clone()?;
    let mut cmd = Command::new(&plan.program);
    cmd.args(&plan.args)
        .current_dir(&plan.cwd)
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err))
        .stdin(Stdio::null());
    // A GUI app on Windows has no console; spawning java.exe without this flag gives
    // the game a console window of its own that sits behind the launcher.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    Ok(cmd.spawn()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::version::resolve_chain;
    use crate::mc::rules::{Arch, OsName};

    fn load(id: &str) -> Result<crate::mc::version::VersionJson> {
        let path = format!("{}/tests/fixtures/version_{id}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).map_err(|e| Error::NotFound(format!("{path}: {e}")))?;
        Ok(serde_json::from_str(&text)?)
    }

    fn spec() -> LaunchSpec {
        LaunchSpec {
            java: PathBuf::from("/jdk25/bin/java"),
            version_name: "26.4.1".into(),
            game_dir: PathBuf::from("/instances/inst-1"),
            natives_dir: PathBuf::from("/instances/inst-1/natives/26.4.1"),
            assets_dir: PathBuf::from("/data/assets"),
            libraries_dir: PathBuf::from("/data/libraries"),
            client_jar: PathBuf::from("/data/versions/26.4.1/26.4.1.jar"),
            player: Player::offline("Ahmed", "687cad8b23fb3b6187925f1bfe64cb32", "offline:687cad8b"),
            memory_mb: 2048,
            perf: PerfProfile::LowEnd,
            extra_jvm_args: vec![],
            resolution: Some((1280, 720)),
        }
    }

    fn os() -> OsInfo { OsInfo { name: OsName::Linux, arch: Arch::X86_64, version: "6.8".into() } }

    #[test]
    fn modern_plan_has_classpath_heap_and_player_args() {
        let v = resolve_chain("26.4.1", load).unwrap();
        let plan = build(&v, &spec(), &os(), &Features::none()).unwrap();
        let line = plan.command_line();
        assert!(line.contains("-Xmx2048M"), "{line}");
        assert!(line.contains("-XX:+UseSerialGC"), "low-end profile flags missing");
        assert!(line.contains("-cp "), "no classpath flag");
        assert!(line.contains("--username Ahmed"), "{line}");
        assert!(line.contains("--version 26.4.1"));
        assert!(line.contains("--gameDir /instances/inst-1"));
        assert!(line.contains("--assetsDir /data/assets"));
        assert!(line.contains("--assetIndex 36"));
        assert!(line.contains("--uuid 687cad8b23fb3b6187925f1bfe64cb32"));
        assert!(line.contains("net.minecraft.client.main.Main"));
        assert!(line.contains("--width 1280"));
        // natives directory must be the instance's, not a shared one
        assert!(line.contains("/instances/inst-1/natives/26.4.1"), "{line}");
        assert_eq!(plan.cwd, PathBuf::from("/instances/inst-1"));
    }

    #[test]
    fn classpath_ends_with_the_client_jar() {
        let v = resolve_chain("26.4.1", load).unwrap();
        let s = spec();
        let plan = build(&v, &s, &os(), &Features::none()).unwrap();
        let cp_index = plan.args.iter().position(|a| a == "-cp").expect("-cp present");
        let cp = &plan.args[cp_index + 1];
        // Split with the platform's own separator (';' on Windows, ':' elsewhere) and
        // compare paths rather than strings. The earlier version assumed a Unix
        // separator, so it could never pass on the platform the launcher ships to.
        let entries: Vec<std::path::PathBuf> = std::env::split_paths(cp).collect();
        assert_eq!(entries.last().map(|p| p.as_path()), Some(s.client_jar.as_path()));
        assert!(entries.len() > 50, "expected a full classpath, got {} entries", entries.len());
    }

    #[test]
    fn legacy_plan_uses_java_library_path() {
        let v = resolve_chain("1.8.9", load).unwrap();
        let mut s = spec();
        s.version_name = "1.8.9".into();
        let plan = build(&v, &s, &os(), &Features::none()).unwrap();
        let line = plan.command_line();
        assert!(line.contains("-Djava.library.path=/instances/inst-1/natives/26.4.1"));
        assert!(line.contains("--username Ahmed"));
        assert!(line.contains("--version 1.8.9"));
        assert!(line.contains("--assetIndex 1.8"));
    }

    #[test]
    fn resolution_args_only_appear_when_requested() {
        let v = resolve_chain("26.4.1", load).unwrap();
        let mut s = spec();
        s.resolution = None;
        let plan = build(&v, &s, &os(), &Features::none()).unwrap();
        let line = plan.command_line();
        assert!(!line.contains("--width"), "width must not appear without a resolution");
    }

    #[test]
    fn spawn_fails_loudly_when_java_is_missing() {
        let plan = LaunchPlan { program: PathBuf::from("/nope/java"), args: vec![], cwd: std::env::temp_dir() };
        let err = spawn(&plan, &std::env::temp_dir().join("x.log")).unwrap_err();
        assert!(matches!(err, Error::NotFound(_)));
    }
}
