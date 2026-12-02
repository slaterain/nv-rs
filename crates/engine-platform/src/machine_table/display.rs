//! The display and graphics-card half of the machine table off Windows: what the game's Direct3D 9
//! asks about the screen and the card (`super::super::d3d9`), from what Linux and macOS report.
//!
//! - **The monitors** (winit, on the window layer's thread: `super::super::d3d9real::monitors`):
//!   `GetSystemMetrics` 0 and 1 (the primary monitor's size in the system's scaled pixels, as
//!   Windows gives a program without a DPI-awareness manifest, which FalloutNV.exe is), 0x50 (the
//!   number of monitors); `GetAdapterDisplayMode` (the primary monitor's real pixels and refresh
//!   rate, as Direct3D 9 answers whatever the program's DPI awareness); the modes of
//!   `D3DFMT_X8R8G8B8` ([`modes`]); `EnumDisplayDevicesA` (one device per monitor, the primary
//!   one flagged). Where winit names no primary monitor (Wayland) the first one is taken for the
//!   table ([`described`]); the game's borderless window is then left for the compositor to place
//!   (`d3d9real::winit_window`'s `Fullscreen::Borderless(None)`), which opens it on the monitor
//!   the compositor chooses (usually the desktop's main one). So on Wayland the mode the game is
//!   told about (the first monitor's) can belong to another monitor than the one the window lands
//!   on. Not known here: a
//!   rotated output on Wayland reads unrotated (winit 0.30 reports the mode before the output's
//!   transform and gives no transform), so a portrait monitor there reads as landscape.
//! - **The card** (wgpu's adapter, `d3d9_wgpu::device::card_facts`): `GetAdapterIdentifier`'s
//!   description (the card's name), driver (wgpu's driver name), vendor and device numbers
//!   ([`identifier`]).
//! - **What a modern card answers** ([`CARD`], `data/machine/d3d9-card.tsv`): the Direct3D 9
//!   capabilities (`GetDeviceCaps`), every `Check*` answer over `scripts/d3d9-capture`'s domain and
//!   `CreateQuery`'s, as captured on Windows 11 on 2026-11-17 from an NVIDIA GeForce RTX card
//!   (vendor 10de, device 2f58; `d3d9-capture` and `d3d9-capture device queries`). These are the
//!   answers the Vulkan renderer (`d3d9_wgpu`) is already given on such a PC on Windows, where the
//!   game runs on them: the formats, shader model 3, the queries. They describe no person and no
//!   machine beyond the card's kind. One change follows the card actually there: a multisample
//!   count wgpu's adapter cannot draw with is answered as not available ([`honour_samples`]).
//!
//! Windows' own table is made by `scripts/d3d9-capture` from Windows' Direct3D 9 and is unchanged.
// Only Linux and macOS use this in a run (on Windows: the driver name and [`CARD`]'s alpha to
// coverage answer, for a run wgpu draws, `super::super::d3d9`); the tests run everywhere.
#![cfg_attr(windows, allow(dead_code))]

use super::hex;

/// What a modern card answers (see the module's documentation).
pub const CARD: &str = include_str!("../../data/machine/d3d9-card.tsv");

/// `D3DFMT_X8R8G8B8`: the format the desktop's modes are listed in.
pub const X8R8G8B8: u32 = 22;

/// The formats `scripts/d3d9-capture` asks `GetAdapterModeCount` about (d3d9types.h values and the
/// FourCCs games probe for): every one but [`X8R8G8B8`] answers 0 modes here.
pub const MODE_FORMATS: &[u32] = &[
    20,
    21,
    22,
    23,
    24,
    25,
    26,
    27,
    28,
    29,
    30,
    31,
    32,
    33,
    34,
    35,
    36,
    40,
    41,
    50,
    51,
    52,
    60,
    61,
    62,
    63,
    64,
    67,
    70,
    71,
    73,
    75,
    77,
    79,
    80,
    81,
    82,
    83,
    84,
    85,
    100,
    101,
    102,
    110,
    111,
    112,
    113,
    114,
    115,
    116,
    117,
    118,
    119,
    199,
    0x3154_5844,
    0x3254_5844,
    0x3354_5844,
    0x3454_5844,
    0x3554_5844,
    0x5956_5955,
    0x3259_5559,
    0x4742_5247,
    0x4247_5247,
    0x3154_454d,
    0x5a54_4e49,
    0x5a57_4152,
    0x3631_4644,
    0x3432_4644,
    0x4c4c_554e,
    0x3149_5441,
    0x3249_5441,
    0x5453_4e49,
    0x5a53_4552,
    0x434f_5441,
    0x4141_5353,
    0x4244_564e,
    0x4256_3252,
    0x3631_4c41,
];

/// The sizes Windows' driver lists besides the monitor's own, drawn by scaling (measured with
/// `d3d9-capture`, 2026-11-17, an NVIDIA card on a 2560x1440 monitor: these 22 sizes, each at the
/// monitor's rates). The port draws any size the game asks for into its window, scaled, so each
/// one that fits on the monitor is listed here too.
pub const SCALED_SIZES: [(u32, u32); 22] = [
    (640, 480),
    (720, 480),
    (800, 600),
    (1024, 768),
    (1152, 864),
    (1176, 664),
    (1280, 720),
    (1280, 800),
    (1280, 960),
    (1280, 1024),
    (1360, 765),
    (1366, 768),
    (1400, 1050),
    (1440, 900),
    (1440, 1080),
    (1600, 900),
    (1600, 1024),
    (1600, 1200),
    (1680, 1050),
    (1920, 1080),
    (1920, 1200),
    (1920, 1440),
];

/// A mode a monitor can show, as winit reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub bit_depth: u16,
    pub refresh_millihertz: u32,
}

