//! Wire protocol and Bluetooth SAFER+ challenge-response auth for Xiaomi / Redmi Buds
//! over Classic Bluetooth RFCOMM (`0000FD2D-0000-1000-8000-00805F9B34FB`).
//!
//! Frame layout:
//!   `FE DC BA | type(1) | opcode(1) | length(2, BE) | [status(1)] | seq(1) | payload(N) | EF`
//!
//! - When `(type & 0x40) != 0` (requests/notifications: `0xC4`, `0xC0`, `0xC7`), there is NO
//!   status byte and `length = 1 + payload.len()`.
//! - When `(type & 0x40) == 0` (responses: `0x04`), a 1-byte status precedes `seq` and
//!   `length = 2 + payload.len()`.

use std::sync::OnceLock;

/// Primary Xiaomi / Redmi RFCOMM control service UUID (`MIWEAR` / `UUID_DEVICE_CTRL`).
pub const XIAOMI_MIWEAR_UUID: &str = "0000fd2d-0000-1000-8000-00805f9b34fb";

pub const FRAME_HEADER: [u8; 3] = [0xFE, 0xDC, 0xBA];
pub const FRAME_TRAILER: u8 = 0xEF;
const MAX_BODY_LEN: usize = 4096;

/// Frame direction / message kind.
pub mod msg_type {
    pub const PHONE_REQUEST: u8 = 0xC4;
    pub const RESPONSE: u8 = 0x04;
    pub const EARBUDS_REQUEST: u8 = 0xC0;
    pub const EARBUDS_NOTIFY: u8 = 0xC7;

    #[inline]
    pub const fn is_request(ty: u8) -> bool {
        (ty & 0x40) != 0
    }
}

/// Xiaomi / Redmi MMA protocol opcodes.
pub mod opcode {
    pub const GET_DEVICE_INFO: u8 = 0x02;
    pub const SET_ANC_OR_WEAR: u8 = 0x08;
    pub const GET_RUN_INFO: u8 = 0x09;
    pub const REPORT_STATUS: u8 = 0x0E;
    pub const AUTH_CHALLENGE: u8 = 0x50;
    pub const AUTH_CONFIRM: u8 = 0x51;
    pub const SET_CONFIG: u8 = 0xF2;
    pub const GET_CONFIG: u8 = 0xF3;
    pub const NOTIFY_CONFIG: u8 = 0xF4;

    pub fn name(op: u8) -> &'static str {
        match op {
            GET_DEVICE_INFO => "GET_DEVICE_INFO",
            SET_ANC_OR_WEAR => "ANC_OR_WEAR",
            GET_RUN_INFO => "GET_RUN_INFO",
            REPORT_STATUS => "REPORT_STATUS",
            AUTH_CHALLENGE => "AUTH_CHALLENGE",
            AUTH_CONFIRM => "AUTH_CONFIRM",
            SET_CONFIG => "SET_CONFIG",
            GET_CONFIG => "GET_CONFIG",
            NOTIFY_CONFIG => "NOTIFY_CONFIG",
            _ => "UNKNOWN",
        }
    }
}

/// Configuration TLV sub-codes used with `GET_CONFIG (0xF3)` / `SET_CONFIG (0xF2)` / `NOTIFY_CONFIG (0xF4)`.
pub mod config_code {
    pub const GESTURES: u8 = 0x02;
    pub const AUTO_ANSWER: u8 = 0x03;
    pub const DOUBLE_CONNECTION: u8 = 0x04;
    pub const EAR_DETECTION: u8 = 0x06;
    pub const EQ_PRESET: u8 = 0x07;
    pub const FIND_EARBUDS: u8 = 0x09;
    pub const LONG_GESTURES: u8 = 0x0A;
    pub const EFFECT_STRENGTH: u8 = 0x0B;
    pub const EARBUDS_POSITION: u8 = 0x0C;
    pub const ADAPTIVE_ANC: u8 = 0x25;
    pub const ADAPTIVE_SOUND: u8 = 0x29;
    /// Hardware-verified on Redmi Buds 4 Active (FW 0.6.1.3): `03 00 2F 01` / `03 00 2F 00`.
    pub const LOW_LATENCY: u8 = 0x2F;
    pub const CUSTOM_EQ_CURVE: u8 = 0x37;
}

