# 8. Testing strategy

## Layers

1. **Unit (no network, no disk):** rules, argument expansion, maven paths, hashing,
   uuid derivation, model validation, database CRUD on an in-memory SQLite.
   Current count: 52 passing.
2. **Filesystem:** paths layout, downloader skip/verify, natives extraction into a
   temp dir.
3. **Live integration (`#[ignore]`, run explicitly):** Mojang manifest, version JSON
   download with sha1 verification, Modrinth queries. These prove the real endpoints
   still match our structs, which unit fixtures cannot.
4. **Golden fixtures:** captured version JSONs (a modern one, a legacy one, a Fabric
   profile with `inheritsFrom`) checked into `crates/vcore/tests/fixtures/`, asserted
   against resolved output. Catches regressions without network.
5. **End to end:** launch a real profile on a machine with a JDK and assert the game
   reaches the main menu (log line + exit behaviour). Not possible in this container
   (no JDK 21, no display); it runs on a Windows machine and in CI.

## Gates

- `cargo test` must be green before any report that says something works.
- A feature is "done" only with a test that fails when the feature is removed.
- Live tests run before any claim about a Mojang/Modrinth endpoint.
- Performance claims need numbers measured on the target machine, before and after.
  No measurement, no claim.

## What we do not do

- No mocked HTTP inside unit tests pretending to be the network. Fixtures are real
  captured payloads, labelled with the date they were captured.
- No "works on my machine" claims: if it was not run, the checklist says not run.
