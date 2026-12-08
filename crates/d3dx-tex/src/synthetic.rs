//! Synthetic DDS files (built here from the documented layout, no game files) for checking this
//! crate against the 32-bit `d3dx9_38.dll`: `scripts/d3dx-tex-verify --capture-synthetic` runs
//! them through the DLL once and writes `data/synthetic_32bit.tsv`, which the tests compare with.
//! They cover what the game's textures need: DXT1/3/5 with the whole chain in the file (levels
//! under a block re-encoded with dither), with one level (the chain made by the box filter),
//! non-square sizes, transparent DXT1 pixels, A8R8G8B8 and A4R4G4B4 chains (integer and float box
//! paths), R8G8B8 converted to X8R8G8B8 with ordered dither, a DXT1 cube map, and files D3DX
//! refuses. [`formats`] adds the formats translated for mods' textures, in answers of their own;
//! [`tga`] and [`abgr`] mods' TGA files and A8B8G8R8 ones.

/// A file: its name, whether it goes to the cube call, and its bytes.
pub struct File {
    pub name: String,
    pub cube: bool,
    pub data: Vec<u8>,
}

/// xorshift64: the same bytes on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn byte(&mut self) -> u8 {
        (self.next() >> 24) as u8
    }
}

/// A DDS pixel format: its flags, FourCC, bit count and four masks.
type DdsPixelFormat = (u32, u32, u32, [u32; 4]);

/// The 128-byte DDS header (with the magic) for a `w` x `h` file of `mips` levels; `pf` is the
/// pixel format's flags, FourCC, bit count and four masks; `caps2` the cube bits.
fn header(w: u32, h: u32, mips: u32, pf: (u32, u32, u32, [u32; 4]), caps2: u32) -> Vec<u8> {
    let mut d = vec![0u8; 128];
    let mut put = |at: usize, v: u32| d[at..at + 4].copy_from_slice(&v.to_le_bytes());
    put(0, u32::from_le_bytes(*b"DDS "));
    put(4, 124);
    put(8, 0x1007 | if mips > 1 { 0x2_0000 } else { 0 });
    put(12, h);
    put(16, w);
    put(28, mips);
    put(76, 32);
    put(80, pf.0);
    put(84, pf.1);
    put(88, pf.2);
    for (i, m) in pf.3.iter().enumerate() {
        put(92 + 4 * i, *m);
    }
    put(108, 0x1000 | if mips > 1 { 0x40_0008 } else { 0 });
    put(112, caps2);
    d
}

fn fourcc(f: &[u8; 4]) -> (u32, u32, u32, [u32; 4]) {
    (4, u32::from_le_bytes(*f), 0, [0; 4])
}

/// DXT blocks with varied content: smooth gradients, edges, noise and flat runs, endpoints of
/// either order (DXT1's three-colour mode included), alpha in every form.
fn dxt_blocks(rng: &mut Rng, n: usize, bytes: usize, transparent: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(n * bytes);
    for i in 0..n {
        let mut b = vec![0u8; bytes];
        for x in b.iter_mut() {
            *x = rng.byte();
        }
        let c = bytes - 8;
        match i % 5 {
            // A flat block.
            0 => {
                b[c + 2] = b[c];
                b[c + 3] = b[c + 1];
            }
            // Close endpoints (the 5:6:5 rounding cases).
            1 => {
                b[c + 2] = b[c].wrapping_add(1);
                b[c + 3] = b[c + 1];
            }
            // Endpoints in the order DXT1 reads as three colours and transparent black.
            2 if transparent && b[c + 1] > b[c + 3] => {
                b.swap(c, c + 2);
                b.swap(c + 1, c + 3);
            }
            _ => {}
        }
        if bytes == 16 && i % 7 == 3 {
            // DXT5: the six-value alpha mode, or opaque.
            b[0] = b[1] / 2;
        }
        out.extend_from_slice(&b);
    }
    out
}

/// A DXT file of `fmt` (`w` x `h`, `mips` levels stored).
fn dxt(rng: &mut Rng, fmt: &[u8; 4], w: u32, h: u32, mips: u32) -> Vec<u8> {
    let bytes = if fmt == b"DXT1" { 8 } else { 16 };
    let mut d = header(w, h, mips, fourcc(fmt), 0);
    for l in 0..mips {
        let (lw, lh) = ((w >> l).max(1), (h >> l).max(1));
        let n = (lw.div_ceil(4) * lh.div_ceil(4)) as usize;
        d.extend(dxt_blocks(rng, n, bytes, fmt == b"DXT1"));
    }
    d
}

/// An uncompressed file: `bpp` bytes per pixel, a smooth picture with noise.
fn plain(rng: &mut Rng, pf: (u32, u32, u32, [u32; 4]), w: u32, h: u32, mips: u32) -> Vec<u8> {
    let bpp = (pf.2 / 8) as usize;
    let mut d = header(w, h, mips, pf, 0);
    for l in 0..mips {
        let (lw, lh) = ((w >> l).max(1), (h >> l).max(1));
        for y in 0..lh {
            for x in 0..lw {
                for k in 0..bpp {
                    let v = (x * 255 / lw.max(1)) as u8 ^ (y * 97 / lh.max(1)) as u8;
                    d.push(v.wrapping_add((k as u8) * 61).wrapping_add(rng.byte() & 7));
                }
            }
        }
    }
    d
}

