//! `bhkCollisionFilter` (`bhkcollisionfilter.rs` slice): the layer pair and multi-layer
//! collision setters, `InitFlags`, `GetDebugColor`, the longest `isCollisionEnabled` vtable
//! entry and `CFilter::GetViewerStrings`.
//!
//! The collision filter info is one 32-bit word (`CFilter`): the low 7 bits are the layer,
//! bits 8 to 12 the biped part (for the layers 8 and 0x1d), bit 13 "scaled", bit 14 "no
//! collision", bit 15 "linked" and the high 16 bits the group. The layer table at `01267f20`
//! keeps two words (a 64-bit mask of layers) per layer, the table at `01268078` the parts and
//! the table at `01267e70` the layer groups.
//!
//! **Threads.** The filter is set up and queried on the main thread and on the Havok threads:
//! [`Threads::Both`] as the family. **Floats.** The debug color copies `float` words through
//! the x87 stack ([`x87_quiet_bits`]); nothing else computes on floats.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `bhkCollisionFilter::IsCollisionEnabled` (`00c84740`, a family member).
const IS_COLLISION_ENABLED: u32 = 0x00c8_4740;
/// `sprintf_s` (`00406d00`) and the `NiGetViewerString` overloads for a text (`00a7d5e0`), a
/// bool word (`00a7d370`) and an integer (`00a7d510`).
const FORMAT: u32 = 0x0040_6d00;
const VIEWER_STRING_OF_TEXT: u32 = 0x00a7_d5e0;
const VIEWER_STRING_OF_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRING_OF_INT: u32 = 0x00a7_d510;
/// The string array's resize (`0096ad30`) and store (`0096ae90`).
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
/// The format strings and labels of the viewer strings.
const FORMAT_FILTER: u32 = 0x010c_54b0;
const FORMAT_GROUP: u32 = 0x010c_584c;
const LABEL_FILTER: u32 = 0x010c_5854;
const LABEL_GROUP: u32 = 0x010c_5844;
const LABEL_LAYER: u32 = 0x010c_583c;
const LABEL_LINK: u32 = 0x010c_5834;
const LABEL_PART: u32 = 0x010c_582c;
const LABEL_NO_COLLISION: u32 = 0x010c_5824;
const LABEL_SCALED: u32 = 0x010c_581c;
/// The table of the layer names (`011b0810`) and of the biped part names (`011b08c0`).
const LAYER_NAMES: u32 = 0x011b_0810;
const PART_NAMES: u32 = 0x011b_08c0;
/// The debug color (three words) of a layer outside the table (`011a9b7c`).
const DEFAULT_DEBUG_COLOR: u32 = 0x011a_9b7c;
/// `_memset` (`00ec61c0`, cdecl: destination, byte, size) and the CRT's 64-bit left shift
/// (`00ec7810`, `(value as 64-bit, shift)`).
const MEMSET: u32 = 0x00ec_61c0;
const SHIFT_LEFT_64: u32 = 0x00ec_7810;
/// `00c827f0` (the layer pair setter) and `bhkCollisionFilter::SetMultiLayerCollision`
/// (`00c82870`).
const LAYER_PAIR_COLLISION: u32 = 0x00c8_27f0;
const SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
/// The layer table (`01267f20`, 0x158 bytes), the part table (`01268078`, 0x80 bytes) and the
/// layer group table (`01267e70`, 0xac bytes).
const LAYER_FLAGS: u32 = 0x0126_7f20;
const PART_FLAGS: u32 = 0x0126_8078;
const LAYER_GROUPS: u32 = 0x0126_7e70;
/// The size of the layer table in bytes (0x158, 43 layers of 8 bytes).
const LAYER_FLAGS_SIZE: u32 = 0x158;
/// The biped-part test (`00624070`, a family member).
const FILTER_HAS_BIPED_PARTS: u32 = 0x0062_4070;

/// One component of a layer's debug color: the x87 constant 0 or 1, or the `float` at an
/// address (copied through `FLD`/`FSTP`).
#[derive(Clone, Copy)]
enum Component {
    Zero,
    One,
    Global(u32),
}

