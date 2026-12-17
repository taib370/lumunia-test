<div align="center">
  <img src="assets/icon.png" width="104" alt="Lumunia cube logo" />
  <h1>Lumunia</h1>
  <p><strong>Your local Minecraft creation studio.</strong></p>
  <p>Build skins and assemble modpacks on your own computer. No hosting account required.</p>
</div>

## Available in this Windows preview

- **Skin Studio** — edit a 64×64 Minecraft skin, use the pixel layout guide, open a PNG skin, and export PNG.
- **Modpack Builder** — add local `.jar` mods, select Fabric / Quilt / Forge / NeoForge, set Minecraft and loader versions, and export a `.mrpack` archive.
- **Local Workspace** — create a local folder structure for mods, configs, resource packs, shader packs, saves, and screenshots; copy `.jar` files into the workspace and open it in Explorer.
- **Local-first** — your selected files stay on your computer; Lumunia does not upload them.
- **Lumunia branding** — purple cube app/window icon and dark violet interface.

## Planned (not available yet)

- Full Minecraft instance installation, isolated game profiles, and launch management. The current workspace tool only prepares folders and copies mod files.
- Modpack import, profile editing, dependency/download resolution, and richer compatibility checks.
- Linux build.
- Pentad account features (when the integration is ready).

These features are intentionally labelled as planned; this preview does not yet install or launch Minecraft for you.

## Run from source (Windows)

1. Install stable Rust using <https://rustup.rs>.
2. Install the Visual Studio C++ Build Tools (Desktop development with C++).
3. Open PowerShell in this repository.
4. Run:

   ```powershell
   cargo run
   ```

## Build the Windows executable locally

```powershell
cargo build --release
```

The executable is created at `target\release\lumunia.exe`.

## Publish a GitHub Release

This repository includes `.github/workflows/release.yml`. Push the project to GitHub, then create and push a version tag:

```bash
git add .
git commit -m "Prepare Lumunia Windows preview"
git push origin main
git tag v0.1.0
git push origin v0.1.0
```

GitHub Actions builds the Windows x64 executable and attaches `lumunia.exe` plus a portable ZIP to the GitHub Release for that tag. You can also run the workflow manually from the Actions tab to test a build artifact without publishing a release.

## Project layout

```text
Lumunia/
├── .github/workflows/release.yml
├── assets/              # App icon files
├── src/
│   ├── main.rs          # App shell and navigation
│   ├── skin.rs          # Skin editor
│   └── modpack.rs       # Modpack builder/exporter
├── build.rs             # Embeds the Windows .ico resource
└── Cargo.toml
```

## Notes

Lumunia is an independent community tool and is not affiliated with Mojang or Microsoft. Minecraft is a trademark of Microsoft.
