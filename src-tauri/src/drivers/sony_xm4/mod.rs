pub mod protocol;

use std::collections::HashMap;
use std::sync::Arc;
use async_trait::async_trait;
use tokio::sync::Mutex;

use crate::core::driver::{DriverError, HeadphoneDriver, HeadphoneSession, ProtocolLogger};
use crate::core::transport::{ByteTransport, TransportError};
use crate::core::types::{
    BatteryState, ConnectionModeOption, CustomEqConfig, DeviceCapabilities, DeviceState,
    DriverInfo, EqBandSpec, EqPresetOption, FeatureToggleOption, NoiseModeOption, PacketDirection,
    TransportKind,
};

use protocol::{
    cmd, data_type, encode_ncasm_set, eq_preset_to_wire, wire_to_eq_preset, MdrFrame, MdrParser,
    SONY_MDR_UUIDS,
};

pub struct SonyXm4Driver;

const SUPPORTED_SONY_PATTERNS: &[(&str, &str)] = &[
    ("WH-1000XM6", "WH-1000XM6"),
    ("WH-1000XM5", "WH-1000XM5"),
    ("WH-1000XM4", "WH-1000XM4"),
    ("WH-1000XM3", "WH-1000XM3"),
    ("WF-1000XM5", "WF-1000XM5"),
    ("WF-1000XM4", "WF-1000XM4"),
    ("ULT WEAR", "ULT WEAR"),
    ("WH-XB910N", "WH-XB910N"),
    ("WH-CH720N", "WH-CH720N"),
    ("LINKBUDS S", "LinkBuds S"),
];

fn sony_capabilities(model_name: &str) -> DeviceCapabilities {
    DeviceCapabilities {
        driver_id: "sony-mdr".to_string(),
        brand: "Sony".to_string(),
        model_name: model_name.to_string(),
        transport: TransportKind::Rfcomm,
        verified: false,
        supports_battery: true,
        supports_firmware_version: true,
        noise_modes: vec![
            NoiseModeOption {
                id: "off".to_string(),
                label: "Off".to_string(),
                description: Some("Noise control disabled".to_string()),
            },
            NoiseModeOption {
                id: "anc".to_string(),
                label: "Noise Canceling".to_string(),
                description: Some("Sony Active Noise Cancellation".to_string()),
            },
            NoiseModeOption {
                id: "ambient".to_string(),
                label: "Ambient Sound".to_string(),
                description: Some("Hear surroundings clearly".to_string()),
            },
        ],
        connection_modes: vec![
            ConnectionModeOption {
                id: "sound_quality".to_string(),
                label: "Priority on Sound Quality".to_string(),
                description: Some("Higher bitrate (LDAC / AAC)".to_string()),
            },
            ConnectionModeOption {
                id: "stable".to_string(),
                label: "Priority on Stable Connection".to_string(),
                description: Some("Lower dropouts in busy RF environments".to_string()),
            },
        ],
        eq_presets: vec![
            ("off", "Off"),
            ("bright", "Bright"),
            ("excited", "Excited"),
            ("mellow", "Mellow"),
            ("relaxed", "Relaxed"),
            ("vocal", "Vocal"),
            ("treble_boost", "Treble Boost"),
            ("bass_boost", "Bass Boost"),
            ("speech", "Speech"),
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
                EqBandSpec { hz: 400, label: "400".to_string() },
                EqBandSpec { hz: 1000, label: "1k".to_string() },
                EqBandSpec { hz: 2500, label: "2.5k".to_string() },
                EqBandSpec { hz: 6300, label: "6.3k".to_string() },
                EqBandSpec { hz: 16000, label: "16k".to_string() },
            ],
            min_db: -10.0,
            max_db: 10.0,
            step_db: 1.0,
            custom_preset_id: Some("custom".to_string()),
        }),
        features: vec![FeatureToggleOption {
            id: "dsee_extreme".to_string(),
            label: "DSEE Extreme".to_string(),
            description: "AI upscaling for compressed audio files.".to_string(),
            triggers_reboot: false,
        }],
    }
}

