//! The differential test of every typed function of the `refr_3d` family
//! (`engine_typed::refr_3d`) against its translation.
//!
//! The world: a reference with a vtable whose slots answer words kept in the
//! reference, a base form with a type and flags, an extra list, a 3D node or
//! none, form flags, a position and a rotation. The globals are set up with a
//! player, TES, model loader, data handler, save/load object, and loading
//! object.
//!
//! What stands in: the memory-read callees (extra list, form type, parent
//! cell, 3D node, node parent), the Havok allocation and the
//! matrix/rotation constructors, the `NiObjectNET` methods, the animation and
//! biped functions, the process lists, the light-holder and extra-data
//! functions, and the various game-logic callees.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::refr_3d::{collision, detach, equip, queries, set_3d, REFR_3D};

/// The base address for vtable stand-in functions.
const VT_FN: u32 = 0x00ff_4000;

/// The control block where stand-in doubles answer from.
const CONTROL: u32 = 0x0300_0000;
/// The words the doubles answer, at fixed words of the control block.
const NODE_3D: u32 = CONTROL;
const PRIMITIVE: u32 = CONTROL + 4;
const BOUND: u32 = CONTROL + 8;
const NAME_STR: u32 = CONTROL + 0xc;
const LOADING_FLAG: u32 = CONTROL + 0x10;
const IS_INTERIOR: u32 = CONTROL + 0x14;
const WORLD_SPACE: u32 = CONTROL + 0x18;
const ROTATION_PTR: u32 = CONTROL + 0x1c;
const CLAMPED: u32 = CONTROL + 0x20;
const FORM_ID: u32 = CONTROL + 0x24;
const DATA_HANDLER_OK: u32 = CONTROL + 0x28;

/// Offsets in the reference where stand-in slots and the world builder keep
/// the answers they give.
const R_IS_ACTOR: u32 = 0x200;
const R_3D_NODE: u32 = 0x204;
const R_EXTRA_LIST: u32 = 0x208;
const R_NODE: u32 = 0x20c;
const R_POSITION: u32 = 0x210;
const R_ROTATION: u32 = 0x214;
const R_LIGHT_HOLDER: u32 = 0x218;
const R_SPELL_LIGHT_HOLDER: u32 = 0x21c;
const R_BIPED: u32 = 0x220;
const R_ANIMATION: u32 = 0x224;
const R_WORN: u32 = 0x228;
const R_HELD: u32 = 0x22c;
const R_DROPPER: u32 = 0x230;
const R_WORN_FORM: u32 = 0x234;
const R_FORM_KIND: u32 = 0x238;
const R_BASE_FORM: u32 = 0x23c;
const R_FLAG_21C: u32 = 0x240;
const R_EXTRA_LIGHT: u32 = 0x244;
const R_EXTRA_SPELL_LIGHT: u32 = 0x248;
const R_EXTRA_PRIMITIVE: u32 = 0x24c;
const R_EXTRA_TYPE_0F_POS: u32 = 0x250;
const R_EXTRA_TYPE_0F_ROT: u32 = 0x254;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A stand-in slot: the answer its object keeps at `AT`.
fn answer_of<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0].wrapping_add(AT)))
}