/// Standard 10-band graphic EQ center frequencies for Redmi Buds models supporting Custom EQ.
pub const CUSTOM_EQ_FREQUENCIES: [u16; 10] = [
    62, 125, 250, 500, 1000, 2016, 4000, 8000, 12000, 16000,
];

/// Decoded protocol frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub msg_type: u8,
    pub opcode: u8,
    pub status: Option<u8>,
    pub seq: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn request(opcode: u8, seq: u8, payload: Vec<u8>) -> Self {
        Self {
            msg_type: msg_type::PHONE_REQUEST,
            opcode,
            status: None,
            seq,
            payload,
        }
    }

    pub fn response(opcode: u8, seq: u8, status: u8, payload: Vec<u8>) -> Self {
        Self {
            msg_type: msg_type::RESPONSE,
            opcode,
            status: Some(status),
            seq,
            payload,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let is_req = msg_type::is_request(self.msg_type);
        let body_len = self.payload.len() + if is_req { 1 } else { 2 };
        let mut out = Vec::with_capacity(8 + body_len);
        out.extend_from_slice(&FRAME_HEADER);
        out.push(self.msg_type);
        out.push(self.opcode);
        out.push(((body_len >> 8) & 0xFF) as u8);
        out.push((body_len & 0xFF) as u8);
        if !is_req {
            out.push(self.status.unwrap_or(0x00));
        }
        out.push(self.seq);
        out.extend_from_slice(&self.payload);
        out.push(FRAME_TRAILER);
        out
    }
}

/// Streaming frame parser tolerant of fragmented reads, coalesced packets, and stray bytes.
#[derive(Default)]
pub struct FrameParser {
    buf: Vec<u8>,
}

impl FrameParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, data: &[u8]) -> Vec<Frame> {
        self.buf.extend_from_slice(data);
        let mut frames = Vec::new();

        loop {
            let Some(pos) = self
                .buf
                .windows(3)
                .position(|w| w == FRAME_HEADER)
            else {
                // Keep up to 2 trailing bytes in case they start a split header.
                if self.buf.len() > 2 {
                    let drop_n = self.buf.len() - 2;
                    self.buf.drain(..drop_n);
                }
                break;
            };

            if pos > 0 {
                self.buf.drain(..pos);
            }

            if self.buf.len() < 7 {
                break;
            }

            let ty = self.buf[3];
            let op = self.buf[4];
            let body_len = ((self.buf[5] as usize) << 8) | (self.buf[6] as usize);
            let is_req = msg_type::is_request(ty);
            let min_len = if is_req { 1 } else { 2 };

            if body_len < min_len || body_len > MAX_BODY_LEN {
                self.buf.drain(..1);
                continue;
            }

            let total_len = 7 + body_len + 1;
            if self.buf.len() < total_len {
                break;
            }

            if self.buf[total_len - 1] != FRAME_TRAILER {
                self.buf.drain(..1);
                continue;
            }

            let (status, seq, payload_start) = if is_req {
                (None, self.buf[7], 8)
            } else {
                (Some(self.buf[7]), self.buf[8], 9)
            };
            let payload = self.buf[payload_start..(total_len - 1)].to_vec();

            frames.push(Frame {
                msg_type: ty,
                opcode: op,
                status,
                seq,
                payload,
            });
            self.buf.drain(..total_len);
        }

        frames
    }
}

/// Parses `len | tag | value...` TLV records where `len` includes the `tag` byte.
pub fn parse_tlv(payload: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut entries = Vec::new();
    let mut i = 0;
    while i + 1 < payload.len() {
        let len = payload[i] as usize;
        if len < 1 || i + 1 + len > payload.len() {
            break;
        }
        let tag = payload[i + 1];
        let val = payload[(i + 2)..(i + 1 + len)].to_vec();
        entries.push((tag, val));
        i += 1 + len;
    }
    entries
}

/// Battery reading for a single component (left earbud, right earbud, or charging case).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentBattery {
    pub percent: u8,
    pub charging: bool,
}

impl ComponentBattery {
    /// Decodes a raw Xiaomi battery byte: bit 7 = charging flag, bits 0..6 = percentage, `0xFF` = absent/unknown.
    pub fn from_raw(raw: u8) -> Option<Self> {
        if raw == 0xFF {
            return None;
        }
        let pct = raw & 0x7F;
        if pct > 100 {
            return None;
        }
        Some(Self {
            percent: pct,
            charging: (raw & 0x80) != 0,
        })
    }
}

