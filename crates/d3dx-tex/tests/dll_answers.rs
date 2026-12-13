//! The crate against the 32-bit `d3dx9_38.dll`'s answers, captured once on Windows with
//! `scripts/d3dx-tex-verify` (`--capture-blocks`, `--capture-synthetic`; the DLL called through the
//! i686 `scripts/d3dx-measure`). No game files and no DLL are needed here.

/// `data/blocks_32bit.tsv`: blocks of varied pixels through the DLL's own DXT1, DXT3 and DXT5
/// encoders (called inside the DLL with the x87 control word of the thread that made the device,
/// 0x7f), without and with dither: ours are byte for byte the same.
#[test]
fn dxt_blocks_are_the_32_bit_dlls() {
    blocks(
        include_str!("../data/blocks_32bit.tsv"),
        d3dx_tex::Precision::Single,
        24,
    );
}

/// `data/blocks_32bit_double.tsv`: the same at 0x27f (a loading thread), blocks the DLL encodes
/// differently at the two precisions: for each encoder, without and with dither, at least 8, so
/// what the DLL keeps in registers and what it stores is pinned here, not only by the game's
/// textures.
#[test]
fn dxt_blocks_are_the_32_bit_dlls_at_double_precision() {
    blocks(
        include_str!("../data/blocks_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
        38,
    );
}

fn blocks(data: &str, precision: d3dx_tex::Precision, count: usize) {
    let mut n = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let mut f = line.split('\t');
        let words: Vec<u32> = f
            .next()
            .unwrap()
            .split(' ')
            .map(|w| u32::from_str_radix(w, 16).unwrap())
            .collect();
        let px: [[f32; 4]; 16] =
            std::array::from_fn(|i| std::array::from_fn(|c| f32::from_bits(words[i * 4 + c])));
        for format in [
            d3dx_tex::format::DXT1,
            d3dx_tex::format::DXT3,
            d3dx_tex::format::DXT5,
        ] {
            for dither in [false, true] {
                let theirs = f.next().unwrap();
                let ours: String = d3dx_tex::filter::encode_block(format, &px, dither, precision)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                assert_eq!(ours, theirs, "{format:#x} dither {dither}: {line}");
                n += 1;
            }
        }
    }
    assert_eq!(n, count * 6);
}

/// `data/synthetic_32bit.tsv`: the synthetic DDS files (`d3dx_tex::synthetic`) through the DLL's
/// `D3DXCreateTextureFromFileInMemory` / `D3DXCreateCubeTextureFromFileInMemory` on a real
/// device, each level read back: our answer, level and face counts, every surface's format, size
/// and bytes (their FNV-1a) are the DLL's, on the thread that made the device.
#[test]
fn synthetic_textures_are_the_32_bit_dlls() {
    synthetic(
        include_str!("../data/synthetic_32bit.tsv"),
        d3dx_tex::Precision::Single,
        d3dx_tex::synthetic::files(),
    );
}

