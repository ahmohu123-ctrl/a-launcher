# Vertex (working name)

A Minecraft Java launcher built from zero: Rust core, Tauri 2 shell, React + TypeScript
UI, SQLite for local state. The in-game Fabric client is a separate product in `mod/`.

The name is a placeholder; Ahmed picks the real one.

## Build

```
cargo test            # core + command layer, no window needed
cargo build -p vapp --features desktop   # needs GTK/WebKit (Windows, macOS, or Linux with webkit2gtk-4.1)
cd ui && npm install && npm run build
```

## Documents

- `docs/01-architecture.md` ... `docs/08-testing.md` - the eight planning artefacts
- `docs/DEVLOG.md` - what changed, when
- `docs/FEATURES.md` - what actually works, with evidence