/// Parsed L / R / Case battery snapshot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TwsBattery {
    pub left: Option<ComponentBattery>,
    pub right: Option<ComponentBattery>,
    pub case: Option<ComponentBattery>,
}

impl TwsBattery {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self {
            left: bytes.first().copied().and_then(ComponentBattery::from_raw),
            right: bytes.get(1).copied().and_then(ComponentBattery::from_raw),
            case: bytes.get(2).copied().and_then(ComponentBattery::from_raw),
        }
    }
}

/// Parsed `GET_DEVICE_INFO (0x02)` response.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedDeviceInfo {
    pub name: Option<String>,
    pub firmware: Option<String>,
    pub hardware: Option<String>,
    pub battery: TwsBattery,
}

fn format_bcd_version(a: u8, b: u8) -> String {
    format!("{}.{}.{}.{}", a >> 4, a & 0x0F, b >> 4, b & 0x0F)
}

pub fn parse_device_info(payload: &[u8]) -> ParsedDeviceInfo {
    let mut info = ParsedDeviceInfo::default();
    for (tag, data) in parse_tlv(payload) {
        match tag {
            0x00 if !data.is_empty() => {
                info.name = Some(String::from_utf8_lossy(&data).trim().to_string());
            }
            0x01 if data.len() >= 2 => {
                info.firmware = Some(format_bcd_version(data[0], data[1]));
            }
            0x03 if data.len() >= 4 => {
                info.hardware = Some(format!(
                    "VID: 0x{:02X}{:02X}, PID: 0x{:02X}{:02X}",
                    data[0], data[1], data[2], data[3]
                ));
            }
            0x07 => {
                info.battery = TwsBattery::from_bytes(&data);
            }
            _ => {}
        }
    }
    info
}

/// Parsed `GET_RUN_INFO (0x09)` response.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedRunInfo {
    pub noise_mode: Option<u8>,
    pub wearing_detection: Option<bool>,
}

pub fn parse_run_info(payload: &[u8]) -> ParsedRunInfo {
    let mut info = ParsedRunInfo::default();
    for (tag, data) in parse_tlv(payload) {
        let Some(&first) = data.first() else {
            continue;
        };
        match tag {
            0x09 => info.noise_mode = Some(first),
            // On the wire, 0x00 means wearing detection enabled.
            0x0A => info.wearing_detection = Some(first == 0x00),
            _ => {}
        }
    }
    info
}

/// Parsed `GET_CONFIG (0xF3)` / `NOTIFY_CONFIG (0xF4)` TLV entries (`len | 0x00 | code | value...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigEntry {
    AutoAnswer(bool),
    DoubleConnection(bool),
    LowLatency(bool),
    EarDetection(bool),
    EqPreset(u8),
    AdaptiveAnc(bool),
    AdaptiveSound(bool),
    CustomEqGains(Vec<i8>),
    Raw { code: u8, data: Vec<u8> },
}

pub fn parse_config_entries(payload: &[u8]) -> Vec<ConfigEntry> {
    let mut out = Vec::new();
    for (_zero, body) in parse_tlv(payload) {
        let Some(&code) = body.first() else {
            continue;
        };
        let data = &body[1..];
        match code {
            config_code::AUTO_ANSWER if !data.is_empty() => {
                out.push(ConfigEntry::AutoAnswer(data[0] == 0x01));
            }
            config_code::DOUBLE_CONNECTION if !data.is_empty() => {
                out.push(ConfigEntry::DoubleConnection(data[0] == 0x01));
            }
            config_code::LOW_LATENCY if !data.is_empty() => {
                out.push(ConfigEntry::LowLatency(data[0] == 0x01));
            }
            config_code::EAR_DETECTION if !data.is_empty() => {
                // Wire-inverted: 0x00 = enabled.
                out.push(ConfigEntry::EarDetection(data[0] == 0x00));
            }
            config_code::EQ_PRESET if !data.is_empty() => {
                out.push(ConfigEntry::EqPreset(data[0]));
            }
            config_code::ADAPTIVE_ANC if !data.is_empty() => {
                out.push(ConfigEntry::AdaptiveAnc(data[0] == 0x01));
            }
            config_code::ADAPTIVE_SOUND if !data.is_empty() => {
                out.push(ConfigEntry::AdaptiveSound(data[0] == 0x01));
            }
            config_code::CUSTOM_EQ_CURVE if body.len() >= 10 => {
                // Gains start at offset 10 inside `body` (after code + header + first freq), stride 3.
                let mut gains = Vec::with_capacity(10);
                let mut idx = 10;
                while idx < body.len() && gains.len() < 10 {
                    if let Some(g) = decode_eq_gain(body[idx]) {
                        gains.push(g);
                    }
                    idx += 3;
                }
                if gains.len() == 10 {
                    out.push(ConfigEntry::CustomEqGains(gains));
                }
            }
            _ => {
                out.push(ConfigEntry::Raw {
                    code,
                    data: data.to_vec(),
                });
            }
        }
    }
    out
}