/// A monitor as winit reports it.
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    /// The size in real pixels.
    pub size: (u32, u32),
    /// The system's scale (2.0: two real pixels to a scaled one).
    pub scale: f64,
    pub refresh_millihertz: Option<u32>,
    pub modes: Vec<Mode>,
    /// The system's primary monitor (none is on Wayland: then the first).
    pub primary: bool,
}

/// The graphics card as wgpu reports it, and the multisample counts it draws with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub driver: String,
    pub driver_info: String,
    /// The sample counts the device will really make a surface with (`d3d9_wgpu`'s rule: every
    /// format of the multisampled family, the back buffer's and the occlusion count's agree).
    pub sample_counts: Vec<u32>,
    /// Whether the card takes block-compressed textures (`TEXTURE_COMPRESSION_BC`): the game's
    /// textures are DXT, so without it the start is refused.
    pub bc: bool,
    /// Whether the card blends 32-bit float targets (`FLOAT32_BLENDABLE`).
    pub float32_blendable: bool,
}

impl Card {
    /// Why the game cannot draw on this card, if it cannot.
    pub fn refusal(&self) -> Option<String> {
        (!self.bc).then(|| {
            format!(
                "the graphics card {} has no block-compressed (DXT) textures in its Vulkan driver, \
                 and every texture of the game is one",
                self.name
            )
        })
    }
}

/// Whole hertz as Direct3D 9 gives them: rounded down (Windows lists 59.94 Hz as 59, beside 60),
/// with 0.01 Hz allowed for a system that reports an exact rate a little under (59.999 Hz: 60).
pub fn hertz(millihertz: u32) -> u32 {
    (millihertz + 10) / 1000
}

/// The monitor the game's screen metrics and display mode describe, and the one the window layer
/// puts the game's borderless window on ([`described`]): the system's primary monitor, else the
/// first one (Wayland names none).
fn primary(monitors: &[Monitor]) -> Option<&Monitor> {
    described(monitors.iter().map(|m| m.primary)).map(|i| &monitors[i])
}

/// Which of the monitors (given by whether each is the system's primary one) the table describes:
/// the primary one, else the first (Wayland names none). The borderless window is put on it where
/// a primary was named; where none was, the compositor places the window itself
/// (`d3d9real::winit_window`'s `borderless_target`).
pub fn described(primary: impl IntoIterator<Item = bool>) -> Option<usize> {
    let mut first = None;
    for (i, p) in primary.into_iter().enumerate() {
        if p {
            return Some(i);
        }
        first.get_or_insert(i);
    }
    first
}

/// The monitor's current rate in hertz: the one it reports, else the highest rate of a mode of
/// its own size, else 60 (no monitor answers 0 Hz to the game).
pub fn current_hertz(monitor: &Monitor) -> u32 {
    if let Some(mhz) = monitor.refresh_millihertz.filter(|&m| hertz(m) > 0) {
        return hertz(mhz);
    }
    monitor
        .modes
        .iter()
        .filter(|m| (m.width, m.height) == monitor.size)
        .map(|m| hertz(m.refresh_millihertz))
        .max()
        .filter(|&h| h > 0)
        .unwrap_or(60)
}

/// The modes of [`X8R8G8B8`] on `monitor`: each of its own modes of 24 or 32 bits (or of a depth
/// not reported) and each of [`SCALED_SIZES`] that fits on it at each rate of its own size, as
/// (width, height, hertz), without repeats, by size and then rate (Windows: the driver's order).
/// Its own size at its current rate is always among them.
pub fn modes(monitor: &Monitor) -> Vec<(u32, u32, u32)> {
    let (width, height) = monitor.size;
    let current = current_hertz(monitor);
    let mut list: Vec<(u32, u32, u32)> = monitor
        .modes
        .iter()
        .filter(|m| matches!(m.bit_depth, 0 | 24 | 32) && hertz(m.refresh_millihertz) > 0)
        .map(|m| (m.width, m.height, hertz(m.refresh_millihertz)))
        .collect();
    list.push((width, height, current));
    let mut rates: Vec<u32> = list
        .iter()
        .filter(|&&(w, h, _)| (w, h) == (width, height))
        .map(|&(_, _, r)| r)
        .collect();
    rates.sort_unstable();
    rates.dedup();
    for (w, h) in SCALED_SIZES {
        if w <= width && h <= height {
            list.extend(rates.iter().map(|&r| (w, h, r)));
        }
    }
    list.sort_unstable();
    list.dedup();
    list
}

/// A `D3DDISPLAYMODE`: width, height, refresh rate, format.
fn display_mode((width, height, hertz): (u32, u32, u32)) -> String {
    let mut b = Vec::with_capacity(16);
    for w in [width, height, hertz, X8R8G8B8] {
        b.extend_from_slice(&w.to_le_bytes());
    }
    hex(&b)
}

/// `text` as the game's ANSI bytes in a field of `size` bytes (cut to leave the terminating zero;
/// a character outside ASCII as `?`).
fn field(text: &str, size: usize) -> Vec<u8> {
    let mut b: Vec<u8> = text
        .chars()
        .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
        .take(size - 1)
        .collect();
    b.resize(size, 0);
    b
}

/// `DISPLAY_DEVICEA` (0x1a8 bytes): `cb`, the device's name, its description (the card's), the
/// state flags (`DISPLAY_DEVICE_ATTACHED_TO_DESKTOP` 1, `_PRIMARY_DEVICE` 4), no device id or key.
fn display_device(index: usize, card: &str, primary: bool) -> Vec<u8> {
    let mut b = 0x1a8u32.to_le_bytes().to_vec();
    b.extend(field(&format!("\\\\.\\DISPLAY{}", index + 1), 32));
    b.extend(field(card, 128));
    b.extend_from_slice(&(if primary { 5u32 } else { 1 }).to_le_bytes());
    b.resize(0x1a8, 0);
    b
}

