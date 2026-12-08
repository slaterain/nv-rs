//! The differential tests of the `NiBSplineData` functions typed in
//! `engine_typed::animation::bspline_data` against their translations: equality, the deleting
//! destructor, binary load and save, and viewer strings.
//!
//! What stands in: the `NiObject` base functions, the allocator, the free and sized delete, the
//! viewer-string makers and the string array's grow and store, and the binary stream's read and
//! write functions (by address on both sides). The objects, the stream and the string array are
//! built in each test. Nothing here does float arithmetic.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{self, bspline_data};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// `NiBSplineData::IsEqual`: the base answer (`00a5d470`), this object's two counts and the
/// other's (fixed at 4 and 6).
#[test]
fn animation_bspline_data_is_equal() {
    Diff::new(entry!(
        0x00a5_1e50,
        bspline_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[1, 0]), Input::Of(&[4, 5]), Input::Of(&[6, 7])])
    .setup(|e, case| {
        let base = case.word(0);
        e.register_double(0x00a5_d470, move |_, _| ret(base));
        let this = e.mem.alloc(0x18);
        let other = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x10, case.word(1));
        e.mem.set_u32(this + 0x14, case.word(2));
        e.mem.set_u32(other + 0x10, 4);
        e.mem.set_u32(other + 0x14, 6);
        vec![this, other]
    })
    .run()
    .assert_same();
}

/// The scalar deleting destructor: the flags' bit 0, and whether the two point blocks are there.
#[test]
fn animation_bspline_data_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a5_2510,
        bspline_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x18);
        let [points, compact] = match case.word(1) {
            0 => [0, 0],
            1 => [0x5000, 0],
            _ => [0x5000, 0x6000],
        };
        e.mem.set_u32(this + 8, points);
        e.mem.set_u32(this + 0xc, compact);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

/// `NiBSplineData::LoadBinary`: the control point count, the compact count and an extra word the
/// read function adds to the bytes it answers (so the stream's position moves past what was
/// written). The read writes the counts into their fields and a byte pattern into the arrays.
#[test]
fn animation_bspline_data_load_binary() {
    const READ: u32 = 0x0300_0000;
    Diff::new(entry!(
        0x00a5_2870,
        bspline_data::load_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(0x00a5_d610, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
        let this = e.mem.alloc(0x18);
        let (control, compact, extra) = (case.word(0), case.word(1), case.word(2));
        e.register_double(READ, move |e, a| {
            let (destination, bytes) = (a[1], a[2]);
            if destination == this + 0x10 {
                e.mem.set_u32(destination, control);
            } else if destination == this + 0x14 {
                e.mem.set_u32(destination, compact);
            } else {
                for i in 0..bytes {
                    e.mem.set_u8(destination + i, (0x40 + i) as u8);
                }
            }
            ret(bytes + extra)
        });
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 8, READ);
        let stream = e.mem.alloc(0x250);
        e.mem.set_u32(stream + 0x24c, input);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

/// `NiBSplineData::SaveBinary`: the control point count and the compact count. The write
/// answers its component size plus its byte count, so the output's position advances.
#[test]
fn animation_bspline_data_save_binary() {
    const WRITE: u32 = 0x0300_0100;
    Diff::new(entry!(
        0x00a5_2950,
        bspline_data::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 5])])
    .setup(|e, case| {
        e.register(0x00a8_9af0, |_, _| Ret::default());
        e.register(WRITE, |e, a| ret(e.mem.u32(a[3]).wrapping_add(a[2])));
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output + 0xc, WRITE);
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream + 0x250, output);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, 0x5000);
        e.mem.set_u32(this + 0xc, 0x6000);
        e.mem.set_u32(this + 0x10, case.word(0));
        e.mem.set_u32(this + 0x14, case.word(1));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

/// `NiBSplineData::GetViewerStrings`: the two counts and the string array's capacity (below,
/// at and above its size of 2). The store appends by raising the size, as the exe's does.
#[test]
fn animation_bspline_data_get_viewer_strings() {
    const RTTI: u32 = 0x011f_4034;
    Diff::new(entry!(
        0x00a5_2a20,
        bspline_data::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 3]),
        Input::Of(&[0, 5]),
        Input::Of(&[2, 3, 5]),
    ])
    .setup(|e, case| {
        e.map(RTTI, 4);
        e.mem.set_u32(RTTI, 0x0109_8888);
        e.register(0x00a5_d6e0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0x21));
        e.register(0x00a7_d510, |_, _| ret(0x22));
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x10, case.word(0));
        e.mem.set_u32(this + 0x14, case.word(1));
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, case.word(2) as u16);
        e.mem.set_u16(strings + 0xa, 2);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
