//! What `D3DXCreateTextureFromFileInMemory` and `D3DXCreateCubeTextureFromFileInMemory` do
//! (`d3dx9_38.dll` 0x611266 / 0x611479, both through 0x61025e) with the defaults those calls
//! pass: size and level count `D3DX_DEFAULT` (the file's size rounded up to a power of two,
//! the whole mip chain), usage 0, the file's format, `D3DPOOL_MANAGED`, filter
//! `D3DX_FILTER_TRIANGLE | D3DX_FILTER_DITHER`, mip filter `D3DX_FILTER_BOX`, no colour key.
//!
//! The texture's size and format go through `D3DXCheckTextureRequirements` (0x60d6b8): DXT
//! sizes round up to whole blocks, a cube is square, the device's limits and the formats it takes
//! ([`Caps`]; the format D3DX picks: [`crate::device`]). Each level the file has is loaded into
//! the texture's level (`D3DXLoadSurfaceFromMemory`): as it is or converted when the sizes match
//! ([`filter::load_same_size`]), resampled with the triangle filter when they do not (a side that
//! is not a power of two, a DXT side not a multiple of 4: [`crate::triangle`]); the rest of the
//! chain comes from `D3DXFilterTexture` with the box filter, each level from the one before
//! ([`filter::box_next`]). A TGA file is one level of the format its reader gives
//! ([`crate::tga`]), from the rows it read.

use crate::dds::{self, RTYPE_CUBE, RTYPE_TEXTURE};
use crate::filter::{self, Level};
use crate::format;
use crate::num::{Precision, P24, P53};
use crate::tga;
use crate::triangle;
use std::borrow::Cow;

/// What the device lets D3DX make (`IDirect3DDevice9::GetDeviceCaps` and `CheckDeviceFormat`
/// answers D3DX asks for).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caps {
    /// `MaxTextureWidth`, `MaxTextureHeight`.
    pub max_width: u32,
    pub max_height: u32,
    /// `D3DPTEXTURECAPS_POW2`: texture sides must be powers of two (D3DX rounds them up).
    pub pow2: bool,
    /// The formats the device takes for a texture and for a cube texture: of D3DX's format table,
    /// those `IDirect3D9::CheckDeviceFormat` answers yes for (usage 0, on the display mode's
    /// format), as D3DX asks (0x60d069).
    pub texture_formats: Vec<u32>,
    pub cube_formats: Vec<u32>,
}

impl Default for Caps {
    /// The Direct3D 9 GPUs the game runs on today: 16384 texels a side, any size; the formats the
    /// reference machine's device takes ([`REFERENCE_TEXTURE_FORMATS`]).
    fn default() -> Self {
        Caps {
            max_width: 16384,
            max_height: 16384,
            pow2: false,
            texture_formats: REFERENCE_TEXTURE_FORMATS.to_vec(),
            cube_formats: REFERENCE_CUBE_FORMATS.to_vec(),
        }
    }
}

/// The formats of D3DX's table the reference machine's Direct3D 9 device takes for a texture
/// (an NVIDIA RTX 5070 Ti, measured 2026-11-11 with `d3dx-measure formats`:
/// `data/device_formats_32bit.tsv`). Not taken, among others: R8G8B8, X4R4G4B4, A8B8G8R8,
/// X8B8G8R8, R3G3B2, A8R3G3B2, A4L4, the palette and YUV formats; D3DX then picks the nearest
/// ([`crate::device`]).
pub const REFERENCE_TEXTURE_FORMATS: &[u32] = &[
    format::A8R8G8B8,
    format::X8R8G8B8,
    format::R5G6B5,
    format::X1R5G5B5,
    format::A1R5G5B5,
    format::A4R4G4B4,
    format::A8,
    format::A2B10G10R10,
    format::G16R16,
    format::A2R10G10B10,
    format::A16B16G16R16,
    format::L8,
    format::A8L8,
    format::L16,
    format::V8U8,
    format::X8L8V8U8,
    format::Q8W8V8U8,
    format::V16U16,
    format::DXT1,
    format::DXT2,
    format::DXT3,
    format::DXT4,
    format::DXT5,
    // D32F_LOCKABLE, D24S8, D16, D24X8.
    82,
    75,
    80,
    77,
    format::R16F,
    format::G16R16F,
    format::A16B16G16R16F,
    format::R32F,
    format::G32R32F,
    format::A32B32G32R32F,
];