/// The synthetic set.
pub fn files() -> Vec<File> {
    let mut rng = Rng(0x5eed_d3d8_0909_2008);
    let mut v = Vec::new();
    let mut add = |name: &str, cube: bool, data: Vec<u8>| {
        v.push(File {
            name: name.into(),
            cube,
            data,
        })
    };
    // The whole chain stored: levels under a block re-encoded with dither.
    add("dxt1-64-full", false, dxt(&mut rng, b"DXT1", 64, 64, 7));
    add("dxt3-32-full", false, dxt(&mut rng, b"DXT3", 32, 32, 6));
    add("dxt5-32-full", false, dxt(&mut rng, b"DXT5", 32, 32, 6));
    add("dxt1-64x16-full", false, dxt(&mut rng, b"DXT1", 64, 16, 7));
    add("dxt5-16x64-full", false, dxt(&mut rng, b"DXT5", 16, 64, 7));
    // One level: the chain from the box filter.
    add("dxt1-128-one", false, dxt(&mut rng, b"DXT1", 128, 128, 1));
    add("dxt3-64-one", false, dxt(&mut rng, b"DXT3", 64, 64, 1));
    add("dxt5-128-one", false, dxt(&mut rng, b"DXT5", 128, 128, 1));
    add("dxt5-256x32-one", false, dxt(&mut rng, b"DXT5", 256, 32, 1));
    // Some levels stored, the rest made.
    add("dxt1-64-three", false, dxt(&mut rng, b"DXT1", 64, 64, 3));
    add("dxt5-64-four", false, dxt(&mut rng, b"DXT5", 64, 64, 4));
    // Uncompressed.
    let argb = (0x41, 0, 32, [0xff_0000, 0xff00, 0xff, 0xff00_0000]);
    let xrgb = (0x40, 0, 32, [0xff_0000, 0xff00, 0xff, 0]);
    let rgb = (0x40, 0, 24, [0xff_0000, 0xff00, 0xff, 0]);
    let argb4 = (0x41, 0, 16, [0xf00, 0xf0, 0xf, 0xf000]);
    add("a8r8g8b8-32-one", false, plain(&mut rng, argb, 32, 32, 1));
    add("a8r8g8b8-64x4-one", false, plain(&mut rng, argb, 64, 4, 1));
    add("a8r8g8b8-16-full", false, plain(&mut rng, argb, 16, 16, 5));
    add("x8r8g8b8-32x8-one", false, plain(&mut rng, xrgb, 32, 8, 1));
    add("a4r4g4b4-32-one", false, plain(&mut rng, argb4, 32, 32, 1));
    add("a4r4g4b4-8x32-one", false, plain(&mut rng, argb4, 8, 32, 1));
    add("r8g8b8-16-one", false, plain(&mut rng, rgb, 16, 16, 1));
    add("r8g8b8-8x2-full", false, plain(&mut rng, rgb, 8, 2, 4));
    // A DXT1 cube map with its chain down to 4x4, as the game's.
    {
        let mut d = header(16, 16, 3, fourcc(b"DXT1"), 0xfe00);
        for _ in 0..6 {
            for l in 0..3u32 {
                let s = (16u32 >> l).max(1);
                let n = (s.div_ceil(4) * s.div_ceil(4)) as usize;
                d.extend(dxt_blocks(&mut rng, n, 8, true));
            }
        }
        add("dxt1-cube-16-three", true, d);
    }
    // Refused: cut one byte short; the cube call on a file with one face.
    let mut short = dxt(&mut rng, b"DXT5", 16, 16, 5);
    short.pop();
    add("dxt5-16-short", false, short);
    add(
        "dxt1-16-not-a-cube",
        true,
        dxt(&mut rng, b"DXT1", 16, 16, 5),
    );
    v
}

/// A cube map of an uncompressed format: six faces of `plain` pictures, `s` a side, `mips`
/// levels each.
fn plain_cube(rng: &mut Rng, pf: (u32, u32, u32, [u32; 4]), s: u32, mips: u32) -> Vec<u8> {
    let mut d = header(s, s, mips, pf, 0xfe00);
    for _ in 0..6 {
        d.extend_from_slice(&plain(rng, pf, s, s, mips)[128..]);
    }
    d
}

