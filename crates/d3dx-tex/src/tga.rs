//! Reading a TGA file, as D3DX's TGA reader does (`d3dx9_38.dll` 0x61fe3a), tried by its image
//! reader 0x622d99 after the BMP, PPM, DDS, JPG, PNG, PFM and HDR readers and before the DIB one.
//! TGA has no magic: the file is whatever the header's checks let through.
//!
//! The header (18 bytes, then the ID field and the colour map, whose bytes are skipped):
//! - the colour map type (+1) 0 or 1; with a colour map, its entries (+7) of 15, 16, 24 or 32
//!   bits; its bytes are `length (+5) * ((entry bits + 7) / 8)` whatever the type says;
//! - the image type (+2) 1, 2, 3, 9, 10 or 11 (bit 3: RLE); width (+12) and height (+14) not 0;
//! - the pixels (+16): colour-mapped of 8 bits (P8, with a colour map), true colour of 15, 16, 24
//!   or 32 bits (X1R5G5B5, A1R5G5B5, R8G8B8, A8R8G8B8: the TGA byte order is D3D's), grey of 8 bits
//!   (L8);
//! - the descriptor (+17): bit 5 top to bottom, bit 4 right to left. The attribute bits are not
//!   read: 32-bit pixels keep their fourth byte as alpha whatever they say.
//!
//! The image information comes from the header alone. Loading the pixels then reads each row's
//! packets (RLE packets never cross the end of a row: one that does is refused), in the file's
//! order and origin, into rows top to bottom; and an A1R5G5B5 image whose top bits are all 0 is
//! X1R5G5B5 from then on. A file shorter than its pixels is refused.
//!
//! Every file with a second byte (the colour map type) of 0 or 1 is refused by the readers tried
//! before this one (their magics: `BM`, `P3`/`P6`, `DDS `, FF D8, 89 `P`, `PF`/`Pf`, `#?RADIANCE`), so
//! this reader decides it, or else the DIB reader (0x61e71f), which first refuses a file shorter
//! than its first word (`biSize`).

use crate::format;

/// `D3DXIFF_TGA`.
pub const IFF_TGA: u32 = 2;

/// A TGA file's header as D3DX reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub width: u32,
    pub height: u32,
    /// The format the header gives (an A1R5G5B5 image can become X1R5G5B5 when loaded).
    pub format: u32,
    /// Bytes per pixel in the file and in the rows read.
    pub bpp: usize,
    pub rle: bool,
    pub top_down: bool,
    pub left_to_right: bool,
    /// Where the pixel data starts (after the header, the ID field and the colour map).
    pub pixels: usize,
}

/// The header as D3DX's TGA reader checks it (0x61fe3a up to its load flag, all the image info
/// call runs); `None` when the reader refuses it.
pub fn header(data: &[u8]) -> Option<Header> {
    if data.len() < 18 {
        return None;
    }
    let cmap_type = data[1];
    if cmap_type & 0xfe != 0 {
        return None;
    }
    let image_type = data[2];
    if image_type & !0xb != 0 {
        return None;
    }
    let word = |at: usize| u32::from(u16::from_le_bytes([data[at], data[at + 1]]));
    let (width, height) = (word(12), word(14));
    if width == 0 || height == 0 {
        return None;
    }
    let entry_bits = data[7];
    if cmap_type != 0 && !matches!(entry_bits, 15 | 16 | 24 | 32) {
        return None;
    }
    let bits = data[16];
    let format = match image_type & 3 {
        1 if cmap_type != 0 && bits == 8 => format::P8,
        2 => match bits {
            15 => format::X1R5G5B5,
            16 => format::A1R5G5B5,
            24 => format::R8G8B8,
            32 => format::A8R8G8B8,
            _ => return None,
        },
        3 if bits == 8 => format::L8,
        _ => return None,
    };
    let descriptor = data[17];
    let id = usize::from(data[0]);
    let cmap = word(5) as usize * ((usize::from(entry_bits) + 7) >> 3);
    let pixels = 18 + id + cmap;
    if pixels > data.len() {
        return None;
    }
    Some(Header {
        width,
        height,
        format,
        bpp: (usize::from(bits) + 7) >> 3,
        rle: image_type & 8 != 0,
        top_down: descriptor & 0x20 != 0,
        left_to_right: descriptor & 0x10 == 0,
        pixels,
    })
}

/// Whether the pixel data could hold the image at all: uncompressed, its bytes; RLE, at least one
/// packet header and pixel for every 128 pixels of each row (packets never cross a row). A file
/// that fails this is refused by the reader whatever its packets say, so it is refused here before
/// anything is allocated from its header.
pub fn could_hold(data: &[u8], h: &Header) -> bool {
    let left = (data.len() - h.pixels) as u64;
    let (w, rows, bpp) = (u64::from(h.width), u64::from(h.height), h.bpp as u64);
    if h.rle {
        rows * w.div_ceil(128) * (1 + bpp) <= left
    } else {
        rows * w * bpp <= left
    }
}

/// The bytes of the pixels the header describes, rows packed.
pub fn pixel_bytes(h: &Header) -> u64 {
    u64::from(h.width) * u64::from(h.height) * h.bpp as u64
}

