use super::{increment_count, stream_transfer};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BV_TREE_DESTRUCT: u32 = 0x00ca_4da0;
const COUNT_MOPP: u32 = 0x0126_8654;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const VTABLE_MOPP: u32 = 0x010c_a24c;
const BV_TREE_LINK_OBJECT: u32 = 0x00ca_4f00;
const BV_TREE_REGISTER_STREAMABLES: u32 = 0x00ca_4f40;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const VTABLE_SCALED_MOPP: u32 = 0x010c_a330;
const SHAPE_SIZE: u32 = 0x14;
const SIZED_DELETE: u32 = 0x00aa_1460;
const BV_TREE_COPY_CINFO: u32 = 0x00ca_4e10;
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
const COUNT_SHAPE: u32 = 0x0126_80f8;
const VTABLE_BV_TREE: u32 = 0x0104_dbac;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const ALLOCATE: u32 = 0x00aa_13e0;

const BV_TREE_COPY_MEMBERS: u32 = 0x00ca_4e50;
const MESSAGE_SINK: u32 = 0x0126_8360;
const OSTREAM_APPEND: u32 = 0x00cc_01c0;
const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
const SERIALIZABLE_LOAD_CINFO: u32 = 0x00c8_7710;
const TEXT_FILE: u32 = 0x010c_784c;
const TEXT_OLD_SHAPE: u32 = 0x010c_a3ac;
const TEXT_RE_EXPORT: u32 = 0x010c_7878;
const TEXT_SOURCE: u32 = 0x010c_a368;
const TEXT_UNNAMED: u32 = 0x010b_dd3c;

const BV_TREE_SAVE_BINARY: u32 = 0x00ca_4f80;
// Typed from 00cc9c60
pub fn bhk_mopp_bv_tree_shape_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_MOPP);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(COUNT_MOPP);
    e.mem.set_u32(COUNT_MOPP, count.wrapping_sub(1));
    e.call(BV_TREE_DESTRUCT, &args![this]);
}

// Typed from 00cc9cd0
pub fn bhk_mopp_bv_tree_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BV_TREE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00cc9ce0
pub fn bhk_mopp_bv_tree_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(BV_TREE_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00cc9d00
pub fn constructs_the_scaled_shape_and_takes_a_reference(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    code: u32,
) -> Ptr {
    typed_call!(FAMILY,0x00d5_44f0, crate::havok::sdk::hkpmoppbvtreeshape::the_shape_constructor_wraps_the_base_and_references_the_child(e, this, Ptr::new(first), Ptr::new(second)));
    e.mem.set_u32(this.addr(), VTABLE_SCALED_MOPP);
    e.mem.set_u32(this.addr() + 0x40, code);
    if code != 0 {
        e.call(ADD_REFERENCE, &args![code]);
    }
    this
}

// Typed from 00cc9dd0
pub fn bhk_mopp_bv_tree_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cc_9c60,
        crate::havok::shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, SHAPE_SIZE]);
    }
    this
}

// Typed from 00cc9df0
pub fn bhk_mopp_bv_tree_shape_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    e.call(BV_TREE_COPY_CINFO, &args![this, info]);
    let me = this.addr();
    let shape = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    let code = if shape != 0 {
        e.mem.u32(shape + 0x40)
    } else {
        0
    };
    e.mem.set_u32(info + 8, code);
    if shape != 0 && e.mem.u32(shape + 0x14) != 0 && e.mem.u32(shape + 0x40) != 0 {
        let source = e.mem.u32(shape + 0x14);
        let numerator = x87_quiet_bits(e.mem.u32(source + 0x10));
        let denominator = x87_quiet_bits(e.mem.u32(code + 0x10));
        let ratio = f64::from(f32::from_bits(numerator)) / f64::from(f32::from_bits(denominator));
        e.mem
            .set_u32(info + 0xc, crate::native::to_float(ratio).to_bits());
    }
}

