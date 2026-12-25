//! Xiaomi / Redmi Buds Classic Bluetooth RFCOMM driver (`0000FD2D-...` / MMA protocol).
//!
//! Supports mutual SAFER+ authentication (`0x50` / `0x51`), live Left / Right / Case
//! battery telemetry, firmware version reading, Noise Control, EQ presets & 10-band
//! custom EQ, and model-specific toggles across the Redmi Buds family (including
//! **Redmi Buds 4 Active** `M2232E1`).

pub mod protocol;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::sync::Mutex;

use crate::core::driver::{DriverError, HeadphoneDriver, HeadphoneSession, ProtocolLogger};
use crate::core::transport::{ByteTransport, TransportError};
use crate::core::types::{
    BatteryState, CustomEqConfig, DeviceCapabilities, DeviceState, DriverInfo, EqBandSpec,
    EqPresetOption, FeatureToggleOption, NoiseModeOption, PacketDirection, TransportKind,
};

use self::protocol::{
    compute_auth_response, config_code, encode_custom_eq_payload, generate_challenge, msg_type,
    opcode, parse_config_entries, parse_device_info, parse_run_info, parse_tlv, ConfigEntry,
    Frame, FrameParser, TwsBattery, CUSTOM_EQ_FREQUENCIES, XIAOMI_MIWEAR_UUID,
};

const STANDARD_SPP_UUID: &str = "00001101-0000-1000-8000-00805f9b34fb";

#[derive(Debug, Clone, Copy)]
struct RedmiModelSpec {
    display_name: &'static str,
    match_tokens: &'static [&'static str],
    verified: bool,
    has_anc: bool,
    has_eq_presets: bool,
    has_custom_eq: bool,
    has_low_latency: bool,
    has_find_earbuds: bool,
    has_wearing_detection: bool,
    has_double_connection: bool,
    has_auto_answer: bool,
    has_adaptive_anc: bool,
    has_adaptive_sound: bool,
}

