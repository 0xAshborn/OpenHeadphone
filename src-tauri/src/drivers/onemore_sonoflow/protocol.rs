/// 1MORE Bluetooth RFCOMM Wire Protocol
///
/// Frame layout (all multi-byte integers big-endian):
///     head(1) | variant(1) | command(2) | length(2) | sequence(2) | xor(1) | payload(length)
///
/// - Host request: `head = 0x11`, `variant = 0x01`
/// - Device reply: `head = 0x01`
/// - `xor`: bitwise XOR of the 8 header bytes before it (does not cover payload).
///
/// Protocol documentation & attribution:
/// Based on open-source protocol documentation from Gadgetbridge, PairFree, and jfexyz/1MAS.

pub const HEADER_LEN: usize = 9;

pub mod cmd {
    pub const HANDSHAKE: u16 = 0x004D;
    pub const DEVICE_INFO: u16 = 0x004E;
    pub const SET_LISTEN_MODE: u16 = 0x005E;
    pub const GET_LISTEN_MODE: u16 = 0x005F;
    pub const SET_EQ_PRESET: u16 = 0x0069;
    pub const GET_EQ_PRESET: u16 = 0x006A;
    pub const SET_CONNECTION_MODE: u16 = 0x006B;
    pub const GET_CONNECTION_MODE: u16 = 0x006C;
    pub const SET_CUSTOM_EQ: u16 = 0x0053;
    pub const GET_CUSTOM_EQ: u16 = 0x0054;
    pub const SET_DUAL_DEVICE: u16 = 0x0076;
    pub const GET_DUAL_DEVICE: u16 = 0x0077;
    pub const SET_SPATIAL_AUDIO: u16 = 0x0082;
    pub const GET_SPATIAL_AUDIO: u16 = 0x0083;

    pub const PRESET_CUSTOM_EQ: u8 = 0x0C;

    /// Commands strictly blocked for safety: firmware update (`0x0071`..=`0x0073`),
    /// delete music (`0x0049`), and unknown/dangerous (`0x004F`).
    pub const FORBIDDEN: &[u16] = &[0x0049, 0x004F, 0x0071, 0x0072, 0x0073];

    pub fn is_forbidden(command: u16) -> bool {
        FORBIDDEN.contains(&command)
    }