#[async_trait]
impl HeadphoneDriver for SonyXm4Driver {
    fn id(&self) -> &'static str {
        "sony-mdr"
    }

    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: self.id().to_string(),
            brand: "Sony".to_string(),
            models: SUPPORTED_SONY_PATTERNS
                .iter()
                .map(|(_, display)| (*display).to_string())
                .collect(),
            transport: TransportKind::Rfcomm,
            verified: false,
            notes: "Sony MDR v1/v2 RFCOMM protocol: Battery, Firmware, ANC/Ambient Sound, 5-band Custom EQ + Presets, DSEE Extreme. Hardware testing PRs welcome.".to_string(),
        }
    }

    fn match_device(&self, bluetooth_name: &str) -> Option<DeviceCapabilities> {
        let upper = bluetooth_name.trim().to_uppercase();
        for &(pattern, display) in SUPPORTED_SONY_PATTERNS {
            if upper.contains(pattern) {
                return Some(sony_capabilities(display));
            }
        }
        None
    }

    fn rfcomm_service_uuids(&self) -> &'static [&'static str] {
        SONY_MDR_UUIDS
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
            .unwrap_or_else(|| sony_capabilities(&device_name));
        let session = SonyMdrSession::new(device_id, device_name, caps, transport, logger);
        let _ = session.refresh().await;
        Ok(Box::new(session))
    }
}

struct SonyInner {
    state: DeviceState,
    seq: u8,
    parser: MdrParser,
}

pub struct SonyMdrSession {
    transport: Arc<dyn ByteTransport>,
    logger: ProtocolLogger,
    inner: Mutex<SonyInner>,
}