const REDMI_MODELS: &[RedmiModelSpec] = &[
    RedmiModelSpec {
        display_name: "Redmi Buds 4 Active",
        match_tokens: &["redmi buds 4 active", "m2232e1"],
        verified: true,
        has_anc: false,
        has_eq_presets: false,
        has_custom_eq: false,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: false,
        has_double_connection: false,
        has_auto_answer: false,
        has_adaptive_anc: false,
        has_adaptive_sound: false,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 3 Pro",
        match_tokens: &["redmi buds 3 pro"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: false,
        has_low_latency: false,
        has_find_earbuds: true,
        has_wearing_detection: true,
        has_double_connection: true,
        has_auto_answer: true,
        has_adaptive_anc: false,
        has_adaptive_sound: false,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 4 Pro",
        match_tokens: &["redmi buds 4 pro"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: false,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: true,
        has_double_connection: true,
        has_auto_answer: true,
        has_adaptive_anc: false,
        has_adaptive_sound: false,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 5 Pro",
        match_tokens: &["redmi buds 5 pro"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: true,
        has_double_connection: true,
        has_auto_answer: true,
        has_adaptive_anc: true,
        has_adaptive_sound: true,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 5",
        match_tokens: &["redmi buds 5"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: true,
        has_double_connection: true,
        has_auto_answer: true,
        has_adaptive_anc: false,
        has_adaptive_sound: false,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 6 Pro",
        match_tokens: &["redmi buds 6 pro"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: true,
        has_double_connection: true,
        has_auto_answer: true,
        has_adaptive_anc: true,
        has_adaptive_sound: true,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 6 Active",
        match_tokens: &["redmi buds 6 active"],
        verified: false,
        has_anc: false,
        has_eq_presets: true,
        has_custom_eq: false,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: false,
        has_double_connection: false,
        has_auto_answer: false,
        has_adaptive_anc: false,
        has_adaptive_sound: false,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 6 Lite",
        match_tokens: &["redmi buds 6 lite"],
        verified: false,
        has_anc: true,
        has_eq_presets: false,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: false,
        has_double_connection: false,
        has_auto_answer: true,
        has_adaptive_anc: false,
        has_adaptive_sound: false,
    },
    RedmiModelSpec {
        display_name: "Redmi Buds 6",
        match_tokens: &["redmi buds 6"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: true,
        has_double_connection: true,
        has_auto_answer: true,
        has_adaptive_anc: true,
        has_adaptive_sound: true,
    },
    RedmiModelSpec {
        display_name: "REDMI Buds 8 Active",
        match_tokens: &["redmi buds 8 active"],
        verified: false,
        has_anc: false,
        has_eq_presets: true,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: false,
        has_double_connection: true,
        has_auto_answer: false,
        has_adaptive_anc: false,
        has_adaptive_sound: true,
    },
    RedmiModelSpec {
        display_name: "REDMI Buds 8",
        match_tokens: &["redmi buds 8"],
        verified: false,
        has_anc: true,
        has_eq_presets: true,
        has_custom_eq: true,
        has_low_latency: true,
        has_find_earbuds: true,
        has_wearing_detection: false,
        has_double_connection: true,
        has_auto_answer: false,
        has_adaptive_anc: false,
        has_adaptive_sound: true,
    },
];

const GENERIC_REDMI: RedmiModelSpec = RedmiModelSpec {
    display_name: "Redmi Buds",
    match_tokens: &["redmi buds", "xiaomi buds"],
    verified: false,
    has_anc: true,
    has_eq_presets: true,
    has_custom_eq: false,
    has_low_latency: true,
    has_find_earbuds: true,
    has_wearing_detection: false,
    has_double_connection: false,
    has_auto_answer: false,
    has_adaptive_anc: false,
    has_adaptive_sound: false,
};

fn resolve_model(bt_name: &str) -> Option<&'static RedmiModelSpec> {
    let lower = bt_name.trim().to_lowercase();
    for spec in REDMI_MODELS {
        if spec.match_tokens.iter().any(|t| lower.contains(t)) {
            return Some(spec);
        }
    }
    if lower.starts_with("redmi buds") || lower.starts_with("xiaomi buds") {
        return Some(&GENERIC_REDMI);
    }
    None
}

fn format_hz(hz: u16) -> String {
    if hz >= 1000 {
        if hz % 1000 == 0 {
            format!("{}k", hz / 1000)
        } else {
            format!("{:.1}k", hz as f32 / 1000.0)
        }
    } else {
        hz.to_string()
    }
}

fn build_capabilities(spec: &RedmiModelSpec) -> DeviceCapabilities {
    let noise_modes = if spec.has_anc {
        vec![
            NoiseModeOption {
                id: "off".into(),
                label: "Off".into(),
                description: Some("Standard acoustic isolation".into()),
            },
            NoiseModeOption {
                id: "anc".into(),
                label: "Noise Cancelling".into(),
                description: Some("Active noise reduction".into()),
            },
            NoiseModeOption {
                id: "transparency".into(),
                label: "Transparency".into(),
                description: Some("Let ambient sound & voices through".into()),
            },
        ]
    } else {
        vec![]
    };

    let eq_presets = if spec.has_eq_presets {
        vec![
            EqPresetOption { id: "0".into(), label: "Standard".into() },
            EqPresetOption { id: "5".into(), label: "Enhanced Bass".into() },
            EqPresetOption { id: "6".into(), label: "Enhanced Treble".into() },
            EqPresetOption { id: "1".into(), label: "Enhanced Voice".into() },
            EqPresetOption { id: "7".into(), label: "Boost Volume".into() },
        ]
    } else {
        vec![]
    };

    let custom_eq = if spec.has_custom_eq {
        Some(CustomEqConfig {
            bands: CUSTOM_EQ_FREQUENCIES
                .iter()
                .map(|&hz| EqBandSpec {
                    hz,
                    label: format_hz(hz),
                })
                .collect(),
            min_db: -6.0,
            max_db: 6.0,
            step_db: 1.0,
            custom_preset_id: Some("10".into()),
        })
    } else {
        None
    };

    let mut features = Vec::new();
    if spec.has_low_latency {
        features.push(FeatureToggleOption {
            id: "low_latency".into(),
            label: "Low Latency Mode".into(),
            description: "Reduces Bluetooth audio delay for gaming and video.".into(),
            triggers_reboot: false,
        });
    }
    if spec.has_double_connection {
        features.push(FeatureToggleOption {
            id: "double_connection".into(),
            label: "Dual-Device Connection".into(),
            description: "Stay connected to two Bluetooth devices simultaneously.".into(),
            triggers_reboot: false,
        });
    }
    if spec.has_wearing_detection {
        features.push(FeatureToggleOption {
            id: "wearing_detection".into(),
            label: "In-Ear Detection".into(),
            description: "Automatically pause audio when removing an earbud.".into(),
            triggers_reboot: false,
        });
    }
    if spec.has_auto_answer {
        features.push(FeatureToggleOption {
            id: "auto_answer".into(),
            label: "Auto-Answer Calls".into(),
            description: "Automatically answer incoming calls while wearing earbuds.".into(),
            triggers_reboot: false,
        });
    }
    if spec.has_adaptive_anc {
        features.push(FeatureToggleOption {
            id: "adaptive_anc".into(),
            label: "Adaptive ANC".into(),
            description: "Adjusts noise cancellation dynamically to ambient noise.".into(),
            triggers_reboot: false,
        });
    }
    if spec.has_adaptive_sound {
        features.push(FeatureToggleOption {
            id: "adaptive_sound".into(),
            label: "Adaptive Volume".into(),
            description: "Adapts playback volume to surrounding noise levels.".into(),
            triggers_reboot: false,
        });
    }
    if spec.has_find_earbuds {
        features.push(FeatureToggleOption {
            id: "find_earbuds".into(),
            label: "Find Earbuds (Beep)".into(),
            description: "Plays a locating ringtone on both earbuds. Remove from ears first.".into(),
            triggers_reboot: false,
        });
    }

    DeviceCapabilities {
        driver_id: "redmi-buds".into(),
        brand: "Xiaomi / Redmi".into(),
        model_name: spec.display_name.into(),
        transport: TransportKind::Rfcomm,
        verified: spec.verified,
        supports_battery: true,
        supports_firmware_version: true,
        noise_modes,
        connection_modes: vec![],
        eq_presets,
        custom_eq,
        features,
    }
}

pub struct RedmiBudsDriver;

#[async_trait]
impl HeadphoneDriver for RedmiBudsDriver {
    fn id(&self) -> &'static str {
        "redmi-buds"
    }

    fn info(&self) -> DriverInfo {
        DriverInfo {
            id: "redmi-buds".into(),
            brand: "Xiaomi / Redmi".into(),
            models: REDMI_MODELS.iter().map(|m| m.display_name.to_string()).collect(),
            transport: TransportKind::Rfcomm,
            verified: true,
            notes: "Xiaomi / Redmi MMA RFCOMM protocol (0xFD2D) with mutual SAFER+ auth, L/R/Case battery, firmware, Low Latency, Find Earbuds, ANC & EQ. Hardware-verified on Redmi Buds 4 Active (FW 0.6.1.3).".into(),
        }
    }

    fn match_device(&self, bluetooth_name: &str) -> Option<DeviceCapabilities> {
        resolve_model(bluetooth_name).map(build_capabilities)
    }

    fn rfcomm_service_uuids(&self) -> &'static [&'static str] {
        &[XIAOMI_MIWEAR_UUID, STANDARD_SPP_UUID]
    }

    async fn connect(
        &self,
        device_id: String,
        device_name: String,
        transport: Arc<dyn ByteTransport>,
        logger: ProtocolLogger,
    ) -> Result<Box<dyn HeadphoneSession>, DriverError> {
        let spec = resolve_model(&device_name).unwrap_or(&GENERIC_REDMI);
        let session = RedmiBudsSession::new(device_id, device_name, spec, transport, logger);
        {
            let mut inner = session.inner.lock().await;
            inner.authenticate().await?;
        }
        session.refresh().await?;
        Ok(Box::new(session))
    }
}

struct SessionInner {
    transport: Arc<dyn ByteTransport>,
    parser: FrameParser,
    seq: u8,
    logger: ProtocolLogger,
    state: DeviceState,
    pending_frames: Vec<Frame>,
}

pub struct RedmiBudsSession {
    inner: Mutex<SessionInner>,
}

impl RedmiBudsSession {
    fn new(
        device_id: String,
        device_name: String,
        spec: &'static RedmiModelSpec,
        transport: Arc<dyn ByteTransport>,
        logger: ProtocolLogger,
    ) -> Self {
        let capabilities = build_capabilities(spec);
        let custom_len = capabilities
            .custom_eq
            .as_ref()
            .map(|c| c.bands.len())
            .unwrap_or(0);
        Self {
            inner: Mutex::new(SessionInner {
                transport,
                parser: FrameParser::new(),
                seq: 0,
                logger,
                state: DeviceState {
                    device_id,
                    device_name,
                    connected: true,
                    capabilities,
                    battery: BatteryState::default(),
                    firmware_version: None,
                    active_noise_mode: None,
                    active_connection_mode: None,
                    active_eq_preset: None,
                    custom_eq_gains_db: vec![0.0; custom_len],
                    feature_states: HashMap::new(),
                },
                pending_frames: Vec::new(),
            }),
        }
    }
}

impl SessionInner {
    fn next_seq(&mut self) -> u8 {
        let s = self.seq;
        self.seq = self.seq.wrapping_add(1);
        s
    }

    async fn send_frame(&mut self, frame: &Frame, label: &str) -> Result<(), DriverError> {
        let bytes = frame.encode();
        (self.logger)(
            PacketDirection::Tx,
            &bytes,
            format!(
                "{} (0x{:02X}) seq={} {}",
                opcode::name(frame.opcode),
                frame.opcode,
                frame.seq,
                label
            ),
        );
        self.transport.send(&bytes).await?;
        Ok(())
    }

    async fn next_frame(&mut self, timeout_ms: u64) -> Result<Frame, DriverError> {
        if !self.pending_frames.is_empty() {
            return Ok(self.pending_frames.remove(0));
        }

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return Err(DriverError::Transport(TransportError::ReadFailed(
                    "Timed out waiting for Redmi Buds reply".into(),
                )));
            }
            let chunk = self.transport.recv(rem.as_millis() as u64).await?;
            if chunk.is_empty() {
                return Err(DriverError::Transport(TransportError::Closed));
            }
            let decoded = self.parser.feed(&chunk);
            for f in &decoded {
                let raw = f.encode();
                (self.logger)(
                    PacketDirection::Rx,
                    &raw,
                    format!(
                        "{} (0x{:02X}) type=0x{:02X} seq={} payload={}B",
                        opcode::name(f.opcode),
                        f.opcode,
                        f.msg_type,
                        f.seq,
                        f.payload.len()
                    ),
                );
            }
            if !decoded.is_empty() {
                self.pending_frames.extend(decoded);
                return Ok(self.pending_frames.remove(0));
            }
        }
    }

    /// Performs the mutual Xiaomi SAFER+ challenge-response handshake (`0x50` / `0x51`).
    async fn authenticate(&mut self) -> Result<(), DriverError> {
        tokio::time::sleep(Duration::from_millis(150)).await;

        let challenge = generate_challenge();
        let mut chal_payload = Vec::with_capacity(17);
        chal_payload.push(0x01);
        chal_payload.extend_from_slice(&challenge);

        let seq = self.next_seq();
        let req = Frame::request(opcode::AUTH_CHALLENGE, seq, chal_payload);
        self.send_frame(&req, "mutual SAFER+ challenge").await?;

        let mut phone_confirmed = false;
        let mut buds_confirmed = false;
        let deadline = Instant::now() + Duration::from_secs(6);

        while !(phone_confirmed && buds_confirmed) {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                if phone_confirmed {
                    (self.logger)(
                        PacketDirection::Info,
                        &[],
                        "Proceeding after one-way auth confirmation".into(),
                    );
                    break;
                }
                return Err(DriverError::Protocol(
                    "Timed out during Xiaomi SAFER+ authentication handshake".into(),
                ));
            }

            let frame = match self.next_frame(rem.as_millis() as u64).await {
                Ok(f) => f,
                Err(_) if phone_confirmed => break,
                Err(e) => return Err(e),
            };

            match frame.opcode {
                opcode::AUTH_CHALLENGE => {
                    if frame.msg_type == msg_type::RESPONSE {
                        let c_seq = self.next_seq();
                        let confirm = Frame::request(opcode::AUTH_CONFIRM, c_seq, vec![0x01, 0x00]);
                        self.send_frame(&confirm, "confirm buds auth").await?;
                        phone_confirmed = true;
                    } else if frame.payload.len() >= 17 {
                        let mut buds_chal = [0u8; 16];
                        buds_chal.copy_from_slice(&frame.payload[1..17]);
                        let answer = compute_auth_response(&buds_chal);
                        let mut resp_payload = Vec::with_capacity(17);
                        resp_payload.push(0x01);
                        resp_payload.extend_from_slice(&answer);
                        let resp =
                            Frame::response(opcode::AUTH_CHALLENGE, frame.seq, 0x00, resp_payload);
                        self.send_frame(&resp, "SAFER+ answer").await?;
                    }
                }
                opcode::AUTH_CONFIRM => {
                    if msg_type::is_request(frame.msg_type) {
                        let resp =
                            Frame::response(opcode::AUTH_CONFIRM, frame.seq, 0x00, vec![0x01]);
                        self.send_frame(&resp, "ack buds confirm").await?;
                        buds_confirmed = true;
                    }
                }
                opcode::REPORT_STATUS | opcode::NOTIFY_CONFIG => {
                    self.handle_unsolicited(frame).await;
                }
                _ => {}
            }
        }

        (self.logger)(
            PacketDirection::Info,
            &[],
            "Xiaomi SAFER+ authentication complete".into(),
        );
        Ok(())
    }

    async fn handle_unsolicited(&mut self, frame: Frame) {
        if msg_type::is_request(frame.msg_type) {
            let ack = Frame::response(frame.opcode, frame.seq, 0x00, vec![]);
            let _ = self.send_frame(&ack, "ack notify").await;
        }
        match frame.opcode {
            opcode::REPORT_STATUS => {
                for (tag, data) in parse_tlv(&frame.payload) {
                    match tag {
                        0x00 if data.len() >= 3 => {
                            self.apply_battery(&TwsBattery::from_bytes(&data));
                        }
                        0x04 if !data.is_empty() => {
                            self.apply_noise_mode(data[0]);
                        }
                        _ => {}
                    }
                }
            }
            opcode::NOTIFY_CONFIG => {
                for entry in parse_config_entries(&frame.payload) {
                    self.apply_config_entry(entry);
                }
            }
            _ => {}
        }
    }

    async fn request_reply(
        &mut self,
        op: u8,
        payload: Vec<u8>,
        label: &str,
        timeout_ms: u64,
    ) -> Result<Frame, DriverError> {
        let seq = self.next_seq();
        let req = Frame::request(op, seq, payload);
        self.send_frame(&req, label).await?;

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return Err(DriverError::Transport(TransportError::ReadFailed(format!(
                    "Timed out waiting for {} reply",
                    opcode::name(op)
                ))));
            }
            let frame = self.next_frame(rem.as_millis() as u64).await?;
            if frame.msg_type == msg_type::RESPONSE && frame.opcode == op && frame.seq == seq {
                return Ok(frame);
            }
            if frame.opcode == opcode::REPORT_STATUS || frame.opcode == opcode::NOTIFY_CONFIG {
                self.handle_unsolicited(frame).await;
            }
        }
    }

    fn apply_battery(&mut self, bat: &TwsBattery) {
        self.state.battery.primary_percent = bat
            .left
            .map(|b| b.percent)
            .or_else(|| bat.right.map(|b| b.percent));
        self.state.battery.right_percent = bat.right.map(|b| b.percent);
        self.state.battery.case_percent = bat.case.map(|b| b.percent);
    }

    fn apply_noise_mode(&mut self, raw: u8) {
        self.state.active_noise_mode = match raw {
            0x00 => Some("off".into()),
            0x01 => Some("anc".into()),
            0x02 => Some("transparency".into()),
            _ => None,
        };
    }

    fn has_feature(&self, id: &str) -> bool {
        self.state.capabilities.features.iter().any(|f| f.id == id)
    }

    fn apply_config_entry(&mut self, entry: ConfigEntry) {
        match entry {
            ConfigEntry::DoubleConnection(enabled) if self.has_feature("double_connection") => {
                self.state
                    .feature_states
                    .insert("double_connection".into(), enabled);
            }
            ConfigEntry::LowLatency(enabled) if self.has_feature("low_latency") => {
                self.state
                    .feature_states
                    .insert("low_latency".into(), enabled);
            }
            ConfigEntry::EarDetection(enabled) if self.has_feature("wearing_detection") => {
                self.state
                    .feature_states
                    .insert("wearing_detection".into(), enabled);
            }
            ConfigEntry::AutoAnswer(enabled) if self.has_feature("auto_answer") => {
                self.state
                    .feature_states
                    .insert("auto_answer".into(), enabled);
            }
            ConfigEntry::AdaptiveAnc(enabled) if self.has_feature("adaptive_anc") => {
                self.state
                    .feature_states
                    .insert("adaptive_anc".into(), enabled);
            }
            ConfigEntry::AdaptiveSound(enabled) if self.has_feature("adaptive_sound") => {
                self.state
                    .feature_states
                    .insert("adaptive_sound".into(), enabled);
            }
            ConfigEntry::EqPreset(code) if !self.state.capabilities.eq_presets.is_empty() => {
                self.state.active_eq_preset = Some(code.to_string());
            }
            ConfigEntry::CustomEqGains(gains) if self.state.capabilities.custom_eq.is_some() => {
                self.state.custom_eq_gains_db = gains.into_iter().map(|g| g as f32).collect();
            }
            ConfigEntry::Raw { code, data } => {
                if !data.is_empty() {
                    (self.logger)(
                        PacketDirection::Info,
                        &data,
                        format!("Observed config 0x{:02X} ({}B)", code, data.len()),
                    );
                }
            }
            _ => {}
        }
    }
}

