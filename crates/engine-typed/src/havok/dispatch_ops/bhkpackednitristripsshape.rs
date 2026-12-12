use super::layouts::BhkPackedNiTriStripsShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_ALLOCATE: u32 = 0x00aa_1070;
const OPERATOR_DELETE: u32 = 0x00aa_10f0;
const OBJECT_COUNT: u32 = 0x0126_82d8;
const VTABLE: u32 = 0x010c_761c;
const UNIT_SCALE: u32 = 0x0101_2068;
fn store_splat(e: &mut Engine, address: u32, bits: u32) {
    assert_aligned(address);
    for word in 0..4 {
        e.mem.set_u32(address + 4 * word, bits);
    }
}
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn construct(e: &mut Engine, this: Ptr<BhkPackedNiTriStripsShape>) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this.cast()));
    e.mem.set_u32(this.addr(), BASE_VTABLE_SERIALIZABLE);
    e.set(this, BhkPackedNiTriStripsShape::pInfo, Ptr::NULL);
    e.set(this, BhkPackedNiTriStripsShape::eMaterial, 0);
    let count = e.mem.u32(SERIALIZABLE_COUNT);
    e.mem.set_u32(SERIALIZABLE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this.addr(), BASE_VTABLE_SHAPE);
    let count = e.mem.u32(SHAPE_COUNT);
    e.mem.set_u32(SHAPE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_add(1));
}
const BASE_VTABLE_SERIALIZABLE: u32 = 0x0103_0bf4;
const BASE_VTABLE_SHAPE: u32 = 0x010c_44e4;
const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
const SHAPE_COUNT: u32 = 0x0126_86d0;
fn release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00a5b790
pub fn resizing_up_copies_the_elements_and_zeroes_the_rest(
    e: &mut Engine,
    this: Ptr,
    new_size: u32,
) {
    let array = this.addr();
    if new_size == u32::from(e.mem.u16(array + 8)) {
        return;
    }
    let size = e.mem.u16(array + 0xa);
    if new_size < u32::from(size) {
        let data = e.mem.u32(array + 4);
        let mut index = u16::from_le_bytes([new_size.to_le_bytes()[0], new_size.to_le_bytes()[1]]);
        if index < size {
            loop {
                let slot = data + u32::from(index) * 2;
                if e.mem.u16(slot) != 0 {
                    e.mem.set_u16(slot, 0);
                    let count = e.mem.u16(array + 0xc);
                    e.mem.set_u16(array + 0xc, count.wrapping_add(0xffff));
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(array + 0xa) {
                    break;
                }
            }
        }
        e.mem.set_u16(
            array + 0xa,
            u16::from_le_bytes([new_size.to_le_bytes()[0], new_size.to_le_bytes()[1]]),
        );
    }
    let old = e.mem.u32(array + 4);
    e.mem.set_u16(
        array + 8,
        u16::from_le_bytes([new_size.to_le_bytes()[0], new_size.to_le_bytes()[1]]),
    );
    if new_size == 0 {
        e.mem.set_u32(array + 4, 0);
    } else {
        let bytes = u32::from(u16::from_le_bytes([
            new_size.to_le_bytes()[0],
            new_size.to_le_bytes()[1],
        ])) * 2;
        let data = e.call(ARRAY_ALLOCATE, &args![bytes]).u32();
        e.mem.set_u32(array + 4, data);
        let size = e.mem.u16(array + 0xa);
        for index in 0..u32::from(size) {
            let element = e.mem.u16(old + index * 2);
            e.mem.set_u16(data + index * 2, element);
        }
        for index in u32::from(size)..u32::from(e.mem.u16(array + 8)) {
            e.mem.set_u16(data + index * 2, 0);
        }
    }
    e.call(OPERATOR_DELETE, &args![old]);
}

// Typed from 00ca5290
pub fn bhk_packed_ni_tri_strips_shape_destructor(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00cd_2de0,
        crate::havok::dispatch_ops::bhkshapecollection::bhk_shape_collection_destructor(
            e,
            this.cast()
        )
    );
}

// Typed from 00ca5310
pub fn scale_is_read_from_the_havok_object_or_one(e: &mut Engine, this: Ptr) -> f32 {
    if !this.is_null() {
        let havok = e.mem.u32(this.addr() + 8);
        if havok != 0 {
            return x87_quiet(e.mem.f32(havok + 0x90));
        }
    }
    1.0
}

// Typed from 00ca5360
pub fn bhk_packed_ni_tri_strips_shape_copy_cinfo(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    destination: Ptr,
) {
    typed_call!(
        FAMILY,
        0x00c8_4e20,
        crate::havok::scalar::bhk_shape_copy_cinfo(e, this.cast(), destination)
    );
    if !this.is_null() {
        let havok = e.get(this, BhkPackedNiTriStripsShape::phkObject);
        if !havok.is_null() {
            typed_call!(FAMILY,0x00ca_3b20, crate::havok::state_ops::hkpackednitristripsshape::hk_packed_ni_tri_strips_shape_copy_cinfo(e, havok.addr(), destination.addr()));
            return;
        }
    }
    e.mem.set_f32(destination.addr() + 8, 0.0);
    let one = e.mem.u32(UNIT_SCALE);
    store_splat(e, destination.addr() + 0x10, one);
}

// Typed from 00ca53b0
pub fn constructor_function_builds_a_shape_or_returns_null(
    e: &mut Engine,
) -> Ptr<BhkPackedNiTriStripsShape> {
    let block = e
        .call(OPERATOR_NEW, &args![0x14u32])
        .ptr::<BhkPackedNiTriStripsShape>();
    if block.is_null() {
        return Ptr::NULL;
    }
    construct(e, block);
    block
}

// Typed from 00ca5580
pub fn cinfo_initialiser_clears_the_words_and_sets_the_scale_vector(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    let block = this.addr();
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 4, 0);
    e.mem.set_f32(block + 8, 0.0);
    let object = e.mem.u32(block + 4);
    if object != 0 {
        release_reference(e, object);
        e.mem.set_u32(block + 4, 0);
    }
    let one = e.mem.u32(UNIT_SCALE);
    store_splat(e, block + 0x10, one);
    this
}

// Typed from 00ca5620
pub fn cinfo_destructor_releases_the_pointer_once_and_clears_it(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr() + 4);
    if object != 0 {
        release_reference(e, object);
        e.mem.set_u32(this.addr() + 4, 0);
    }
    let object = e.mem.u32(this.addr() + 4);
    release_reference(e, object);
}
