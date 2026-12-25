/// Sony MDR v1/v2 Bluetooth RFCOMM Wire Protocol
///
/// Reference: SonyHeadphonesClient (`Plutoberth/SonyHeadphonesClient`) and Gadgetbridge.
///
/// RFCOMM Service UUIDs:
/// - MDR v1 (WH-1000XM3 / WH-1000XM4 / WF-1000XM4): `96cc203e-5068-46ad-b32d-e316f5e069ba`
/// - MDR v2 (WH-1000XM5 / WF-1000XM5 / ULT WEAR):   `956c7b26-d49a-4ba8-b03f-b17d393cb6e2`
///
/// Wire frame:
///   START(0x3E) | ESCAPED(DATA_TYPE(1) | SEQ(1) | PAYLOAD_LEN(4 BE) | PAYLOAD | CHECKSUM(1)) | END(0x3C)
///
/// Escape rules (sentry = 0x3D = 61):
///   0x3C (60) -> 0x3D 0x2C (61, 44)
///   0x3D (61) -> 0x3D 0x2D (61, 45)
///   0x3E (62) -> 0x3D 0x2E (61, 46)

pub const SONY_MDR_UUIDS: &[&str] = &[
    "96cc203e-5068-46ad-b32d-e316f5e069ba",
    "956c7b26-d49a-4ba8-b03f-b17d393cb6e2",
];

pub const START_MARKER: u8 = 0x3E; // 62
pub const END_MARKER: u8 = 0x3C; // 60
pub const ESCAPE_SENTRY: u8 = 0x3D; // 61
const ESCAPED_60: u8 = 44; // 0x2C
const ESCAPED_61: u8 = 45; // 0x2D
const ESCAPED_62: u8 = 46; // 0x2E

pub mod data_type {
    pub const ACK: u8 = 0x01;
    pub const DATA_MDR: u8 = 0x0C;
    pub const DATA_MDR_NO2: u8 = 0x0E;
}

pub mod cmd {
    pub const COMMON_GET_DEVICE_INFO: u8 = 0x04;
    pub const COMMON_RET_DEVICE_INFO: u8 = 0x05;
    pub const COMMON_GET_BATTERY_LEVEL: u8 = 0x10;
    pub const COMMON_RET_BATTERY_LEVEL: u8 = 0x11;
    pub const EQEBB_GET_PARAM: u8 = 0x56;
    pub const EQEBB_RET_PARAM: u8 = 0x57;
    pub const EQEBB_SET_PARAM: u8 = 0x58;
    pub const NCASM_GET_PARAM: u8 = 0x66;
    pub const NCASM_RET_PARAM: u8 = 0x67;
    pub const NCASM_SET_PARAM: u8 = 0x68;
    pub const AUDIO_GET_PARAM: u8 = 0xE6;
    pub const AUDIO_RET_PARAM: u8 = 0xE7;
    pub const AUDIO_SET_PARAM: u8 = 0xE8;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdrFrame {
    pub data_type: u8,
    pub seq: u8,
    pub payload: Vec<u8>,
}

pub fn escape_specials(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len() + 4);
    for &b in src {
        match b {
            END_MARKER => {
                out.push(ESCAPE_SENTRY);
                out.push(ESCAPED_60);
            }
            ESCAPE_SENTRY => {
                out.push(ESCAPE_SENTRY);
                out.push(ESCAPED_61);
            }
            START_MARKER => {
                out.push(ESCAPE_SENTRY);
                out.push(ESCAPED_62);
            }
            _ => out.push(b),
        }
    }
    out
}

pub fn unescape_specials(src: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(src.len());
    let mut i = 0;
    while i < src.len() {
        let b = src[i];
        if b == ESCAPE_SENTRY {
            i += 1;
            let next = *src.get(i)?;
            match next {
                ESCAPED_60 => out.push(END_MARKER),
                ESCAPED_61 => out.push(ESCAPE_SENTRY),
                ESCAPED_62 => out.push(START_MARKER),
                _ => return None,
            }
        } else {
            out.push(b);
        }
        i += 1;
    }
    Some(out)
}

pub fn sum_checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

impl MdrFrame {
    pub fn to_bytes(&self) -> Vec<u8> {
        let len = self.payload.len() as u32;
        let mut inner = Vec::with_capacity(7 + self.payload.len());
        inner.push(self.data_type);
        inner.push(self.seq);
        inner.extend_from_slice(&len.to_be_bytes());
        inner.extend_from_slice(&self.payload);
        let csum = sum_checksum(&inner);
        inner.push(csum);

        let escaped = escape_specials(&inner);
        let mut frame = Vec::with_capacity(escaped.len() + 2);
        frame.push(START_MARKER);
        frame.extend_from_slice(&escaped);
        frame.push(END_MARKER);
        frame
    }

    pub fn ack(received_seq: u8) -> Self {
        Self {
            data_type: data_type::ACK,
            seq: 1u8.wrapping_sub(received_seq & 1),
            payload: vec![],
        }
    }
}

/// Streaming Sony MDR frame parser (resyncs on `0x3E` .. `0x3C`, validates checksum).
#[derive(Debug, Default)]
pub struct MdrParser {
    buf: Vec<u8>,
}

