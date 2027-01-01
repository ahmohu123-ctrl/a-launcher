# 2. Directory structure

```
vertex/
  Cargo.toml                 workspace: vcore (logic) + vapp (shell)
  crates/
    vcore/
      src/
        lib.rs               crate rules, re-exports
        error.rs             one error enum, no panics on user input
        paths.rs             single filesystem layout
        util.rs              time formatting (no chrono)
        perf.rs              three performance profiles -> JVM policy
        instance.rs          profile model + validation
        mods.rs              installed-mod model, enable/disable naming
        auth/offline.rs      offline identity (uuid v3 from name)
        db/mod.rs            SQLite, forward-only migrations, typed access
        net/{http,download,hash}.rs
        mc/{manifest,version,rules,library,args,assets,java,launch}.rs
      tests/live_mojang.rs   real-endpoint tests, #[ignore] by default
    vapp/
      src/{lib,state,dto,commands,tauri_app,main}.rs
  ui/                        React + TypeScript + Tailwind + Framer Motion
    src/{design,components,screens,ipc}/
  mod/                       Fabric client mod (separate product, own agent)
  docs/                      the eight planning artefacts + devlog + feature checklist
```

## On-disk layout the app owns (per user)

```
%APPDATA%/Vertex            (Windows)      ~/.local/share/vertex   (Linux)
  vertex.db                 profiles, mods, accounts, settings
  versions/                 version jsons and client jars
  libraries/                maven tree, hash-verified
  assets/{indexes,objects}  asset index and objects/xx/<sha1>
  java/                     provisioned runtimes
  instances/<id>/           .minecraft of that profile: mods/, saves/, screenshots/, options.txt
  logs/                     launcher log + latest game log
  cache/ tmp/
```

Instance dirs are real `.minecraft` layouts, so a profile can be opened by any other
launcher and nothing is trapped in our format.