/// The display lines of the table: the screen metrics, the display mode, the mode counts and modes,
/// the display devices (named after `card`, the card's name, when it is known). An error when
/// there is no monitor.
pub fn display_lines(monitors: &[Monitor], card: &str) -> Result<String, String> {
    let primary = primary(monitors).ok_or("the system reports no monitor")?;
    let scaled = |real: u32| (f64::from(real) / primary.scale.max(1e-3)).round() as u32;
    let mut t = format!(
        "GetSystemMetrics\t0\t{:x}\nGetSystemMetrics\t1\t{:x}\nGetSystemMetrics\t50\t{:x}\n",
        scaled(primary.size.0),
        scaled(primary.size.1),
        monitors.len()
    );
    let current = (primary.size.0, primary.size.1, current_hertz(primary));
    t += &format!("GetAdapterDisplayMode\t0\t0\t{}\n", display_mode(current));
    let list = modes(primary);
    for &format in MODE_FORMATS {
        let n = if format == X8R8G8B8 { list.len() } else { 0 };
        t += &format!("GetAdapterModeCount\t0 {format:x}\t{n:x}\n");
    }
    for (i, &mode) in list.iter().enumerate() {
        t += &format!(
            "EnumAdapterModes\t0 {X8R8G8B8:x} {i:x}\t0\t{}\n",
            display_mode(mode)
        );
    }
    for (i, m) in monitors.iter().enumerate() {
        let is_primary = std::ptr::eq(m, primary);
        t += &format!(
            "EnumDisplayDevicesA\t{i:x} 0\t1\t{}\n",
            hex(&display_device(i, card, is_primary))
        );
    }
    let mut end = 0x1a8u32.to_le_bytes().to_vec();
    end.resize(0x1a8, 0);
    t += &format!(
        "EnumDisplayDevicesA\t{:x} 0\t0\t{}\n",
        monitors.len(),
        hex(&end)
    );
    Ok(t)
}

