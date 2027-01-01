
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