/// The case (an index into [`debug_color_components`], 18 for the default) of each layer from
/// 1 to 31: the compiler's switch on the layer.
fn layer_case(layer: u32) -> u8 {
    match layer {
        1 => 0,
        2 | 10 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 5,
        7 => 6,
        8 => 7,
        9 => 8,
        11 => 9,
        12 | 14 => 10,
        13 => 11,
        16 => 12,
        17 => 13,
        18 => 14,
        24 => 15,
        30 => 16,
        31 => 17,
        _ => 18,
    }
}

/// The three components of the debug color of case `case` (the jump table at `00c846d4`), or
/// `None` for the default case.
fn debug_color_components(case: u8) -> Option<[Component; 3]> {
    use Component::{Global, One, Zero};
    Some(match case {
        0 => [One, Zero, Zero],
        1 => [
            Global(0x0101_77e8),
            Global(0x010c_5818),
            Global(0x010c_5814),
        ],
        2 => [
            Global(0x010c_5810),
            Global(0x0103_0ff0),
            Global(0x0103_0ff0),
        ],
        3 => [
            Global(0x010c_580c),
            Global(0x010c_5808),
            Global(0x010c_5804),
        ],
        4 => [
            Global(0x0101_9de0),
            Global(0x010c_5800),
            Global(0x0108_aff0),
        ],
        5 => [
            Global(0x0101_77e8),
            Global(0x010c_57fc),
            Global(0x010c_57f8),
        ],
        6 => [
            Global(0x010c_57f4),
            Global(0x0101_45a8),
            Global(0x0101_77e8),
        ],
        7 => [Zero, One, Zero],
        8 => [
            Global(0x0103_0ff0),
            Global(0x0108_da38),
            Global(0x0104_e2b8),
        ],
        9 => [
            Global(0x010c_57f0),
            Global(0x0102_05fc),
            Global(0x0102_05fc),
        ],
        10 => [
            Global(0x010c_57fc),
            Global(0x010c_57ec),
            Global(0x0101_6264),
        ],
        11 | 13 => [
            Global(0x010c_5810),
            Global(0x0101_45a8),
            Global(0x010c_57e8),
        ],
        12 => [
            Global(0x010c_57fc),
            Global(0x0102_d92c),
            Global(0x0101_8238),
        ],
        14 => [Zero, Global(0x0101_8238), Zero],
        15 => [
            Global(0x0104_e2b8),
            Global(0x0101_8180),
            Global(0x0101_e2bc),
        ],
        16 => [One, One, Zero],
        17 => [One, Global(0x0103_0ff0), Zero],
        _ => return None,
    })
}

/// Stores the string pointer `text` in the string array: grows the array by its grow-by
/// (`0096ad30`) when the size (`+0xa`) has reached the capacity (`+8`), then stores through
/// `0096ae90` (array, index = the old size, address of the pointer).
fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}

/// The root of a collision body: its parent chain (`+0xc`) followed to the end.
fn root_of(e: &Engine, body: u32) -> u32 {
    let mut node = body;
    loop {
        let parent = e.mem.u32(node + 0xc);
        if parent == 0 {
            return node;
        }
        node = parent;
    }
}

/// The collision filter info of a collidable (`+0x1c`).
fn filter_info_of(e: &Engine, collidable: u32) -> u32 {
    e.mem.u32(collidable + 0x1c)
}

/// Compares two filter infos (`00c84740`), stores the answer as a byte at `out` and answers
/// `out`.
fn answer(e: &mut Engine, out: Ptr, first: u32, second: u32) -> Ptr {
    let enabled = typed_call!(
        FAMILY,
        0x00c8_4740,
        super::filter::is_collision_enabled(e, first, second)
    );
    e.mem.set_u8(out.addr(), u8::from(enabled));
    out
}

/// Sets the bits `bits` of the word at `address`.
fn or_word(e: &mut Engine, address: u32, bits: u32) {
    let word = e.mem.u32(address);
    e.mem.set_u32(address, word | bits);
}

/// The address of the layer table's entry of `layer` (`01267f20 + 8 * layer`, wrapping).
fn layer_entry(layer: u32) -> u32 {
    LAYER_FLAGS.wrapping_add(layer.wrapping_mul(8))
}

/// The 64-bit mask with the bit of `layer`, through `__allshl` (`1 << layer`, the shift count
/// being the low byte of the layer).
fn layer_bit(e: &mut Engine, layer: u32) -> u64 {
    e.call(SHIFT_LEFT_64, &args![1u64, layer as u8]).u64()
}