#[async_trait]
impl HeadphoneSession for RedmiBudsSession {
    async fn state(&self) -> DeviceState {
        self.inner.lock().await.state.clone()
    }

    async fn refresh(&self) -> Result<DeviceState, DriverError> {
        let mut inner = self.inner.lock().await;

        // 1. Device Info (name, firmware, hardware VID/PID, L/R/Case battery).
        if let Ok(reply) = inner
            .request_reply(
                opcode::GET_DEVICE_INFO,
                vec![0xFF, 0xFF, 0xFF, 0xFF],
                "query device info & battery",
                2000,
            )
            .await
        {
            let info = parse_device_info(&reply.payload);
            if let Some(fw) = info.firmware {
                inner.state.firmware_version = Some(fw);
            }
            inner.apply_battery(&info.battery);
            if let Some(hw) = info.hardware {
                (inner.logger)(
                    PacketDirection::Info,
                    &[],
                    format!("Hardware: {}", hw),
                );
            }
        }

        // 2. Run Info (active noise mode + wearing detection).
        if let Ok(reply) = inner
            .request_reply(
                opcode::GET_RUN_INFO,
                vec![0xFF, 0xFF, 0xFF, 0xFF],
                "query run info",
                1200,
            )
            .await
        {
            let run = parse_run_info(&reply.payload);
            if let Some(nm) = run.noise_mode {
                inner.apply_noise_mode(nm);
            }
            if let Some(wear) = run.wearing_detection {
                if inner
                    .state
                    .capabilities
                    .features
                    .iter()
                    .any(|f| f.id == "wearing_detection")
                {
                    inner
                        .state
                        .feature_states
                        .insert("wearing_detection".into(), wear);
                }
            }
        }

        // 3. Query only the config codes declared by this model.
        let mut probe_codes = Vec::new();
        if inner.has_feature("low_latency") {
            probe_codes.push(config_code::LOW_LATENCY);
        }
        if inner.has_feature("double_connection") {
            probe_codes.push(config_code::DOUBLE_CONNECTION);
        }
        if inner.has_feature("wearing_detection") {
            probe_codes.push(config_code::EAR_DETECTION);
        }
        if inner.has_feature("auto_answer") {
            probe_codes.push(config_code::AUTO_ANSWER);
        }
        if !inner.state.capabilities.eq_presets.is_empty() {
            probe_codes.push(config_code::EQ_PRESET);
        }
        if inner.has_feature("adaptive_anc") {
            probe_codes.push(config_code::ADAPTIVE_ANC);
        }
        if inner.has_feature("adaptive_sound") {
            probe_codes.push(config_code::ADAPTIVE_SOUND);
        }
        if inner.state.capabilities.custom_eq.is_some() {
            probe_codes.push(config_code::CUSTOM_EQ_CURVE);
        }
        for code in probe_codes {
            if let Ok(reply) = inner
                .request_reply(
                    opcode::GET_CONFIG,
                    vec![0x00, code],
                    &format!("get config 0x{:02X}", code),
                    800,
                )
                .await
            {
                for entry in parse_config_entries(&reply.payload) {
                    inner.apply_config_entry(entry);
                }
            }
        }

        Ok(inner.state.clone())
    }

