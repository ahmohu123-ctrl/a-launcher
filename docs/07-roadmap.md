# 7. Development roadmap

Each phase ends with something runnable and something measured. A phase is not done
because code exists; it is done when its checklist line is ticked with evidence.

## Phase 1 - first working launcher build (in progress)

- [x] Workspace, module boundaries, error model, paths, database with migrations
- [x] HTTP client, hash-verified parallel downloader
- [x] Version manifest, rules, library classification, argument expansion
- [x] Offline identity, instance model, performance profile model
- [ ] Version JSON merge (`inheritsFrom`), assets, Java selection, launch
- [ ] Tauri window + first screen: create profile, pick version, Play
- [ ] End-to-end: vanilla profile launches to the main menu on a real machine

## Phase 2 - mods

- [ ] Fabric loader install for a chosen game version
- [ ] Modrinth search, version match, install, enable/disable, dependency resolution
- [ ] Install the in-game client jar for the instance's version/loader

## Phase 3 - accounts, Java, real machine

- [ ] Microsoft device-code sign-in with an app registration the launcher owns
- [ ] Java runtime provisioning (Mojang runtime manifest)
- [ ] Saves and screenshots management, log viewer, crash summary
- [ ] Launch on his laptop, measured: cold start, memory, time to main menu

## Phase 4 - polish and delivery

- [ ] Installer (single .exe, removes old versions), in-app update
- [ ] Performance profiles measured before/after on his hardware
- [ ] UI polish against his reference photo, reduced-motion pass
