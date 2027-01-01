//! Vertex launcher core.
//!
//! Rules this crate lives by:
//! - No UI, no Tauri, no global state: everything takes its dependencies as arguments.
//! - Every network call goes through `net::HttpClient`; every download is hash-verified.
//! - Every filesystem location comes from `Paths`; nothing invents its own layout.
//! - Anything that cannot be verified is returned as an error, never as a success.

pub mod auth;
pub mod db;
pub mod error;
pub mod instance;
pub mod mc;
pub mod mods;
pub mod net;
pub mod paths;
pub mod perf;
pub mod util;

pub use error::{Error, Result};
pub use instance::{Instance, Loader};
pub use paths::Paths;
