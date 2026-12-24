# SmartInbox Desktop

A real downloadable desktop app (Tauri v2): a native window that loads
**https://smartinbox.me**. Logins, filtering, and updates come from the live
site — there is no separate bundled frontend to keep in sync. `src/index.html`
is only a fallback redirect if the bundled page is ever shown.

- Product name: **SmartInbox**
- Identifier: `me.smartinbox.app`
- Window: 1200×800 (min 900×600), dark purple (`#241b31`)
- Installers: macOS `.dmg` (universal), Windows `.exe` (NSIS) + `.msi`,
  Linux `.AppImage` + `.deb`

## Get actual .dmg / .exe files (GitHub Actions — recommended)

You don't need a Mac + Windows PC. GitHub builds all three:

1. Create a GitHub repo (e.g. `smartinbox-desktop`) and push this folder to it:
   ```bash
   cd smartinbox-desktop
   git init && git add . && git commit -m "SmartInbox desktop (Tauri)"
   git branch -M main
   git remote add origin https://github.com/<you>/smartinbox-desktop.git
   git push -u origin main
   ```
2. On GitHub: **Actions → "Build SmartInbox desktop" → Run workflow**
   (or push a tag like `app-v0.1.0`).
3. When it finishes (~10–20 min first run), download the installers from:
   - the workflow run's **Artifacts** (`smartinbox-macos-latest`, etc.), or
   - the **draft release** it creates (`app-v0.1.0`) — publish it when happy,
     then link those files from smartinbox.me/download.

Free for public repos; private repos use your Actions minutes.

## Build locally instead

Prerequisites: [Rust](https://rustup.rs), Node 20+, and Tauri's OS deps
(macOS: Xcode CLT; Windows: MSVC + WebView2; Linux: `libwebkit2gtk-4.1-dev`
and friends — see https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run dev     # run the app window locally
npm run build   # installers in src-tauri/target/release/bundle/
```

You can only build for the OS you're on (a Mac makes the .dmg, Windows makes
.exe/.msi, Linux makes .AppImage/.deb) — that's why CI above is the easy path.

## Honest warnings: unsigned builds

These builds are **not code-signed yet**, so first open will warn:

- **macOS Gatekeeper:** "SmartInbox can't be opened because Apple cannot check
  it for malicious software." Workaround for testers: right-click the app →
  **Open** → Open. Proper fix = Apple Developer Program (**$99/year**) for a
  Developer ID certificate + notarization (then add the `APPLE_*` secrets
  listed in `.github/workflows/build.yml`).
- **Windows SmartScreen:** "Windows protected your PC." Workaround:
  **More info → Run anyway**. Proper fix = a Windows code-signing certificate
  (separate purchase, roughly $100–400/year for OV; EV/Trusted Signing build
  reputation faster).
- **Linux:** no signing gate; AppImage may need `chmod +x` before running.

Unsigned is fine for Ali + first testers. Sign before pushing it to strangers
from the download page — warnings kill trust and conversion.

## Icons

Generated from `../smartinbox/public/icons/icon-512.png` (purple rounded
square + envelope): `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.png`,
`icon.ico` (multi-size) and `icon.icns` — the `.icns` was written by Pillow
(valid `icns` container), so no macOS `iconutil` step is needed. To regenerate
from a new 512×512 source, easiest is `npx tauri icon path/to/icon-512.png`
once `@tauri-apps/cli` is installed.

## Structure

```
smartinbox-desktop/
├── package.json                  # @tauri-apps/cli, tauri dev/build scripts
├── src/index.html                # fallback redirect to smartinbox.me
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json           # window -> https://smartinbox.me, bundle targets
│   ├── capabilities/default.json # core:default only, remote smartinbox.me
│   ├── icons/                    # png set + icon.icns + icon.ico
│   └── src/{main.rs,lib.rs}      # minimal Tauri shell
└── .github/workflows/build.yml   # macOS/Windows/Linux matrix -> draft release
```

## Notes / next steps

- External links (e.g. "Reply in Gmail") open inside the app window today.
  If that feels wrong, add `tauri-plugin-opener` + a navigation handler to
  send non-smartinbox.me links to the system browser.
- Auto-updates (`tauri-plugin-updater`) need a signing keypair + a release
  feed; add once downloads are public.
- Bump `version` in `package.json`, `src-tauri/Cargo.toml`, and
  `src-tauri/tauri.conf.json` together for each release.