/// The same for a cube texture: [`REFERENCE_TEXTURE_FORMATS`] without V8U8, X8L8V8U8 and the depth
/// formats.
pub const REFERENCE_CUBE_FORMATS: &[u32] = &[
    format::A8R8G8B8,
    format::X8R8G8B8,
    format::R5G6B5,
    format::X1R5G5B5,
    format::A1R5G5B5,
    format::A4R4G4B4,
    format::A8,
    format::A2B10G10R10,
    format::G16R16,
    format::A2R10G10B10,
    format::A16B16G16R16,
    format::L8,
    format::A8L8,
    format::L16,
    format::Q8W8V8U8,
    format::V16U16,
    format::DXT1,
    format::DXT2,
    format::DXT3,
    format::DXT4,
    format::DXT5,
    format::R16F,
    format::G16R16F,
    format::A16B16G16R16F,
    format::R32F,
    format::G32R32F,
    format::A32B32G32R32F,
];

/// Why a texture could not be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// D3DX's own answer for this file (the game gets it).
    D3dx(u32),
    /// Something D3DX does that this crate does not translate (yet): its kind and the details;
    /// the caller decides (on Windows the player's DLL can still answer).
    NotProvided(Untranslated, String),
}

/// What D3DX does here that this crate leaves to it, by kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Untranslated {
    /// An image file that is neither DDS nor TGA (BMP, PNG, JPG, ...), a colour-mapped TGA file
    /// (D3DX reads it into P8 with its palette), or a file D3DX's DIB reader may read.
    ImageFile,
    /// A volume texture.
    Volume,
    /// A DDS pixel format this crate does not read or make.
    PixelFormat,
    /// A cube map whose faces are not square (no real one has them: D3DX squares the cube, and a
    /// broken file of 16384x1 faces would make one of gigabytes), or a texture of more bytes than
    /// a 32-bit D3DX could allocate ([`MAX_TEXTURE_BYTES`]).
    Size,
}

/// The most bytes a texture made here holds, every level and face: what a 32-bit D3DX could ever
/// allocate (2 GiB, its process's address space). Past it the 32-bit DLL fails to make the texture;
/// here it is left to the caller.
pub const MAX_TEXTURE_BYTES: u64 = 1 << 31;

/// The bytes of one face of a `w` x `h` texture of `f` with `levels` levels.
fn texture_bytes(f: u32, w: u32, h: u32, levels: u32) -> u64 {
    (0..levels)
        .map(|l| format::level_size(f, (w >> l).max(1), (h >> l).max(1)) as u64)
        .sum()
}

/// `D3DXIMAGE_INFO`'s seven words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub mip_levels: u32,
    pub format: u32,
    pub resource_type: u32,
    pub image_file_format: u32,
}

impl ImageInfo {
    pub fn words(&self) -> [u32; 7] {
        [
            self.width,
            self.height,
            self.depth,
            self.mip_levels,
            self.format,
            self.resource_type,
            self.image_file_format,
        ]
    }
}

/// One level of one face: format, size and bytes, rows packed (rows of blocks for DXT).
pub type Surface = Level;

/// The texture D3DX makes: its level count, face count (1, or 6 for a cube) and surfaces face
/// by face, level by level (the DDS order for a cube: +X, -X, +Y, -Y, +Z, -Z).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture {
    pub levels: u32,
    pub faces: u32,
    pub surfaces: Vec<Surface>,
}

/// `D3DXIFF_DDS`.
const IFF_DDS: u32 = 4;

fn is_dds(data: &[u8]) -> bool {
    data.len() >= 4 && &data[..4] == b"DDS "
}

/// A file as D3DX's image reader (0x622d99) gives it: the image, the bytes its levels are in
/// (the file's own for DDS, the rows read for TGA) and the image file format.
struct Read<'a> {
    img: dds::Image,
    bytes: Cow<'a, [u8]>,
    file_format: u32,
}