    pub fn name(command: u16) -> &'static str {
        match command {
            HANDSHAKE => "HANDSHAKE",
            DEVICE_INFO => "DEVICE_INFO",
            SET_LISTEN_MODE => "SET_LISTEN_MODE",
            GET_LISTEN_MODE => "GET_LISTEN_MODE",
            SET_EQ_PRESET => "SET_EQ_PRESET",
            GET_EQ_PRESET => "GET_EQ_PRESET",
            SET_CONNECTION_MODE => "SET_CONNECTION_MODE",
            GET_CONNECTION_MODE => "GET_CONNECTION_MODE",
            SET_CUSTOM_EQ => "SET_CUSTOM_EQ",
            GET_CUSTOM_EQ => "GET_CUSTOM_EQ",
            SET_DUAL_DEVICE => "SET_DUAL_DEVICE",
            GET_DUAL_DEVICE => "GET_DUAL_DEVICE",
            SET_SPATIAL_AUDIO => "SET_SPATIAL_AUDIO",
            GET_SPATIAL_AUDIO => "GET_SPATIAL_AUDIO",
            _ => "UNKNOWN",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub head: u8,
    pub variant: u8,
    pub command: u16,
    pub sequence: u16,
    pub checksum: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn request(command: u16, sequence: u16, payload: Vec<u8>) -> Self {
        let mut frame = Self {
            head: 0x11,
            variant: 0x01,
            command,
            sequence,
            checksum: 0,
            payload,
        };
        frame.checksum = Self::compute_xor(&frame.header_without_checksum());
        frame
    }

    pub fn response(command: u16, sequence: u16, payload: Vec<u8>) -> Self {
        let mut frame = Self {
            head: 0x01,
            variant: 0x01,
            command,
            sequence,
            checksum: 0,
            payload,
        };
        frame.checksum = Self::compute_xor(&frame.header_without_checksum());
        frame
    }

    pub fn is_response(&self) -> bool {
        self.head == 0x01
    }

    pub fn checksum_valid(&self) -> bool {
        self.checksum == Self::compute_xor(&self.header_without_checksum())
    }

    fn header_without_checksum(&self) -> [u8; 8] {
        let len = self.payload.len() as u16;
        [
            self.head,
            self.variant,
            (self.command >> 8) as u8,
            (self.command & 0xFF) as u8,
            (len >> 8) as u8,
            (len & 0xFF) as u8,
            (self.sequence >> 8) as u8,
            (self.sequence & 0xFF) as u8,
        ]
    }

    pub fn compute_xor(header: &[u8; 8]) -> u8 {
        header.iter().fold(0u8, |acc, &b| acc ^ b)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let header = self.header_without_checksum();
        let mut out = Vec::with_capacity(HEADER_LEN + self.payload.len());
        out.extend_from_slice(&header);
        out.push(self.checksum);
        out.extend_from_slice(&self.payload);
        out
    }
}

/// Streaming frame parser supporting fragmented reads and multiple frames per chunk.
#[derive(Debug, Default)]
pub struct FrameParser {
    buffer: Vec<u8>,
    discarded: Vec<u8>,
}

impl FrameParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bytes skipped while resynchronising since the last call, for diagnostics.
    pub fn take_discarded(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.discarded)
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Frame> {
        self.buffer.extend_from_slice(bytes);
        let mut frames = Vec::new();

        while let Some(&first) = self.buffer.first() {
            // Skip undocumented 13-byte 0xFE frames seen on some 1MORE devices.
            if first == 0xFE {
                if self.buffer.len() < 13 {
                    break;
                }
                self.discarded.extend(self.buffer.drain(..13));
                continue;
            }

            if first != 0x01 && first != 0x11 {
                self.discarded.push(self.buffer.remove(0));
                continue;
            }

            if self.buffer.len() < HEADER_LEN {
                break;
            }

            let declared_len = ((self.buffer[4] as usize) << 8) | (self.buffer[5] as usize);
            let command = ((self.buffer[2] as u16) << 8) | (self.buffer[3] as u16);

            // Firmware quirk (verified on 1MORE SonoFlow FW 1.2.2):
            // DEVICE_INFO (0x004E) replies declare length=0x000C (12) in the header while only
            // transmitting the standard 10-byte payload (19 bytes total). 1MORE's own mobile app
            // hardcodes 19 bytes for 0x004E. If we have 19 bytes and either no more bytes arrived
            // or bytes [19..21] begin a new reply frame (0x01 0x01 / 0x01 0x00 / 0xFE), treat the
            // payload as 10 bytes so we don't starve and corrupt the next frame.
            let payload_len = if first == 0x01
                && command == cmd::DEVICE_INFO
                && declared_len > 10
                && self.buffer.len() >= HEADER_LEN + 10
                && (self.buffer.len() < HEADER_LEN + declared_len
                    || matches!(
                        self.buffer.get(HEADER_LEN + 10..HEADER_LEN + 12),
                        Some([0x01, 0x01]) | Some([0x01, 0x00])
                    )
                    || self.buffer.get(HEADER_LEN + 10) == Some(&0xFE))
            {
                10
            } else {
                declared_len
            };

            let total = HEADER_LEN + payload_len;
            if self.buffer.len() < total {
                break;
            }

            let frame = Frame {
                head: self.buffer[0],
                variant: self.buffer[1],
                command,
                sequence: ((self.buffer[6] as u16) << 8) | (self.buffer[7] as u16),
                checksum: self.buffer[8],
                payload: self.buffer[HEADER_LEN..total].to_vec(),
            };
            frames.push(frame);
            self.buffer.drain(..total);
        }

        frames
    }
}

/// Decoded payload of `DEVICE_INFO` (`0x004E`), 10 bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneMoreDeviceInfo {
    pub left_is_master: bool,
    pub left_version: String,
    pub left_battery: u8,
    pub right_version: String,
    pub right_battery: u8,
    pub case_battery: u8,
}