/// A number fixed for this card and driver, for the identifier's `DeviceIdentifier` (Windows'
/// changes when the card or its driver does; the game keeps it in its settings,
/// `uVideoDeviceIdentifierPart1..4`, to notice a new card): FNV-1a over the card's facts, twice.
fn device_identifier(card: &Card) -> [u8; 16] {
    let text = format!(
        "{}\0{:x}\0{:x}\0{}\0{}",
        card.name, card.vendor, card.device, card.driver, card.driver_info
    );
    let fnv = |seed: u64| {
        text.bytes().fold(seed, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&fnv(0xcbf2_9ce4_8422_2325).to_le_bytes());
    out[8..].copy_from_slice(&fnv(0x6c62_272e_07bb_0142).to_le_bytes());
    out
}

/// The `Driver` name every card is given, whatever its maker: NVIDIA's 32-bit Direct3D 9 driver
/// DLL, as Windows names it on an NVIDIA card.
///
/// The game reads this field: its shader setup (`00b4f710`, called by `Renderer::Init` with it)
/// picks the shader level, and so the shader package, from the name's first letters: "ati" level
/// 6 (the ATI package), "nv" or "ig" level 5, all three with "3.0 lighting"; any other name gets
/// the generic level 2 with 3.0 lighting off. At that level the shader manager never makes shader
/// 0x1d (`GetShader`, `00b55560`), yet hair and bloom-lit objects still get a
/// `Lighting30ShaderProperty` (shader 0x1d, `00bb4540`), and preparing one (`PrepareGeometry`,
/// `00b579e0`) calls through the missing shader: the first Linux run (AMD, wgpu's driver name
/// "radv") stopped there when the new game's first head was built.
///
/// NVIDIA's name for every card, not the maker's own: behind wgpu every card draws the same
/// translated shaders, so a maker's own package buys nothing, and NVIDIA's package is the only one
/// a run has drawn through `d3d9_wgpu` (on Windows, with an NVIDIA card). The capabilities this
/// table answers ([`CARD`]) are an NVIDIA card's too. The vendor and device numbers stay the
/// card's own: the game's level choice reads only this name (its vendor word `011f94b8`, which
/// picks the multi-GPU probe and the alpha to coverage switch, is set from it too; no code of the
/// exe compares the vendor or device number), and the start's log names the real card beside this
/// name ([`driver_note`]).
///
/// On Windows the same name is given whenever wgpu draws (`super::super::d3d9`'s
/// `identifier_for_game`): there the table is Windows' own Direct3D 9 capture, whose name on an AMD
/// card ("aticfx64.dll") sent the game down the ATI path: the ATI shader package and ATI's alpha to
/// coverage switch, with which its grass under multisampling was drawn as solid tufts (player report
/// 005) before `d3d9_wgpu` honoured that switch too.
pub const DRIVER_NAME_FOR_GAME: &str = "nvldumd.dll";

/// The size of `D3DADAPTER_IDENTIFIER9`'s `Driver` field (`MAX_DEVICE_IDENTIFIER_STRING`), its first.
const DRIVER_FIELD: usize = 512;

/// `identifier` (a whole `D3DADAPTER_IDENTIFIER9`) with its `Driver` field [`DRIVER_NAME_FOR_GAME`],
/// every other byte as it was.
pub fn with_game_driver(identifier: &[u8]) -> Vec<u8> {
    let mut b = field(DRIVER_NAME_FOR_GAME, DRIVER_FIELD);
    b.extend_from_slice(identifier.get(DRIVER_FIELD..).unwrap_or_default());
    b
}

/// The `Driver` field's name as the game reads it: up to its terminating zero.
pub fn driver_name(identifier: &[u8]) -> String {
    let field = &identifier[..identifier.len().min(DRIVER_FIELD)];
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

/// The start's log line naming the real card and the driver name the game is given.
pub fn driver_note(card: &Card) -> String {
    format!(
        "graphics card: {} (vendor {:04x}, device {:04x}, driver {:?}); the game is told its \
         driver is {DRIVER_NAME_FOR_GAME} (NVIDIA's) for the shader level and package Windows \
         runs drew with",
        card.name, card.vendor, card.device, card.driver
    )
}

/// `D3DADAPTER_IDENTIFIER9` (1100 bytes) for `flags` (0, or `D3DENUM_WHQL_LEVEL` 2): the driver's
/// name [`DRIVER_NAME_FOR_GAME`] (wgpu's own name only goes into the device identifier), the
/// card's name, the device name of the primary display, no driver version, the card's vendor and
/// device numbers, no subsystem or revision, [`device_identifier`], and the WHQL level (asked with
/// flag 2: 1, a signed driver, as measured; else 0).
pub fn identifier(card: &Card, flags: u32) -> Vec<u8> {
    let mut b = field(DRIVER_NAME_FOR_GAME, DRIVER_FIELD);
    b.extend(field(&card.name, 512));
    b.extend(field("\\\\.\\DISPLAY1", 32));
    b.extend_from_slice(&0u64.to_le_bytes());
    for w in [card.vendor, card.device, 0, 0] {
        b.extend_from_slice(&w.to_le_bytes());
    }
    b.extend_from_slice(&device_identifier(card));
    b.extend_from_slice(&u32::from(flags & 2 != 0).to_le_bytes());
    debug_assert_eq!(b.len(), 1100);
    b
}

/// The card's lines: `GetAdapterIdentifier` with flags 0 and 2.
pub fn card_lines(card: &Card) -> String {
    [0u32, 2]
        .iter()
        .map(|&flags| {
            format!(
                "GetAdapterIdentifier\t0 {flags:x}\t0\t{}\n",
                hex(&identifier(card, flags))
            )
        })
        .collect()
}

/// [`CARD`]'s `kind` lines with each answer given again by `change(lead words, last word,
/// the line's answer to a last word)`, each line folded again as `d3d9-capture` folds it (the
/// most common answer first, the others by their last word in the domain's order); every other
/// line as it was.
pub fn rewrite_answers(
    card: &str,
    kind: &str,
    change: impl Fn(&str, &str, &dyn Fn(&str) -> String) -> String,
) -> String {
    let mut domains: std::collections::HashMap<&str, Vec<&str>> = Default::default();
    let mut out = String::with_capacity(card.len());
    for line in card.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == "Domain" {
            domains.insert(f[1], f[2].split(',').collect());
        }
        if f[0] != kind {
            out += line;
            out.push('\n');
            continue;
        }
        let domain = &domains[f[4]];
        let exceptions: std::collections::HashMap<&str, &str> = f[3]
            .split(',')
            .filter(|e| !e.is_empty())
            .map(|e| e.split_once('=').expect("word=answer"))
            .collect();
        let answer = |w: &str| exceptions.get(w).unwrap_or(&f[2]).to_string();
        let answers: Vec<(&str, String)> = domain
            .iter()
            .map(|&w| (w, change(f[1], w, &answer)))
            .collect();
        let mut tally: Vec<(&str, usize)> = Vec::new();
        for (_, a) in &answers {
            match tally.iter_mut().find(|(t, _)| *t == a) {
                Some(t) => t.1 += 1,
                None => tally.push((a, 1)),
            }
        }
        tally.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        let default = tally[0].0;
        let rest: Vec<String> = answers
            .iter()
            .filter(|(_, a)| a != default)
            .map(|(w, a)| format!("{w}={a}"))
            .collect();
        out += &format!(
            "{}\t{}\t{default}\t{}\t{}\n",
            f[0],
            f[1],
            rest.join(","),
            f[4]
        );
    }
    out
}

/// `card` with each `CheckDeviceMultiSampleType` answer for a count of 2 to 16 samples the card
/// does not draw with (`counts`) replaced by that line's answer for 16 samples (not available on
/// the captured card for any format).
pub fn honour_samples(card: &str, counts: &[u32]) -> String {
    rewrite_answers(card, "CheckDeviceMultiSampleType", |_, w, answer| {
        let n = u32::from_str_radix(w, 16).expect("a sample count");
        if (2..=16).contains(&n) && !counts.contains(&n) {
            answer("10")
        } else {
            answer(w)
        }
    })
}

/// `D3DUSAGE_QUERY_POSTPIXELSHADER_BLENDING`, and the 32-bit float formats (`D3DFMT_R32F`,
/// `G32R32F`, `A32B32G32R32F`) whose blending wgpu takes only with `FLOAT32_BLENDABLE`.
const BLENDING_QUERY: &str = "80000";
const FLOAT32_FORMATS: [&str; 3] = ["72", "73", "74"];

/// `card` with `CheckDeviceFormat`'s blending query for the 32-bit float formats answered
/// `D3DERR_NOTAVAILABLE` where the card cannot blend them (`blendable` false).
pub fn honour_blending(card: &str, blendable: bool) -> String {
    if blendable {
        return card.to_string();
    }
    rewrite_answers(card, "CheckDeviceFormat", |lead, w, answer| {
        let usage = lead.split(' ').nth(3);
        if usage == Some(BLENDING_QUERY) && FLOAT32_FORMATS.contains(&w) {
            "8876086a".to_string()
        } else {
            answer(w)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(size: (u32, u32), scale: f64, hz: u32, primary: bool) -> Monitor {
        Monitor {
            size,
            scale,
            refresh_millihertz: Some(hz),
            modes: Vec::new(),
            primary,
        }
    }

    fn card() -> Card {
        Card {
            name: "AMD Radeon RX 7800 XT (RADV NAVI32)".into(),
            vendor: 0x1002,
            device: 0x747e,
            driver: "radv".into(),
            driver_info: "Mesa 25.0.7".into(),
            sample_counts: vec![1, 2, 4, 8],
            bc: true,
            float32_blendable: true,
        }
    }

    /// The table these lines make, read back through the Windows table's own reader.
    fn engine_with(table: &str) -> crate::Engine {
        let mut e = crate::Engine::new();
        crate::d3d9::load_adapter_table(&mut e, table);
        e
    }

    #[test]
    fn rates_are_whole_hertz_rounded_down() {
        assert_eq!(hertz(59_940), 59);
        assert_eq!(hertz(59_950), 59);
        assert_eq!(hertz(59_999), 60);
        assert_eq!(hertz(60_000), 60);
        assert_eq!(hertz(143_856), 143);
        assert_eq!(hertz(0), 0);
    }

    /// A monitor that reports no rate: its own size's best mode, else 60; never 0 Hz.
    #[test]
    fn a_monitor_without_a_rate_never_answers_zero_hertz() {
        let mut m = monitor((1920, 1080), 1.0, 0, true);
        m.refresh_millihertz = None;
        assert_eq!(current_hertz(&m), 60);
        assert!(
            modes(&m).iter().all(|&(_, _, r)| r == 60),
            "{:?}",
            modes(&m)
        );
        m.modes = vec![
            Mode {
                width: 1920,
                height: 1080,
                bit_depth: 32,
                refresh_millihertz: 74_973,
            },
            Mode {
                width: 1920,
                height: 1080,
                bit_depth: 32,
                refresh_millihertz: 0,
            },
        ];
        assert_eq!(current_hertz(&m), 74);
        assert!(
            modes(&m).iter().all(|&(_, _, r)| r == 74),
            "{:?}",
            modes(&m)
        );
        let lines = display_lines(&[m], "x").unwrap();
        assert!(lines.contains(&format!(
            "GetAdapterDisplayMode\t0\t0\t{}\n",
            display_mode((1920, 1080, 74))
        )));
    }

    /// Two monitors of different shape and no primary (Wayland): the first is described by the
    /// table (`described`; the borderless window itself is then left to the compositor); with a
    /// primary, the primary one is.
    #[test]
    fn with_no_primary_the_first_monitor_is_described() {
        assert_eq!(described([false, false]), Some(0));
        assert_eq!(described([false, true]), Some(1));
        assert_eq!(described([]), None);
        let monitors = [
            monitor((2560, 1080), 1.0, 60_000, false),
            monitor((1920, 1080), 1.0, 60_000, false),
        ];
        let mut e = engine_with(&display_lines(&monitors, "c").unwrap());
        assert_eq!(crate::d3d9::system_metric(&mut e, 0), Some(2560));
        assert_eq!(crate::d3d9::system_metric(&mut e, 1), Some(1080));
    }

    /// The card's refusal (no DXT textures) and the 32-bit float blending query.
    #[test]
    fn a_card_without_dxt_is_refused_and_float_blending_follows_the_card() {
        let mut c = card();
        assert_eq!(c.refusal(), None);
        c.bc = false;
        assert!(c.refusal().unwrap().contains("DXT"));
        assert_eq!(honour_blending(CARD, true), CARD.replace("\r\n", "\n"));
        let no = honour_blending(CARD, false);
        let row = |t: &str| {
            t.lines()
                .find(|l| l.starts_with("CheckDeviceFormat\t0 1 16 80000 3\t"))
                .unwrap()
                .to_string()
        };
        assert!(row(CARD).contains("72=0,73=0,74=0"));
        assert!(
            !row(&no).contains("72=") && !row(&no).contains("74="),
            "{}",
            row(&no)
        );
        assert!(row(&no).contains("71=0,c7=8876086c"));
        assert_eq!(no.lines().count(), CARD.lines().count());
        let _ = engine_with(&no);
    }

    /// The monitor's own modes of 24 or 32 bits, the scaled sizes that fit at each rate of its own
    /// size, its current mode always, by size and rate, no repeats.
    #[test]
    fn the_modes_are_the_monitors_and_the_scaled_sizes_that_fit() {
        let mut m = monitor((1920, 1080), 1.0, 143_856, true);
        let mode = |width, height, bit_depth, refresh_millihertz| Mode {
            width,
            height,
            bit_depth,
            refresh_millihertz,
        };
        m.modes = vec![
            mode(1920, 1080, 32, 60_000),
            mode(1920, 1080, 32, 143_856),
            mode(1920, 1080, 16, 30_000),
            mode(1280, 1024, 24, 75_025),
            mode(1920, 1080, 32, 60_000),
        ];
        let list = modes(&m);
        assert_eq!(list.first(), Some(&(640, 480, 60)));
        assert!(list.contains(&(640, 480, 143)));
        assert!(list.contains(&(1280, 1024, 75)) && list.contains(&(1280, 1024, 60)));
        assert!(!list.contains(&(1920, 1080, 30)));
        assert!(!list.iter().any(|&(w, h, _)| w > 1920 || h > 1080));
        assert_eq!(list.last(), Some(&(1920, 1080, 143)));
        let mut sorted = list.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted, list);
        // 19 scaled sizes fit (the last is the monitor's own), each at 60 and 143; its 1280x1024
        // at 75 too.
        assert_eq!(list.len(), 19 * 2 + 1);
        // A monitor that reports no modes (Wayland may) still has its own size.
        let bare = monitor((800, 600), 1.0, 60_000, true);
        assert_eq!(
            modes(&bare),
            [(640, 480, 60), (720, 480, 60), (800, 600, 60)]
        );
    }

    /// The game reads the screen in scaled pixels, the display mode and modes in real pixels; one
    /// display device per monitor, the primary one flagged; a format other than X8R8G8B8 has none.
    #[test]
    fn the_display_lines_read_back_through_the_tables_reader() {
        let monitors = [
            monitor((1920, 1080), 1.0, 60_000, false),
            monitor((2560, 1440), 1.25, 165_000, true),
        ];
        let lines = display_lines(&monitors, "the card").unwrap();
        let mut e = engine_with(&lines);
        assert_eq!(crate::d3d9::system_metric(&mut e, 0), Some(2048));
        assert_eq!(crate::d3d9::system_metric(&mut e, 1), Some(1152));
        assert_eq!(crate::d3d9::system_metric(&mut e, 0x50), Some(2));
        let info = e.mem.alloc(0x1a8);
        e.mem.set_u32(info, 0x1a8);
        let devices: Vec<(u32, u8)> = (0..3)
            .map(|i| {
                let ok = crate::d3d9::enum_display_devices_a(
                    &mut e,
                    crate::Ptr::new(0),
                    i,
                    crate::Ptr::new(info),
                    0,
                );
                (ok, e.mem.u8(info + 0xa4))
            })
            .collect();
        assert_eq!(devices, [(1, 1), (1, 5), (0, 5)]);
        assert_eq!(e.mem.bytes(info + 4, 13), b"\\\\.\\DISPLAY2\0");
        assert_eq!(e.mem.bytes(info + 0x24, 9), b"the card\0");
        assert!(lines.contains(&format!(
            "GetAdapterDisplayMode\t0\t0\t{}\n",
            display_mode((2560, 1440, 165))
        )));
        let count = modes(&monitors[1]).len();
        assert!(lines.contains(&format!("GetAdapterModeCount\t0 16\t{count:x}\n")));
        assert!(lines.contains("GetAdapterModeCount\t0 17\t0\n"));
        assert_eq!(
            lines.matches("GetAdapterModeCount").count(),
            MODE_FORMATS.len()
        );
        assert_eq!(lines.matches("EnumAdapterModes").count(), count);
        assert!(display_lines(&[], "x").is_err());
    }

    /// The identifier: the driver and the card's names, the vendor and device, a fixed device
    /// identifier for these facts, the WHQL level only with flag 2.
    #[test]
    fn the_identifier_names_the_card() {
        let c = card();
        let id = identifier(&c, 0);
        assert_eq!(id.len(), 1100);
        assert_eq!(&id[..12], b"nvldumd.dll\0");
        assert_eq!(&id[512..512 + 36], b"AMD Radeon RX 7800 XT (RADV NAVI32)\0");
        assert_eq!(&id[1024..1037], b"\\\\.\\DISPLAY1\0");
        let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        assert_eq!((word(&id, 1064), word(&id, 1068)), (0x1002, 0x747e));
        assert_eq!(word(&id, 1096), 0);
        assert_eq!(word(&identifier(&c, 2), 1096), 1);
        assert_eq!(id[1080..1096], identifier(&c, 2)[1080..1096]);
        let mut other = c.clone();
        other.driver_info = "Mesa 25.1.0".into();
        assert_ne!(id[1080..1096], identifier(&other, 0)[1080..1096]);
        let lines = card_lines(&c);
        assert_eq!(lines.lines().count(), 2);
        assert!(lines.starts_with("GetAdapterIdentifier\t0 0\t0\t"));
    }

    /// The driver name the game's shader setup (`00b4f710`) reads, as the game reads it: the
    /// identifier's first field up to its terminating zero.
    fn driver_field(id: &[u8]) -> String {
        let end = id.iter().position(|&b| b == 0).expect("terminated");
        String::from_utf8(id[..end].to_vec()).unwrap()
    }

    /// The shader level `00b4f710` gives a driver name with shader model 3 and at least 0x100 pixel
    /// shader instructions, and whether "3.0 lighting" (shader 0x1d) is on: "ati"
    /// level 6, "nv" or "ig" level 5, both with it; any other name level 2 without it (its own
    /// prefix test, `_strnicmp` over 3 or 2 letters, in this order).
    fn game_shader_level(driver: &str) -> (u32, bool) {
        let starts = |p: &str| {
            driver
                .as_bytes()
                .get(..p.len())
                .is_some_and(|b| b.eq_ignore_ascii_case(p.as_bytes()))
        };
        if starts("ati") {
            (6, true)
        } else if starts("nv") || starts("ig") {
            (5, true)
        } else {
            (2, false)
        }
    }

    /// The first Linux run's stop: an AMD card under Mesa (wgpu's driver name "radv") answered
    /// "radv" as its driver, the game fell to shader level 2 without 3.0 lighting, and the first
    /// head's hair asked for the shader that level never makes. Every card wgpu reports, under
    /// the names its Vulkan and Metal drivers give, AMD, Intel, Apple and unknown makers too, must
    /// answer NVIDIA's Windows driver name (the level and package Windows runs drew with), which
    /// keeps 3.0 lighting on, and keep its own vendor and device numbers.
    #[test]
    fn every_card_answers_nvidias_driver_name_with_3_0_lighting() {
        let cases: [(u32, u32, &str); 9] = [
            (0x1002, 0x7480, "radv"),
            (0x1002, 0x7480, "AMD open-source driver"),
            (0x1002, 0x7480, "AMD proprietary driver"),
            (0x10de, 0x2f58, "NVIDIA"),
            (0x10de, 0x2f58, "nouveau"),
            (0x8086, 0x56a0, "Intel open-source Mesa driver"),
            (0x106b, 0, ""),
            (0, 0, "Apple"),
            (0x10005, 0, "llvmpipe"),
        ];
        let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        for (vendor, device, wgpu_driver) in cases {
            let mut c = card();
            c.vendor = vendor;
            c.device = device;
            c.driver = wgpu_driver.into();
            for flags in [0, 2] {
                let id = identifier(&c, flags);
                let driver = driver_field(&id);
                assert_eq!(
                    driver, "nvldumd.dll",
                    "vendor {vendor:x}, wgpu's {wgpu_driver:?}"
                );
                assert_eq!(
                    game_shader_level(&driver),
                    (5, true),
                    "{driver:?} (vendor {vendor:x}): not the level Windows runs drew with"
                );
                assert_eq!((word(&id, 1064), word(&id, 1068)), (vendor, device));
            }
            // The start's log names the real card and the name the game is given.
            let note = driver_note(&c);
            assert!(note.contains(&c.name) && note.contains(&format!("{vendor:04x}")));
            assert!(note.contains(&format!("{wgpu_driver:?}")) && note.contains("nvldumd.dll"));
        }
        // The level check itself: wgpu's name for the volunteer's card is the one that stopped.
        assert_eq!(game_shader_level("radv"), (2, false));
    }

    /// The vendor word `00b4f710` sets from the same name (`011f94b8`, with shader model 3): "ati"
    /// 2, "nv" 1, "ig" 3, any other 0; and the alpha to coverage switch `00b98540` then sends for
    /// "on": NVIDIA's (`D3DRS_ADAPTIVETESS_Y` 181, 'ATOC') for 1, ATI's (`D3DRS_POINTSIZE` 154,
    /// 'A2M1') for 2, none for the others (`Renderer::Init` turns the coverage off for them).
    fn game_vendor_word(driver: &str) -> (u32, Option<(u32, [u8; 4])>) {
        let starts = |p: &str| {
            driver
                .as_bytes()
                .get(..p.len())
                .is_some_and(|b| b.eq_ignore_ascii_case(p.as_bytes()))
        };
        if starts("ati") {
            (2, Some((154, *b"A2M1")))
        } else if starts("nv") {
            (1, Some((181, *b"ATOC")))
        } else if starts("ig") {
            (3, None)
        } else {
            (0, None)
        }
    }

    /// Player report 005: on Windows the identifier is Windows' own Direct3D 9 capture, and an AMD
    /// card's driver name ("aticfx64.dll") sent the game down the ATI path (shader level 6, the ATI
    /// package, ATI's switch). While wgpu draws, every card's captured identifier reaches the game
    /// with NVIDIA's driver name and every other byte as captured (the card's own name, vendor and
    /// device numbers, device identifier, WHQL level), so the game takes the NVIDIA path: level 5
    /// with 3.0 lighting, vendor word 1, NVIDIA's switch. With the real Direct3D 9 the capture is
    /// given as it is.
    #[test]
    fn while_wgpu_draws_every_cards_capture_names_nvidias_driver() {
        // The 32-bit Direct3D 9 drivers' names Windows reports (Intel's, NVIDIA's, AMD's), a
        // virtual machine's and an empty one.
        let cases: [(&str, u32, u32, (u32, bool)); 6] = [
            ("aticfx64.dll", 0x1002, 0x150e, (6, true)),
            ("atiumdag.dll", 0x1002, 0x7480, (6, true)),
            ("nvldumd.dll", 0x10de, 0x2f58, (5, true)),
            ("igdumdim32.dll", 0x8086, 0x56a0, (5, true)),
            ("vm3dum.dll", 0x15ad, 0x0405, (2, false)),
            ("", 0, 0, (2, false)),
        ];
        let word = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        for (windows_driver, vendor, device, level) in cases {
            let mut c = card();
            c.name = format!("card {vendor:x}");
            c.vendor = vendor;
            c.device = device;
            for flags in [0, 2] {
                // As Windows' capture has it: the card's own driver name in the first field.
                let mut captured = field(windows_driver, 512);
                captured.extend_from_slice(&identifier(&c, flags)[512..]);
                assert_eq!(captured.len(), 1100);
                assert_eq!(driver_name(&captured), windows_driver);
                assert_eq!(game_shader_level(windows_driver), level, "{windows_driver}");
                // The real Direct3D 9: as captured.
                assert_eq!(
                    crate::d3d9::identifier_for_game(&captured, false),
                    captured,
                    "{windows_driver}: the real Direct3D 9 gets the capture as it is"
                );
                // wgpu: NVIDIA's name, the rest as captured.
                let given = crate::d3d9::identifier_for_game(&captured, true);
                assert_eq!(given.len(), 1100);
                let driver = driver_name(&given);
                assert_eq!(driver, "nvldumd.dll", "{windows_driver} on wgpu");
                assert_eq!(given[..12], *b"nvldumd.dll\0");
                assert!(given[12..512].iter().all(|&b| b == 0), "{windows_driver}");
                assert_eq!(given[512..], captured[512..], "{windows_driver}");
                assert_eq!((word(&given, 1064), word(&given, 1068)), (vendor, device));
                assert_eq!(game_shader_level(&driver), (5, true), "{windows_driver}");
                assert_eq!(
                    game_vendor_word(&driver),
                    (1, Some((181, *b"ATOC"))),
                    "{windows_driver}: the NVIDIA path"
                );
                // The table made off Windows already says so: the same bytes.
                assert_eq!(given, identifier(&c, flags), "{windows_driver}");
            }
        }
        // Before: an AMD card's own name took the ATI path and ATI's switch.
        assert_eq!(game_vendor_word("aticfx32.dll"), (2, Some((154, *b"A2M1"))));
        assert_eq!(game_vendor_word("igdumdim32.dll"), (3, None));
    }

    /// While wgpu draws, NVIDIA's alpha to coverage query (`Renderer::Init`: adapter 0, HAL,
    /// X8R8G8B8, no usage, a surface, 'ATOC') answers as the captured NVIDIA card does (available,
    /// as off Windows), whatever the player's driver says; another format is the table's.
    #[test]
    fn while_wgpu_draws_nvidias_coverage_query_answers_as_the_nvidia_card() {
        let atoc = u32::from_le_bytes(*b"ATOC");
        let query = [0, 1, X8R8G8B8, 0, 1, atoc];
        assert_eq!(crate::d3d9::wgpu_format_answer(&query), Some(0));
        // The same in the card's own table, read as the layer reads it.
        let mut e = engine_with(CARD);
        assert_eq!(crate::d3d9::captured_format_check(&mut e, &query), Some(0));
        // A player's table that says no (an AMD or Intel driver) does not decide it on wgpu.
        let no = rewrite_answers(CARD, "CheckDeviceFormat", |lead, w, answer| {
            if lead == "0 1 16 0 1" && w == "434f5441" {
                "8876086a".to_string()
            } else {
                answer(w)
            }
        });
        let mut e = engine_with(&no);
        assert_eq!(
            crate::d3d9::captured_format_check(&mut e, &query),
            Some(0x8876_086a)
        );
        assert_eq!(crate::d3d9::wgpu_format_answer(&query), Some(0));
        // Any other format, another adapter: the table's answer.
        assert_eq!(
            crate::d3d9::wgpu_format_answer(&[0, 1, X8R8G8B8, 0, 1, 0x15]),
            None
        );
        assert_eq!(
            crate::d3d9::wgpu_format_answer(&[1, 1, X8R8G8B8, 0, 1, atoc]),
            None
        );
    }

    /// The same through the table the game reads: the card's lines, loaded as a run loads them,
    /// and the game's `IDirect3D9::GetAdapterIdentifier` (vtable slot 5) into its own memory.
    #[test]
    fn get_adapter_identifier_gives_the_game_nvidias_driver_name() {
        let mut c = card();
        c.driver = "radv".into();
        let monitors = [monitor((2560, 1440), 1.0, 60_000, true)];
        let lines = card_lines(&c) + &display_lines(&monitors, &c.name).unwrap();
        let mut e = engine_with(&lines);
        let d3d = crate::d3d9::direct3d_create9(&mut e, 32);
        assert_ne!(d3d, 0);
        let out = e.mem.alloc(1100);
        for flags in [0u32, 2] {
            assert_eq!(e.vcall(d3d, 4 * 5, &[0, flags, out]).u32(), 0);
            assert_eq!(driver_field(&e.mem.bytes(out, 1100)), "nvldumd.dll");
        }
    }

    /// The captured card's answers are what the game needs: a hardware device of shader model 3,
    /// the queries the renderer makes.
    #[test]
    fn the_cards_answers_are_shader_model_3() {
        let lines: Vec<&str> = CARD.lines().collect();
        let caps = lines
            .iter()
            .find(|l| l.starts_with("GetDeviceCaps\t0 1\t0\t"))
            .unwrap();
        let bytes: Vec<u8> = {
            let h = caps.split('\t').nth(3).unwrap();
            (0..h.len() / 2)
                .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap())
                .collect()
        };
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        // D3DCAPS9: VertexShaderVersion at 0xc4, PixelShaderVersion at 0xcc.
        assert_eq!(word(0xc4), 0xfffe_0300);
        assert_eq!(word(0xcc), 0xffff_0300);
        for kind in [
            "CheckDeviceType",
            "CheckDeviceFormat",
            "CheckDeviceMultiSampleType",
            "CheckDepthStencilMatch",
            "CheckDeviceFormatConversion",
            "CreateQuery",
        ] {
            assert!(lines.iter().any(|l| l.starts_with(kind)), "{kind}");
        }
        for line in &lines {
            let kind = line.split('\t').next().unwrap();
            assert!(
                kind == "GetDeviceCaps"
                    || kind == "Domain"
                    || kind.starts_with("Check")
                    || kind == "CreateQuery",
                "{line}"
            );
        }
    }

    /// A count the card cannot draw with is not available; the rest stays as captured; the folded
    /// lines read back through the table's reader.
    #[test]
    fn multisample_counts_follow_the_card() {
        // The answer of the HAL device, X8R8G8B8, full screen, to `samples`, read as the layer
        // reads a folded line (`d3d9::Adapter::check`).
        let ms = |table: &str, samples: u32| -> String {
            let mut domain = Vec::new();
            for line in table.lines() {
                let f: Vec<&str> = line.split('\t').collect();
                if f[0] == "Domain" && f[1] == "d2" {
                    domain = f[2].split(',').map(str::to_string).collect();
                }
                if f[0] == "CheckDeviceMultiSampleType" && f[1] == "0 1 16 0" {
                    let word = format!("{samples:x}");
                    assert!(domain.contains(&word) && f[4] == "d2");
                    return f[3]
                        .split(',')
                        .find_map(|e| e.strip_prefix(&format!("{word}=")))
                        .unwrap_or(f[2])
                        .to_string();
                }
            }
            panic!("no line")
        };
        // On the captured card: 2, 4 and 8 samples available.
        for n in [2, 4, 8] {
            assert!(ms(CARD, n).starts_with("0/"), "{n}");
        }
        assert!(ms(CARD, 16).starts_with("8876086a/"));
        let fewer = honour_samples(CARD, &[1, 4]);
        assert!(ms(&fewer, 4).starts_with("0/"));
        for n in [2, 8, 16] {
            assert_eq!(ms(&fewer, n), ms(CARD, 16), "{n}");
        }
        // No sample count other than these changes; every other line is as it was.
        assert_eq!(ms(&fewer, 1), ms(CARD, 1));
        assert_eq!(ms(&fewer, 0), ms(CARD, 0));
        assert_eq!(fewer.lines().count(), CARD.lines().count());
        // Both read through the layer's own reader.
        let _ = engine_with(CARD);
        let _ = engine_with(&fewer);
        assert_eq!(
            honour_samples(CARD, &(1..=16).collect::<Vec<_>>()),
            CARD.replace("\r\n", "\n")
        );
    }
}
