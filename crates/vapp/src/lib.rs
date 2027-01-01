//! Vertex desktop shell.
//!
//! The shell is deliberately thin: it holds state and translates IPC calls into
//! `vcore` calls. All logic lives in the core crate so it can be tested without a
//! window, and so the Tauri layer stays a boundary rather than a place where
//! behaviour hides.
//!
//! `desktop` feature off = the command layer compiles and is testable on a machine
//! with no GTK/WebKit. `desktop` on = the same commands are registered with Tauri.

pub mod commands;
pub mod dto;
pub mod state;

#[cfg(feature = "desktop")]
pub mod tauri_app;

pub use state::AppState;