/// Sets (`enable`) or clears the bits `bits` in the mask of `layer` in the layer table.
fn update_layer_mask(e: &mut Engine, layer: u32, bits: u64, enable: bool) {
    let entry = layer_entry(layer);
    let (low, high) = (bits as u32, (bits >> 32) as u32);
    let (old_low, old_high) = (e.mem.u32(entry), e.mem.u32(entry.wrapping_add(4)));
    if enable {
        e.mem.set_u32(entry, old_low | low);
        e.mem.set_u32(entry.wrapping_add(4), old_high | high);
    } else {
        e.mem.set_u32(entry, old_low & !low);
        e.mem.set_u32(entry.wrapping_add(4), old_high & !high);
    }
}

const INIT_BITS: [(u32, u32, u32); 96] = [
    (0x0126_7f20, 0xffdf_ffff, 0),
    (0x0126_7f24, 0xffff_ffff, 0),
    (0x0126_7f28, 0xffdb_7fff, 0),
    (0x0126_7f2c, 0xffff_ffff, 0),
    (0x0126_7f30, 0xffdb_7fff, 0),
    (0x0126_7f34, 0xffff_ffff, 0),
    (0x0126_7f38, 0xffd3_7fff, 0),
    (0x0126_7f3c, 0xffff_ffff, 0),
    (0x0126_7f40, 0xffdb_7eff, 0),
    (0x0126_7f44, 0xffff_ffff, 0),
    (0x0126_7f48, 0xffdb_7eff, 0),
    (0x0126_7f4c, 0xffff_ffff, 0),
    (0x0126_7f50, 0xffd3_7fff, 0),
    (0x0126_7f54, 0xffff_ffff, 0),
    (0x0126_7f58, 0xffd3_7fff, 0),
    (0x0126_7f5c, 0xffff_ffff, 0),
    (0x0126_7f60, 0x9fc3_7bcf, 0),
    (0x0126_7f64, 0xffff_ffff, 0),
    (0x0126_7f68, 0xffdb_7fff, 0),
    (0x0126_7f6c, 0xffff_ffff, 0),
    (0x0126_7f70, 0xffdb_7eff, 0),
    (0x0126_7f74, 0xffff_ffff, 0),
    (0x0126_7f78, 0xbfc3_7fff, 0x4000_0000),
    (0x0126_7f7c, 0xffff_ffff, 0),
    (0x0126_7f80, 0xffd3_7fff, 0),
    (0x0126_7f84, 0xffff_ffff, 0),
    (0x0126_7f88, 0xffdb_7fff, 0),
    (0x0126_7f8c, 0xffff_ffff, 0),
    (0x0126_7f90, 0xffdb_7fff, 0),
    (0x0126_7f94, 0xffff_ffff, 0),
    (0x0126_7f98, 0xcbc0_0001, 0),
    (0x0126_7f9c, 0xffff_ffff, 0),
    (0x0126_7fa0, 0xffc3_7fff, 0),
    (0x0126_7fa4, 0xffff_ffff, 0),
    (0x0126_7fa8, 0xffdb_7fff, 0),
    (0x0126_7fac, 0xffff_ffff, 0),
    (0x0126_7fb0, 0x0be0_0001, 0),
    (0x0126_7fb4, 0xffff_fc17, 0),
    (0x0126_7fb8, 0x2bfa_6637, 0),
    (0x0126_7fbc, 0xffff_fb85, 0),
    (0x0126_7fc0, 0xfffa_76ff, 0),
    (0x0126_7fc4, 0xffff_ffdf, 0),
    (0x0126_7fc8, 0x03dc_0000, 0x4000_0000),
    (0x0126_7fcc, 0xffff_fc15, 0x0000_0002),
    (0x0126_7ff0, 0xffd3_7fff, 0),
    (0x0126_7ff4, 0xffff_ffff, 0),
    (0x0126_7ff8, 0xffdf_ffff, 0),
    (0x0126_7ffc, 0xffff_ffff, 0),
    (0x0126_8000, 0xffd3_7fff, 0),
    (0x0126_8004, 0xffff_ffff, 0),
    (0x0126_8008, 0xbfdb_7eff, 0),
    (0x0126_800c, 0xffff_ffff, 0),
    (0x0126_8010, 0xdfd3_f6ff, 0x0020_0800),
    (0x0126_8014, 0xffff_ffff, 0),
    (0x0126_8018, 0xffd3_ffff, 0),
    (0x0126_801c, 0xffff_ffff, 0),
    (0x0126_8028, 0xffd7_ffff, 0x0020_0000),
    (0x0126_802c, 0xffff_ffff, 0),
    (0x0126_8038, 0xffd3_ffff, 0),
    (0x0126_803c, 0xffff_ffff, 0),
    (0x0126_8040, 0xfff7_ffff, 0),
    (0x0126_8044, 0xffff_ffff, 0),
    (0x0126_8048, 0xffc3_ffff, 0),
    (0x0126_804c, 0xffff_ffff, 0),
    (0x0126_8050, 0xffd3_ffff, 0),
    (0x0126_8054, 0xffff_ffff, 0),
    (0x0126_8058, 0xffdb_ffff, 0),
    (0x0126_805c, 0xffff_ffff, 0),
    (0x0126_8060, 0xffdb_ffff, 0),
    (0x0126_8064, 0xffff_ffff, 0),
    (0x0126_8068, 0xffdb_ffff, 0),
    (0x0126_806c, 0xffff_ffff, 0),
    (0x0126_8070, 0xfff7_ffff, 0),
    (0x0126_8074, 0xffff_ffff, 0),
    (0x0126_807c, 0xffbd_cf3f, 0x0042_30c0),
    (0x0126_8080, 0xfebf_cf3f, 0x0140_30c0),
    (0x0126_8084, 0xfebf_cf3f, 0x0140_30c0),
    (0x0126_8088, 0xfebd_cf3f, 0x0142_30c0),
    (0x0126_808c, 0xffbf_cfff, 0x0040_3000),
    (0x0126_8090, 0xffbd_86e1, 0x0042_791e),
    (0x0126_8094, 0xffbe_00e1, 0x0041_ff1e),
    (0x0126_8098, 0xfeba_0f3f, 0x0145_f0c0),
    (0x0126_809c, 0xfeba_1f7f, 0x0145_e080),
    (0x0126_80a0, 0xfebb_1f7f, 0x0144_e080),
    (0x0126_80a4, 0xffbf_ff3f, 0x0040_00c0),
    (0x0126_80a8, 0xffbd_be01, 0x0042_41fe),
    (0x0126_80ac, 0xffba_3801, 0x0045_c7fe),
    (0x0126_80b0, 0xfebb_c83f, 0x0144_37c0),
    (0x0126_80b4, 0xfebb_d87f, 0x0144_2780),
    (0x0126_80b8, 0xfebb_dc7f, 0x0144_2380),
    (0x0126_80bc, 0xffbf_efad, 0x0040_1052),
    (0x0126_80c0, 0xffbe_18ff, 0x0041_e700),
    (0x0126_80c8, 0xffbf_ffff, 0x0040_0000),
    (0x0126_80cc, 0xffbf_ffff, 0x0040_0000),
    (0x0126_80d0, 0xffc8_0001, 0x0037_fffe),
    (0x0126_80d8, 0xfffe_38e3, 0x0001_c71c),
];

