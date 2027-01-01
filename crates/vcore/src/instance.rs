use serde::{Deserialize, Serialize};
use crate::perf::PerfProfile;

/// Which mod loader a profile runs. Only loaders we can actually install and launch
/// are listed; Forge/NeoForge are added when their installer work lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Loader { Vanilla, Fabric }

impl Loader {
    pub fn as_str(self) -> &'static str {
        match self { Loader::Vanilla => "vanilla", Loader::Fabric => "fabric" }
    }
    pub fn parse(s: &str) -> Option<Loader> {
        match s { "vanilla" => Some(Loader::Vanilla), "fabric" => Some(Loader::Fabric), _ => None }
    }
}

/// One playable profile. Its game directory is instances/<id>/.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub loader: Loader,
    pub loader_version: Option<String>,
    pub java_path: Option<String>,
    pub memory_mb: u32,
    pub perf_profile: PerfProfile,
    pub created_at: String,
    pub last_played_at: Option<String>,
}

impl Instance {
    pub fn new(id: impl Into<String>, name: impl Into<String>, game_version: impl Into<String>, loader: Loader) -> Instance {
        let perf = PerfProfile::default();
        Instance {
            id: id.into(),
            name: name.into(),
            game_version: game_version.into(),
            loader,
            loader_version: None,
            java_path: None,
            memory_mb: perf.spec().default_memory_mb,
            perf_profile: perf,
            created_at: crate::util::now_rfc3339(),
            last_played_at: None,
        }
    }

    pub fn validate(&self) -> crate::error::Result<()> {
        if self.name.trim().is_empty() {
            return Err(crate::error::Error::Invalid("instance name is empty".into()));
        }
        if self.game_version.trim().is_empty() {
            return Err(crate::error::Error::Invalid("game version is empty".into()));
        }
        if self.loader == Loader::Fabric && self.loader_version.as_deref().unwrap_or("").trim().is_empty() {
            return Err(crate::error::Error::Invalid("fabric profile needs a loader version".into()));
        }
        if !(512..=32768).contains(&self.memory_mb) {
            return Err(crate::error::Error::Invalid("memory must be between 512 and 32768 MB".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_instance_uses_balanced_defaults() {
        let i = Instance::new("i1", "My world", "26.4.1", Loader::Vanilla);
        assert_eq!(i.memory_mb, 4096);
        assert_eq!(i.perf_profile, PerfProfile::Balanced);
        assert!(i.validate().is_ok());
    }

    #[test]
    fn fabric_requires_loader_version() {
        let mut i = Instance::new("i2", "Fabric one", "26.4.1", Loader::Fabric);
        assert!(i.validate().is_err());
        i.loader_version = Some("0.17.2".into());
        assert!(i.validate().is_ok());
    }

    #[test]
    fn loader_string_roundtrip() {
        assert_eq!(Loader::parse("fabric"), Some(Loader::Fabric));
        assert_eq!(Loader::parse("forge"), None);
        assert_eq!(Loader::Fabric.as_str(), "fabric");
    }
}
