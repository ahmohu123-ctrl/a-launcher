use crate::dto::{
    AccountDto, AppInfo, CreateInstanceRequest, InstallReportDto, InstanceDto, InstalledModDto,
    LaunchReportDto, ModHitDto, ModSearchRequest, ModSearchResult, ModUpdateDto, VersionDto,
};
use crate::state::AppState;
use vcore::instance::Loader;
use vcore::mc::rules::{Features, OsInfo};
use vcore::mc::version::ResolvedVersion;
use vcore::Result;

pub fn app_info(state: &AppState) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: state.paths.root().display().to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

/// Live Mojang version list. Fetched every call; the UI caches what it renders.
pub fn list_versions(state: &AppState) -> Result<Vec<VersionDto>> {
    let manifest = vcore::mc::manifest::VersionManifest::fetch(state.http())?;
    Ok(manifest
        .versions
        .iter()
        .map(|v| VersionDto { id: v.id.clone(), kind: v.kind.clone(), release_time: v.release_time.clone() })
        .collect())
}

pub fn list_instances(state: &AppState) -> Result<Vec<InstanceDto>> {
    Ok(state.db().instances()?.into_iter().map(InstanceDto::from).collect())
}

pub fn create_instance(state: &AppState, req: CreateInstanceRequest) -> Result<InstanceDto> {
    let id = format!("inst-{}", new_id());
    let inst = req.into_instance(id)?;
    let db = state.db();
    db.insert_instance(&inst)?;
    Ok(InstanceDto::from(inst))
}

pub fn delete_instance(state: &AppState, id: &str) -> Result<()> {
    // The row goes; the folder stays. Deleting a profile must not silently take the
    // user's world saves and mod jars with it.
    state.db().delete_instance(id)
}

/// Windows refuses to delete or replace a file another process holds open, which on
/// this launcher means the game is running. Say that instead of the OS wording.
fn busy_file_error(path: &std::path::Path, e: std::io::Error) -> vcore::Error {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        vcore::Error::Invalid(format!(
            "{} is in use. Close Minecraft and try again.",
            path.display()
        ))
    } else {
        vcore::Error::Io(e)
    }
}

pub fn create_offline_account(state: &AppState, username: &str) -> Result<AccountDto> {
    let acc = vcore::auth::create_offline(username)?;
    state.db().set_setting("active_account", &acc.uuid)?;
    state.db().set_setting("active_account_name", &acc.username)?;
    Ok(AccountDto { username: acc.username, uuid: acc.uuid, kind: "offline".into() })
}

/// The account the launcher last used, read back from the database.
pub fn current_account(state: &AppState) -> Result<Option<AccountDto>> {
    let Some(uuid) = state.db().get_setting("active_account")? else { return Ok(None) };
    let Some(name) = state.db().get_setting("active_account_name")? else { return Ok(None) };
    Ok(Some(AccountDto { username: name, uuid, kind: "offline".into() }))
}

/// Changes the Minecraft version of a profile. The profile is the unit mods hang
/// off, so this is only used when the user edits a profile directly.
pub fn set_instance_version(state: &AppState, id: &str, version: &str) -> Result<()> {
    let mut inst = state
        .db()
        .instance(id)?
        .ok_or_else(|| vcore::Error::Invalid(format!("no profile with id {id}")))?;
    if version.trim().is_empty() {
        return Err(vcore::Error::Invalid("version is empty".into()));
    }
    inst.game_version = version.to_string();
    state.db().update_instance(&inst)
}

pub fn get_setting(state: &AppState, key: &str) -> Result<Option<String>> {
    state.db().get_setting(key)
}

pub fn set_setting(state: &AppState, key: &str, value: &str) -> Result<()> {
    state.db().set_setting(key, value)
}

