use std::fmt;

/// Every fallible operation in the launcher returns this.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    Http { url: String, status: Option<u16>, detail: String },
    HashMismatch { path: String, expected: String, actual: String },
    Db(rusqlite::Error),
    Zip(String),
    NotFound(String),
    Invalid(String),
    Unsupported(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "io error: {e}"),
            Error::Json(e) => write!(f, "json error: {e}"),
            Error::Http { url, status, detail } => match status {
                Some(s) => write!(f, "http {s} for {url}: {detail}"),
                None => write!(f, "http request to {url} failed: {detail}"),
            },
            Error::HashMismatch { path, expected, actual } => {
                write!(f, "hash mismatch for {path}: expected {expected}, got {actual}")
            }
            Error::Db(e) => write!(f, "database error: {e}"),
            Error::Zip(m) => write!(f, "archive error: {m}"),
            Error::NotFound(m) => write!(f, "not found: {m}"),
            Error::Invalid(m) => write!(f, "invalid input: {m}"),
            Error::Unsupported(m) => write!(f, "unsupported: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self { Error::Io(e) }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self { Error::Json(e) }
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self { Error::Db(e) }
}
impl From<zip::result::ZipError> for Error {
    fn from(e: zip::result::ZipError) -> Self { Error::Zip(e.to_string()) }
}