const PAIRS_BEFORE: [(u32, u32); 21] = [
    (0xf, 0x1e),
    (0xf, 0x1f),
    (0xf, 0x23),
    (0xf, 0x25),
    (0xf, 0x26),
    (0xf, 0x27),
    (0xf, 0x28),
    (0xf, 0x29),
    (0x21, 0x1),
    (0x21, 0x2),
    (0x21, 0x3),
    (0x21, 0x1a),
    (0x21, 0x1c),
    (0x21, 0x4),
    (0x21, 0x5),
    (0x21, 0x6),
    (0x21, 0x7),
    (0x21, 0x8),
    (0x21, 0x1d),
    (0x21, 0x9),
    (0x21, 0xa),
];

const PAIRS_AFTER: [(u32, u32); 251] = [
    (0x21, 0xc),
    (0x21, 0xd),
    (0x21, 0xe),
    (0x21, 0x21),
    (0x21, 0x11),
    (0x21, 0xf),
    (0x21, 0x10),
    (0x21, 0x1e),
    (0x21, 0x1f),
    (0x21, 0x23),
    (0x21, 0x25),
    (0x21, 0x26),
    (0x21, 0x27),
    (0x21, 0x28),
    (0x21, 0x29),
    (0x23, 0x5),
    (0x23, 0x7),
    (0x23, 0xc),
    (0x23, 0x23),
    (0x23, 0xb),
    (0x23, 0x6),
    (0x24, 0x7),
    (0x24, 0xc),
    (0x24, 0xb),
    (0x25, 0x3),
    (0x25, 0x1a),
    (0x25, 0x1c),
    (0x25, 0x7),
    (0x25, 0xb),
    (0x25, 0xc),
    (0x25, 0x1e),
    (0x26, 0x1f),
    (0x26, 0x4),
    (0x26, 0x5),
    (0x26, 0x6),
    (0x26, 0x7),
    (0x26, 0x8),
    (0x26, 0x1d),
    (0x26, 0x1e),
    (0x26, 0xa),
    (0x26, 0x23),
    (0x26, 0xc),
    (0x26, 0xe),
    (0x26, 0x10),
    (0x26, 0x29),
    (0x26, 0x24),
    (0x26, 0x25),
    (0x1f, 0x1f),
    (0x1f, 0x1),
    (0x1f, 0x4),
    (0x1f, 0x5),
    (0x1f, 0x6),
    (0x1f, 0x7),
    (0x1f, 0x8),
    (0x1f, 0x1d),
    (0x1f, 0x9),
    (0x1f, 0xa),
    (0x1f, 0xb),
    (0x1f, 0xd),
    (0x1f, 0xf),
    (0x1f, 0x11),
    (0x1f, 0x23),
    (0x1f, 0x29),
    (0x1f, 0x24),
    (0x1f, 0x25),
    (0x29, 0x3),
    (0x29, 0x1a),
    (0x29, 0x1c),
    (0x29, 0x7),
    (0x29, 0xb),
    (0x29, 0x23),
    (0x29, 0x24),
    (0x29, 0x25),
    (0x29, 0x27),
    (0x29, 0x28),
    (0x29, 0x26),
    (0x29, 0x29),
    (0x6, 0x7),
    (0x6, 0x10),
    (0x6, 0x3),
    (0xc, 0x1),
    (0xc, 0x2),
    (0xc, 0x3),
    (0xc, 0x1a),
    (0xc, 0x1c),
    (0xc, 0x9),
    (0xc, 0xa),
    (0xc, 0xb),
    (0xc, 0xc),
    (0xc, 0xd),
    (0xc, 0xf),
    (0xc, 0x10),
    (0xc, 0x11),
    (0xc, 0x16),
    (0xc, 0x20),
    (0xc, 0x26),
    (0xc, 0x2a),
    (0xc, 0x25),
    (0xc, 0x24),
    (0xc, 0x29),
    (0x16, 0x1),
    (0x16, 0x2),
    (0x16, 0x3),
    (0x16, 0x1a),
    (0x16, 0x4),
    (0x16, 0x5),
    (0x16, 0x6),
    (0x16, 0x7),
    (0x16, 0x8),
    (0x16, 0x1d),
    (0x16, 0x9),
    (0x16, 0xa),
    (0x16, 0xb),
    (0x16, 0xc),
    (0x16, 0xd),
    (0x16, 0xe),
    (0x16, 0xf),
    (0x16, 0x10),
    (0x16, 0x11),
    (0x16, 0x12),
    (0x16, 0x13),
    (0x16, 0x14),
    (0x16, 0x16),
    (0x16, 0x17),
    (0x16, 0x19),
    (0x16, 0x1f),
    (0x16, 0x20),
    (0x16, 0x21),
    (0x16, 0x23),
    (0x16, 0x24),
    (0x16, 0x25),
    (0x16, 0x26),
    (0x16, 0x29),
    (0x16, 0x2a),
    (0x16, 0x1b),
    (0x16, 0x22),
    (0x16, 0x0),
    (0x17, 0x1),
    (0x17, 0x2),
    (0x17, 0x3),
    (0x17, 0x1a),
    (0x17, 0x1c),
    (0x17, 0x4),
    (0x17, 0x5),
    (0x17, 0x7),
    (0x17, 0x8),
    (0x17, 0x1d),
    (0x17, 0x9),
    (0x17, 0xa),
    (0x17, 0xb),
    (0x17, 0xc),
    (0x17, 0xd),
    (0x17, 0xe),
    (0x17, 0xf),
    (0x17, 0x10),
    (0x17, 0x11),
    (0x17, 0x12),
    (0x17, 0x13),
    (0x17, 0x14),
    (0x17, 0x16),
    (0x17, 0x17),
    (0x17, 0x19),
    (0x17, 0x1e),
    (0x17, 0x1f),
    (0x17, 0x20),
    (0x17, 0x21),
    (0x17, 0x23),
    (0x17, 0x24),
    (0x17, 0x25),
    (0x17, 0x26),
    (0x17, 0x29),
    (0x17, 0x2a),
    (0x18, 0x1),
    (0x18, 0x2),
    (0x18, 0x3),
    (0x18, 0x1a),
    (0x18, 0x1c),
    (0x18, 0x4),
    (0x18, 0x5),
    (0x18, 0x7),
    (0x18, 0x8),
    (0x18, 0x1d),
    (0x18, 0x9),
    (0x18, 0xa),
    (0x18, 0xb),
    (0x18, 0xc),
    (0x18, 0xd),
    (0x18, 0xe),
    (0x18, 0xf),
    (0x18, 0x10),
    (0x18, 0x11),
    (0x18, 0x12),
    (0x18, 0x13),
    (0x18, 0x14),
    (0x18, 0x15),
    (0x18, 0x16),
    (0x18, 0x17),
    (0x18, 0x18),
    (0x18, 0x19),
    (0x18, 0x1f),
    (0x18, 0x20),
    (0x18, 0x21),
    (0x18, 0x23),
    (0x18, 0x24),
    (0x18, 0x25),
    (0x18, 0x26),
    (0x18, 0x2a),
    (0x19, 0x3),
    (0x19, 0x1a),
    (0x19, 0x1c),
    (0x19, 0x6),
    (0x19, 0x7),
    (0x19, 0x8),
    (0x19, 0xc),
    (0x19, 0xf),
    (0x19, 0x10),
    (0x19, 0x12),
    (0x19, 0x1e),
    (0x19, 0x1f),
    (0x19, 0x23),
    (0x19, 0x24),
    (0x19, 0x25),
    (0x19, 0x26),
    (0x19, 0x2a),
    (0x19, 0xb),
    (0x7, 0x7),
    (0x7, 0x10),
    (0x7, 0x3),
    (0x7, 0x1a),
    (0x7, 0x1c),
    (0x2a, 0x4),
    (0x2a, 0x6),
    (0x2a, 0x5),
    (0x2a, 0xb),
    (0x2a, 0x1d),
    (0x2a, 0x1f),
    (0x2a, 0x26),
    (0x2a, 0x23),
    (0x2a, 0x29),
    (0x2a, 0x25),
    (0x1b, 0x13),
    (0x1b, 0x19),
    (0x1b, 0x1f),
    (0x1b, 0x20),
    (0x1b, 0x21),
    (0x1b, 0x23),
    (0x1b, 0x25),
    (0x1b, 0x2a),
    (0x1b, 0x5),
    (0x3, 0x0),
    (0x3, 0xd),
];

