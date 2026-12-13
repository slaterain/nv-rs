use engine as _;
use engine_core::extend::jip_patches;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::misc::{self, runs};

/// `fn_00845550`: the bucket count is JIP's answer at its seam when its fixes are on, else
/// the exe's 0x13af.
#[test]
fn fn_00845550_takes_the_bucket_count() {
    Diff::new(entry!(0x0084_5550, runs::fn_00845550(Ptr<_>) -> Ptr<_>))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            match case.word(0) {
                0 => e.set_jip_patches(0),
                1 => {
                    e.set_jip_patches(jip_patches::FIXES);
                    e.on_site_for_test(0x0084_5558, |_, _| Some(0x7d63));
                }
                _ => e.set_jip_patches(jip_patches::FIXES),
            }
            e.register_double(0x0084_5b30, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}
