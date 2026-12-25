pub mod protocol;

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use async_trait::async_trait;
use serde::Deserialize;
use tokio::sync::Mutex;

use crate::core::driver::{DriverError, HeadphoneDriver, HeadphoneSession, ProtocolLogger};
use crate::core::transport::{ByteTransport, TransportError};
use crate::core::types::{
    BatteryState, ConnectionModeOption, CustomEqConfig, DeviceCapabilities, DeviceState,
    DriverInfo, EqBandSpec, EqPresetOption, FeatureToggleOption, NoiseModeOption, PacketDirection,
    TransportKind,
};

use protocol::{
    cmd, connection_mode_to_wire, format_hz_label, listen_mode_to_wire, wire_to_connection_mode,
    wire_to_listen_mode, EqProfileSpec, Frame, FrameParser, OneMoreDeviceInfo,
};

const MODELS_JSON: &str = include_str!("models.json");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JsonEqBands {
    hz: [u16; 10],
    q: [u16; 10],
    zero: u16,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OneMoreModelDef {
    bluetooth_names: Vec<String>,
    model_name: String,
    verified: bool,
    listen_modes: Vec<String>,
    connection_modes: Vec<String>,
    dual_device: bool,
    spatial_audio: bool,
    eq_bands: Option<JsonEqBands>,
}

fn catalog() -> &'static [OneMoreModelDef] {
    static CATALOG: OnceLock<Vec<OneMoreModelDef>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(MODELS_JSON).expect("valid embedded 1MORE models.json catalog")
    })
}

fn find_model(bluetooth_name: &str) -> Option<&'static OneMoreModelDef> {
    let trimmed = bluetooth_name.trim();
    // Exact case match first (e.g. "1MORE PistonBuds PRO" vs "1MORE PistonBuds Pro").
    if let Some(m) = catalog()
        .iter()
        .find(|m| m.bluetooth_names.iter().any(|n| n == trimmed))
    {
        return Some(m);
    }
    // Case-insensitive fallback.
    catalog().iter().find(|m| {
        m.bluetooth_names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(trimmed))
    })
}

pub struct OneMoreSonoFlowDriver;

fn spatial_audio_feature() -> FeatureToggleOption {
    FeatureToggleOption {
        id: "spatial_audio".to_string(),
        label: "Spatial Audio".to_string(),
        description: "Immersive 3D spatial sound processing on the headphones.".to_string(),
        triggers_reboot: false,
    }
}

fn noise_mode_option(id: &str) -> NoiseModeOption {
    match id {
        "off" => NoiseModeOption {
            id: "off".to_string(),
            label: "Off".to_string(),
            description: Some("Standard passive isolation".to_string()),
        },
        "anc_strong" => NoiseModeOption {
            id: "anc_strong".to_string(),
            label: "Active Noise Cancellation".to_string(),
            description: Some("QuietMax hybrid ANC".to_string()),
        },
        "anc_mild" => NoiseModeOption {
            id: "anc_mild".to_string(),
            label: "Mild ANC".to_string(),
            description: Some("Lighter noise reduction for quiet rooms".to_string()),
        },
        "wind_reduction" => NoiseModeOption {
            id: "wind_reduction".to_string(),
            label: "Wind Reduction".to_string(),
            description: Some("Suppresses outdoor wind noise".to_string()),
        },
        "transparency" => NoiseModeOption {
            id: "transparency".to_string(),
            label: "Transparency".to_string(),
            description: Some("Let ambient sound through".to_string()),
        },
        other => NoiseModeOption {
            id: other.to_string(),
            label: other.to_string(),
            description: None,
        },
    }
}

fn connection_mode_option(id: &str) -> ConnectionModeOption {
    match id {
        "standard" => ConnectionModeOption {
            id: "standard".to_string(),
            label: "Stable Connection".to_string(),
            description: Some("Balanced latency & range (AAC/SBC)".to_string()),
        },
        "low_latency" => ConnectionModeOption {
            id: "low_latency".to_string(),
            label: "Gaming (Low Latency)".to_string(),
            description: Some("Reduced audio delay for games & video".to_string()),
        },
        "ldac" => ConnectionModeOption {
            id: "ldac".to_string(),
            label: "Sound Quality (LDAC)".to_string(),
            description: Some("High-bitrate Hi-Res LDAC codec (restarts Bluetooth link)".to_string()),
        },
        other => ConnectionModeOption {
            id: other.to_string(),
            label: other.to_string(),
            description: None,
        },
    }
}