// Typed from 00c827f0
/// `00c827f0` (unnamed in the engine map), cdecl `(layer, other layer, enable byte)`: for the
/// layer pair, sets (enable byte nonzero) or clears the bit of the other layer in the mask of
/// the layer and the bit of the layer in the mask of the other layer, in the layer table at
/// `01267f20`. The bit of the other layer is made first (before the test of the byte), then
/// the bit of the layer, each through `__allshl`.
pub fn fn_00c827f0(e: &mut Engine, layer: u32, other_layer: u32, enable: u8) {
    let enable = enable != 0;
    let bit_of_other = layer_bit(e, other_layer);
    update_layer_mask(e, layer, bit_of_other, enable);
    let bit_of_layer = layer_bit(e, layer);
    update_layer_mask(e, other_layer, bit_of_layer, enable);
}

// Typed from 00c82870
/// `bhkCollisionFilter::SetMultiLayerCollision`, cdecl `(layer, low word, high word)`: stores
/// the 64-bit mask (high:low) as the layer's entry of the layer table at `01267f20`, then for
/// each of the 43 table entries sets the bit of `layer` (made once at the start through
/// `__allshl`) when the entry's own bit (1 << index) is in the mask and clears it when not.
/// The entry of the layer itself is part of the loop, so it can change after the store.
pub fn bhk_collision_filter_set_multi_layer_collision(
    e: &mut Engine,
    layer: u32,
    low: u32,
    high: u32,
) {
    let bit_of_layer = layer_bit(e, layer);
    let entry = layer_entry(layer);
    e.mem.set_u32(entry, low);
    e.mem.set_u32(entry.wrapping_add(4), high);
    let mask = u64::from(low) | (u64::from(high) << 32);
    let mut probe = 1u64;
    let mut offset = 0u32;
    while offset < LAYER_FLAGS_SIZE {
        let target = LAYER_FLAGS + offset;
        let (old_low, old_high) = (e.mem.u32(target), e.mem.u32(target + 4));
        let (bit_low, bit_high) = (bit_of_layer as u32, (bit_of_layer >> 32) as u32);
        if probe & mask == 0 {
            e.mem.set_u32(target, old_low & !bit_low);
            e.mem.set_u32(target + 4, old_high & !bit_high);
        } else {
            e.mem.set_u32(target, old_low | bit_low);
            e.mem.set_u32(target + 4, old_high | bit_high);
        }
        probe <<= 1;
        offset += 8;
    }
}

