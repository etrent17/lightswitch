# Apex 3 LED diagnostic/controller

This is a local-only Windows command-line utility for the SteelSeries Apex 3 (`VID_1038`, `PID_161A`). It uses the USB HID interface directly and does not contact SteelSeries, use accounts, or collect telemetry.
Totally offline, totally functional and totally cool.

## Build on Windows

Install Rust with rustup and the Visual Studio C++ build tools, then run:

```powershell
cargo test
cargo build --release
```

## Use

First run without arguments. This only enumerates matching HID interfaces:

```powershell
.\target\release\apex3-led.exe
```

After detection succeeds, explicitly request a test color:

```powershell
.\target\release\apex3-led.exe --color FF0000
```

The initial protocol implementation sends a 32-byte report containing the same RGB value for all ten zones. The protocol is based on independent reverse-engineering work; malformed HID reports can theoretically confuse device firmware, so keep SteelSeries GG closed while testing.