impl OneMoreDeviceInfo {
    pub fn parse(payload: &[u8]) -> Option<Self> {
        if payload.len() < 10 {
            return None;
        }
        let fmt_ver = |slice: &[u8]| {
            slice
                .iter()
                .map(|b| format!("{:x}", b))
                .collect::<Vec<_>>()
                .join(".")
        };
        Some(Self {
            left_is_master: payload[0] != 0,
            left_version: fmt_ver(&payload[1..4]),
            left_battery: payload[4],
            right_version: fmt_ver(&payload[5..8]),
            right_battery: payload[8],
            case_battery: payload[9],
        })
    }
}

/// Listen (ANC) mode wire values.
pub fn listen_mode_to_wire(id: &str) -> Option<u8> {
    match id {
        "off" => Some(0x00),
        "anc_strong" => Some(0x01),
        "anc_mild" => Some(0x02),
        "transparency" => Some(0x03),
        "wind_reduction" => Some(0x04),
        _ => None,
    }
}

pub fn wire_to_listen_mode(val: u8) -> Option<&'static str> {
    match val {
        0x00 => Some("off"),
        0x01 => Some("anc_strong"),
        0x02 => Some("anc_mild"),
        0x03 => Some("transparency"),
        0x04 => Some("wind_reduction"),
        _ => None,
    }
}

/// Connection / Latency / Codec mode wire values (`0x006B` / `0x006C`).
pub fn connection_mode_to_wire(id: &str) -> Option<u8> {
    match id {
        "standard" => Some(0x00),
        "low_latency" => Some(0x01),
        "ldac" => Some(0x02),
        _ => None,
    }
}

pub fn wire_to_connection_mode(val: u8) -> Option<&'static str> {
    match val {
        0x00 => Some("standard"),
        0x01 => Some("low_latency"),
        0x02 => Some("ldac"),
        _ => None,
    }
}

/// Per-model 10-band parametric EQ specification (frequencies in Hz, Q in hundredths, zero-dB raw gain).
#[derive(Debug, Clone, Copy)]
pub struct EqProfileSpec {
    pub hz: [u16; 10],
    pub q: [u16; 10],
    pub zero: u16,
}

impl EqProfileSpec {
    /// 1MORE SonoFlow (HC905) — verified against hardware in 1MAS & PairFree.
    pub const SONOFLOW_HC905: Self = Self {
        hz: [100, 229, 682, 1232, 2570, 3107, 4641, 6749, 9550, 14500],
        q: [80, 80, 80, 90, 140, 140, 150, 180, 110, 60],
        zero: 1200,
    };

    /// 1MORE SonoFlow SE (HC306).
    pub const SONOFLOW_SE: Self = Self {
        hz: [100, 250, 1000, 1475, 2600, 3700, 5500, 6800, 9550, 13000],
        q: [40, 120, 100, 180, 140, 60, 100, 300, 100, 60],
        zero: 1200,
    };

    /// 1MORE SonoFlow S (HC905S).
    pub const SONOFLOW_S: Self = Self {
        hz: [68, 288, 682, 1600, 2000, 3560, 4800, 7192, 9300, 13236],
        q: [60, 70, 80, 90, 100, 140, 150, 200, 220, 200],
        zero: 1500,
    };

    /// 1MORE SonoFlow Pro (HQ51).
    pub const SONOFLOW_PRO_HQ51: Self = Self {
        hz: [68, 282, 682, 1234, 2013, 3080, 4800, 6794, 9815, 13236],
        q: [60, 70, 80, 90, 100, 140, 150, 200, 220, 200],
        zero: 1500,
    };

    /// Encodes the 20-byte `GET_CUSTOM_EQ` (`0x0054`) request payload (10 frequencies, u16 big-endian).
    pub fn encode_get_payload(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(20);
        for &freq in &self.hz {
            out.extend_from_slice(&freq.to_be_bytes());
        }
        out
    }

