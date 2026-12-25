pub mod protocol;

use std::collections::HashMap;
use std::sync::Arc;
use async_trait::async_trait;
use tokio::sync::Mutex;

use crate::core::driver::{DriverError, HeadphoneDriver, HeadphoneSession, ProtocolLogger};
use crate::core::transport::ByteTransport;
use crate::core::types::{
    BatteryState, ConnectionModeOption, CustomEqConfig, DeviceCapabilities, DeviceState,
    DriverInfo, EqBandSpec, EqPresetOption, FeatureToggleOption, NoiseModeOption, PacketDirection,
    TransportKind,
};

use protocol::{
    build_outbound, cmd, encode_eq_body, encode_sound_mode, preset_eq_values, SoundcoreParser,
    SOUNDCORE_RFCOMM_UUIDS,
};

pub struct SoundcoreDriver;

const SOUNDCORE_MODELS: &[(&str, &str)] = &[
    ("SPACE Q45", "Space Q45"),
    ("SPACE ONE", "Space One"),
    ("LIFE Q35", "Life Q35"),
    ("LIFE Q30", "Life Q30"),
    ("Q20I", "Q20i"),
    ("LIBERTY 4 NC", "Liberty 4 NC"),
    ("LIBERTY 4", "Liberty 4"),
    ("LIBERTY 3 PRO", "Liberty 3 Pro"),
    ("SPACE A40", "Space A40"),
];

fn soundcore_capabilities(model_name: &str) -> DeviceCapabilities {
    DeviceCapabilities {
        driver_id: "anker-soundcore".to_string(),
        brand: "Soundcore".to_string(),
        model_name: model_name.to_string(),
        transport: TransportKind::Rfcomm,
        verified: false,
        supports_battery: true,
        supports_firmware_version: false,
        noise_modes: vec![
            NoiseModeOption {
                id: "off".to_string(),
                label: "Normal".to_string(),
                description: Some("Noise control off".to_string()),
            },
            NoiseModeOption {
                id: "anc".to_string(),
                label: "Noise Canceling".to_string(),
                description: Some("Active Noise Cancellation".to_string()),
            },
            NoiseModeOption {
                id: "transparency".to_string(),
                label: "Transparency".to_string(),
                description: Some("Fully transparent ambient sound".to_string()),
            },
        ],
        connection_modes: vec![
            ConnectionModeOption {
                id: "standard".to_string(),
                label: "Standard".to_string(),
                description: Some("Default Bluetooth mode".to_string()),
            },
            ConnectionModeOption {
                id: "low_latency".to_string(),
                label: "Gaming Mode".to_string(),
                description: Some("Low-latency audio sync for games".to_string()),
            },
        ],
        eq_presets: vec![
            ("signature", "Soundcore Signature"),
            ("acoustic", "Acoustic"),
            ("bass_booster", "Bass Booster"),
            ("bass_reducer", "Bass Reducer"),
            ("classical", "Classical"),
            ("podcast", "Podcast"),
            ("electronic", "Electronic"),
            ("hip_hop", "Hip-Hop"),
            ("pop", "Pop"),
            ("rock", "Rock"),
            ("treble_reducer", "Treble Reducer"),
            ("custom", "Custom"),
        ]
        .into_iter()
        .map(|(id, label)| EqPresetOption {
            id: id.to_string(),
            label: label.to_string(),
        })
        .collect(),
        custom_eq: Some(CustomEqConfig {
            bands: vec![
                EqBandSpec { hz: 100, label: "100".to_string() },
                EqBandSpec { hz: 200, label: "200".to_string() },
                EqBandSpec { hz: 400, label: "400".to_string() },
                EqBandSpec { hz: 800, label: "800".to_string() },
                EqBandSpec { hz: 1600, label: "1.6k".to_string() },
                EqBandSpec { hz: 3200, label: "3.2k".to_string() },
                EqBandSpec { hz: 6400, label: "6.4k".to_string() },
                EqBandSpec { hz: 12800, label: "12.8k".to_string() },
            ],
            min_db: -6.0,
            max_db: 6.0,
            step_db: 0.5,
            custom_preset_id: Some("custom".to_string()),
        }),
        features: Vec::<FeatureToggleOption>::new(),
    }
}

#[async_trait]
impl HeadphoneDriver for SoundcoreDriver {
    fn id(&self) -> &'static str {
        "anker-soundcore"
    }

    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: self.id().to_string(),
            brand: "Soundcore (Anker)".to_string(),
            models: SOUNDCORE_MODELS
                .iter()
                .map(|(_, display)| (*display).to_string())
                .collect(),
            transport: TransportKind::Rfcomm,
            verified: false,
            notes: "Anker Soundcore RFCOMM protocol (OpenSCQ30 spec): ANC / Transparency / Normal, 8-band Custom EQ (±6 dB) + 11 Presets, Gaming Mode.".to_string(),
        }
    }

    fn match_device(&self, bluetooth_name: &str) -> Option<DeviceCapabilities> {
        let upper = bluetooth_name.trim().to_uppercase();
        for &(pattern, display) in SOUNDCORE_MODELS {
            if upper.contains(pattern) {
                return Some(soundcore_capabilities(display));
            }
        }
        if upper.contains("SOUNDCORE") {
            return Some(soundcore_capabilities(bluetooth_name.trim()));
        }
        None
    }

    fn rfcomm_service_uuids(&self) -> &'static [&'static str] {
        SOUNDCORE_RFCOMM_UUIDS
    }

    async fn connect(
        &self,
        device_id: String,
        device_name: String,
        transport: Arc<dyn ByteTransport>,
        logger: ProtocolLogger,
    ) -> Result<Box<dyn HeadphoneSession>, DriverError> {
        let caps = self
            .match_device(&device_name)
            .unwrap_or_else(|| soundcore_capabilities(&device_name));
        let session = SoundcoreSession::new(device_id, device_name, caps, transport, logger);
        let _ = session.refresh().await;
        Ok(Box::new(session))
    }
}

