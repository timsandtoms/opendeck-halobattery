# Development notes

Notes for working on OpenDeck HaloBattery. Users don't need any of this; see [README.md](README.md).

All commands are run from the root of the repo (the folder with `README.md` in it), in VS Code's terminal.

## How it's built

- `com.github.timsandtoms.opendeck-halobattery.sdPlugin/` is the plugin folder OpenDeck installs: the manifest, icons (`imgs/`, each as SVG and PNG), and the settings page (`ui/`, plain HTML and JavaScript that OpenDeck shows).
- `rust/` is the plugin's background program, written in Rust with the [`openaction`](https://crates.io/crates/openaction) library, which handles talking to OpenDeck. It is compiled into one `.exe`, which goes into the plugin's `bin/` folder. Users need nothing else installed.
  - `main.rs`: the Device Battery action, and the loop that watches the status file and updates keys.
  - `status.rs`: finds and reads HaloBattery's `status.json`.
  - `pick.rs`: chooses which device to show on a key with more than one.
  - `look.rs`: the color, ring, text and icon settings, and their defaults.
  - `icons.rs`: the device icons, and the ones picked in HaloBattery.
  - `render.rs`: draws the key pictures as SVG.
- In `ui/`, `battery.js` runs the settings page and `presets.js` lists the built-in color presets and ring shapes. The defaults in `battery.js` must match the ones in `main.rs` and `look.rs`.
- Settings that were never changed aren't saved, so changing a default changes the keys people already have. Renaming a setting makes keys forget it. `colorEmpty`, `colorHalf` and `colorFull` are from 1.0.0-beta.2, before there was a list of levels, and are still read for keys and presets saved by it.
- Presets that users save are in OpenDeck's settings for the whole plugin: `%appdata%\opendeck\settings\com.github.timsandtoms.opendeck-halobattery.sdPlugin.json`.
- `rust/icons/` has the device icons, unchanged from the [`lucide-static`](https://www.npmjs.com/package/lucide-static) package, and Lucide's license. The program contains them. They are from version 1.17.0, the one HaloBattery uses, so that the icons match. The filled versions are made from the same files: `lucide_icon` in `icons.rs` says which shapes to fill and which to cut out. Don't copy icons from HaloBattery: its filled versions are under the GPL. To add one for a new kind of device, take the file from the same version of the package and add it to `lucide_icon`.
- `THIRD-PARTY-LICENSES.txt` in the plugin folder has the licenses of the Rust libraries and icons in the program. After adding a library or changing a version (`cargo add`, `cargo update`), run `node scripts/licenses.js` to update it. CI fails if you forget.
- `scripts/` are small Node.js helpers for building and releasing. Node is only needed on your computer for these, never by users.
- `docs/preview`, `docs/looks` and `docs/icons` are the pictures at the top of the README, each as SVG and PNG. To redraw the example keys, run `cargo test --manifest-path rust/Cargo.toml write_previews -- --ignored`; the SVGs land in `rust/target/previews/`. Each picture is seven of those side by side.

The plugin is Windows only, because HaloBattery is.

## How it gets its data

HaloBattery's **Settings → Advanced → status file** option makes it write `%APPDATA%\HaloBattery\status.json` (beside `HaloBattery.exe` in portable mode) after every reading. The plugin only reads that file; it never talks to devices and never changes anything of HaloBattery's. HaloBattery documents the file's fields in its `docs/features.md` (search for "status file"). If a future HaloBattery changes the file, `status.rs` is the only place to update, and its tests show the format the plugin expects.

For device icons, `icons.rs` also reads `config.json` in the same folder (`custom_icons`: device key → icon folder name, and `filled_icons`: true or false) and `iconify/assets/<name>/glyph.png`. HaloBattery doesn't document these for other apps, but its `docs/iconify.md` describes the pictures. The kind of device comes from `kind` in `status.json`.

To try the plugin without the real devices, turn off HaloBattery and write your own `status.json` in that folder, for example:

```json
{ "running": true, "devices": [ { "key": "test", "name": "Test Mouse", "level": 42, "online": true, "low_alert_at": 15 } ] }
```

## One-time setup (Windows)

1. **Install Rust.** Download `rustup-init.exe` (64-bit) from <https://rustup.rs> and run it.
   - If it says the **Visual Studio C++ build tools** are missing, let it install them (option 1). This downloads Visual Studio Build Tools with the "Desktop development with C++" workload, which Rust uses to link Windows programs. It is a large download; accept the defaults. If you'd rather install them yourself, get [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and tick **Desktop development with C++**.
   - Then choose **1) Proceed with standard installation**.
2. **Close VS Code completely and open it again**, so its terminal picks up Rust.
3. Check it worked: `cargo --version` and `rustc --version` should each print a version.
4. Optional: install the **rust-analyzer** extension in VS Code (VS Code suggests it when you open the folder). It adds error highlighting and "go to definition" for the Rust code.

To update Rust later: `rustup update`.

## Tests