/// Registers all the stand-ins for the external callees our functions reach.
fn stand_ins(e: &mut Engine) {
    e.map(CONTROL, 0x2000);
    // Map the pages that hold the global pointers our functions read.
    for page in [
        0x0000_0000u32,
        0x0100_0000,
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0103_0000,
        0x010c_7000,
        0x011c_3000,
        0x011c_6000,
        0x011c_a000,
        0x011d_8000,
        0x011d_c000,
        0x011d_d000,
        0x011d_e000,
        0x011d_f000,
        0x011f_4000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }

    // Simple memory-read callees.
    // GET_EXTRA_LIST: returns the word at `refr + 0x44`.
    e.register(0x005d_43c0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
    // FORM_TYPE: returns the byte at `form + 4`.
    e.register(0x0040_1170, |e, a| ret(e.mem.u8(a[0] + 4) as u32));
    // GET_PARENT_CELL: returns the word at `refr + 0x40`.
    e.register(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    // GET_3D: returns the word at `refr + 0x64`.
    e.register(0x0043_fcd0, |e, a| ret(e.mem.u32(a[0] + 0x64)));
    // NODE_PARENT: returns the word at `node + 0x18`.
    e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));

    // No-op callees.
    e.register(0x00aa_1460, nothing); // NI_OPERATOR_DELETE
    e.register(0x0044_5570, nothing); // CANCEL_REFERENCE
    e.register(0x00a5_bca0, nothing); // NODE_ADD_EXTRA_DATA
    e.register(0x00a5_9c60, nothing); // NODE_UPDATE

    // Allocation callees.
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0].max(16)))); // NI_OPERATOR_NEW
    e.register(0x0056_d280, |e, a| ret(e.mem.alloc(a[0].max(16)))); // HAVOK_ALLOCATE

    // GET_PRIMITIVE: returns the word at `extra_list + 0x20`.
    e.register(0x0041_fbe0, |e, a| ret(e.mem.u32(a[0] + 0x20)));

    // GET_SCALE: returns 1.0 as f32 in ST0.
    e.register(0x0056_7400, |_, _| ret_f(1.0));

    // UPDATE_DATA_CONSTRUCTOR: zeroes out 4 words at the target.
    e.register(0x0043_d410, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        ret(a[0])
    });

    // MATRIX_CONSTRUCTOR: copies 12 words (3x3 matrix + 3-vector) from source to dest.
    e.register(0x0047_6a80, |e, a| {
        for i in 0..12 {
            e.mem.set_u32(a[0] + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        ret(a[0])
    });

    // QUATERNION_CONSTRUCTOR: zeroes out 4 words.
    e.register(0x0062_40d0, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        ret(a[0])
    });

    // CONVERT_VECTOR: copies 3 words (a NiPoint3) from source to dest.
    e.register(0x004a_3e00, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        ret(a[0])
    });

    // CONVERT_ROTATION: copies 4 words from source to dest.
    e.register(0x0056_1500, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        ret(a[0])
    });

    // NODE_GET_EXTRA_DATA: returns the bound pointer from CONTROL.
    e.register(0x00a5_bdd0, |e, _| ret(e.mem.u32(BOUND)));

    // MATRIX_FROM_EULER / MATRIX_TO_EULER: answer 0 (identity).
    e.register(0x00a5_9540, |_, _| ret(0));
    e.register(0x00a5_92c0, |_, _| ret(0));

    // 0x0050_ea90: name string getter (returns pointer from CONTROL).
    e.register(0x0050_ea90, |e, _| ret(e.mem.u32(NAME_STR)));

    // 0x0065_8930: array count (returns 0 for test simplicity).
    e.register(0x0065_8930, |_, _| ret(0));
    // 0x004d_ffa0: array clear (no-op).
    e.register(0x004d_ffa0, nothing);

    // 0x0041_de00: extra data list's dropper (returns word at extra_list + 0x30).
    e.register(0x0041_de00, |e, a| ret(e.mem.u32(a[0] + 0x30)));
    // 0x0041_e0d0: extra data list's add (no-op).
    e.register(0x0041_e0d0, nothing);

    // 0x0047_7ba0: IsDead on the reference (returns 0 = not dead).
    e.register(0x0047_7ba0, |_, _| ret(0));

    // 0x0043_9ef0: compute vector difference (dest = b - a).
    e.register(0x0043_9ef0, |e, a| {
        for i in 0..3 {
            let bv = e.mem.u32(a[1] + 4 * i) as i32;
            let av = e.mem.u32(a[2] + 4 * i) as i32;
            e.mem.set_u32(a[1] + 4 * i, (bv - av) as u32);
        }
        Ret::default()
    });
    // 0x0045_7990: distance (returns sqrt of sum of squares, approximated).
    e.register(0x0045_7990, |e, a| {
        let x = e.mem.u32(a[0]) as i32;
        let y = e.mem.u32(a[0] + 4) as i32;
        let z = e.mem.u32(a[0] + 8) as i32;
        let dist = (x * x + y * y + z * z) as f64;
        ret_f(dist.sqrt())
    });

    // 0x0044_0da0 and 0x0044_0d80 are leaf family members; no stand-in needed.

    // 0x0042_5fd0: is interior cell (answers from CONTROL).
    e.register(0x0042_5fd0, |e, _| ret(e.mem.u32(IS_INTERIOR)));
    // 0x0054_ddd0: get world space of cell (answers from CONTROL).
    e.register(0x0054_ddd0, |e, _| ret(e.mem.u32(WORLD_SPACE)));
    // 0x0057_5d70: get world space of reference (answers from CONTROL).
    e.register(0x0057_5d70, |e, _| ret(e.mem.u32(WORLD_SPACE)));

    // 0x0043_0830: get rotation pointer (answers from CONTROL).
    e.register(0x0043_0830, |e, _| ret(e.mem.u32(ROTATION_PTR)));
    // 0x004b_1480: clamp angle (returns the input unchanged for simplicity).
    e.register(0x004b_1480, |_, a| {
        let val = f32::from_bits(a[0]);
        ret_f(val as f64)
    });
    // 0x004a_0c90: matrix rotate (no-op for test).
    e.register(0x004a_0c90, nothing);
    // 0x004b_4500: rotate point by matrix (no-op for test).
    e.register(0x004b_4500, |_, a| ret(a[2]));
    // 0x004a_0c10: normalize vector (no-op for test).
    e.register(0x004a_0c10, nothing);

    // 0x0055_d520: name getter (answers from CONTROL).
    e.register(0x0055_d520, |e, _| ret(e.mem.u32(NAME_STR)));
    // 0x00ec_7750: string compare (returns 1 = not equal).
    e.register(0x00ec_7750, |_, _| ret(1));
    // 0x005b_5e40: error handler (no-op).
    e.register(0x005b_5e40, nothing);

    // 0x0042_ce10: loading flag test (answers from CONTROL).
    e.register(0x0042_ce10, |e, _| ret(e.mem.u32(LOADING_FLAG)));

    // 0x0095_0b00: biped getter (answers from R_BIPED of the reference).
    e.register(0x0095_0b00, |e, a| ret(e.mem.u32(a[0] + R_BIPED)));
    // 0x004b_d820: slots getter (returns 0).
    e.register(0x004b_d820, |_, _| ret(0));
    // 0x004b_d8d0: effect check (returns false).
    e.register(0x004b_d8d0, |_, _| ret(0));
    // 0x004a_b750: biped attach (no-op).
    e.register(0x004a_b750, nothing);
    // 0x004a_d010: item test (returns 0).
    e.register(0x004a_d010, |_, _| ret(0));
    // 0x004a_d030: item test (returns 0).
    e.register(0x004a_d030, |_, _| ret(0));
    // 0x0050_4e60: hook getter (returns 0).
    e.register(0x0050_4e60, |_, _| ret(0));
    // 0x0070_9c20: something (no-op).
    e.register(0x0070_9c20, nothing);
    // 0x0049_6940: animation test (returns 0).
    e.register(0x0049_6940, |_, _| ret(0));
    // 0x0049_4710: animation group test (returns false).
    e.register(0x0049_4710, |_, _| ret(0));
    // 0x005f_2370: animation group getter (returns 0 in AX).
    e.register(0x005f_2370, |_, _| ret(0));
    // 0x0044_7330: model loader queue (returns 0).
    e.register(0x0044_7330, |_, _| ret(0));
    // 0x0049_0400: animation add (no-op).
    e.register(0x0049_0400, nothing);
    // 0x004a_eed0: item attach (no-op).
    e.register(0x004a_eed0, nothing);
    // 0x008a_16d0: drawn state (returns 0).
    e.register(0x008a_16d0, |_, _| ret(0));
    // 0x0046_e8c0: item test (returns false).
    e.register(0x0046_e8c0, |_, _| ret(0));
    // 0x008b_0b00: actor state (no-op).
    e.register(0x008b_0b00, nothing);
    // 0x008b_0bd0: actor state (no-op).
    e.register(0x008b_0bd0, nothing);
    // 0x008c_4640: actor state (no-op).
    e.register(0x008c_4640, nothing);
    // 0x0089_1190: actor state (no-op).
    e.register(0x0089_1190, nothing);
    // 0x0047_5020: list getter (returns 0).
    e.register(0x0047_5020, |_, _| ret(0));

    // 0x008b_bc10: player state test (returns false).
    e.register(0x008b_bc10, |_, _| ret(0));
    // 0x008b_b650: player state set (no-op).
    e.register(0x008b_b650, nothing);
    // 0x009c_8950: something (no-op).
    e.register(0x009c_8950, nothing);
    // 0x004a_b5b0: biped release (no-op).
    e.register(0x004a_b5b0, nothing);
    // 0x0070_9c40: something (no-op).
    e.register(0x0070_9c40, nothing);
    // 0x0070_9ca0: something (no-op).
    e.register(0x0070_9ca0, nothing);
    // 0x004a_ae30: node child getter (returns 0).
    e.register(0x004a_ae30, |_, _| ret(0));

    // 0x0045_0b80: scene getter (returns 0 for test simplicity).
    e.register(0x0045_0b80, |_, _| ret(0));
    // 0x00b5_b1c0: scene remove (no-op).
    e.register(0x00b5_b1c0, nothing);
    // 0x00b5_c940: scene add (no-op).
    e.register(0x00b5_c940, nothing);
    // 0x00b5_eed0: scene remove (no-op).
    e.register(0x00b5_eed0, nothing);

    // 0x0041_8250: extra list's light holder (answers from CONTROL).
    e.register(0x0041_8250, |e, a| ret(e.mem.u32(a[0] + 0x28)));
    // 0x0041_8280: extra list's spell effect light (answers from CONTROL).
    e.register(0x0041_8280, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
    // 0x0041_8e30: extra list's light setter (no-op).
    e.register(0x0041_8e30, nothing);
    // 0x0041_8f60: extra list's light setter (no-op).
    e.register(0x0041_8f60, nothing);
    // 0x0041_ae50: extra list's spell light clear (no-op).
    e.register(0x0041_ae50, nothing);
    // 0x0041_ae30: extra list's light clear (no-op).
    e.register(0x0041_ae30, nothing);

    // 0x0040_1000: heap allocation (returns allocated block).
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(16))));
    // 0x0063_3c90: 8-byte holder constructor (no-op).
    e.register(0x0063_3c90, nothing);
    // 0x0066_b0d0: holder value setter (no-op).
    e.register(0x0066_b0d0, nothing);

    // 0x0041_b080: read NiPoint3 at +0x18 of extra data type 0xf.
    e.register(0x0041_b080, |e, a| {
        let src = e.mem.u32(a[0] + R_EXTRA_TYPE_0F_POS);
        for i in 0..3 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(src + 4 * i));
        }
        Ret::default()
    });
    // 0x0041_b0d0: read NiPoint3 at +0xc of extra data type 0xf.
    e.register(0x0041_b0d0, |e, a| {
        let src = e.mem.u32(a[0] + R_EXTRA_TYPE_0F_ROT);
        for i in 0..3 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(src + 4 * i));
        }
        Ret::default()
    });
    // 0x0041_b180: store position in extra data type 0xf (no-op).
    e.register(0x0041_b180, nothing);
    // 0x0041_b120: store rotation in extra data type 0xf (no-op).
    e.register(0x0041_b120, nothing);

    // 0x0040_4eb0: guard constructor (no-op).
    e.register(0x0040_4eb0, nothing);
    // 0x0040_4ee0: guard destructor (no-op).
    e.register(0x0040_4ee0, nothing);
    // 0x0043_9090: compare position with zero vector (returns false).
    e.register(0x0043_9090, |_, _| ret(0));

    // 0x0046_9860: data handler's form-id test (answers from CONTROL).
    e.register(0x0046_9860, |e, _| ret(e.mem.u32(DATA_HANDLER_OK)));
    // 0x0044_4ed0: form type 0x20 test (returns false).
    e.register(0x0044_4ed0, |_, _| ret(0));

    // 0x004c_8c10: changes entry getter (returns 0).
    e.register(0x004c_8c10, |_, _| ret(0));
    // 0x0044_59e0: changes entry delete (no-op).
    e.register(0x0044_59e0, nothing);

    // 0x0050_f5a0: effect release (no-op).
    e.register(0x0050_f5a0, nothing);
    // 0x0048_73d0: health getter (returns 1.0).
    e.register(0x0048_73d0, |_, _| ret_f(1.0));
    // 0x0042_26e0: data handler test (returns false).
    e.register(0x0042_26e0, |_, _| ret(0));
    // 0x0047_c850: save/load test (returns false).
    e.register(0x0047_c850, |_, _| ret(0));
    // 0x0041_8520: extra list's changes (returns 0).
    e.register(0x0041_8520, |_, _| ret(0));
    // 0x0041_f810: extra list's lit-water (returns 0).
    e.register(0x0041_f810, |_, _| ret(0));
    // 0x0050_dd90: base light shadow test (returns 1).
    e.register(0x0050_dd90, |_, _| ret(1));
    // 0x0050_de20: light merge (no-op).
    e.register(0x0050_de20, nothing);
    // 0x0045_0f90: light flag setter (no-op).
    e.register(0x0045_0f90, nothing);
    // 0x0045_3470: held test (returns 0).
    e.register(0x0045_3470, |_, _| ret(0));
    // 0x0045_a5e0: model loader path (no-op).
    e.register(0x0045_a5e0, nothing);
    // 0x0041_3f40: item text getter (returns 0).
    e.register(0x0041_3f40, |_, _| ret(0));
    // 0x0043_b1b0: text length getter (returns 0).
    e.register(0x0043_b1b0, |_, _| ret(0));
    // 0x0040_8b20: string compare (returns 0 = equal).
    e.register(0x0040_8b20, |_, _| ret(0));
    // 0x0043_b480: list count (returns 0).
    e.register(0x0043_b480, |_, _| ret(0));
    // 0x0043_b4a0: list item getter (returns 0).
    e.register(0x0043_b4a0, |_, _| ret(0));

    // Stand-ins for function pointers that the translation reads from memory
    // but that are not registered as real functions.
    e.register(0x0000_0000, nothing);
    e.register(0x0000_00ee, nothing);
    e.register(0x00fd_f044, nothing);
    e.register(0x00fd_f1c0, nothing);
    e.register(0x00fd_f1c4, nothing);

    // Vtable stand-in slots.
    e.register(VT_FN + 0xa0, |_, _| ret(0)); // base form's vcall at 0xa0
    e.register(VT_FN + 0x100, answer_of::<R_IS_ACTOR>);
    e.register(VT_FN + 0x1d0, answer_of::<R_NODE>);
    e.register(VT_FN + 0x1e4, answer_of::<R_ANIMATION>);
    e.register(VT_FN + 0x1e8, answer_of::<R_BIPED>);
    e.register(VT_FN + 0x1f4, answer_of::<R_POSITION>);
    e.register(VT_FN + 0x240, nothing); // actor steps
    e.register(VT_FN + 0xc4, nothing);
    e.register(VT_FN + 0xc8, nothing);
    e.register(VT_FN + 0x1c4, nothing);
    e.register(VT_FN + 0x1cc, nothing);
    e.register(VT_FN + 0x21c, |e, a| {
        ret(e.mem.u8(a[0].wrapping_add(R_FLAG_21C)) as u32)
    });
}

