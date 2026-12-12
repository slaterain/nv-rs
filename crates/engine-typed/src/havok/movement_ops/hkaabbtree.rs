use engine_core::prelude::*;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn partition_primitives(
    e: &mut Engine,
    kind: Primitives,
    bounds: u32,
    aabbs: u32,
    indices: u32,
    start: i32,
    count: i32,
    outputs: (u32, u32),
    counts: (u32, u32),
) {
    let (out1, out2) = outputs;
    let (out_count1, out_count2) = counts;
    let start = match kind {
        Primitives::Wide => start,
        Primitives::Narrow => i32::from(u16::from_le_bytes([
            start.to_le_bytes()[0],
            start.to_le_bytes()[1],
        ])),
    };
    let low = [e.mem.f32(BOUNDS_START_MIN); 4];
    let high = [e.mem.f32(BOUNDS_START_MAX); 4];
    for out in [out1, out2] {
        store_vec(e, out, low);
        store_vec(e, out + 0x10, high);
    }
    let box_min = load_vec(e, bounds);
    let box_max = load_vec(e, bounds + 0x10);
    let sums = add_ps(box_min, box_max);
    let span = sub_ps(box_max, box_min);
    let mask: [u32; 4] = std::array::from_fn(|lane| {
        e.mem
            .u32(ABS_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let extent: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(span[lane].to_bits() & mask[lane]));
    let axis = if extent[1] > extent[0] {
        if extent[2] > extent[1] {
            2
        } else {
            1
        }
    } else if extent[2] > extent[0] {
        2
    } else {
        0
    };
    let centre = crate::native::to_float(f64::from(sums[axis]) * e.mem.f64(DOUBLE_HALF));
    let tolerance = e.mem.f32(SPLIT_TOLERANCE);
    let upper_gap = crate::native::to_float(f64::from(box_max[axis]) - f64::from(centre));
    let lower_gap = crate::native::to_float(f64::from(centre) - f64::from(box_min[axis]));
    let splits = tolerance < upper_gap && tolerance < lower_gap;
    if !splits {
        store_vec(e, out1, box_min);
        store_vec(e, out1 + 0x10, box_max);
        store_vec(e, out2, box_min);
        store_vec(e, out2 + 0x10, box_max);
        let first = count >> 1;
        e.mem.set_u32(out_count1, first as u32);
        e.mem.set_u32(out_count2, count.wrapping_sub(first) as u32);
        return;
    }
    let mut first_box = (low, high);
    let mut second_box = (low, high);
    let mut left = start;
    let mut right = start.wrapping_add(count).wrapping_sub(1);
    loop {
        loop {
            let base = e.mem.u32(indices);
            let index = kind.read_index(e, base, left as u32);
            let centroid = primitive_centroid(e, kind, aabbs, index);
            let stays = matches!(
                centroid[axis].partial_cmp(&centre),
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            );
            if !stays {
                break;
            }
            grow(&mut first_box, centroid);
            left = left.wrapping_add(1);
        }

        loop {
            let base = e.mem.u32(indices);
            let index = kind.read_index(e, base, right as u32);
            let centroid = primitive_centroid(e, kind, aabbs, index);
            let stays = matches!(
                centroid[axis].partial_cmp(&centre),
                Some(std::cmp::Ordering::Greater)
            );
            if !stays {
                break;
            }
            grow(&mut second_box, centroid);
            right = right.wrapping_sub(1);
        }
        if left >= right {
            break;
        }
        let base = e.mem.u32(indices);
        let left_index = kind.read_index(e, base, left as u32);
        let right_index = kind.read_index(e, base, right as u32);
        kind.write_index(e, base, left as u32, right_index);
        kind.write_index(e, base, right as u32, left_index);
        let base = e.mem.u32(indices);
        let now_left = kind.read_index(e, base, left as u32);
        let now_right = kind.read_index(e, base, right as u32);
        let left_centroid = primitive_centroid(e, kind, aabbs, now_left);
        let right_centroid = primitive_centroid(e, kind, aabbs, now_right);
        grow(&mut first_box, left_centroid);
        grow(&mut second_box, right_centroid);
        right = right.wrapping_sub(1);
        left = left.wrapping_add(1);
        if left > right {
            break;
        }
    }
    store_vec(e, out1, first_box.0);
    store_vec(e, out1 + 0x10, first_box.1);
    store_vec(e, out2, second_box.0);
    store_vec(e, out2 + 0x10, second_box.1);
    let first = left.wrapping_sub(start);
    e.mem.set_u32(out_count1, first as u32);
    e.mem.set_u32(out_count2, count.wrapping_sub(first) as u32);
}
const ABS_MASK: u32 = 0x0101_7d10;
const BOUNDS_START_MAX: u32 = 0x0104_e148;
const BOUNDS_START_MIN: u32 = 0x0104_da48;
const DOUBLE_HALF: u32 = 0x0101_1588;
const SPLIT_TOLERANCE: u32 = 0x010d_409c;
type Vec4 = [f32; 4];
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn grow(bounds: &mut (Vec4, Vec4), centroid: Vec4) {
    bounds.0 = min_ps(bounds.0, centroid);
    bounds.1 = max_ps(bounds.1, centroid);
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn primitive_centroid(e: &Engine, kind: Primitives, aabbs: u32, index: u32) -> Vec4 {
    match kind {
        Primitives::Wide => {
            let at = aabbs.wrapping_add(index << 5);
            let half = e.mem.f32(FLOAT_HALF);
            let sum = add_ps(load_vec(e, at + 0x10), load_vec(e, at));
            mul_ps([half; 4], sum)
        }
        Primitives::Narrow => {
            let at = aabbs.wrapping_add(index.wrapping_mul(0xc));
            narrow_centre(e, narrow_bounds(e, at))
        }
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
const FLOAT_HALF: u32 = 0x0101_6248;
fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn narrow_bounds(e: &Engine, node: u32) -> [u16; 6] {
    std::array::from_fn(|word| {
        e.mem
            .u16(node + 2 * u32::try_from(word).expect("index fits in a game word"))
    })
}
fn narrow_centre(e: &Engine, bounds: [u16; 6]) -> Vec4 {
    let zero = e.mem.f32(FLOAT_ZERO);
    let half = e.mem.f32(FLOAT_HALF);
    let low = [
        f32::from(bounds[3]),
        f32::from(bounds[4]),
        f32::from(bounds[5]),
        zero,
    ];
    let high = [
        f32::from(bounds[0]),
        f32::from(bounds[1]),
        f32::from(bounds[2]),
        zero,
    ];
    mul_ps(add_ps(low, high), [half; 4])
}
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FLOAT_ONE: u32 = 0x0101_2068;
const NONE_WIDE: u32 = 0x7fff_ffff;
const WIDE_TREE_VTABLE: u32 = 0x010d_40a4;
const ZERO_VECTOR: u32 = 0x0126_7e30;
// Typed from 00d9a850
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn narrow_partition_uses_the_low_word_of_start_and_swaps(
    e: &mut Engine,
    bounds: Ptr,
    aabbs: Ptr,
    indices: Ptr,
    start: u32,
    count: i32,
    out1: Ptr,
    out2: Ptr,
    out_count1: Ptr,
    out_count2: Ptr,
) {
    partition_primitives(
        e,
        Primitives::Narrow,
        bounds.addr(),
        aabbs.addr(),
        indices.addr(),
        start as i32,
        count,
        (out1.addr(), out2.addr()),
        (out_count1.addr(), out_count2.addr()),
    );
}

// Typed from 00d9be20
pub fn manager_reset_clears_the_node_and_free_counts(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
}

// Typed from 00d9c110
pub fn hk_aabb_tree_aabb_uint_construct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, WIDE_TREE_VTABLE);
    for at in [0x1cu32, 0x20, 0x24, 0x28, 0x2c, 0x30] {
        let value = if at == 0x24 || at == 0x30 {
            0x8000_0000
        } else {
            0
        };
        e.mem.set_u32(me + at, value);
    }
    let global = [
        e.mem.u32(ZERO_VECTOR),
        e.mem.u32(ZERO_VECTOR + 4),
        e.mem.u32(ZERO_VECTOR + 8),
        e.mem.u32(ZERO_VECTOR + 12),
    ];
    for target in [0x40u32, 0x50] {
        for (lane, bits) in global.into_iter().enumerate() {
            e.mem.set_u32(
                me + target + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
    let one = e.mem.u32(FLOAT_ONE);
    let zero = e.mem.u32(FLOAT_ZERO);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x14, NONE_WIDE);
    for target in [0x60u32, 0x70] {
        for (lane, bits) in [one, one, one, zero].into_iter().enumerate() {
            e.mem.set_u32(
                me + target + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum Primitives {
    /// 0x20-byte float bounds, dword indices, 0x30-byte tree nodes.
    #[allow(dead_code)] // Shared layout for trees with 32-bit primitive indices.
    Wide,
    /// 0xC-byte word bounds, word indices, 0x14-byte tree nodes.
    Narrow,
}
impl Primitives {
    fn index_size(self) -> u32 {
        match self {
            Primitives::Wide => 4,
            Primitives::Narrow => 2,
        }
    }

    fn read_index(self, e: &Engine, base: u32, position: u32) -> u32 {
        let at = base.wrapping_add(position.wrapping_mul(self.index_size()));
        match self {
            Primitives::Wide => e.mem.u32(at),
            Primitives::Narrow => u32::from(e.mem.u16(at)),
        }
    }

    fn write_index(self, e: &mut Engine, base: u32, position: u32, value: u32) {
        let at = base.wrapping_add(position.wrapping_mul(self.index_size()));
        match self {
            Primitives::Wide => e.mem.set_u32(at, value),
            Primitives::Narrow => e.mem.set_u16(
                at,
                u16::from_le_bytes((value).to_le_bytes()[..2].try_into().unwrap()),
            ),
        }
    }
}