impl SonyMdrSession {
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
            custom_eq_gains_db: vec![0.0; 5],
            feature_states: HashMap::new(),
        };
        Self {
            transport,
            logger,
            inner: Mutex::new(SonyInner {
                state,
                seq: 0,
                parser: MdrParser::new(),
            }),
        }
    }

    async fn send_mdr(
        &self,
        payload: Vec<u8>,
        expected_reply_cmd: Option<u8>,
        label: &str,
        timeout_ms: u64,
    ) -> Result<Option<MdrFrame>, DriverError> {
        let frame = {
            let mut inner = self.inner.lock().await;
            let seq = inner.seq;
            inner.seq = 1u8.wrapping_sub(seq & 1);
            MdrFrame {
                data_type: data_type::DATA_MDR,
                seq,
                payload,
            }
        };

        let wire = frame.to_bytes();
        (self.logger)(
            PacketDirection::Tx,
            &wire,
            format!("MDR {} seq={}", label, frame.seq),
        );
        self.transport.send(&wire).await?;

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
        loop {
            let remaining = deadline
                .saturating_duration_since(tokio::time::Instant::now())
                .as_millis() as u64;
            if remaining == 0 {
                if expected_reply_cmd.is_none() {
                    return Ok(None);
                }
                return Err(DriverError::Transport(TransportError::ReadFailed(format!(
                    "Timeout waiting for Sony MDR reply to {}",
                    label
                ))));
            }

            let chunk = self.transport.recv(remaining).await?;
            let frames = {
                let mut inner = self.inner.lock().await;
                inner.parser.feed(&chunk)
            };

            for rx in frames {
                let rx_bytes = rx.to_bytes();
                (self.logger)(
                    PacketDirection::Rx,
                    &rx_bytes,
                    format!(
                        "MDR type=0x{:02X} seq={} len={}",
                        rx.data_type,
                        rx.seq,
                        rx.payload.len()
                    ),
                );

                // Acknowledge every incoming DATA_MDR frame per Sony protocol.
                if rx.data_type == data_type::DATA_MDR || rx.data_type == data_type::DATA_MDR_NO2 {
                    let ack = MdrFrame::ack(rx.seq).to_bytes();
                    let _ = self.transport.send(&ack).await;
                    self.apply_payload(&rx.payload).await;
                    if let Some(exp) = expected_reply_cmd {
                        if rx.payload.first().copied() == Some(exp) {
                            return Ok(Some(rx));
                        }
                    }
                } else if rx.data_type == data_type::ACK && expected_reply_cmd.is_none() {
                    return Ok(Some(rx));
                }
            }
        }
    }

    async fn apply_payload(&self, payload: &[u8]) {
        let Some(&cmd_id) = payload.first() else {
            return;
        };
        let mut inner = self.inner.lock().await;
        match cmd_id {
            cmd::COMMON_RET_BATTERY_LEVEL => {
                // [0x11, battery_type, level, ...]
                if payload.len() >= 3 {
                    inner.state.battery.primary_percent = Some(payload[2].min(100));
                }
            }
            cmd::COMMON_RET_DEVICE_INFO => {
                // [0x05, 0x02 (FW_VERSION), len, ascii...]
                if payload.len() >= 4 && payload[1] == 0x02 {
                    let len = payload[2] as usize;
                    if payload.len() >= 3 + len {
                        let ver = String::from_utf8_lossy(&payload[3..3 + len]).to_string();
                        inner.state.firmware_version = Some(ver);
                    }
                }
            }
            cmd::NCASM_RET_PARAM => {
                // [0x67, 0x02, effect, setting_type, nc_val, ...]
                if payload.len() >= 5 {
                    let mode = if payload[2] == 0x00 {
                        "off"
                    } else if payload[4] != 0x00 {
                        "anc"
                    } else {
                        "ambient"
                    };
                    inner.state.active_noise_mode = Some(mode.to_string());
                }
            }
            cmd::EQEBB_RET_PARAM => {
                // [0x57, 0x00, preset_id, band_count, band0..band4]
                if payload.len() >= 3 {
                    if let Some(preset) = wire_to_eq_preset(payload[2]) {
                        inner.state.active_eq_preset = Some(preset.to_string());
                    }
                }
                if payload.len() >= 9 && payload[3] >= 5 {
                    let mut gains = Vec::with_capacity(5);
                    for i in 0..5 {
                        // Sony encodes -10..+10 dB offset by +10 (0..20)
                        let db = (payload[4 + i] as f32 - 10.0).clamp(-10.0, 10.0);
                        gains.push(db);
                    }
                    inner.state.custom_eq_gains_db = gains;
                }
            }
            cmd::AUDIO_RET_PARAM => {
                // [0xE7, 0x00, status]
                if payload.len() >= 3 {
                    inner
                        .state
                        .feature_states
                        .insert("dsee_extreme".to_string(), payload[2] != 0);
                }
            }
            _ => {}
        }
    }
}

#[async_trait]
impl HeadphoneSession for SonyMdrSession {
    async fn state(&self) -> DeviceState {
        self.inner.lock().await.state.clone()
    }

    async fn refresh(&self) -> Result<DeviceState, DriverError> {
        let _ = self
            .send_mdr(
                vec![cmd::COMMON_GET_BATTERY_LEVEL, 0x00],
                Some(cmd::COMMON_RET_BATTERY_LEVEL),
                "GET_BATTERY",
                1500,
            )
            .await;
        let _ = self
            .send_mdr(
                vec![cmd::COMMON_GET_DEVICE_INFO, 0x02],
                Some(cmd::COMMON_RET_DEVICE_INFO),
                "GET_FIRMWARE",
                1500,
            )
            .await;
        let _ = self
            .send_mdr(
                vec![cmd::NCASM_GET_PARAM, 0x02],
                Some(cmd::NCASM_RET_PARAM),
                "GET_NCASM",
                1500,
            )
            .await;
        let _ = self
            .send_mdr(
                vec![cmd::EQEBB_GET_PARAM, 0x00],
                Some(cmd::EQEBB_RET_PARAM),
                "GET_EQEBB",
                1500,
            )
            .await;
        let _ = self
            .send_mdr(
                vec![cmd::AUDIO_GET_PARAM, 0x00],
                Some(cmd::AUDIO_RET_PARAM),
                "GET_DSEE",
                1200,
            )
            .await;
        Ok(self.state().await)
    }

