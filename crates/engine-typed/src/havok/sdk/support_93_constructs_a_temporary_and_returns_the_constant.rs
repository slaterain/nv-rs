use engine_core::prelude::*;

// Typed from 00d49550
pub fn constructs_a_temporary_and_returns_the_constant(e: &mut Engine) -> u32 {
    e.with_stack(0x220, |e, record| {
        e.call(0x00c9_ce00, &args![record, 0u32]);
    });
    0x010c_7888
}