/// Files of the formats translated for mods' textures (2026-11-11), through the DLL once like
/// [`files`] (`d3dx-tex-verify --capture-formats`, `data/formats_32bit.tsv` and
/// `formats_32bit_double.tsv`). For each format: the whole chain stored (copied as it is), one
/// level (the box filter's integer path where the format has one), levels 4 and 2 high (down to
/// levels one pixel high: the box filter's path through the working colour, the codec's decoder
/// and encoder without dither), some levels stored, and a cube map; then files of edge values
/// ([`edges`]). The 16-bit formats first, then the luminance and alpha ones. X4R4G4B4 and A4L4
/// are read into X1R5G5B5 and A4R4G4B4 (the formats D3DX picks on the reference device) with the
/// ordered dither. The pixels are noise over gradients, so the X bits are set in some. Last, three
/// files of values whose box averages fall halfway between two ([`pairs`]).
pub fn formats() -> Vec<File> {
    let mut rng = Rng(0x5eed_d3d8_16b1_2026);
    let mut v = Vec::new();
    let sixteen = [
        ("r5g6b5", (0x40, 0, 16, [0xf800, 0x7e0, 0x1f, 0])),
        ("x1r5g5b5", (0x40, 0, 16, [0x7c00, 0x3e0, 0x1f, 0])),
        ("a1r5g5b5", (0x41, 0, 16, [0x7c00, 0x3e0, 0x1f, 0x8000])),
        ("x4r4g4b4", (0x40, 0, 16, [0xf00, 0xf0, 0xf, 0])),
    ];
    let luminance = [
        ("l8", (0x2_0000, 0, 8, [0xff, 0, 0, 0])),
        ("a8l8", (0x2_0001, 0, 16, [0xff, 0, 0, 0xff00])),
        ("a8", (0x2, 0, 8, [0, 0, 0, 0xff])),
        ("a4l4", (0x2_0001, 0, 8, [0xf, 0, 0, 0xf0])),
        ("l16", (0x2_0000, 0, 16, [0xffff, 0, 0, 0])),
    ];
    // In this order, so each file's bytes stay those its answer was captured for.
    format_group(&mut rng, &mut v, &sixteen, false);
    format_group(&mut rng, &mut v, &sixteen, true);
    format_group(&mut rng, &mut v, &luminance, false);
    format_group(&mut rng, &mut v, &luminance, true);
    pairs(&mut v, luminance[0].1, luminance[1].1, luminance[4].1);
    v
}

/// Pairs of 8-bit values a box of a one-pixel-wide level averages halfway between two values:
/// four that sum to 19 (from #480's review), the same reversed, then others of odd sums across
/// the range.
const PAIRS8: [(u8, u8); 16] = [
    (3, 16),
    (4, 15),
    (5, 14),
    (6, 13),
    (16, 3),
    (15, 4),
    (14, 5),
    (13, 6),
    (0, 1),
    (127, 128),
    (254, 255),
    (0, 255),
    (1, 254),
    (100, 155),
    (77, 200),
    (128, 129),
];

/// The files of [`formats`] whose box averages fall halfway between two values, through the box
/// filter's working-colour path (levels one pixel wide or high), so the luminance encoders'
/// rounding and L16's decoder show: L8 and A8L8 one pixel wide and 32 high, rows in the pairs of
/// [`PAIRS8`] (A8L8's alpha in the next pair's values, reversed); L16 64 wide and one high, pixels
/// in the pairs (257, 514) and (257, 522), each of which D3DX's float 1/65535 decodes to a tie
/// between two floats (dividing by 65535 rounds the other way).
fn pairs(v: &mut Vec<File>, l8: DdsPixelFormat, a8l8: DdsPixelFormat, l16: DdsPixelFormat) {
    let mut d = header(1, 32, 1, l8, 0);
    for (a, b) in PAIRS8 {
        d.extend_from_slice(&[a, b]);
    }
    v.push(File {
        name: "l8-1x32-pairs-one".into(),
        cube: false,
        data: d,
    });
    let mut d = header(1, 32, 1, a8l8, 0);
    for (i, (a, b)) in PAIRS8.into_iter().enumerate() {
        let (x, y) = PAIRS8[(i + 1) % PAIRS8.len()];
        d.extend_from_slice(&[a, y, b, x]);
    }
    v.push(File {
        name: "a8l8-1x32-pairs-one".into(),
        cube: false,
        data: d,
    });
    let mut d = header(64, 1, 1, l16, 0);
    for i in 0..32 {
        let b: u16 = if i % 2 == 0 { 514 } else { 522 };
        d.extend_from_slice(&257u16.to_le_bytes());
        d.extend_from_slice(&b.to_le_bytes());
    }
    v.push(File {
        name: "l16-64x1-pairs-one".into(),
        cube: false,
        data: d,
    });
}

/// The source of the encoder checks (`d3dx-tex-verify --capture-rows`, `data/rows_32bit.tsv` and
/// `rows_32bit_double.tsv`: D3DX's same-size conversion into each luminance and alpha format,
/// with the dither and without): an A8R8G8B8 image [`ROWS_SIZE`], rows packed, of colours that are
/// not grey, so each weight of the luminance step shows. Row 0 has every combination of 0, 1, 254
/// and 255 in the four channels, row 1 of 0, 127, 128 and 255; the rest is noise.
pub fn rows_source() -> Vec<u8> {
    let (w, h) = ROWS_SIZE;
    let mut rng = Rng(0x5eed_d3d8_1a4e_0480);
    let mut d = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let ends: Option<[u8; 4]> = match y {
                0 => Some([0, 1, 254, 255]),
                1 => Some([0, 127, 128, 255]),
                _ => None,
            };
            for k in 0..4 {
                d.push(match ends {
                    Some(e) => e[((x >> (2 * k)) & 3) as usize],
                    None => rng.byte(),
                });
            }
        }
    }
    d
}

/// The width and height of [`rows_source`] (a row of 256 holds every combination of four values
/// in four channels).
pub const ROWS_SIZE: (u32, u32) = (256, 64);

