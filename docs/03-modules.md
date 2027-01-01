# 3. Module responsibilities

| Module | Owns | Must not |
| --- | --- | --- |
| `paths` | Every path the app writes | Decide content |
| `net::http` | Timeouts, user agent, JSON fetch, atomic file download | Retry policy, hashing decisions |
| `net::download` | Worker pool, skip-if-valid, sha1 enforcement, retries, progress | Choose what to download |
| `net::hash` | sha1 of bytes/files, verification | Interpret results |
| `mc::manifest` | Mojang version manifest, release list | Pick a version for the user |
| `mc::version` | Version JSON, `inheritsFrom` merge, resolved model | Download anything |
| `mc::rules` | Rule evaluation (OS, arch, version, features) | Know about libraries |
| `mc::library` | Maven coordinates, classpath vs native classification | Unpack jars |
| `mc::args` | Argument list expansion and placeholder substitution | Invent arguments |
| `mc::assets` | Asset index, object paths, legacy virtual mapping | Download assets |
| `mc::java` | Find or provision a runtime matching the version's requirement | Choose heap size |
| `mc::launch` | Build and spawn the process, capture exit | UI concerns |
| `auth::offline` | Username validation, uuid derivation | Store tokens |
| `auth::microsoft` | Device-code OAuth, token refresh, Xbox/XBL chain | Decide which account is active |
| `mods` | Modrinth search/versions, jar placement, enable/disable, dependencies | Change mod config files |
| `instance` | Profile model and validation | Persistence |
| `db` | Schema, migrations, typed queries | Business rules (validation lives in models) |
| `perf` | Three profiles: heap bounds and GC policy | Claim FPS gains |
| `vapp::commands` | IPC surface: one function per user action | Hide logic that core should own |
| `ui` | Design system, screens, motion | Talk to the network or disk |

## The launcher <-> mod contract

The launcher's whole responsibility toward the in-game client:

1. Install the mod jar into `instances/<id>/mods/`, choosing the build that matches the
   instance's `game_version` + `loader` + `loader_version`, from the mod project's
   release matrix. If no build matches, it says so and installs nothing.
2. Record what it installed (project, version id, file name, sha1) so it can update or
   remove exactly that file.
3. Enable/disable by renaming to `<name>.jar.disabled`, never by deleting.
4. Pass nothing else. The mod's config lives in the instance's `config/` and is the
   mod's to read and write; the launcher never edits it, and the mod never reads the
   launcher's database.