fn standard_eq_presets(has_custom: bool) -> Vec<EqPresetOption> {
    let mut list = vec![
        ("0", "Studio"),
        ("1", "Bass Reducer"),
        ("2", "Bass Booster"),
        ("3", "Acoustic"),
        ("4", "Classical"),
        ("5", "Podcast"),
        ("6", "Deep"),
        ("7", "Electronic"),
        ("8", "Hip-Hop"),
        ("9", "Lounge"),
        ("10", "Pop"),
        ("11", "Vocal Booster"),
    ];
    if has_custom {
        list.push(("12", "Custom"));
    }
    list.into_iter()
        .map(|(id, label)| EqPresetOption {
            id: id.to_string(),
            label: label.to_string(),
        })
        .collect()
}

fn capabilities_from_def(def: &OneMoreModelDef) -> (DeviceCapabilities, Option<EqProfileSpec>) {
    let mut features = Vec::new();
    if def.dual_device {
        features.push(FeatureToggleOption {
            id: "dual_device".to_string(),
            label: "Dual-Device Connection".to_string(),
            description:
                "Connect to two Bluetooth devices simultaneously (restarts headphones when toggled)."
                    .to_string(),
            triggers_reboot: true,
        });
    }
    if def.spatial_audio {
        features.push(spatial_audio_feature());
    }

    let eq_spec = def.eq_bands.as_ref().map(|b| EqProfileSpec {
        hz: b.hz,
        q: b.q,
        zero: b.zero,
    });

    let custom_eq = eq_spec.map(|spec| CustomEqConfig {
        bands: spec
            .hz
            .iter()
            .map(|&hz| EqBandSpec {
                hz,
                label: format_hz_label(hz),
            })
            .collect(),
        min_db: -3.0,
        max_db: 3.0,
        step_db: 0.1,
        custom_preset_id: Some("12".to_string()),
    });

    let caps = DeviceCapabilities {
        driver_id: "1more-sonoflow".to_string(),
        brand: "1MORE".to_string(),
        model_name: def.model_name.clone(),
        transport: TransportKind::Rfcomm,
        verified: def.verified,
        supports_battery: true,
        supports_firmware_version: true,
        noise_modes: def
            .listen_modes
            .iter()
            .map(|m| noise_mode_option(m))
            .collect(),
        connection_modes: def
            .connection_modes
            .iter()
            .map(|m| connection_mode_option(m))
            .collect(),
        eq_presets: standard_eq_presets(custom_eq.is_some()),
        custom_eq,
        features,
    };

    (caps, eq_spec)
}

fn generic_1more_capabilities(name: &str) -> (DeviceCapabilities, Option<EqProfileSpec>) {
    let spec = EqProfileSpec::SONOFLOW_HC905;
    let caps = DeviceCapabilities {
        driver_id: "1more-sonoflow".to_string(),
        brand: "1MORE".to_string(),
        model_name: name.to_string(),
        transport: TransportKind::Rfcomm,
        verified: false,
        supports_battery: true,
        supports_firmware_version: true,
        noise_modes: vec![
            noise_mode_option("off"),
            noise_mode_option("anc_strong"),
            noise_mode_option("transparency"),
        ],
        connection_modes: vec![
            connection_mode_option("standard"),
            connection_mode_option("low_latency"),
        ],
        eq_presets: standard_eq_presets(true),
        custom_eq: Some(CustomEqConfig {
            bands: spec
                .hz
                .iter()
                .map(|&hz| EqBandSpec {
                    hz,
                    label: format_hz_label(hz),
                })
                .collect(),
            min_db: -3.0,
            max_db: 3.0,
            step_db: 0.1,
            custom_preset_id: Some("12".to_string()),
        }),
        features: vec![],
    };
    (caps, Some(spec))
}

#[async_trait]
impl HeadphoneDriver for OneMoreSonoFlowDriver {
    fn id(&self) -> &'static str {
        "1more-sonoflow"
    }

    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: self.id().to_string(),
            brand: "1MORE".to_string(),
            models: catalog().iter().map(|m| m.model_name.clone()).collect(),
            transport: TransportKind::Rfcomm,
            verified: true,
            notes: "Data-driven RFCOMM SPP protocol (models.json): Battery, Firmware, ANC/Transparency, Gaming Low-Latency & LDAC, 12 EQ presets + 10-band Custom EQ, Dual-Device, Spatial Audio. OTA channels & firmware commands strictly blocked.".to_string(),
        }
    }

    fn match_device(&self, bluetooth_name: &str) -> Option<DeviceCapabilities> {
        if let Some(def) = find_model(bluetooth_name) {
            return Some(capabilities_from_def(def).0);
        }
        let trimmed = bluetooth_name.trim();
        if trimmed.to_uppercase().starts_with("1MORE") {
            return Some(generic_1more_capabilities(trimmed).0);
        }
        None
    }

    async fn connect(
        &self,
        device_id: String,
        device_name: String,
        transport: Arc<dyn ByteTransport>,
        logger: ProtocolLogger,
    ) -> Result<Box<dyn HeadphoneSession>, DriverError> {
        let (caps, eq_spec) = match find_model(&device_name) {
            Some(def) => capabilities_from_def(def),
            None => generic_1more_capabilities(&device_name),
        };

        let session = OneMoreSession::new(
            device_id,
            device_name,
            caps,
            eq_spec.unwrap_or(EqProfileSpec::SONOFLOW_HC905),
            transport,
            logger,
        );
        let handshake_ok = session.handshake().await;
        if let Err(e) = session.refresh().await {
            if !handshake_ok {
                return Err(e);
            }
        }
        Ok(Box::new(session))
    }
}