/// The first two bytes of the files the readers D3DX tries before its TGA reader may take
/// (0x622d99's order: BMP 0x621733, PPM 0x62043d, DDS, JPG 0x61f8d3, PNG 0x62098d, PFM 0x621771,
/// HDR 0x622218, each refusing a file without its magic); DDS's are [`is_dds`].
const OTHER_MAGICS: [[u8; 2]; 8] = [
    *b"BM",
    *b"P3",
    *b"P6",
    [0xff, 0xd8],
    [0x89, b'P'],
    *b"PF",
    *b"Pf",
    *b"#?",
];

/// Reads a file the way D3DX's image reader does; `load`: the pixels too (the create calls),
/// else the header alone (the image info call). DDS and TGA files are translated, and what its
/// TGA and DIB readers refuse; any other image file format D3DX reads is [`Error::NotProvided`].
fn read(data: &[u8], load: bool) -> Result<Read<'_>, Error> {
    if is_dds(data) {
        let img = dds::parse(data).ok_or(Error::D3dx(crate::D3DXERR_INVALIDDATA))?;
        return Ok(Read {
            img,
            bytes: Cow::Borrowed(data),
            file_format: IFF_DDS,
        });
    }
    if data.len() < 4 {
        return Err(Error::D3dx(crate::D3DXERR_INVALIDDATA));
    }
    if OTHER_MAGICS.contains(&[data[0], data[1]]) {
        return Err(Error::NotProvided(
            Untranslated::ImageFile,
            "an image file that is neither DDS nor TGA (BMP, PNG, JPG, ...)".into(),
        ));
    }
    let h = tga::header(data).ok_or_else(|| tga_refused(data))?;
    let one = |format: u32, bytes: Cow<'static, [u8]>| {
        let pitch = h.width as usize * h.bpp;
        Read {
            img: dds::Image {
                width: h.width,
                height: h.height,
                depth: 1,
                mip_levels: 1,
                format,
                resource_type: RTYPE_TEXTURE,
                faces: 1,
                stored: 1,
                levels: vec![dds::Level {
                    width: h.width,
                    height: h.height,
                    depth: 1,
                    offset: 0,
                    pitch,
                    slice: pitch * h.height as usize,
                }],
                past_file: false,
            },
            bytes,
            file_format: tga::IFF_TGA,
        }
    };
    if !load {
        return Ok(one(h.format, Cow::Borrowed(&[])));
    }
    if h.format == format::P8 {
        return Err(Error::NotProvided(
            Untranslated::ImageFile,
            "a colour-mapped TGA file".into(),
        ));
    }
    if !tga::fits(data, &h) {
        return Err(tga_refused(data));
    }
    if tga::pixel_bytes(&h) > MAX_TEXTURE_BYTES {
        return Err(Error::NotProvided(
            Untranslated::Size,
            format!(
                "a {}x{} TGA file, past what a 32-bit D3DX can allocate",
                h.width, h.height
            ),
        ));
    }
    let (format, rows) = tga::load(data, &h).ok_or_else(|| {
        Error::NotProvided(
            Untranslated::Size,
            format!(
                "a {}x{} TGA file whose rows could not be allocated",
                h.width, h.height
            ),
        )
    })?;
    Ok(one(format, Cow::Owned(rows)))
}

/// D3DX's answer for a file its TGA reader refuses (and the readers before it): the DIB reader,
/// the last, refuses a file shorter than its first word (`biSize`) and a `biSize` other than 12
/// below 40 (0x61e71f), and the file is then `D3DXERR_INVALIDDATA` (a DDS magic with its first byte
/// broken among them, measured 2026-10-22); a file it may read is left to the caller.
fn tga_refused(data: &[u8]) -> Error {
    let first = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if first as usize > data.len() || (first != 12 && first < 40) {
        Error::D3dx(crate::D3DXERR_INVALIDDATA)
    } else {
        Error::NotProvided(
            Untranslated::ImageFile,
            "a file D3DX's TGA reader refuses, which its DIB reader may read".into(),
        )
    }
}

