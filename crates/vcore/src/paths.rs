use std::path::{Path, PathBuf};
use crate::error::Result;

/// Where everything lives on disk. One struct so no module invents its own layout.
#[derive(Debug, Clone)]
pub struct Paths {
    root: PathBuf,
}

pub const ENV_OVERRIDE: &str = "VERTEX_DATA_DIR";

impl Paths {
    /// Production layout: OS app-data dir. `VERTEX_DATA_DIR` overrides it (tests, portable mode).
    pub fn resolve() -> Result<Paths> {
        if let Ok(p) = std::env::var(ENV_OVERRIDE) {
            if !p.trim().is_empty() {
                return Ok(Paths::new(PathBuf::from(p)));
            }
        }
        let root = if cfg!(target_os = "windows") {
            let base = std::env::var("APPDATA")
                .map_err(|_| crate::error::Error::Invalid("APPDATA is not set".into()))?;
            PathBuf::from(base).join("Vertex")
        } else if cfg!(target_os = "macos") {
            let home = std::env::var("HOME")
                .map_err(|_| crate::error::Error::Invalid("HOME is not set".into()))?;
            PathBuf::from(home).join("Library/Application Support/Vertex")
        } else {
            let base = std::env::var("XDG_DATA_HOME").ok().filter(|s| !s.trim().is_empty())
                .or_else(|| std::env::var("HOME").ok().map(|h| format!("{h}/.local/share")))
                .ok_or_else(|| crate::error::Error::Invalid("neither XDG_DATA_HOME nor HOME is set".into()))?;
            PathBuf::from(base).join("vertex")
        };
        Ok(Paths::new(root))
    }

    pub fn new(root: impl Into<PathBuf>) -> Paths {
        Paths { root: root.into() }
    }

    pub fn root(&self) -> &Path { &self.root }
    pub fn db_file(&self) -> PathBuf { self.root.join("vertex.db") }
    pub fn settings_file(&self) -> PathBuf { self.root.join("settings.json") }
    pub fn versions_dir(&self) -> PathBuf { self.root.join("versions") }
    pub fn libraries_dir(&self) -> PathBuf { self.root.join("libraries") }
    pub fn assets_dir(&self) -> PathBuf { self.root.join("assets") }
    pub fn assets_indexes_dir(&self) -> PathBuf { self.assets_dir().join("indexes") }
    pub fn assets_objects_dir(&self) -> PathBuf { self.assets_dir().join("objects") }
    pub fn java_dir(&self) -> PathBuf { self.root.join("java") }
    pub fn instances_dir(&self) -> PathBuf { self.root.join("instances") }
    pub fn logs_dir(&self) -> PathBuf { self.root.join("logs") }
    pub fn cache_dir(&self) -> PathBuf { self.root.join("cache") }
    pub fn tmp_dir(&self) -> PathBuf { self.root.join("tmp") }

    /// Creates the whole tree. Idempotent.
    pub fn ensure(&self) -> Result<()> {
        for d in [
            self.root.clone(), self.versions_dir(), self.libraries_dir(),
            self.assets_indexes_dir(), self.assets_objects_dir(), self.java_dir(),
            self.instances_dir(), self.logs_dir(), self.cache_dir(), self.tmp_dir(),
        ] {
            std::fs::create_dir_all(&d)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_stable() {
        let p = Paths::new("/data");
        assert_eq!(p.db_file(), PathBuf::from("/data/vertex.db"));
        assert_eq!(p.assets_objects_dir(), PathBuf::from("/data/assets/objects"));
        assert_eq!(p.instances_dir(), PathBuf::from("/data/instances"));
    }

    #[test]
    fn ensure_creates_tree() {
        let dir = std::env::temp_dir().join(format!("vertex-paths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = Paths::new(&dir);
        p.ensure().unwrap();
        assert!(p.assets_objects_dir().is_dir());
        assert!(p.tmp_dir().is_dir());
        std::fs::remove_dir_all(&dir).ok();
    }
}
