<p align="center">
  <img src="docs/img/hero.png" alt="Float keeping a reference image above a code editor, with an exercise reminder in the corner" width="100%">
</p>

<h1 align="center">Float</h1>

<p align="center">
  Float started with a small annoyance: reference images kept disappearing behind the editor.
  <br>
  <b>It keeps an image above your workspace and gets the viewer out of the way.</b>
  <br>
  A small native viewer for macOS and Windows.
</p>

<p align="center">
  <a href="https://github.com/Zacaria/float/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Zacaria/float?style=flat-square&color=8c7bff&label=release"></a>
  <img alt="Platforms: macOS and Windows" src="https://img.shields.io/badge/platform-macOS%20%C2%B7%20Windows-79b8ff?style=flat-square">
  <img alt="Built with Tauri 2" src="https://img.shields.io/badge/built%20with-Tauri%202-ff9a72?style=flat-square">
  <a href="#license"><img alt="License: Apache-2.0 or MIT" src="https://img.shields.io/badge/license-Apache--2.0%20%7C%20MIT-a6a8b0?style=flat-square"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#features">Features</a> ·
  <a href="https://zacaria.github.io/float/">Website</a> ·
  <a href="docs/usage.md">Usage guide</a> ·
  <a href="docs/development.md">Development</a> ·
  <a href="docs/releasing.md">Releasing</a>
</p>

## Install

- **macOS** (universal, notarized): [Float-macos-universal.dmg](https://github.com/Zacaria/float/releases/latest/download/Float-macos-universal.dmg) · [checksum](https://github.com/Zacaria/float/releases/latest/download/Float-macos-universal.sha256)
- **Windows** (x64 installer): [Float-windows-x64-setup.exe](https://github.com/Zacaria/float/releases/latest/download/Float-windows-x64-setup.exe)

Open the DMG and move Float to Applications, or run the Windows installer. Float opens as an always-on-top window; pick an image with **File › Open…** and it stays above every app until you close it. New versions are published on [GitHub Releases](https://github.com/Zacaria/float/releases) and the [website](https://zacaria.github.io/float/). Linux builds run from source for development only.

## Features

<p align="center">
  <img src="docs/img/demo.gif" alt="Float pinned over a code editor, a reminder appearing over a document, then a translucent sketch traced through with click-through on" width="100%">
</p>

### Keep the reference on top

Open an image or a whole set (`Cmd/Ctrl+O`) and Float keeps it above your editor, browser or design tool. Each window holds its own image, sets play as a looping slideshow, and **Fit to Image Now** (`Cmd/Ctrl+F`) snaps the window to the picture.

<img src="docs/img/feature-pin.png" alt="A Float window showing a landing page reference above a code editor" width="100%">

### See through it

**Settings › Appearance** changes the real window opacity, not just a dimmed picture, so the work underneath stays readable. Settings open in their own window with `Cmd+,` / `Ctrl+,`.

<img src="docs/img/feature-opacity.png" alt="Float Settings, Appearance tab, with window opacity at 45% over a sketch" width="100%">

### Trace through it

Turn on **Click-through overlay** and your clicks land on the app below, so you can draw over a translucent reference. **Lock aspect ratio** keeps manual resizing to the image's proportions.

<img src="docs/img/feature-click-through.png" alt="Float Settings, Behavior tab, with Click-through overlay on while a sketch is traced underneath" width="100%">

### Get reminded to move

**Reminder mode** shows the next image or video from a folder on a schedule, above everything, and hides the viewers meanwhile. With **Wait until done**, each reminder stays until you choose Done, Skip or Hide, and the Reminder menu counts today's done and skipped.

<img src="docs/img/feature-reminder.png" alt="A squat exercise reminder with Done, Skip and Hide buttons over a document, next to the Reminder settings" width="100%">

<sub>Screenshots and the demo use sample files: a demo landing page, a sketch and public-domain exercise animations.</sub>

More: [all features and shortcuts](docs/usage.md).

## Privacy

At launch, once a day and on four actions such as opening a file, Float sends anonymous usage statistics: never file names or paths. Turn off **Share anonymous usage statistics** in Settings to stop. [What is sent](docs/usage.md#usage-statistics).

## Development

```sh
just tauri-dev    # run the app in dev mode
npm run test:ui   # mocked frontend tests
```

Prerequisites, tests, native verification, packaging and contributing rules are in [docs/development.md](docs/development.md); the release flow is in [docs/releasing.md](docs/releasing.md).

## Contributors

<a href="https://github.com/Zacaria/float/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=Zacaria/float" alt="Contributors to float">
</a>

## License

Float is available under either the [Apache License 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option.