    async fn set_noise_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        let code: u8 = match mode_id {
            "off" => 0x00,
            "anc" => 0x01,
            "transparency" => 0x02,
            _ => {
                return Err(DriverError::Unsupported(format!(
                    "Unknown Redmi Buds noise mode: {}",
                    mode_id
                )))
            }
        };
        let mut inner = self.inner.lock().await;
        inner
            .request_reply(
                opcode::SET_ANC_OR_WEAR,
                vec![0x02, 0x04, code],
                &format!("set noise mode {}", mode_id),
                1500,
            )
            .await?;
        inner.state.active_noise_mode = Some(mode_id.into());
        Ok(inner.state.clone())
    }

    async fn set_connection_mode(&self, mode_id: &str) -> Result<DeviceState, DriverError> {
        Err(DriverError::Unsupported(format!(
            "Connection mode '{}' is not used on Redmi Buds",
            mode_id
        )))
    }

    async fn set_eq_preset(&self, preset_id: &str) -> Result<DeviceState, DriverError> {
        let code: u8 = preset_id.parse().map_err(|_| {
            DriverError::Unsupported(format!("Invalid Redmi Buds EQ preset: {}", preset_id))
        })?;
        let mut inner = self.inner.lock().await;
        inner
            .request_reply(
                opcode::SET_CONFIG,
                vec![0x03, 0x00, config_code::EQ_PRESET, code],
                &format!("set EQ preset {}", code),
                1500,
            )
            .await?;
        inner.state.active_eq_preset = Some(preset_id.into());
        Ok(inner.state.clone())
    }

    async fn set_custom_eq(&self, gains_db: Vec<f32>) -> Result<DeviceState, DriverError> {
        if gains_db.len() != 10 {
            return Err(DriverError::Unsupported(
                "Redmi Buds custom EQ requires exactly 10 bands".into(),
            ));
        }
        let mut int_gains = [0i8; 10];
        for (i, &g) in gains_db.iter().enumerate() {
            int_gains[i] = g.round().clamp(-6.0, 6.0) as i8;
        }
        let payload = encode_custom_eq_payload(&int_gains);
        let mut inner = self.inner.lock().await;
        inner
            .request_reply(opcode::SET_CONFIG, payload, "write 10-band custom EQ", 1500)
            .await?;
        inner
            .request_reply(
                opcode::SET_CONFIG,
                vec![0x03, 0x00, config_code::EQ_PRESET, 0x0A],
                "activate custom EQ preset",
                1500,
            )
            .await?;
        inner.state.custom_eq_gains_db = int_gains.iter().map(|&g| g as f32).collect();
        inner.state.active_eq_preset = Some("10".into());
        Ok(inner.state.clone())
    }

    async fn set_feature(&self, feature_id: &str, enabled: bool) -> Result<DeviceState, DriverError> {
        let mut inner = self.inner.lock().await;
        match feature_id {
            "wearing_detection" => {
                inner
                    .request_reply(
                        opcode::SET_ANC_OR_WEAR,
                        vec![0x02, 0x06, if enabled { 0x00 } else { 0x01 }],
                        "set wearing detection",
                        1500,
                    )
                    .await?;
            }
            "double_connection" => {
                inner
                    .request_reply(
                        opcode::SET_CONFIG,
                        vec![0x03, 0x00, config_code::DOUBLE_CONNECTION, u8::from(enabled)],
                        "set double connection",
                        1500,
                    )
                    .await?;
            }
            "low_latency" => {
                inner
                    .request_reply(
                        opcode::SET_CONFIG,
                        vec![0x03, 0x00, config_code::LOW_LATENCY, u8::from(enabled)],
                        "set low latency mode",
                        1500,
                    )
                    .await?;
            }
            "auto_answer" => {
                inner
                    .request_reply(
                        opcode::SET_CONFIG,
                        vec![0x03, 0x00, config_code::AUTO_ANSWER, u8::from(enabled)],
                        "set auto-answer",
                        1500,
                    )
                    .await?;
            }
            "adaptive_anc" => {
                inner
                    .request_reply(
                        opcode::SET_CONFIG,
                        vec![0x03, 0x00, config_code::ADAPTIVE_ANC, u8::from(enabled)],
                        "set adaptive ANC",
                        1500,
                    )
                    .await?;
            }
            "adaptive_sound" => {
                inner
                    .request_reply(
                        opcode::SET_CONFIG,
                        vec![0x03, 0x00, config_code::ADAPTIVE_SOUND, u8::from(enabled)],
                        "set adaptive sound",
                        1500,
                    )
                    .await?;
            }
            "find_earbuds" => {
                if enabled {
                    // Stop first, then start ringing both earbuds (target 0x03).
                    let _ = inner
                        .request_reply(
                            opcode::SET_CONFIG,
                            vec![0x04, 0x00, config_code::FIND_EARBUDS, 0x00, 0x03],
                            "stop find earbuds",
                            800,
                        )
                        .await;
                    inner
                        .request_reply(
                            opcode::SET_CONFIG,
                            vec![0x04, 0x00, config_code::FIND_EARBUDS, 0x01, 0x03],
                            "start find earbuds (both)",
                            1500,
                        )
                        .await?;
                } else {
                    inner
                        .request_reply(
                            opcode::SET_CONFIG,
                            vec![0x04, 0x00, config_code::FIND_EARBUDS, 0x00, 0x03],
                            "stop find earbuds",
                            1500,
                        )
                        .await?;
                }
            }
            _ => {
                return Err(DriverError::Unsupported(format!(
                    "Unknown Redmi Buds feature: {}",
                    feature_id
                )))
            }
        }
        inner.state.feature_states.insert(feature_id.into(), enabled);
        Ok(inner.state.clone())
    }

    async fn disconnect(&self) -> Result<(), DriverError> {
        let mut inner = self.inner.lock().await;
        inner.state.connected = false;
        inner.transport.close().await?;
        Ok(())
    }
}