/// The files of [`formats`] for a group of formats: the plain ones, or (`edge`) the edge-value
/// ones in levels one pixel high or wide that the file stores, and in a square one.
fn format_group(rng: &mut Rng, v: &mut Vec<File>, group: &[(&str, DdsPixelFormat)], edge: bool) {
    let mut add = |name: String, cube: bool, data: Vec<u8>| v.push(File { name, cube, data });
    for &(name, pf) in group {
        if edge {
            add(
                format!("{name}-64x1-edges-one"),
                false,
                edges(rng, pf, 64, 1, 1),
            );
            add(
                format!("{name}-1x32-edges-one"),
                false,
                edges(rng, pf, 1, 32, 1),
            );
            add(
                format!("{name}-16-edges-one"),
                false,
                edges(rng, pf, 16, 16, 1),
            );
            continue;
        }
        add(format!("{name}-16-full"), false, plain(rng, pf, 16, 16, 5));
        add(format!("{name}-32-one"), false, plain(rng, pf, 32, 32, 1));
        add(format!("{name}-64x4-one"), false, plain(rng, pf, 64, 4, 1));
        add(
            format!("{name}-256x2-one"),
            false,
            plain(rng, pf, 256, 2, 1),
        );
        add(
            format!("{name}-8x32-three"),
            false,
            plain(rng, pf, 8, 32, 3),
        );
        add(
            format!("{name}-cube-8-one"),
            true,
            plain_cube(rng, pf, 8, 1),
        );
    }
}

/// Edge values of the 16-bit formats: every bit, none, the top bit (an X bit) alone and with the
/// rest, each field full alone, one bit of each field, and others near the ends.
const EDGES16: [u16; 14] = [
    0xffff, 0x0000, 0x8000, 0x7fff, 0xf800, 0x07e0, 0x001f, 0x7c00, 0x03e0, 0x8421, 0x7bde, 0xfffe,
    0x0001, 0x8001,
];

/// Edge values of the 8-bit formats: every bit, none, the top bit alone and with the rest, a
/// nibble full alone, and others near the ends.
const EDGES8: [u8; 10] = [0xff, 0x00, 0x80, 0x7f, 0xf0, 0x0f, 0x01, 0xfe, 0x81, 0x7e];

/// A file of edge values ([`EDGES16`], [`EDGES8`] by the format's bit count) and some noise, one
/// value per 2x2 cell (a box of a cell averages it unchanged): levels one pixel high or wide
/// reach the box filter's path through the working colour with their X bits set and their fields
/// at the ends.
fn edges(rng: &mut Rng, pf: (u32, u32, u32, [u32; 4]), w: u32, h: u32, mips: u32) -> Vec<u8> {
    let wide = pf.2 == 16;
    let mut d = header(w, h, mips, pf, 0);
    for l in 0..mips {
        let (lw, lh) = ((w >> l).max(1), (h >> l).max(1));
        let cw = lw.div_ceil(2);
        let cells: Vec<u16> = (0..cw * lh.div_ceil(2))
            .map(|i| match (i % 4 == 3, wide) {
                (true, true) => rng.next() as u16,
                (true, false) => u16::from(rng.next() as u8),
                (false, true) => EDGES16[i as usize % EDGES16.len()],
                (false, false) => u16::from(EDGES8[i as usize % EDGES8.len()]),
            })
            .collect();
        for y in 0..lh {
            for x in 0..lw {
                let c = cells[((y / 2) * cw + x / 2) as usize].to_le_bytes();
                d.extend_from_slice(if wide { &c } else { &c[..1] });
            }
        }
    }
    d
}

/// Files whose levels D3DX resamples with its triangle filter (`d3dx-tex-verify --capture-npot`,
/// `data/npot_32bit.tsv` and `npot_32bit_double.tsv`): sides that are not powers of two (yUI's HUD
/// icons' sizes among them: 8x24, 24x24, 48x48, 32x48), DXT sides that are not multiples of 4, a
/// single row and a single column, several levels stored, a cube map (its edges mirrored, not
/// wrapped).
pub fn npot() -> Vec<File> {
    let mut rng = Rng(0x5eed_d3d8_4e50_7412);
    let mut v = Vec::new();
    let mut add = |name: &str, cube: bool, data: Vec<u8>| {
        v.push(File {
            name: name.into(),
            cube,
            data,
        })
    };
    let argb = (0x41, 0, 32, [0xff_0000, 0xff00, 0xff, 0xff00_0000]);
    let xrgb = (0x40, 0, 32, [0xff_0000, 0xff00, 0xff, 0]);
    let r565 = (0x40, 0, 16, [0xf800, 0x7e0, 0x1f, 0]);
    let l8 = (0x2_0000, 0, 8, [0xff, 0, 0, 0]);
    add("dxt5-8x24-one", false, dxt(&mut rng, b"DXT5", 8, 24, 1));
    add("argb-24x24-one", false, plain(&mut rng, argb, 24, 24, 1));
    add("argb-48x48-one", false, plain(&mut rng, argb, 48, 48, 1));
    add("dxt5-32x48-one", false, dxt(&mut rng, b"DXT5", 32, 48, 1));
    add("dxt1-24x40-one", false, dxt(&mut rng, b"DXT1", 24, 40, 1));
    add("dxt3-12x12-one", false, dxt(&mut rng, b"DXT3", 12, 12, 1));
    add("argb-24x24-full", false, plain(&mut rng, argb, 24, 24, 5));
    add("xrgb-100x60-one", false, plain(&mut rng, xrgb, 100, 60, 1));
    add("argb-3x5-one", false, plain(&mut rng, argb, 3, 5, 1));
    add("argb-7x1-one", false, plain(&mut rng, argb, 7, 1, 1));
    add("argb-1x9-one", false, plain(&mut rng, argb, 1, 9, 1));
    add(
        "r5g6b5-12x20-three",
        false,
        plain(&mut rng, r565, 12, 20, 3),
    );
    add("l8-20x12-one", false, plain(&mut rng, l8, 20, 12, 1));
    add("dxt1-6x6-one", false, dxt(&mut rng, b"DXT1", 6, 6, 1));
    add("dxt1-2x2-one", false, dxt(&mut rng, b"DXT1", 2, 2, 1));
    add("argb-cube-24-one", true, plain_cube(&mut rng, argb, 24, 1));
    // From #496's review: mip counts past the file's chain (D3DX loads the extra 1x1 levels into
    // the larger texture), stored DXT levels resampled, a DXT cube with its chain, a DXT side of 1.
    add("argb-24x24-six", false, plain(&mut rng, argb, 24, 24, 6));
    add("dxt1-1x1-three", false, dxt(&mut rng, b"DXT1", 1, 1, 3));
    add("dxt1-24x40-full", false, dxt(&mut rng, b"DXT1", 24, 40, 6));
    add("dxt5-12x12-full", false, dxt(&mut rng, b"DXT5", 12, 12, 4));
    add("dxt1-1x5-one", false, dxt(&mut rng, b"DXT1", 1, 5, 1));
    let mut cube = header(12, 12, 4, fourcc(b"DXT1"), 0xfe00);
    for _ in 0..6 {
        for l in 0..4u32 {
            let s = (12u32 >> l).max(1);
            let n = (s.div_ceil(4) * s.div_ceil(4)) as usize;
            cube.extend(dxt_blocks(&mut rng, n, 8, true));
        }
    }
    add("dxt1-cube-12-full", true, cube);
    v
}