struct SessionInner {
    state: DeviceState,
    eq_spec: EqProfileSpec,
    eq_flags: [u8; 10],
    seq: u16,
    parser: FrameParser,
}

pub struct OneMoreSession {
    transport: Arc<dyn ByteTransport>,
    logger: ProtocolLogger,
    inner: Mutex<SessionInner>,
}

impl OneMoreSession {
    fn new(
        device_id: String,
        device_name: String,
        capabilities: DeviceCapabilities,
        eq_spec: EqProfileSpec,
        transport: Arc<dyn ByteTransport>,
        logger: ProtocolLogger,
    ) -> Self {
        let state = DeviceState {
            device_id,
            device_name,
            connected: true,
            capabilities,
            battery: BatteryState::default(),
            firmware_version: None,
            active_noise_mode: None,
            active_connection_mode: None,
            active_eq_preset: None,
            custom_eq_gains_db: vec![0.0; 10],
            feature_states: HashMap::new(),
        };
        Self {
            transport,
            logger,
            inner: Mutex::new(SessionInner {
                state,
                eq_spec,
                eq_flags: [0x01; 10],
                seq: 0,
                parser: FrameParser::new(),
            }),
        }
    }

    async fn handshake(&self) -> bool {
        self.request(cmd::HANDSHAKE, vec![0x01], 1000).await.is_ok()
    }

    async fn request(
        &self,
        command: u16,
        payload: Vec<u8>,
        timeout_ms: u64,
    ) -> Result<Frame, DriverError> {
        if cmd::is_forbidden(command) {
            return Err(DriverError::ForbiddenCommand(format!("0x{:04X}", command)));
        }

        let frame = {
            let mut inner = self.inner.lock().await;
            let seq = inner.seq;
            inner.seq = inner.seq.wrapping_add(1);
            Frame::request(command, seq, payload)
        };

        let raw = frame.to_bytes();
        (self.logger)(
            PacketDirection::Tx,
            &raw,
            format!(
                "{} (0x{:04X}) seq={}",
                cmd::name(command),
                command,
                frame.sequence,
            ),
        );

        self.transport.send(&raw).await?;

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
        loop {
            let remaining = deadline
                .saturating_duration_since(tokio::time::Instant::now())
                .as_millis() as u64;
            if remaining == 0 {
                return Err(DriverError::Transport(TransportError::ReadFailed(format!(
                    "Timeout waiting for reply to 0x{:04X}",
                    command
                ))));
            }

            let chunk = self.transport.recv(remaining).await?;
            let (frames, discarded) = {
                let mut inner = self.inner.lock().await;
                let frames = inner.parser.feed(&chunk);
                (frames, inner.parser.take_discarded())
            };
            if !discarded.is_empty() {
                (self.logger)(
                    PacketDirection::Info,
                    &discarded,
                    format!("Parser skipped {} unframed byte(s)", discarded.len()),
                );
            }

            let mut matched: Option<Frame> = None;
            for rx in frames {
                let rx_bytes = rx.to_bytes();
                let solicited = rx.is_response() && rx.command == command && matched.is_none();
                (self.logger)(
                    PacketDirection::Rx,
                    &rx_bytes,
                    format!(
                        "{} (0x{:04X}) payload={}B{}",
                        cmd::name(rx.command),
                        rx.command,
                        rx.payload.len(),
                        if solicited { "" } else { " [unsolicited]" }
                    ),
                );
                self.apply_frame(&rx).await;
                if solicited {
                    matched = Some(rx);
                }
            }
            if let Some(frame) = matched {
                return Ok(frame);
            }
        }
    }

