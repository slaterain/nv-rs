use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_CLASS: u32 = 0x0126_83c0;
const RIGID_BODY_DESTRUCT: u32 = 0x00c8_e9c0;
const VTABLE_CLASS: u32 = 0x010c_879c;
const RIGID_BODY_COPY_MEMBERS: u32 = 0x00c8_f2a0;
const VSLOT_CREATE_CINFO: u32 = 0xb4;
fn copy_vector(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}
fn load_vector(e: &Engine, address: u32) -> Vector {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}
fn multiply(a: Vector, b: Vector) -> Vector {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Vector = [f32; 4];
const COUNT_ENTITY: u32 = 0x0126_81fc;
const COUNT_RIGID_BODY: u32 = 0x0126_81bc;
const COUNT_WORLD_OBJECT: u32 = 0x0126_810c;
const VTABLE_ENTITY: u32 = 0x0103_02bc;
const VTABLE_RIGID_BODY: u32 = 0x0103_01b4;
const VTABLE_WORLD_OBJECT: u32 = 0x0103_0394;
fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
// Typed from 00cb2ff0
pub fn bhk_rigid_body_t_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    typed_call!(
        FAMILY,
        0x00c8_da40,
        crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_kill(e, this.cast())
    );
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    e.call(RIGID_BODY_DESTRUCT, &args![this]);
}

// Typed from 00cb30d0
pub fn bhk_rigid_body_t_copy_members(e: &mut Engine, this: Ptr, clone: u32, process: u32) {
    let me = this.addr();
    let cinfo = e
        .with_stack(4, |e, created| {
            e.vcall(me, VSLOT_CREATE_CINFO, &args![created])
        })
        .u32();
    copy_vector(e, cinfo + 0x40, me + 0x20);
    copy_vector(e, cinfo + 0x30, me + 0x30);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(process + 0x10)));
    if scale != 1.0 {
        let translation = load_vector(e, cinfo + 0x30);
        store_vector(e, cinfo + 0x30, multiply([scale; 4], translation));
    }
    e.call(RIGID_BODY_COPY_MEMBERS, &args![this, clone, process]);
}

// Typed from 00cb3860
pub fn constructs_a_rigid_body_t(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, this));
    e.mem.set_u32(me, VTABLE_WORLD_OBJECT);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0xc, 0);
    count_up(e, COUNT_WORLD_OBJECT);
    e.mem.set_u32(me, VTABLE_ENTITY);
    count_up(e, COUNT_ENTITY);
    e.mem.set_u32(me, VTABLE_RIGID_BODY);
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x18, 0);
    count_up(e, COUNT_RIGID_BODY);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    this
}
