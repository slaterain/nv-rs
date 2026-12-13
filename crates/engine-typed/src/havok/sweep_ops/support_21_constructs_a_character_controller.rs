use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const B_FAKE_SUPPORT: u32 = 0x610;
const CONTEXT_CONSTRUCT: u32 = 0x00ca_9580;
const CONTROLLER_INIT: u32 = 0x00c7_3ed0;
const DAMAGE_IMPACTS: u32 = 0x648;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const E_SIZE: u32 = 0x600;
const FAKE_SUPPORT_START: u32 = 0x620;
const FLOAT_HEIGHT: u32 = 0x0101_7b78;
const FLOAT_LOD_DISTANCE: u32 = 0x0101_2054;
const FLOAT_ONE: u32 = 0x0101_2068;
const FLOAT_RADIUS: u32 = 0x0101_62c0;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FLOAT_ZERO_FIELDS: [u32; 10] = [
    0x524, 0x528, 0x52c, 0x530, 0x534, 0x538, 0x544, 0x548, 0x550, 0x554,
];
const FORWARD_VEC: u32 = 0x4d0;
const F_BUMPED_FORCE: u32 = 0x634;
const F_DEST_RADIUS: u32 = 0x5f8;
const F_GRAVITY: u32 = 0x54c;
const F_HEIGHT: u32 = 0x5f4;
const F_LOD_DISTANCE: u32 = 0x5fc;
const F_PITCH_MULT: u32 = 0x558;
const F_RADIUS: u32 = 0x5f0;
const HK_CONTEXT: u32 = 0x3e0;
const HK_SUPPORT_NORM: u32 = 0x450;
const I_FLAGS: u32 = 0x414;
const I_PRIORITY: u32 = 0x604;
const I_SUPPORT_COUNT: u32 = 0x608;
const LAST_MANIFOLD: u32 = 0x63c;
const LISTENER: u32 = 0x410;
const LISTENER_CONSTRUCT: u32 = 0x00c6_c7a0;
const MAX_TILT_DEGREES: u32 = 0x011b_0148;
const NI_POINTER_CONSTRUCT: u32 = 0x00b5_4620;
const NI_POINTER_DESTRUCT: u32 = 0x00b6_6f20;
const PROXY_CONSTRUCT: u32 = 0x00c6_ce80;
const ROT_CENTER: u32 = 0x570;
const SCOPE_WORD: u32 = 0x2b4;
const SHAPE_TYPE: u32 = 0x59c;
const SIZED_SHAPE_TYPE: u32 = 0x5a0;
const SP_BUMPED_BODY: u32 = 0x630;
const SP_BUMPED_CHAR_PROXY: u32 = 0x638;
const SP_COLLISION_BOX: u32 = 0x598;
const SP_SHAPES: u32 = 0x5a4;
const SP_SHAPE_PHANTOM: u32 = 0x594;
const SP_SUPPORT_BODY: u32 = 0x60c;
const SUPPORTED_STATE: u32 = 0x480;
const SURFACE_DISTANCE_EXCESS: u32 = 0x4b0;
const SURFACE_IS_DYNAMIC: u32 = 0x4b4;
const SURFACE_NORMAL: u32 = 0x490;
const SURFACE_VELOCITY: u32 = 0x4a0;
const UP_VEC: u32 = 0x4c0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VELOCITY_MOD: u32 = 0x500;
const VTABLE_CONTEXT: u32 = 0x010c_49b4;
const VTABLE_CONTROLLER: u32 = 0x010c_49c4;
const VTABLE_LISTENER: u32 = 0x010c_4998;
const WANT_STATE: u32 = 0x520;
fn copy_zero_vector(e: &mut Engine, target: u32) {
    let zero = e.mem.bytes(ZERO_VECTOR, 16);
    e.mem.write(target, &zero);
}
fn store_vector(e: &mut Engine, target: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            target + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const ZERO_VECTOR: u32 = 0x0126_7e30;
// Typed from 00c741e0
pub fn constructs_a_character_controller(e: &mut Engine, this: Ptr, info: Ptr) -> Ptr {
    let me = this.addr();
    let info = info.addr();
    e.call(PROXY_CONSTRUCT, &args![this]);
    let character_type = e.mem.u32(info + 0x9c);
    let state_manager = e.mem.u32(info + 0xa4);
    e.call(
        CONTEXT_CONSTRUCT,
        &args![me + HK_CONTEXT, state_manager, character_type],
    );

    let step_height =
        crate::native::to_float(e.mem.f32(info + 0xac) as f64 * e.mem.f32(info + 0xa8) as f64);
    let max_tilt = x87_quiet(e.global::<f32>(MAX_TILT_DEGREES));
    let max_slope = crate::native::to_float(max_tilt as f64 * e.global::<f64>(DEGREES_TO_RADIANS));
    let zero: f32 = e.global(FLOAT_ZERO);
    let one: f32 = e.global(FLOAT_ONE);
    let up = [zero, zero, one, zero];
    e.with_stack(0x10, |e, vector| {
        store_vector(e, vector.addr(), up);
        e.call(
            LISTENER_CONSTRUCT,
            &args![
                me + LISTENER,
                vector,
                max_slope.to_bits(),
                step_height.to_bits()
            ],
        );
    });

    e.mem.set_f32(me + SURFACE_DISTANCE_EXCESS, 0.0);
    store_vector(e, me + SURFACE_NORMAL, up);
    e.mem.set_u32(me + SUPPORTED_STATE, 2);
    store_vector(e, me + SURFACE_VELOCITY, [zero; 4]);
    e.mem.set_u8(me + SURFACE_IS_DYNAMIC, 0);
    e.mem.set_u32(me, VTABLE_CONTROLLER);
    e.mem.set_u32(me + HK_CONTEXT, VTABLE_CONTEXT);
    e.mem.set_u32(me + LISTENER, VTABLE_LISTENER);
    store_vector(e, me + UP_VEC, up);
    store_vector(e, me + FORWARD_VEC, [one, zero, zero, zero]);
    copy_zero_vector(e, me + VELOCITY_MOD);
    e.mem.set_u32(me + WANT_STATE, 0);
    for offset in FLOAT_ZERO_FIELDS {
        e.mem.set_f32(me + offset, 0.0);
    }
    e.mem.set_f32(me + F_GRAVITY, 1.0);
    e.mem.set_f32(me + F_PITCH_MULT, 1.0);
    copy_zero_vector(e, me + ROT_CENTER);
    e.mem.set_u32(me + SP_SHAPE_PHANTOM, 0);
    e.mem.set_u32(me + SP_COLLISION_BOX, 0);
    e.mem.set_u32(me + SHAPE_TYPE, 2);
    e.mem.set_u32(me + SIZED_SHAPE_TYPE, 2);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            me + SP_SHAPES,
            4u32,
            2u32,
            NI_POINTER_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    let radius = x87_quiet_bits(e.global::<u32>(FLOAT_RADIUS));
    e.mem.set_u32(me + F_RADIUS, radius);
    e.mem.set_u32(me + E_SIZE, 0);
    e.mem.set_u32(me + I_PRIORITY, 0);
    let height = x87_quiet_bits(e.global::<u32>(FLOAT_HEIGHT));
    e.mem.set_u32(me + F_HEIGHT, height);
    e.mem.set_u32(me + I_SUPPORT_COUNT, 0);
    e.mem.set_u32(me + F_DEST_RADIUS, radius);
    let lod_distance = x87_quiet_bits(e.global::<u32>(FLOAT_LOD_DISTANCE));
    e.mem.set_u32(me + F_LOD_DISTANCE, lod_distance);
    e.mem.set_u32(me + SP_SUPPORT_BODY, 0);
    e.mem.set_u8(me + B_FAKE_SUPPORT, 0);
    copy_zero_vector(e, me + FAKE_SUPPORT_START);
    e.mem.set_u32(me + SP_BUMPED_BODY, 0);
    e.mem.set_f32(me + F_BUMPED_FORCE, 0.0);
    e.mem.set_u32(me + SP_BUMPED_CHAR_PROXY, 0);

    // The manifold array (`hkArray<hkpRootCdPoint>`, 0x70-byte entries): data
    // from the Havok allocator's slot +0xC (given the wanted byte count by
    // reference, which it updates to what it allocated), the entry count that
    // many bytes hold, and the capacity word (flags only when that is zero).
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let (data, bytes) = e.with_stack(4, |e, wanted| {
        e.mem.set_u32(wanted.addr(), 0x230);
        let data = e.vcall(allocator, 0xc, &args![wanted]).u32();
        (data, e.mem.u32(wanted.addr()))
    });
    let entries = (bytes as i32) / 0x70;
    let capacity = if entries == 0 {
        0x8000_0000
    } else {
        entries as u32
    };
    e.mem.set_u32(me + LAST_MANIFOLD, data);
    e.mem.set_u32(me + LAST_MANIFOLD + 4, entries as u32);
    e.mem.set_u32(me + LAST_MANIFOLD + 8, capacity);
    e.mem.set_u32(me + DAMAGE_IMPACTS, 0);
    e.mem.set_u32(me + DAMAGE_IMPACTS + 4, 0);

    let scope_word = e.tls() + SCOPE_WORD;
    let saved_scope = e.mem.u32(scope_word);
    e.mem.set_u32(scope_word, 0x10);
    e.mem.set_u32(me + I_FLAGS, 0);
    store_vector(e, me + HK_SUPPORT_NORM, [0.0; 4]);
    e.mem.set_u32(me + LAST_MANIFOLD + 4, 0);
    e.call(CONTROLLER_INIT, &args![this, info]);
    e.mem.set_u32(scope_word, saved_scope);
    this
}
