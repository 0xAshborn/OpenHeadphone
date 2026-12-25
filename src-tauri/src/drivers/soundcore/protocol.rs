/// Anker Soundcore Bluetooth RFCOMM Wire Protocol
///
/// Reference: OpenSCQ30 (`Oppzippy/OpenSCQ30`).
///
/// Outbound frame layout:
///   HEADER(5: 08 EE 00 00 00) | COMMAND(2) | TOTAL_LEN(2 LE) | BODY(...) | CHECKSUM(1 = sum mod 256)
///
/// Inbound frame layout:
///   HEADER(5: 09 FF 00 00 01) | COMMAND(2) | TOTAL_LEN(2 LE) | BODY(...) | CHECKSUM(1)

pub const SOUNDCORE_RFCOMM_UUIDS: &[&str] = &[
    "011cf5da-0000-1000-8000-00805f9b34fb",
    "0cf12d31-fac3-4584-9b84-802595140453",
    "00001101-0000-1000-8000-00805f9b34fb",
];

pub const OUTBOUND_HEADER: [u8; 5] = [0x08, 0xEE, 0x00, 0x00, 0x00];
pub const INBOUND_HEADER: [u8; 5] = [0x09, 0xFF, 0x00, 0x00, 0x01];

pub mod cmd {
    pub const REQUEST_STATE: [u8; 2] = [0x01, 0x01];
    pub const SET_GAMING_MODE: [u8; 2] = [0x01, 0x87];
    pub const SET_EQUALIZER: [u8; 2] = [0x02, 0x81];
    pub const SET_SOUND_MODES: [u8; 2] = [0x06, 0x81];
}

pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// Builds a complete outbound Soundcore packet with little-endian total length and trailing checksum.
pub fn build_outbound(command: [u8; 2], body: &[u8]) -> Vec<u8> {
    let total_len = (5 + 2 + 2 + body.len() + 1) as u16;
    let mut out = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(&OUTBOUND_HEADER);
    out.extend_from_slice(&command);
    out.extend_from_slice(&total_len.to_le_bytes());
    out.extend_from_slice(body);
    let csum = checksum(&out);
    out.push(csum);
    out
}

/// Builds `SetSoundModes` (`0x06 0x81`) body: `[ambient_mode, nc_mode, transparency_mode, custom_nc]`.
pub fn encode_sound_mode(mode_id: &str) -> Option<Vec<u8>> {
    match mode_id {
        // Noise Canceling (Outdoor / Max)
        "anc" => Some(vec![0x00, 0x01, 0x01, 0x00]),
        // Noise Canceling (Transport)
        "anc_transport" => Some(vec![0x00, 0x00, 0x01, 0x00]),
        // Transparency (Fully Transparent)
        "transparency" => Some(vec![0x01, 0x00, 0x00, 0x00]),
        // Normal / Off
        "off" => Some(vec![0x02, 0x00, 0x01, 0x00]),
        _ => None,
    }
}

/// Standard 8-band Soundcore EQ presets (`(preset_id_u16_le, [8 bands in dB])`).
pub fn preset_eq_values(preset_id: &str) -> Option<(u16, [f32; 8])> {
    match preset_id {
        "signature" => Some((0x0000, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])),
        "acoustic" => Some((0x0001, [4.0, 1.0, 2.0, 2.0, 4.0, 4.0, 4.0, 2.0])),
        "bass_booster" => Some((0x0002, [4.0, 3.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0])),
        "bass_reducer" => Some((0x0003, [-4.0, -3.0, -1.5, 0.0, 0.0, 0.0, 0.0, 0.0])),
        "classical" => Some((0x0004, [3.0, 3.0, -2.0, -2.0, 0.0, 2.0, 3.0, 4.0])),
        "podcast" => Some((0x0005, [-3.0, 2.0, 4.0, 4.0, 3.0, 2.0, 0.0, -2.0])),
        "electronic" => Some((0x0008, [3.5, 2.5, -1.5, 0.0, -1.0, 2.0, 3.5, 3.5])),
        "hip_hop" => Some((0x000A, [4.0, 3.0, 0.0, -1.0, 1.0, 1.0, 2.5, 3.0])),
        "pop" => Some((0x000F, [-1.0, 1.5, 3.0, 3.0, 1.5, -1.0, -1.5, -1.5])),
        "rock" => Some((0x0012, [3.0, 2.0, -1.0, -1.5, -0.5, 2.0, 3.5, 3.5])),
        "treble_reducer" => Some((0x0015, [0.0, 0.0, 0.0, -2.0, -3.0, -4.0, -4.0, -6.0])),
        _ => None,
    }
}