/// A linear congruential generator for the seed.
struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

/// Creates a base form with the given type and flags.
fn base_form(e: &mut Engine, kind: u8, flags: u32) -> u32 {
    let form = e.mem.alloc(0x50);
    let vt = e.mem.alloc(0x100);
    e.mem.set_u32(vt + 0xa0, VT_FN + 0xa0);
    e.mem.set_u32(form, vt);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(form + 0x48, flags);
    form
}

/// Creates a reference from the draw.
fn reference(e: &mut Engine, d: &mut Draw) -> u32 {
    let r = e.mem.alloc(0x300);

    // Vtable: all slots point to stand-ins.
    let vt = e.mem.alloc(0x300);
    for slot in [
        0xc4u32, 0xc8, 0x100, 0x1c4, 0x1d0, 0x1e4, 0x1e8, 0x1f4, 0x21c,
    ] {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    e.mem.set_u32(r, vt);

    // Base form.
    let kind = [0x3a, 0x3d, 0x40, 0x69, 0x23, 0x1e][d.next(6) as usize];
    let flags = [0u32, 0, 0x800, 0x20, 0x4000_0000][d.next(5) as usize];
    let base = if d.next(3) == 0 {
        0
    } else {
        base_form(e, kind, flags)
    };
    e.mem.set_u32(r + 0x20, base);

    // Form flags on the reference.
    e.mem
        .set_u32(r + 0x8, [0u32, 0, 0x800, 0x20][d.next(4) as usize]);

    // Extra list.
    let extra = e.mem.alloc(0x40);
    let primitive = if d.next(3) == 0 { 0 } else { e.mem.alloc(0x20) };
    e.mem.set_u32(extra + 0x20, primitive);
    let extra_light = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(extra + 0x28, extra_light);
    let extra_spell_light = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(extra + 0x2c, extra_spell_light);
    let dropper = if d.next(4) == 0 { 0 } else { r };
    e.mem.set_u32(extra + 0x30, dropper);
    e.mem.set_u32(r + 0x44, extra);

    // 3D node.
    let has_3d = d.next(3) != 0;
    let node = if has_3d { e.mem.alloc(0x40) } else { 0 };
    if node != 0 {
        e.mem.set_u32(node + 0x18, r); // parent
    }
    e.mem.set_u32(r + 0x64, node);

    // Position (at +0x30).
    let position = e.mem.alloc(0xc);
    for i in 0..3 {
        e.mem.set_u32(position + 4 * i, d.next(0x100));
    }

    // Rotation (3 words).
    let rotation = e.mem.alloc(0xc);
    for i in 0..3 {
        e.mem.set_u32(rotation + 4 * i, d.next(0x100));
    }

    // Stand-in answer slots.
    e.mem.set_u32(r + R_IS_ACTOR, d.next(3) / 2);
    e.mem.set_u32(r + R_3D_NODE, node);
    e.mem.set_u32(r + R_EXTRA_LIST, extra);
    e.mem.set_u32(r + R_NODE, node);
    e.mem.set_u32(r + R_POSITION, position);
    e.mem.set_u32(r + R_ROTATION, rotation);
    let light_holder = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(r + R_LIGHT_HOLDER, light_holder);
    let spell_light_holder = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(r + R_SPELL_LIGHT_HOLDER, spell_light_holder);
    let biped = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x40) };
    e.mem.set_u32(r + R_BIPED, biped);
    let animation = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x40) };
    e.mem.set_u32(r + R_ANIMATION, animation);
    let worn = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(r + R_WORN, worn);
    let held = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(r + R_HELD, held);
    e.mem.set_u32(r + R_DROPPER, dropper);
    let worn_form = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x50) };
    e.mem.set_u32(r + R_WORN_FORM, worn_form);
    e.mem.set_u32(r + R_FORM_KIND, kind as u32);
    e.mem.set_u32(r + R_BASE_FORM, base);
    e.mem.set_u32(r + R_FLAG_21C, d.next(2));
    let extra_light2 = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(r + R_EXTRA_LIGHT, extra_light2);
    let extra_spell_light2 = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x10) };
    e.mem.set_u32(r + R_EXTRA_SPELL_LIGHT, extra_spell_light2);
    e.mem.set_u32(r + R_EXTRA_PRIMITIVE, primitive);
    let pos_block = e.mem.alloc(0xc);
    for i in 0..3 {
        e.mem.set_u32(pos_block + 4 * i, d.next(0x100));
    }
    e.mem.set_u32(r + R_EXTRA_TYPE_0F_POS, pos_block);
    let rot_block = e.mem.alloc(0xc);
    for i in 0..3 {
        e.mem.set_u32(rot_block + 4 * i, d.next(0x100));
    }
    e.mem.set_u32(r + R_EXTRA_TYPE_0F_ROT, rot_block);

    // The reference's own words that the simple-read callees use.
    e.mem.set_u32(r + 0x40, 0); // parent cell (no cell for test)

    // The bytes at +0x64f and +0x64d for fn_005721e0.
    e.mem.set_u8(r + 0x64f, (d.next(2)) as u8);
    e.mem.set_u8(r + 0x64d, (d.next(2)) as u8);

    r
}