/// Time-ordered random id without pulling in a uuid crate: nanosecond clock plus a counter.
fn new_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("{nanos:x}{n:04x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use vcore::db::Db;
    use vcore::paths::Paths;

    fn state() -> AppState {
        let dir = std::env::temp_dir().join(format!("vertex-vapp-{}-{}", std::process::id(), new_id()));
        AppState::with_db(Paths::new(dir), Db::in_memory().unwrap())
    }

    #[test]
    fn app_info_reports_the_data_dir() {
        let s = state();
        let info = app_info(&s);
        assert!(info.data_dir.contains("vertex-vapp-"));
        assert_eq!(info.version, "0.1.0");
    }

    #[test]
    fn create_then_list_instances() {
        let s = state();
        let created = create_instance(&s, CreateInstanceRequest {
            name: "Survival".into(),
            game_version: "26.4.1".into(),
            loader: "fabric".into(),
            loader_version: Some("0.17.2".into()),
            memory_mb: None,
            perf_profile: Some("low_end".into()),
        }).unwrap();
        assert_eq!(created.memory_mb, 2048);
        assert_eq!(list_instances(&s).unwrap().len(), 1);
    }

    #[test]
    fn unknown_loader_is_an_error_not_a_default() {
        let s = state();
        let err = create_instance(&s, CreateInstanceRequest {
            name: "x".into(), game_version: "1.21".into(), loader: "forge".into(),
            loader_version: None, memory_mb: None, perf_profile: None,
        }).unwrap_err();
        assert!(matches!(err, vcore::Error::Invalid(_)));
    }

    #[test]
    fn plan_launch_reports_missing_java_instead_of_launching() {
        let dir = std::env::temp_dir().join(format!("vertex-plan-{}-{}", std::process::id(), new_id()));
        let paths = Paths::new(&dir);
        paths.ensure().unwrap();
        let version_dir = paths.versions_dir().join("26.4.1");
        std::fs::create_dir_all(&version_dir).unwrap();
        let fixture = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../vcore/tests/fixtures/version_26.4.1.json"
        ))
        .unwrap();
        std::fs::write(version_dir.join("26.4.1.json"), fixture).unwrap();

        let state = AppState::with_db(paths, Db::in_memory().unwrap());
        let created = create_instance(&state, CreateInstanceRequest {
            name: "Vanilla".into(),
            game_version: "26.4.1".into(),
            loader: "vanilla".into(),
            loader_version: None,
            memory_mb: Some(2048),
            perf_profile: Some("low_end".into()),
        })
        .unwrap();

        // No java 25 on this machine: the plan must fail with a clear reason,
        // never fall through to launching with the wrong runtime.
        let err = plan_launch(&state, &created.id).unwrap_err();
        match &err {
            vcore::Error::Unsupported(msg) => {
                assert!(msg.contains("25"), "message must name the required java: {msg}");
                println!("plan_launch refused as expected: {msg}");
            }
            other => panic!("expected Unsupported, got {other:?}"),
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn offline_account_is_created_with_real_uuid() {
        let s = state();
        let acc = create_offline_account(&s, "Ahmed").unwrap();
        assert_eq!(acc.uuid, "687cad8b-23fb-3b61-8792-5f1bfe64cb32");
        assert_eq!(get_setting(&s, "active_account").unwrap().as_deref(), Some(acc.uuid.as_str()));
    }
}


/// Resolves an instance's version and builds the exact launch plan without
/// downloading or starting anything. Used by the UI to show what would happen,
/// and by the tests to prove the plan before a launch is attempted.
pub fn plan_launch(state: &AppState, id: &str) -> Result<LaunchReportDto> {
    let instance = state
        .db()
        .instance(id)?
        .ok_or_else(|| vcore::Error::NotFound(format!("instance {id}")))?;

    let version = resolve_instance_version(state, &instance)?;
    let os = OsInfo::current();
    let features = Features::none();
    let game_dir = state.paths.instances_dir().join(&instance.id);
    let natives_dir = game_dir.join("natives").join(&version.id);
    let client_jar = vcore::mc::install::client_jar(&state.paths, &version);

    // A plan must not download a runtime; provisioning belongs to an actual launch.
    let runtime = pick_java(state, &instance, version.java_major, &version.java_component, false)?;

    let spec = vcore::mc::launch::LaunchSpec {
        java: runtime.binary.clone(),
        version_name: version.id.clone(),
        game_dir: game_dir.clone(),
        natives_dir: natives_dir.clone(),
        assets_dir: state.paths.assets_dir(),
        libraries_dir: state.paths.libraries_dir(),
        client_jar,
        player: vcore::mc::launch::Player::offline("Player", "00000000000000000000000000000000", "offline:0"),
        memory_mb: instance.memory_mb,
        perf: instance.perf_profile,
        extra_jvm_args: Vec::new(),
        resolution: None,
    };
    let plan = vcore::mc::launch::build(&version, &spec, &os, &features)?;

    Ok(LaunchReportDto {
        instance_id: instance.id.clone(),
        version: version.id.clone(),
        java_major: version.java_major,
        java_path: runtime.binary.display().to_string(),
        java_version: runtime.version.clone(),
        command: plan.command_line(),
        classpath_entries: plan.args.iter().position(|a| a == "-cp").map(|i| plan.args[i + 1].split(if cfg!(windows) { ';' } else { ':' }).count()).unwrap_or(0),
        natives_dir: natives_dir.display().to_string(),
        started: false,
        exit_code: None,
        pid: None,
        log_file: None,
    })
}

