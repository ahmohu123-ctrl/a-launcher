# 4. Dependency strategy

Principle: every dependency is a maintenance cost and an attack surface. The launcher
needs HTTP, JSON, SQLite, hashing and zip. Nothing else is justified in the core.

## Rust core (`vcore`) - current

| Crate | Why | Alternative rejected |
| --- | --- | --- |
| `serde`, `serde_json` | Mojang/Modrinth JSON | hand-rolled parser: bug farm |
| `ureq` (+ rustls) | blocking HTTP, small, no async runtime | `reqwest`+`tokio`: ~3x compile time, runtime we do not need |
| `sha1` | Mojang hashes are sha1 | `ring`: larger surface |
| `md-5` | offline uuid derivation (Java's name->uuid) | none needed |
| `rusqlite` (bundled) | SQLite, no system dependency | `sqlx`: async runtime again |
| `zip` (deflate only) | natives extraction | system unzip: not portable |

Deliberately absent: `chrono` (25 lines of civil-date math in `util`), `uuid` (one
formatter), `tokio` (threads are enough for downloads), `regex` (rule matching needs
four shapes, documented in `mc::rules`), `directories` (platform dirs are six lines).

## Shell (`vapp`)

`tauri` 2 behind a `desktop` feature. That is the whole list.

## Frontend (`ui`)

`react`, `react-dom`, `typescript`, `vite`, `tailwindcss`, `framer-motion`,
`@tauri-apps/api`. No component library: the design system is ours, and shipping a
second one would fight it. No state library: one small store, because the app has
one window and a handful of screens.

## Update policy

Pinned by minor version, `Cargo.lock` committed. Every bump goes through the test
suite; a dependency that cannot be justified in the table above does not get added.