/// Sets up the globals for the world.
fn setup_globals(e: &mut Engine, d: &mut Draw) {
    let player = if d.next(3) == 0 {
        0
    } else {
        e.mem.alloc(0x300)
    };
    let tes = e.mem.alloc(0x10);
    let model_loader = e.mem.alloc(0x20);
    let data_handler = e.mem.alloc(0x10);
    let save_load = e.mem.alloc(0x10);
    let loading = e.mem.alloc(0x10);

    e.set_global(0x011d_ea3c, player); // GLOBAL_PLAYER
    e.set_global(0x011d_ea10, tes); // GLOBAL_TES
    e.set_global(0x011c_3b3c, model_loader); // GLOBAL_MODEL_LOADER
    e.set_global(0x011c_3f2c, data_handler); // GLOBAL_DATA_HANDLER
    e.set_global(0x011d_e45c, save_load); // GLOBAL_SAVE_LOAD
    e.set_global(0x011d_df38, loading); // GLOBAL_LOADING_OBJECT
    let room_marker = base_form(e, 0x20, 0);
    let portal_marker = base_form(e, 0x20, 0);
    let multibound_marker = base_form(e, 0x20, 0);
    e.set_global(0x011c_a238, room_marker); // GLOBAL_ROOM_MARKER_BASE
    e.set_global(0x011c_a23c, portal_marker); // GLOBAL_PORTAL_MARKER_BASE
    e.set_global(0x011c_a234, multibound_marker); // GLOBAL_MULTIBOUND_BASE

    // The zero vector at 0x011f_426c.
    let zero_vec = e.mem.alloc(0xc);
    e.mem.set_u32(zero_vec, 0);
    e.mem.set_u32(zero_vec + 4, 0);
    e.mem.set_u32(zero_vec + 8, 0);
    e.set_global(0x011f_426c, zero_vec);

    // Scratch vectors.
    let scratch_min = e.mem.alloc(0xc);
    let scratch_max = e.mem.alloc(0xc);
    e.set_global(0x011c_a3b8, scratch_min);
    e.set_global(0x011c_a3d4, scratch_max);

    // The far-away distance at 0x0101_6970.
    e.set_global(0x0101_6970, 0x7f80_0000u32); // f32::INFINITY
                                               // The zero-f64 at 0x0101_2060.
    e.set_global(0x0101_2060, 0u32);

    // Control block answers.
    e.mem.set_u32(NODE_3D, 0);
    e.mem.set_u32(PRIMITIVE, 0);
    e.mem.set_u32(BOUND, 0);
    e.mem.set_u32(NAME_STR, 0);
    e.mem.set_u32(LOADING_FLAG, 0);
    e.mem.set_u32(IS_INTERIOR, 0);
    e.mem.set_u32(WORLD_SPACE, 0);
    e.mem.set_u32(ROTATION_PTR, 0);
    e.mem.set_u32(CLAMPED, 0);
    e.mem.set_u32(FORM_ID, 0);
    e.mem.set_u32(DATA_HANDLER_OK, 0);
}

