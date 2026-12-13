use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d401d0
pub fn builds_the_agent_when_both_scaled_radii_exceed_the_tolerance(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    manager: u32,
) -> u32 {
    let tolerance = x87_load32(e.mem.u32(input + 8));
    let scale: f64 = e.global(0x010c_f200);
    let shape_a = e.mem.u32(body_a);
    let radius_a = x87_load32(e.mem.u32(shape_a + 0x2c));
    let first = store_float(rounded(radius_a * scale));
    if x87_load32(first) <= tolerance {
        return typed_call!(FAMILY,0x00da_cc00, crate::havok::scene_ops::hkpgskfagent::the_creation_function_builds_a_gskf_agent_or_a_base_agent(e, body_a, body_b, input, manager));
    }
    let shape_b = e.mem.u32(body_b);
    let radius_b = x87_load32(e.mem.u32(shape_b + 0x2c));
    let second = store_float(rounded(scale * radius_b));
    if x87_load32(second) <= tolerance {
        return typed_call!(FAMILY,0x00da_cc00, crate::havok::scene_ops::hkpgskfagent::the_creation_function_builds_a_gskf_agent_or_a_base_agent(e, body_a, body_b, input, manager));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block + 4, 0x50);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block + 8, manager);
    e.mem.set_u32(block, 0x010c_f1c4);
    typed_call!(
        FAMILY,
        0x00db_0920,
        crate::havok::sdk::hkpboxboxmanifold::clear_zeroes_the_listed_fields_and_returns_this(
            e,
            Ptr::new(block + 0x10)
        )
    );
    block
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