/// Encodes a signed dB gain (`-6..=6`) to Xiaomi wire format: positive as-is, negative as `0x80 | |dB|`.
pub fn encode_eq_gain(db: i8) -> u8 {
    let clamped = db.clamp(-6, 6);
    if clamped >= 0 {
        clamped as u8
    } else {
        0x80 | ((-clamped) as u8)
    }
}

/// Decodes a Xiaomi wire gain byte back to `-6..=6` dB.
pub fn decode_eq_gain(raw: u8) -> Option<i8> {
    let mag = (raw & 0x7F) as i8;
    if mag > 6 {
        return None;
    }
    if (raw & 0x80) != 0 {
        Some(if mag == 0 { 0 } else { -mag })
    } else {
        Some(mag)
    }
}

/// Builds the `SET_CONFIG (0xF2)` payload for the 10-band custom equalizer (`0x37`).
pub fn encode_custom_eq_payload(gains_db: &[i8; 10]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(37);
    payload.extend_from_slice(&[
        0x24,
        0x00,
        config_code::CUSTOM_EQ_CURVE,
        0x05,
        0x01,
        0x01,
        10,
    ]);
    for (&freq, &gain) in CUSTOM_EQ_FREQUENCIES.iter().zip(gains_db.iter()) {
        payload.push((freq >> 8) as u8);
        payload.push((freq & 0xFF) as u8);
        payload.push(encode_eq_gain(gain));
    }
    payload
}

// ---------------------------------------------------------------------------
// Bluetooth-flavoured SAFER+ (128-bit key, 8 rounds) mutual authentication
// ---------------------------------------------------------------------------

struct SaferTables {
    bias: [[u8; 16]; 16],
    exp: [u8; 256],
    log: [u8; 256],
}

const SAFER_PLAINTEXT: [u8; 16] = [
    0x11, 0x22, 0x33, 0x33, 0x22, 0x11, 0x11, 0x22,
    0x33, 0x33, 0x22, 0x11, 0x11, 0x22, 0x33, 0x33,
];

/// Standard SAFER+ 16x16 linear diffusion matrix (Massey et al. / Bluetooth E1 Ar).
const SAFER_MATRIX: [[i32; 16]; 16] = [
    [2, 1, 1, 1, 4, 2, 1, 1, 2, 2, 4, 2, 4, 4, 16, 8],
    [2, 1, 1, 1, 4, 2, 1, 1, 1, 1, 2, 1, 2, 2, 8, 4],
    [1, 1, 4, 2, 2, 2, 4, 2, 16, 8, 4, 4, 2, 1, 1, 1],
    [1, 1, 4, 2, 1, 1, 2, 1, 8, 4, 2, 2, 2, 1, 1, 1],
    [16, 8, 2, 2, 4, 2, 4, 4, 1, 1, 4, 2, 1, 1, 2, 1],
    [8, 4, 1, 1, 2, 1, 2, 2, 1, 1, 4, 2, 1, 1, 2, 1],
    [2, 2, 4, 2, 4, 4, 16, 8, 2, 1, 1, 1, 4, 2, 1, 1],
    [1, 1, 2, 1, 2, 2, 8, 4, 2, 1, 1, 1, 4, 2, 1, 1],
    [4, 2, 4, 4, 16, 8, 2, 2, 1, 1, 2, 1, 1, 1, 4, 2],
    [2, 1, 2, 2, 8, 4, 1, 1, 1, 1, 2, 1, 1, 1, 4, 2],
    [4, 4, 16, 8, 1, 1, 2, 1, 4, 2, 1, 1, 4, 2, 2, 2],
    [2, 2, 8, 4, 1, 1, 2, 1, 4, 2, 1, 1, 2, 1, 1, 1],
    [1, 1, 2, 1, 1, 1, 4, 2, 4, 4, 16, 8, 2, 2, 4, 2],
    [1, 1, 2, 1, 1, 1, 4, 2, 2, 2, 8, 4, 1, 1, 2, 1],
    [4, 2, 1, 1, 2, 1, 1, 1, 4, 2, 2, 2, 16, 8, 4, 4],
    [4, 2, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 8, 4, 2, 2],
];

