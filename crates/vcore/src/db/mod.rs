use std::path::Path;
use rusqlite::{params, Connection, OptionalExtension};
use crate::error::Result;
use crate::instance::{Instance, Loader};
use crate::mods::InstalledMod;
use crate::perf::PerfProfile;

const MIGRATIONS: &[&str] = &[
    // 001 - initial schema
    r#"
    CREATE TABLE accounts(
        id            TEXT PRIMARY KEY,
        kind          TEXT NOT NULL,
        username      TEXT NOT NULL,
        uuid          TEXT NOT NULL UNIQUE,
        skin_model    TEXT,
        created_at    TEXT NOT NULL,
        last_used_at  TEXT,
        secret        BLOB,
        expires_at    TEXT
    );

    CREATE TABLE instances(
        id             TEXT PRIMARY KEY,
        name           TEXT NOT NULL UNIQUE,
        game_version   TEXT NOT NULL,
        loader         TEXT NOT NULL,
        loader_version TEXT,
        java_path      TEXT,
        memory_mb      INTEGER NOT NULL,
        perf_profile   TEXT NOT NULL,
        created_at     TEXT NOT NULL,
        last_played_at TEXT
    );

    CREATE TABLE instance_mods(
        id           TEXT PRIMARY KEY,
        instance_id  TEXT NOT NULL REFERENCES instances(id) ON DELETE CASCADE,
        source       TEXT NOT NULL,
        project_id   TEXT,
        version_id   TEXT,
        file_name    TEXT NOT NULL,
        sha1         TEXT,
        enabled      INTEGER NOT NULL DEFAULT 1,
        installed_at TEXT NOT NULL,
        UNIQUE(instance_id, file_name)
    );

    CREATE TABLE settings(
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );

    CREATE TABLE launches(
        id          TEXT PRIMARY KEY,
        instance_id TEXT NOT NULL,
        started_at  TEXT NOT NULL,
        ended_at    TEXT,
        exit_code   INTEGER,
        outcome     TEXT
    );

    CREATE INDEX idx_instance_mods_instance ON instance_mods(instance_id);
    CREATE INDEX idx_launches_instance ON launches(instance_id, started_at DESC);
    "#,
];

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open(path: &Path) -> Result<Db> {
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        Db::from_connection(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Db> {
        Db::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Db> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        let db = Db { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
        )?;
        let applied: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(version), 0) FROM schema_migrations", [], |r| r.get(0))?;
        for (idx, sql) in MIGRATIONS.iter().enumerate() {
            let version = idx as i64 + 1;
            if version <= applied { continue; }
            self.conn.execute_batch(&format!("BEGIN; {sql} COMMIT;"))?;
            self.conn.execute(
                "INSERT INTO schema_migrations(version, applied_at) VALUES (?1, ?2)",
                params![version, crate::util::now_rfc3339()],
            )?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64> {
        Ok(self.conn.query_row("SELECT COALESCE(MAX(version),0) FROM schema_migrations", [], |r| r.get(0))?)
    }

    // ---- settings ----
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self.conn
            .query_row("SELECT value FROM settings WHERE key = ?1", params![key], |r| r.get(0))
            .optional()?)
    }

    // ---- instances ----
    pub fn insert_instance(&self, i: &Instance) -> Result<()> {
        i.validate()?;
        self.conn.execute(
            "INSERT INTO instances(id, name, game_version, loader, loader_version, java_path,
                                   memory_mb, perf_profile, created_at, last_played_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                i.id, i.name, i.game_version, i.loader.as_str(), i.loader_version, i.java_path,
                i.memory_mb as i64, perf_key(i.perf_profile), i.created_at, i.last_played_at
            ],
        )?;
        Ok(())
    }

    pub fn instance(&self, id: &str) -> Result<Option<Instance>> {
        Ok(self.conn
            .query_row(
                "SELECT id, name, game_version, loader, loader_version, java_path,
                        memory_mb, perf_profile, created_at, last_played_at
                 FROM instances WHERE id = ?1",
                params![id],
                row_to_instance,
            )
            .optional()?)
    }

    pub fn instances(&self) -> Result<Vec<Instance>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, game_version, loader, loader_version, java_path,
                    memory_mb, perf_profile, created_at, last_played_at
             FROM instances ORDER BY COALESCE(last_played_at, created_at) DESC",
        )?;
        let rows = stmt.query_map([], row_to_instance)?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn update_instance(&self, i: &Instance) -> Result<()> {
        i.validate()?;
        let n = self.conn.execute(
            "UPDATE instances SET name=?2, game_version=?3, loader=?4, loader_version=?5,
                    java_path=?6, memory_mb=?7, perf_profile=?8, last_played_at=?9
             WHERE id=?1",
            params![
                i.id, i.name, i.game_version, i.loader.as_str(), i.loader_version, i.java_path,
                i.memory_mb as i64, perf_key(i.perf_profile), i.last_played_at
            ],
        )?;
        if n == 0 { return Err(crate::error::Error::NotFound(format!("instance {}", i.id))); }
        Ok(())
    }

    pub fn delete_instance(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM instances WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn mark_played(&self, id: &str, at: &str) -> Result<()> {
        self.conn.execute("UPDATE instances SET last_played_at = ?2 WHERE id = ?1", params![id, at])?;
        Ok(())
    }

    // ---- mods ----
    pub fn add_mod(&self, m: &InstalledMod) -> Result<()> {
        self.conn.execute(
            "INSERT INTO instance_mods(id, instance_id, source, project_id, version_id,
                                       file_name, sha1, enabled, installed_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                m.id, m.instance_id, m.source, m.project_id, m.version_id,
                m.file_name, m.sha1, m.enabled as i64, m.installed_at
            ],
        )?;
        Ok(())
    }

    pub fn mods(&self, instance_id: &str) -> Result<Vec<InstalledMod>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, instance_id, source, project_id, version_id, file_name, sha1, enabled, installed_at
             FROM instance_mods WHERE instance_id = ?1 ORDER BY file_name",
        )?;
        let rows = stmt.query_map(params![instance_id], |r| {
            Ok(InstalledMod {
                id: r.get(0)?,
                instance_id: r.get(1)?,
                source: r.get(2)?,
                project_id: r.get(3)?,
                version_id: r.get(4)?,
                file_name: r.get(5)?,
                sha1: r.get(6)?,
                enabled: r.get::<_, i64>(7)? != 0,
                installed_at: r.get(8)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn set_mod_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE instance_mods SET enabled = ?2 WHERE id = ?1",
            params![id, enabled as i64],
        )?;
        if n == 0 { return Err(crate::error::Error::NotFound(format!("mod {id}"))); }
        Ok(())
    }

    pub fn remove_mod(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM instance_mods WHERE id = ?1", params![id])?;
        Ok(())
    }
}

fn perf_key(p: PerfProfile) -> &'static str {
    match p {
        PerfProfile::LowEnd => "low_end",
        PerfProfile::Balanced => "balanced",
        PerfProfile::HighPerformance => "high_performance",
    }
}

