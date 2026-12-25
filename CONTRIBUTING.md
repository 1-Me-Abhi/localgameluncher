# Contributing to LocalProton

Thank you for your interest in contributing to **LocalProton** (`localgameluncher`)! Contributions of all kinds—bug reports, ARM64/Proton compatibility notes, UI improvements, Rust backend fixes, and packaging updates—are welcome.

---

## Ways to Contribute

1. **Report Bugs & Compatibility Issues**
   - Open a GitHub Issue with clear steps to reproduce.
   - Please include:
     - Linux distribution and desktop/compositor (Wayland or X11)
     - Host architecture (`uname -m`, e.g., `aarch64` or `x86_64`)
     - `umu-launcher` version (`umu-run --version`) and Proton version
     - Relevant log output from `~/.config/local-proton/logs/<game-id>.log` (or the **Logs** tab)

2. **Suggest Features**
   - Check existing issues first to avoid duplicates.
   - Keep suggestions aligned with LocalProton's scope: local Windows `.exe` management, Wine/Proton prefix isolation, and `umu-run` execution (no storefront logins or built-in downloaders).

3. **Submit Pull Requests**
   - Fork the repository and create a branch from `main`.
   - Keep changes focused and well-scoped.

---

## Project Structure

```text
local-proton/
├── src/                        # Svelte 5 + TypeScript + Tailwind CSS v4 frontend
│   ├── api.ts                  # Tauri invoke() wrappers
│   ├── types.ts                # Shared TypeScript interfaces
│   ├── App.svelte              # Main shell, navigation, event listeners, toasts
│   └── components/             # LibraryView, GameCard, AddGameModal, GameDetailsModal, LogsView, SettingsView
├── src-tauri/                  # Tauri v2 Rust backend
│   ├── capabilities/           # Tauri v2 permissions (default.json)
│   └── src/
│       ├── models.rs           # Data structs & AppState
│       ├── commands.rs         # library.json CRUD, Proton/exe scanners, cover & prefix helpers
│       ├── launcher.rs         # Async umu-run runner, log streaming, winetricks, dependency checks
│       └── lib.rs              # Tauri builder & command registration
└── packaging/arch/             # Arch / Omarchy PKGBUILD, .SRCINFO, and .desktop entry
```

---

## Development Setup

### Prerequisites
- **Node.js** & **npm**
- **Rust** (`cargo` / `rustc`)
- **Tauri Linux dependencies:** `webkit2gtk-4.1`, `gtk3`, `librsvg`
- **Runtime (for testing launches):** `umu-launcher` (`umu-run`)

### Local Workflow

```bash
# 1. Install frontend dependencies
npm install

# 2. Run in development mode (launches Vite + Tauri window)
npm run tauri dev
```

### Verification Before Opening a PR

Run both frontend and backend checks:

```bash
# Svelte & TypeScript diagnostics + production Vite bundle
npm run build

# Rust compiler check
cargo check --manifest-path src-tauri/Cargo.toml
```

If you modify `packaging/arch/PKGBUILD`, also regenerate `.SRCINFO`:

```bash
cd packaging/arch && makepkg --printsrcinfo > .SRCINFO
```

---

## Code Guidelines

- **Frontend (Svelte 5):** Use Svelte 5 runes (`$state`, `$derived`, `$effect`, `$props`) and keep TypeScript strict (`svelte-check` must pass with 0 errors and 0 warnings).
- **Backend (Rust):** Keep filesystem scans, downloads, and subprocesses non-blocking (`tokio` async). Avoid platform assumptions that break `aarch64` or `x86_64` Linux.
- **No Unrelated Changes:** Avoid committing generated `dist/`, `node_modules/`, or `src-tauri/target/` artifacts.

---

## Pull Request Checklist

- [ ] `npm run build` (`svelte-check` + `vite build`) passes with 0 errors.
- [ ] `cargo check --manifest-path src-tauri/Cargo.toml` passes.
- [ ] Changes work cleanly on Linux (`x86_64` and/or `aarch64`).
- [ ] PR description explains *what* changed and *why*.

---

## License

By contributing to LocalProton, you agree that your contributions will be licensed under the [MIT License](LICENSE).
