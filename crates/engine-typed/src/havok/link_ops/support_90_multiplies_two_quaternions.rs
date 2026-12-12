use engine_core::prelude::*;

// Typed from 00ce0ca0
pub fn multiplies_two_quaternions(e: &mut Engine, this: u32, other: u32) {
    let a: [f32; 4] = std::array::from_fn(|i| {
        e.mem
            .f32(this + 4 * u32::try_from(i).expect("index fits in a game word"))
    });
    let b: [f32; 4] = std::array::from_fn(|i| {
        e.mem
            .f32(other + 4 * u32::try_from(i).expect("index fits in a game word"))
    });
    let cross = |i: usize| -> f32 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j] * b[k] - a[k] * b[j]
    };
    let vector: [f32; 3] = std::array::from_fn(|i| b[3] * a[i] + (a[3] * b[i] + cross(i)));
    let products: [f32; 4] = std::array::from_fn(|i| a[i] * b[i]);
    let sum = products[2] + (products[1] + products[0]);
    for (i, value) in vector.iter().enumerate() {
        e.mem.set_f32(
            this + 4 * u32::try_from(i).expect("index fits in a game word"),
            *value,
        );
    }
    e.mem.set_f32(this + 12, products[3] - sum);
}