fn mod_pow(mut base: u32, mut exp: u32, modulus: u32) -> u32 {
    let mut acc = 1u32;
    base %= modulus;
    while exp > 0 {
        if (exp & 1) == 1 {
            acc = (acc * base) % modulus;
        }
        base = (base * base) % modulus;
        exp >>= 1;
    }
    acc
}

fn safer_tables() -> &'static SaferTables {
    static TABLES: OnceLock<SaferTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut bias = [[0u8; 16]; 16];
        for (i, row) in bias.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                let e = (17 * (i + 2) + (j + 1)) as u32;
                let inner = mod_pow(45, e, 257);
                let val = mod_pow(45, inner, 257);
                *cell = if val == 256 { 0 } else { val as u8 };
            }
        }

        let mut exp = [0u8; 256];
        let mut log = [0u8; 256];
        for i in 0..256usize {
            let v = mod_pow(45, i as u32, 257);
            exp[i] = if i == 128 { 0 } else { v as u8 };
            if i == 0 {
                log[0] = 128;
            } else if v != 256 {
                log[v as usize] = i as u8;
            }
        }

        SaferTables { bias, exp, log }
    })
}

#[inline]
const fn is_xor_lane(i: usize) -> bool {
    ((1u16 << i) & 0x9999) != 0
}

/// Computes the 16-byte SAFER+ authentication response to a 16-byte challenge.
pub fn compute_auth_response(challenge: &[u8; 16]) -> [u8; 16] {
    let t = safer_tables();

    // Key schedule: 17 round subkeys of 16 bytes each.
    let mut subkeys = [[0u8; 16]; 17];
    let mut k0 = *challenge;
    k0[15] ^= 0x06;
    subkeys[0] = k0;

    let mut reg = [0u8; 17];
    reg[..16].copy_from_slice(&k0);
    reg[16] = k0.iter().fold(0u8, |acc, &b| acc ^ b);

    for k_idx in 1..=16 {
        for slot in &mut reg {
            *slot = slot.rotate_left(3);
        }
        for i in 0..16 {
            subkeys[k_idx][i] = reg[(k_idx + i) % 17].wrapping_add(t.bias[k_idx - 1][i]);
        }
    }

    // 8-round encryption of the fixed plaintext block (with Bluetooth Ar round-2 feed-forward).
    let mut state = SAFER_PLAINTEXT;
    for round in 0..8 {
        if round == 2 {
            for i in 0..16 {
                state[i] = if is_xor_lane(i) {
                    state[i] ^ SAFER_PLAINTEXT[i]
                } else {
                    state[i].wrapping_add(SAFER_PLAINTEXT[i])
                };
            }
        }
        for i in 0..16 {
            let k = subkeys[round * 2][i];
            state[i] = if is_xor_lane(i) {
                state[i] ^ k
            } else {
                state[i].wrapping_add(k)
            };
        }
        for i in 0..16 {
            state[i] = if is_xor_lane(i) {
                t.exp[state[i] as usize]
            } else {
                t.log[state[i] as usize]
            };
        }
        for i in 0..16 {
            let k = subkeys[round * 2 + 1][i];
            state[i] = if is_xor_lane(i) {
                k.wrapping_add(state[i])
            } else {
                k ^ state[i]
            };
        }

        let prev = state;
        for i in 0..16 {
            let mut sum = 0u8;
            for j in 0..16 {
                let prod = SAFER_MATRIX[i][j].wrapping_mul(prev[j] as i8 as i32);
                sum = sum.wrapping_add(prod as u8);
            }
            state[i] = sum;
        }
    }

    for i in 0..16 {
        let k = subkeys[16][i];
        state[i] = if is_xor_lane(i) {
            k ^ state[i]
        } else {
            state[i].wrapping_add(k)
        };
    }

    state
}