// Typed from 00cc9e60
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![SHAPE_SIZE]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00cc9f10
pub fn bhk_mopp_bv_tree_shape_copy_members(
    e: &mut Engine,
    this: Ptr,
    clone: u32,
    process_info: u32,
) {
    let me = this.addr();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    let scale = x87_quiet_bits(e.mem.u32(process_info + 0x10));
    let current = x87_quiet_bits(e.mem.u32(info + 0xc));
    let product = f64::from(f32::from_bits(scale)) * f64::from(f32::from_bits(current));
    e.mem
        .set_u32(info + 0xc, crate::native::to_float(product).to_bits());
    let object = e.mem.u32(info + 8);
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    e.call(BV_TREE_COPY_MEMBERS, &args![this, clone, process_info]);
}

// Typed from 00cc9f60
pub fn load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) -> u32 {
    let me = this.addr();
    let size = e.vcall(me, 0xa8, &args![]).u32();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    if e.mem.u32(stream + 4) < 6 {
        let remaining = size.wrapping_sub(4);
        let io = e.mem.u32(stream + 0x24c);
        stream_transfer(e, io, 8, info, remaining, false);
        let name = stream + 0xe0;
        let file = if e.mem.u8(stream + 8) == 0 {
            TEXT_UNNAMED
        } else {
            stream + 8
        };
        e.with_stack(0x20c, |e, block| {
            let object = block.addr();
            let text = object + 0xc;
            // The flag word: the exe pushes ECX (00cc9ffb, what the reader's slot 8 left there)
            // and writes only its low byte (`MOV byte ptr [EAX],0x1`, 00cca010). `00cc0500`
            // passes the word on unread to `00d274c0`, which reads only that byte (`MOV DL,byte
            // ptr [ESP + 0xc]`); the upper bytes are never read, so only the low byte (1) counts.
            e.call(OSTREAM_CONSTRUCT, &args![object, text, 0x200u32, 1u32]);
            let mut chain = object;
            for part in [TEXT_FILE, name, TEXT_OLD_SHAPE, file, TEXT_RE_EXPORT] {
                chain = e.call(OSTREAM_APPEND, &args![chain, part]).u32();
            }
            let sink = e.mem.u32(MESSAGE_SINK);
            e.vcall(
                sink,
                0xc,
                &args![1u32, 0x234f_2250u32, text, TEXT_SOURCE, 0xbbu32],
            );
            e.call(OSTREAM_DESTRUCT, &args![object]);
        });
        remaining
    } else {
        e.call(SERIALIZABLE_LOAD_CINFO, &args![this, stream]);
        if e.mem.u8(stream + 0x1e5) != 1 {
            let word = e.mem.u32(info + 0xc);
            e.mem.set_u32(info + 0xc, word.swap_bytes());
        }
        size
    }
}

// Typed from 00cca130
pub fn bhk_mopp_bv_tree_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    let (info, created) = e.with_stack(4, |e, slot| {
        let info = e.vcall(me, 0xb4, &args![slot]).u32();
        (info, u32::from(e.mem.u8(slot.addr())))
    });
    let foreign = e.mem.u8(stream + 0x1e4) != 1;
    if foreign {
        let word = e.mem.u32(info + 0xc);
        e.mem.set_u32(info + 0xc, word.swap_bytes());
    }
    e.call(BV_TREE_SAVE_BINARY, &args![this, stream]);
    let code = e.mem.u32(info + 8);
    typed_call!(
        FAMILY,
        0x00cf_0dc0,
        crate::havok::shape_actions::bhkstream::bhk_stream_save_binary_ov2(e, stream, code)
    );
    e.vcall(me, 0xa4, &args![created]);
    if created == 0 && e.mem.u8(stream + 0x1e4) != 1 {
        let word = e.mem.u32(info + 0xc);
        e.mem.set_u32(info + 0xc, word.swap_bytes());
    }
}

// Typed from 00cca4e0
pub fn bhk_mopp_bv_tree_shape_construct(e: &mut Engine, this: Ptr, shape: u32) -> Ptr {
    construct(e, this.addr());
    e.call(0x00cc_a360, &args![this, shape]);
    this
}