// Typed from 00c828f0
/// `bhkCollisionFilter::InitFlags`, no arguments: fills the part table with 0 (`_memset`,
/// 0x80 bytes), the layer table with 0xff (0x158 bytes) and the group table with 0 (0xac
/// bytes); applies [`INIT_BITS`]; clears each layer pair of [`PAIRS_BEFORE`] through
/// `00c827f0`; sets the pair (0x21, 0xb) by hand; clears the pairs of [`PAIRS_AFTER`]; gives
/// layer 0x22 the mask `0x1000_0004` through `SetMultiLayerCollision`; and stores 2, 3 and 4 in
/// the group table's words 13, 9 and 11.
pub fn bhk_collision_filter_init_flags(e: &mut Engine) {
    e.call(MEMSET, &args![PART_FLAGS, 0u32, 0x80u32]);
    e.call(MEMSET, &args![LAYER_FLAGS, 0xffu32, 0x158u32]);
    e.call(MEMSET, &args![LAYER_GROUPS, 0u32, 0xacu32]);
    for (address, keep, set) in INIT_BITS {
        let word = e.mem.u32(address);
        e.mem.set_u32(address, (word & keep) | set);
    }
    for (layer, other) in PAIRS_BEFORE {
        typed_call!(FAMILY, 0x00c8_27f0, fn_00c827f0(e, layer, other, 0));
    }
    let high_of_0x21 = e.mem.u32(LAYER_FLAGS + 8 * 0x21 + 4);
    let low_of_0xb = e.mem.u32(LAYER_FLAGS + 8 * 0xb);
    or_word(e, LAYER_FLAGS + 8 * 0x21, 0x800);
    or_word(e, LAYER_FLAGS + 8 * 0xb + 4, 2);
    e.mem.set_u32(LAYER_FLAGS + 8 * 0x21 + 4, high_of_0x21);
    e.mem.set_u32(LAYER_FLAGS + 8 * 0xb, low_of_0xb);
    for (layer, other) in PAIRS_AFTER {
        typed_call!(FAMILY, 0x00c8_27f0, fn_00c827f0(e, layer, other, 0));
    }
    typed_call!(
        FAMILY,
        0x00c8_2870,
        bhk_collision_filter_set_multi_layer_collision(e, 0x22, 0x1000_0004, 0)
    );
    e.mem.set_u32(LAYER_GROUPS + 4 * 13, 2);
    e.mem.set_u32(LAYER_GROUPS + 4 * 9, 3);
    e.mem.set_u32(LAYER_GROUPS + 4 * 11, 4);
}