    async fn set_noise_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let payload = encode_ncasm_set(mode_id)
            .ok_or_else(|| DriverError::Unsupported(format!("Unknown Sony mode: {}", mode_id)))?;
        self.send_mdr(payload, None, "SET_NCASM", 2000).await?;
        self.inner.lock().await.state.active_noise_mode = Some(mode_id.to_string());
        Ok(self.state().await)
    }

    async fn set_connection_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let wire = match mode_id {
            "sound_quality" => 0x00,
            "stable" => 0x01,
            other => {
                return Err(DriverError::Unsupported(format!(
                    "Unknown Sony connection mode: {}",
                    other
                )))
            }
        };
        self.send_mdr(vec![0x48, 0x00, wire], None, "SET_AUDIO_PRIORITY", 2000)
            .await?;
        self.inner.lock().await.state.active_connection_mode = Some(mode_id.to_string());
        Ok(self.state().await)
    }

    async fn set_eq_preset(&self, preset_id: &str) -> Result<DeviceState, DriverError> {
        let wire = eq_preset_to_wire(preset_id).ok_or_else(|| {
            DriverError::Unsupported(format!("Unknown Sony EQ preset: {}", preset_id))
        })?;
        self.send_mdr(
            vec![cmd::EQEBB_SET_PARAM, 0x00, wire, 0x00],
            None,
            "SET_EQ_PRESET",
            2000,
        )
        .await?;
        self.inner.lock().await.state.active_eq_preset = Some(preset_id.to_string());
        Ok(self.state().await)
    }

    async fn set_custom_eq(&self, gains_db: Vec<f32>) -> Result<DeviceState, DriverError> {
        if gains_db.len() != 5 {
            return Err(DriverError::Unsupported(format!(
                "Sony 5-band EQ expects 5 bands, got {}",
                gains_db.len()
            )));
        }
        // Sony MDR EQEBB custom payload: [0x58, 0x00, 0xA0 (Custom), 0x05 (5 bands), b0..b4 (+10 offset)]
        let mut payload = vec![cmd::EQEBB_SET_PARAM, 0x00, 0xA0, 0x05];
        for &g in &gains_db {
            let encoded = (g.clamp(-10.0, 10.0).round() as i8 + 10) as u8;
            payload.push(encoded);
        }
        self.send_mdr(payload, None, "SET_CUSTOM_EQ", 2000).await?;
        {
            let mut inner = self.inner.lock().await;
            inner.state.active_eq_preset = Some("custom".to_string());
            inner.state.custom_eq_gains_db = gains_db;
        }
        Ok(self.state().await)
    }

    async fn set_feature(&self, feature_id: &str, enabled: bool) -> Result<DeviceState, DriverError> {
        match feature_id {
            "dsee_extreme" => {
                self.send_mdr(
                    vec![cmd::AUDIO_SET_PARAM, 0x00, if enabled { 0x01 } else { 0x00 }],
                    None,
                    "SET_DSEE",
                    2000,
                )
                .await?;
                self.inner
                    .lock()
                    .await
                    .state
                    .feature_states
                    .insert("dsee_extreme".to_string(), enabled);
                Ok(self.state().await)
            }
            other => Err(DriverError::Unsupported(format!(
                "Unknown Sony feature: {}",
                other
            ))),
        }
    }

    async fn disconnect(&self) -> Result<(), DriverError> {
        self.transport.close().await?;
        self.inner.lock().await.state.connected = false;
        Ok(())
    }
}