/// `D3DXGetImageInfoFromFileInMemory`.
pub fn get_image_info_from_file_in_memory(data: &[u8]) -> Result<ImageInfo, Error> {
    if data.is_empty() {
        return Err(Error::D3dx(crate::D3DERR_INVALIDCALL));
    }
    let Read {
        img, file_format, ..
    } = read(data, false)?;
    Ok(ImageInfo {
        width: img.width,
        height: img.height,
        depth: img.depth,
        mip_levels: img.mip_levels,
        format: img.format,
        resource_type: img.resource_type,
        image_file_format: file_format,
    })
}

/// `D3DXCreateTextureFromFileInMemory(device, data, size, &texture)`, called on a thread at
/// `precision` (the texture's bytes depend on it: [`Precision`]).
pub fn create_texture_from_file_in_memory(
    data: &[u8],
    caps: &Caps,
    precision: Precision,
) -> Result<Texture, Error> {
    create(data, caps, RTYPE_TEXTURE, precision)
}

/// `D3DXCreateCubeTextureFromFileInMemory(device, data, size, &texture)`, called on a thread
/// at `precision`.
pub fn create_cube_texture_from_file_in_memory(
    data: &[u8],
    caps: &Caps,
    precision: Precision,
) -> Result<Texture, Error> {
    create(data, caps, RTYPE_CUBE, precision)
}

/// A side as `D3DX_DEFAULT` makes it (0x61025e): 0 and 1 give 1, a side up to 2^31 the next
/// power of two at or above it, a larger one (negative as D3DX's signed test reads it) itself.
fn default_side(v: u32) -> u32 {
    if (v as i32) < 0 {
        v
    } else {
        v.max(1).next_power_of_two()
    }
}

/// The number of bits in `v` (the mip chain's length for a side).
fn bit_count(mut v: u32) -> u32 {
    let mut n = 0;
    while v != 0 {
        n += 1;
        v >>= 1;
    }
    n
}