/// Downloads what is missing, then starts the game. Returns once the process is
/// running; the exit code is recorded by `watch_process`.
pub fn launch_instance(state: &AppState, id: &str) -> Result<LaunchReportDto> {
    let instance = state
        .db()
        .instance(id)?
        .ok_or_else(|| vcore::Error::NotFound(format!("instance {id}")))?;
    let version = resolve_instance_version(state, &instance)?;
    let os = OsInfo::current();
    let features = Features::none();
    let game_dir = state.paths.instances_dir().join(&instance.id);
    std::fs::create_dir_all(&game_dir)?;
    let natives_dir = game_dir.join("natives").join(&version.id);

    vcore::mc::install::prepare(
        &state.paths,
        &version,
        &game_dir,
        &natives_dir,
        &os,
        &features,
        8,
        |_| {},
    )?;

    let mut report = plan_launch(state, id)?;
    let runtime = pick_java(state, &instance, version.java_major, &version.java_component, true)?;
    let plan = vcore::mc::launch::LaunchPlan {
        program: runtime.binary.clone(),
        args: split_command(&report.command),
        cwd: game_dir.clone(),
    };
    let log = state.paths.logs_dir().join(format!("{}-{}.log", instance.id, vcore::util::now_unix()));
    let child = vcore::mc::launch::spawn(&plan, &log)?;
    report.started = true;
    state.db().mark_played(&instance.id, &vcore::util::now_rfc3339())?;
    report.pid = Some(child.id());
    report.log_file = Some(log.display().to_string());
    Ok(report)
}

fn resolve_instance_version(state: &AppState, instance: &vcore::instance::Instance) -> Result<ResolvedVersion> {
    let client = state.http();
    match instance.loader {
        Loader::Vanilla => vcore::mc::version::resolve_chain(&instance.game_version, |id| {
            vcore::mc::install::ensure_version_json(&state.paths, client, id)
        }),
        Loader::Fabric => {
            let loader_version = instance
                .loader_version
                .clone()
                .ok_or_else(|| vcore::Error::Invalid("fabric profile has no loader version".into()))?;
            let profile_id = format!("fabric-loader-{loader_version}-{}", instance.game_version);
            let profile_path = vcore::mc::install::version_json_path(&state.paths, &profile_id);
            if !profile_path.is_file() {
                let profile = vcore::mc::loader::fabric_profile(client, &instance.game_version, &loader_version)?;
                vcore::mc::loader::save_profile(&state.paths, &profile)?;
            }
            vcore::mc::version::resolve_chain(&profile_id, |id| {
                if id == profile_id {
                    vcore::mc::loader::read_profile_file(&profile_path)
                } else {
                    vcore::mc::install::ensure_version_json(&state.paths, client, id)
                }
            })
        }
    }
}