/// Large files D3DX resamples, for timing (`d3dx-tex-verify --time-npot`): 1920x1080 DXT5 and
/// A8R8G8B8, one level each (a 2048x2048 texture: the top level resampled, the rest boxed).
pub fn large_npot() -> Vec<File> {
    let mut rng = Rng(0x5eed_d3d8_1920_1080);
    let argb = (0x41, 0, 32, [0xff_0000, 0xff00, 0xff, 0xff00_0000]);
    vec![
        File {
            name: "dxt5-1920x1080-one".into(),
            cube: false,
            data: dxt(&mut rng, b"DXT5", 1920, 1080, 1),
        },
        File {
            name: "argb-1920x1080-one".into(),
            cube: false,
            data: plain(&mut rng, argb, 1920, 1080, 1),
        },
    ]
}

/// Headers whose sizes push D3DX's DDS loader (`data/headers_32bit.tsv`: the 32-bit DLL's image
/// info and create answers, `d3dx-tex-verify --capture-headers`): sides of 0 (levels of no
/// bytes), levels between 2^31 and 2^32 bytes, levels past 2^32 bytes (the loader's 32-bit
/// arithmetic wraps them, into the file or not), and many levels.
pub fn header_files() -> Vec<File> {
    let mut rng = Rng(0x0dd5_17e5_0000_0001);
    let dxt1 = fourcc(b"DXT1");
    let argb = (0x41, 0, 32, [0xff_0000, 0xff00, 0xff, 0xff00_0000]);
    let f128 = (4, 116, 0, [0; 4]);
    let fourcc117 = (4, 117, 0, [0; 4]);
    let cases: Vec<(&str, Vec<u8>, usize)> = vec![
        ("dxt1-8x0", header(8, 0, 1, dxt1, 0), 64),
        ("dxt1-8x0-4-levels", header(8, 0, 4, dxt1, 0), 64),
        ("dxt1-0x8", header(0, 8, 1, dxt1, 0), 64),
        ("argb-8x0", header(8, 0, 1, argb, 0), 64),
        ("argb-0x0", header(0, 0, 1, argb, 0), 64),
        ("dxt1-0x80000001x0", header(0x8000_0001, 0, 1, dxt1, 0), 64),
        (
            "argb-32768x24576-3gib",
            header(32768, 24576, 1, argb, 0),
            4096,
        ),
        (
            "dxt1-65536x98304-3gib",
            header(65536, 98304, 1, dxt1, 0),
            4096,
        ),
        (
            "argb-65536x16385-wraps-into-the-file",
            header(65536, 16385, 1, argb, 0),
            0x4_1000,
        ),
        (
            "argb-65536x16385-wraps-past-the-file",
            header(65536, 16385, 1, argb, 0),
            4096,
        ),
        (
            "argb-65536x65536-wraps-to-0",
            header(65536, 65536, 1, argb, 0),
            4096,
        ),
        (
            "dxt1-131072-wraps-to-0",
            header(131072, 131072, 1, dxt1, 0),
            4096,
        ),
        (
            "argb-2^31-square",
            header(0x8000_0000, 0x8000_0000, 1, argb, 0),
            64,
        ),
        (
            "f128-max-square",
            header(u32::MAX, u32::MAX, 1, f128, 0),
            64,
        ),
        ("dxt1-8x0-65536-levels", header(8, 0, 1 << 16, dxt1, 0), 64),
        ("dxt1-8x0-262144-levels", header(8, 0, 1 << 18, dxt1, 0), 64),
        (
            "argb-1x1-65536-levels",
            header(1, 1, 1 << 16, argb, 0),
            4 << 16,
        ),
        ("argb-1x1-max-levels", header(1, 1, u32::MAX, argb, 0), 64),
        ("dxt1-4x4-max-levels", header(4, 4, u32::MAX, dxt1, 0), 64),
        (
            "fourcc117-4x4-50m-levels",
            header(4, 4, 50_000_000, fourcc117, 0),
            64,
        ),
    ];
    cases
        .into_iter()
        .map(|(name, mut data, extra)| {
            data.extend((0..extra).map(|_| rng.byte()));
            File {
                name: name.into(),
                cube: false,
                data,
            }
        })
        .collect()
}

