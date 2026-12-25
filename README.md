# LocalProton

A lightweight, Heroic-style game launcher for **local Windows game files (`.exe`)** on Linux (with first-class **ARM64 / `aarch64`** and `x86_64` awareness). Built with **Tauri v2 (Rust)** and **Svelte 5**, it eliminates storefront integrations and focuses on clean library management, isolated Wine/Proton prefixes, and launching via **`umu-launcher` (`umu-run`)**.

---

## Features

- **Dark-Mode Library Grid:** Responsive 2:3 cover art cards with monogram fallbacks, instant search (`/` or `Ctrl+K`), and sorting (*Alphabetical*, *Recently Played*, *Most Played*).
- **Smart Local Game Discovery:** Add a specific `.exe` or scan a game folder (recursive up to depth 3, automatically filtering out installers, redistributables, and crash handlers such as `unins*.exe`, `vcredist*.exe`, `dxsetup.exe`, `*crashhandler*.exe`, `*crashpad*.exe`, etc.).
- **Cover Art Management:** Use a local `.png`/`.jpg`/`.webp` image or paste an image URL (cached locally under `~/.config/local-proton/covers/`).
- **Isolated Wine Prefixes:** Automatically creates and manages a dedicated prefix per game (`~/.local/share/local-proton/prefixes/<game-id>`).
- **`umu-run` Launch Engine:** Runs games with `WINEPREFIX`, `PROTONPATH`, `GAMEID`, and `STORE=none`, with optional `gamemoderun` wrapping, `MANGOHUD=1`, Esync/Fsync toggles, custom launch arguments, and custom environment variables.
- **Live Log Viewer & Playtime Tracking:** Streams `stdout`/`stderr` in real time to the **Logs** tab and persists session logs (`~/.config/local-proton/logs/<game-id>.log`), playtime, and last-played timestamps in `~/.config/local-proton/library.json`.
- **Per-Game Prefix Tools:** Open prefix/game folders (`xdg-open`), run `winetricks` in the game's prefix (`umu-run winetricks`), or delete a prefix without touching game files.
- **System & ARM64 Diagnostics:** Scans standard `compatibilitytools.d` directories for Proton runners, checks `$PATH` for `umu-run`, `gamemoderun`, `mangohud`, and `winetricks`, and detects `FEX` / `Box64` on `aarch64` hosts.

---

## Tech Stack

- **Desktop Shell & Backend:** Tauri v2 (Rust, `tokio`, `reqwest` with `rustls`)
- **Frontend:** Svelte 5, TypeScript, Tailwind CSS v4, `@lucide/svelte`, Vite
- **Runtime:** `umu-launcher` (`umu-run` >= 1.4.x)

---

## Installation (Arch Linux / Omarchy)

An Arch `PKGBUILD` and `.desktop` entry are provided in [`packaging/arch/`](packaging/arch/):

```bash
cd packaging/arch
makepkg -si
```

> **Note:** If you manage Node.js/npm via `mise` (rather than `pacman`), pass `--nodeps` to `makepkg` and install the built package with `sudo pacman -U local-proton-*.pkg.tar.*`.

### Runtime Dependencies
- `umu-launcher` (required)
- `webkit2gtk-4.1`, `gtk3`, `librsvg`
- Optional: `gamemode`, `mangohud`, `winetricks`

---

## Development

### Prerequisites
- Node.js & npm
- Rust (`cargo` / `rustc`)
- Tauri Linux system libraries (`webkit2gtk-4.1`, `gtk3`, `librsvg`)

### Commands

```bash
# Install frontend dependencies
npm install

# Type-check Svelte/TypeScript and build frontend
npm run build

# Run in development mode
npm run tauri dev

# Build release binary (without creating deb/rpm/AppImage bundles)
npx tauri build --no-bundle
```

---

## Keyboard Shortcuts

- `/` or `Ctrl+K` — Focus library search
- `Esc` — Close open modals

---

## License

[MIT](LICENSE)