fn pick_java(
    state: &AppState,
    instance: &vcore::instance::Instance,
    required_major: u32,
    component: &str,
    allow_provision: bool,
) -> Result<vcore::mc::java::JavaRuntime> {
    if let Some(path) = &instance.java_path {
        let rt = vcore::mc::java::probe_binary(std::path::Path::new(path))?;
        if !vcore::mc::java::satisfies(&rt, required_major) {
            return Err(vcore::Error::Invalid(format!(
                "the java set on this profile is {}, but this version needs java {required_major} or newer",
                rt.version
            )));
        }
        return Ok(rt);
    }
    let mut homes: Vec<std::path::PathBuf> = Vec::new();
    for dir in std::fs::read_dir(state.paths.java_dir()).into_iter().flatten().flatten() {
        homes.push(dir.path());
    }
    let found = vcore::mc::java::candidates(&homes);
    if let Some(runtime) = vcore::mc::java::choose(required_major, &found) {
        return Ok(runtime);
    }
    // Nothing suitable on the machine: take the runtime Mojang publishes for this
    // exact component. This is what makes 26.4.1 (java 25) work on a PC that only
    // has an older JVM installed.
    if component.is_empty() || !allow_provision {
        return Err(vcore::Error::Unsupported(format!(
            "this version needs java {required_major}, and no matching runtime is installed yet"
        )));
    }
    if let Some(runtime) = vcore::mc::java_runtime::find_local(&state.paths, component) {
        if vcore::mc::java::satisfies(&runtime, required_major) {
            return Ok(runtime);
        }
    }
    let (runtime, _version) =
        vcore::mc::java_runtime::provision(state.http(), &state.paths, component, |_| {})?;
    if !vcore::mc::java::satisfies(&runtime, required_major) {
        return Err(vcore::Error::Unsupported(format!(
            "provisioned runtime {} is java {}, but this version needs {required_major}",
            runtime.version, runtime.major
        )));
    }
    Ok(runtime)
}

fn split_command(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            '\\' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        return out;
    }
    out.remove(0); // the program path is passed separately
    out
}

// ---- active profile ---------------------------------------------------------

/// The profile every mod action hangs off. Stored as a setting so it survives restarts.
pub fn active_instance(state: &AppState) -> Result<Option<InstanceDto>> {
    let id = state.db().get_setting("active_instance")?;
    match id {
        Some(id) => Ok(state.db().instance(&id)?.map(InstanceDto::from)),
        None => Ok(None),
    }
}

pub fn set_active_instance(state: &AppState, id: &str) -> Result<InstanceDto> {
    let inst = state
        .db()
        .instance(id)?
        .ok_or_else(|| vcore::Error::Invalid(format!("no profile with id {id}")))?;
    state.db().set_setting("active_instance", id)?;
    Ok(InstanceDto::from(inst))
}

fn require_active(state: &AppState) -> Result<vcore::instance::Instance> {
    match state.db().get_setting("active_instance")? {
        Some(id) => state
            .db()
            .instance(&id)?
            .ok_or_else(|| vcore::Error::Invalid("the active profile no longer exists".into())),
        None => Err(vcore::Error::Invalid(
            "No profile yet. Create one and mods will install into it.".into(),
        )),
    }
}

// ---- mods -------------------------------------------------------------------

fn loader_slug(inst: &vcore::instance::Instance) -> &'static str {
    match inst.loader {
        Loader::Fabric => "fabric",
        Loader::Vanilla => "fabric",
    }
}

/// Browse is scoped to the active profile from the first request: the facets carry
/// the profile's game version and loader, so a mod that does not exist for them is
/// never in the list rather than shown with a warning.
pub fn mods_search(state: &AppState, req: ModSearchRequest) -> Result<ModSearchResult> {
    // With no profile yet the page still has to show something honest, so it browses
    // the latest release on Fabric and says so. Install still refuses and opens the
    // profile panel, because a mod has to land in a profile.
    let inst = match require_active(state) {
        Ok(i) => i,
        Err(_) => {
            let manifest = vcore::mc::manifest::VersionManifest::fetch(state.http())?;
            vcore::instance::Instance::new("", "No profile yet", manifest.latest.release, Loader::Fabric)
        }
    };
    let query = vcore::mods::modrinth::SearchQuery {
        text: req.query.trim().to_string(),
        game_version: inst.game_version.clone(),
        loader: loader_slug(&inst).to_string(),
        category: req.category.clone(),
        sort: vcore::mods::modrinth::Sort::parse(req.sort.as_deref().unwrap_or("downloads")),
        offset: req.offset.unwrap_or(0),
        limit: req.limit.unwrap_or(8),
    };
    let res = vcore::mods::modrinth::search(state.http(), &query)?;
    let installed = if inst.id.is_empty() { Vec::new() } else { state.db().mods(&inst.id)? };
    let mut hits = Vec::with_capacity(res.hits.len());
    for h in res.hits {
        // Which version the Install button will take: resolved now, so the card can
        // show the real version number instead of a guess.
        let versions = vcore::mods::modrinth::versions(
            state.http(),
            &h.project_id,
            &inst.game_version,
            loader_slug(&inst),
        )
        .unwrap_or_default();
        let picked = vcore::mods::modrinth::pick_compatible(&versions);
        let installed_here = installed.iter().any(|m| m.project_id.as_deref() == Some(h.project_id.as_str()));
        hits.push(ModHitDto {
            version_id: picked.map(|v| v.id.clone()),
            version_number: picked.map(|v| v.version_number.clone()),
            installed: installed_here,
            project_id: h.project_id,
            slug: h.slug,
            title: h.title,
            description: h.description,
            icon_url: h.icon_url,
            downloads: h.downloads,
            follows: h.follows,
            categories: h.categories,
            author: h.author,
            latest_version: h.latest_version,
        });
    }
    Ok(ModSearchResult {
        hits,
        total_hits: res.total_hits,
        offset: res.offset,
        limit: res.limit,
        game_version: inst.game_version.clone(),
        loader: loader_slug(&inst).to_string(),
        instance_id: inst.id.clone(),
    })
}

