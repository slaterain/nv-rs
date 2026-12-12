use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e53130
pub fn binomial_coefficient(e: &mut Engine, n: i32, k: i32) -> i32 {
    let rest = typed_call!(FAMILY,0x00e5_3090, crate::havok::query_ops::support_114_factorial_table_and_product::factorial_table_and_product(e, n.wrapping_sub(k)));
    let partial = typed_call!(FAMILY,0x00e5_3090, crate::havok::query_ops::support_114_factorial_table_and_product::factorial_table_and_product(e, k));
    let divisor = rest.wrapping_mul(partial);
    let dividend = typed_call!(FAMILY,0x00e5_3090, crate::havok::query_ops::support_114_factorial_table_and_product::factorial_table_and_product(e, n));
    if divisor == 0 || (dividend == i32::MIN && divisor == -1) {
        panic!("00e5315c: IDIV divide error ({dividend} / {divisor})");
    }
    dividend / divisor
}
