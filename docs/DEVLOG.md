# Development log

## 2027-01-01

- Project initialised from zero in `/workspace/vertex`. Nothing from ApexLauncher,
  ApexClient or AClient was read or copied; the only prior art consulted is memory of
  product preferences, not code.
- Workspace split into `vcore` (all logic) and `vapp` (Tauri boundary) so the whole
  launcher is testable without a window.
- Implemented and unit-tested: paths, error model, sha1 hashing, HTTP client,
  parallel hash-verified downloader, rule engine, maven/library classification,
  argument expansion, version manifest, offline identity, instance model,
  performance profiles, SQLite schema with forward-only migrations, mod model,
  IPC command layer with DTOs.
- Live verification against Mojang: manifest parsed (936 versions, 105 releases,
  latest 26.4.1), version JSON downloaded and sha1-verified (48,274 bytes, 115
  libraries).
- 52 unit tests + 2 live tests passing.
- Environment limits recorded: no GTK/WebKit here, so the Tauri window cannot be
  compiled in this container (the shell crate builds without its `desktop` feature);
  no JDK 21, so no in-game launch test yet. Both need a Windows machine.

## 2027-01-01, later

- Reference arrived (39127 master, 39128 environment-only, 1672x941). Measured every
  anchor from the master numerically: sidebar panel x 0..99 / y 215..941, nav icon
  centres y 263.5/341/418.5/495 at x 55, active bar x 0..6 y 232..298, logo 51..103 x
  31..74, wordmark cap 14px from x 136, window glyphs y 35 at x 1502/1563/1625, avatar
  circle 50px at 1565,100, play button 629..972 x 750..850, version chip 992..1147,
  status dot 138,854. Scaled by 1440/1672 into a 1440x810 design space; the numbers live
  in ui/src/design/layout.ts with their measurement basis.
- Built the frontend: real components (Stage, Background, Logo, Wordmark, Sidebar,
  WindowControls, PlayerChip, PlayBar, StatusLine, Tagline, Toast) over one IPC adapter
  with a Tauri implementation and a fixture implementation for browser review.
- 39128 shipped as the environment asset (ui/public/bg/launcher-bg.jpg); no screenshot
  is used as a background.
- Rendered the built dist in headless Chrome at 1440x810 and compared against the master:
  sidebar bar, nav icons, play/chip rectangles and status dot land within 1-3px. Logo
  shape and wordmark size are still approximations and are the known open differences.
- Known not-real yet: the Play button calls `launch_instance`, which the Rust shell does
  not expose yet, so pressing it in the app reports a missing command. Window controls are
  wired to the Tauri window API but have not been run in a window.

- Wired the launch path into the shell: `plan_launch` (resolve + build arguments, no
  downloads, no process) and `launch_instance` (prepare artifacts, pick a Java that
  satisfies the version's requirement, spawn, record the exit). Fabric profiles are
  fetched from meta.fabricmc.net and saved as a version JSON that inherits vanilla.
  Verified: with only Java 11 on this machine, planning 26.4.1 refuses with "needs java
  25" instead of launching on the wrong runtime. A full launch to the main menu is still
  untested here: no Java 25, no display. 80 tests passing.

### UI correction passes (same day, after the reference arrived)

Three passes against measured feedback from the reviewer, all measured in a UI-only
render (background hidden) so the scene cannot pollute the masks:
- sidebar panel top 185 -> 150 and opacity halved (a veil, not a column), now inset at
  x8 with a 10px radius on all corners and a 1px border
- logo rebuilt from a hairline outline to solid filled geometry with a bottom notch and
  a dark-to-bright green gradient: footprint 46..84 x 28..62 (target 46..85 x 28..63)
- wordmark 117..281 x 38..50 (target 117..279 x 38..50)
- avatar replaced with a real 8x8 pixel Steve face in a thin ring, 62x61 at (1345.5, 92)
- puzzle and folder icons made solid, home and gear left as outlines
- tagline 1170..1401 (target 1180..1401)
Known remaining deltas: the logo carries ~14% more lit pixels than the reference (443 vs
389) and the home glyph is lighter than its reference counterpart (284 vs 355). Both are
queued, neither is claimed as matched. The logo is still my silhouette; his own asset
replaces it when he sends one.

- Logo replaced with his own asset: `ui/public/brand/logo-a-screen.png` drawn with
  `mix-blend-mode: screen`, because the art is additive glow on black and ordinary
  alpha compositing halved its luminance and removed the halo. Measured after the
  change: footprint 45..85 x 29..61 against his 46..85 x 28..63, mean lit RGB
  (117,210,160) against his (117,186,129).
- Avatar reduced to a 24x18 pixel face inside a 47px ring, so the ring reads as a ring.
- Recorded the Fabric API constraint from the mod project: 0.170.1+26.4.1 fails to
  apply its own mixins on 26.4.1, so it is never installed by default and every
  dependency build is verified for the exact version and loader first.

### First real launch attempt (2027-01-01, 17:26 local)

- Implemented `mc::java_runtime`: Mojang's own runtime catalog
  (`.../products/java-runtime/2ec0.../all.json`), manifest verification, download,
  directory/link/executable layout, then a probe of the produced binary.
- Provisioned `java-runtime-epsilon` for 26.4.1: version 25.0.5.1-1, 148 files, 5.1s,
  every file sha1-verified. This is the runtime 26.4.1 actually needs (its version JSON
  declares major 25, not 21).
- Prepared the instance: 5404 files, 485.4 MB of assets plus artifacts, 70 artifacts
  skipped because their hashes already matched.
- Spawned `/tmp/vertex-probe/java/java-runtime-epsilon-25.0.5.1-1/bin/java` with 45
  arguments at 17:26:47. Exit code 255 after 6.8s.
- The game did start: its own log records "Launched Version: 26.4.1", "Launcher name:
  A Launcher", "Backend library: LWJGL version 3.4.3+4", and the JVM flags the low-end
  profile asked for (-Xms1024M -Xmx2048M -XX:+UseSerialGC ...). It then wrote a crash
  report: `java.lang.IllegalStateException: Unable to initialize SDL: No available video
  device` at `RenderSystem.initBackendSystem`, i.e. the container has no display or GPU.
- What that proves: version resolution and inheritance, classpath, natives extraction,
  asset index and objects, Java 25 selection and provisioning, argument construction,
  process spawn, log capture and exit code. What it does not prove: window creation,
  rendering, or reaching the main menu. It did not reach the main menu here and cannot.
