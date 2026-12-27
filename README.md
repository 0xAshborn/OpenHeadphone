# OpenHeadphone

An **open-source, universal desktop application** to configure Bluetooth headphones (ANC, Transparency, Equalizer presets, Dual-Device, battery & firmware telemetry) without needing a smartphone companion app.

Built with **Tauri v2 (Rust)** + **React / TypeScript / Tailwind CSS v4 / shadcn/ui**, designed from day one around a modular **driver architecture** so the community can easily add support for any brand or model.

## Highlights

- **macOS-Inspired Native Desktop UI**: Crisp Light Mode and **True OLED Black** Dark Mode (`#000000`) built with **shadcn/ui** & Radix primitives, frameless window chrome, and native right-click handling.
- **3D Product Renders & Colorway Picker**: 111 optimized transparent WebP mockups across all 46 supported 1MORE, Xiaomi/Redmi, Sony, and Anker Soundcore models with per-device colorway swatches saved locally.
- **Real Bluetooth Hardware Control**: Zero cloud accounts, zero telemetry, direct Classic Bluetooth RFCOMM communication on Windows.

## Supported Devices

| Brand | Models | Transport | Status | Features |
| :--- | :--- | :--- | :--- | :--- |
| **1MORE** | **16 models via [`models.json`](src-tauri/src/drivers/onemore_sonoflow/models.json)** — SonoFlow Pro (`HQ51`), SonoFlow (`HC905`), SonoFlow SE (`HQ30`), SonoFlow S (`HQ31`), Evo, Aero, ComfoBuds Pro / Mini / Z, ColorBuds 2, PistonBuds Pro / Q30, Q20, Fit Open S70, etc. | Classic BT RFCOMM (`0x1101`) | **Hardware Verified** (`HQ51` FW 1.2.2) | Battery, Firmware, ANC / Transparency / Off, Gaming Low Latency / LDAC, 12 EQ Presets, 10-Band Custom EQ, Dual-Device, Spatial Audio |
| **Xiaomi / Redmi** | **11 models** — Redmi Buds 4 Active (`M2232E1`), 3 Pro, 4 Pro, 5, 5 Pro, 6, 6 Pro, 6 Active, 6 Lite, REDMI Buds 8, 8 Active (+ generic fallback) | Classic BT RFCOMM (`0xFD2D` MMA) | **Hardware Verified** (`Redmi Buds 4 Active` FW 0.6.1.3) | Mutual SAFER+ auth, L/R/Case Battery, Firmware, Low Latency, Find Earbuds, ANC / Transparency, EQ Presets & 10-Band Custom EQ |
| **Sony** | **10 models** — WH-1000XM3 / XM4 / XM5 / XM6, WF-1000XM4 / XM5, ULT WEAR, WH-XB910N, WH-CH720N, LinkBuds S | Classic BT RFCOMM (MDR v1/v2) | **Implemented** (community hardware testing) | Battery, Firmware, ANC / Ambient Sound / Off, 5-Band Custom EQ + Presets, DSEE Extreme |
| **Anker Soundcore** | **9 models** — Life Q30 / Q35, Q20i, Space Q45 / One / A40, Liberty 3 Pro / 4 / 4 NC | Classic BT RFCOMM (Soundcore SPP) | **Implemented** (community hardware testing) | ANC / Transparency / Normal, 8-Band Custom EQ (±6 dB) + 11 Presets, Gaming Low Latency |

> **Safety First:** For 1MORE headphones, OpenHeadphone explicitly skips any RFCOMM service named `OTA` and blocks dangerous firmware-update / delete commands (`0x0049`, `0x004F`, `0x0071`–`0x0073`).

## Architecture

- **Capability-Driven UI (`src/`)**: The React frontend never hardcodes headphone brands. Every Rust driver declares a `DeviceCapabilities` struct (noise modes, connection modes, EQ presets, custom EQ bands, feature toggles), and the UI renders controls dynamically.
- **Data-Driven Model Catalogs**: Brands with shared wire protocols (like 1MORE's [`models.json`](src-tauri/src/drivers/onemore_sonoflow/models.json)) add new headphone models by appending a JSON entry — no Rust code changes required.
- **Modular Driver Trait (`src-tauri/src/core/driver.rs`)**: Adding a new headphone brand requires implementing `HeadphoneDriver` and `HeadphoneSession` and registering it in `src-tauri/src/drivers/mod.rs`.
- **Device SDP Report Inspector**: Clicking any unsupported paired Bluetooth device queries its live SDP RFCOMM services and UUIDs and exports a clean JSON report you can paste into a GitHub Issue to request or contribute a driver.
- **Cross-Platform Transport (`src-tauri/src/core/bluetooth/`)**:
  - **Windows**: Native WinRT uncached SDP inspection + Win32 Winsock2 `AF_BTH` (`BTHPROTO_RFCOMM`) with automatic OTA-channel filtering and transparent RFCOMM reconnect.
  - **Linux / macOS**: Clean platform hooks ready for BlueZ (`bluer`) and `IOBluetooth`.
- **Native System Tray Quick Controls**: Closing the window hides OpenHeadphone to the Windows system tray while keeping the Bluetooth link alive. Hover for live battery & ANC telemetry, left-click to show/hide, or right-click to switch Noise Control, Connection Mode, or Low Latency without opening the window.
- **Live Protocol Inspector**: Built-in TX/RX hex console to help contributors debug and reverse-engineer new headphone protocols.

## Development

### Prerequisites
- [Node.js](https://nodejs.org/) (v20+) and [pnpm](https://pnpm.io/)
- [Rust & Cargo](https://rustup.rs/) (for the native Tauri desktop app)
- Windows: Visual Studio C++ Build Tools & WebView2 (pre-installed on Windows 10/11)

### Run Native Desktop App (with Real Windows Bluetooth)
```powershell
pnpm install
.\dev.ps1
# or: pnpm tauri dev
```

### Run Rust Protocol Unit Tests
```bash
cd src-tauri
cargo test
```

## Contributing a New Headphone Driver

See [CONTRIBUTING.md](CONTRIBUTING.md) for a step-by-step guide to implementing and registering a new headphone driver.

## Acknowledgements

1MORE SonoFlow protocol documentation builds upon the open-source reverse-engineering work of [Gadgetbridge](https://gadgetbridge.org/), PairFree, and [jfexyz/1MAS](https://github.com/jfexyz/1MAS).

## License

MIT — see [LICENSE](LICENSE).