// Typed from 00c84470
/// `bhkCollisionFilter::GetDebugColor`, cdecl `(filter, color)`: writes the three words of
/// the debug color of the filter's layer (`filter & 0x7f`, 1 to 31) to `color`: each is the
/// constant 0 or 1 or a `float` copied through `FLD`/`FSTP` (a signalling NaN comes out quiet),
/// the cases chosen by the exe's tables. Any other layer copies the three words at
/// `011a9b7c`. Answers `color`.
pub fn bhk_collision_filter_get_debug_color(e: &mut Engine, filter: u32, color: Ptr) -> Ptr {
    let layer = filter & 0x7f;
    let case = layer_case(layer);
    match debug_color_components(case) {
        Some(components) => {
            for (index, component) in components.into_iter().enumerate() {
                let bits = match component {
                    Component::Zero => 0.0f32.to_bits(),
                    Component::One => 1.0f32.to_bits(),
                    Component::Global(address) => x87_quiet_bits(e.mem.u32(address)),
                };
                e.mem.set_u32(color.addr() + 4 * index as u32, bits);
            }
        }
        None => {
            for index in 0..3 {
                let word = e.mem.u32(DEFAULT_DEBUG_COLOR + 4 * index);
                e.mem.set_u32(color.addr() + 4 * index, word);
            }
        }
    }
    color
}

