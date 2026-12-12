use engine_core::prelude::*;

// Typed from 00e53090
pub fn factorial_table_and_product(_e: &mut Engine, n: i32) -> i32 {
    const TABLE: [i32; 11] = [1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362_880, 3_628_800];
    if n <= 0 {
        1
    } else if n <= 10 {
        TABLE[n as usize]
    } else {
        let mut product = TABLE[10];
        for factor in 11..=n {
            product = product.wrapping_mul(factor);
        }
        product
    }
}