/// `data/synthetic_32bit_double.tsv`: the same with the DLL on a thread at 53-bit precision
/// (`d3dx-measure serve thread`), as the game's loading threads call it.
#[test]
fn synthetic_textures_are_the_32_bit_dlls_at_double_precision() {
    synthetic(
        include_str!("../data/synthetic_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
        d3dx_tex::synthetic::files(),
    );
}

/// `data/formats_32bit.tsv`: the formats translated for mods' textures
/// (`d3dx_tex::synthetic::formats`) through the DLL on a real device: the texture format it picks,
/// the levels it copies, the ones its box filter makes (integer and working-colour paths), cube
/// maps.
#[test]
fn mod_formats_are_the_32_bit_dlls() {
    synthetic(
        include_str!("../data/formats_32bit.tsv"),
        d3dx_tex::Precision::Single,
        d3dx_tex::synthetic::formats(),
    );
}

/// `data/formats_32bit_double.tsv`: the same at 53-bit precision, on a new thread.
#[test]
fn mod_formats_are_the_32_bit_dlls_at_double_precision() {
    synthetic(
        include_str!("../data/formats_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
        d3dx_tex::synthetic::formats(),
    );
}

/// `data/rows_32bit.tsv`: colours that are not grey (`d3dx_tex::synthetic::rows_source`) through
/// the DLL's same-size conversion (`D3DXLoadSurfaceFromMemory`) into L8, A8L8, A4L4, L16 and A8,
/// without and with the dither, on the thread that made the device: ours are byte for byte the
/// same. Grey files cannot tell the luminance step's weights apart (they sum to 1); these pin
/// each weight, the order and rounding of its sum, and the dithered encoders.
#[test]
fn luminance_encoders_are_the_32_bit_dlls() {
    rows(
        include_str!("../data/rows_32bit.tsv"),
        d3dx_tex::Precision::Single,
    );
}

/// `data/rows_32bit_double.tsv`: the same at 53-bit precision, on a new thread.
#[test]
fn luminance_encoders_are_the_32_bit_dlls_at_double_precision() {
    rows(
        include_str!("../data/rows_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
    );
}

fn rows(data: &str, precision: d3dx_tex::Precision) {
    let (w, h) = d3dx_tex::synthetic::ROWS_SIZE;
    let source = d3dx_tex::synthetic::rows_source();
    let mut n = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let format = u32::from_str_radix(f[0], 16).unwrap();
        assert_eq!(f[2], "00000000", "{line}");
        let ours = d3dx_tex::filter::convert_rows(
            d3dx_tex::format::A8R8G8B8,
            format,
            w,
            h,
            &source,
            f[1] == "1",
            precision,
        );
        let ours = format!("{}\t{:016x}", ours.len(), d3dx_tex::synthetic::fnv(&ours));
        assert_eq!(ours, f[3..].join("\t"), "{line}");
        n += 1;
    }
    assert_eq!(n, 10);
}

/// `data/npot_32bit.tsv`: files whose levels D3DX resamples with its triangle filter
/// (`d3dx_tex::synthetic::npot`: sides that are not powers of two, yUI's HUD icons' sizes among
/// them; DXT sides that are not multiples of 4; a row, a column; a cube map): the texture's size,
/// formats and bytes are the DLL's.
#[test]
fn resampled_textures_are_the_32_bit_dlls() {
    synthetic(
        include_str!("../data/npot_32bit.tsv"),
        d3dx_tex::Precision::Single,
        d3dx_tex::synthetic::npot(),
    );
}

/// `data/npot_32bit_double.tsv`: the same at 53-bit precision, on a new thread.
#[test]
fn resampled_textures_are_the_32_bit_dlls_at_double_precision() {
    synthetic(
        include_str!("../data/npot_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
        d3dx_tex::synthetic::npot(),
    );
}

/// `data/tga_32bit.tsv`: TGA files (`d3dx_tex::synthetic::tga`: uncompressed and RLE true colour
/// at 32, 24, 16 and 15 bits, both origins and directions, attribute bits, ID fields and colour
/// maps skipped, sides that are not powers of two, grey; files D3DX refuses) through the DLL's
/// image info and create calls on the reference device: ours are its answers, image info,
/// levels, formats and bytes. The colour-mapped files' textures are left to the caller.
#[test]
fn tga_files_are_the_32_bit_dlls() {
    tga(
        include_str!("../data/tga_32bit.tsv"),
        d3dx_tex::Precision::Single,
    );
}

/// `data/tga_32bit_double.tsv`: the same at 53-bit precision, on a new thread.
#[test]
fn tga_files_are_the_32_bit_dlls_at_double_precision() {
    tga(
        include_str!("../data/tga_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
    );
}

fn tga(data: &str, precision: d3dx_tex::Precision) {
    let files = d3dx_tex::synthetic::tga();
    let lines: Vec<&str> = data.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(lines.len(), files.len());
    let mut left = 0;
    for (file, line) in files.iter().zip(lines) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!((f[0], f[1] == "cube"), (file.name.as_str(), file.cube));
        let info = d3dx_tex::get_image_info_from_file_in_memory(&file.data);
        let info = match info {
            Ok(i) => format!("00000000\t{}", i.words().map(|w| w.to_string()).join(" ")),
            Err(d3dx_tex::Error::D3dx(hr)) => format!("{hr:08x}\t"),
            Err(e) => panic!("{}: image info {e:?}", file.name),
        };
        assert_eq!(info, f[2..4].join("\t"), "{}: image info", file.name);
        let caps = d3dx_tex::Caps::default();
        let made = if file.cube {
            d3dx_tex::create_cube_texture_from_file_in_memory(&file.data, &caps, precision)
        } else {
            d3dx_tex::create_texture_from_file_in_memory(&file.data, &caps, precision)
        };
        let ours = match made {
            Ok(t) => format!("00000000\t{}\t{}\t{}", t.levels, t.faces, surfaces(&t)),
            Err(d3dx_tex::Error::D3dx(hr)) => format!("{hr:08x}\t0\t0\t"),
            // P8: D3DX's palette is not translated.
            Err(d3dx_tex::Error::NotProvided(d3dx_tex::Untranslated::ImageFile, _))
                if f[3].split(' ').nth(4) == Some("41") =>
            {
                left += 1;
                continue;
            }
            Err(e) => panic!("{}: create {e:?}", file.name),
        };
        assert_eq!(ours, f[4..].join("\t"), "{}: create", file.name);
    }
    assert_eq!(left, 2, "the colour-mapped files");
}

/// `data/abgr_32bit.tsv`: A8B8G8R8 files (`d3dx_tex::synthetic::abgr`) through the DLL on the
/// reference device, which does not take A8B8G8R8 (D3DX reads them into A8R8G8B8 with its
/// dither), and on one that does (kept: copied, its chain from the box filter's integer path and,
/// for levels one pixel wide, its path through the working colour): ours are the same textures.
#[test]
fn a8b8g8r8_textures_are_the_32_bit_dlls() {
    abgr(
        include_str!("../data/abgr_32bit.tsv"),
        d3dx_tex::Precision::Single,
    );
}

/// `data/abgr_32bit_double.tsv`: the same at 53-bit precision, on a new thread.
#[test]
fn a8b8g8r8_textures_are_the_32_bit_dlls_at_double_precision() {
    abgr(
        include_str!("../data/abgr_32bit_double.tsv"),
        d3dx_tex::Precision::Double,
    );
}

fn abgr(data: &str, precision: d3dx_tex::Precision) {
    let files = d3dx_tex::synthetic::abgr();
    let reference = d3dx_tex::Caps::default();
    let mut takes = reference.clone();
    takes.texture_formats.push(d3dx_tex::format::A8B8G8R8);
    takes.cube_formats.push(d3dx_tex::format::A8B8G8R8);
    let lines: Vec<&str> = data.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(lines.len(), 2 * files.len());
    for (n, line) in lines.iter().enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        let (device, caps) = if n < files.len() {
            ("reference", &reference)
        } else {
            ("abgr", &takes)
        };
        let file = &files[n % files.len()];
        assert_eq!((f[0], f[1]), (device, file.name.as_str()));
        let t = if file.cube {
            d3dx_tex::create_cube_texture_from_file_in_memory(&file.data, caps, precision)
        } else {
            d3dx_tex::create_texture_from_file_in_memory(&file.data, caps, precision)
        }
        .unwrap_or_else(|e| panic!("{device} {}: {e:?}", file.name));
        let ours = format!("00000000\t{}\t{}\t{}", t.levels, t.faces, surfaces(&t));
        assert_eq!(ours, f[3..].join("\t"), "{device} {}", file.name);
    }
}

/// Each surface's format, size and bytes' FNV-1a, as the data files write them.
fn surfaces(t: &d3dx_tex::Texture) -> String {
    t.surfaces
        .iter()
        .map(|s| {
            format!(
                "{:x},{},{},{:016x}",
                s.format,
                s.width,
                s.height,
                d3dx_tex::synthetic::fnv(&s.bytes)
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn synthetic(data: &str, precision: d3dx_tex::Precision, files: Vec<d3dx_tex::synthetic::File>) {
    let caps = d3dx_tex::Caps::default();
    let lines: Vec<&str> = data.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(lines.len(), files.len());
    for (file, line) in files.iter().zip(lines) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f[0], file.name);
        let hr = u32::from_str_radix(f[2], 16).unwrap();
        let made = if file.cube {
            d3dx_tex::create_cube_texture_from_file_in_memory(&file.data, &caps, precision)
        } else {
            d3dx_tex::create_texture_from_file_in_memory(&file.data, &caps, precision)
        };
        match made {
            Err(d3dx_tex::Error::D3dx(ours)) => assert_eq!(ours, hr, "{}", file.name),
            Err(d3dx_tex::Error::NotProvided(_, why)) => {
                panic!("{}: not provided: {why}", file.name)
            }
            Ok(t) => {
                assert_eq!(hr, 0, "{}", file.name);
                assert_eq!(
                    (t.levels.to_string(), t.faces.to_string()),
                    (f[3].to_string(), f[4].to_string()),
                    "{}",
                    file.name
                );
                let ours: Vec<String> = t
                    .surfaces
                    .iter()
                    .map(|s| {
                        format!(
                            "{:x},{},{},{:016x}",
                            s.format,
                            s.width,
                            s.height,
                            d3dx_tex::synthetic::fnv(&s.bytes)
                        )
                    })
                    .collect();
                assert_eq!(ours.join(";"), f[5], "{}", file.name);
            }
        }
    }
}

/// The image info of each synthetic file D3DX reads: the header's size, level count and format,
/// the resource type, DDS.
#[test]
fn image_info_follows_the_header() {
    let files = d3dx_tex::synthetic::files();
    let more = d3dx_tex::synthetic::formats()
        .into_iter()
        .chain(d3dx_tex::synthetic::npot());
    for file in files.into_iter().chain(more) {
        match d3dx_tex::get_image_info_from_file_in_memory(&file.data) {
            Ok(info) => {
                let w = |at: usize| u32::from_le_bytes(file.data[at..at + 4].try_into().unwrap());
                assert_eq!(
                    (info.width, info.height, info.depth),
                    (w(16), w(12), 1),
                    "{}",
                    file.name
                );
                assert_eq!(info.mip_levels, w(28).max(1), "{}", file.name);
                assert_eq!(info.image_file_format, 4);
                assert_eq!(
                    info.resource_type,
                    if w(112) & 0xfc00 == 0xfc00 { 5 } else { 3 },
                    "{}",
                    file.name
                );
            }
            Err(e) => assert_eq!(
                e,
                d3dx_tex::Error::D3dx(d3dx_tex::D3DXERR_INVALIDDATA),
                "{}",
                file.name
            ),
        }
    }
}

/// `data/headers_32bit.tsv`: headers that push D3DX's DDS loader's sizes
/// (`d3dx_tex::synthetic::header_files`) through the 32-bit DLL's image info and create calls.
/// Ours are the DLL's answers; where the DLL's process crashed (it reads past the file, or
/// overflows its stack on many levels) ours is `D3DXERR_INVALIDDATA`, a refusal instead; a pixel
/// format this crate does not make is left to the caller.
#[test]
fn malformed_headers_get_the_32_bit_dlls_answers() {
    let data = include_str!("../data/headers_32bit.tsv");
    let files = d3dx_tex::synthetic::header_files();
    let lines: Vec<&str> = data.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(lines.len(), files.len());
    let refused = d3dx_tex::Error::D3dx(d3dx_tex::D3DXERR_INVALIDDATA);
    for (file, line) in files.iter().zip(lines) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f[0], file.name);
        let info = d3dx_tex::get_image_info_from_file_in_memory(&file.data).map(|i| i.words());
        let rest = if f[1] == "crash" {
            assert_eq!(info, Err(refused.clone()), "{}: image info", file.name);
            continue;
        } else {
            let hr = u32::from_str_radix(f[1], 16).unwrap();
            if hr == 0 {
                let words: Vec<u32> = f[2].split(' ').map(|w| w.parse().unwrap()).collect();
                assert_eq!(
                    info.map(|w| w.to_vec()),
                    Ok(words),
                    "{}: image info",
                    file.name
                );
            } else {
                assert_eq!(
                    info,
                    Err(d3dx_tex::Error::D3dx(hr)),
                    "{}: image info",
                    file.name
                );
            }
            &f[3..]
        };
        let caps = d3dx_tex::Caps::default();
        let made = d3dx_tex::create_texture_from_file_in_memory(
            &file.data,
            &caps,
            d3dx_tex::Precision::Single,
        );
        if rest[0] == "crash" {
            assert_eq!(made.err(), Some(refused.clone()), "{}: create", file.name);
            continue;
        }
        let hr = u32::from_str_radix(rest[0], 16).unwrap();
        match made {
            Err(d3dx_tex::Error::D3dx(ours)) => assert_eq!(ours, hr, "{}: create", file.name),
            // A pixel format this crate does not make (the f128 file): the caller asks the DLL.
            Err(d3dx_tex::Error::NotProvided(d3dx_tex::Untranslated::PixelFormat, _)) => {}
            Err(d3dx_tex::Error::NotProvided(_, why)) => {
                panic!("{}: create not provided: {why}", file.name)
            }
            Ok(t) => {
                assert_eq!(hr, 0, "{}: create", file.name);
                assert_eq!(
                    (t.levels.to_string(), t.faces.to_string()),
                    (rest[1].to_string(), rest[2].to_string()),
                    "{}",
                    file.name
                );
                let ours: Vec<String> = t
                    .surfaces
                    .iter()
                    .map(|s| {
                        format!(
                            "{:x},{},{},{:016x}",
                            s.format,
                            s.width,
                            s.height,
                            d3dx_tex::synthetic::fnv(&s.bytes)
                        )
                    })
                    .collect();
                assert_eq!(ours.join(";"), rest[3], "{}", file.name);
            }
        }
    }
}