/// Installs into the active profile, after re-checking compatibility against it.
pub fn mods_install(state: &AppState, project_id: &str) -> Result<InstallReportDto> {
    let inst = require_active(state)?;
    let versions = vcore::mods::modrinth::versions(
        state.http(),
        project_id,
        &inst.game_version,
        loader_slug(&inst),
    )?;
    let version = vcore::mods::modrinth::pick_compatible(&versions).ok_or_else(|| {
        vcore::Error::Invalid(format!(
            "This mod has no build for Minecraft {} on {} - nothing was installed.",
            inst.game_version,
            loader_slug(&inst)
        ))
    })?;
    let outcome = vcore::mods::modrinth::install(state.http(), &state.paths, &inst.id, version)?;
    let record = vcore::mods::InstalledMod {
        id: format!("mod-{}", new_id()),
        instance_id: inst.id.clone(),
        source: "modrinth".into(),
        project_id: Some(project_id.to_string()),
        version_id: Some(outcome.version_id.clone()),
        file_name: outcome.file_name.clone(),
        sha1: Some(outcome.sha1.clone()),
        enabled: true,
        installed_at: vcore::util::now_rfc3339(),
    };
    state.db().add_mod(&record)?;
    Ok(InstallReportDto {
        project_id: project_id.to_string(),
        file_name: outcome.file_name,
        version_number: outcome.version_number,
        sha1: outcome.sha1,
        bytes: outcome.bytes,
        instance_id: inst.id,
        unmet: outcome.unmet,
    })
}

pub fn mods_installed(state: &AppState) -> Result<Vec<InstalledModDto>> {
    let inst = require_active(state)?;
    Ok(state
        .db()
        .mods(&inst.id)?
        .into_iter()
        .map(|m| InstalledModDto {
            id: m.id,
            project_id: m.project_id,
            version_id: m.version_id,
            file_name: m.file_name,
            source: m.source,
            enabled: m.enabled,
            installed_at: m.installed_at,
        })
        .collect())
}

pub fn mods_uninstall(state: &AppState, file_name: &str) -> Result<()> {
    let inst = require_active(state)?;
    let mods = state.db().mods(&inst.id)?;
    let target = mods
        .iter()
        .find(|m| m.file_name == file_name)
        .ok_or_else(|| vcore::Error::Invalid(format!("no installed mod named {file_name}")))?;
    let dir = vcore::mods::modrinth::mods_dir(&state.paths, &inst.id);
    for name in [target.file_name.clone(), vcore::mods::InstalledMod::disabled_name(&target.file_name)] {
        let p = dir.join(name);
        if p.exists() {
            std::fs::remove_file(&p).map_err(|e| busy_file_error(&p, e))?;
        }
    }
    state.db().remove_mod(&target.id)
}

pub fn mods_set_enabled(state: &AppState, file_name: &str, enabled: bool) -> Result<()> {
    let inst = require_active(state)?;
    let mods = state.db().mods(&inst.id)?;
    let target = mods
        .iter()
        .find(|m| m.file_name == file_name)
        .ok_or_else(|| vcore::Error::Invalid(format!("no installed mod named {file_name}")))?;
    let dir = vcore::mods::modrinth::mods_dir(&state.paths, &inst.id);
    let from = dir.join(target.target_file_name());
    let to_name = if enabled { target.file_name.clone() } else { vcore::mods::InstalledMod::disabled_name(&target.file_name) };
    let to = dir.join(to_name);
    if from.exists() {
        std::fs::rename(&from, &to)?;
    }
    state.db().set_mod_enabled(&target.id, enabled)
}

