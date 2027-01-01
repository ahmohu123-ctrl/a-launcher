# Building the Windows installer

The installer is built on a Windows runner, because the Tauri window needs the Windows
WebView2 stack and a Linux container cannot link it.

## On GitHub Actions

Push to `main` and the `windows-build` workflow runs the tests, builds the frontend and the
installer, and keeps the result as an artifact named `a-launcher-windows-installer`. Tag a
commit (`git tag v0.1.0 && git push --tags`) and the same workflow attaches the installer to a
draft release.

## On your own PC

You need three things installed once:

1. **Rust**: https://rustup.rs (default options).
2. **Node 20 or newer**: https://nodejs.org
3. **Visual Studio Build Tools** with the "Desktop development with C++" workload:
   https://visualstudio.microsoft.com/visual-cpp-build-tools/

Then, from the repository root:

```
cd ui
npm ci
npm run build
cd ..
cargo test -p vcore -p vapp
cd crates\vapp
npx --yes @tauri-apps/cli@^2 build --features desktop
```

The installer lands in `target\release\bundle\nsis\`. WebView2 is already present on
Windows 10 and 11; the installer does not bundle it.

## What the first launch does

- Downloads Mojang's Java 25 runtime (~100 MB) and the game's assets (~490 MB) once.
- Creates the profile's folder under `%APPDATA%\Vertex\instances\`.
- Then starts Minecraft 26.4.1 with the low-end profile's flags.

## Known limits of this build

- It has not been run on a Windows desktop yet. It was developed on a Linux container that
  cannot link the Tauri window, so the first real run is the first real test.
- The Windows workflow currently fails at the installer step. The Actions log carries the
  error; the build itself is not guesswork, it has just never executed end to end.
