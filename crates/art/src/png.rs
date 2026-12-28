// SPDX-License-Identifier: GPL-3.0-or-later
//! A small PNG reader for the images in assets: 8 bit RGBA, not interlaced. Having it
//! here keeps both programs free of image libraries. It returns None for anything it
//! does not understand, and never reads outside its input.

struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    buffer: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, n: u32) -> Option<u32> {
        while self.count < n {
            self.buffer |= (*self.data.get(self.pos)? as u32) << self.count;
            self.pos += 1;
            self.count += 8;
        }
        let value = self.buffer & ((1u32 << n) - 1);
        self.buffer >>= n;
        self.count -= n;
        Some(value)
    }
}

/// A canonical Huffman code: how many codes there are of each length, and their symbols
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Huffman {
        let mut counts = [0u16; 16];
        for &l in lengths {
            counts[l as usize] += 1;
        }
        counts[0] = 0;
        let mut symbols = Vec::with_capacity(lengths.len());
        for length in 1..16 {
            symbols.extend((0..lengths.len()).filter(|&s| lengths[s] == length).map(|s| s as u16));
        }
        Huffman { counts, symbols }
    }

    fn read(&self, bits: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..16 {
            code |= bits.take(1)? as i32;
            let count = self.counts[length] as i32;
            if code - first < count {
                return self.symbols.get((index + code - first) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

fn inflate(data: &[u8], limit: usize) -> Option<Vec<u8>> {
    const LENGTHS: [(u16, u32); 29] = [
        (3, 0),
        (4, 0),
        (5, 0),
        (6, 0),
        (7, 0),
        (8, 0),
        (9, 0),
        (10, 0),
        (11, 1),
        (13, 1),
        (15, 1),
        (17, 1),
        (19, 2),
        (23, 2),
        (27, 2),
        (31, 2),
        (35, 3),
        (43, 3),
        (51, 3),
        (59, 3),
        (67, 4),
        (83, 4),
        (99, 4),
        (115, 4),
        (131, 5),
        (163, 5),
        (195, 5),
        (227, 5),
        (258, 0),
    ];
    const DISTANCES: [(u16, u32); 30] = [
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 1),
        (7, 1),
        (9, 2),
        (13, 2),
        (17, 3),
        (25, 3),
        (33, 4),
        (49, 4),
        (65, 5),
        (97, 5),
        (129, 6),
        (193, 6),
        (257, 7),
        (385, 7),
        (513, 8),
        (769, 8),
        (1025, 9),
        (1537, 9),
        (2049, 10),
        (3073, 10),
        (4097, 11),
        (6145, 11),
        (8193, 12),
        (12289, 12),
        (16385, 13),
        (24577, 13),
    ];
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut bits = Bits { data, pos: 0, buffer: 0, count: 0 };
    let mut out = Vec::with_capacity(limit);
    loop {
        let last = bits.take(1)? == 1;
        let (literals, distances) = match bits.take(2)? {
            0 => {
                (bits.buffer, bits.count) = (0, 0);
                let size = u16::from_le_bytes([*data.get(bits.pos)?, *data.get(bits.pos + 1)?]) as usize;
                out.extend_from_slice(data.get(bits.pos + 4..bits.pos + 4 + size)?);
                bits.pos += 4 + size;
                if last {
                    return Some(out);
                }
                continue;
            }
            1 => {
                let mut l = [8u8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                (Huffman::new(&l), Huffman::new(&[5; 30]))
            }
            2 => {
                let (nl, nd, nc) = (bits.take(5)? as usize + 257, bits.take(5)? as usize + 1, bits.take(4)? as usize + 4);
                let mut l = [0u8; 19];
                for &i in &ORDER[..nc] {
                    l[i] = bits.take(3)? as u8;
                }
                let code = Huffman::new(&l);
                let mut lengths: Vec<u8> = Vec::new();
                while lengths.len() < nl + nd {
                    let (value, times) = match code.read(&mut bits)? {
                        16 => (*lengths.last()?, 3 + bits.take(2)?),
                        17 => (0, 3 + bits.take(3)?),
                        18 => (0, 11 + bits.take(7)?),
                        n => (n as u8, 1),
                    };
                    lengths.extend((0..times).map(|_| value));
                }
                (Huffman::new(&lengths[..nl]), Huffman::new(&lengths[nl..nl + nd]))
            }
            _ => return None,
        };
        loop {
            match literals.read(&mut bits)? {
                byte @ 0..=255 => out.push(byte as u8),
                256 => break,
                symbol => {
                    let (base, extra) = *LENGTHS.get(symbol as usize - 257)?;
                    let length = base as usize + bits.take(extra)? as usize;
                    let (base, extra) = *DISTANCES.get(distances.read(&mut bits)? as usize)?;
                    let start = out.len().checked_sub(base as usize + bits.take(extra)? as usize)?;
                    for i in start..start + length {
                        out.push(out[i]);
                    }
                }
            }
            if out.len() > limit {
                return None;
            }
        }
        if last {
            return Some(out);
        }
    }
}

/// Width, height and RGBA pixels
pub fn decode(png: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let word = |at: usize| Some(u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?) as usize);
    if png.get(..8)? != b"\x89PNG\r\n\x1a\n" || png.get(24..29)? != [8, 6, 0, 0, 0] {
        return None;
    }
    let (width, height) = (word(16)?, word(20)?);
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return None;
    }
    let mut packed = Vec::new();
    let mut at = 8;
    loop {
        let size = word(at)?;
        match png.get(at + 4..at + 8)? {
            b"IDAT" => packed.extend_from_slice(png.get(at + 8..at + 8 + size)?),
            b"IEND" => break,
            _ => {}
        }
        at += 12 + size;
    }
    let stride = width * 4;
    let raw = inflate(packed.get(2..)?, (stride + 1) * height)?;
    if raw.len() != (stride + 1) * height {
        return None;
    }
    let mut out = vec![0u8; stride * height];
    for y in 0..height {
        let filter = raw[y * (stride + 1)];
        for x in 0..stride {
            let left = if x >= 4 { out[y * stride + x - 4] } else { 0 };
            let up = if y > 0 { out[(y - 1) * stride + x] } else { 0 };
            let corner = if x >= 4 && y > 0 { out[(y - 1) * stride + x - 4] } else { 0 };
            let guess = match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => {
                    let p = left as i16 + up as i16 - corner as i16;
                    let (a, b, c) = ((p - left as i16).abs(), (p - up as i16).abs(), (p - corner as i16).abs());
                    if a <= b && a <= c {
                        left
                    } else if b <= c {
                        up
                    } else {
                        corner
                    }
                }
                _ => return None,
            };
            out[y * stride + x] = raw[y * (stride + 1) + 1 + x].wrapping_add(guess);
        }
    }
    Some((width, height, out))
}