    async fn apply_frame(&self, frame: &Frame) {
        let mut inner = self.inner.lock().await;
        match frame.command {
            cmd::DEVICE_INFO => {
                if let Some(info) = OneMoreDeviceInfo::parse(&frame.payload) {
                    inner.state.battery.primary_percent = Some(info.left_battery);
                    inner.state.firmware_version = Some(info.left_version);
                }
            }
            cmd::GET_LISTEN_MODE => {
                if let Some(&val) = frame.payload.first() {
                    if let Some(mode_id) = wire_to_listen_mode(val) {
                        inner.state.active_noise_mode = Some(mode_id.to_string());
                    }
                }
            }
            cmd::GET_CONNECTION_MODE => {
                if let Some(&val) = frame.payload.first() {
                    if let Some(mode_id) = wire_to_connection_mode(val) {
                        inner.state.active_connection_mode = Some(mode_id.to_string());
                    }
                }
            }
            cmd::GET_EQ_PRESET => {
                if let Some(&val) = frame.payload.first() {
                    inner.state.active_eq_preset = Some(val.to_string());
                }
            }
            cmd::GET_CUSTOM_EQ => {
                let spec = inner.eq_spec;
                if let Some((gains, flags)) = spec.parse_reply(&frame.payload) {
                    inner.state.custom_eq_gains_db = gains;
                    inner.eq_flags = flags;
                }
            }
            cmd::GET_DUAL_DEVICE => {
                if let Some(&val) = frame.payload.first() {
                    inner
                        .state
                        .feature_states
                        .insert("dual_device".to_string(), val != 0);
                }
            }
            cmd::GET_SPATIAL_AUDIO => {
                if let Some(&val) = frame.payload.first() {
                    if !inner
                        .state
                        .capabilities
                        .features
                        .iter()
                        .any(|f| f.id == "spatial_audio")
                    {
                        inner
                            .state
                            .capabilities
                            .features
                            .push(spatial_audio_feature());
                    }
                    inner
                        .state
                        .feature_states
                        .insert("spatial_audio".to_string(), val != 0);
                }
            }
            _ => {}
        }
    }
}

#[async_trait]
impl HeadphoneSession for OneMoreSession {
    async fn state(&self) -> DeviceState {
        self.inner.lock().await.state.clone()
    }

    async fn refresh(&self) -> Result<DeviceState, DriverError> {
        let (has_custom_eq, eq_get_payload) = {
            let inner = self.inner.lock().await;
            (
                inner.state.capabilities.custom_eq.is_some(),
                inner.eq_spec.encode_get_payload(),
            )
        };
        let mut reads: Vec<(u16, Vec<u8>, u64)> = vec![
            (cmd::DEVICE_INFO, vec![], 3000),
            (cmd::GET_LISTEN_MODE, vec![], 2000),
            (cmd::GET_CONNECTION_MODE, vec![], 1500),
            (cmd::GET_EQ_PRESET, vec![], 2000),
        ];
        if has_custom_eq {
            reads.push((cmd::GET_CUSTOM_EQ, eq_get_payload, 2000));
        }
        reads.push((cmd::GET_DUAL_DEVICE, vec![], 2000));
        reads.push((cmd::GET_SPATIAL_AUDIO, vec![], 1000));

        let mut answered = 0;
        let mut last_err: Option<DriverError> = None;
        for (command, payload, timeout_ms) in reads {
            tokio::time::sleep(std::time::Duration::from_millis(180)).await;
            match self.request(command, payload, timeout_ms).await {
                Ok(_) => answered += 1,
                Err(e) => {
                    (self.logger)(
                        PacketDirection::Info,
                        &[],
                        format!("No reply to {} (0x{:04X}): {}", cmd::name(command), command, e),
                    );
                    last_err = Some(e);
                }
            }
        }
        if answered == 0 {
            if let Some(e) = last_err {
                return Err(e);
            }
        }
        Ok(self.state().await)
    }