/// Loads the pixels (0x61fe3a with its load flag; the file passed [`could_hold`]): rows top to
/// bottom, packed, and the format (A1R5G5B5 with every top bit 0 becomes X1R5G5B5, 0x620317);
/// `None` when the reader refuses the file (a packet past its row's end, the data ending early).
pub fn load(data: &[u8], h: &Header) -> Option<(u32, Vec<u8>)> {
    let (w, bpp) = (h.width as usize, h.bpp);
    let pitch = w * bpp;
    let mut out = vec![0u8; pitch * h.height as usize];
    let mut at = h.pixels;
    for y in 0..h.height as usize {
        let row = if h.top_down {
            y
        } else {
            h.height as usize - 1 - y
        };
        let row = &mut out[row * pitch..(row + 1) * pitch];
        let mut x = 0;
        while x < w {
            let (n, run) = if h.rle {
                let b = *data.get(at)?;
                at += 1;
                (usize::from(b & 0x7f) + 1, b & 0x80 != 0)
            } else {
                (w, false)
            };
            if x + n > w {
                return None;
            }
            if run {
                let px = data.get(at..at + bpp)?;
                for i in x..x + n {
                    put(row, i, w, h.left_to_right, bpp, px);
                }
                at += bpp;
            } else {
                for i in x..x + n {
                    let px = data.get(at..at + bpp)?;
                    put(row, i, w, h.left_to_right, bpp, px);
                    at += bpp;
                }
            }
            x += n;
        }
    }
    let format = if h.format == format::A1R5G5B5 && out.chunks_exact(2).all(|p| p[1] & 0x80 == 0) {
        format::X1R5G5B5
    } else {
        h.format
    };
    Some((format, out))
}

/// Pixel `i` read of a row (`w` pixels): the `i`-th from the left, or from the right.
fn put(row: &mut [u8], i: usize, w: usize, left_to_right: bool, bpp: usize, px: &[u8]) {
    let x = if left_to_right { i } else { w - 1 - i };
    row[x * bpp..(x + 1) * bpp].copy_from_slice(px);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tga(image_type: u8, bits: u8, descriptor: u8, w: u16, h: u16, pixels: &[u8]) -> Vec<u8> {
        let mut d = vec![0u8; 18];
        d[2] = image_type;
        d[12..14].copy_from_slice(&w.to_le_bytes());
        d[14..16].copy_from_slice(&h.to_le_bytes());
        d[16] = bits;
        d[17] = descriptor;
        d.extend_from_slice(pixels);
        d
    }

    /// The origins and the direction of the rows: the rows come out top to bottom, each left to
    /// right.
    #[test]
    fn rows_come_out_top_down_left_to_right() {
        let px = [1u8, 2, 3, 4, 5, 6];
        for (descriptor, want) in [
            (0x00, [4, 5, 6, 1, 2, 3]),
            (0x20, [1, 2, 3, 4, 5, 6]),
            (0x10, [6, 5, 4, 3, 2, 1]),
            (0x30, [3, 2, 1, 6, 5, 4]),
        ] {
            let d = tga(3, 8, descriptor, 3, 2, &px);
            let h = header(&d).unwrap();
            assert_eq!(load(&d, &h), Some((format::L8, want.to_vec())));
        }
    }

    /// RLE: a run repeats its pixel, a raw packet copies its pixels; a packet past the row's end is
    /// refused, and so is data that ends early.
    #[test]
    fn rle_packets_stay_in_their_row() {
        let d = tga(11, 8, 0x20, 3, 2, &[0x82, 9, 0x00, 7, 0x81, 8]);
        let h = header(&d).unwrap();
        assert_eq!(load(&d, &h), Some((format::L8, vec![9, 9, 9, 7, 8, 8])));
        let across = tga(11, 8, 0x20, 3, 2, &[0x85, 9, 0, 0]);
        assert!(could_hold(&across, &header(&across).unwrap()));
        assert_eq!(load(&across, &header(&across).unwrap()), None);
        let short = tga(11, 8, 0x20, 3, 2, &[0x82, 9, 0x00, 7, 0x81]);
        assert_eq!(load(&short, &header(&short).unwrap()), None);
    }

    /// A 16-bit image is A1R5G5B5 in its header; loaded, X1R5G5B5 when no pixel has its top bit.
    #[test]
    fn sixteen_bit_images_without_alpha_are_x1r5g5b5() {
        let d = tga(2, 16, 0x20, 2, 1, &[0xff, 0x7f, 0x00, 0x00]);
        let h = header(&d).unwrap();
        assert_eq!(h.format, format::A1R5G5B5);
        assert_eq!(load(&d, &h).unwrap().0, format::X1R5G5B5);
        let d = tga(2, 16, 0x20, 2, 1, &[0xff, 0x7f, 0x00, 0x80]);
        assert_eq!(load(&d, &header(&d).unwrap()).unwrap().0, format::A1R5G5B5);
    }

    /// The header's refusals: a colour map type past 1, image types 0 and past 11, sides of 0,
    /// bit counts the type does not have, a colour-mapped image without its map.
    #[test]
    fn headers_d3dx_refuses() {
        let ok = tga(2, 32, 8, 1, 1, &[0; 4]);
        assert!(header(&ok).is_some());
        for (at, v) in [(1, 2), (2, 0), (2, 4), (2, 12), (12, 0), (16, 8), (16, 31)] {
            let mut d = ok.clone();
            d[at] = v;
            assert_eq!(header(&d), None, "byte {at} = {v}");
        }
        assert_eq!(header(&tga(3, 16, 0, 1, 1, &[0; 2])), None);
        assert_eq!(header(&tga(1, 8, 0, 1, 1, &[0])), None);
        let mut mapped = tga(1, 8, 0, 1, 1, &[0; 4]);
        mapped[1] = 1;
        mapped[5] = 1;
        mapped[7] = 24;
        assert_eq!(header(&mapped).unwrap().format, format::P8);
        mapped[7] = 8;
        assert_eq!(header(&mapped), None);
    }
}
