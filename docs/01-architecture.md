# 1. Technical architecture

## Shape

Two independent products in one repo, joined by one contract:

```
Desktop launcher (Rust + Tauri 2 + React/TS)      In-game client (Java + Fabric)
  vcore  : all launcher logic, no UI       <--->   its own project and agent
  vapp   : Tauri shell + IPC commands              installed by the launcher as a jar
  ui     : React design system and screens
```

The launcher never implements in-game behaviour, and the mod never implements
launcher behaviour. The only thing that crosses is a jar file and the facts the
launcher needs to pick the right build of it: game version, loader, loader version.

## Layers (launcher)

```
React screens
   |  typed IPC (invoke)  -- one command per user action, no logic in the UI
vapp  (Tauri shell)
   |  state: Paths, Db, HttpClient
vcore (library crate, fully testable headless)
   |-- mc::manifest   Mojang version manifest
   |-- mc::version    version json -> resolved launch model (inheritance, rules, libraries)
   |-- mc::assets     asset index -> objects
   |-- mc::java       runtime discovery and provisioning
   |-- mc::launch     process model, arguments, environment
   |-- auth           offline identity, Microsoft OAuth device code
   |-- mods           Modrinth, jar install, enable/disable, dependency resolution
   |-- instance       profiles
   |-- db             SQLite (schema versioned, migrations forward-only)
   |-- net            HTTP + hash-verified parallel downloads
   |-- paths          one filesystem layout
   +-- perf           low-end / balanced / high-performance JVM policy
```

## Rules the code follows

1. `vcore` has no global state and no UI types. Every function takes what it needs.
2. One HTTP client, one downloader: no module does its own `ureq` call.
3. Every downloaded artifact is sha1-verified before it is used; a mismatch deletes
   the file and retries, then fails loudly. Nothing is "probably fine".
4. Every filesystem path comes from `Paths`. Tests point `Paths` at a temp dir.
5. Errors are a closed enum. Anything unverifiable returns `Err`, never a silent default.
6. The Tauri layer is a boundary: it converts IPC requests to `vcore` calls and back.
   No behaviour lives there, so all behaviour is testable without a window.
7. `desktop` is a cargo feature. Without GTK/WebKit the command layer still builds and
   tests; with it, the same functions are registered as Tauri commands.

## Launch pipeline (the one that has to be right)

```
instance (version, loader)
  -> manifest lookup                -> version json URL + sha1
  -> version json (+ inheritsFrom)  -> merged model
  -> rules evaluated for this OS    -> classpath, natives, JVM args, game args
  -> downloads: client jar, libraries, natives, asset objects, logging config
  -> natives unpacked into instances/<id>/natives/<version>
  -> asset index written, legacy assets mapped if the version needs it
  -> Java chosen: instance override > detected matching major > provisioned runtime
  -> process spawned with the profile's heap and GC flags, cwd = instance game dir
  -> exit code recorded in launches
```

Each arrow is a function with its own tests; the pipeline itself is one function that
takes a progress callback, so the UI shows real stages and not a fake bar.

## State ownership

- Disk is the source of truth for artifacts (hashes prove it).
- SQLite is the source of truth for profiles, installed mods, accounts, settings.
- Nothing is cached in memory across launches except the manifest, which is
  re-fetched when older than an hour.
