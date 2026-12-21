# Developing Float

## Prerequisites

- Rust toolchain (`rustup`, `cargo`).
- Tauri CLI for bundling/dev: `cargo install tauri-cli`.
- Platform deps:
  - macOS: Xcode Command Line Tools.
  - Windows: Visual Studio Build Tools (MSVC) + WebView2 Runtime.
  - Linux: system dependencies per Tauri docs; only dev run covered here.
- Optional: `just` for common tasks (install via `cargo install just`).

## Local development

```sh
just tauri-dev            # Runs Tauri in dev mode
```

The window launches always-on-top; use File → Open… to pick an image or image set, and `Cmd+,` / `Ctrl+,` to open Settings.

## UI tests (Playwright)

- Install Node.js 20+ and run `npm ci` to grab Playwright.
- Run `npm run test:ui` for the mocked frontend coverage in `tests/ui-mock.spec.ts` and `tests/settings-panel.spec.ts`.
- Install the Tauri WebDriver once via `cargo install tauri-driver --locked` so the `tauri-driver` binary is on your `PATH` (or export `TAURI_DRIVER_PATH` pointing to it).
- Run `npm run test:ui:tauri` for the Playwright smoke test in `tests/tauri-driver.spec.ts`.

## Native macOS verification

- `just tauri-check-open-target src-tauri/icons/icon.png` launches Tauri dev with a deterministic image path, opens a new viewer window, triggers `Open…`, and checks that the chosen image loads into the front window rather than an older one.
- This harness is macOS-only and requires Accessibility permission for the host app running the command because it drives the real app menu through `System Events`.
- Use it when desktop-native multi-window behavior is in doubt and the mocked UI tests are not enough.

## Internal packaging

```sh
just tauri-build          # Build bundles for the current host platform
```

Platform outputs:

- macOS: app bundle at `src-tauri/target/release/bundle/macos/Float.app` and DMG under `src-tauri/target/release/bundle/dmg/`.
- Windows: NSIS installer under `src-tauri/target/release/bundle/nsis/`.

To open the built macOS app locally:

```sh
just tauri-open
```

### Windows cross-build from macOS

```sh
just tauri-build-windows
```

- Installs the `x86_64-pc-windows-msvc` Rust target and `cargo-xwin` if missing, then cross-builds the Tauri shell.
- Outputs a Windows executable at `src-tauri/target/x86_64-pc-windows-msvc/release/Float.exe` for quick sharing/tests (NSIS packaging still requires Windows or CI).

### Legacy winit app (macOS only)

```sh
just build-run            # cargo run
just bundle-run           # cargo bundle --release (macOS .app)
```

Public releases (GitHub Releases + GitHub Pages, CI flow, secrets, packaged verification) are described in [releasing.md](releasing.md).

## Troubleshooting

- **Tauri missing deps**: install platform prereqs (Xcode CLT on macOS; MSVC + WebView2 on Windows).
- **Linux**: if building locally, ensure WebKit/WebView2 deps required by Tauri are installed; packaging not yet supported.
- **Window/menu missing**: ensure you're running the Tauri shell (`just tauri-dev` or `just tauri-build`) and not the legacy winit binary unless you're on macOS.
- **macOS native verification not working**: grant Accessibility permission to the host app running `osascript` before using `just tauri-check-open-target ...`.

## Contributing

- Specs live under `openspec/specs/`; proposed changes go in `openspec/changes/`.
- Prefer `just tauri-dev` for local runs; keep changes small and update specs when behavior changes.
- Commit subjects must use Conventional Commits such as `feat: ...`, `fix(menu): ...`, or `chore!: ...`.
- Run `just install-git-hooks` once to enable the local `commit-msg` guard, or validate a range manually with `just check-commits origin/master..HEAD`.

## README visuals

`docs/img/` holds the README hero, demo GIF and feature shots. They come from real Float windows on macOS at 2× with sample files only (demo landing page, sketch, public-domain exercise animations); the Reminder settings panel is rendered from `dist/settings.html` with sample settings.
