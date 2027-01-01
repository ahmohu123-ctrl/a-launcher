# Building the Windows installer

Two ways, in order of how little work they ask of you.

## A. Let GitHub build it (no tools on your PC)

1. Create an empty **private** repo on your account, e.g. `a-launcher`. Do not add a
   README or .gitignore.
2. In the folder you unzipped, run these four lines, replacing YOURNAME:

```
git init
git add .
git commit -m "A Launcher: first build"
git branch -M main
git remote add origin https://github.com/YOURNAME/a-launcher.git
git push -u origin main
```

3. Open the repo's **Actions** tab. The `windows-build` workflow starts on its own.
   It runs the tests, builds the frontend, builds the installer, and keeps it as an
   artifact called `a-launcher-windows-installer`.
4. When it is green, open the run, download the artifact, unzip it, run the `.exe`.

If you tag a commit (`git tag v0.1.0 && git push --tags`), the same workflow also
attaches the installer to a draft release.

## B. Build it on your own PC

You need three things installed once:

1. **Rust**: https://rustup.rs (default options).
2. **Node 20 or newer**: https://nodejs.org
3. **Visual Studio Build Tools** with the "Desktop development with C++" workload:
   https://visualstudio.microsoft.com/visual-cpp-build-tools/

Then, from the folder you unzipped:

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

- It has never been run on Windows. It was developed on a Linux container that cannot
  link the Tauri window, so the first real run is the first real test.
- If the workflow fails, the error text from the Actions log is exactly what is needed
  to fix it; nothing in the build is guesswork, it just has never executed.
