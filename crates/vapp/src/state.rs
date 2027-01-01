use std::sync::{Mutex, MutexGuard};
use vcore::db::Db;
use vcore::net::HttpClient;
use vcore::paths::Paths;
use vcore::Result;

/// Process-wide state. Held by Tauri as managed state; constructed directly in tests.
pub struct AppState {
    pub paths: Paths,
    db: Mutex<Db>,
    http: HttpClient,
}

impl AppState {
    pub fn new(paths: Paths) -> Result<AppState> {
        paths.ensure()?;
        let db = Db::open(&paths.db_file())?;
        Ok(AppState { paths, db: Mutex::new(db), http: HttpClient::new() })
    }

    pub fn with_db(paths: Paths, db: Db) -> AppState {
        AppState { paths, db: Mutex::new(db), http: HttpClient::new() }
    }

    pub fn db(&self) -> MutexGuard<'_, Db> { self.db.lock().unwrap_or_else(|e| e.into_inner()) }

    pub fn http(&self) -> &HttpClient { &self.http }
}