impl MdrParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<MdrFrame> {
        self.buf.extend_from_slice(bytes);
        let mut out = Vec::new();

        loop {
            let Some(start) = self.buf.iter().position(|&b| b == START_MARKER) else {
                self.buf.clear();
                break;
            };
            if start > 0 {
                self.buf.drain(..start);
            }
            let Some(rel_end) = self.buf[1..].iter().position(|&b| b == END_MARKER) else {
                break;
            };
            let end = rel_end + 1;
            let raw_inner = self.buf[1..end].to_vec();
            self.buf.drain(..=end);

            if let Some(unescaped) = unescape_specials(&raw_inner) {
                if unescaped.len() >= 7 {
                    let expected = *unescaped.last().unwrap();
                    let actual = sum_checksum(&unescaped[..unescaped.len() - 1]);
                    if expected == actual {
                        let data_type = unescaped[0];
                        let seq = unescaped[1];
                        let len = u32::from_be_bytes([
                            unescaped[2],
                            unescaped[3],
                            unescaped[4],
                            unescaped[5],
                        ]) as usize;
                        let body = &unescaped[6..unescaped.len() - 1];
                        if body.len() >= len {
                            out.push(MdrFrame {
                                data_type,
                                seq,
                                payload: body[..len].to_vec(),
                            });
                        }
                    }
                }
            }
        }
        out
    }
}

/// Builds a Sony MDR v1 NCASM_SET_PARAM (`0x68`) payload for Off / ANC / Ambient Sound.
pub fn encode_ncasm_set(mode_id: &str) -> Option<Vec<u8>> {
    match mode_id {
        // Off: effect=0 (OFF), setting=2 (DUAL_SINGLE_OFF), nc=0 (OFF), asm_type=1 (LEVEL), asm_id=0 (NORMAL), level=0
        "off" => Some(vec![cmd::NCASM_SET_PARAM, 0x02, 0x00, 0x02, 0x00, 0x01, 0x00, 0x00]),
        // Noise Canceling: effect=1 (ON), setting=2 (DUAL_SINGLE_OFF), nc=2 (DUAL), asm_type=1, asm_id=0, level=0
        "anc" => Some(vec![cmd::NCASM_SET_PARAM, 0x02, 0x01, 0x02, 0x02, 0x01, 0x00, 0x00]),
        // Ambient Sound: effect=1 (ON), setting=2, nc=0, asm_type=1, asm_id=0, level=15 (out of 20)
        "ambient" => Some(vec![cmd::NCASM_SET_PARAM, 0x02, 0x01, 0x02, 0x00, 0x01, 0x00, 0x0F]),
        _ => None,
    }
}

/// Maps Sony EQ preset key to MDR EQEBB preset ID byte.
pub fn eq_preset_to_wire(id: &str) -> Option<u8> {
    match id {
        "off" => Some(0x00),
        "bright" => Some(0x10),
        "excited" => Some(0x11),
        "mellow" => Some(0x12),
        "relaxed" => Some(0x13),
        "vocal" => Some(0x14),
        "treble_boost" => Some(0x15),
        "bass_boost" => Some(0x16),
        "speech" => Some(0x17),
        "custom" => Some(0xA0),
        _ => None,
    }
}

pub fn wire_to_eq_preset(val: u8) -> Option<&'static str> {
    match val {
        0x00 => Some("off"),
        0x10 => Some("bright"),
        0x11 => Some("excited"),
        0x12 => Some("mellow"),
        0x13 => Some("relaxed"),
        0x14 => Some("vocal"),
        0x15 => Some("treble_boost"),
        0x16 => Some("bass_boost"),
        0x17 => Some("speech"),
        0xA0 | 0xA1 | 0xA2 => Some("custom"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_unescapes_special_markers() {
        let raw = vec![0x01, 0x3C, 0x3D, 0x3E, 0xFF];
        let esc = escape_specials(&raw);
        assert_eq!(esc, vec![0x01, 0x3D, 0x2C, 0x3D, 0x2D, 0x3D, 0x2E, 0xFF]);
        assert_eq!(unescape_specials(&esc).unwrap(), raw);
    }

    #[test]
    fn round_trips_mdr_frame_with_checksum_and_escaped_payload() {
        let frame = MdrFrame {
            data_type: data_type::DATA_MDR,
            seq: 0,
            payload: vec![cmd::NCASM_SET_PARAM, 0x3C, 0x3D, 0x3E, 0x01],
        };
        let wire = frame.to_bytes();
        assert_eq!(wire.first(), Some(&START_MARKER));
        assert_eq!(wire.last(), Some(&END_MARKER));

        let mut parser = MdrParser::new();
        // Feed fragmented in two pieces
        assert!(parser.feed(&wire[..5]).is_empty());
        let parsed = parser.feed(&wire[5..]);
        assert_eq!(parsed, vec![frame]);
    }

    #[test]
    fn ack_flips_sequence_bit() {
        assert_eq!(MdrFrame::ack(0).seq, 1);
        assert_eq!(MdrFrame::ack(1).seq, 0);
    }
}