    /// Encodes the 70-byte `SET_CUSTOM_EQ` (`0x0053`) write payload:
    /// 10 records of `[flag(1), raw_gain(2), freq(2), q(2)]` (big-endian).
    /// Gain range is -3.0..=+3.0 dB around `self.zero` (100 raw units = 1.0 dB).
    pub fn encode_set_payload(&self, gains_db: &[f32], flags: &[u8; 10]) -> Vec<u8> {
        let mut out = Vec::with_capacity(70);
        for i in 0..10 {
            let db = gains_db.get(i).copied().unwrap_or(0.0).clamp(-3.0, 3.0);
            let raw_gain = (self.zero as f32 + db * 100.0).round().max(0.0) as u16;
            out.push(flags[i]);
            out.extend_from_slice(&raw_gain.to_be_bytes());
            out.extend_from_slice(&self.hz[i].to_be_bytes());
            out.extend_from_slice(&self.q[i].to_be_bytes());
        }
        out
    }

    /// Parses a `GET_CUSTOM_EQ` (`0x0054`) reply payload (10 × 7-byte records) into `(gains_db, flags)`.
    pub fn parse_reply(&self, payload: &[u8]) -> Option<(Vec<f32>, [u8; 10])> {
        if payload.len() < 70 {
            return None;
        }
        let mut gains = Vec::with_capacity(10);
        let mut flags = [0x01u8; 10];
        for i in 0..10 {
            let base = i * 7;
            flags[i] = payload[base];
            let raw_gain = ((payload[base + 1] as u16) << 8) | (payload[base + 2] as u16);
            let db = ((raw_gain as f32 - self.zero as f32) / 100.0).clamp(-3.0, 3.0);
            let rounded = (db * 20.0).round() / 20.0;
            gains.push(rounded);
        }
        Some((gains, flags))
    }
}

