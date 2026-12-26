// BANKOE — the smallest useful RF conversation.
// 40 bits: sync word, direction, one arbitrary byte, CRC-8.
// FSK at +/-1 MHz; 8 us per bit. No network stack.

pub const INIT: u8 = 0xA1;
pub const REPLY: u8 = 0xB2;
const SYNC: [u8; 2] = [0xD3, 0x91];
const BYTES: usize = 5;
const BITS: usize = BYTES * 8;
const TX_SYMBOL: usize = 320;   // 40 MS/s
const RX_SYMBOL: usize = 128;   // 16 MS/s
const GUARD: usize = 320;
pub const TX_COUNT: usize = 2 * GUARD + BITS * TX_SYMBOL;
const MASK: u64 = (1 << BITS) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: u8,
    pub byte: u8,
}

fn crc(data: &[u8]) -> u8 {
    let mut value = 0u8;
    for &byte in data {
        value ^= byte;
        for _ in 0..8 {
            value = if value & 0x80 != 0 { (value << 1) ^ 0x07 } else { value << 1 };
        }
    }
    value
}

pub fn encode(frame: Frame) -> [u8; BYTES] {
    [SYNC[0], SYNC[1], frame.kind, frame.byte, crc(&[frame.kind, frame.byte])]
}

fn unpack_frame(word: u64, kind: u8) -> Option<Frame> {
    let bytes = word.to_be_bytes();
    let data = &bytes[3..];
    if data[..2] == SYNC && data[2] == kind && crc(&data[2..4]) == data[4] {
        Some(Frame { kind, byte: data[3] })
    } else {
        None
    }
}

// One period of the low-amplitude test waveform (signed 10-bit I/Q).
const SIN: [i16; 40] = [
    0,16,31,45,59,71,81,89,95,99,100,99,95,89,81,71,59,45,31,16,
    0,-16,-31,-45,-59,-71,-81,-89,-95,-99,-100,-99,-95,-89,-81,-71,-59,-45,-31,-16,
];

pub fn tx_word(bytes: &[u8; BYTES], n: usize) -> u32 {
    if n < GUARD || n >= TX_COUNT - GUARD {
        return 0;
    }
    let n = n - GUARD;
    let bit = n / TX_SYMBOL;
    let one = bytes[bit / 8] & (0x80 >> (bit % 8)) != 0;
    let phase = n % SIN.len();
    let i = SIN[(phase + 10) % 40] as i32;
    let q = SIN[phase] as i32 * if one { 1 } else { -1 };
    ((q as u32 & 0x3ff) << 10) | (i as u32 & 0x3ff)
}

fn signed10(x: u32) -> i32 {
    ((x << 22) as i32) >> 22
}

// RX packs Q below I, the reverse of the TX sample engine.
fn iq(x: u32) -> (i32, i32) {
    (signed10(x >> 10), signed10(x))
}

// Remove steady DC offset with a half-period difference, then discriminate
// frequency with the cross-product of quarter-period-separated samples.
fn metric(samples: &[u32], n: usize) -> i32 {
    let (a, b) = iq(samples[n - 4]);
    let (c, d) = iq(samples[n - 12]);
    let (e, f) = iq(samples[n]);
    let (g, h) = iq(samples[n - 8]);
    (a - c) * (f - h) - (b - d) * (e - g)
}

pub fn decode(samples: &[u32], kind: u8) -> Option<Frame> {
    // Eight clock phases cover an arbitrary capture alignment. Use the center
    // of each symbol to avoid transitions; reject low-confidence symbols.
    for phase in (0..RX_SYMBOL).step_by(16) {
        let mut word = 0u64;
        let mut valid = 0u64;
        let mut begin = phase;
        while begin + RX_SYMBOL <= samples.len() {
            let mut sum = 0i32;
            let mut energy = 0i32;
            for n in (begin + 16..begin + RX_SYMBOL - 16).step_by(4) {
                let v = metric(samples, n);
                sum += v;
                energy += v.abs();
            }
            word = (word << 1 | (sum > 0) as u64) & MASK;
            let good = sum.abs() >= 1000 && sum.abs() * 3 > energy;
            valid = (valid << 1 | good as u64) & MASK;
            if valid == MASK {
                // A reversed I/Q convention flips the entire bit stream.
                if let Some(frame) = unpack_frame(word, kind).or_else(|| unpack_frame(word ^ MASK, kind)) {
                    return Some(frame);
                }
            }
            begin += RX_SYMBOL;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capture(frame: Frame, offset: usize, flip: bool, noise: bool) -> Vec<u32> {
        let bytes = encode(frame);
        let mut data = vec![0; offset];
        // 40:16 rate conversion; reverse the actual hardware packing.
        for n in 0..TX_COUNT * 2 / 5 {
            let tx = tx_word(&bytes, n * 5 / 2);
            let mut i = signed10(tx);
            let mut q = signed10(tx >> 10);
            if flip { q = -q; }
            if noise {
                i += 28 + ((n * 79 % 23) as i32 - 11);
                q -= 37 + ((n * 101 % 17) as i32 - 8);
            }
            data.push(((i as u32 & 0x3ff) << 10) | (q as u32 & 0x3ff));
        }
        data.extend_from_slice(&[0; RX_SYMBOL]);
        data
    }

    #[test]
    fn all_bytes_both_directions() {
        for kind in [INIT, REPLY] {
            for byte in 0..=255 {
                let frame = Frame { kind, byte };
                assert_eq!(decode(&capture(frame, byte as usize % 128, byte & 1 != 0, true), kind), Some(frame));
            }
        }
    }

    #[test]
    fn noise_silence_and_truncation_are_not_contact() {
        assert_eq!(decode(&[0; 8192], INIT), None);
        let mut random = 0x9e3779b9u32;
        let samples: Vec<_> = (0..16383).map(|_| {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            random
        }).collect();
        assert_eq!(decode(&samples, INIT), None);
        let frame = Frame { kind: INIT, byte: 0xA5 };
        let samples = capture(frame, 0, false, false);
        assert_eq!(decode(&samples[..3000], INIT), None);
        assert_eq!(decode(&samples, REPLY), None);
    }

    #[test]
    fn corrupted_crc_rejected() {
        let frame = Frame { kind: INIT, byte: 0xA5 };
        let mut bytes = encode(frame);
        bytes[4] ^= 1;
        let word = bytes.into_iter().fold(0u64, |word, b| word << 8 | b as u64);
        assert_eq!(unpack_frame(word, INIT), None);
        assert_eq!(tx_word(&encode(frame), 0), 0);
        assert_eq!(tx_word(&encode(frame), TX_COUNT - 1), 0);
        assert!(TX_COUNT <= 16383);
    }
}
