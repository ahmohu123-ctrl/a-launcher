
## 2027-01-01 - Mods page, real Modrinth backend, profile-scoped installs

- `vcore::mods::modrinth`: Modrinth v2 search (facets always carry the profile's game
  version + loader), version list with a local re-check of compatibility, install that
  refuses any file without a published sha1, and update detection against the newest
  compatible build. Required dependencies are reported, never auto-installed.
- `vapp`: active profile is a setting (`active_instance`); every mod command resolves it
  first and errors with "No profile yet" instead of guessing. New commands: `active_instance`,
  `set_active_instance`, `mods_search`, `mods_install`, `mods_installed`, `mods_uninstall`,
  `mods_set_enabled`, `mods_updates`, `mods_import_jar`, `mods_import_jar_bytes`,
  `current_account`, `set_instance_version`.
- UI: Mods screen rebuilt to the reference (title block, search, tab strip with live
  Installed/Updates counts, category pills, sort, Add Custom Mod, Create), 4-column card
  grid fed by the live API. New Profile panel from Create / from Install with no profile.
  Bottom bar chip now shows the active profile and its dropdown switches profiles.
- Live probe (`cargo run -p vcore --example mods_probe`): 47 hits for "sodium" on 26.4.1 /
  fabric, picked `mc26.4-0.9.4-fabric`, downloaded 2,228,088 bytes, sha1 verified, jar on
  disk at instances/probe/mods/sodium-fabric-0.9.4+mc26.4.jar.
- Untested: install through the running Tauri app (desktop feature cannot build here);
  Forge/NeoForge loaders (no installer); local jar compatibility (bytes copied, metadata
  not parsed).

### Contrast pass against 39131 (measured, not eyeballed)

- Chrome sits on one glass panel behind the tab strip and the pills (`rgba(6,7,11,0.22)`,
  blur 8px), sized from the reference's scrim, instead of two separate slabs.
- Sidebar panel lifted from `rgba(7,8,11,0.19)` to `rgba(78,82,96,0.26)`. It is the same
  component Home uses, so Home's rail moves with it - the reference value is shared.
- Cards lifted from `rgba(13,15,19,0.42)` to `rgba(58,62,76,0.37)`.
- Star rating replaced by a follower glyph + "followers" (Modrinth has no ratings).
- Duplicate "Optimization" pill dropped; "Performance" maps to Modrinth's `optimization`.

### Windows CI failures, fixed at the source

- `mc::launch::tests::classpath_ends_with_the_client_jar` split the classpath on ':' and
  compared strings. Windows separates with ';', so it could never pass on the platform the
  launcher ships to. It now splits with `std::env::split_paths` (the platform's own
  separator) and compares `Path`s, not text. The launcher itself was already correct:
  `sep` is chosen by target OS.
- `net::http::download_to` renamed the `.part` file straight onto the destination. Windows
  refuses a rename onto an existing file, so re-downloading anything already on disk (a mod
  reinstall, a re-run asset) would have failed there and not on Linux. Extracted
  `replace_file`, which clears the target first, with two regression tests.
- Audited the rest of the suite for the same class of assumption: no other `split(':')` on
  a path (the other one is Maven coordinates), no path compared as a string, no `HOME` or
  `XDG_DATA_HOME` outside the non-Windows branch, no `#[cfg(unix)]` code reachable on
  Windows, and the fixture paths built with `format!("{}/...")` are accepted by Windows.

### Desktop-feature audit (the code CI compiles and this machine cannot)

- `tauri_app.rs` imported `State` but not `Manager`, so `app.manage(state)` did not
  compile: the `desktop` feature had never been built anywhere.
- `main.rs` had no `windows_subsystem` attribute, so the release build would have shown a
  console window behind the launcher.
- `mc::launch::spawn` started java.exe without `CREATE_NO_WINDOW`, which gives the game a
  console window of its own on Windows.
- Removing a mod file held open by the running game surfaced a raw OS error; it now says
  the file is in use and to close Minecraft.
- The bundle had no `webviewInstallMode`, so the installer would fetch the WebView2
  bootstrapper at install time and fail on a machine with no internet. Now embedded.
- `Stage` scaled the design but kept a 1440px layout box, so on a 1280x720 screen the
  scaled stage sat off the right edge and clipped the last card column. Fixed and checked
  at 1280x720 and 1366x768.
