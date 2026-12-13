use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NO_SNAP_TIME: u32 = 0x0101_2054;
const SIMULATION_VTABLE: u32 = 0x010c_c4f4;
const SNAP_TOLERANCE: u32 = 0x0101_41cc;
const ABORT_FLAG: u32 = 0x0126_9200;
const PROFILE_POST_COLLIDE: u32 = 0x010c_c530;
fn make_step_info(start: f32, end: f32) -> [u32; 4] {
    let start = x87_quiet(start);
    let end = x87_quiet(end);
    let delta = crate::native::to_float(f64::from(end) - f64::from(start));
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0f64 / f64::from(delta))
    };
    [
        start.to_bits(),
        end.to_bits(),
        delta.to_bits(),
        inverse.to_bits(),
    ]
}
fn store_step_info(e: &mut Engine, at: u32, info: [u32; 4]) {
    for (index, word) in info.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
}
const PROFILE_END: u32 = 0x010c_41f8;

fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00cf87c0
pub fn hkp_simulation_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_u16(base + 6, 1);
    let no_snap = x87_quiet_bits(e.global::<u32>(NO_SNAP_TIME));
    e.mem.set_u32(base + 0x20, no_snap);
    let tolerance = x87_quiet_bits(e.global::<u32>(SNAP_TOLERANCE));
    e.mem.set_u32(base, SIMULATION_VTABLE);
    e.mem.set_u32(base + 0x24, tolerance);
    e.mem.set_u32(base + 0xc, world);
    e.mem.set_u32(base + 0x28, 0);
    e.mem.set_u8(base + 0x10, 1);
    e.mem.set_u32(base + 8, 0);
    this
}

// Typed from 00cf8820
pub fn hkp_simulation_re_collide_after_step_failure(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let world = e.mem.u32(base + 0xc);
    typed_call!(
        FAMILY,
        0x00c9_6ff0,
        crate::havok::hkpworld_k::update_collision_filter_on_world(
            e,
            Ptr::new(world),
            0u32 as i32,
            1u32
        )
    );
    let (start, end) = if e.mem.u32(base + 0x28) == 3 {
        (e.mem.f32(base + 0x14), e.mem.f32(base + 0x18))
    } else {
        let start = x87_quiet(e.mem.f32(base + 0x18));
        let end = crate::native::to_float(
            f64::from(x87_quiet(e.mem.f32(base + 0x1c)))
                + f64::from(x87_quiet(e.mem.f32(base + 0x18))),
        );
        (start, end)
    };
    let info = make_step_info(start, end);
    e.with_stack(0x10, |e, step| {
        store_step_info(e, step.addr(), info);
        e.vcall(base, 0x34, &args![step]);
        if e.global::<u32>(ABORT_FLAG) == 1 {
            profile_record(e, PROFILE_END);
            return e.mem.u32(base + 0x28);
        }
        if e.mem.u32(base + 0x28) == 2 {
            let sum = crate::native::to_float(
                f64::from(x87_quiet(e.mem.f32(base + 0x1c)))
                    + f64::from(x87_quiet(e.mem.f32(base + 0x18))),
            );
            e.mem.set_f32(base + 0x18, sum);
            let world = e.mem.u32(base + 0xc);
            if e.mem.u32(world + 0x180) != 0 {
                profile_record(e, PROFILE_POST_COLLIDE);
                let world = e.mem.u32(base + 0xc);
                typed_call!(
                    FAMILY,
                    0x00d0_14f0,
                    crate::havok::callbacks::fire_post_collide_callback(
                        e,
                        Ptr::new(world),
                        step.addr()
                    )
                );
                profile_record(e, PROFILE_END);
            }
            e.mem.set_u8(base + 0x10, 1);
        }
        e.mem.set_u32(base + 0x28, 0);
        0
    })
}

// Typed from 00cf8b00
pub fn island_entities_are_each_asked_with_the_world_step_info(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let islands = e.mem.u32(base + 0xc) + 0x28;
    let mut island_index = 0i32;
    while island_index < e.mem.i32(islands + 4) {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * island_index as u32);
        let entities = island + 0x38;
        let mut entity_index = 0i32;
        while entity_index < e.mem.i32(entities + 4) {
            let entity = e.mem.u32(e.mem.u32(entities) + 4 * entity_index as u32);
            let world = e.mem.u32(base + 0xc);
            e.vcall(entity, 0xc, &args![world + 0x1d0]);
            entity_index += 1;
        }
        island_index += 1;
    }
}

// Typed from 00cfa400
pub fn the_collide_wrapper_passes_the_callback_and_the_extra_word(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    collision_input: u32,
    word: u32,
) {
    typed_call!(FAMILY,0x00cf_9480, crate::havok::vector_ops::hkpsimulation::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(e, this.addr(), entities, count, collision_input, 0x00cf_92c0u32, word));
}
