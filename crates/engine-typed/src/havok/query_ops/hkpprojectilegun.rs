use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn projectile_at(e: &Engine, gun: u32, index: u32) -> u32 {
    let array = e.mem.u32(gun + 0x2c);
    e.mem.u32(array + 4 * index)
}
const GUN_VTABLE: u32 = 0x010e_bfb0;
// Typed from 00e44bc0
pub fn hkp_projectile_gun_fire_gun(e: &mut Engine, this: Ptr, word_0: u32, word_1: u32) {
    let gun = this.addr();
    let waiting = 0.0 < f64::from(x87_quiet(e.mem.f32(gun + 0x28)));
    if waiting {
        return;
    }
    let reload = x87_quiet_bits(e.mem.u32(gun + 0x24));
    e.mem.set_u32(gun + 0x28, reload);
    e.vcall(gun, 0x24, &args![word_0, word_1]);
}

// Typed from 00e44be0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_projectile_gun_step_gun(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) {
    let gun = this.addr();
    let step = x87_quiet(step);
    if 0.0 < f64::from(x87_quiet(e.mem.f32(gun + 0x28))) {
        let left = f64::from(x87_quiet(e.mem.f32(gun + 0x28))) - f64::from(step);
        e.mem.set_f32(gun + 0x28, crate::native::to_float(left));
    }
    e.vcall(
        gun,
        0x28,
        &args![step, word_0, word_1, word_2, word_3, word_4],
    );
}

// Typed from 00e44c90
pub fn adding_the_entity_runs_the_extra_function_only_for_flag_four(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let projectile = this.addr();
    if e.mem.u8(projectile + 0xc) & 4 != 0 {
        let entity = e.mem.u32(projectile + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_c540,
            crate::havok::sdk::hkpentity::listener_arrays_reuse_null_entries_and_grow_when_full(
                e,
                Ptr::new(entity),
                projectile + 8
            )
        );
    }
    let entity = e.mem.u32(projectile + 0x10);
    typed_call!(
        FAMILY,
        0x00c9_14d0,
        crate::havok::hkpworld_j::add_entity(e, world, Ptr::new(entity), 1u32)
    );
}

// Typed from 00e44ea0
pub fn releasing_the_entity_removes_it_from_a_world_it_is_in(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY,0x00e4_4cf0, crate::havok::link_ops::hkpprojectilegun::releasing_the_entity_removes_it_from_a_world_it_is_in(e, this));
}

// Typed from 00e44eb0
pub fn hkp_projectile_gun_clear_projectiles(e: &mut Engine, this: Ptr) {
    let gun = this.addr();
    let count = e.mem.i32(gun + 0x30);
    for index in 0..count {
        let projectile = projectile_at(e, gun, index as u32);
        typed_call!(
            FAMILY,
            0x00e4_4c70,
            crate::havok::link_ops::hkpprojectilegun::first_step_runs_once_and_sets_the_flag(
                e,
                Ptr::new(projectile)
            )
        );
        e.call(REMOVE_REFERENCE, &args![projectile]);
    }
    e.mem.set_u32(gun + 0x30, 0);
}

// Typed from 00e45010
pub fn constructors_set_the_vtable_and_an_empty_array(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    let gun = this.addr();
    typed_call!(FAMILY,0x00e4_66a0, crate::havok::scene_ops::hkpfirstpersongun::flagged_constructor_clears_the_byte_only_with_a_flag(e, this, word));
    e.mem.set_u32(gun, GUN_VTABLE);
    e.mem.set_u32(gun + 0x2c, 0);
    e.mem.set_u32(gun + 0x30, 0);
    e.mem.set_u32(gun + 0x34, 0x8000_0000);
    this
}

// Typed from 00e45040
pub fn hkp_projectile_gun_destructor(e: &mut Engine, this: Ptr) {
    let gun = this.addr();
    e.mem.set_u32(gun, GUN_VTABLE);
    typed_call!(
        FAMILY,
        0x00e4_4eb0,
        crate::havok::query_ops::hkpprojectilegun::hkp_projectile_gun_clear_projectiles(e, this)
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(gun + 0x34);
    e.mem.set_u32(gun + 0x30, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(gun + 0x2c);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
    }
    e.mem.set_u32(gun + 0x2c, 0);
    e.mem.set_u32(gun + 0x34, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00e4_66e0,
        crate::havok::scene_ops::hkpfirstpersongun::hkp_first_person_gun_destructor(e, this)
    );
}
