# Feature completion checklist

Legend: [x] implemented and tested | [~] partially | [ ] not started | [!] blocked

## Launcher core
- [x] Filesystem layout, temp-safe writes
- [x] Error model, no silent defaults
- [x] sha1 hashing and verification
- [x] HTTP client with timeouts and a real user agent
- [x] Parallel downloads, skip-if-valid, retry with backoff, progress callback
- [x] Version manifest (live-verified)
- [x] Rule engine (OS, arch, version, features)
- [x] Maven coordinate to path, classpath vs native classification
- [x] Argument expansion with placeholders and rule gating
- [x] Offline identity (uuid v3), username validation
- [x] Instance model with validation
- [x] Three performance profiles (heap + GC policy)
- [x] SQLite schema, migrations, instances/settings/mods CRUD
- [ ] Version JSON merge with `inheritsFrom`
- [ ] Asset index and object download
- [x] Java discovery, Mojang runtime provisioning (verified: java 25 for 26.4.1)
- [x] Launch plan and process spawn (verified to game init; crashes at graphics init
      in this container for lack of a video device)
- [ ] Microsoft sign-in
- [ ] Fabric loader install
- [ ] Modrinth install/enable/disable
- [ ] Mod dependency policy: verify each build for the exact game version + loader
      before installing; Fabric API is not pulled by default (its 0.170.1+26.4.1
      build is reported broken on 26.4.1)
- [ ] In-game client jar install (contract defined, implementation pending)

## Desktop app
- [x] Tauri boundary: DTOs, command layer, state (builds without the window)
- [x] Design tokens, measured layout constants, motion language with reduced-motion
- [x] Home screen components: sidebar nav, window controls, player menu, play bar,
      version selector, status line, tagline (all wired through one IPC adapter)
- [x] Built dist renders in headless Chrome at 1440x810 for visual comparison
- [~] Secondary screens (Mods, Profiles, Settings): real but minimal, not in the reference
- [x] `plan_launch` / `launch_instance` commands: resolve version (vanilla or Fabric profile),
      download what is missing, choose a Java that satisfies the version, build and spawn
- [~] Launch verified up to the Java gate: with no Java 25 installed the plan refuses
      with a named requirement (tested). A full launch to the main menu is untested.
- [ ] Tauri window verified on a real desktop (controls, drag region, resize)
- [ ] Installer and in-app update
