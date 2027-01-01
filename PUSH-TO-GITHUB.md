# Getting A Launcher built on Windows

You do not need git, Rust, Node or any other tool on your laptop. GitHub's own Windows
machines build the installer for you and hand you a `.exe` to download. The whole thing
takes about ten minutes, most of it waiting.

Everything in this folder is source code. There is no compiled program in it yet.

---

## Step 1 - make a private repo

1. Open <https://github.com/new> in a browser and sign in.
2. **Repository name:** `a-launcher`
3. Leave **Public** off. Pick **Private**.
4. Do not tick "Add a README file", "Add .gitignore" or "Choose a license".
5. Click **Create repository**.

You land on a page titled "Quick setup" with an empty repo.

## Step 2 - upload the source

1. Extract the zip I sent you. You get a folder called `a-launcher`.
2. On the Quick setup page click the link **uploading an existing file**
   (the URL is `https://github.com/YOURNAME/a-launcher/upload/main`).
3. Open the extracted `a-launcher` folder, select **everything inside it**
   (`crates`, `ui`, `docs`, `Cargo.toml`, `README.md`, and the rest - not the folder itself),
   and drag it into the browser window. Dropping the folder itself also works in Chrome and Edge.
4. Wait until the file list stops growing. It is about 120 files.
5. In the **Commit changes** box at the bottom, leave the message as it is and click
   **Commit changes**.

If the browser refuses the drop, use "choose your files" and select the same items.

## Step 3 - make sure the build file survived

The build recipe lives in a folder whose name starts with a dot (`.github`), and browsers
often skip dot-folders when you drag files in. Check before going further:

1. Open <https://github.com/YOURNAME/a-launcher>. Do you see a `.github` folder in the file list?
2. If **yes**: skip to Step 4.
3. If **no**: create it by hand. It is one file and one paste:
   - In the repo click **Add file** -> **Create new file**.
   - In the filename box type exactly: `.github/workflows/windows-build.yml`
     (typing the `/` characters creates the folders as you go).
   - Open `windows-build.yml` from the top of the folder I sent you, copy all of it,
     and paste it into the big text box.
   - Click **Commit changes** -> **Commit changes**.

## Step 4 - let it build

1. Click the **Actions** tab at the top of the repo.
2. If it asks you to enable workflows, click **I understand my workflows, go ahead and enable them**.
3. A run named after your commit appears. Click it.
4. It takes roughly 10-20 minutes the first time (it compiles the Rust backend and the
   Windows installer from scratch). You can close the tab and come back.
5. When the run turns green, open it and scroll to the bottom. Under **Artifacts** there is
   `a-launcher-windows-installer`. Click it to download a zip containing the installer.
6. Unzip it and run the `.exe` inside.

If the run turns red, open the failed step, copy the log and send it to me. The build recipe
has never been run before, so a first-run fix is possible.

## Step 5 - what to expect when it runs

- **Windows will warn you.** The installer is not code-signed, so SmartScreen says
  "Windows protected your PC". Click **More info** -> **Run anyway**. That warning is about
  the missing signature, not about the file being damaged.
- **It installs for your user only**, so there is no admin prompt.
- **First launch is slow and downloads things.** The launcher fetches the Java 25 runtime
  (about 100 MB) and the Minecraft game files (about 490 MB) once, into
  `%APPDATA%\com.alauncher.launcher`. After that, launching is local.
- **Mods** install from Modrinth into whichever profile is active. If you have no profile,
  the Mods page says so and Install asks you to create one.

## What is verified and what is not

Verified by actually running it: the version list, the full game-file install (70 files,
128 MB, hash-checked), the Java 25 runtime download, the mod search, a real mod install
from Modrinth (Sodium, hash-checked, jar on disk), and 88 automated tests.

Not verified: launching Minecraft itself, because the machine this was built on has no
display - the process starts and exits with "No available video device". Mod install
through the running app has also not been exercised, only the Modrinth code underneath it.
You are the first person to run the window.

---

## If you ever want git instead

Install Git for Windows, then inside the extracted folder:

```
git init
git add .
git commit -m "A Launcher: first build"
git branch -M main
git remote add origin https://github.com/YOURNAME/a-launcher.git
git push -u origin main
```

Keep the repo private.