The tests live next to the code in `rust/src/`. CI runs them on Windows on every push.

| Command | VS Code task |
| --- | --- |
| `cargo test --manifest-path rust/Cargo.toml` | *Test: run unit tests* |

The first run downloads and compiles the libraries the plugin uses, so it takes a few minutes. Later runs are quick.

## Building and testing locally: `scripts/package.js`

Builds the plugin zip, so you can try changes in OpenDeck without publishing anything.

| Command | VS Code task | What it does |
| --- | --- | --- |
| `node scripts/package.js` | *Build: local plugin zip* | Compiles the program and builds `dist/com.github.timsandtoms.opendeck-halobattery.sdPlugin.zip` |

- Install the zip from OpenDeck's **Plugins** tab to try it.
- To run a VS Code task: *Terminal → Run Task…* and pick it from the list.
- The zip contains the program as `bin/opendeck-halobattery-x86_64-pc-windows-msvc.exe`, the same as a release zip from GitHub.
- Installing a new zip over the old one replaces it; the keys you set up keep their settings.
- `dist/` and `rust/target/` (Rust's build folder, which grows to a few hundred MB) are ignored by git. Delete either whenever you like; they're rebuilt as needed.
- Plugin log: OpenDeck keeps each plugin's output in its `logs/plugins` folder (Windows `%appdata%\opendeck\logs\plugins\`).

## Publishing a release: `scripts/release.js`

Bumps the version, commits, and tags. Pushing the tag makes GitHub Actions build the program, pack the zip, and publish the release on the repo's Releases page. Whatever GitHub marks as the **latest release** is what the README's download link points to.

**Before you start:** commit or stash everything. The script refuses to run if there are uncommitted changes.

**Step 1: bump and tag.** VS Code task *Release: bump version and tag*, then pick from the list, or run:

| Command | Example | Use it for |
| --- | --- | --- |
| `node scripts/release.js patch` | 1.0.0 → 1.0.1 | Bug fixes |
| `node scripts/release.js minor` | 1.0.1 → 1.1.0 | New features |
| `node scripts/release.js major` | 1.1.0 → 2.0.0 | Big or breaking changes |
| `node scripts/release.js 1.2.3` | → 1.2.3 | An exact version (can't be lower than the current one) |
| `node scripts/release.js current` | tags 1.1.0 as is | Tagging the version already in the files, e.g. finishing a beta |

It updates the version in `manifest.json`, `rust/Cargo.toml` and `rust/Cargo.lock`, commits them as "Release vX.Y.Z", and creates the tag `vX.Y.Z`. **Nothing is published yet.**

**Step 2: push.** VS Code task *Release: push*, or:

```
git push --follow-tags
```

This also pushes any older tags you haven't pushed yet. GitHub ignores a push with more than three tags, so nothing would be published.

Then watch the **Actions** tab on GitHub. The Release run takes about 5 minutes. When it is green, the new release and its zip appear on the Releases page.

### Beta (pre-release) builds

For a test build that people can download but that isn't marked as the **latest release**:

| Command | Result |
| --- | --- |
| `node scripts/release.js minor-beta` | Files go to 1.1.0, tag `v1.1.0-beta.1` |
| `node scripts/release.js patch-beta` | Files go to 1.0.1, tag `v1.0.1-beta.1` |
| `node scripts/release.js beta` | Next beta of the current version: `v1.1.0-beta.2`, `-beta.3`, … (no file changes) |

Push the same way. When the beta is good, run `node scripts/release.js current` and push to publish the final `v1.1.0`.

### If something goes wrong

- **Made a tag but haven't pushed it yet, and want to undo:** first delete the tag, using the one you actually made:
  ```
  git tag -d v1.1.0
  ```
  Then look at what `release.js` printed:
  - **"Files already at … no version commit needed"** (usual for `beta` and `current`): you're done. There is no release commit, so don't undo anything else.
  - **Otherwise** it also made a commit. Run `git log -1 --oneline`. Only if that shows the "Release v…" commit you just made, remove it:
    ```
    git reset --hard HEAD~1
    ```
    This throws away the newest commit, whatever it is, so never run it if you see another commit there or have already pushed.
- **"The tag … already exists":** tags are never reused. Pick a higher version.
- **Release run failed with "Version mismatch":** the tag doesn't match the version in `manifest.json` / `rust/Cargo.toml`. That only happens if you tag by hand; use the script instead.
- **A Release run failed while building:** click the failed job on the Actions page to read the error. Nothing is published unless the build succeeds.
- **A Release run failed because of GitHub or the network** (a timeout or a failed download, for example): open the failed run on the Actions page and choose **Re-run jobs → Re-run failed jobs**. It builds the same tag again.
- **A Release run failed because of the code:** re-running won't help, because the tag still points at the old code. Fix and commit the problem, then release the next version: `node scripts/release.js patch`, or `node scripts/release.js beta` if it was a beta. Never delete or move the failed tag; it stays without a release, which is fine.
