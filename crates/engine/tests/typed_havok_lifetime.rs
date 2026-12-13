//! Havok object and registry ABI comparisons. Each fixture supplies only
//! external callees reached by this entry, including forwarded destructors.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{fields, lifetime, registry, HAVOK};
const MODES: &[Input] = &[Input::Of(&[0, 1, 2, u32::MAX])];

fn lifetime_args(e: &mut Engine, flags: u32, callees: &[u32]) -> Vec<u32> {
    let router = e.mem.alloc(32);
    let heap = e.mem.alloc(8);
    let object = e.mem.alloc(1024) + 128;
    e.map(0x0126_8108, 4);
    e.mem.set_u32(router + 16, heap);
    e.register_double(0x00fd_f044, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.put_vtable(0x0300_0000, &[0, 0x0300_0100, 0x0300_0120]);
    e.mem.set_u32(heap, 0x0300_0000);
    e.register(0x0300_0100, |e, w| Ret {
        eax: e.mem.alloc(w[1]),
        ..Ret::default()
    });
    e.register(0x0300_0120, |_, _| Ret::default());
    for i in (0..=128).step_by(4) {
        e.mem
            .set_u16(object + 4 - i, 128 + u16::try_from(i).unwrap());
    }
    for &addr in callees {
        e.register_double(addr, move |_, w| Ret {
            eax: if flags == 2 { 0 } else { w[0] ^ 0x23 },
            ..Ret::default()
        });
    }
    vec![object, flags]
}
fn object_args(e: &mut Engine, mode: u32, count: usize) -> Vec<u32> {
    let obj = e.mem.alloc(4096);
    let out = e.mem.alloc(64);
    for i in (0..4096).step_by(4) {
        e.mem.set_u32(obj + i, mode.wrapping_mul(0x3f80_0001) ^ i);
    }
    e.mem.set_u32(out, 0xaabb_ccdd);
    e.put_vtable(0x0300_0000, &[0x0300_0110]);
    e.mem.set_u32(obj, 0x0300_0000);
    e.register(0x0300_0110, |_, args| Ret {
        eax: args[0] ^ 0x154,
        ..Ret::default()
    });
    vec![obj, out, mode][..count].to_vec()
}
fn finish_args(e: &mut Engine, mode: u32, callee: u32) -> Vec<u32> {
    let obj = e.mem.alloc(128);
    if callee != 0 {
        e.register(callee, |_, _| Ret::default());
    }
    vec![if mode == 0 { 0 } else { obj }, mode.wrapping_sub(1)]
}
fn vtable_args(e: &mut Engine, ctor: u32) -> Vec<u32> {
    e.register_double(ctor, move |e, w| {
        e.mem.set_u32(w[0], ctor.rotate_left(9));
        Ret {
            eax: w[0],
            ..Ret::default()
        }
    });
    vec![]
}

#[test]
fn bhkmalleableconstraint_deleting_destructor() {
    Diff::new(
        entry!(0x00ca_9b10, lifetime::bhkmalleableconstraint_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_f7a0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn bhkmoppbvtreeshape_deleting_destructor() {
    Diff::new(
        entry!(0x00cc_9d80, lifetime::bhkmoppbvtreeshape_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_4960]))
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_deleting_destructor() {
    Diff::new(
        entry!(0x00c7_e970, lifetime::bhkragdollcontroller_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c7_dc40]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpackednitristripsshape_deleting_destructor() {
    Diff::new(
        entry!(0x00ca_40f0, lifetime::hkpackednitristripsshape_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00ca_3b90]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkaanimationbindingclass_deleting_destructor() {
    Diff::new(
        entry!(0x00df_ea70, lifetime::hkaanimationbindingclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_e9e0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkaanimationcontainerclass_deleting_destructor() {
    Diff::new(entry!(0x00df_e940, lifetime::hkaanimationcontainerclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_e720])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkaanimationpreviewcolorclass_deleting_destructor() {
    Diff::new(entry!(0x00df_e6b0, lifetime::hkaanimationpreviewcolorclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_1e20])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkafootstepanalysisinfoclass_deleting_destructor() {
    Diff::new(entry!(0x00df_e4b0, lifetime::hkafootstepanalysisinfoclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_0fd0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkainterleaveduncompressedanimationclass_deleting_destructor() {
    Diff::new(entry!(0x00df_e3e0, lifetime::hkainterleaveduncompressedanimationclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_e360])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkaragdollinstance_deleting_destructor() {
    Diff::new(
        entry!(0x00ce_29b0, lifetime::hkaragdollinstance_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00ce_2600]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkarraystreamwriter_deleting_destructor() {
    Diff::new(
        entry!(0x00d4_6cc0, lifetime::hkarraystreamwriter_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_6c30]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkaskeletonmapper_deleting_destructor() {
    Diff::new(entry!(0x00ce_4ab0, lifetime::hkaskeletonmapper_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00ce_29e0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkasplinecompressedanimationclass_deleting_destructor() {
    Diff::new(entry!(0x00df_b8e0, lifetime::hkasplinecompressedanimationclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e3_45a0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkawaveletcompressedanimationclass_deleting_destructor() {
    Diff::new(entry!(0x00df_b7b0, lifetime::hkawaveletcompressedanimationclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_b720])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkbinarypackfilewriter_deleting_destructor() {
    Diff::new(
        entry!(0x00db_d7f0, lifetime::hkbinarypackfilewriter_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00db_c6e0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkbsdsocket_deleting_destructor() {
    Diff::new(entry!(0x00da_33d0, lifetime::hkbsdsocket_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00da_3080]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkbufferedstreamreader_deleting_destructor() {
    Diff::new(
        entry!(0x00d2_bca0, lifetime::hkbufferedstreamreader_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_bc70]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkbufferedstreamwriter_deleting_destructor() {
    Diff::new(
        entry!(0x00d2_7570, lifetime::hkbufferedstreamwriter_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_7520]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkdataobjectdict_deleting_destructor() {
    Diff::new(entry!(0x00dc_a720, lifetime::hkdataobjectdict_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dc_a6b0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkdataobjectdict_deleting_destructor_ov2() {
    Diff::new(
        entry!(0x00dc_b960, lifetime::hkdataobjectdict_deleting_destructor_ov2(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dc_b890]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkdataobjectdict_deleting_destructor_ov3() {
    Diff::new(
        entry!(0x00dc_c100, lifetime::hkdataobjectdict_deleting_destructor_ov3(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dc_bfc0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkdataobjectnative_deleting_destructor() {
    Diff::new(
        entry!(0x00db_c640, lifetime::hkdataobjectnative_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00db_b3f0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_deleting_destructor() {
    Diff::new(entry!(0x00c9_9fb0, lifetime::hkdebugdisplay_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c9_9f10]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkcpujobthreadpool_deleting_destructor() {
    Diff::new(
        entry!(0x00d2_d3b0, lifetime::hkcpujobthreadpool_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_cf00]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkdefaulterror_deleting_destructor() {
    Diff::new(entry!(0x00d2_b710, lifetime::hkdefaulterror_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_b6b0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkdisplaysphere_deleting_destructor() {
    Diff::new(entry!(0x00d5_8ce0, lifetime::hkdisplaysphere_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00da_2560]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkgpconvexhull_deleting_destructor() {
    Diff::new(entry!(0x00d7_f060, lifetime::hkgpconvexhull_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d7_6940]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_deleting_destructor() {
    Diff::new(entry!(0x00e2_4f70, lifetime::hkgpmesh_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e1_8a50]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkistream_deleting_destructor() {
    Diff::new(entry!(0x00dc_ca30, lifetime::hkistream_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dc_c160]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hklocalframeclass_deleting_destructor() {
    Diff::new(entry!(0x00da_0860, lifetime::hklocalframeclass_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_67d0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkmemorymeshshapeclass_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_14d0, lifetime::hkmemorymeshshapeclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_a460]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkmemorystreamreader_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_5bf0, lifetime::hkmemorystreamreader_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_5bb0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkmonitorstreamanalyzerclass_deleting_destructor() {
    Diff::new(entry!(0x00df_e050, lifetime::hkmonitorstreamanalyzerclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_dfe0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hknativepackfileutils_deleting_destructor() {
    Diff::new(
        entry!(0x00dc_0f80, lifetime::hknativepackfileutils_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dc_0f20]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkobjectcopier_deleting_destructor() {
    Diff::new(entry!(0x00e0_49d0, lifetime::hkobjectcopier_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_3160]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkostream_deleting_destructor() {
    Diff::new(entry!(0x00cc_07f0, lifetime::hkostream_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cc_0780]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpaabbphantom_deleting_destructor() {
    Diff::new(entry!(0x00cf_2f60, lifetime::hkpaabbphantom_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cf_2bf0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpackfilewriter_deleting_destructor() {
    Diff::new(entry!(0x00db_e760, lifetime::hkpackfilewriter_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00db_df60]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpballsocketchaindata_deleting_destructor() {
    Diff::new(
        entry!(0x00d5_4150, lifetime::hkpballsocketchaindata_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_3e30]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpbroadphase_deleting_destructor() {
    Diff::new(entry!(0x00d9_7100, lifetime::hkpbroadphase_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d9_70c0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpbroadphaseviewer_deleting_destructor() {
    Diff::new(
        entry!(0x00d6_ada0, lifetime::hkpbroadphaseviewer_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_ac40]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpcharacterstatemanager_deleting_destructor() {
    Diff::new(
        entry!(0x00cb_c520, lifetime::hkpcharacterstatemanager_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cb_c4a0]))
    .run()
    .assert_same();
}

#[test]
fn hkpconstraintchaininstance_deleting_destructor() {
    Diff::new(entry!(0x00dd_0630, lifetime::hkpconstraintchaininstance_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00dd_05c0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpconstraintcollisionfilter_deleting_destructor() {
    Diff::new(entry!(0x00d8_8000, lifetime::hkpconstraintcollisionfilter_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d8_7bf0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpconstraintinstance_deleting_destructor() {
    Diff::new(
        entry!(0x00cf_4160, lifetime::hkpconstraintinstance_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cf_40b0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpconstraintviewer_deleting_destructor() {
    Diff::new(
        entry!(0x00d6_9af0, lifetime::hkpconstraintviewer_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_9920]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpconvexpiecestreamdataclass_deleting_destructor() {
    Diff::new(entry!(0x00df_fd50, lifetime::hkpconvexpiecestreamdataclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_fca0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpconvexverticesconnectivityclass_deleting_destructor() {
    Diff::new(entry!(0x00e0_0e40, lifetime::hkpconvexverticesconnectivityclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_0dd0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpentity_deleting_destructor() {
    Diff::new(entry!(0x00c9_d160, lifetime::hkpentity_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d1_dff0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpentity_deleting_destructor_ov2() {
    Diff::new(entry!(0x00c9_d460, lifetime::hkpentity_deleting_destructor_ov2(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c9_d3b0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpentity_deleting_destructor_ov3() {
    Diff::new(entry!(0x00c9_d490, lifetime::hkpentity_deleting_destructor_ov3(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c9_cf60]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpdisplaybindingdataclass_deleting_destructor() {
    Diff::new(entry!(0x00df_f810, lifetime::hkpdisplaybindingdataclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_f6a0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpdisplaybindingdataclass_deleting_destructor_ov2() {
    Diff::new(entry!(0x00df_f840, lifetime::hkpdisplaybindingdataclass_deleting_destructor_ov2(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_f730])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpgenericconstraintdata_deleting_destructor() {
    Diff::new(
        entry!(0x00d5_16f0, lifetime::hkpgenericconstraintdata_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_0c50]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkphavoksnapshot_deleting_destructor() {
    Diff::new(entry!(0x00cc_0dd0, lifetime::hkphavoksnapshot_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cc_0ae0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkplatformobjectwriter_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_2e40, lifetime::hkplatformobjectwriter_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_2c70]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkplimitedhingeconstraintdata_deleting_destructor() {
    Diff::new(entry!(0x00cb_9220, lifetime::hkplimitedhingeconstraintdata_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cb_8b40])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor() {
    Diff::new(entry!(0x00e0_0070, lifetime::hkplinearparametriccurveclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_0000])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov2() {
    Diff::new(entry!(0x00e0_0990, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov2(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_8740])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov3() {
    Diff::new(entry!(0x00e0_1010, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov3(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_90d0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov4() {
    Diff::new(entry!(0x00e0_2090, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov4(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_1f70])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov5() {
    Diff::new(entry!(0x00e0_2230, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov5(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_21d0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov6() {
    Diff::new(entry!(0x00e0_2430, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov6(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_23c0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov7() {
    Diff::new(entry!(0x00e0_5090, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov7(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_4f80])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov8() {
    Diff::new(entry!(0x00e0_5970, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov8(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_57c0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov9() {
    Diff::new(entry!(0x00e0_9640, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov9(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_9450])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov10() {
    Diff::new(entry!(0x00e3_4920, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov10(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e3_4820])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov11() {
    Diff::new(entry!(0x00e4_1050, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov11(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_0cb0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_deleting_destructor_ov12() {
    Diff::new(entry!(0x00e4_6750, lifetime::hkplinearparametriccurveclass_deleting_destructor_ov12(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_66e0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpmidphaseviewer_deleting_destructor() {
    Diff::new(entry!(0x00d6_a8b0, lifetime::hkpmidphaseviewer_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a750]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpmoppagent_deleting_destructor() {
    Diff::new(entry!(0x00d2_f430, lifetime::hkpmoppagent_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_f380]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpmoppbvtreeshape_deleting_destructor() {
    Diff::new(
        entry!(0x00d5_4930, lifetime::hkpmoppbvtreeshape_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_43e0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpmoppcachedshapemediator_deleting_destructor() {
    Diff::new(entry!(0x00dd_5de0, lifetime::hkpmoppcachedshapemediator_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00dd_5d90])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpmoppcodegenerator_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_66c0, lifetime::hkpmoppcodegenerator_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_6650]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpmountedballgun_deleting_destructor() {
    Diff::new(entry!(0x00e4_73c0, lifetime::hkpmountedballgun_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_7020]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpmultithreadedsimulation_deleting_destructor() {
    Diff::new(entry!(0x00d0_4320, lifetime::hkpmultithreadedsimulation_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d0_2da0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpphysicsdata_deleting_destructor() {
    Diff::new(entry!(0x00d4_c8e0, lifetime::hkpphysicsdata_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dc_ecc0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpphysicsdataclass_deleting_destructor() {
    Diff::new(
        entry!(0x00d4_8370, lifetime::hkpphysicsdataclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_c250]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpphysicssystem_deleting_destructor() {
    Diff::new(entry!(0x00d0_6c00, lifetime::hkpphysicssystem_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_6640]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkppointtopathconstraintdata_deleting_destructor() {
    Diff::new(entry!(0x00de_ef10, lifetime::hkppointtopathconstraintdata_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00de_e7d0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkppoweredchaindata_deleting_destructor() {
    Diff::new(
        entry!(0x00e3_c210, lifetime::hkppoweredchaindata_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_b9a0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkppoweredchainmapperclass_deleting_destructor() {
    Diff::new(entry!(0x00df_c540, lifetime::hkppoweredchainmapperclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e3_ad80])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpprismaticconstraintdata_deleting_destructor() {
    Diff::new(entry!(0x00d4_ffd0, lifetime::hkpprismaticconstraintdata_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d4_f8d0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpprojectilegun_deleting_destructor() {
    Diff::new(entry!(0x00e4_50c0, lifetime::hkpprojectilegun_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_4e70]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpprojectilegun_deleting_destructor_ov2() {
    Diff::new(
        entry!(0x00e4_50f0, lifetime::hkpprojectilegun_deleting_destructor_ov2(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_5040]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkprocessfactory_deleting_destructor() {
    Diff::new(entry!(0x00dd_9580, lifetime::hkprocessfactory_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_94c0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpsampledheightfieldshape_deleting_destructor() {
    Diff::new(entry!(0x00d2_62e0, lifetime::hkpsampledheightfieldshape_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[])).run().assert_same();
}

#[test]
fn hkpserializeddisplaymarkerlistclass_deleting_destructor() {
    Diff::new(entry!(0x00df_f080, lifetime::hkpserializeddisplaymarkerlistclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_f010])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpserializeddisplayrbtransformsclass_deleting_destructor() {
    Diff::new(entry!(0x00df_c490, lifetime::hkpserializeddisplayrbtransformsclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e3_a3d0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpshapeinfoclass_deleting_destructor() {
    Diff::new(entry!(0x00e0_08e0, lifetime::hkpshapeinfoclass_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_0830]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpshapephantom_deleting_destructor() {
    Diff::new(entry!(0x00c9_eb00, lifetime::hkpshapephantom_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_8130]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpsimpleconstraintcontactmgr_deleting_destructor() {
    Diff::new(entry!(0x00cf_dae0, lifetime::hkpsimpleconstraintcontactmgr_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cf_da50])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpsimpleconstraintcontactmgr_deleting_destructor_ov2() {
    Diff::new(entry!(0x00cf_db10, lifetime::hkpsimpleconstraintcontactmgr_deleting_destructor_ov2(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cf_d720])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpsimpleshapephantom_deleting_destructor() {
    Diff::new(
        entry!(0x00d1_f9c0, lifetime::hkpsimpleshapephantom_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d1_f780]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpsimulationisland_deleting_destructor() {
    Diff::new(
        entry!(0x00d0_78e0, lifetime::hkpsimulationisland_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_7720]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpsimulationislandviewer_deleting_destructor() {
    Diff::new(entry!(0x00d6_5220, lifetime::hkpsimulationislandviewer_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d6_4ae0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpspringaction_deleting_destructor() {
    Diff::new(entry!(0x00d4_de00, lifetime::hkpspringaction_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cf_4de0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpstiffspringchaindata_deleting_destructor() {
    Diff::new(
        entry!(0x00e3_b4a0, lifetime::hkpstiffspringchaindata_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_b0a0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_deleting_destructor() {
    Diff::new(entry!(0x00d4_ad20, lifetime::hkpstorageextendedmeshshape_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d4_ac70])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_deleting_destructor_ov2() {
    Diff::new(entry!(0x00d4_aec0, lifetime::hkpstorageextendedmeshshape_deleting_destructor_ov2(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d4_9cb0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_deleting_destructor_ov3() {
    Diff::new(entry!(0x00d4_b120, lifetime::hkpstorageextendedmeshshape_deleting_destructor_ov3(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d4_af60])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpstoragemeshshape_deleting_destructor() {
    Diff::new(
        entry!(0x00d4_bd30, lifetime::hkpstoragemeshshape_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_bc00]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpstoragesampledheightfieldshapeclass_deleting_destructor() {
    Diff::new(entry!(0x00d4_9630, lifetime::hkpstoragesampledheightfieldshapeclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d4_96d0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkptyremarksinfoclass_deleting_destructor() {
    Diff::new(
        entry!(0x00df_c330, lifetime::hkptyremarksinfoclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_a360]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpvehicledataclass_deleting_destructor() {
    Diff::new(
        entry!(0x00df_c1e0, lifetime::hkpvehicledataclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_c150]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpvehicledefaultsuspensionclass_deleting_destructor() {
    Diff::new(entry!(0x00df_bff0, lifetime::hkpvehicledefaultsuspensionclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_bf70])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpvehicledefaulttransmissionclass_deleting_destructor() {
    Diff::new(entry!(0x00df_edb0, lifetime::hkpvehicledefaulttransmissionclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_ed30])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpvehicleinstanceclass_deleting_destructor() {
    Diff::new(
        entry!(0x00df_be50, lifetime::hkpvehicleinstanceclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_8bf0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkpvehiclelinearcastwheelcollideclass_deleting_destructor() {
    Diff::new(entry!(0x00df_bd80, lifetime::hkpvehiclelinearcastwheelcollideclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e3_6b80])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpvehicleraycastbatchingmanagerclass_deleting_destructor() {
    Diff::new(entry!(0x00df_eb80, lifetime::hkpvehicleraycastbatchingmanagerclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_2740])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpvehicleraycastwheelcollideclass_deleting_destructor() {
    Diff::new(entry!(0x00df_eb10, lifetime::hkpvehicleraycastwheelcollideclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_1fc0])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkpweldingviewer_deleting_destructor() {
    Diff::new(entry!(0x00d6_2ec0, lifetime::hkpweldingviewer_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2720]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkresourcehandle_deleting_destructor() {
    Diff::new(entry!(0x00e2_f210, lifetime::hkresourcehandle_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e2_ea40]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkresourcehandle_deleting_destructor_ov2() {
    Diff::new(
        entry!(0x00e2_f240, lifetime::hkresourcehandle_deleting_destructor_ov2(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e2_ec00]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkstatisticsprocess_deleting_destructor() {
    Diff::new(
        entry!(0x00dd_c840, lifetime::hkstatisticsprocess_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_c0b0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkstdiostreamreader_deleting_destructor() {
    Diff::new(
        entry!(0x00d2_be00, lifetime::hkstdiostreamreader_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_bda0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkstdiostreamwriter_deleting_destructor() {
    Diff::new(
        entry!(0x00d2_bfd0, lifetime::hkstdiostreamwriter_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_bfb0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkstreamstatisticscollector_deleting_destructor() {
    Diff::new(entry!(0x00dd_fb40, lifetime::hkstreamstatisticscollector_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00dd_f240])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkversionpatchmanager_deleting_destructor() {
    Diff::new(
        entry!(0x00db_a580, lifetime::hkversionpatchmanager_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00db_85e0]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkvisualdebugger_deleting_destructor() {
    Diff::new(entry!(0x00cd_1e40, lifetime::hkvisualdebugger_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_1970]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxenvironment_deleting_destructor() {
    Diff::new(entry!(0x00e3_f8a0, lifetime::hkxenvironment_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_f820]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxmaterialclass_deleting_destructor() {
    Diff::new(entry!(0x00df_d9e0, lifetime::hkxmaterialclass_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_f110]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxmaterialshaderset_deleting_destructor() {
    Diff::new(
        entry!(0x00e4_af10, lifetime::hkxmaterialshaderset_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_ae90]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkxmesh_deleting_destructor() {
    Diff::new(entry!(0x00e4_ae20, lifetime::hkxmesh_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_ad10]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxnodeclass_deleting_destructor() {
    Diff::new(entry!(0x00df_d8d0, lifetime::hkxnodeclass_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_eaa0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxnodeclass_deleting_destructor_ov2() {
    Diff::new(entry!(0x00df_d900, lifetime::hkxnodeclass_deleting_destructor_ov2(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_ed80]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxnodeselectionsetclass_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_1dd0, lifetime::hkxnodeselectionsetclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_1d40]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkxsceneclass_deleting_destructor() {
    Diff::new(entry!(0x00e0_1ca0, lifetime::hkxsceneclass_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_a750]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkxskinbindingclass_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_1be0, lifetime::hkxskinbindingclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_1b30]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkxsparselyanimatedboolclass_deleting_destructor() {
    Diff::new(entry!(0x00e0_1ac0, lifetime::hkxsparselyanimatedboolclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_1a50])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkxsparselyanimatedenumclass_deleting_destructor() {
    Diff::new(entry!(0x00df_dc10, lifetime::hkxsparselyanimatedenumclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_db90])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkxsparselyanimatedenumclass_deleting_destructor_ov2() {
    Diff::new(entry!(0x00df_dcf0, lifetime::hkxsparselyanimatedenumclass_deleting_destructor_ov2(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_dc40])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkxsparselyanimatedstringclass_deleting_destructor() {
    Diff::new(entry!(0x00e0_19a0, lifetime::hkxsparselyanimatedstringclass_deleting_destructor(Ptr, u8) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e0_1900])).goes_by_address(&[0x00c8_5750]).run().assert_same();
}

#[test]
fn hkxtextureinplaceclass_deleting_destructor() {
    Diff::new(
        entry!(0x00e0_17a0, lifetime::hkxtextureinplaceclass_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e0_1750]))
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkxvertexbuffer_deleting_destructor() {
    Diff::new(entry!(0x00e3_e7b0, lifetime::hkxvertexbuffer_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_e760]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor() {
    Diff::new(entry!(0x00c9_e1b0, lifetime::object_deleting_destructor(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c9_db80]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov2() {
    Diff::new(entry!(0x00cb_17b0, lifetime::object_deleting_destructor_ov2(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cc_00e0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov3() {
    Diff::new(entry!(0x00cd_2900, lifetime::object_deleting_destructor_ov3(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov4() {
    Diff::new(entry!(0x00cf_5890, lifetime::object_deleting_destructor_ov4(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cf_5750]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov5() {
    Diff::new(entry!(0x00cf_a7a0, lifetime::object_deleting_destructor_ov5(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[]))
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov6() {
    Diff::new(entry!(0x00cf_cc30, lifetime::object_deleting_destructor_ov6(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[]))
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov7() {
    Diff::new(entry!(0x00d0_7070, lifetime::object_deleting_destructor_ov7(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_6f70]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov8() {
    Diff::new(entry!(0x00d0_a240, lifetime::object_deleting_destructor_ov8(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_8e80]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov9() {
    Diff::new(entry!(0x00d0_adc0, lifetime::object_deleting_destructor_ov9(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_a4f0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov10() {
    Diff::new(entry!(0x00d0_bbf0, lifetime::object_deleting_destructor_ov10(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_bb20]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov11() {
    Diff::new(entry!(0x00d2_6880, lifetime::object_deleting_destructor_ov11(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_6760]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov12() {
    Diff::new(entry!(0x00d4_be00, lifetime::object_deleting_destructor_ov12(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_b400]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov13() {
    Diff::new(entry!(0x00d4_d950, lifetime::object_deleting_destructor_ov13(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_b2b0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov14() {
    Diff::new(entry!(0x00d5_7120, lifetime::object_deleting_destructor_ov14(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_6e00]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov15() {
    Diff::new(entry!(0x00d5_e850, lifetime::object_deleting_destructor_ov15(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_e7c0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov16() {
    Diff::new(entry!(0x00d6_1260, lifetime::object_deleting_destructor_ov16(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_10e0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov17() {
    Diff::new(entry!(0x00d6_3250, lifetime::object_deleting_destructor_ov17(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2fe0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov18() {
    Diff::new(entry!(0x00d6_3450, lifetime::object_deleting_destructor_ov18(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3340]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov19() {
    Diff::new(entry!(0x00d6_3e10, lifetime::object_deleting_destructor_ov19(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3cb0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov20() {
    Diff::new(entry!(0x00d6_49c0, lifetime::object_deleting_destructor_ov20(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_48c0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov21() {
    Diff::new(entry!(0x00d6_6220, lifetime::object_deleting_destructor_ov21(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6080]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov22() {
    Diff::new(entry!(0x00d6_6b60, lifetime::object_deleting_destructor_ov22(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6490]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov23() {
    Diff::new(entry!(0x00d6_6f00, lifetime::object_deleting_destructor_ov23(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6cd0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov24() {
    Diff::new(entry!(0x00d6_7930, lifetime::object_deleting_destructor_ov24(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7250]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov25() {
    Diff::new(entry!(0x00d6_8230, lifetime::object_deleting_destructor_ov25(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7fa0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov26() {
    Diff::new(entry!(0x00d6_8740, lifetime::object_deleting_destructor_ov26(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_8350]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov27() {
    Diff::new(entry!(0x00d6_8910, lifetime::object_deleting_destructor_ov27(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_2a40]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov28() {
    Diff::new(entry!(0x00d6_91d0, lifetime::object_deleting_destructor_ov28(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_90d0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov29() {
    Diff::new(entry!(0x00d6_a1f0, lifetime::object_deleting_destructor_ov29(Ptr, u8) -> Ptr))
        .family_with_doubles(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a0a0]))
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov30() {
    Diff::new(entry!(0x00d9_ee20, lifetime::object_deleting_destructor_ov30(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_b0d0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov31() {
    Diff::new(entry!(0x00d9_fc70, lifetime::object_deleting_destructor_ov31(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[]))
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov32() {
    Diff::new(entry!(0x00da_2d70, lifetime::object_deleting_destructor_ov32(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00da_2930]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov33() {
    Diff::new(entry!(0x00dc_d480, lifetime::object_deleting_destructor_ov33(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_bd60]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov34() {
    Diff::new(entry!(0x00dd_55a0, lifetime::object_deleting_destructor_ov34(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_51d0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov35() {
    Diff::new(entry!(0x00dd_9210, lifetime::object_deleting_destructor_ov35(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_91f0]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov36() {
    Diff::new(entry!(0x00dd_a660, lifetime::object_deleting_destructor_ov36(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_9d20]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov37() {
    Diff::new(entry!(0x00dd_abb0, lifetime::object_deleting_destructor_ov37(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_0590]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov38() {
    Diff::new(entry!(0x00dd_bed0, lifetime::object_deleting_destructor_ov38(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_b670]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov39() {
    Diff::new(entry!(0x00dd_cc10, lifetime::object_deleting_destructor_ov39(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_cb50]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov40() {
    Diff::new(entry!(0x00dd_cd70, lifetime::object_deleting_destructor_ov40(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_cc60]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov41() {
    Diff::new(entry!(0x00de_f500, lifetime::object_deleting_destructor_ov41(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_f160]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_deleting_destructor_ov42() {
    Diff::new(entry!(0x00e3_deb0, lifetime::object_deleting_destructor_ov42(Ptr, u8) -> Ptr))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_dc50]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn bhk_dashpot_action_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_3a20, registry::bhk_dashpot_action_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_extended_mesh_shape_data_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_b990, registry::bhk_extended_mesh_shape_data_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_extended_mesh_shape_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_bb30, registry::bhk_extended_mesh_shape_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_extra_data_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_1e30, registry::bhk_extra_data_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_fixed_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_7d70, registry::bhk_fixed_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_generic_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_7d90, registry::bhk_generic_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_force_controller_get_r_t_t_i() {
    Diff::new(entry!(0x00cb_9250, registry::bhk_force_controller_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_hinge_limits_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_84f0, registry::bhk_hinge_limits_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhkmalleableconstraint_return_constant() {
    Diff::new(entry!(0x00ca_98f0, registry::bhkmalleableconstraint_return_constant() -> u8))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_malleable_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00ca_9910, registry::bhk_malleable_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_9db0, registry::bhk_mopp_bv_tree_shape_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_q_cinfo_size() {
    Diff::new(entry!(0x00cc_9dc0, registry::bhk_mopp_bv_tree_shape_q_cinfo_size() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_motor_action_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_32e0, registry::bhk_motor_action_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ni_collision_object_get_r_t_t_i() {
    Diff::new(entry!(0x00c6_b940, registry::bhk_ni_collision_object_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ni_tri_strips_shape_get_r_t_t_i() {
    Diff::new(entry!(0x00ca_6600, registry::bhk_ni_tri_strips_shape_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_orient_hinged_body_action_get_r_t_t_i() {
    Diff::new(entry!(0x00cb_8460, registry::bhk_orient_hinged_body_action_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_packed_ni_tri_strips_shape_get_r_t_t_i() {
    Diff::new(entry!(0x00ca_5300, registry::bhk_packed_ni_tri_strips_shape_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_plane_shape_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_b130, registry::bhk_plane_shape_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_height_field_shape_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_b150, registry::bhk_height_field_shape_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_position_constraint_motor_get_r_t_t_i() {
    Diff::new(entry!(0x00cf_41b0, registry::bhk_position_constraint_motor_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ball_and_socket_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cb_9b50, registry::bhk_ball_and_socket_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ragdoll_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cb_9c00, registry::bhk_ragdoll_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ragdoll_template_data_get_r_t_t_i() {
    Diff::new(entry!(0x00cb_a1c0, registry::bhk_ragdoll_template_data_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ragdoll_template_get_r_t_t_i() {
    Diff::new(entry!(0x00cb_af80, registry::bhk_ragdoll_template_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_prismatic_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_74c0, registry::bhk_prismatic_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ragdoll_limits_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_5ed0, registry::bhk_ragdoll_limits_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_ref_object_get_r_t_t_i() {
    Diff::new(entry!(0x00c8_7c80, registry::bhk_ref_object_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_binary_action_get_r_t_t_i() {
    Diff::new(entry!(0x00c8_a790, registry::bhk_binary_action_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_spring_action_get_r_t_t_i() {
    Diff::new(entry!(0x00cc_2b30, registry::bhk_spring_action_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_stiff_spring_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00c7_fa60, registry::bhk_stiff_spring_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_world_get_rtti() {
    Diff::new(entry!(0x00c6_9220, registry::bhk_world_get_rtti(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn bhk_world_q_cinfo_size() {
    Diff::new(entry!(0x00c6_9230, registry::bhk_world_q_cinfo_size(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_packed_ni_tri_strips_data_get_r_t_t_i() {
    Diff::new(entry!(0x00ca_34b0, registry::hk_packed_ni_tri_strips_data_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_packed_ni_tri_strips_shape_get_type() {
    Diff::new(entry!(0x00ca_3550, registry::hk_packed_ni_tri_strips_shape_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn weapon_object_get_r_t_t_i() {
    Diff::new(entry!(0x00c8_8370, registry::weapon_object_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn bhk_limited_hinge_constraint_get_r_t_t_i() {
    Diff::new(entry!(0x00c8_8400, registry::bhk_limited_hinge_constraint_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkarraystreamwriter_return_constant() {
    Diff::new(entry!(0x00d4_6c90, registry::hkarraystreamwriter_return_constant(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hka_spline_compressed_animation_get_num_data_chunks() {
    Diff::new(entry!(0x00e3_2ed0, registry::hka_spline_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32,0x22222222u32]).run().assert_same();
}

#[test]
fn hk_buffered_stream_writer_get_class_type() {
    Diff::new(entry!(0x00d2_7560, registry::hk_buffered_stream_writer_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_data_world_native_new_class() {
    Diff::new(entry!(0x00db_b120, registry::hk_data_world_native_new_class(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hk_data_world_native_new_array() {
    Diff::new(entry!(0x00db_b130, registry::hk_data_world_native_new_array(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn hkdataobjectnative_return_constant() {
    Diff::new(entry!(0x00db_ba40, registry::hkdataobjectnative_return_constant(Ptr, u32) -> u64))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hk_free_list_memory_system_get_memory_snapshot() {
    Diff::new(entry!(0x00cd_0730, registry::hk_free_list_memory_system_get_memory_snapshot(Ptr, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32]).run().assert_same();
}

#[test]
fn hk_matrix3_get_identity() {
    Diff::new(entry!(0x00cd_4b50, registry::hk_matrix3_get_identity() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_memory_mesh_shape_get_class_type() {
    Diff::new(entry!(0x00e0_14c0, registry::hk_memory_mesh_shape_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkmemorysystem_return_constant() {
    Diff::new(entry!(0x00cb_c440, registry::hkmemorysystem_return_constant(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn hk_native_resource_get_name() {
    Diff::new(entry!(0x00dc_0eb0, registry::hk_native_resource_get_name() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_object_resource_get_name() {
    Diff::new(entry!(0x00e0_4e50, registry::hk_object_resource_get_name() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn get_type() {
    Diff::new(entry!(0x00d1_0ac0, registry::get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_ostream_get_class_type() {
    Diff::new(entry!(0x00cc_04c0, registry::hk_ostream_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_array_stream_writer_get_class_type() {
    Diff::new(entry!(0x00cc_0770, registry::hk_array_stream_writer_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_aabb_phantom_get_type() {
    Diff::new(entry!(0x00cf_2460, registry::hkp_aabb_phantom_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_ball_and_socket_constraint_data_get_type() {
    Diff::new(
        entry!(0x00d5_4280, registry::hkp_ball_and_socket_constraint_data_get_type(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_socket_chain_data_get_type() {
    Diff::new(entry!(0x00d5_3c90, registry::hkp_ball_socket_chain_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_box_shape_get_num_collision_spheres_impl() {
    Diff::new(
        entry!(0x00c9_db70, registry::hkp_box_shape_get_num_collision_spheres_impl(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_breakable_constraint_data_get_type() {
    Diff::new(entry!(0x00d4_dec0, registry::hkp_breakable_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn weld_contact_point_impl() {
    Diff::new(entry!(0x00c9_e1e0, registry::weld_contact_point_impl(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32,0x22222222u32,0x33333333u32,0x44444444u32,0x55555555u32,0x66666666u32,0x77777777u32]).run().assert_same();
}

#[test]
fn hkp_cylinder_shape_get_num_collision_spheres_impl() {
    Diff::new(entry!(0x00d5_71b0, registry::hkp_cylinder_shape_get_num_collision_spheres_impl(Ptr) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0)]).run().assert_same();
}

#[test]
fn hkp_default_toi_resource_mgr_resources_depleted() {
    Diff::new(
        entry!(0x00d9_fb70, registry::hkp_default_toi_resource_mgr_resources_depleted(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_default_toi_resource_mgr_cannot_solve() {
    Diff::new(
        entry!(0x00d9_fb80, registry::hkp_default_toi_resource_mgr_cannot_solve(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_default_toi_resource_mgr_get_class_type() {
    Diff::new(entry!(0x00d9_fc60, registry::hkp_default_toi_resource_mgr_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn get_type_ov2() {
    Diff::new(entry!(0x00d5_0510, registry::get_type_ov2(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_hinge_constraint_data_get_type() {
    Diff::new(entry!(0x00cb_e230, registry::hkp_hinge_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_hinge_limits_data_get_type() {
    Diff::new(entry!(0x00d5_2fb0, registry::hkp_hinge_limits_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_get_type() {
    Diff::new(
        entry!(0x00cb_8b30, registry::hkp_limited_hinge_constraint_data_get_type(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_malleable_constraint_data_get_type() {
    Diff::new(entry!(0x00cd_f6b0, registry::hkp_malleable_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkpmoppdefaultassembler_return_constant() {
    Diff::new(entry!(0x00e0_9620, registry::hkpmoppdefaultassembler_return_constant(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_unary_action_get_class_type() {
    Diff::new(entry!(0x00cb_b8a0, registry::hkp_unary_action_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_null_agent_get_null_agent() {
    Diff::new(entry!(0x00d1_07a0, registry::hkp_null_agent_get_null_agent() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_physics_system_with_contacts_clone() {
    Diff::new(entry!(0x00dc_eb80, registry::hkp_physics_system_with_contacts_clone(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn point_to_path_get_type() {
    Diff::new(entry!(0x00de_e740, registry::point_to_path_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn point_to_plane_get_type() {
    Diff::new(entry!(0x00d8_47b0, registry::point_to_plane_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn powered_chain_get_type() {
    Diff::new(entry!(0x00e3_b670, registry::powered_chain_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn prismatic_get_type() {
    Diff::new(entry!(0x00d4_f8c0, registry::prismatic_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn pulley_get_type() {
    Diff::new(entry!(0x00de_efc0, registry::pulley_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_rotational_constraint_data_get_type() {
    Diff::new(entry!(0x00e3_b5b0, registry::hkp_rotational_constraint_data_get_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_shape_container_get_collision_filter_info() {
    Diff::new(entry!(0x00d1_f1d0, registry::hkp_shape_container_get_collision_filter_info(Ptr, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32]).run().assert_same();
}

#[test]
fn hkp_simple_constraint_contact_mgr_get_class_type() {
    Diff::new(
        entry!(0x00cf_dad0, registry::hkp_simple_constraint_contact_mgr_get_class_type() -> u32),
    )
    .family(&HAVOK)
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_contact_constraint_data_get_solver_results() {
    Diff::new(entry!(0x00d9_27f0, registry::hkp_simple_contact_constraint_data_get_solver_results(Ptr, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32]).run().assert_same();
}

#[test]
fn hkp_simple_contact_constraint_data_get_type() {
    Diff::new(
        entry!(0x00d9_2810, registry::hkp_simple_contact_constraint_data_get_type(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_shape_phantom_get_type() {
    Diff::new(entry!(0x00d1_f220, registry::hkp_simple_shape_phantom_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_simulation_island_get_class_type() {
    Diff::new(entry!(0x00d0_78d0, registry::hkp_simulation_island_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_sphere_shape_get_num_collision_spheres_impl() {
    Diff::new(
        entry!(0x00cd_8050, registry::hkp_sphere_shape_get_num_collision_spheres_impl(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_binary_action_get_class_type() {
    Diff::new(entry!(0x00cf_4ef0, registry::hkp_binary_action_get_class_type() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_stiff_spring_chain_data_get_type() {
    Diff::new(entry!(0x00e3_af30, registry::hkp_stiff_spring_chain_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_data_get_type() {
    Diff::new(entry!(0x00d4_f0e0, registry::hkp_stiff_spring_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_wheel_constraint_data_get_type() {
    Diff::new(entry!(0x00d4_e5b0, registry::hkp_wheel_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hkp_world_object_set_shape() {
    Diff::new(entry!(0x00cd_2930, registry::hkp_world_object_set_shape(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hkreferencedobject_return_constant() {
    Diff::new(entry!(0x00c9_03d0, registry::hkreferencedobject_return_constant() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hk_serialize_deprecated_save_xml_packfile() {
    Diff::new(entry!(0x00db_a5b0, registry::hk_serialize_deprecated_save_xml_packfile(u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32,0x22222222u32,0x33333333u32,0x44444444u32,0x55555555u32]).run().assert_same();
}

#[test]
fn hk_serialize_deprecated_is_loadable() {
    Diff::new(entry!(0x00db_a5c0, registry::hk_serialize_deprecated_is_loadable(u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hksocket_return_constant() {
    Diff::new(entry!(0x00d2_b8b0, registry::hksocket_return_constant(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
        .run()
        .assert_same();
}

#[test]
fn hk_solver_allocator_block_alloc() {
    Diff::new(entry!(0x00d5_e880, registry::hk_solver_allocator_block_alloc(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hk_stack_tracer_get_stack_trace() {
    Diff::new(entry!(0x00da_2b20, registry::hk_stack_tracer_get_stack_trace(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_reader_set_mark() {
    Diff::new(entry!(0x00cb_1570, registry::hk_stream_reader_set_mark(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_reader_rewind_to_mark() {
    Diff::new(entry!(0x00cb_1580, registry::hk_stream_reader_rewind_to_mark(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_reader_seek() {
    Diff::new(entry!(0x00cb_1590, registry::hk_stream_reader_seek(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn hk_stream_writer_seek() {
    Diff::new(entry!(0x00cb_15d0, registry::hk_stream_writer_seek(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn hk_version_util_get_current_version() {
    Diff::new(entry!(0x00dc_0fb0, registry::hk_version_util_get_current_version() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant() {
    Diff::new(entry!(0x00c9_0e30, registry::object_return_constant(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).inputs(MODES).setup(|_,c|vec![c.word(0),0x11111111u32,0x22222222u32,0x33333333u32,0x44444444u32,0x55555555u32,0x66666666u32,0x77777777u32,0x88888888u32,0x99999999u32]).run().assert_same();
}

#[test]
fn object_return_constant_ov2() {
    Diff::new(entry!(0x00c9_e1a0, registry::object_return_constant_ov2(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov3() {
    Diff::new(entry!(0x00cd_2890, registry::object_return_constant_ov3() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov4() {
    Diff::new(entry!(0x00cd_87f0, registry::object_return_constant_ov4(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov5() {
    Diff::new(entry!(0x00cf_69b0, registry::object_return_constant_ov5() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov6() {
    Diff::new(entry!(0x00d0_43d0, registry::object_return_constant_ov6(u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov7() {
    Diff::new(entry!(0x00d0_43e0, registry::object_return_constant_ov7(u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov8() {
    Diff::new(entry!(0x00d1_0790, registry::object_return_constant_ov8() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov9() {
    Diff::new(entry!(0x00d2_2d60, registry::object_return_constant_ov9(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov10() {
    Diff::new(entry!(0x00d2_6390, registry::object_return_constant_ov10(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov11() {
    Diff::new(entry!(0x00d2_6440, registry::object_return_constant_ov11(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov12() {
    Diff::new(entry!(0x00d4_7f90, registry::object_return_constant_ov12() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov13() {
    Diff::new(entry!(0x00d4_8360, registry::object_return_constant_ov13() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov14() {
    Diff::new(entry!(0x00d4_95f0, registry::object_return_constant_ov14() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov15() {
    Diff::new(entry!(0x00d5_84f0, registry::object_return_constant_ov15(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov16() {
    Diff::new(entry!(0x00d5_e0d0, registry::object_return_constant_ov16(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov17() {
    Diff::new(entry!(0x00d5_e0e0, registry::object_return_constant_ov17(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov18() {
    Diff::new(entry!(0x00d9_f6e0, registry::object_return_constant_ov18() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov19() {
    Diff::new(entry!(0x00da_0910, registry::object_return_constant_ov19() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov20() {
    Diff::new(entry!(0x00da_0950, registry::object_return_constant_ov20() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov21() {
    Diff::new(entry!(0x00da_0b20, registry::object_return_constant_ov21() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov22() {
    Diff::new(entry!(0x00dc_9e60, registry::object_return_constant_ov22() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov23() {
    Diff::new(entry!(0x00df_b590, registry::object_return_constant_ov23() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov24() {
    Diff::new(entry!(0x00df_b8d0, registry::object_return_constant_ov24() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov25() {
    Diff::new(entry!(0x00df_bb70, registry::object_return_constant_ov25() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov26() {
    Diff::new(entry!(0x00e3_c9d0, registry::object_return_constant_ov26(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov27() {
    Diff::new(entry!(0x00e3_ca00, registry::object_return_constant_ov27(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0), 0x11111111u32])
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov28() {
    Diff::new(entry!(0x00e6_0670, registry::object_return_constant_ov28() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_return_constant_ov29() {
    Diff::new(entry!(0x00e4_9030, registry::object_return_constant_ov29(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback() {
    Diff::new(entry!(
        0x00c6_c760,
        registry::object_empty_callback(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn hka_animation_clear_all_cache_keys() {
    Diff::new(entry!(
        0x00e2_f270,
        registry::hka_animation_clear_all_cache_keys(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hk_display_capsule_get_wireframe_geometry() {
    Diff::new(entry!(
        0x00d2_2db0,
        registry::hk_display_capsule_get_wireframe_geometry(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hk_display_convex_build_geometry() {
    Diff::new(entry!(
        0x00de_1d10,
        registry::hk_display_convex_build_geometry(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_display_cylinder_get_wireframe_geometry() {
    Diff::new(entry!(
        0x00d5_8500,
        registry::hk_display_cylinder_get_wireframe_geometry(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hk_display_sphere_get_wireframe_geometry() {
    Diff::new(entry!(
        0x00e0_af40,
        registry::hk_display_sphere_get_wireframe_geometry(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_allocator_reserve_pages_from_system_memory() {
    Diff::new(entry!(
        0x00d5_fab0,
        registry::hk_free_list_allocator_reserve_pages_from_system_memory(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hk_kd_tree_builder_sparse_writer_flush() {
    Diff::new(entry!(
        0x00df_3160,
        registry::hk_kd_tree_builder_sparse_writer_flush(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_memory_mesh_shape_unlock_section() {
    Diff::new(entry!(
        0x00e4_a020,
        registry::hk_memory_mesh_shape_unlock_section(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hk_memory_system_garbage_collect() {
    Diff::new(entry!(
        0x00cb_bff0,
        registry::hk_memory_system_garbage_collect(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_object_resource_get_imports_exports() {
    Diff::new(entry!(
        0x00e0_4e60,
        registry::hk_object_resource_get_imports_exports(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn check_determinism_ov2() {
    Diff::new(entry!(0x00d1_0ff0, registry::check_determinism_ov2(Ptr)))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn hk_load_velocity_accumulators() {
    Diff::new(entry!(
        0x00dc_ee70,
        registry::hk_load_velocity_accumulators(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_character_state_enter_state() {
    Diff::new(entry!(
        0x00cd_3b00,
        registry::hkp_character_state_enter_state(Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_character_state_leave_state() {
    Diff::new(entry!(
        0x00cd_3b10,
        registry::hkp_character_state_leave_state(Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpconstraintatom_empty_callback() {
    Diff::new(entry!(
        0x00d2_1d00,
        registry::hkpconstraintatom_empty_callback(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
            0x55555555u32,
            0x66666666u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities() {
    Diff::new(entry!(
        0x00d0_bc50,
        registry::hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(
            Ptr, u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent() {
    Diff::new(entry!(
        0x00d0_bcf0,
        registry::hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(
            Ptr, u32
        )
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_constraint_chain_instance_action_apply_action() {
    Diff::new(entry!(
        0x00e0_63c0,
        registry::hkp_constraint_chain_instance_action_apply_action(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn entity_added_callback() {
    Diff::new(entry!(
        0x00cf_2f90,
        registry::entity_added_callback(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn entity_deleted_callback() {
    Diff::new(entry!(
        0x00cf_2fa0,
        registry::entity_deleted_callback(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn shutdown_solver() {
    Diff::new(entry!(0x00d8_8300, registry::shutdown_solver()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_fixed_rigid_motion_set_step_position() {
    Diff::new(entry!(
        0x00d1_e130,
        registry::hkp_fixed_rigid_motion_set_step_position(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_fixed_rigid_motion_set_linear_velocity() {
    Diff::new(entry!(
        0x00d1_e140,
        registry::hkp_fixed_rigid_motion_set_linear_velocity(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_fixed_rigid_motion_set_angular_velocity() {
    Diff::new(entry!(
        0x00d1_e150,
        registry::hkp_fixed_rigid_motion_set_angular_velocity(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_gsk_base_agent_process_collision() {
    Diff::new(entry!(
        0x00da_be80,
        registry::hkp_gsk_base_agent_process_collision(Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_set_mass() {
    Diff::new(entry!(
        0x00d1_dec0,
        registry::hkp_keyframed_rigid_motion_set_mass(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_set_mass_inv() {
    Diff::new(entry!(
        0x00d1_ded0,
        registry::hkp_keyframed_rigid_motion_set_mass_inv(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_set_inertia_local() {
    Diff::new(entry!(
        0x00d1_dee0,
        registry::hkp_keyframed_rigid_motion_set_inertia_local(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_set_inertia_inv_local() {
    Diff::new(entry!(
        0x00d1_def0,
        registry::hkp_keyframed_rigid_motion_set_inertia_inv_local(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_apply_linear_impulse() {
    Diff::new(entry!(
        0x00d1_df00,
        registry::hkp_keyframed_rigid_motion_apply_linear_impulse(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_apply_point_impulse() {
    Diff::new(entry!(
        0x00d1_df10,
        registry::hkp_keyframed_rigid_motion_apply_point_impulse(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_apply_angular_impulse() {
    Diff::new(entry!(
        0x00d1_df20,
        registry::hkp_keyframed_rigid_motion_apply_angular_impulse(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_apply_force() {
    Diff::new(entry!(
        0x00d1_df30,
        registry::hkp_keyframed_rigid_motion_apply_force(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_apply_force_ov2() {
    Diff::new(entry!(
        0x00d1_df40,
        registry::hkp_keyframed_rigid_motion_apply_force_ov2(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_apply_torque() {
    Diff::new(entry!(
        0x00d1_df50,
        registry::hkp_keyframed_rigid_motion_apply_torque(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_set_step_position() {
    Diff::new(entry!(
        0x00d1_df60,
        registry::hkp_keyframed_rigid_motion_set_step_position(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_code_generator_validate_jump_commands() {
    Diff::new(entry!(
        0x00e0_6480,
        registry::hkp_mopp_code_generator_validate_jump_commands(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_shape_mediator_set_splitting_plane_directions() {
    Diff::new(entry!(
        0x00dd_51e0,
        registry::hkp_mopp_shape_mediator_set_splitting_plane_directions(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_multi_ray_shape_cast_ray_with_collector_impl() {
    Diff::new(entry!(
        0x00e3_c600,
        registry::hkp_multi_ray_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn assert_there_is_no_collision_information_for_agent() {
    Diff::new(entry!(
        0x00d0_2200,
        registry::assert_there_is_no_collision_information_for_agent(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn assert_there_is_no_collision_information_for_entities() {
    Diff::new(entry!(
        0x00d0_2210,
        registry::assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_phantom_agent_process_collision() {
    Diff::new(entry!(
        0x00d4_2700,
        registry::hkp_phantom_agent_process_collision(u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_phantom_agent_get_closest_points() {
    Diff::new(entry!(
        0x00d4_2750,
        registry::hkp_phantom_agent_get_closest_points(u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkpphantomagent_empty_callback() {
    Diff::new(entry!(
        0x00d4_2760,
        registry::hkpphantomagent_empty_callback(u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn hkp_phantom_agent_linear_cast() {
    Diff::new(entry!(
        0x00d4_2770,
        registry::hkp_phantom_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
            0x55555555u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hkp_phantom_callback_shape_cast_ray_with_collector_impl() {
    Diff::new(entry!(
        0x00c9_e390,
        registry::hkp_phantom_callback_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32, 0x33333333u32])
    .run()
    .assert_same();
}

#[test]
fn hkpshapecollection_empty_callback() {
    Diff::new(entry!(
        0x00d2_13f0,
        registry::hkpshapecollection_empty_callback(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn hkpshapecollection_empty_callback_ov2() {
    Diff::new(entry!(
        0x00d2_1400,
        registry::hkpshapecollection_empty_callback_ov2(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hkpsimulationisland_empty_callback() {
    Diff::new(entry!(
        0x00d0_7120,
        registry::hkpsimulationisland_empty_callback(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_solve_upload() {
    Diff::new(entry!(0x00d8_92d0, registry::hk_solve_upload()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkpspheretriangleagent_empty_callback() {
    Diff::new(entry!(
        0x00d3_dd00,
        registry::hkpspheretriangleagent_empty_callback(Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn hk_solver_allocator_block_free() {
    Diff::new(entry!(
        0x00d5_e890,
        registry::hk_solver_allocator_block_free(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32, 0x22222222u32])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback() {
    Diff::new(entry!(
        0x00cf_b060,
        registry::registry_empty_callback(u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov2() {
    Diff::new(entry!(
        0x00cf_c580,
        registry::object_empty_callback_ov2(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| {
        vec![
            c.word(0),
            0x11111111u32,
            0x22222222u32,
            0x33333333u32,
            0x44444444u32,
            0x55555555u32,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov3() {
    Diff::new(entry!(
        0x00d0_5db0,
        registry::object_empty_callback_ov3(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov4() {
    Diff::new(entry!(
        0x00d0_5de0,
        registry::object_empty_callback_ov4(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov5() {
    Diff::new(entry!(
        0x00d0_8370,
        registry::object_empty_callback_ov5(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov6() {
    Diff::new(entry!(
        0x00d0_8380,
        registry::object_empty_callback_ov6(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov7() {
    Diff::new(entry!(
        0x00d0_a2a0,
        registry::object_empty_callback_ov7(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov8() {
    Diff::new(entry!(
        0x00d0_b520,
        registry::object_empty_callback_ov8(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov9() {
    Diff::new(entry!(0x00d1_0760, registry::object_empty_callback_ov9()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov10() {
    Diff::new(entry!(0x00d1_0770, registry::object_empty_callback_ov10()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov11() {
    Diff::new(entry!(0x00d1_0780, registry::object_empty_callback_ov11()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn registry_empty_callback_ov2() {
    Diff::new(entry!(
        0x00d1_f100,
        registry::registry_empty_callback_ov2(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov3() {
    Diff::new(entry!(
        0x00d1_f120,
        registry::registry_empty_callback_ov3(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov4() {
    Diff::new(entry!(
        0x00d1_f170,
        registry::registry_empty_callback_ov4(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov12() {
    Diff::new(entry!(
        0x00d1_fa10,
        registry::object_empty_callback_ov12(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov13() {
    Diff::new(entry!(0x00d3_9090, registry::object_empty_callback_ov13()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn registry_empty_callback_ov5() {
    Diff::new(entry!(0x00d3_fde0, registry::registry_empty_callback_ov5()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn registry_empty_callback_ov6() {
    Diff::new(entry!(0x00d4_2780, registry::registry_empty_callback_ov6()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov14() {
    Diff::new(entry!(0x00d4_b150, registry::object_empty_callback_ov14()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov15() {
    Diff::new(entry!(0x00d4_b290, registry::object_empty_callback_ov15()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov16() {
    Diff::new(entry!(0x00d4_b2b0, registry::object_empty_callback_ov16()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov17() {
    Diff::new(entry!(0x00d4_b360, registry::object_empty_callback_ov17()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov18() {
    Diff::new(entry!(0x00d4_b370, registry::object_empty_callback_ov18()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn registry_empty_callback_ov7() {
    Diff::new(entry!(
        0x00d4_bef0,
        registry::registry_empty_callback_ov7(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov8() {
    Diff::new(entry!(
        0x00d6_add0,
        registry::registry_empty_callback_ov8(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov19() {
    Diff::new(entry!(
        0x00d8_7bd0,
        registry::object_empty_callback_ov19(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov20() {
    Diff::new(entry!(
        0x00d8_7be0,
        registry::object_empty_callback_ov20(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov21() {
    Diff::new(entry!(0x00da_0600, registry::object_empty_callback_ov21()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov22() {
    Diff::new(entry!(0x00da_0620, registry::object_empty_callback_ov22()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov23() {
    Diff::new(entry!(0x00da_0640, registry::object_empty_callback_ov23()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov24() {
    Diff::new(entry!(0x00da_0650, registry::object_empty_callback_ov24()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn hkp_material_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0960,
        registry::hkp_material_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_material_finish_loaded_object() {
    Diff::new(entry!(
        0x00da_0980,
        registry::hkp_material_finish_loaded_object(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hk_range_real_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0990,
        registry::hk_range_real_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_range_int32_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_09b0,
        registry::hk_range_int32_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_ui_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_09d0,
        registry::hk_ui_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_gizmo_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_09f0,
        registry::hk_gizmo_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_modeler_node_type_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0a10,
        registry::hk_modeler_node_type_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_link_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0a30,
        registry::hk_link_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_semantics_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0a50,
        registry::hk_semantics_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_description_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0a70,
        registry::hk_description_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_array_type_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0a90,
        registry::hk_array_type_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_data_object_type_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0ab0,
        registry::hk_data_object_type_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_documentation_attribute_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0ad0,
        registry::hk_documentation_attribute_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov25() {
    Diff::new(entry!(0x00da_2da0, registry::object_empty_callback_ov25()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn registry_empty_callback_ov9() {
    Diff::new(entry!(
        0x00dc_cb20,
        registry::registry_empty_callback_ov9(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov10() {
    Diff::new(entry!(
        0x00dc_cb40,
        registry::registry_empty_callback_ov10(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov26() {
    Diff::new(entry!(0x00dd_4b00, registry::object_empty_callback_ov26()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn registry_empty_callback_ov11() {
    Diff::new(entry!(
        0x00df_64a0,
        registry::registry_empty_callback_ov11(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov12() {
    Diff::new(entry!(
        0x00df_6540,
        registry::registry_empty_callback_ov12(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b250,
        registry::hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_mesh_section_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b350,
        registry::hk_mesh_section_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hk_mesh_section_cinfo_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b370,
        registry::hk_mesh_section_cinfo_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hka_key_frame_hierarchy_utility_control_data_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_b4b0,
        registry::hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(u32, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b4c0,
        registry::hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hka_key_frame_hierarchy_utility_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b4e0,
        registry::hka_key_frame_hierarchy_utility_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b500,
        registry::hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_quantization_format_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_b520,
        registry::hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(
            u32, u32
        )
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b530,
        registry::hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov13() {
    Diff::new(entry!(
        0x00df_b850,
        registry::registry_empty_callback_ov13(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn registry_empty_callback_ov14() {
    Diff::new(entry!(
        0x00df_b870,
        registry::registry_empty_callback_ov14(u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov27() {
    Diff::new(entry!(0x00df_b910, registry::object_empty_callback_ov27()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov28() {
    Diff::new(entry!(0x00df_b930, registry::object_empty_callback_ov28()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov29() {
    Diff::new(entry!(0x00df_b9c0, registry::object_empty_callback_ov29()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov30() {
    Diff::new(entry!(0x00df_bab0, registry::object_empty_callback_ov30()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov31() {
    Diff::new(entry!(0x00df_bb00, registry::object_empty_callback_ov31()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov32() {
    Diff::new(entry!(0x00df_bb10, registry::object_empty_callback_ov32()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn object_empty_callback_ov33() {
    Diff::new(entry!(
        0x00e3_60e0,
        registry::object_empty_callback_ov33(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov34() {
    Diff::new(entry!(
        0x00e4_67c0,
        registry::object_empty_callback_ov34(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov35() {
    Diff::new(entry!(0x00e5_cee0, registry::object_empty_callback_ov35()))
        .family(&HAVOK)
        .run()
        .assert_same();
}

#[test]
fn signedquaternion_empty_callback() {
    Diff::new(entry!(
        0x00e5_2f10,
        registry::signedquaternion_empty_callback()
    ))
    .family(&HAVOK)
    .run()
    .assert_same();
}

#[test]
fn signedquaternion_empty_callback_ov2() {
    Diff::new(entry!(
        0x00e5_2f20,
        registry::signedquaternion_empty_callback_ov2()
    ))
    .family(&HAVOK)
    .run()
    .assert_same();
}

#[test]
fn signedquaternion_empty_callback_ov3() {
    Diff::new(entry!(
        0x00e5_2f30,
        registry::signedquaternion_empty_callback_ov3()
    ))
    .family(&HAVOK)
    .run()
    .assert_same();
}

#[test]
fn object_empty_callback_ov36() {
    Diff::new(entry!(
        0x00e4_6e70,
        registry::object_empty_callback_ov36(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|_, c| vec![c.word(0), 0x11111111u32])
    .run()
    .assert_same();
}

#[test]
fn object_delete_from_offset_16() {
    Diff::new(entry!(0x00ca_4510, lifetime::object_delete_from_offset_16(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00ca_4a90]))
        .run()
        .assert_same();
}

#[test]
fn hkpbroadphaseviewer_delete_from_offset_32() {
    Diff::new(
        entry!(0x00d6_ad70, lifetime::hkpbroadphaseviewer_delete_from_offset_32(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_ac40]))
    .goes_by_address(&[0x00d6_ada0])
    .run()
    .assert_same();
}

#[test]
fn hkpbroadphaseviewer_delete_from_offset_8() {
    Diff::new(
        entry!(0x00d6_ad80, lifetime::hkpbroadphaseviewer_delete_from_offset_8(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_ac40]))
    .goes_by_address(&[0x00d6_ada0])
    .run()
    .assert_same();
}

#[test]
fn hkpbroadphaseviewer_delete_from_offset_40() {
    Diff::new(
        entry!(0x00d6_ad90, lifetime::hkpbroadphaseviewer_delete_from_offset_40(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_ac40]))
    .goes_by_address(&[0x00d6_ada0])
    .run()
    .assert_same();
}

#[test]
fn hkpconstrainedsystemfilter_delete_from_offset_8() {
    Diff::new(entry!(0x00df_fb30, lifetime::hkpconstrainedsystemfilter_delete_from_offset_8(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_fb00])).run().assert_same();
}

#[test]
fn hkpconstrainedsystemfilter_delete_from_offset_16() {
    Diff::new(entry!(0x00df_fb50, lifetime::hkpconstrainedsystemfilter_delete_from_offset_16(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_fb00])).run().assert_same();
}

#[test]
fn hkpconstrainedsystemfilterclass_delete_from_offset_12() {
    Diff::new(entry!(0x00df_fb40, lifetime::hkpconstrainedsystemfilterclass_delete_from_offset_12(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_fb00])).run().assert_same();
}

#[test]
fn hkpconstraintcollisionfilter_delete_from_offset_20() {
    Diff::new(entry!(0x00d8_7fc0, lifetime::hkpconstraintcollisionfilter_delete_from_offset_20(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d8_7bf0])).goes_by_address(&[0x00d8_8000]).run().assert_same();
}

#[test]
fn hkpconstraintcollisionfilter_delete_from_offset_8() {
    Diff::new(entry!(0x00d8_7fd0, lifetime::hkpconstraintcollisionfilter_delete_from_offset_8(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d8_7bf0])).goes_by_address(&[0x00d8_8000]).run().assert_same();
}

#[test]
fn hkpconstraintcollisionfilter_delete_from_offset_12() {
    Diff::new(entry!(0x00d8_7fe0, lifetime::hkpconstraintcollisionfilter_delete_from_offset_12(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d8_7bf0])).goes_by_address(&[0x00d8_8000]).run().assert_same();
}

#[test]
fn hkpconstraintcollisionfilter_delete_from_offset_16() {
    Diff::new(entry!(0x00d8_7ff0, lifetime::hkpconstraintcollisionfilter_delete_from_offset_16(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d8_7bf0])).goes_by_address(&[0x00d8_8000]).run().assert_same();
}

#[test]
fn hkpconstraintviewer_delete_from_offset_32() {
    Diff::new(
        entry!(0x00d6_9ac0, lifetime::hkpconstraintviewer_delete_from_offset_32(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_9920]))
    .goes_by_address(&[0x00d6_9af0])
    .run()
    .assert_same();
}

#[test]
fn hkpconstraintviewer_delete_from_offset_8() {
    Diff::new(
        entry!(0x00d6_9ad0, lifetime::hkpconstraintviewer_delete_from_offset_8(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_9920]))
    .goes_by_address(&[0x00d6_9af0])
    .run()
    .assert_same();
}

#[test]
fn hkpconstraintviewer_delete_from_offset_40() {
    Diff::new(
        entry!(0x00d6_9ae0, lifetime::hkpconstraintviewer_delete_from_offset_40(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_9920]))
    .goes_by_address(&[0x00d6_9af0])
    .run()
    .assert_same();
}

#[test]
fn hkpdisableentitycollisionfilter_delete_from_offset_8() {
    Diff::new(entry!(0x00df_f960, lifetime::hkpdisableentitycollisionfilter_delete_from_offset_8(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_f930])).run().assert_same();
}

#[test]
fn hkpdisableentitycollisionfilter_delete_from_offset_16() {
    Diff::new(entry!(0x00df_f980, lifetime::hkpdisableentitycollisionfilter_delete_from_offset_16(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_f930])).run().assert_same();
}

#[test]
fn hkpdisableentitycollisionfilterclass_delete_from_offset_12() {
    Diff::new(entry!(0x00df_f970, lifetime::hkpdisableentitycollisionfilterclass_delete_from_offset_12(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00df_f930])).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_delete_from_offset_8() {
    Diff::new(entry!(0x00e0_0980, lifetime::hkplinearparametriccurveclass_delete_from_offset_8(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_8740])).goes_by_address(&[0x00e0_0990]).run().assert_same();
}

#[test]
fn hkplinearparametriccurveclass_delete_from_offset_16() {
    Diff::new(entry!(0x00e0_1040, lifetime::hkplinearparametriccurveclass_delete_from_offset_16(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00e4_90d0])).goes_by_address(&[0x00e0_1010]).run().assert_same();
}

#[test]
fn hkpmidphaseviewer_delete_from_offset_32() {
    Diff::new(
        entry!(0x00d6_a880, lifetime::hkpmidphaseviewer_delete_from_offset_32(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a750]))
    .goes_by_address(&[0x00d6_a8b0])
    .run()
    .assert_same();
}

#[test]
fn hkpmidphaseviewer_delete_from_offset_8() {
    Diff::new(
        entry!(0x00d6_a890, lifetime::hkpmidphaseviewer_delete_from_offset_8(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a750]))
    .goes_by_address(&[0x00d6_a8b0])
    .run()
    .assert_same();
}

#[test]
fn hkpmidphaseviewer_delete_from_offset_40() {
    Diff::new(
        entry!(0x00d6_a8a0, lifetime::hkpmidphaseviewer_delete_from_offset_40(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a750]))
    .goes_by_address(&[0x00d6_a8b0])
    .run()
    .assert_same();
}

#[test]
fn hkpprojectilegun_delete_from_offset_8() {
    Diff::new(
        entry!(0x00e4_50a0, lifetime::hkpprojectilegun_delete_from_offset_8(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e4_4e70]))
    .goes_by_address(&[0x00e4_50c0])
    .run()
    .assert_same();
}

#[test]
fn hkpsimulationislandviewer_delete_from_offset_32() {
    Diff::new(entry!(0x00d6_51f0, lifetime::hkpsimulationislandviewer_delete_from_offset_32(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d6_4ae0])).goes_by_address(&[0x00d6_5220]).run().assert_same();
}

#[test]
fn hkpsimulationislandviewer_delete_from_offset_8() {
    Diff::new(entry!(0x00d6_5200, lifetime::hkpsimulationislandviewer_delete_from_offset_8(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d6_4ae0])).goes_by_address(&[0x00d6_5220]).run().assert_same();
}

#[test]
fn hkpsimulationislandviewer_delete_from_offset_40() {
    Diff::new(entry!(0x00d6_5210, lifetime::hkpsimulationislandviewer_delete_from_offset_40(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d6_4ae0])).goes_by_address(&[0x00d6_5220]).run().assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_delete_from_offset_16() {
    Diff::new(entry!(0x00d4_ad50, lifetime::hkpstorageextendedmeshshape_delete_from_offset_16(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d4_9cb0])).goes_by_address(&[0x00d4_aec0]).run().assert_same();
}

#[test]
fn hkptoicontactpointviewer_delete_from_offset_32() {
    Diff::new(entry!(0x00d6_8710, lifetime::hkptoicontactpointviewer_delete_from_offset_32(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d6_8350])).goes_by_address(&[0x00d6_8740]).run().assert_same();
}

#[test]
fn hkptoicontactpointviewer_delete_from_offset_8() {
    Diff::new(entry!(0x00d6_8720, lifetime::hkptoicontactpointviewer_delete_from_offset_8(Ptr, u32) -> u32)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d6_8350])).goes_by_address(&[0x00d6_8740]).run().assert_same();
}

#[test]
fn hkpweldingviewer_delete_from_offset_32() {
    Diff::new(
        entry!(0x00d6_2e90, lifetime::hkpweldingviewer_delete_from_offset_32(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2720]))
    .goes_by_address(&[0x00d6_2ec0])
    .run()
    .assert_same();
}

#[test]
fn hkpweldingviewer_delete_from_offset_8() {
    Diff::new(
        entry!(0x00d6_2ea0, lifetime::hkpweldingviewer_delete_from_offset_8(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2720]))
    .goes_by_address(&[0x00d6_2ec0])
    .run()
    .assert_same();
}

#[test]
fn hkpweldingviewer_delete_from_offset_40() {
    Diff::new(
        entry!(0x00d6_2eb0, lifetime::hkpweldingviewer_delete_from_offset_40(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2720]))
    .goes_by_address(&[0x00d6_2ec0])
    .run()
    .assert_same();
}

#[test]
fn hkstatisticsprocess_delete_from_offset_8() {
    Diff::new(
        entry!(0x00dd_c830, lifetime::hkstatisticsprocess_delete_from_offset_8(Ptr, u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_c0b0]))
    .goes_by_address(&[0x00dd_c840])
    .run()
    .assert_same();
}

#[test]
fn object_delete_from_offset_88() {
    Diff::new(entry!(0x00cd_28a0, lifetime::object_delete_from_offset_88(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00cd_2900])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_92() {
    Diff::new(entry!(0x00cd_28b0, lifetime::object_delete_from_offset_92(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00cd_2900])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_96() {
    Diff::new(entry!(0x00cd_28c0, lifetime::object_delete_from_offset_96(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00cd_2900])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_100() {
    Diff::new(entry!(0x00cd_28d0, lifetime::object_delete_from_offset_100(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00cd_2900])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8() {
    Diff::new(entry!(0x00cd_28e0, lifetime::object_delete_from_offset_8(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00cd_2900])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_104() {
    Diff::new(entry!(0x00cd_28f0, lifetime::object_delete_from_offset_104(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cd_2690]))
        .goes_by_address(&[0x00cd_2900])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov2() {
    Diff::new(entry!(0x00cf_5820, lifetime::object_delete_from_offset_16_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cf_5750]))
        .goes_by_address(&[0x00cf_5890])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_4() {
    Diff::new(entry!(0x00d0_a1d0, lifetime::object_delete_from_offset_4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_a1a0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_20() {
    Diff::new(entry!(0x00d0_a200, lifetime::object_delete_from_offset_20(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_8e80]))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_24() {
    Diff::new(entry!(0x00d0_a210, lifetime::object_delete_from_offset_24(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_8e80]))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_28() {
    Diff::new(entry!(0x00d0_a220, lifetime::object_delete_from_offset_28(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_8e80]))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32() {
    Diff::new(entry!(0x00d0_a230, lifetime::object_delete_from_offset_32(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_8e80]))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_20_ov2() {
    Diff::new(entry!(0x00d0_ada0, lifetime::object_delete_from_offset_20_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_a4f0]))
        .goes_by_address(&[0x00d0_adc0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_24_ov2() {
    Diff::new(entry!(0x00d0_adb0, lifetime::object_delete_from_offset_24_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_a4f0]))
        .goes_by_address(&[0x00d0_adc0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov2() {
    Diff::new(entry!(0x00d0_b1c0, lifetime::object_delete_from_offset_8_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_b1e0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_12() {
    Diff::new(entry!(0x00d0_b1d0, lifetime::object_delete_from_offset_12(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_b1e0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov3() {
    Diff::new(entry!(0x00d0_bbc0, lifetime::object_delete_from_offset_8_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_bb20]))
        .goes_by_address(&[0x00d0_bbf0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_12_ov2() {
    Diff::new(entry!(0x00d0_bbd0, lifetime::object_delete_from_offset_12_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_bb20]))
        .goes_by_address(&[0x00d0_bbf0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov3() {
    Diff::new(entry!(0x00d0_bbe0, lifetime::object_delete_from_offset_16_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_bb20]))
        .goes_by_address(&[0x00d0_bbf0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov4() {
    Diff::new(entry!(0x00d2_6870, lifetime::object_delete_from_offset_16_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d2_6760]))
        .goes_by_address(&[0x00d2_6880])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov5() {
    Diff::new(entry!(0x00d4_bdf0, lifetime::object_delete_from_offset_16_ov5(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_b400]))
        .goes_by_address(&[0x00d4_be00])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov6() {
    Diff::new(entry!(0x00d5_7110, lifetime::object_delete_from_offset_16_ov6(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_6e00]))
        .goes_by_address(&[0x00d5_7120])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_20_ov3() {
    Diff::new(entry!(0x00d5_e840, lifetime::object_delete_from_offset_20_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d5_e7c0]))
        .goes_by_address(&[0x00d5_e850])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_12_ov3() {
    Diff::new(entry!(0x00d6_1220, lifetime::object_delete_from_offset_12_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_10e0]))
        .goes_by_address(&[0x00d6_1260])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov4() {
    Diff::new(entry!(0x00d6_1230, lifetime::object_delete_from_offset_8_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_10e0]))
        .goes_by_address(&[0x00d6_1260])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov5() {
    Diff::new(entry!(0x00d6_3230, lifetime::object_delete_from_offset_8_ov5(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2fe0]))
        .goes_by_address(&[0x00d6_3250])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov2() {
    Diff::new(entry!(0x00d6_3240, lifetime::object_delete_from_offset_32_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_2fe0]))
        .goes_by_address(&[0x00d6_3250])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov3() {
    Diff::new(entry!(0x00d6_3430, lifetime::object_delete_from_offset_32_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3340]))
        .goes_by_address(&[0x00d6_3450])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov6() {
    Diff::new(entry!(0x00d6_3440, lifetime::object_delete_from_offset_8_ov6(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3340]))
        .goes_by_address(&[0x00d6_3450])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov4() {
    Diff::new(entry!(0x00d6_3dd0, lifetime::object_delete_from_offset_32_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3cb0]))
        .goes_by_address(&[0x00d6_3e10])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov7() {
    Diff::new(entry!(0x00d6_3de0, lifetime::object_delete_from_offset_8_ov7(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3cb0]))
        .goes_by_address(&[0x00d6_3e10])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40() {
    Diff::new(entry!(0x00d6_3df0, lifetime::object_delete_from_offset_40(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3cb0]))
        .goes_by_address(&[0x00d6_3e10])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44() {
    Diff::new(entry!(0x00d6_3e00, lifetime::object_delete_from_offset_44(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_3cb0]))
        .goes_by_address(&[0x00d6_3e10])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov8() {
    Diff::new(entry!(0x00d6_4980, lifetime::object_delete_from_offset_8_ov8(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_48c0]))
        .goes_by_address(&[0x00d6_49c0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov2() {
    Diff::new(entry!(0x00d6_4990, lifetime::object_delete_from_offset_40_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_48c0]))
        .goes_by_address(&[0x00d6_49c0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov2() {
    Diff::new(entry!(0x00d6_49a0, lifetime::object_delete_from_offset_44_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_48c0]))
        .goes_by_address(&[0x00d6_49c0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov5() {
    Diff::new(entry!(0x00d6_49b0, lifetime::object_delete_from_offset_32_ov5(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_48c0]))
        .goes_by_address(&[0x00d6_49c0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov6() {
    Diff::new(entry!(0x00d6_61e0, lifetime::object_delete_from_offset_32_ov6(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6080]))
        .goes_by_address(&[0x00d6_6220])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov9() {
    Diff::new(entry!(0x00d6_61f0, lifetime::object_delete_from_offset_8_ov9(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6080]))
        .goes_by_address(&[0x00d6_6220])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov3() {
    Diff::new(entry!(0x00d6_6200, lifetime::object_delete_from_offset_40_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6080]))
        .goes_by_address(&[0x00d6_6220])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov3() {
    Diff::new(entry!(0x00d6_6210, lifetime::object_delete_from_offset_44_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6080]))
        .goes_by_address(&[0x00d6_6220])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov7() {
    Diff::new(entry!(0x00d6_6b20, lifetime::object_delete_from_offset_32_ov7(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6490]))
        .goes_by_address(&[0x00d6_6b60])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov10() {
    Diff::new(entry!(0x00d6_6b30, lifetime::object_delete_from_offset_8_ov10(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6490]))
        .goes_by_address(&[0x00d6_6b60])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov4() {
    Diff::new(entry!(0x00d6_6b40, lifetime::object_delete_from_offset_40_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6490]))
        .goes_by_address(&[0x00d6_6b60])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov4() {
    Diff::new(entry!(0x00d6_6b50, lifetime::object_delete_from_offset_44_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6490]))
        .goes_by_address(&[0x00d6_6b60])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov8() {
    Diff::new(entry!(0x00d6_6ee0, lifetime::object_delete_from_offset_32_ov8(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6cd0]))
        .goes_by_address(&[0x00d6_6f00])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov11() {
    Diff::new(entry!(0x00d6_6ef0, lifetime::object_delete_from_offset_8_ov11(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_6cd0]))
        .goes_by_address(&[0x00d6_6f00])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov5() {
    Diff::new(entry!(0x00d6_78f0, lifetime::object_delete_from_offset_44_ov5(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7250]))
        .goes_by_address(&[0x00d6_7930])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov9() {
    Diff::new(entry!(0x00d6_7900, lifetime::object_delete_from_offset_32_ov9(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7250]))
        .goes_by_address(&[0x00d6_7930])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov12() {
    Diff::new(entry!(0x00d6_7910, lifetime::object_delete_from_offset_8_ov12(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7250]))
        .goes_by_address(&[0x00d6_7930])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov5() {
    Diff::new(entry!(0x00d6_7920, lifetime::object_delete_from_offset_40_ov5(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7250]))
        .goes_by_address(&[0x00d6_7930])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov10() {
    Diff::new(entry!(0x00d6_81e0, lifetime::object_delete_from_offset_32_ov10(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7fa0]))
        .goes_by_address(&[0x00d6_8230])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov13() {
    Diff::new(entry!(0x00d6_81f0, lifetime::object_delete_from_offset_8_ov13(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7fa0]))
        .goes_by_address(&[0x00d6_8230])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov6() {
    Diff::new(entry!(0x00d6_8200, lifetime::object_delete_from_offset_40_ov6(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7fa0]))
        .goes_by_address(&[0x00d6_8230])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov6() {
    Diff::new(entry!(0x00d6_8210, lifetime::object_delete_from_offset_44_ov6(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7fa0]))
        .goes_by_address(&[0x00d6_8230])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_48() {
    Diff::new(entry!(0x00d6_8220, lifetime::object_delete_from_offset_48(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_7fa0]))
        .goes_by_address(&[0x00d6_8230])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov7() {
    Diff::new(entry!(0x00d6_8730, lifetime::object_delete_from_offset_40_ov7(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_8350]))
        .goes_by_address(&[0x00d6_8740])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov14() {
    Diff::new(entry!(0x00d6_8830, lifetime::object_delete_from_offset_8_ov14(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_2a40]))
        .goes_by_address(&[0x00d6_8910])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov11() {
    Diff::new(entry!(0x00d6_8900, lifetime::object_delete_from_offset_32_ov11(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_2a40]))
        .goes_by_address(&[0x00d6_8910])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov12() {
    Diff::new(entry!(0x00d6_9190, lifetime::object_delete_from_offset_32_ov12(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_90d0]))
        .goes_by_address(&[0x00d6_91d0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov15() {
    Diff::new(entry!(0x00d6_91a0, lifetime::object_delete_from_offset_8_ov15(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_90d0]))
        .goes_by_address(&[0x00d6_91d0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov8() {
    Diff::new(entry!(0x00d6_91b0, lifetime::object_delete_from_offset_40_ov8(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_90d0]))
        .goes_by_address(&[0x00d6_91d0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov7() {
    Diff::new(entry!(0x00d6_91c0, lifetime::object_delete_from_offset_44_ov7(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_90d0]))
        .goes_by_address(&[0x00d6_91d0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov16() {
    Diff::new(entry!(0x00d6_a1b0, lifetime::object_delete_from_offset_8_ov16(Ptr, u32) -> u32))
        .family_with_doubles(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a0a0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov9() {
    Diff::new(entry!(0x00d6_a1c0, lifetime::object_delete_from_offset_40_ov9(Ptr, u32) -> u32))
        .family_with_doubles(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a0a0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_44_ov8() {
    Diff::new(entry!(0x00d6_a1d0, lifetime::object_delete_from_offset_44_ov8(Ptr, u32) -> u32))
        .family_with_doubles(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a0a0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov13() {
    Diff::new(entry!(0x00d6_a1e0, lifetime::object_delete_from_offset_32_ov13(Ptr, u32) -> u32))
        .family_with_doubles(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d6_a0a0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_64() {
    Diff::new(entry!(0x00d8_8030, lifetime::object_delete_from_offset_64(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d8_7bf0]))
        .goes_by_address(&[0x00d8_8000])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov17() {
    Diff::new(entry!(0x00d9_ee10, lifetime::object_delete_from_offset_8_ov17(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d0_b0d0]))
        .goes_by_address(&[0x00d9_ee20])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov7() {
    Diff::new(entry!(0x00dc_d470, lifetime::object_delete_from_offset_16_ov7(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00d4_bd60]))
        .goes_by_address(&[0x00dc_d480])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov18() {
    Diff::new(entry!(0x00dd_a650, lifetime::object_delete_from_offset_8_ov18(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_9d20]))
        .goes_by_address(&[0x00dd_a660])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov19() {
    Diff::new(entry!(0x00dd_bec0, lifetime::object_delete_from_offset_8_ov19(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_b670]))
        .goes_by_address(&[0x00dd_bed0])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov14() {
    Diff::new(entry!(0x00dd_cbf0, lifetime::object_delete_from_offset_32_ov14(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_cb50]))
        .goes_by_address(&[0x00dd_cc10])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov20() {
    Diff::new(entry!(0x00dd_cc00, lifetime::object_delete_from_offset_8_ov20(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_cb50]))
        .goes_by_address(&[0x00dd_cc10])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_32_ov15() {
    Diff::new(entry!(0x00dd_cd50, lifetime::object_delete_from_offset_32_ov15(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_cc60]))
        .goes_by_address(&[0x00dd_cd70])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov21() {
    Diff::new(entry!(0x00dd_cd60, lifetime::object_delete_from_offset_8_ov21(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00dd_cc60]))
        .goes_by_address(&[0x00dd_cd70])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_40_ov10() {
    Diff::new(entry!(0x00de_3040, lifetime::object_delete_from_offset_40_ov10(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_2a40]))
        .goes_by_address(&[0x00d6_8910])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov22() {
    Diff::new(entry!(0x00de_f4c0, lifetime::object_delete_from_offset_8_ov22(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_f160]))
        .goes_by_address(&[0x00de_f500])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_12_ov4() {
    Diff::new(entry!(0x00de_f4d0, lifetime::object_delete_from_offset_12_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_f160]))
        .goes_by_address(&[0x00de_f500])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov8() {
    Diff::new(entry!(0x00de_f4e0, lifetime::object_delete_from_offset_16_ov8(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_f160]))
        .goes_by_address(&[0x00de_f500])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_20_ov4() {
    Diff::new(entry!(0x00de_f4f0, lifetime::object_delete_from_offset_20_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00de_f160]))
        .goes_by_address(&[0x00de_f500])
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_4_ov2() {
    Diff::new(entry!(0x00df_6db0, lifetime::object_delete_from_offset_4_ov2(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_6dd0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov23() {
    Diff::new(entry!(0x00df_6dc0, lifetime::object_delete_from_offset_8_ov23(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_6dd0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_4_ov3() {
    Diff::new(entry!(0x00df_7190, lifetime::object_delete_from_offset_4_ov3(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_71d0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov24() {
    Diff::new(entry!(0x00df_71a0, lifetime::object_delete_from_offset_8_ov24(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_71d0]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_12_ov5() {
    Diff::new(entry!(0x00df_8930, lifetime::object_delete_from_offset_12_ov5(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_9470]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_4_ov4() {
    Diff::new(entry!(0x00df_8940, lifetime::object_delete_from_offset_4_ov4(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_9470]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_8_ov25() {
    Diff::new(entry!(0x00df_8950, lifetime::object_delete_from_offset_8_ov25(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00df_9470]))
        .run()
        .assert_same();
}

#[test]
fn object_delete_from_offset_16_ov9() {
    Diff::new(entry!(0x00e3_dc40, lifetime::object_delete_from_offset_16_ov9(Ptr, u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| lifetime_args(e, c.word(0), &[0x00e3_dc50]))
        .goes_by_address(&[0x00e3_deb0])
        .run()
        .assert_same();
}

#[test]
fn bhk_dashpot_action_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_3a30, lifetime::bhk_dashpot_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_39b0,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_extended_mesh_shape_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_c420, lifetime::bhk_extended_mesh_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_bc00,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_extended_mesh_shape_data_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_cfb0, lifetime::bhk_extended_mesh_shape_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_c720,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_extra_data_scalar_deleting_destructor() {
    Diff::new(
        entry!(0x00cc_1f60, lifetime::bhk_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cc_1e40, 0x00aa_1460]))
    .run()
    .assert_same();
}

#[test]
fn bhk_generic_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_7da0, lifetime::bhk_generic_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d5_0020,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_fixed_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_7e50, lifetime::bhk_fixed_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_7d00,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_hinge_limits_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_8500, lifetime::bhk_hinge_limits_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_8480,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_malleable_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00ca_9920, lifetime::bhk_malleable_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00ca_9860,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_motor_action_scalar_deleting_destructor() {
    Diff::new(
        entry!(0x00cc_3300, lifetime::bhk_motor_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00cc_3270, 0x00aa_1460]))
    .run()
    .assert_same();
}

#[test]
fn bhk_orient_hinged_body_action_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cb_8480, lifetime::bhk_orient_hinged_body_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cb_83f0,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_packed_ni_tri_strips_shape_scalar_deleting_destructor() {
    Diff::new(entry!(0x00ca_5340, lifetime::bhk_packed_ni_tri_strips_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00ca_5290,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_height_field_shape_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_b160, lifetime::bhk_height_field_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00d5_4e60,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ragdoll_share_data_scalar_deleting_destructor() {
    Diff::new(entry!(0x00c7_a8b0, lifetime::bhk_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00c7_6240,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ball_and_socket_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cb_9b60, lifetime::bhk_ball_and_socket_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family_with_doubles(&HAVOK).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_9640,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ragdoll_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cb_9c10, lifetime::bhk_ragdoll_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_66b0,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ragdoll_template_data_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cb_a6d0, lifetime::bhk_ragdoll_template_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cb_a1d0,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ragdoll_template_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cb_b130, lifetime::bhk_ragdoll_template_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cb_af90,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_prismatic_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_74e0, lifetime::bhk_prismatic_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_7450,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ragdoll_limits_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_5f10, lifetime::bhk_ragdoll_limits_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_5e60,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_ref_object_scalar_deleting_destructor() {
    Diff::new(
        entry!(0x00c8_7dc0, lifetime::bhk_ref_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c8_7d20, 0x00aa_1460]))
    .run()
    .assert_same();
}

#[test]
fn bhk_binary_action_scalar_deleting_destructor() {
    Diff::new(entry!(0x00c8_a7e0, lifetime::bhk_binary_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family_with_doubles(&HAVOK).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00c8_a720,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_spring_action_scalar_deleting_destructor() {
    Diff::new(entry!(0x00cc_2b40, lifetime::bhk_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00cc_2ac0,0x00aa_1460])).run().assert_same();
}

#[test]
fn hk_packed_ni_tri_strips_data_scalar_deleting_destructor() {
    Diff::new(entry!(0x00ca_3980, lifetime::hk_packed_ni_tri_strips_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00ca_3570,0x00aa_1460])).run().assert_same();
}

#[test]
fn bhk_limited_hinge_constraint_scalar_deleting_destructor() {
    Diff::new(entry!(0x00c8_8410, lifetime::bhk_limited_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).inputs(MODES).setup(|e,c|lifetime_args(e,c.word(0),&[0x00ca_a140,0x00aa_1460])).run().assert_same();
}

#[test]
fn weapon_object_scalar_deleting_destructor() {
    Diff::new(
        entry!(0x00c8_8a20, lifetime::weapon_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .inputs(MODES)
    .setup(|e, c| lifetime_args(e, c.word(0), &[0x00c8_8930, 0x00aa_1460]))
    .run()
    .assert_same();
}

#[test]
fn hka_spline_compressed_animation_get_num_original_frames() {
    Diff::new(entry!(0x00e3_2ec0, fields::hka_spline_compressed_animation_get_num_original_frames(Ptr) -> u32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),1)).run().assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_get_num_original_frames() {
    Diff::new(entry!(0x00e2_f8b0, fields::hka_wavelet_compressed_animation_get_num_original_frames(Ptr) -> u32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),1)).run().assert_same();
}

#[test]
fn hk_class_get_parent() {
    Diff::new(entry!(0x00d4_6d50, fields::hk_class_get_parent(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_parent_ov2() {
    Diff::new(entry!(0x00d4_6d60, fields::hk_class_get_parent_ov2(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_described_version() {
    Diff::new(entry!(0x00d4_7120, fields::hk_class_get_described_version(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_member_get_struct_class() {
    Diff::new(entry!(0x00d8_6910, fields::hk_class_member_get_struct_class(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_member_get_class() {
    Diff::new(entry!(0x00d8_6920, fields::hk_class_member_get_class(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkclassmember_read_field_8() {
    Diff::new(entry!(0x00d8_6930, fields::hkclassmember_read_field_8(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_member_accessor_get_class_member() {
    Diff::new(entry!(0x00d8_7370, fields::hk_class_member_accessor_get_class_member(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_free_list_allocator_get_memory_soft_limit() {
    Diff::new(
        entry!(0x00d5_fba0, fields::hk_free_list_allocator_get_memory_soft_limit(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hk_simple_localframe_get_parent_frame() {
    Diff::new(entry!(0x00da_0840, fields::hk_simple_localframe_get_parent_frame(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hknativepackfileutils_read_field_20() {
    Diff::new(
        entry!(0x00dc_0ec0, fields::hknativepackfileutils_read_field_20(Ptr, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 3))
    .run()
    .assert_same();
}

#[test]
fn hk_oarchive_get_stream_writer() {
    Diff::new(entry!(0x00d6_0800, fields::hk_oarchive_get_stream_writer(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_offset_only_stream_writer_tell() {
    Diff::new(entry!(0x00e0_2ee0, fields::hk_offset_only_stream_writer_tell(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested() {
    Diff::new(entry!(0x00e4_8260, fields::hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested(Ptr) -> u32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),1)).run().assert_same();
}

#[test]
fn hkp_mopp_cached_shape_mediator_get_num_primitives() {
    Diff::new(
        entry!(0x00dd_5660, fields::hkp_mopp_cached_shape_mediator_get_num_primitives(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkpmoppdefaultassembler_read_field_64() {
    Diff::new(entry!(0x00e0_9630, fields::hkpmoppdefaultassembler_read_field_64(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkp_mopp_shape_mediator_get_num_primitives() {
    Diff::new(entry!(0x00dd_5290, fields::hkp_mopp_shape_mediator_get_num_primitives(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkp_single_shape_container_get_child_shape() {
    Diff::new(entry!(0x00d1_f210, fields::hkp_single_shape_container_get_child_shape(Ptr, u32, Ptr) -> u32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),3)).run().assert_same();
}

#[test]
fn hk_memory_resource_handle_get_object() {
    Diff::new(entry!(0x00e2_df50, fields::hk_memory_resource_handle_get_object(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_memory_resource_container_get_num_containers() {
    Diff::new(
        entry!(0x00e2_df70, fields::hk_memory_resource_container_get_num_containers(Ptr) -> u32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkpworldobject_read_field_136() {
    Diff::new(entry!(0x00cd_2a00, fields::hkpworldobject_read_field_136(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_static_class_name_registry_get_name() {
    Diff::new(entry!(0x00db_7a70, fields::hk_static_class_name_registry_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_read_field_52() {
    Diff::new(entry!(0x00d5_e2d0, fields::object_read_field_52(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word() {
    Diff::new(entry!(0x00cf_6980, fields::registry_virtual_cleanup_word(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov2() {
    Diff::new(entry!(0x00d1_f150, fields::registry_virtual_cleanup_word_ov2(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov3() {
    Diff::new(entry!(0x00d4_8330, fields::registry_virtual_cleanup_word_ov3(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov4() {
    Diff::new(entry!(0x00d4_9510, fields::registry_virtual_cleanup_word_ov4(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov5() {
    Diff::new(entry!(0x00d4_9580, fields::registry_virtual_cleanup_word_ov5(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word() {
    Diff::new(entry!(0x00d4_b190, fields::object_virtual_cleanup_word(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov2() {
    Diff::new(entry!(0x00d4_b1f0, fields::object_virtual_cleanup_word_ov2(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov3() {
    Diff::new(entry!(0x00d4_b250, fields::object_virtual_cleanup_word_ov3(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov4() {
    Diff::new(entry!(0x00d4_b320, fields::object_virtual_cleanup_word_ov4(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov6() {
    Diff::new(entry!(0x00d4_be50, fields::registry_virtual_cleanup_word_ov6(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov7() {
    Diff::new(entry!(0x00d4_beb0, fields::registry_virtual_cleanup_word_ov7(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov8() {
    Diff::new(entry!(0x00d4_bf30, fields::registry_virtual_cleanup_word_ov8(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov9() {
    Diff::new(entry!(0x00d6_adf0, fields::registry_virtual_cleanup_word_ov9(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov10() {
    Diff::new(entry!(0x00d6_aeb0, fields::registry_virtual_cleanup_word_ov10(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov5() {
    Diff::new(entry!(0x00da_0720, fields::object_virtual_cleanup_word_ov5(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov6() {
    Diff::new(entry!(0x00da_0740, fields::object_virtual_cleanup_word_ov6(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov11() {
    Diff::new(entry!(0x00db_7c00, fields::registry_virtual_cleanup_word_ov11(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov12() {
    Diff::new(entry!(0x00dc_ed30, fields::registry_virtual_cleanup_word_ov12(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov13() {
    Diff::new(entry!(0x00df_6460, fields::registry_virtual_cleanup_word_ov13(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_virtual_cleanup_word_ov14() {
    Diff::new(entry!(0x00df_b890, fields::registry_virtual_cleanup_word_ov14(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov7() {
    Diff::new(entry!(0x00df_b9a0, fields::object_virtual_cleanup_word_ov7(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov8() {
    Diff::new(entry!(0x00df_ba70, fields::object_virtual_cleanup_word_ov8(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_virtual_cleanup_word_ov9() {
    Diff::new(entry!(0x00df_bb30, fields::object_virtual_cleanup_word_ov9(Ptr) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkpbroadphaseviewer_create_viewer() {
    Diff::new(entry!(0x00d6_ad00, lifetime::hkpbroadphaseviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_a940]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpconstraintviewer_create_viewer() {
    Diff::new(entry!(0x00d6_99c0, lifetime::hkpconstraintviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_98b0]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpconvexradiusviewer_create_viewer() {
    Diff::new(entry!(0x00d6_8e00, lifetime::hkpconvexradiusviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_8b90]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpmidphaseviewer_create_viewer() {
    Diff::new(entry!(0x00d6_a810, lifetime::hkpmidphaseviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_a280]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpmousepickingviewer_create_viewer() {
    Diff::new(entry!(0x00d6_6c50, lifetime::hkpmousepickingviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_6b90]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpphantomdisplayviewer_create_viewer() {
    Diff::new(entry!(0x00d6_6770, lifetime::hkpphantomdisplayviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_6430]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpshapedisplayviewer_create_viewer() {
    Diff::new(entry!(0x00d6_5910, lifetime::hkpshapedisplayviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_57d0]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpsimulationislandviewer_create_viewer() {
    Diff::new(entry!(0x00d6_5180, lifetime::hkpsimulationislandviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_4a50]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpswepttransformdisplayviewer_create_viewer() {
    Diff::new(
        entry!(0x00d6_45f0, lifetime::hkpswepttransformdisplayviewer_create_viewer(u32) -> u32),
    )
    .inputs(MODES)
    .setup(|e, c| {
        let args = lifetime_args(e, c.word(0), &[0x00d6_4260]);
        vec![args[0]]
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}

#[test]
fn hkptoicontactpointviewer_create_viewer() {
    Diff::new(entry!(0x00d6_86b0, lifetime::hkptoicontactpointviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_82d0]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkptoicountviewer_create_viewer() {
    Diff::new(entry!(0x00d6_7d60, lifetime::hkptoicountviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_7ce0]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkpvehicleviewer_create_viewer() {
    Diff::new(entry!(0x00d6_3d60, lifetime::hkpvehicleviewer_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_3c50]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn hkstatisticsprocess_create_viewer() {
    Diff::new(entry!(0x00dd_c160, lifetime::hkstatisticsprocess_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00dd_bf00]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_create_viewer() {
    Diff::new(entry!(0x00d6_2e20, lifetime::object_create_viewer(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_26b0]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_create_viewer_ov2() {
    Diff::new(entry!(0x00d6_87c0, lifetime::object_create_viewer_ov2(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_8770]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_create_viewer_ov3() {
    Diff::new(entry!(0x00d6_8890, lifetime::object_create_viewer_ov3(u32) -> u32))
        .inputs(MODES)
        .setup(|e, c| {
            let args = lifetime_args(e, c.word(0), &[0x00d6_8840]);
            vec![args[0]]
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable() {
    Diff::new(entry!(0x00d1_f1a0, registry::object_read_constructed_vtable() -> u32))
        .setup(|e, _| vtable_args(e, 0x00c9_ce00))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov2() {
    Diff::new(entry!(0x00d4_b1a0, registry::object_read_constructed_vtable_ov2() -> u32))
        .setup(|e, _| vtable_args(e, 0x00d4_a170))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov3() {
    Diff::new(entry!(0x00d4_b200, registry::object_read_constructed_vtable_ov3() -> u32))
        .setup(|e, _| vtable_args(e, 0x00d4_9c40))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov4() {
    Diff::new(entry!(0x00d4_b260, registry::object_read_constructed_vtable_ov4() -> u32))
        .setup(|e, _| vtable_args(e, 0x00d4_a180))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov5() {
    Diff::new(entry!(0x00d4_b330, registry::object_read_constructed_vtable_ov5() -> u32))
        .setup(|e, _| vtable_args(e, 0x00d5_6f10))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov6() {
    Diff::new(entry!(0x00d4_be60, registry::object_read_constructed_vtable_ov6() -> u32))
        .setup(|e, _| vtable_args(e, 0x00d4_b3b0))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov7() {
    Diff::new(entry!(0x00d4_bec0, registry::object_read_constructed_vtable_ov7() -> u32))
        .setup(|e, _| vtable_args(e, 0x00d4_ba30))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov8() {
    Diff::new(entry!(0x00d4_bf40, registry::object_read_constructed_vtable_ov8() -> u32))
        .setup(|e, _| vtable_args(e, 0x00dc_d380))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov9() {
    Diff::new(entry!(0x00d6_aec0, registry::object_read_constructed_vtable_ov9() -> u32))
        .setup(|e, _| vtable_args(e, 0x00c9_0e00))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov10() {
    Diff::new(entry!(0x00dc_ed70, registry::object_read_constructed_vtable_ov10() -> u32))
        .family(&HAVOK)
        .setup(|e, _| vtable_args(e, 0x00d4_dfc0))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov11() {
    Diff::new(entry!(0x00df_b2b0, registry::object_read_constructed_vtable_ov11() -> u32))
        .setup(|e, _| vtable_args(e, 0x00df_b2d0))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov12() {
    Diff::new(entry!(0x00df_b400, registry::object_read_constructed_vtable_ov12() -> u32))
        .setup(|e, _| vtable_args(e, 0x00e2_ea20))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov13() {
    Diff::new(entry!(0x00df_b460, registry::object_read_constructed_vtable_ov13() -> u32))
        .setup(|e, _| vtable_args(e, 0x00e2_ebc0))
        .run()
        .assert_same();
}

#[test]
fn object_read_constructed_vtable_ov14() {
    Diff::new(entry!(0x00df_ba80, registry::object_read_constructed_vtable_ov14() -> u32))
        .setup(|e, _| vtable_args(e, 0x00e3_4800))
        .run()
        .assert_same();
}

#[test]
fn hk_crc32_stream_writer_is_ok() {
    Diff::new(entry!(0x00db_7890, fields::hk_crc32_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn hk_memory_stream_reader_seek_tell_supported() {
    Diff::new(
        entry!(0x00e0_5a00, fields::hk_memory_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 2))
    .run()
    .assert_same();
}

#[test]
fn hk_offset_only_stream_writer_is_ok() {
    Diff::new(entry!(0x00e0_2f10, fields::hk_offset_only_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn hk_offset_only_stream_writer_seek_tell_supported() {
    Diff::new(entry!(0x00e0_2f20, fields::hk_offset_only_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),2)).run().assert_same();
}

#[test]
fn is_valid() {
    Diff::new(entry!(0x00d5_0500, fields::is_valid(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn hkpstiffspringchaindata_set_status() {
    Diff::new(entry!(0x00e3_b490, fields::hkpstiffspringchaindata_set_status(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn hk_stdio_stream_writer_mark_supported() {
    Diff::new(entry!(0x00d2_bee0, fields::hk_stdio_stream_writer_mark_supported(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn hk_stdio_stream_writer_seek_tell_supported() {
    Diff::new(
        entry!(0x00d2_bef0, fields::hk_stdio_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 2))
    .run()
    .assert_same();
}

#[test]
fn hk_stream_reader_mark_supported() {
    Diff::new(entry!(0x00cb_15b0, fields::hk_stream_reader_mark_supported(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn hk_stream_reader_seek_tell_supported() {
    Diff::new(entry!(0x00cb_15c0, fields::hk_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn object_finish_object() {
    Diff::new(entry!(
        0x00d4_b170,
        registry::object_finish_object(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d4_a170))
    .run()
    .assert_same();
}

#[test]
fn object_finish_object_ov2() {
    Diff::new(entry!(
        0x00d4_b1d0,
        registry::object_finish_object_ov2(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d4_9c40))
    .run()
    .assert_same();
}

#[test]
fn object_finish_object_ov3() {
    Diff::new(entry!(
        0x00d4_b230,
        registry::object_finish_object_ov3(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d4_a180))
    .run()
    .assert_same();
}

#[test]
fn object_finish_object_ov4() {
    Diff::new(entry!(
        0x00d4_b2d0,
        registry::object_finish_object_ov4(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d5_6470))
    .run()
    .assert_same();
}

#[test]
fn object_finish_object_ov5() {
    Diff::new(entry!(
        0x00d4_b300,
        registry::object_finish_object_ov5(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d5_6f10))
    .run()
    .assert_same();
}

#[test]
fn hk_memory_resource_handle_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_b3d0,
        registry::hk_memory_resource_handle_finish_loaded_object(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00e2_ea20))
    .run()
    .assert_same();
}

#[test]
fn hk_memory_resource_container_finish_loaded_object() {
    Diff::new(entry!(
        0x00df_b430,
        registry::hk_memory_resource_container_finish_loaded_object(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00e2_ebc0))
    .run()
    .assert_same();
}

#[test]
fn object_finish_object_ov6() {
    Diff::new(entry!(
        0x00df_b950,
        registry::object_finish_object_ov6(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00ce_5360))
    .run()
    .assert_same();
}

#[test]
fn object_finish_object_ov7() {
    Diff::new(entry!(
        0x00df_ba50,
        registry::object_finish_object_ov7(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00e3_4800))
    .run()
    .assert_same();
}

#[test]
fn bhk_world_return_second_argument() {
    Diff::new(entry!(0x00c6_61c0, fields::bhk_world_return_second_argument(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 3))
        .run()
        .assert_same();
}

#[test]
fn object_pass_through() {
    Diff::new(entry!(0x00d4_8320, fields::object_pass_through(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn object_pass_through_ov2() {
    Diff::new(entry!(0x00d6_1470, fields::object_pass_through_ov2(Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_pass_through_ov3() {
    Diff::new(entry!(0x00db_7c70, fields::object_pass_through_ov3(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 3))
        .run()
        .assert_same();
}

#[test]
fn hka_default_animated_reference_frame_get_duration() {
    Diff::new(
        entry!(0x00e4_1080, fields::hka_default_animated_reference_frame_get_duration(Ptr) -> f32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hk_geometry_processing_const_function_evaluate() {
    Diff::new(entry!(0x00de_e6b0, fields::hk_geometry_processing_const_function_evaluate(Ptr, u32) -> f32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),2)).run().assert_same();
}

#[test]
fn hkp_ball_and_socket_constraint_data_get_max_linear_impulse() {
    Diff::new(entry!(0x00d5_41e0, fields::hkp_ball_and_socket_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),1)).run().assert_same();
}

#[test]
fn hkp_hinge_constraint_data_get_max_linear_impulse() {
    Diff::new(
        entry!(0x00cb_e1a0, fields::hkp_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32),
    )
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_get_max_linear_impulse() {
    Diff::new(entry!(0x00cb_8a80, fields::hkp_limited_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK).inputs(MODES).setup(|e,c|object_args(e,c.word(0),1)).run().assert_same();
}

#[test]
fn hkptyremarksinfo_read_scalar_28() {
    Diff::new(entry!(0x00e3_9e80, fields::hkptyremarksinfo_read_scalar_28(Ptr) -> f32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkp_vehicle_instance_calc_rpm() {
    Diff::new(entry!(0x00e3_70a0, fields::hkp_vehicle_instance_calc_rpm(Ptr) -> f32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_read_scalar_16() {
    Diff::new(entry!(0x00df_8920, fields::object_read_scalar_16(Ptr) -> f32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn registry_finish_loaded_object() {
    Diff::new(entry!(
        0x00d1_f180,
        registry::registry_finish_loaded_object(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00c9_ce00))
    .run()
    .assert_same();
}

#[test]
fn registry_finish_loaded_object_ov2() {
    Diff::new(entry!(
        0x00d4_7f40,
        registry::registry_finish_loaded_object_ov2(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d4_8300))
    .run()
    .assert_same();
}

#[test]
fn registry_finish_loaded_object_ov3() {
    Diff::new(entry!(
        0x00d4_7f70,
        registry::registry_finish_loaded_object_ov3(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0))
    .run()
    .assert_same();
}

#[test]
fn registry_finish_loaded_object_ov4() {
    Diff::new(entry!(
        0x00d4_be30,
        registry::registry_finish_loaded_object_ov4(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d4_b3b0))
    .run()
    .assert_same();
}

#[test]
fn registry_finish_loaded_object_ov5() {
    Diff::new(entry!(
        0x00d4_be90,
        registry::registry_finish_loaded_object_ov5(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00d4_ba30))
    .run()
    .assert_same();
}

#[test]
fn registry_finish_loaded_object_ov6() {
    Diff::new(entry!(
        0x00d4_bf10,
        registry::registry_finish_loaded_object_ov6(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00dc_d380))
    .run()
    .assert_same();
}

#[test]
fn registry_finish_loaded_object_ov7() {
    Diff::new(entry!(
        0x00d6_ae90,
        registry::registry_finish_loaded_object_ov7(Ptr, u32)
    ))
    .inputs(MODES)
    .setup(|e, c| finish_args(e, c.word(0), 0x00c9_0e00))
    .run()
    .assert_same();
}

#[test]
fn object_offset_pointer() {
    Diff::new(entry!(0x00d6_87b0, fields::object_offset_pointer(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn object_offset_pointer_ov2() {
    Diff::new(entry!(0x00d6_8880, fields::object_offset_pointer_ov2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 2))
        .run()
        .assert_same();
}

#[test]
fn object_offset_pointer_ov3() {
    Diff::new(entry!(0x00dd_13b0, fields::object_offset_pointer_ov3(u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_offset_pointer_ov4() {
    Diff::new(entry!(0x00dd_13c0, fields::object_offset_pointer_ov4(u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_offset_pointer_ov5() {
    Diff::new(entry!(0x00dd_13d0, fields::object_offset_pointer_ov5(u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_offset_pointer_ov6() {
    Diff::new(entry!(0x00de_1150, fields::object_offset_pointer_ov6(u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_offset_pointer_ov7() {
    Diff::new(entry!(0x00de_1160, fields::object_offset_pointer_ov7(u32) -> u32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkp_keyframed_rigid_motion_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_08a0,
        fields::hkp_keyframed_rigid_motion_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_max_size_motion_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_08c0,
        fields::hkp_max_size_motion_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_single_shape_container_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00da_0af0,
        fields::hkp_single_shape_container_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_bv_tree_shape_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b270,
        fields::hkp_mopp_bv_tree_shape_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hk_memory_resource_handle_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b3f0,
        fields::hk_memory_resource_handle_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hk_memory_resource_container_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b450,
        fields::hk_memory_resource_container_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_cleanup_loaded_object() {
    Diff::new(entry!(
        0x00df_b550,
        fields::hka_wavelet_compressed_animation_cleanup_loaded_object(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn hkclass_read_count_12() {
    Diff::new(entry!(0x00d4_6e20, fields::hkclass_read_count_12(Ptr) -> i32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hkclass_read_count_20() {
    Diff::new(entry!(0x00d4_6ef0, fields::hkclass_read_count_20(Ptr) -> i32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_num_declared_members() {
    Diff::new(entry!(0x00d4_6f70, fields::hk_class_get_num_declared_members(Ptr) -> i32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_object_size() {
    Diff::new(entry!(0x00d4_70d0, fields::hk_class_get_object_size(Ptr) -> i32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_simple_localframe_get_num_child_frames() {
    Diff::new(entry!(0x00df_6680, fields::hk_simple_localframe_get_num_child_frames(Ptr) -> i32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_memory_mesh_shape_get_num_sections() {
    Diff::new(entry!(0x00e4_a030, fields::hk_memory_mesh_shape_get_num_sections(Ptr) -> i32))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn hk_memory_system_destructor() {
    Diff::new(entry!(
        0x00cb_bfe0,
        fields::hk_memory_system_destructor(Ptr)
    ))
    .family(&HAVOK)
    .inputs(MODES)
    .setup(|e, c| object_args(e, c.word(0), 1))
    .run()
    .assert_same();
}

#[test]
fn object_reset_word() {
    Diff::new(entry!(0x00cb_f1a0, fields::object_reset_word(Ptr)))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_reset_word_ov2() {
    Diff::new(entry!(0x00cf_86d0, fields::object_reset_word_ov2(Ptr)))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_reset_word_ov3() {
    Diff::new(entry!(0x00cf_c590, fields::object_reset_word_ov3(Ptr)))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_reset_word_ov4() {
    Diff::new(entry!(0x00d2_4660, fields::object_reset_word_ov4(Ptr)))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}

#[test]
fn object_reset_word_ov5() {
    Diff::new(entry!(0x00d9_fb30, fields::object_reset_word_ov5(Ptr)))
        .family(&HAVOK)
        .inputs(MODES)
        .setup(|e, c| object_args(e, c.word(0), 1))
        .run()
        .assert_same();
}