pub fn format_hz_label(hz: u16) -> String {
    if hz >= 1000 {
        let khz = hz as f32 / 1000.0;
        if (khz - khz.round()).abs() < 0.05 {
            format!("{}k", khz.round() as u16)
        } else {
            format!("{:.1}k", khz)
        }
    } else {
        format!("{}", hz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_request_frame_with_valid_xor() {
        let frame = Frame::request(cmd::DEVICE_INFO, 1, vec![]);
        assert!(frame.checksum_valid());
        let bytes = frame.to_bytes();
        // 11 01 00 4E 00 00 00 01 XOR
        let expected_xor = 0x11 ^ 0x01 ^ 0x00 ^ 0x4E ^ 0x00 ^ 0x00 ^ 0x00 ^ 0x01;
        assert_eq!(bytes, vec![0x11, 0x01, 0x00, 0x4E, 0x00, 0x00, 0x00, 0x01, expected_xor]);
    }

    #[test]
    fn parses_fragmented_stream_and_skips_fe_noise() {
        let mut parser = FrameParser::new();
        let reply = Frame::response(cmd::GET_LISTEN_MODE, 2, vec![0x01]).to_bytes();

        // Prepend garbage + 13-byte 0xFE packet, then split reply in half.
        let mut chunk1 = vec![0x99, 0xFE, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        chunk1.extend_from_slice(&reply[..5]);
        assert!(parser.feed(&chunk1).is_empty());

        let parsed = parser.feed(&reply[5..]);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].command, cmd::GET_LISTEN_MODE);
        assert_eq!(parsed[0].payload, vec![0x01]);
        assert!(parsed[0].is_response());
        assert_eq!(parser.take_discarded().len(), 14);
    }

    #[test]
    fn handles_sonoflow_fw122_short_device_info_followed_by_listen_mode() {
        let mut parser = FrameParser::new();
        // Exact wire bytes captured from 1MORE SonoFlow FW 1.2.2:
        // Header declares length=0x000C (12), actual payload is 10 bytes (FW 1.2.2, 90% battery).
        let device_info_19b: Vec<u8> = vec![
            0x01, 0x01, 0x00, 0x4E, 0x00, 0x0C, 0x00, 0x01, 0x43, // header (len=12)
            0x00, 0x01, 0x02, 0x02, 0x5A, 0x01, 0x02, 0x02, 0x5A, 0x00, // 10-byte payload
        ];
        let f1 = parser.feed(&device_info_19b);
        assert_eq!(f1.len(), 1);
        assert_eq!(f1[0].command, cmd::DEVICE_INFO);
        let info = OneMoreDeviceInfo::parse(&f1[0].payload).expect("valid 10-byte info");
        assert_eq!(info.left_version, "1.2.2");
        assert_eq!(info.left_battery, 90);

        // Next frame (GET_LISTEN_MODE = Off) must parse cleanly with zero discarded bytes.
        let listen_reply: Vec<u8> = vec![0x01, 0x01, 0x00, 0x5F, 0x00, 0x01, 0x00, 0x02, 0x5C, 0x00];
        let f2 = parser.feed(&listen_reply);
        assert_eq!(f2.len(), 1);
        assert_eq!(f2[0].command, cmd::GET_LISTEN_MODE);
        assert_eq!(f2[0].payload, vec![0x00]);
        assert!(parser.take_discarded().is_empty());

        // Also test when both arrive concatenated in a single read!
        let mut combined = device_info_19b;
        combined.extend_from_slice(&listen_reply);
        let both = parser.feed(&combined);
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].command, cmd::DEVICE_INFO);
        assert_eq!(both[1].command, cmd::GET_LISTEN_MODE);
        assert!(parser.take_discarded().is_empty());
    }

    #[test]
    fn decodes_device_info_payload() {
        let payload = [0x01, 0x01, 0x00, 0x05, 85, 0x00, 0x00, 0x00, 0, 0];
        let info = OneMoreDeviceInfo::parse(&payload).expect("valid 10-byte payload");
        assert!(info.left_is_master);
        assert_eq!(info.left_version, "1.0.5");
        assert_eq!(info.left_battery, 85);
    }

    #[test]
    fn blocks_forbidden_ota_commands() {
        assert!(cmd::is_forbidden(0x0071));
        assert!(cmd::is_forbidden(0x0072));
        assert!(cmd::is_forbidden(0x0073));
        assert!(cmd::is_forbidden(0x0049));
        assert!(!cmd::is_forbidden(cmd::SET_LISTEN_MODE));
    }

    #[test]
    fn encodes_sonoflow_custom_eq_get_payload_matching_hardware() {
        let payload = EqProfileSpec::SONOFLOW_HC905.encode_get_payload();
        // Exact 20 bytes verified against real SonoFlow HC905 in 1MAS docs/HARDWARE.md:
        let expected: Vec<u8> = vec![
            0x00, 0x64, 0x00, 0xE5, 0x02, 0xAA, 0x04, 0xD0, 0x0A, 0x0A,
            0x0C, 0x23, 0x12, 0x21, 0x1A, 0x5D, 0x25, 0x4E, 0x38, 0xA4,
        ];
        assert_eq!(payload, expected);
    }

    #[test]
    fn round_trips_sonoflow_custom_eq_set_and_parse() {
        let spec = EqProfileSpec::SONOFLOW_HC905;
        let gains = vec![2.5, 1.0, 0.0, -1.5, -3.0, 0.5, 1.5, 2.0, 3.0, -0.5];
        let flags = [1, 1, 1, 1, 1, 1, 1, 1, 1, 2];
        let wire = spec.encode_set_payload(&gains, &flags);
        assert_eq!(wire.len(), 70);
        // Band 0: +2.5 dB => 1200 + 250 = 1450 (0x05AA)
        assert_eq!(&wire[0..7], &[0x01, 0x05, 0xAA, 0x00, 0x64, 0x00, 0x50]);
        // Band 9: flag 0x02, -0.5 dB => 1150 (0x047E)
        assert_eq!(&wire[63..70], &[0x02, 0x04, 0x7E, 0x38, 0xA4, 0x00, 0x3C]);

        let (parsed_gains, parsed_flags) = spec.parse_reply(&wire).expect("valid 70B reply");
        assert_eq!(parsed_gains, gains);
        assert_eq!(parsed_flags, flags);
    }
}
