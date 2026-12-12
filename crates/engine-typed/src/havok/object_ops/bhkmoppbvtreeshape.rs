use super::enter_scope;
use super::increment_count;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const SHAPE_SIZE: u32 = 0x14;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_BV_TREE);
    increment_count(e, COUNT_BV_TREE);
    e.mem.set_u32(object, VTABLE_MOPP);
    increment_count(e, COUNT_MOPP);
}
const COUNT_BV_TREE: u32 = 0x0126_82cc;
const COUNT_MOPP: u32 = 0x0126_8654;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const VTABLE_BV_TREE: u32 = 0x0104_dbac;
const VTABLE_MOPP: u32 = 0x010c_a24c;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const ALLOCATE: u32 = 0x00aa_13e0;

const INFO_SIZE: u32 = 0x10;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const BV_TREE_GET_VIEWER_STRINGS: u32 = 0x00ca_5190;
const FORMAT: u32 = 0x0040_6d00;
const FORMAT_CODE: u32 = 0x010c_4430;
const NAME_CODE: u32 = 0x010c_a3e4;
const NAME_CODE_OFFSET: u32 = 0x010c_a3d4;
const POINT_FROM_VECTOR: u32 = 0x0045_8620;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const RTTI_MOPP: u32 = 0x0126_8658;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

const MOPP_BUILD_CODE: u32 = 0x00d5_4cd0;
const MOPP_CONFIG_INIT: u32 = 0x00d5_4de0;
const VTABLE_MOPP_CODE: u32 = 0x0102_e368;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cca1b0
pub fn bhk_mopp_bv_tree_shape_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![SHAPE_SIZE]).u32();
    let clone = if block == 0 {
        0
    } else {
        construct(e, block);
        block
    };
    e.vcall(this.addr(), 0xc4, &args![clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cca2a0
pub fn bhk_mopp_bv_tree_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let was_empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created, u8::from(was_empty));
    if was_empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, INFO_SIZE]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u32(block + 0xc, 1.0f32.to_bits());
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 8, 0);
        }
        let has_shape = e.mem.u32(me + 8) != 0;
        e.mem.set_u32(me + 0xc, block);
        if has_shape {
            typed_call!(
                FAMILY,
                0x00cc_9df0,
                crate::havok::shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_copy_cinfo(
                    e, this, block
                )
            );
        }
    }
    e.mem.set_u32(word, saved);
    e.mem.u32(me + 0xc)
}

// Typed from 00cca450
pub fn bhk_mopp_bv_tree_shape_post_init(e: &mut Engine, this: Ptr, info: u32) {
    let (word, saved) = enter_scope(e);
    let object = e.mem.u32(info + 8);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    typed_call!(
        FAMILY,
        0x00c8_76d0,
        crate::havok::object_ops::bhkserializable::bhk_serializable_post_init(e, this, info)
    );
    e.mem.set_u32(word, saved);
}

// Typed from 00cca570
pub fn bhk_mopp_bv_tree_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(BV_TREE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(RTTI_MOPP);
    let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
    push_viewer_string(e, strings, text);
    let shape = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let source = if shape != 0 {
        e.mem.u32(shape + 0x14)
    } else {
        0
    };
    let text = e.with_stack(0x20, |e, buffer| {
        e.call(FORMAT, &args![buffer, 0x20u32, FORMAT_CODE, source]);
        e.call(VIEWER_STRING_TEXT, &args![NAME_CODE, buffer]).u32()
    });
    push_viewer_string(e, strings, text);
    let text = e.with_stack(12, |e, point| {
        e.call(POINT_FROM_VECTOR, &args![point, source.wrapping_add(0x10)]);
        e.call(POINT_GET_VIEWER_STRING, &args![point, NAME_CODE_OFFSET])
            .u32()
    });
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}

// Typed from 00cca6f0
pub fn bhk_mopp_bv_tree_shape_init(e: &mut Engine, this: Ptr, info: u32) {
    let (word, saved) = enter_scope(e);
    let mut built = 0;
    if e.mem.u32(info + 8) == 0 {
        // The exe's frame (`AND ESP,0xfffffff0`, exception record, `SUB ESP,0x68`, four
        // pushes): 0x84 bytes up to the 16-byte boundary, the build settings at +0x34
        // (00cca767).
        built = e.with_stack(0x84 + 0x10, |e, raw| {
            let frame = ((raw.addr() + 4 + 0xf) & !0xf) - 4;
            let config = frame + 0x34;
            e.call(MOPP_CONFIG_INIT, &args![config]);
            let child = e.mem.u32(info + 4);
            if e.mem.u32(child + 0xc) == 0xe {
                e.mem.set_u8(config + 0x1e, 1);
            }
            let data = if child != 0 { child + 0x10 } else { 0 };
            e.call(MOPP_BUILD_CODE, &args![data, config, 0u32]).u32()
        });
    }
    let mut code = e.mem.u32(info + 8);
    if code == 0 {
        code = built;
    }
    let scale = e.mem.u32(info + 0xc);
    let inverse =
        crate::native::to_float(1.0f64 / f64::from(f32::from_bits(x87_quiet_bits(scale))));
    let factors = [scale, scale, scale, inverse.to_bits()];
    let mut lanes = [0u32; 4];
    for (lane, factor) in factors.iter().enumerate() {
        let value = f32::from_bits(
            e.mem
                .u32(code + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
        lanes[lane] = (value * f32::from_bits(*factor)).to_bits();
    }
    let block = allocate_sized(e, 0x30);
    let copy_high = e.mem.u32(code + 0x24);
    let copy_low = e.mem.u32(code + 0x20);
    e.mem.set_u32(block, VTABLE_MOPP_CODE);
    e.mem.set_u16(block + 6, 1);
    for (lane, value) in lanes.iter().enumerate() {
        e.mem.set_u32(
            block + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
    e.mem.set_u32(block + 0x24, copy_high);
    e.mem.set_u32(block + 0x20, copy_low);
    e.mem.set_u32(block + 0x28, copy_high | 0x8000_0000);
    e.mem.set_u8(block + 0x2c, 2);
    let object = allocate_sized(e, 0x50);
    let child = e.mem.u32(info + 4);
    let shape = typed_call!(FAMILY,0x00cc_9d00, crate::havok::shape_actions::bhkmoppbvtreeshape::constructs_the_scaled_shape_and_takes_a_reference(e, Ptr::new(object), child, block, code)).addr();
    e.call(REMOVE_REFERENCE, &args![block]);
    if built != 0 {
        e.call(REMOVE_REFERENCE, &args![built]);
    }
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}
