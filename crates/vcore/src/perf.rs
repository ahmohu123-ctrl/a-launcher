use serde::{Deserialize, Serialize};

/// The three profiles Ahmed asked for. These only describe JVM/allocation policy;
/// in-game render settings are the mod's business, not the launcher's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerfProfile { LowEnd, Balanced, HighPerformance }

impl Default for PerfProfile {
    fn default() -> Self { PerfProfile::Balanced }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PerfSpec {
    pub label: &'static str,
    pub description: &'static str,
    pub default_memory_mb: u32,
    pub jvm_args: &'static [&'static str],
}

impl PerfProfile {
    pub fn spec(self) -> PerfSpec {
        match self {
            // Serial GC on a 2-core laptop: lowest overhead and smallest footprint.
            PerfProfile::LowEnd => PerfSpec {
                label: "Low-end",
                description: "For 4-8 GB RAM machines and integrated graphics.",
                default_memory_mb: 2048,
                jvm_args: &[
                    "-XX:+UseSerialGC",
                    "-XX:MaxMetaspaceSize=256m",
                    "-XX:ReservedCodeCacheSize=96m",
                    "-XX:TieredStopAtLevel=1",
                    "-Xss1M",
                ],
            },
            // G1 with a short pause target: the usual good default for 4 GB heap.
            PerfProfile::Balanced => PerfSpec {
                label: "Balanced",
                description: "Default. G1 with a modest pause target.",
                default_memory_mb: 4096,
                jvm_args: &[
                    "-XX:+UseG1GC",
                    "-XX:MaxGCPauseMillis=50",
                    "-XX:G1HeapRegionSize=8M",
                    "-XX:MaxMetaspaceSize=512m",
                ],
            },
            PerfProfile::HighPerformance => PerfSpec {
                label: "High performance",
                description: "For 16 GB+ machines with a discrete GPU.",
                default_memory_mb: 6144,
                jvm_args: &[
                    "-XX:+UseG1GC",
                    "-XX:MaxGCPauseMillis=30",
                    "-XX:G1NewSizePercent=25",
                    "-XX:G1MaxNewSizePercent=45",
                    "-XX:MaxMetaspaceSize=768m",
                    "-XX:+AlwaysPreTouch",
                ],
            },
        }
    }

    /// Heap bounds as real JVM flags. Xms is kept at half of Xmx so startup does not
    /// immediately commit the whole heap on a low-RAM machine.
    pub fn heap_args(self, memory_mb: u32) -> Vec<String> {
        let max = memory_mb.max(512);
        let min = (max / 2).max(256);
        vec![format!("-Xms{min}M"), format!("-Xmx{max}M")]
    }

    pub fn all(self) -> [PerfProfile; 3] {
        [PerfProfile::LowEnd, PerfProfile::Balanced, PerfProfile::HighPerformance]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_args_never_commit_whole_heap_at_start() {
        let a = PerfProfile::LowEnd.heap_args(2048);
        assert_eq!(a, vec!["-Xms1024M".to_string(), "-Xmx2048M".to_string()]);
    }

    #[test]
    fn heap_floor_is_respected() {
        let a = PerfProfile::Balanced.heap_args(100);
        assert_eq!(a[1], "-Xmx512M");
        assert_eq!(a[0], "-Xms256M");
    }

    #[test]
    fn profiles_have_distinct_memory_and_flags() {
        let specs: Vec<PerfSpec> = PerfProfile::default().all().iter().map(|p| p.spec()).collect();
        assert_eq!(specs.len(), 3);
        assert!(specs[0].default_memory_mb < specs[1].default_memory_mb);
        assert!(specs[1].default_memory_mb < specs[2].default_memory_mb);
        assert!(specs[0].jvm_args.contains(&"-XX:+UseSerialGC"));
    }
}
