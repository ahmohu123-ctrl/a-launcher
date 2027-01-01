# 6. Minecraft integration strategy

## Launcher side (this project)

1. **Version model.** Fetch `version_manifest_v2.json`, resolve a version id to its
   JSON, follow `inheritsFrom` (Fabric profile JSONs inherit from the vanilla one),
   merge libraries/arguments in the documented order.
2. **Rules.** Evaluate OS/arch/version/features rules for libraries and arguments
   exactly as the official launcher does (last matching rule wins; no match = denied).
3. **Artifacts.** Client jar, libraries (classpath and natives), asset index and
   objects, logging config. All sha1-verified, downloaded in parallel, resumable by
   skipping what already matches.
4. **Natives.** Unpack into `instances/<id>/natives/<version>`, honouring
   `extract.exclude` (META-INF), never into a shared directory.
5. **Java.** Instance override, then a detected runtime whose major version satisfies
   the version JSON's `javaVersion.majorVersion`, then a provisioned Mojang runtime.
6. **Loader.** Fabric first: `meta.fabricmc.net` loader list + profile JSON for the
   chosen game version. Vanilla is the default. Forge/NeoForge appear only when their
   installer path is implemented and tested.
7. **Mods.** Modrinth v2 API: search filtered by loader and game version, version
   files with hashes and dependencies, install into the instance's `mods/`, disable by
   rename, record what was installed.

   **Fabric API is never installed by default.** Reported 1 Jan 2027: build
   0.170.1+26.4.1 fails to apply `fabric-events-interaction-v0`'s MinecraftMixin on
   26.4.1 (descriptor mismatch) and the game refuses to start. A dependency is only
   installed after its own build for this exact game version and loader has been
   verified; if the only available build is broken, the launcher installs without it
   and says why. Shipping a jar that stops the game starting is the worst outcome.
8. **Launch.** One process per instance, cwd = instance dir, heap and GC flags from the
   performance profile, exit code recorded.

## In-game side (separate product, separate agent)

Out of scope here by Ahmed's own rule: pause menu, settings screens, Right Shift menu,
HUD, clouds, keybinds, in-game config. The launcher only installs the jar and keeps it
in step with the instance's version and loader.

## Compatibility rule

Every version-specific difference is an explicit branch with a test, never a silent
assumption. Where a method signature differs between 26.1.x and 26.4.x, the launcher's
job is only to pick the right jar; the mod's job is to handle the signature.