struct SoundcoreInner {
    state: DeviceState,
    parser: SoundcoreParser,
}

pub struct SoundcoreSession {
    transport: Arc<dyn ByteTransport>,
    logger: ProtocolLogger,
    inner: Mutex<SoundcoreInner>,
}

impl SoundcoreSession {
    fn new(
        device_id: String,
        device_name: String,
        capabilities: DeviceCapabilities,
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
            custom_eq_gains_db: vec![0.0; 8],
            feature_states: HashMap::new(),
        };
        Self {
            transport,
            logger,
            inner: Mutex::new(SoundcoreInner {
                state,
                parser: SoundcoreParser::new(),
            }),
        }
    }

    async fn send_packet(
        &self,
        command: [u8; 2],
        body: &[u8],
        label: &str,
        wait_ms: u64,
    ) -> Result<(), DriverError> {
        let wire = build_outbound(command, body);
        (self.logger)(
            PacketDirection::Tx,
            &wire,
            format!(
                "SOUNDCORE {} (0x{:02X}{:02X})",
                label, command[0], command[1]
            ),
        );
        self.transport.send(&wire).await?;

        if wait_ms > 0 {
            if let Ok(chunk) = self.transport.recv(wait_ms).await {
                let packets = self.inner.lock().await.parser.feed(&chunk);
                for pkt in packets {
                    (self.logger)(
                        PacketDirection::Rx,
                        &pkt.body,
                        format!(
                            "SOUNDCORE RX (0x{:02X}{:02X}) {}B",
                            pkt.command[0],
                            pkt.command[1],
                            pkt.body.len()
                        ),
                    );
                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl HeadphoneSession for SoundcoreSession {
    async fn state(&self) -> DeviceState {
        self.inner.lock().await.state.clone()
    }

    async fn refresh(&self) -> Result<DeviceState, DriverError> {
        let _ = self
            .send_packet(cmd::REQUEST_STATE, &[], "REQUEST_STATE", 1200)
            .await;
        Ok(self.state().await)
    }

    async fn set_noise_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let body = encode_sound_mode(mode_id).ok_or_else(|| {
            DriverError::Unsupported(format!("Unknown Soundcore mode: {}", mode_id))
        })?;
        self.send_packet(cmd::SET_SOUND_MODES, &body, "SET_SOUND_MODES", 400)
            .await?;
        self.inner.lock().await.state.active_noise_mode = Some(mode_id.to_string());
        Ok(self.state().await)
    }

    async fn set_connection_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let gaming = match mode_id {
            "standard" => 0x00,
            "low_latency" => 0x01,
            other => {
                return Err(DriverError::Unsupported(format!(
                    "Unknown Soundcore connection mode: {}",
                    other
                )))
            }
        };
        self.send_packet(cmd::SET_GAMING_MODE, &[gaming], "SET_GAMING_MODE", 400)
            .await?;
        self.inner.lock().await.state.active_connection_mode = Some(mode_id.to_string());
        Ok(self.state().await)
    }

    async fn set_eq_preset(&self, preset_id: &str) -> Result<DeviceState, DriverError> {
        let (wire_id, bands) = preset_eq_values(preset_id).ok_or_else(|| {
            DriverError::Unsupported(format!("Unknown Soundcore preset: {}", preset_id))
        })?;
        let body = encode_eq_body(wire_id, &bands);
        self.send_packet(cmd::SET_EQUALIZER, &body, "SET_EQ_PRESET", 400)
            .await?;
        {
            let mut inner = self.inner.lock().await;
            inner.state.active_eq_preset = Some(preset_id.to_string());
            inner.state.custom_eq_gains_db = bands.to_vec();
        }
        Ok(self.state().await)
    }

    async fn set_custom_eq(&self, gains_db: Vec<f32>) -> Result<DeviceState, DriverError> {
        if gains_db.len() != 8 {
            return Err(DriverError::Unsupported(format!(
                "Soundcore EQ expects 8 bands, got {}",
                gains_db.len()
            )));
        }
        let body = encode_eq_body(0xFEFE, &gains_db);
        self.send_packet(cmd::SET_EQUALIZER, &body, "SET_CUSTOM_EQ", 400)
            .await?;
        {
            let mut inner = self.inner.lock().await;
            inner.state.active_eq_preset = Some("custom".to_string());
            inner.state.custom_eq_gains_db = gains_db;
        }
        Ok(self.state().await)
    }

    async fn set_feature(&self, feature_id: &str, _enabled: bool) -> Result<DeviceState, DriverError> {
        Err(DriverError::Unsupported(format!(
            "Soundcore feature not implemented: {}",
            feature_id
        )))
    }

    async fn disconnect(&self) -> Result<(), DriverError> {
        self.transport.close().await?;
        self.inner.lock().await.state.connected = false;
        Ok(())
    }
}
