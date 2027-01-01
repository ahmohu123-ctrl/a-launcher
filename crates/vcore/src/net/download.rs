use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use crate::error::{Error, Result};
use crate::net::hash::{sha1_file, verify_file};
use crate::net::http::HttpClient;

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub url: String,
    pub dest: PathBuf,
    /// Expected sha1. When present it is enforced: a bad download is deleted and retried.
    pub sha1: Option<String>,
    /// Human label for progress UI (file name or artifact name).
    pub label: String,
}

#[derive(Debug, Default, Clone)]
pub struct DownloadSummary {
    pub downloaded: usize,
    pub skipped: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub completed: usize,
    pub total: usize,
    pub bytes: u64,
    pub label: String,
}

enum Outcome { Downloaded(u64), Skipped, Failed(Error) }

/// Parallel downloader. Bounded worker threads, hash-verified, resumable-by-skip,
/// retries transient failures with backoff. No async runtime needed.
pub struct Downloader {
    concurrency: usize,
    retries: usize,
}

impl Downloader {
    pub fn new(concurrency: usize) -> Downloader {
        Downloader { concurrency: concurrency.max(1), retries: 3 }
    }

    pub fn run<F>(&self, items: Vec<DownloadItem>, on_progress: F) -> Result<DownloadSummary>
    where
        F: Fn(&Progress) + Sync,
    {
        if items.is_empty() { return Ok(DownloadSummary::default()); }
        let total = items.len();
        let cursor = AtomicUsize::new(0);
        let outcomes: Mutex<Vec<Option<Outcome>>> = Mutex::new((0..total).map(|_| None).collect());
        let done = AtomicUsize::new(0);
        let bytes = std::sync::atomic::AtomicU64::new(0);
        let client = HttpClient::new();
        let workers = self.concurrency.min(total);

        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let idx = cursor.fetch_add(1, Ordering::SeqCst);
                    if idx >= total { break; }
                    let item = &items[idx];
                    let outcome = self.fetch_one(&client, item);
                    let mut slot = outcomes.lock().unwrap();
                    if let Outcome::Downloaded(b) = &outcome {
                        bytes.fetch_add(*b, Ordering::Relaxed);
                    }
                    if let Outcome::Skipped = &outcome {
                        if let Some(expected) = &item.sha1 {
                            let _ = expected; // counted below
                        }
                    }
                    slot[idx] = Some(outcome);
                    drop(slot);
                    let completed = done.fetch_add(1, Ordering::SeqCst) + 1;
                    on_progress(&Progress {
                        completed,
                        total,
                        bytes: bytes.load(Ordering::Relaxed),
                        label: item.label.clone(),
                    });
                });
            }
        });

        let mut summary = DownloadSummary::default();
        let mut first_error: Option<Error> = None;
        for outcome in outcomes.into_inner().unwrap().into_iter() {
            match outcome {
                Some(Outcome::Downloaded(b)) => { summary.downloaded += 1; summary.bytes += b; }
                Some(Outcome::Skipped) => { summary.skipped += 1; }
                Some(Outcome::Failed(e)) => { if first_error.is_none() { first_error = Some(e); } }
                None => {}
            }
        }
        if let Some(e) = first_error { return Err(e); }
        Ok(summary)
    }

    fn fetch_one(&self, client: &HttpClient, item: &DownloadItem) -> Outcome {
        if let Some(expected) = &item.sha1 {
            if verify_file(&item.dest, expected).unwrap_or(false) {
                return Outcome::Skipped;
            }
        } else if item.dest.is_file() {
            return Outcome::Skipped;
        }
        let mut last: Option<Error> = None;
        for attempt in 0..self.retries {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(150 * (1 << attempt)));
            }
            match client.download_to(&item.url, &item.dest) {
                Ok((written, actual)) => {
                    if let Some(expected) = &item.sha1 {
                        if !actual.eq_ignore_ascii_case(expected) {
                            std::fs::remove_file(&item.dest).ok();
                            last = Some(Error::HashMismatch {
                                path: item.dest.display().to_string(),
                                expected: expected.clone(),
                                actual,
                            });
                            continue;
                        }
                    }
                    return Outcome::Downloaded(written);
                }
                Err(e) => last = Some(e),
            }
        }
        Outcome::Failed(last.unwrap_or_else(|| Error::Invalid(format!("download failed: {}", item.url))))
    }

    /// Verifies an existing file list without downloading; returns the paths that are missing or corrupt.
    pub fn verify_all(items: &[DownloadItem]) -> Result<Vec<PathBuf>> {
        let mut bad = Vec::new();
        for item in items {
            let ok = match &item.sha1 {
                Some(expected) => verify_file(&item.dest, expected)?,
                None => item.dest.is_file(),
            };
            if !ok { bad.push(item.dest.clone()); }
        }
        Ok(bad)
    }

    pub fn hash_of(path: &std::path::Path) -> Result<String> { sha1_file(path) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_batch_is_a_no_op() {
        let s = Downloader::new(4).run(vec![], |_| {}).unwrap();
        assert_eq!(s.downloaded, 0);
        assert_eq!(s.skipped, 0);
    }

    #[test]
    fn existing_good_file_is_skipped_not_refetched() {
        let dir = std::env::temp_dir().join(format!("vertex-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("x.txt");
        std::fs::write(&f, b"abc").unwrap();
        let item = DownloadItem {
            url: "http://127.0.0.1:1/never".into(),
            dest: f.clone(),
            sha1: Some("a9993e364706816aba3e25717850c26c9cd0d89d".into()),
            label: "x".into(),
        };
        let s = Downloader::new(2).run(vec![item], |_| {}).unwrap();
        assert_eq!(s.skipped, 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn corrupt_file_is_reported_by_verify_all() {
        let dir = std::env::temp_dir().join(format!("vertex-dlv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("y.txt");
        std::fs::write(&f, b"wrong").unwrap();
        let items = vec![DownloadItem {
            url: "http://127.0.0.1:1/never".into(),
            dest: f.clone(),
            sha1: Some("a9993e364706816aba3e25717850c26c9cd0d89d".into()),
            label: "y".into(),
        }];
        let bad = Downloader::verify_all(&items).unwrap();
        assert_eq!(bad, vec![f]);
        std::fs::remove_dir_all(&dir).ok();
    }
}