/// A8B8G8R8 files (`data/abgr_32bit.tsv` and `abgr_32bit_double.tsv`, through the DLL on the
/// reference device, which does not take A8B8G8R8, and on one that does): the whole chain stored,
/// one level (the box filter's integer path), levels 2 high and one pixel wide (its path through
/// the working colour), some levels stored, a side that is not a power of two (resampled), a cube
/// map.
pub fn abgr() -> Vec<File> {
    let mut rng = Rng(0x5eed_d3d8_abc8_0020);
    let pf = (0x41, 0, 32, [0xff, 0xff00, 0xff_0000, 0xff00_0000]);
    let mut v = Vec::new();
    let mut add = |name: &str, cube: bool, data: Vec<u8>| {
        v.push(File {
            name: name.into(),
            cube,
            data,
        })
    };
    add("abgr-16-full", false, plain(&mut rng, pf, 16, 16, 5));
    add("abgr-32-one", false, plain(&mut rng, pf, 32, 32, 1));
    add("abgr-64x4-one", false, plain(&mut rng, pf, 64, 4, 1));
    add("abgr-256x2-one", false, plain(&mut rng, pf, 256, 2, 1));
    add("abgr-1x32-one", false, plain(&mut rng, pf, 1, 32, 1));
    add("abgr-8x32-three", false, plain(&mut rng, pf, 8, 32, 3));
    add("abgr-24x40-one", false, plain(&mut rng, pf, 24, 40, 1));
    add("abgr-cube-8-one", true, plain_cube(&mut rng, pf, 8, 1));
    v
}

/// A TGA file (TEST DATA from the documented layout): the image type, the pixel bits, the
/// descriptor, the size, the ID field's length (its bytes noise), a colour map (its type, length
/// and entry bits; its bytes noise), then `pixels` as they are.
#[allow(clippy::too_many_arguments)]
fn tga_file(
    rng: &mut Rng,
    image_type: u8,
    bits: u8,
    descriptor: u8,
    (w, h): (u16, u16),
    id: u8,
    (cmap_type, cmap_len, entry_bits): (u8, u16, u8),
    pixels: &[u8],
) -> Vec<u8> {
    let mut d = vec![id, cmap_type, image_type];
    d.extend_from_slice(&0u16.to_le_bytes());
    d.extend_from_slice(&cmap_len.to_le_bytes());
    d.push(entry_bits);
    d.extend_from_slice(&[0, 0, 0, 0]);
    d.extend_from_slice(&w.to_le_bytes());
    d.extend_from_slice(&h.to_le_bytes());
    d.push(bits);
    d.push(descriptor);
    let cmap = usize::from(cmap_len) * usize::from(entry_bits).div_ceil(8);
    for _ in 0..usize::from(id) + cmap {
        d.push(rng.byte());
    }
    d.extend_from_slice(pixels);
    d
}

/// TGA pixels, `w` x `h` of `bpp` bytes in the file's order: a gradient with noise, each pixel
/// repeated a few times along its row (so RLE has runs to make).
fn tga_pixels(rng: &mut Rng, w: usize, h: usize, bpp: usize) -> Vec<u8> {
    let mut d = Vec::with_capacity(w * h * bpp);
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let n = (1 + (rng.next() % 6) as usize).min(w - x);
            let px: Vec<u8> = (0..bpp)
                .map(|k| {
                    let v = (x * 255 / w) as u8 ^ (y * 97 / h) as u8;
                    v.wrapping_add((k as u8) * 61).wrapping_add(rng.byte() & 15)
                })
                .collect();
            for _ in 0..n {
                d.extend_from_slice(&px);
            }
            x += n;
        }
    }
    d
}

/// `pixels` (rows of `w` pixels of `bpp` bytes) in TGA's RLE: row by row, a run packet for two
/// or more equal pixels, a raw packet for the others, each at most 128 pixels.
fn tga_rle(pixels: &[u8], w: usize, bpp: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for row in pixels.chunks_exact(w * bpp) {
        let px: Vec<&[u8]> = row.chunks_exact(bpp).collect();
        let mut x = 0;
        while x < w {
            let mut run = 1;
            while x + run < w && run < 128 && px[x + run] == px[x] {
                run += 1;
            }
            if run >= 2 {
                out.push(0x80 | (run - 1) as u8);
                out.extend_from_slice(px[x]);
                x += run;
                continue;
            }
            let start = x;
            while x < w && x - start < 128 && (x + 1 >= w || px[x + 1] != px[x]) {
                x += 1;
            }
            if x == start {
                x += 1;
            }
            out.push((x - start - 1) as u8);
            for p in &px[start..x] {
                out.extend_from_slice(p);
            }
        }
    }
    out
}

