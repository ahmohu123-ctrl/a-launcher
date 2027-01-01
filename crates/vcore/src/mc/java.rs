use std::path::{Path, PathBuf};
use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct JavaRuntime {
    /// Path to the java executable, not the home.
    pub binary: PathBuf,
    pub major: u32,
    pub version: String,
    pub vendor: String,
    /// Where we learned it from, for the log: "release-file", "process", "override".
    pub source: String,
}

/// Reads `release` next to the binary (JDK 9+), which avoids spawning a JVM.
pub fn probe_home(home: &Path) -> Result<JavaRuntime> {
    let release = home.join("release");
    let text = std::fs::read_to_string(&release)
        .map_err(|e| Error::NotFound(format!("{}: {e}", release.display())))?;
    let version = find_property(&text, "JAVA_VERSION")
        .ok_or_else(|| Error::Invalid(format!("no JAVA_VERSION in {}", release.display())))?;
    let vendor = find_property(&text, "IMPLEMENTOR").unwrap_or_else(|| "unknown".into());
    let binary = if cfg!(target_os = "windows") { home.join("bin/java.exe") } else { home.join("bin/java") };
    if !binary.is_file() {
        return Err(Error::NotFound(format!("no java binary at {}", binary.display())));
    }
    Ok(JavaRuntime { binary, major: major_from_version(&version), version, vendor, source: "release-file".into() })
}

/// Asks the JVM itself. Slower (one process, ~100 ms) but works for any install.
pub fn probe_binary(binary: &Path) -> Result<JavaRuntime> {
    if !binary.is_file() {
        return Err(Error::NotFound(format!("no java binary at {}", binary.display())));
    }
    let out = std::process::Command::new(binary)
        .args(["-XshowSettings:properties", "-version"])
        .output()?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let version = find_property(&text, "java.version")
        .ok_or_else(|| Error::Invalid(format!("could not read java.version from {}", binary.display())))?;
    let vendor = find_property(&text, "java.vendor").unwrap_or_else(|| "unknown".into());
    Ok(JavaRuntime {
        binary: binary.to_path_buf(),
        major: major_from_version(&version),
        version,
        vendor,
        source: "process".into(),
    })
}

/// "25.0.1" -> 25, "1.8.0_412" -> 8, "21" -> 21.
pub fn major_from_version(version: &str) -> u32 {
    let v = version.trim();
    if let Some(rest) = v.strip_prefix("1.") {
        return rest.split(['.', '_', '-']).next().and_then(|s| s.parse().ok()).unwrap_or(0);
    }
    v.split(['.', '_', '-']).next().and_then(|s| s.parse().ok()).unwrap_or(0)
}

/// Java requirements are exact-or-newer within the same major line: 1.8.9 needs 8,
/// 26.4.1 needs 25, and a 25 runtime can also run a version that asked for 21.
pub fn satisfies(runtime: &JavaRuntime, required_major: u32) -> bool {
    runtime.major >= required_major && !(required_major == 8 && runtime.major > 8 && runtime.major < 9)
}

/// Picks the lowest-major runtime that satisfies the requirement, so we do not
/// launch an 8-requiring version on 25 by accident when 8 is installed.
pub fn choose(required_major: u32, candidates: &[JavaRuntime]) -> Option<JavaRuntime> {
    candidates
        .iter()
        .filter(|r| satisfies(r, required_major))
        .min_by_key(|r| r.major)
        .cloned()
}

/// Candidate java executables from a list of homes plus JAVA_HOME.
pub fn candidates(homes: &[PathBuf]) -> Vec<JavaRuntime> {
    let mut homes = homes.to_vec();
    if let Ok(home) = std::env::var("JAVA_HOME") {
        if !home.trim().is_empty() { homes.push(PathBuf::from(home)); }
    }
    let mut out = Vec::new();
    for home in homes {
        if let Ok(rt) = probe_home(&home) { out.push(rt); }
    }
    out
}

fn find_property(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(key) {
            let rest = rest.trim_start();
            if let Some(value) = rest.strip_prefix('=') {
                return Some(value.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_parsing_handles_legacy_and_modern() {
        assert_eq!(major_from_version("1.8.0_412"), 8);
        assert_eq!(major_from_version("25.0.1"), 25);
        assert_eq!(major_from_version("21"), 21);
        assert_eq!(major_from_version("17.0.9+9"), 17);
    }

    #[test]
    fn eight_requiring_version_accepts_eight_but_prefers_it() {
        let eight = JavaRuntime { binary: "/j8/bin/java".into(), major: 8, version: "1.8.0_412".into(), vendor: "x".into(), source: "t".into() };
        let twentyfive = JavaRuntime { binary: "/j25/bin/java".into(), major: 25, version: "25".into(), vendor: "x".into(), source: "t".into() };
        assert!(satisfies(&eight, 8));
        let picked = choose(8, &[twentyfive.clone(), eight.clone()]).unwrap();
        assert_eq!(picked.major, 8, "must prefer the matching major");
    }

    #[test]
    fn newer_requirement_rejects_older_runtime() {
        let eleven = JavaRuntime { binary: "/j11/bin/java".into(), major: 11, version: "11.0.30".into(), vendor: "x".into(), source: "t".into() };
        assert!(!satisfies(&eleven, 25));
        assert!(choose(25, &[eleven]).is_none());
    }

    #[test]
    fn property_parser_reads_release_file_format() {
        let text = "IMPLEMENTOR=\"Eclipse Adoptium\"\nJAVA_VERSION=\"25.0.1\"\nOS_ARCH=\"x86_64\"\n";
        assert_eq!(find_property(text, "JAVA_VERSION").as_deref(), Some("25.0.1"));
        assert_eq!(find_property(text, "IMPLEMENTOR").as_deref(), Some("Eclipse Adoptium"));
        assert_eq!(find_property(text, "NOPE"), None);
    }

    #[test]
    fn probes_a_real_jvm_on_this_machine_if_present() {
        let candidates = ["/usr/bin/java", "/usr/lib/jvm/default-java/bin/java"];
        let found = candidates.iter().map(Path::new).find(|p| p.is_file());
        match found {
            Some(bin) => {
                let rt = probe_binary(bin).expect("probe real jvm");
                assert!(rt.major >= 8, "unexpected major {}", rt.major);
                println!("probed {} -> major {} ({})", bin.display(), rt.major, rt.vendor);
            }
            None => println!("no jvm on this machine; skipped"),
        }
    }
}
