# A Launcher

A Minecraft Java launcher written from zero: a Rust core, a Tauri 2 shell, a React +
TypeScript UI, and SQLite for local state. It reads Mojang's own version manifest, installs
the game files, the Java runtime and Fabric itself, and starts the game.

Status: early, and built in the open. Installing the game, the Java runtime and mods from
Modrinth works and is covered by tests; launching Minecraft through the window is still being
finished. `docs/FEATURES.md` lists what works with the evidence for it, and `docs/DEVLOG.md`
is the running log.

## Build

```
cargo test                                  # core + command layer, no window needed
cargo build -p vapp --features desktop      # needs GTK/WebKit (Windows, macOS, or Linux with webkit2gtk-4.1)
cd ui && npm install && npm run build
```

The Windows installer is built on a Windows runner: see [BUILD-WINDOWS.md](BUILD-WINDOWS.md).

## Documents

- `docs/01-architecture.md` ... `docs/08-testing.md` - architecture, directory structure,
  modules, dependencies, design system, Minecraft integration, roadmap, testing
- `docs/FEATURES.md` - what actually works, with the evidence
- `docs/DEVLOG.md` - what changed, when

## Licence

MIT. See [LICENSE](LICENSE).