/// TGA files (`data/tga_32bit.tsv` and `tga_32bit_double.tsv`: the 32-bit DLL's image info and
/// texture for each): uncompressed (type 2) and RLE (type 10) true colour at 32, 24, 16 and 15
/// bits, both origins and both directions, the attribute bits and the descriptor's top bits set or
/// not, an ID field and colour maps to skip, RLE packets of 128, sides that are not powers of two,
/// a row and a column; grey (types 3 and 11); colour-mapped (types 1 and 9: the image info); and
/// files D3DX refuses (a packet across a row's end, data one byte short, header fields it does not
/// take), the cube call on a TGA file; then packets across a row's end in files complete for a
/// reader that reads on into the next row, for one that ends them at the row's end and for both
/// (refused all the same), and 16-bit files whose attribute bits and top bits disagree.
pub fn tga() -> Vec<File> {
    let mut rng = Rng(0x5eed_d3d8_76a0_0002);
    let mut v = Vec::new();
    let none = (0, 0, 0);
    // (name, type, bits, descriptor, size, ID length, colour map, cube call).
    let cases = [
        ("tga2-32-16-bottom", 2, 32, 0x08, (16, 16), 0, none, false),
        ("tga2-32-16-top", 2, 32, 0x28, (16, 16), 0, none, false),
        ("tga2-32-32x8-attr0", 2, 32, 0x00, (32, 8), 0, none, false),
        ("tga2-32-16-right", 2, 32, 0x18, (16, 16), 0, none, false),
        ("tga2-32-8x8-top-right", 2, 32, 0x38, (8, 8), 0, none, false),
        (
            "tga2-32-16-high-bits",
            2,
            32,
            0xc8,
            (16, 16),
            0,
            none,
            false,
        ),
        ("tga2-24-16-bottom", 2, 24, 0x00, (16, 16), 0, none, false),
        ("tga2-24-16-top", 2, 24, 0x20, (16, 16), 0, none, false),
        (
            "tga2-24-8x4-id-cmap",
            2,
            24,
            0x20,
            (8, 4),
            7,
            (1, 4, 24),
            false,
        ),
        (
            "tga2-24-8x4-cmap-type0",
            2,
            24,
            0x00,
            (8, 4),
            0,
            (0, 3, 16),
            false,
        ),
        ("tga10-32-16-bottom", 10, 32, 0x08, (16, 16), 0, none, false),
        ("tga10-32-16-top", 10, 32, 0x28, (16, 16), 0, none, false),
        ("tga10-32-256x4-top", 10, 32, 0x28, (256, 4), 0, none, false),
        ("tga10-32-16-right", 10, 32, 0x18, (16, 16), 0, none, false),
        ("tga10-24-16-bottom", 10, 24, 0x00, (16, 16), 0, none, false),
        (
            "tga10-24-16-top-right",
            10,
            24,
            0x30,
            (16, 16),
            0,
            none,
            false,
        ),
        ("tga10-24-300x2", 10, 24, 0x00, (300, 2), 0, none, false),
        ("tga2-32-24x40", 2, 32, 0x08, (24, 40), 0, none, false),
        ("tga10-32-48x48", 10, 32, 0x28, (48, 48), 0, none, false),
        ("tga2-24-100x60", 2, 24, 0x00, (100, 60), 0, none, false),
        ("tga2-32-1x9", 2, 32, 0x08, (1, 9), 0, none, false),
        ("tga10-24-7x1", 10, 24, 0x00, (7, 1), 0, none, false),
        ("tga2-16-16", 2, 16, 0x01, (16, 16), 0, none, false),
        ("tga2-15-16", 2, 15, 0x00, (16, 16), 0, none, false),
        ("tga10-16-16-top", 10, 16, 0x21, (16, 16), 0, none, false),
        ("tga3-8-16-bottom", 3, 8, 0x00, (16, 16), 0, none, false),
        ("tga11-8-16-top", 11, 8, 0x20, (16, 16), 0, none, false),
        ("tga1-8-16", 1, 8, 0x00, (16, 16), 0, (1, 256, 24), false),
        ("tga9-8-16", 9, 8, 0x20, (16, 16), 0, (1, 256, 32), false),
        ("tga2-32-16-cube", 2, 32, 0x08, (16, 16), 0, none, true),
    ];
    for (name, image_type, bits, descriptor, (w, h), id, cmap, cube) in cases {
        let bpp = usize::from(bits).div_ceil(8);
        let pixels = tga_pixels(&mut rng, usize::from(w), usize::from(h), bpp);
        let pixels = if image_type & 8 != 0 {
            tga_rle(&pixels, usize::from(w), bpp)
        } else {
            pixels
        };
        let data = tga_file(
            &mut rng,
            image_type,
            bits,
            descriptor,
            (w, h),
            id,
            cmap,
            &pixels,
        );
        v.push(File {
            name: name.into(),
            cube,
            data,
        });
    }
    // 32 bits, attribute bits 0 and every alpha byte 0; 16 bits, every top bit 0.
    let mut px = tga_pixels(&mut rng, 16, 16, 4);
    px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 0);
    let data = tga_file(&mut rng, 2, 32, 0, (16, 16), 0, none, &px);
    v.push(File {
        name: "tga2-32-16-alpha0".into(),
        cube: false,
        data,
    });
    let mut px = tga_pixels(&mut rng, 16, 16, 2);
    px.iter_mut().skip(1).step_by(2).for_each(|a| *a &= 0x7f);
    let data = tga_file(&mut rng, 2, 16, 0, (16, 16), 0, none, &px);
    v.push(File {
        name: "tga2-16-16-no-alpha".into(),
        cube: false,
        data,
    });
    // A TGA 2.0 footer and extension bytes after the pixels.
    let px = tga_pixels(&mut rng, 16, 16, 4);
    let mut data = tga_file(&mut rng, 2, 32, 0x08, (16, 16), 0, none, &px);
    data.extend((0..495).map(|_| rng.byte()));
    data.extend_from_slice(&[0; 8]);
    data.extend_from_slice(b"TRUEVISION-XFILE.\0");
    v.push(File {
        name: "tga2-32-16-footer".into(),
        cube: false,
        data,
    });
    // Refused: a packet across a row's end; one byte short; header fields D3DX does not take.
    let across = tga_pixels(&mut rng, 16, 16, 4);
    let mut rle = vec![0x80 | 19];
    rle.extend_from_slice(&across[..4]);
    rle.extend(tga_rle(&across[20 * 4..], 16, 4));
    let data = tga_file(&mut rng, 10, 32, 0x08, (16, 16), 0, none, &rle);
    v.push(File {
        name: "tga10-32-16-across".into(),
        cube: false,
        data,
    });
    let px = tga_pixels(&mut rng, 16, 16, 4);
    let mut data = tga_file(&mut rng, 2, 32, 0x08, (16, 16), 0, none, &px);
    data.pop();
    v.push(File {
        name: "tga2-32-16-short".into(),
        cube: false,
        data,
    });
    let px = tga_pixels(&mut rng, 16, 16, 3);
    let mut data = tga_file(
        &mut rng,
        10,
        24,
        0x00,
        (16, 16),
        0,
        none,
        &tga_rle(&px, 16, 3),
    );
    data.pop();
    v.push(File {
        name: "tga10-24-16-short".into(),
        cube: false,
        data,
    });
    let px = tga_pixels(&mut rng, 4, 4, 4);
    for (name, image_type, bits, cmap, w) in [
        ("tga0-32-4", 0u8, 32u8, none, 4u16),
        ("tga2-8-4", 2, 8, none, 4),
        ("tga3-16-4", 3, 16, none, 4),
        ("tga2-32-4-cmap-type2", 2, 32, (2, 0, 0), 4),
        ("tga2-32-4-cmap-bits8", 2, 32, (1, 2, 8), 4),
        ("tga1-8-4-no-cmap", 1, 8, none, 4),
        ("tga2-32-0x4", 2, 32, none, 0),
    ] {
        let data = tga_file(&mut rng, image_type, bits, 0x08, (w, 4), 0, cmap, &px);
        v.push(File {
            name: name.into(),
            cube: false,
            data,
        });
    }
    v.push(File {
        name: "tga2-17-bytes".into(),
        cube: false,
        data: tga_file(&mut rng, 2, 32, 0x08, (4, 4), 0, none, &[])[..17].to_vec(),
    });
    // RLE packets across a row's end: complete for a reader that reads on into the next row (the
    // across file's packets, then its last 12 pixels), for one that ends a packet at its row's end
    // (the run of 20, then 15 rows), and for either (a raw packet of 20, then 15 rows whose packets
    // end at both readings' row ends).
    let mut rows = rle.clone();
    rows.push(11);
    rows.extend_from_slice(&across[244 * 4..]);
    let mut clipped = rle[..5].to_vec();
    clipped.extend(tga_rle(&across[16 * 4..], 16, 4));
    let px = tga_pixels(&mut rng, 16, 16, 4);
    let mut raw = vec![19];
    raw.extend_from_slice(&px[..20 * 4]);
    for row in px[16 * 4..].chunks_exact(16 * 4) {
        raw.extend(tga_rle(&row[..12 * 4], 12, 4));
        raw.extend(tga_rle(&row[12 * 4..], 4, 4));
    }
    for (name, pixels) in [
        ("tga10-32-16-across-rows", rows),
        ("tga10-32-16-across-clipped", clipped),
        ("tga10-32-16-across-raw", raw),
    ] {
        let data = tga_file(&mut rng, 10, 32, 0x08, (16, 16), 0, none, &pixels);
        v.push(File {
            name: name.into(),
            cube: false,
            data,
        });
    }
    // 16 bits: the attribute bits 0 with some top bits set, and 1 with every top bit 0.
    for (name, descriptor, every) in [
        ("tga2-16-16-attr0-alpha", 0x00, 5),
        ("tga2-16-16-attr1-no-alpha", 0x01, 0),
    ] {
        let mut px = tga_pixels(&mut rng, 16, 16, 2);
        for (i, a) in px.iter_mut().skip(1).step_by(2).enumerate() {
            *a &= 0x7f;
            if every != 0 && i % every == 0 {
                *a |= 0x80;
            }
        }
        let data = tga_file(&mut rng, 2, 16, descriptor, (16, 16), 0, none, &px);
        v.push(File {
            name: name.into(),
            cube: false,
            data,
        });
    }
    v
}

/// FNV-1a, 64 bits (the test data's level hashes).
pub fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| {
        (h ^ u64::from(x)).wrapping_mul(0x100_0000_01b3)
    })
}