/// Encodes Soundcore 8-band EQ body (`preset_id: u16 LE` + 8 × `u8` where `120 = 0.0 dB`, step `0.1 dB`).
pub fn encode_eq_body(preset_id: u16, gains_db: &[f32]) -> Vec<u8> {
    let mut body = Vec::with_capacity(10);
    body.extend_from_slice(&preset_id.to_le_bytes());
    for i in 0..8 {
        let db = gains_db.get(i).copied().unwrap_or(0.0).clamp(-6.0, 6.0);
        let raw = (db * 10.0 + 120.0).round().clamp(60.0, 180.0) as u8;
        body.push(raw);
    }
    body
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundcorePacket {
    pub command: [u8; 2],
    pub body: Vec<u8>,
}

/// Streaming Soundcore inbound packet parser (`09 FF 00 00 01 ...`).
#[derive(Debug, Default)]
pub struct SoundcoreParser {
    buf: Vec<u8>,
}

impl SoundcoreParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<SoundcorePacket> {
        self.buf.extend_from_slice(bytes);
        let mut out = Vec::new();

        while self.buf.len() >= 10 {
            if self.buf[0] != 0x09 || self.buf[1] != 0xFF {
                self.buf.remove(0);
                continue;
            }
            let total_len = u16::from_le_bytes([self.buf[7], self.buf[8]]) as usize;
            if total_len < 10 || total_len > 512 {
                self.buf.remove(0);
                continue;
            }
            if self.buf.len() < total_len {
                break;
            }
            let expected = self.buf[total_len - 1];
            let actual = checksum(&self.buf[..total_len - 1]);
            if expected == actual {
                out.push(SoundcorePacket {
                    command: [self.buf[5], self.buf[6]],
                    body: self.buf[9..total_len - 1].to_vec(),
                });
            }
            self.buf.drain(..total_len);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_openscq30_normal_and_anc_mode_vectors() {
        let normal = build_outbound(cmd::SET_SOUND_MODES, &encode_sound_mode("off").unwrap());
        assert_eq!(
            normal,
            vec![0x08, 0xee, 0x00, 0x00, 0x00, 0x06, 0x81, 0x0e, 0x00, 0x02, 0x00, 0x01, 0x00, 0x8e]
        );

        let anc = build_outbound(cmd::SET_SOUND_MODES, &encode_sound_mode("anc").unwrap());
        assert_eq!(
            anc,
            vec![0x08, 0xee, 0x00, 0x00, 0x00, 0x06, 0x81, 0x0e, 0x00, 0x00, 0x01, 0x01, 0x00, 0x8d]
        );
    }

    #[test]
    fn matches_openscq30_eq_signature_and_custom_vectors() {
        let sig = build_outbound(
            cmd::SET_EQUALIZER,
            &encode_eq_body(0x0000, &[0.0; 8]),
        );
        assert_eq!(
            sig,
            vec![
                0x08, 0xee, 0x00, 0x00, 0x00, 0x02, 0x81, 0x14, 0x00, 0x00, 0x00, 0x78, 0x78,
                0x78, 0x78, 0x78, 0x78, 0x78, 0x78, 0x4d
            ]
        );

        let custom = build_outbound(
            cmd::SET_EQUALIZER,
            &encode_eq_body(0xFEFE, &[-6.0, 6.0, 2.3, 4.0, 2.2, 6.0, -0.4, 1.6]),
        );
        assert_eq!(
            custom,
            vec![
                0x08, 0xee, 0x00, 0x00, 0x00, 0x02, 0x81, 0x14, 0x00, 0xfe, 0xfe, 0x3c, 0xb4,
                0x8f, 0xa0, 0x8e, 0xb4, 0x74, 0x88, 0xe6
            ]
        );
    }
}
