# Rustyzen

A lightweight, native Rust rewrite of [Ryzen Controller](https://gitlab.com/ryzen-controller-team/ryzen-controller) built without Electron or WebView2, targeting `< 50 MB` RAM usage on Windows while preserving the UIkit-inspired interface and RyzenAdj controls.

## Features
- **CPU / GPU / Power**: Full 12 RyzenAdj tuning options with range sliders, `±1` stepper inputs, hover info cards, validation, and `Apply` / `Create preset` / `Reset` bar.
- **Status**: Live `ryzenadj.exe -i` monitoring with 10-segment Core Temperature and Package Power Consumption gauges plus expandable raw data table.
- **Presets**: Local presets (`Apply`, `Load`, `Delete`) and symmetrical 2×2 Auto-Apply triggers (AC plugged in/out, session unlock, app start).
- **Settings & System Info**: Auto-start via Task Scheduler (`/RL HIGHEST`), minimize on launch, minimize to tray, periodic re-apply, configurable status interval, custom `ryzenadj.exe` path, WMI hardware cards, Light/Dark themes, and 10 languages (including Bahasa Indonesia).
- **Lightweight Footprint**: Native CPU software renderer (`egui` + `softbuffer`) keeping private memory around ~23 MB and total working set under 50 MB.

## Build (Windows GNU Toolchain)
```powershell
cargo test
cargo build --release
```
The release executable (`target/x86_64-pc-windows-gnu/release/rustyzen.exe`) embeds the Windows `requireAdministrator` manifest and copies `bin/` (`ryzenadj.exe`, `libryzenadj.dll`, `WinRing0x64.*`, `inpoutx64.dll`) beside the binary.

## Credits
Original application & donations: [Ryzen Controller Team](https://www.patreon.com/ryzencontrollerteam).