    async fn set_noise_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let wire = listen_mode_to_wire(mode_id)
            .ok_or_else(|| DriverError::Unsupported(format!("Unknown noise mode: {}", mode_id)))?;
        let reply = self.request(cmd::SET_LISTEN_MODE, vec![wire], 3000).await?;
        if reply.payload.first().copied() != Some(0x01) {
            return Err(DriverError::Rejected(format!(
                "SET_LISTEN_MODE rejected: {:?}",
                reply.payload
            )));
        }
        let _ = self.request(cmd::GET_LISTEN_MODE, vec![], 2000).await;
        Ok(self.state().await)
    }

    async fn set_connection_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let wire = connection_mode_to_wire(mode_id).ok_or_else(|| {
            DriverError::Unsupported(format!("Unknown connection mode: {}", mode_id))
        })?;
        let reply = self
            .request(cmd::SET_CONNECTION_MODE, vec![wire], 3000)
            .await?;
        if reply.payload.first().copied() != Some(0x01) {
            return Err(DriverError::Rejected(format!(
                "SET_CONNECTION_MODE rejected: {:?}",
                reply.payload
            )));
        }
        {
            let mut inner = self.inner.lock().await;
            inner.state.active_connection_mode = Some(mode_id.to_string());
        }
        let _ = self.request(cmd::GET_CONNECTION_MODE, vec![], 1500).await;
        Ok(self.state().await)
    }

    async fn set_eq_preset(&self, preset_id: &str) -> Result<DeviceState, DriverError> {
        let wire: u8 = preset_id
            .parse()
            .map_err(|_| DriverError::Unsupported(format!("Invalid EQ preset ID: {}", preset_id)))?;
        let reply = self.request(cmd::SET_EQ_PRESET, vec![wire], 3000).await?;
        if reply.payload.first().copied() != Some(0x01) {
            return Err(DriverError::Rejected(format!(
                "SET_EQ_PRESET rejected: {:?}",
                reply.payload
            )));
        }
        let _ = self.request(cmd::GET_EQ_PRESET, vec![], 2000).await;
        Ok(self.state().await)
    }

    async fn set_custom_eq(&self, gains_db: Vec<f32>) -> Result<DeviceState, DriverError> {
        if gains_db.len() != 10 {
            return Err(DriverError::Unsupported(format!(
                "Expected 10 EQ bands, got {}",
                gains_db.len()
            )));
        }

        let (already_custom, set_payload, get_payload) = {
            let inner = self.inner.lock().await;
            let already = inner.state.active_eq_preset.as_deref() == Some("12");
            let set_p = inner.eq_spec.encode_set_payload(&gains_db, &inner.eq_flags);
            let get_p = inner.eq_spec.encode_get_payload();
            (already, set_p, get_p)
        };

        if !already_custom {
            let preset_reply = self
                .request(cmd::SET_EQ_PRESET, vec![cmd::PRESET_CUSTOM_EQ], 3000)
                .await?;
            if preset_reply.payload.first().copied() != Some(0x01) {
                return Err(DriverError::Rejected(format!(
                    "SET_EQ_PRESET(Custom) rejected: {:?}",
                    preset_reply.payload
                )));
            }
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        }

        let reply = self.request(cmd::SET_CUSTOM_EQ, set_payload, 3000).await?;
        if reply.payload.first().copied() != Some(0x01) {
            return Err(DriverError::Rejected(format!(
                "SET_CUSTOM_EQ rejected: {:?}",
                reply.payload
            )));
        }

        {
            let mut inner = self.inner.lock().await;
            inner.state.active_eq_preset = Some("12".to_string());
            inner.state.custom_eq_gains_db = gains_db;
        }

        let _ = self.request(cmd::GET_EQ_PRESET, vec![], 1500).await;
        let _ = self.request(cmd::GET_CUSTOM_EQ, get_payload, 2000).await;
        Ok(self.state().await)
    }

    async fn set_feature(&self, feature_id: &str, enabled: bool) -> Result<DeviceState, DriverError> {
        let wire = if enabled { 0x01 } else { 0x00 };
        match feature_id {
            "dual_device" => {
                let reply = self.request(cmd::SET_DUAL_DEVICE, vec![wire], 3000).await?;
                if reply.payload.first().copied() != Some(0x01) {
                    return Err(DriverError::Rejected(format!(
                        "SET_DUAL_DEVICE rejected: {:?}",
                        reply.payload
                    )));
                }
                let mut inner = self.inner.lock().await;
                inner
                    .state
                    .feature_states
                    .insert("dual_device".to_string(), enabled);
                Ok(inner.state.clone())
            }
            "spatial_audio" => {
                let reply = self.request(cmd::SET_SPATIAL_AUDIO, vec![wire], 3000).await?;
                if reply.payload.first().copied() != Some(0x01) {
                    return Err(DriverError::Rejected(format!(
                        "SET_SPATIAL_AUDIO rejected: {:?}",
                        reply.payload
                    )));
                }
                let _ = self.request(cmd::GET_SPATIAL_AUDIO, vec![], 1500).await;
                Ok(self.state().await)
            }
            other => Err(DriverError::Unsupported(format!(
                "Unknown feature: {}",
                other
            ))),
        }
    }

    async fn disconnect(&self) -> Result<(), DriverError> {
        self.transport.close().await?;
        let mut inner = self.inner.lock().await;
        inner.state.connected = false;
        Ok(())
    }
}