/// The world of a seed: stand-ins + globals + one reference.
fn world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1);
    setup_globals(e, &mut d);
    reference(e, &mut d)
}

const SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

// ── collision.rs tests ──────────────────────────────────────────────────────

#[test]
fn collision_fn_0056ea40() {
    Diff::new(entry!(0x0056_ea40, collision::fn_0056ea40(Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_bhk_sphere_shape_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0056_ea60,
        collision::bhk_sphere_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        vec![r, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_fn_0056ea90() {
    Diff::new(entry!(0x0056_ea90, collision::fn_0056ea90(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056eab0() {
    Diff::new(entry!(0x0056_eab0, collision::fn_0056eab0(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056f0f0() {
    Diff::new(entry!(0x0056_f0f0, collision::fn_0056f0f0(Ptr, u32)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2, 0x10, 0x100])])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056f110() {
    Diff::new(entry!(0x0056_f110, collision::fn_0056f110(Ptr, u32)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2, 0x10, 0x100])])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056f140() {
    Diff::new(entry!(0x0056_f140, collision::fn_0056f140(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056f690() {
    Diff::new(entry!(0x0056_f690, collision::fn_0056f690(Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056f6b0() {
    Diff::new(entry!(0x0056_f6b0, collision::fn_0056f6b0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056f700() {
    Diff::new(entry!(0x0056_f700, collision::fn_0056f700(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn collision_tes_object_refr_find_reference_for_3d() {
    Diff::new(entry!(
        0x0056_f930,
        collision::tes_object_refr_find_reference_for_3d(u32) -> u32
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_tes_object_refr_get_orientation() {
    Diff::new(entry!(
        0x0056_fa00,
        collision::tes_object_refr_get_orientation(Ptr, Ptr) -> Ptr
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let out = e.mem.alloc(0xc);
        vec![r, out]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_tes_object_refr_set_orientation() {
    Diff::new(entry!(
        0x0056_fa90,
        collision::tes_object_refr_set_orientation(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
        )
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let mut d = Draw(case.word(0).wrapping_add(1));
        vec![
            r,
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
            d.next(0x100),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_tes_object_refr_multiple_matrix_by_race() {
    Diff::new(entry!(
        0x0056_fac0,
        collision::tes_object_refr_multiple_matrix_by_race(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let a = e.mem.alloc(0x30);
        let b = e.mem.alloc(0x30);
        vec![r, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_fn_0056fb10() {
    Diff::new(entry!(0x0056_fb10, collision::fn_0056fb10(Ptr, Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let r = world(e, case.word(0));
            let out = e.mem.alloc(0xc);
            vec![r, out]
        })
        .run()
        .assert_same();
}

#[test]
fn collision_fn_0056fba0() {
    Diff::new(entry!(0x0056_fba0, collision::fn_0056fba0(Ptr, Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let r = world(e, case.word(0));
            let out = e.mem.alloc(0xc);
            vec![r, out]
        })
        .run()
        .assert_same();
}

#[test]
fn collision_tes_object_refr_get_bound_max() {
    Diff::new(entry!(
        0x0056_fc30,
        collision::tes_object_refr_get_bound_max(Ptr, u32) -> Ptr
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let out = e.mem.alloc(0xc);
        vec![r, out, case.word(1)]
    })
    .run()
    .assert_same();
}

// ── detach.rs test ──────────────────────────────────────────────────────────

#[test]
fn detach_fn_0056fcb0() {
    Diff::new(entry!(0x0056_fcb0, detach::fn_0056fcb0(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[0x0057_2220, 0x0057_2160, 0x0057_15d0, 0x0057_1b50])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

// ── set_3d.rs tests ─────────────────────────────────────────────────────────

#[test]
fn set_3d_tes_object_refr_set_3d() {
    Diff::new(entry!(
        0x0057_02e0,
        set_3d::tes_object_refr_set_3d(Ptr, u32, bool)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let node = e.mem.alloc(0x40);
        vec![r, node, u32::from(case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_3d_fn_00570ea0() {
    Diff::new(entry!(0x0057_0ea0, set_3d::fn_00570ea0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00570ec0() {
    Diff::new(entry!(0x0057_0ec0, set_3d::fn_00570ec0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00570ee0() {
    Diff::new(entry!(0x0057_0ee0, set_3d::fn_00570ee0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00570f00() {
    Diff::new(entry!(0x0057_0f00, set_3d::fn_00570f00(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00570f40() {
    Diff::new(entry!(0x0057_0f40, set_3d::fn_00570f40(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00570f60() {
    Diff::new(entry!(0x0057_0f60, set_3d::fn_00570f60() -> u32))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let _r = world(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00570f70() {
    Diff::new(entry!(0x0057_0f70, set_3d::fn_00570f70(Ptr, u32)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn set_3d_tes_object_refr_set_3d_very_simple() {
    Diff::new(entry!(
        0x0057_1080,
        set_3d::tes_object_refr_set_3d_very_simple(Ptr, u32)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let node = e.mem.alloc(0x40);
        vec![r, node]
    })
    .run()
    .assert_same();
}

#[test]
fn set_3d_fn_005710c0() {
    Diff::new(entry!(0x0057_10c0, set_3d::fn_005710c0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00571530() {
    Diff::new(entry!(0x0057_1530, set_3d::fn_00571530(Ptr, u32, u32) -> u32))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1), case.word(2)])
        .run()
        .assert_same();
}

#[test]
fn set_3d_fn_00571550() {
    Diff::new(entry!(0x0057_1550, set_3d::fn_00571550() -> u32))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let _r = world(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_3d_tes_object_refr_clear_interpolators() {
    Diff::new(entry!(
        0x0057_1560,
        set_3d::tes_object_refr_clear_interpolators(Ptr)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn set_3d_tes_object_refr_get_model() {
    Diff::new(entry!(
        0x0057_15d0,
        set_3d::tes_object_refr_get_model(Ptr) -> u32
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[0x0057_2220, 0x0057_2160, 0x0056_fcb0, 0x0057_1b50])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn set_3d_tes_object_refr_get_model_bound_size() {
    Diff::new(entry!(
        0x0057_1600,
        set_3d::tes_object_refr_get_model_bound_size(Ptr) -> f32
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn set_3d_tes_object_refr_get_tes_model() {
    Diff::new(entry!(
        0x0057_1630,
        set_3d::tes_object_refr_get_tes_model(Ptr) -> u32
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

// ── equip.rs tests ──────────────────────────────────────────────────────────

#[test]
fn equip_fn_00571760() {
    Diff::new(entry!(0x0057_1760, equip::fn_00571760(Ptr, u32)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn equip_tes_object_refr_remove_weapon() {
    Diff::new(entry!(
        0x0057_1b50,
        equip::tes_object_refr_remove_weapon(Ptr)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[0x0057_2160, 0x0057_15d0, 0x0056_fcb0])
    .translation_calls_plainly(&[0x0057_2220])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

// ── queries.rs tests ────────────────────────────────────────────────────────

#[test]
fn queries_fn_00572160() {
    Diff::new(entry!(0x0057_2160, queries::fn_00572160(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[0x0057_2220, 0x0057_15d0, 0x0056_fcb0, 0x0057_1b50])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_005721e0() {
    Diff::new(entry!(0x0057_21e0, queries::fn_005721e0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_00572220() {
    Diff::new(entry!(0x0057_2220, queries::fn_00572220(u8)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[0x0057_2160, 0x0057_15d0, 0x0056_fcb0, 0x0057_1b50])
        .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, case| {
            let _r = world(e, 0);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn queries_tes_object_refr_mark_as_picked_up() {
    Diff::new(entry!(
        0x0057_2230,
        queries::tes_object_refr_mark_as_picked_up(Ptr)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn queries_tes_object_refr_mark_as_deleted() {
    Diff::new(entry!(
        0x0057_2270,
        queries::tes_object_refr_mark_as_deleted(Ptr)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn queries_tes_object_refr_is_dead() {
    Diff::new(entry!(
        0x0057_22c0,
        queries::tes_object_refr_is_dead(Ptr, u32) -> bool
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn queries_fn_00572380() {
    Diff::new(entry!(0x0057_2380, queries::fn_00572380(Ptr, u32) -> f32))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let r = world(e, case.word(0));
            let position = e.mem.alloc(0xc);
            for i in 0..3 {
                e.mem
                    .set_u32(position + 4 * i, case.word(0).wrapping_add(i));
            }
            vec![r, position]
        })
        .run()
        .assert_same();
}

#[test]
fn queries_tes_object_refr_get_distance_from_reference() {
    Diff::new(entry!(
        0x0057_23b0,
        queries::tes_object_refr_get_distance_from_reference(Ptr, Ptr, u8, u8) -> f32
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let other = world(e, case.word(0).wrapping_add(100));
        vec![r, other, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn queries_tes_object_refr_get_delta_for_angle() {
    Diff::new(entry!(
        0x0057_2500,
        queries::tes_object_refr_get_delta_for_angle(Ptr, Ptr, f32) -> Ptr
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let out = e.mem.alloc(0xc);
        let angle = f32::from_bits(case.word(0));
        vec![r, out, angle.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn queries_fn_005725b0() {
    Diff::new(entry!(0x0057_25b0, queries::fn_005725b0(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_005725f0() {
    Diff::new(entry!(0x0057_25f0, queries::fn_005725f0(Ptr) -> u32))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_005726c0() {
    Diff::new(entry!(0x0057_26c0, queries::fn_005726c0(Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_00572610() {
    Diff::new(entry!(0x0057_2610, queries::fn_00572610(Ptr, u32)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn queries_tes_object_refr_set_light() {
    Diff::new(entry!(
        0x0057_26e0,
        queries::tes_object_refr_set_light(Ptr, u32, u8)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let node = e.mem.alloc(0x40);
        vec![r, node, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn queries_tes_object_refr_get_spell_effect_light() {
    Diff::new(entry!(
        0x0057_2750,
        queries::tes_object_refr_get_spell_effect_light(Ptr) -> u32
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn queries_fn_00572770() {
    Diff::new(entry!(0x0057_2770, queries::fn_00572770(Ptr, u32)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_00572820() {
    Diff::new(entry!(0x0057_2820, queries::fn_00572820(Ptr)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn queries_fn_005728c0() {
    Diff::new(entry!(0x0057_28c0, queries::fn_005728c0(Ptr, u8)))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS), Input::Flag])
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn queries_tes_object_refr_remove_light() {
    Diff::new(entry!(
        0x0057_29e0,
        queries::tes_object_refr_remove_light(Ptr, u8)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn queries_tes_object_refr_kill_light() {
    Diff::new(entry!(
        0x0057_2a50,
        queries::tes_object_refr_kill_light(Ptr, u8)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn queries_fn_00572b00() {
    Diff::new(entry!(0x0057_2b00, queries::fn_00572b00(Ptr, Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let r = world(e, case.word(0));
            let out = e.mem.alloc(0xc);
            vec![r, out]
        })
        .run()
        .assert_same();
}

#[test]
fn queries_fn_00572b30() {
    Diff::new(entry!(0x0057_2b30, queries::fn_00572b30(Ptr, Ptr) -> Ptr))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            let r = world(e, case.word(0));
            let out = e.mem.alloc(0xc);
            vec![r, out]
        })
        .run()
        .assert_same();
}

#[test]
fn queries_fn_00572b60() {
    Diff::new(entry!(
        0x0057_2b60,
        queries::fn_00572b60(Ptr, u32, u32, u32)
    ))
    .family(&REFR_3D)
    .family(&leaf::LEAVES)
    .ignore_calls(&[
        0x0057_2220,
        0x0057_2160,
        0x0057_15d0,
        0x0056_fcb0,
        0x0057_1b50,
    ])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        let r = world(e, case.word(0));
        let mut d = Draw(case.word(0).wrapping_add(1));
        vec![r, d.next(0x100), d.next(0x100), d.next(0x100)]
    })
    .run()
    .assert_same();
}

#[test]
fn queries_fn_00572c80() {
    Diff::new(entry!(0x0057_2c80, queries::fn_00572c80(Ptr) -> bool))
        .family(&REFR_3D)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0057_2220,
            0x0057_2160,
            0x0057_15d0,
            0x0056_fcb0,
            0x0057_1b50,
        ])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}