fn create(data: &[u8], caps: &Caps, rtype: u32, precision: Precision) -> Result<Texture, Error> {
    if data.is_empty() {
        return Err(Error::D3dx(crate::D3DERR_INVALIDCALL));
    }
    let Read {
        img, bytes: src, ..
    } = read(data, true)?;
    if img.resource_type == dds::RTYPE_VOLUME {
        return Err(Error::NotProvided(
            Untranslated::Volume,
            "a volume DDS file".into(),
        ));
    }
    // 0x61025e counts the image's faces only for a cube texture; one that is not a whole cube
    // is E_FAIL. A texture takes the first face of a cube file.
    let faces = if rtype == RTYPE_CUBE {
        if img.faces != 6 {
            return Err(Error::D3dx(0x8000_4005));
        }
        6
    } else {
        1
    };
    // The format (0x61025e): R8G8B8 becomes X8R8G8B8 outside D3DPOOL_SCRATCH; then the one the
    // device takes (0x60d069), the file's or the nearest.
    let file_format = img.format;
    let not_provided = |why: String| Err(Error::NotProvided(Untranslated::PixelFormat, why));
    if !filter::reads(file_format) {
        return not_provided(format!("DDS pixel format {file_format:#x}"));
    }
    let wanted = if file_format == format::R8G8B8 {
        format::X8R8G8B8
    } else {
        file_format
    };
    let takes = if rtype == RTYPE_CUBE {
        &caps.cube_formats
    } else {
        &caps.texture_formats
    };
    let tex_format = crate::device::choose(wanted, |f| takes.contains(&f));
    if tex_format == 0 {
        return Err(Error::D3dx(crate::D3DERR_NOTAVAILABLE));
    }
    // A texture format this crate does not make (D3DX's pick on a device that takes other formats
    // than the reference one): left to the caller.
    if !filter::makes(tex_format) {
        return not_provided(format!(
            "texture format {tex_format:#x} (D3DX's pick for DDS pixel format {file_format:#x})"
        ));
    }
    // A level whose size the loader's 32-bit arithmetic wrapped into one the file holds: the
    // 32-bit DLL reads past the file and crashes (measured); refused as a file shorter than its
    // levels instead.
    if img.past_file {
        return Err(Error::D3dx(crate::D3DXERR_INVALIDDATA));
    }
    // A side of 0 (levels of no bytes): the image info takes it, the create calls answer E_FAIL
    // (measured, `data/headers_32bit.tsv`).
    if img.width == 0 || img.height == 0 {
        return Err(Error::D3dx(0x8000_4005));
    }
    // The size: D3DX_DEFAULT rounds the file's up to powers of two; then the requirements.
    let mut w = default_side(img.width);
    let mut h = default_side(img.height);
    if rtype == RTYPE_CUBE {
        let s = w.max(h);
        w = s;
        h = s;
    }
    w = w.min(caps.max_width);
    h = h.min(caps.max_height);
    if caps.pow2 {
        // Within the caps' limits, which are powers of two (16384 and below).
        w = default_side(w);
        h = default_side(h);
    }
    if format::is_dxt(tex_format) {
        w = w.saturating_add(3) & !3;
        h = h.saturating_add(3) & !3;
    }
    // A cube map whose faces are not square: no real one is, and D3DX squares it, so a broken file
    // (faces of 16384x1) would be resampled into a cube of gigabytes. Left to the caller.
    if rtype == RTYPE_CUBE && img.width != img.height {
        return Err(Error::NotProvided(
            Untranslated::Size,
            format!("a cube map of {}x{} faces", img.width, img.height),
        ));
    }
    let levels = bit_count(w).max(bit_count(h));
    let bytes = texture_bytes(tex_format, w, h, levels) * u64::from(faces);
    if bytes > MAX_TEXTURE_BYTES {
        return Err(Error::NotProvided(
            Untranslated::Size,
            format!("a {w}x{h} texture of {bytes} bytes, past what a 32-bit D3DX can allocate"),
        ));
    }
    // A file level of another size than the texture's (a side that is not a power of two, a DXT
    // side that is not a multiple of 4) is resampled with D3DX's triangle filter; its edges wrap
    // round, except in a cube map, for which D3DX adds the mirror flags (0x61025e).
    let wrap = rtype != RTYPE_CUBE;
    let mut surfaces = Vec::with_capacity((levels * faces) as usize);
    for face in 0..faces {
        let first = surfaces.len();
        for l in 0..levels {
            if l < img.stored {
                let lv = &img.levels[(face * img.stored + l) as usize];
                let size = format::level_size(file_format, lv.width, lv.height);
                let bytes = &src[lv.offset..lv.offset + size];
                let (tw, th) = ((w >> l).max(1), (h >> l).max(1));
                let (fw, fh) = (lv.width, lv.height);
                let (ff, tf) = (file_format, tex_format);
                let bytes = match (precision, (tw, th) == (fw, fh)) {
                    (Precision::Single, true) => {
                        filter::load_same_size::<P24>(ff, tf, fw, fh, bytes)
                    }
                    (Precision::Double, true) => {
                        filter::load_same_size::<P53>(ff, tf, fw, fh, bytes)
                    }
                    (Precision::Single, false) => {
                        triangle::triangle::<P24>(ff, fw, fh, bytes, tf, tw, th, wrap)
                    }
                    (Precision::Double, false) => {
                        triangle::triangle::<P53>(ff, fw, fh, bytes, tf, tw, th, wrap)
                    }
                };
                surfaces.push(Level {
                    format: tex_format,
                    width: tw,
                    height: th,
                    bytes,
                });
            } else {
                let prev = &surfaces[first + l as usize - 1];
                let next = match precision {
                    Precision::Single => filter::box_next::<P24>(prev),
                    Precision::Double => filter::box_next::<P53>(prev),
                };
                surfaces.push(next);
            }
        }
    }
    Ok(Texture {
        levels,
        faces,
        surfaces,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bound: a 16384x16384 A8R8G8B8 texture with its whole chain (about 1.33 GiB) is within
    /// it, a cube of six such faces past it, a DXT1 cube of 16384 within it.
    #[test]
    fn the_largest_textures_a_32_bit_d3dx_could_make() {
        let chain = bit_count(16384);
        let argb = texture_bytes(format::A8R8G8B8, 16384, 16384, chain);
        assert!(argb <= MAX_TEXTURE_BYTES && 6 * argb > MAX_TEXTURE_BYTES);
        assert!(6 * texture_bytes(format::DXT1, 16384, 16384, chain) <= MAX_TEXTURE_BYTES);
        assert_eq!(texture_bytes(format::DXT1, 8, 8, 4), 32 + 8 + 8 + 8);
    }
}
