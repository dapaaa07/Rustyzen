# Rustyzen

A lightweight, native Rust rewrite of [Ryzen Controller](https://gitlab.com/ryzen-controller-team/ryzen-controller) built without Electron or WebView2, keeping RAM usage around **~22 MB** on Windows while preserving the UIkit-inspired interface and RyzenAdj controls.

## Screenshots

### Low Memory Footprint (~22.4 MB in Task Manager)
![Rustyzen Task Manager Memory Usage](docs/screenshots/memory-usage.png)

### CPU / GPU / Power Controls
![Rustyzen CPU Tab](docs/screenshots/cpu-tab.png)

### Presets & Auto-Apply
![Rustyzen Presets Tab](docs/screenshots/presets-tab.png)

## Features
- **CPU / GPU / Power**: Full 12 RyzenAdj tuning options with range sliders, `±1` stepper inputs, hover info cards, validation, and `Apply` / `Create preset` / `Reset` bar.
- **Status**: Live `ryzenadj.exe -i` monitoring with 10-segment Core Temperature and Package Power Consumption gauges plus expandable raw data table.
- **Presets**: Local presets (`Apply`, `Load`, `Delete`) and symmetrical 2×2 Auto-Apply triggers (AC plugged in/out, session unlock, app start).
- **Settings & System Info**: Auto-start via Task Scheduler (`/RL HIGHEST`), minimize on launch, minimize to tray, periodic re-apply, configurable status interval, custom `ryzenadj.exe` path, WMI hardware cards, Light/Dark themes, and 10 languages (including Bahasa Indonesia).
- **Auto-Update**: Automatic GitHub Releases update check on startup / every 6 hours, manual check button in Settings, and 1-click Download & Update.
- **Lightweight Footprint**: Native CPU software renderer (`egui` + `softbuffer`) keeping memory usage ~22.4 MB in Windows Task Manager.

## Download
Grab the latest release from the [Releases](https://github.com/dapaaa07/Rustyzen/releases) page, extract the `.zip`, and run `rustyzen.exe` (Administrator elevation is requested automatically).

## Build (Windows GNU Toolchain)
```powershell
cargo test
cargo build --release
```
The release executable (`target/x86_64-pc-windows-gnu/release/rustyzen.exe`) embeds the Windows `requireAdministrator` manifest and copies `bin/` (`ryzenadj.exe`, `libryzenadj.dll`, `WinRing0x64.*`, `inpoutx64.dll`) beside the binary.

### Build Installer (NSIS)
```powershell
& "C:\Program Files (x86)\NSIS\makensis.exe" /DVERSION=0.1.1 installer/rustyzen.nsi
```
Outputs `target/release-pkg/Rustyzen-v0.1.1-Setup.exe`.

## Credits
Original application & donations: [Ryzen Controller Team](https://www.patreon.com/ryzencontrollerteam).
