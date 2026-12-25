# Contributing a Headphone Driver to OpenHeadphone

OpenHeadphone is designed so you can add support for your headphones (Sony, Bose, Sennheiser, Soundcore, Edifier, Nothing, etc.) without touching the React UI.

## How Drivers Work

1. **Discovery**: The OS Bluetooth backend lists paired devices and asks `DriverRegistry::match_by_name(name)` which driver handles the device.
2. **Capabilities**: Your driver returns a `DeviceCapabilities` struct listing its supported noise modes, EQ presets, and boolean features. The UI renders controls automatically.
3. **Session**: Your driver implements `HeadphoneSession` over a platform-agnostic `ByteTransport` (RFCOMM or BLE).

## Quick Ways to Contribute

### Option A: Request Support with a Device SDP Report (No Code Needed)
1. Pair your headphones in Windows Bluetooth Settings and click **Scan Paired Devices** in OpenHeadphone.
2. Click your unsupported device in the sidebar — OpenHeadphone will inspect its live Bluetooth SDP services and RFCOMM channels.
3. Click **Copy Device Report (JSON)** and paste it into a new GitHub Issue (along with your exact headphone model and firmware version).

### Option B: Add a New 1MORE Model via JSON
1MORE headphones share a common wire protocol. To add a new 1MORE model, simply add an entry to `src-tauri/src/drivers/onemore_sonoflow/models.json` with its Bluetooth name prefixes, listen/connection modes, and 10-band EQ frequencies/Q-factors.

### Option C: Implement a New Brand Driver

1. Create a folder under `src-tauri/src/drivers/<brand>/`:
   - `protocol.rs`: Frame encoding/decoding, checksums, command constants, and unit tests.
   - `mod.rs`: Implement `HeadphoneDriver` and `HeadphoneSession`.
2. Declare your driver's prioritized RFCOMM Service UUIDs in `fn rfcomm_service_uuids(&self) -> &'static [&'static str]` (defaults to standard SPP `00001101-0000-1000-8000-00805f9b34fb`).
3. Register your driver in `src-tauri/src/drivers/mod.rs`:
   ```rust
   pub mod mybrand;

   pub fn build_registry() -> DriverRegistry {
       let mut registry = DriverRegistry::new();
       registry.register(Arc::new(onemore_sonoflow::OneMoreSonoFlowDriver));
       registry.register(Arc::new(sony_xm4::SonyXm4Driver));
       registry.register(Arc::new(soundcore::SoundcoreDriver));
       registry.register(Arc::new(mybrand::MyBrandDriver));
       registry
   }
   ```
4. Add unit tests in `protocol.rs` covering packet framing, checksums, and response parsing, then run `cargo test`.

## Safety Rules

- **Never** send firmware-update (OTA/DFU) or factory-reset commands by default.
- Explicitly block dangerous command IDs in your `protocol.rs` (see `src-tauri/src/drivers/onemore_sonoflow/protocol.rs` for an example).
- Use the built-in **Protocol Inspector** (`TX / RX Hex`) to verify packets against captured Android HCI snoop logs or documented open-source specs.