fn perf_from_key(s: &str) -> PerfProfile {
    match s {
        "low_end" => PerfProfile::LowEnd,
        "high_performance" => PerfProfile::HighPerformance,
        _ => PerfProfile::Balanced,
    }
}

fn row_to_instance(r: &rusqlite::Row<'_>) -> rusqlite::Result<Instance> {
    let loader: String = r.get(3)?;
    let perf: String = r.get(7)?;
    Ok(Instance {
        id: r.get(0)?,
        name: r.get(1)?,
        game_version: r.get(2)?,
        loader: Loader::parse(&loader).unwrap_or(Loader::Vanilla),
        loader_version: r.get(4)?,
        java_path: r.get(5)?,
        memory_mb: r.get::<_, i64>(6)? as u32,
        perf_profile: perf_from_key(&perf),
        created_at: r.get(8)?,
        last_played_at: r.get(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Instance {
        let mut i = Instance::new("inst-1", "Survival", "26.4.1", Loader::Fabric);
        i.loader_version = Some("0.17.2".into());
        i
    }

    #[test]
    fn migrations_apply_once() {
        let db = Db::in_memory().unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len() as i64);
    }

    #[test]
    fn instance_roundtrip() {
        let db = Db::in_memory().unwrap();
        let i = sample();
        db.insert_instance(&i).unwrap();
        let got = db.instance("inst-1").unwrap().unwrap();
        assert_eq!(got, i);
    }

    #[test]
    fn duplicate_name_is_rejected() {
        let db = Db::in_memory().unwrap();
        db.insert_instance(&sample()).unwrap();
        let mut dup = sample();
        dup.id = "inst-2".into();
        assert!(db.insert_instance(&dup).is_err());
    }

    #[test]
    fn update_and_delete() {
        let db = Db::in_memory().unwrap();
        let mut i = sample();
        db.insert_instance(&i).unwrap();
        i.name = "Survival 2".into();
        i.memory_mb = 6144;
        i.perf_profile = PerfProfile::HighPerformance;
        db.update_instance(&i).unwrap();
        let got = db.instance("inst-1").unwrap().unwrap();
        assert_eq!(got.name, "Survival 2");
        assert_eq!(got.perf_profile, PerfProfile::HighPerformance);
        db.delete_instance("inst-1").unwrap();
        assert!(db.instance("inst-1").unwrap().is_none());
    }

    #[test]
    fn settings_upsert() {
        let db = Db::in_memory().unwrap();
        assert_eq!(db.get_setting("lang").unwrap(), None);
        db.set_setting("lang", "en").unwrap();
        db.set_setting("lang", "ar").unwrap();
        assert_eq!(db.get_setting("lang").unwrap().as_deref(), Some("ar"));
    }

    #[test]
    fn mods_are_scoped_to_instance() {
        let db = Db::in_memory().unwrap();
        db.insert_instance(&sample()).unwrap();
        let m = InstalledMod {
            id: "m1".into(), instance_id: "inst-1".into(), source: "modrinth".into(),
            project_id: Some("P".into()), version_id: Some("V".into()),
            file_name: "sodium.jar".into(), sha1: None, enabled: true,
            installed_at: "2027-01-01T00:00:00Z".into(),
        };
        db.add_mod(&m).unwrap();
        assert_eq!(db.mods("inst-1").unwrap().len(), 1);
        assert_eq!(db.mods("other").unwrap().len(), 0);
        db.set_mod_enabled("m1", false).unwrap();
        assert!(!db.mods("inst-1").unwrap()[0].enabled);
    }

    #[test]
    fn deleting_instance_cascades_mods() {
        let db = Db::in_memory().unwrap();
        db.insert_instance(&sample()).unwrap();
        db.add_mod(&InstalledMod {
            id: "m1".into(), instance_id: "inst-1".into(), source: "local".into(),
            project_id: None, version_id: None, file_name: "x.jar".into(), sha1: None,
            enabled: true, installed_at: "2027-01-01T00:00:00Z".into(),
        }).unwrap();
        db.delete_instance("inst-1").unwrap();
        assert_eq!(db.mods("inst-1").unwrap().len(), 0);
    }
}