// Typed from 00c84960
/// A filter vtable entry (unconfirmed identity; the PDB's longest `isCollisionEnabled`
/// overload has this shape), `(out, _, body_a, body_b, _, _, _, _)`: compares the filter
/// infos of the roots of the two bodies and stores the answer at `out`. Answers `out`.
pub fn fn_00c84960(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    _unused_0: u32,
    body_a: Ptr,
    body_b: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    let first_root = root_of(e, body_a.addr());
    let first = filter_info_of(e, first_root);
    let second_root = root_of(e, body_b.addr());
    let second = filter_info_of(e, second_root);
    answer(e, out, first, second)
}

// Typed from 00c849b0
/// `CFilter::GetViewerStrings`, `(strings)`: stores one viewer string per field of the filter
/// info word at `this`: `COLFILTER` with the word as `0x%08X`, `-GROUP` with the high half as
/// `0x%X`, `-LAYER` with the layer's name, `-LINK` with bit 15, then `-PART` (the part name for
/// the layers 8 and 0x1d, else the part number when bit 15 is set), `-NOCOL` with bit 14 and
/// `-SCALED` with bit 13.
pub fn c_filter_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let array = strings.addr();
    let info_of = |e: &Engine| e.mem.u32(this.addr());
    e.with_stack(0x80, |e, buffer| {
        let info = info_of(e);
        e.call(FORMAT, &args![buffer, 0x80u32, FORMAT_FILTER, info]);
        let text = e
            .call(VIEWER_STRING_OF_TEXT, &args![LABEL_FILTER, buffer])
            .u32();
        store_text(e, array, text);
        let group = u32::from(e.mem.u16(this.addr() + 2));
        e.call(FORMAT, &args![buffer, 0x80u32, FORMAT_GROUP, group]);
        let text = e
            .call(VIEWER_STRING_OF_TEXT, &args![LABEL_GROUP, buffer])
            .u32();
        store_text(e, array, text);
    });
    let info = info_of(e);
    let layer_name = e.mem.u32(LAYER_NAMES + 4 * (info & 0x7f));
    let mut slot = e
        .call(VIEWER_STRING_OF_TEXT, &args![LABEL_LAYER, layer_name])
        .u32();
    store_text(e, array, slot);
    let bit = (info_of(e) >> 0xf) & 1;
    slot = e
        .call(
            VIEWER_STRING_OF_BOOL,
            &args![LABEL_LINK, (slot & 0xffff_ff00) | bit],
        )
        .u32();
    store_text(e, array, slot);
    let info = info_of(e);
    let layer = info & 0x7f;
    let part = (info >> 8) & 0x1f;
    if layer == 8 || layer == 0x1d {
        let part_name = e.mem.u32(PART_NAMES + 4 * part);
        slot = e
            .call(VIEWER_STRING_OF_TEXT, &args![LABEL_PART, part_name])
            .u32();
        store_text(e, array, slot);
    } else if (info >> 0xf) & 1 != 0 {
        slot = e.call(VIEWER_STRING_OF_INT, &args![LABEL_PART, part]).u32();
        store_text(e, array, slot);
    }
    for (label, shift) in [(LABEL_NO_COLLISION, 0xe), (LABEL_SCALED, 0xd)] {
        let bit = (info_of(e) >> shift) & 1;
        slot = e
            .call(
                VIEWER_STRING_OF_BOOL,
                &args![label, (slot & 0xffff_ff00) | bit],
            )
            .u32();
        store_text(e, array, slot);
    }
}
