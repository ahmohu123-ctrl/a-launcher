pub mod modrinth;

use serde::{Deserialize, Serialize};

/// A mod file the launcher put into a profile, and what we know about where it came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstalledMod {
    pub id: String,
    pub instance_id: String,
    /// "modrinth" for a downloaded project, "local" for a file the user added.
    pub source: String,
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub file_name: String,
    pub sha1: Option<String>,
    pub enabled: bool,
    pub installed_at: String,
}

impl InstalledMod {
    /// Disabling is a rename, not a delete: the bytes stay so re-enabling is instant.
    pub fn disabled_name(file_name: &str) -> String { format!("{file_name}.disabled") }

    pub fn target_file_name(&self) -> String {
        if self.enabled { self.file_name.clone() } else { InstalledMod::disabled_name(&self.file_name) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_files_keep_the_jar_name_inside() {
        assert_eq!(InstalledMod::disabled_name("sodium.jar"), "sodium.jar.disabled");
    }

    #[test]
    fn target_name_follows_enabled_flag() {
        let mut m = InstalledMod {
            id: "m1".into(), instance_id: "i1".into(), source: "modrinth".into(),
            project_id: Some("AANobbMI".into()), version_id: Some("v1".into()),
            file_name: "sodium.jar".into(), sha1: None, enabled: true,
            installed_at: "2027-01-01T00:00:00Z".into(),
        };
        assert_eq!(m.target_file_name(), "sodium.jar");
        m.enabled = false;
        assert_eq!(m.target_file_name(), "sodium.jar.disabled");
    }
}