/// Generates a 16-byte pseudo-random challenge without pulling extra RNG crates.
pub fn generate_challenge() -> [u8; 16] {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0x1234_5678_9ABC_DEF0);
    let mut state = (nanos as u64) ^ ((nanos >> 64) as u64) ^ 0xA5A5_5A5A_1357_2468;
    let mut out = [0u8; 16];
    for chunk in out.chunks_exact_mut(8) {
        // SplitMix64
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        chunk.copy_from_slice(&z.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safer_plus_matches_real_xiaomi_hardware_vectors() {
        let zero = [0u8; 16];
        assert_eq!(
            compute_auth_response(&zero),
            [
                0xBC, 0xA5, 0x90, 0x5B, 0xC8, 0x49, 0x39, 0x2E,
                0x7B, 0xF9, 0xFD, 0xCD, 0xC5, 0x70, 0xEF, 0x77,
            ]
        );

        let challenge = [
            0x67, 0xC6, 0x69, 0x73, 0x51, 0xFF, 0x4A, 0xEC,
            0x29, 0xCD, 0xBA, 0xAB, 0xF2, 0xFB, 0xE3, 0x46,
        ];
        assert_eq!(
            compute_auth_response(&challenge),
            [
                0x12, 0x95, 0x3F, 0xFA, 0x34, 0xF0, 0xB8, 0x75,
                0xCD, 0x3B, 0x68, 0x50, 0xB9, 0x74, 0x85, 0x6C,
            ]
        );
    }

    #[test]
    fn encodes_and_parses_requests_and_responses() {
        let req = Frame::request(opcode::GET_DEVICE_INFO, 0x02, vec![0xFF, 0xFF, 0xFF, 0xFF]);
        let wire = req.encode();
        assert_eq!(
            wire,
            vec![0xFE, 0xDC, 0xBA, 0xC4, 0x02, 0x00, 0x05, 0x02, 0xFF, 0xFF, 0xFF, 0xFF, 0xEF]
        );

        let mut parser = FrameParser::new();
        // Feed leading noise + split frame across two chunks
        assert!(parser.feed(&[0x00, 0x99, 0xFE, 0xDC]).is_empty());
        let parsed = parser.feed(&wire[2..]);
        assert_eq!(parsed, vec![req]);

        let resp = Frame::response(opcode::AUTH_CONFIRM, 0x5E, 0x00, vec![0x01]);
        assert_eq!(
            resp.encode(),
            vec![0xFE, 0xDC, 0xBA, 0x04, 0x51, 0x00, 0x03, 0x00, 0x5E, 0x01, 0xEF]
        );
    }

    #[test]
    fn decodes_device_info_name_firmware_and_tws_battery() {
        // Real captured GET_DEVICE_INFO payload (after status & seq).
        let payload = [
            0x0D, 0x00, b'R', b'E', b'D', b'M', b'I', b' ', b'B', b'u', b'd', b's', b' ', b'8',
            0x05, 0x01, 0x52, 0x02, 0x52, 0x02,
            0x05, 0x03, 0x27, 0x17, 0x50, 0xF3,
            0x04, 0x07, 0xDE, 0xDE, 0x4F,
        ];
        let info = parse_device_info(&payload);
        assert_eq!(info.name.as_deref(), Some("REDMI Buds 8"));
        assert_eq!(info.firmware.as_deref(), Some("5.2.0.2"));
        assert_eq!(info.hardware.as_deref(), Some("VID: 0x2717, PID: 0x50F3"));
        assert_eq!(
            info.battery.left,
            Some(ComponentBattery { percent: 94, charging: true })
        );
        assert_eq!(
            info.battery.right,
            Some(ComponentBattery { percent: 94, charging: true })
        );
        assert_eq!(
            info.battery.case,
            Some(ComponentBattery { percent: 79, charging: false })
        );
    }

    #[test]
    fn encodes_custom_eq_gains_in_signed_magnitude_format() {
        assert_eq!(encode_eq_gain(0), 0x00);
        assert_eq!(encode_eq_gain(6), 0x06);
        assert_eq!(encode_eq_gain(-4), 0x84);
        assert_eq!(decode_eq_gain(0x84), Some(-4));
        assert_eq!(decode_eq_gain(0x06), Some(6));

        let payload = encode_custom_eq_payload(&[0, 1, 2, 3, -1, -2, -3, 0, 4, -6]);
        assert_eq!(payload.len(), 37);
        assert_eq!(&payload[..7], &[0x24, 0x00, 0x37, 0x05, 0x01, 0x01, 0x0A]);
    }
}
