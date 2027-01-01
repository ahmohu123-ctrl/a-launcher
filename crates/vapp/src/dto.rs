use serde::{Deserialize, Serialize};
use vcore::instance::{Instance, Loader};
use vcore::perf::PerfProfile;

/// Everything the UI is allowed to see about a profile.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstanceDto {
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub loader: String,
    pub loader_version: Option<String>,
    pub memory_mb: u32,
    pub perf_profile: String,
    pub created_at: String,
    pub last_played_at: Option<String>,
}

impl From<Instance> for InstanceDto {
    fn from(i: Instance) -> Self {
        InstanceDto {
            id: i.id,
            name: i.name,
            game_version: i.game_version,
            loader: i.loader.as_str().to_string(),
            loader_version: i.loader_version,
            memory_mb: i.memory_mb,
            perf_profile: match i.perf_profile {
                PerfProfile::LowEnd => "low_end",
                PerfProfile::Balanced => "balanced",
                PerfProfile::HighPerformance => "high_performance",
            }
            .to_string(),
            created_at: i.created_at,
            last_played_at: i.last_played_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInstanceRequest {
    pub name: String,
    pub game_version: String,
    pub loader: String,
    pub loader_version: Option<String>,
    pub memory_mb: Option<u32>,
    pub perf_profile: Option<String>,
}

impl CreateInstanceRequest {
    pub fn into_instance(self, id: String) -> vcore::Result<Instance> {
        let loader = Loader::parse(&self.loader)
            .ok_or_else(|| vcore::Error::Invalid(format!("unknown loader: {}", self.loader)))?;
        let perf = match self.perf_profile.as_deref() {
            Some("low_end") => PerfProfile::LowEnd,
            Some("high_performance") => PerfProfile::HighPerformance,
            Some("balanced") | None => PerfProfile::Balanced,
            Some(other) => return Err(vcore::Error::Invalid(format!("unknown perf profile: {other}"))),
        };
        let mut inst = Instance::new(id, self.name, self.game_version, loader);
        inst.loader_version = self.loader_version;
        inst.perf_profile = perf;
        inst.memory_mb = self.memory_mb.unwrap_or_else(|| perf.spec().default_memory_mb);
        Ok(inst)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDto {
    pub id: String,
    pub kind: String,
    pub release_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub os: String,
    pub arch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountDto {
    pub username: String,
    pub uuid: String,
    pub kind: String,
}

/// What the launcher is about to run, or did run. `started` is the honest bit:
/// false means the plan was built and nothing was launched.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchReportDto {
    pub instance_id: String,
    pub version: String,
    pub java_major: u32,
    pub java_path: String,
    pub java_version: String,
    pub command: String,
    pub classpath_entries: usize,
    pub natives_dir: String,
    pub started: bool,
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub log_file: Option<String>,
}

// ---- mods -------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModHitDto {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub follows: u64,
    pub categories: Vec<String>,
    pub author: Option<String>,
    pub latest_version: Option<String>,
    /// Newest version id for the active profile's game version + loader.
    pub version_id: Option<String>,
    pub version_number: Option<String>,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModSearchResult {
    pub hits: Vec<ModHitDto>,
    pub total_hits: u64,
    pub offset: u32,
    pub limit: u32,
    /// The profile the list is scoped to: the UI shows these so it can never imply
    /// it is browsing a different version or loader than the one it installs into.
    pub game_version: String,
    pub loader: String,
    pub instance_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModSearchRequest {
    pub query: String,
    pub category: Option<String>,
    pub sort: Option<String>,
    pub offset: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledModDto {
    pub id: String,
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub file_name: String,
    pub source: String,
    pub enabled: bool,
    pub installed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallReportDto {
    pub project_id: String,
    pub file_name: String,
    pub version_number: String,
    pub sha1: String,
    pub bytes: u64,
    pub instance_id: String,
    /// Required dependencies that were not installed, with the reason.
    pub unmet: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModUpdateDto {
    pub project_id: String,
    pub file_name: String,
    pub installed_version_id: Option<String>,
    pub latest_version_id: String,
    pub latest_version_number: String,
}