/// Update detection: compare each installed Modrinth project against the newest
/// build that still supports the active profile.
pub fn mods_updates(state: &AppState) -> Result<Vec<ModUpdateDto>> {
    let inst = require_active(state)?;
    let mut out = Vec::new();
    for m in state.db().mods(&inst.id)? {
        let Some(project_id) = m.project_id.clone() else { continue };
        let latest = vcore::mods::modrinth::latest_for(
            state.http(),
            &project_id,
            &inst.game_version,
            loader_slug(&inst),
        )?;
        if let Some(v) = latest {
            if Some(&v.id) != m.version_id.as_ref() {
                out.push(ModUpdateDto {
                    project_id,
                    file_name: m.file_name.clone(),
                    installed_version_id: m.version_id.clone(),
                    latest_version_id: v.id.clone(),
                    latest_version_number: v.version_number.clone(),
                });
            }
        }
    }
    Ok(out)
}

/// A jar the user picked themselves. Copied in and recorded; compatibility of a
/// local jar cannot be proven, so the caller gets `source: "local"` and the UI says so.
pub fn mods_import_jar(state: &AppState, source_path: &str) -> Result<InstalledModDto> {
    let inst = require_active(state)?;
    let src = std::path::Path::new(source_path);
    if !src.is_file() {
        return Err(vcore::Error::Invalid(format!("{source_path} is not a file")));
    }
    if src.extension().and_then(|e| e.to_str()) != Some("jar") {
        return Err(vcore::Error::Invalid("only .jar files can be added".into()));
    }
    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| vcore::Error::Invalid("that file has no usable name".into()))?
        .to_string();
    let dir = vcore::mods::modrinth::mods_dir(&state.paths, &inst.id);
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join(&file_name);
    std::fs::copy(src, &dest)?;
    let sha1 = vcore::net::download::Downloader::hash_of(&dest)?;
    let record = vcore::mods::InstalledMod {
        id: format!("mod-{}", new_id()),
        instance_id: inst.id.clone(),
        source: "local".into(),
        project_id: None,
        version_id: None,
        file_name: file_name.clone(),
        sha1: Some(sha1),
        enabled: true,
        installed_at: vcore::util::now_rfc3339(),
    };
    state.db().add_mod(&record)?;
    Ok(InstalledModDto {
        id: record.id,
        project_id: None,
        version_id: None,
        file_name,
        source: "local".into(),
        enabled: true,
        installed_at: record.installed_at,
    })
}

/// A jar chosen through the webview's file input: the UI has the bytes, not a path.
pub fn mods_import_jar_bytes(state: &AppState, file_name: &str, bytes: &[u8]) -> Result<InstalledModDto> {
    let inst = require_active(state)?;
    let name = std::path::Path::new(file_name)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| vcore::Error::Invalid("that file has no usable name".into()))?
        .to_string();
    if !name.ends_with(".jar") {
        return Err(vcore::Error::Invalid("only .jar files can be added".into()));
    }
    if bytes.is_empty() {
        return Err(vcore::Error::Invalid("that file is empty".into()));
    }
    let dir = vcore::mods::modrinth::mods_dir(&state.paths, &inst.id);
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join(&name);
    std::fs::write(&dest, bytes)?;
    let sha1 = vcore::net::download::Downloader::hash_of(&dest)?;
    let record = vcore::mods::InstalledMod {
        id: format!("mod-{}", new_id()),
        instance_id: inst.id.clone(),
        source: "local".into(),
        project_id: None,
        version_id: None,
        file_name: name.clone(),
        sha1: Some(sha1),
        enabled: true,
        installed_at: vcore::util::now_rfc3339(),
    };
    state.db().add_mod(&record)?;
    Ok(InstalledModDto {
        id: record.id,
        project_id: None,
        version_id: None,
        file_name: name,
        source: "local".into(),
        enabled: true,
        installed_at: record.installed_at,
    })
}
